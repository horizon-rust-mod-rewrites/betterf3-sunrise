//! BetterF3 rewritten in Rust as a native client mod for Sunrise (Minecraft: Java Edition 26.3).
//!
//! Replaces the debug overlay with a customizable, colorful, modular HUD, configurable through
//! Sunrise's Options > Mods screen and `config/betterf3.json`. Uses a minimal native mixin on
//! `ClientGame::finish_render_frame` to bridge internal client telemetry (GPU, memory, chunk
//! sections, particles, sounds, packets, server MSPT, reduced debug info, and debug charts) and
//! keep vanilla's F3 text overlay suppressed.

mod animation;
mod colors;
mod config;
mod modules;
mod renderer;
pub mod telemetry;
mod text;

use std::sync::{Arc, Mutex};

use mod_api::{
    self, ClientHost, ClientModifiers, ClientSetupContext, ClientSetupEvent, ClientTickPostEvent,
    DrawContext, Flow, GuiLayerPlacement, GuiLayerPreEvent, Hooks, Host, HudMode, InputKeyEvent,
    KeyAction, KeyConflictContext, KeyRegistration, ModKeyMappingRef, RegisterGuiLayersEvent,
    Registrar, RegistrationContext, SettingChangedEvent,
};

use crate::animation::SlideAnimation;
use crate::config::{BetterF3Config, SettingKeys};
use crate::modules::{HudSnapshot, build_columns};

const MOD_ID: &str = "betterf3";
const LAYER_ID: &str = "betterf3:debug_hud";
const KEY_TOGGLE: &str = "toggle";
const KEY_RELOAD: &str = "reload_config";

#[derive(Default)]
struct State {
    config: BetterF3Config,
    setting_keys: SettingKeys,
    config_loaded: bool,
    auto_f3_applied: bool,
    animation: SlideAnimation,
    toggle_key: Option<ModKeyMappingRef>,
    reload_key: Option<ModKeyMappingRef>,
    /// Tracks whether F3 is currently held down.
    f3_held: bool,
    /// Tracks whether another key was pressed while F3 was held (F3+A, F3+G, F3+Q, etc.).
    f3_chord_used: bool,
    /// Guard flag set while injecting a synthetic F3 tap to hide the vanilla debug overlay.
    suppressing_vanilla_f3: bool,
    /// Deferred flag if synthetic F3 injection needs to run on the next client tick.
    pending_hide_vanilla_f3: bool,
}

impl State {
    /// Push current suppression and debug-chart preferences to the native mixin bridge.
    fn sync_bridge_prefs(&self) {
        telemetry::set_suppress_vanilla_debug(!self.config.general.disable_mod);
        let active = !self.config.general.disable_mod && self.animation.is_visible();
        telemetry::set_hud_chart_prefs(
            active,
            self.config.general.always_enable_tps,
            self.config.general.always_enable_ping,
        );
    }
}

#[derive(Default)]
struct BetterF3Mod {
    state: Arc<Mutex<State>>,
}

impl BetterF3Mod {
    fn lock_state(&self) -> std::sync::MutexGuard<'_, State> {
        lock_state(&self.state)
    }

    /// Injects a synthetic F3 press + release to toggle vanilla's debug overlay back off
    /// without re-triggering BetterF3's own `input_key` toggle logic.
    fn hide_vanilla_debug_overlay(&self, host: &mut dyn ClientHost) -> bool {
        if !host.debug_overlay_visible() {
            return true;
        }
        {
            let mut st = self.lock_state();
            st.suppressing_vanilla_f3 = true;
        }
        let mods = ClientModifiers::default();
        let ok = host.inject_key("key.keyboard.f3", KeyAction::Press, mods)
            && host.inject_key("key.keyboard.f3", KeyAction::Release, mods);
        {
            let mut st = self.lock_state();
            st.suppressing_vanilla_f3 = false;
        }
        ok
    }
}

fn lock_state(state: &Mutex<State>) -> std::sync::MutexGuard<'_, State> {
    state
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[mod_api::sunrise_mod]
impl Hooks for BetterF3Mod {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        let keys = BetterF3Config::register_settings(r);
        self.lock_state().setting_keys = keys;

        r.register_key_mapping(
            KeyRegistration::new(KEY_TOGGLE, "key.keyboard.unknown")
                .label("key.betterf3.toggle")
                .category("key.categories.betterf3")
                .context(KeyConflictContext::InGame),
        );
        r.register_key_mapping(
            KeyRegistration::new(KEY_RELOAD, "key.keyboard.unknown")
                .label("key.betterf3.reload_config")
                .category("key.categories.betterf3")
                .context(KeyConflictContext::InGame),
        );
    }

    fn register_gui_layers(
        &self,
        _context: &RegistrationContext,
        event: &mut RegisterGuiLayersEvent,
    ) {
        let state = Arc::clone(&self.state);
        event.layers.register(
            LAYER_ID.to_owned(),
            GuiLayerPlacement::AboveAll,
            Box::new(move |host: &dyn ClientHost, draw: &mut dyn DrawContext| {
                if !host.on(MOD_ID) || host.hud_mode() != HudMode::AllVisible {
                    return;
                }
                let (config, anim_offset) = {
                    let mut st = lock_state(&state);
                    if st.config.general.disable_mod || !st.animation.is_visible() {
                        st.sync_bridge_prefs();
                        return;
                    }
                    let animated = st.config.general.enable_animations;
                    let speed = st.config.general.animation_speed;
                    let offset = st.animation.step(animated, speed);
                    st.sync_bridge_prefs();
                    if !st.animation.is_visible() {
                        return;
                    }
                    (st.config.clone(), offset)
                };

                let snapshot = HudSnapshot::capture(host, draw.size());
                let (left, right) = build_columns(&config, &snapshot);
                renderer::draw_hud(host, draw, &config.general, &left, &right, anim_offset);
            }),
        );
    }

    fn client_setup(&self, host: &mut dyn ClientSetupContext, _event: &mut ClientSetupEvent) {
        let mut st = self.lock_state();
        st.toggle_key = host.mod_key_mapping(MOD_ID, KEY_TOGGLE).ok();
        st.reload_key = host.mod_key_mapping(MOD_ID, KEY_RELOAD).ok();
        // Config files and typed settings are loaded lazily on first playing tick.
        st.config_loaded = false;
        st.auto_f3_applied = false;
        st.sync_bridge_prefs();
    }

    fn setting_changed(&self, host: &dyn Host, event: &mut SettingChangedEvent<'_>) {
        if event.mod_id != MOD_ID {
            return;
        }
        let mut st = self.lock_state();
        let keys = st.setting_keys.clone();
        st.config.apply_host_settings(host, &keys);
        st.config.save(host);
        st.sync_bridge_prefs();
    }

    fn input_key(&self, host: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) {
        if !host.on(MOD_ID) {
            return;
        }
        let should_hide_vanilla = {
            let mut st = self.lock_state();
            if st.config.general.disable_mod || st.suppressing_vanilla_f3 {
                return;
            }

            if event.key == "key.keyboard.f3" {
                match event.action {
                    KeyAction::Press => {
                        st.f3_held = true;
                        st.f3_chord_used = false;
                        false
                    }
                    KeyAction::Release => {
                        let should_toggle = st.f3_held && !st.f3_chord_used && host.playing();
                        st.f3_held = false;
                        st.f3_chord_used = false;
                        if should_toggle {
                            let animated = st.config.general.enable_animations;
                            st.animation.toggle(animated);
                            st.sync_bridge_prefs();
                            true
                        } else {
                            false
                        }
                    }
                    KeyAction::Repeat => false,
                }
            } else {
                if st.f3_held && matches!(event.action, KeyAction::Press) {
                    // Respect vanilla F3+<key> debug chords without toggling BetterF3 on F3 release.
                    st.f3_chord_used = true;
                }
                false
            }
        };

        if should_hide_vanilla && !self.hide_vanilla_debug_overlay(host) {
            self.lock_state().pending_hide_vanilla_f3 = true;
        }
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        if !host.on(MOD_ID) {
            return;
        }
        let pending_hide = {
            let mut st = self.lock_state();

            if !st.config_loaded && host.playing() {
                let keys = st.setting_keys.clone();
                let mut loaded = BetterF3Config::load_or_create(host);
                loaded.apply_host_settings(host, &keys);
                st.config = loaded;
                st.config_loaded = true;
            }

            if st.config_loaded && !st.auto_f3_applied && host.playing() {
                st.auto_f3_applied = true;
                if st.config.general.auto_f3 && !st.config.general.disable_mod {
                    let animated = st.config.general.enable_animations;
                    st.animation.set_open(true, animated);
                }
            }

            let toggle_clicked = st
                .toggle_key
                .and_then(|key| key.consume_click(host).ok())
                .unwrap_or(false);
            if toggle_clicked && !st.config.general.disable_mod {
                let animated = st.config.general.enable_animations;
                st.animation.toggle(animated);
            }

            let reload_clicked = st
                .reload_key
                .and_then(|key| key.consume_click(host).ok())
                .unwrap_or(false);
            if reload_clicked {
                let keys = st.setting_keys.clone();
                let mut reloaded = BetterF3Config::load_or_create(host);
                reloaded.apply_host_settings(host, &keys);
                st.config = reloaded;
            }

            st.sync_bridge_prefs();

            let hide = st.pending_hide_vanilla_f3 && !st.config.general.disable_mod;
            st.pending_hide_vanilla_f3 = false;
            hide
        };

        if pending_hide {
            let _ = self.hide_vanilla_debug_overlay(host);
        }
    }

    fn gui_layer_pre(&self, host: &dyn ClientHost, event: &mut GuiLayerPreEvent<'_>) -> Flow {
        if !host.on(MOD_ID) || host.hud_mode() != HudMode::AllVisible {
            return Flow::Continue;
        }
        let st = self.lock_state();
        if st.config.general.disable_mod || !st.animation.is_visible() {
            return Flow::Continue;
        }
        if event.layer == "minecraft:boss_overlay" && st.config.general.hide_bossbar {
            return Flow::Cancel;
        }
        if event.layer == "minecraft:scoreboard_sidebar" && st.config.general.hide_sidebar {
            return Flow::Cancel;
        }
        Flow::Continue
    }
}
