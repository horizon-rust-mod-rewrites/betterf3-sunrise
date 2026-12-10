//! BetterF3 configuration model, JSON persistence, and Sunrise Options > Mods bindings.

use std::collections::BTreeSet;
use std::fs;

use mod_api::{Host, Registrar, SettingKey, SettingSpec};
use serde::{Deserialize, Serialize};

use crate::colors;

/// File name inside the game's `config/` directory (`config/betterf3.json`).
pub const CONFIG_FILE_NAME: &str = "betterf3.json";

/// Handles returned by `SettingsRegistrar::register_setting` during `Hooks::register`.
#[derive(Clone, Default)]
pub struct SettingKeys {
    pub disable_mod: Option<SettingKey>,
    pub auto_f3: Option<SettingKey>,
    pub space_modules: Option<SettingKey>,
    pub shadow_text: Option<SettingKey>,
    pub enable_animations: Option<SettingKey>,
    pub animation_speed: Option<SettingKey>,
    pub font_scale: Option<SettingKey>,
    pub background_color: Option<SettingKey>,
    pub background_opacity: Option<SettingKey>,
    pub hide_bossbar: Option<SettingKey>,
    pub hide_sidebar: Option<SettingKey>,
    pub always_enable_tps: Option<SettingKey>,
    pub always_enable_ping: Option<SettingKey>,
    pub modules: Vec<(ModuleKind, SettingKey)>,
}

impl SettingKeys {
    fn module_key(&self, kind: ModuleKind) -> Option<SettingKey> {
        self.modules
            .iter()
            .find_map(|&(k, key)| (k == kind).then_some(key))
    }
}

/// General BetterF3 options, matching upstream `GeneralOptions`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralOptions {
    pub disable_mod: bool,
    pub auto_f3: bool,
    pub space_modules: bool,
    pub shadow_text: bool,
    pub enable_animations: bool,
    pub animation_speed: f64,
    pub font_scale: f64,
    /// `0xRRGGBB` background color behind each HUD line.
    pub background_color: u32,
    /// Opacity in `[0.0, 1.0]` for the line background bar.
    pub background_opacity: f64,
    pub hide_bossbar: bool,
    pub hide_sidebar: bool,
    pub always_enable_tps: bool,
    pub always_enable_ping: bool,
}

impl Default for GeneralOptions {
    fn default() -> Self {
        Self {
            disable_mod: false,
            auto_f3: false,
            space_modules: false,
            shadow_text: true,
            enable_animations: true,
            animation_speed: 1.0,
            font_scale: 1.0,
            background_color: colors::DEFAULT_BG_RGB,
            background_opacity: colors::DEFAULT_BG_OPACITY,
            hide_bossbar: true,
            hide_sidebar: true,
            always_enable_tps: false,
            always_enable_ping: false,
        }
    }
}

/// Every BetterF3 module type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModuleKind {
    Minecraft,
    Fps,
    Graphics,
    Server,
    Coords,
    Chunks,
    Location,
    Entity,
    Sound,
    Help,
    System,
    Target,
    Empty,
}

impl ModuleKind {
    /// Setting key used in Options > Mods (None for `Empty` spacer modules).
    pub const fn setting_key(self) -> Option<&'static str> {
        match self {
            Self::Minecraft => Some("module_minecraft"),
            Self::Fps => Some("module_fps"),
            Self::Graphics => Some("module_graphics"),
            Self::Server => Some("module_server"),
            Self::Coords => Some("module_coords"),
            Self::Chunks => Some("module_chunks"),
            Self::Location => Some("module_location"),
            Self::Entity => Some("module_entity"),
            Self::Sound => Some("module_sound"),
            Self::Help => Some("module_help"),
            Self::System => Some("module_system"),
            Self::Target => Some("module_target"),
            Self::Empty => None,
        }
    }

    /// Translation key for Options > Mods.
    pub const fn setting_label(self) -> Option<&'static str> {
        match self {
            Self::Minecraft => Some("config.betterf3.module.minecraft"),
            Self::Fps => Some("config.betterf3.module.fps"),
            Self::Graphics => Some("config.betterf3.module.graphics"),
            Self::Server => Some("config.betterf3.module.server"),
            Self::Coords => Some("config.betterf3.module.coords"),
            Self::Chunks => Some("config.betterf3.module.chunks"),
            Self::Location => Some("config.betterf3.module.location"),
            Self::Entity => Some("config.betterf3.module.entity"),
            Self::Sound => Some("config.betterf3.module.sound"),
            Self::Help => Some("config.betterf3.module.help"),
            Self::System => Some("config.betterf3.module.system"),
            Self::Target => Some("config.betterf3.module.target"),
            Self::Empty => None,
        }
    }
}

/// Per-module configuration matching BetterF3's `BaseModule` & subclass color schemes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ModuleConfig {
    pub kind: ModuleKind,
    pub enabled: bool,
    pub name_color: u32,
    pub value_color: u32,
    /// Optional module-specific accent colors (`0xRRGGBB`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_x: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_y: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_z: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_high: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_med: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_low: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled_color: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disabled_color: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_color: Option<u32>,
    /// Line IDs disabled by the user within this module.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub disabled_lines: BTreeSet<String>,
}

impl Default for ModuleConfig {
    fn default() -> Self {
        Self::for_kind(ModuleKind::Empty)
    }
}

impl ModuleConfig {
    /// Construct a module config with BetterF3's authentic default colors.
    pub fn for_kind(kind: ModuleKind) -> Self {
        let mut cfg = Self {
            kind,
            enabled: true,
            name_color: colors::WHITE,
            value_color: colors::WHITE,
            color_x: None,
            color_y: None,
            color_z: None,
            color_high: None,
            color_med: None,
            color_low: None,
            enabled_color: None,
            disabled_color: None,
            total_color: None,
            disabled_lines: BTreeSet::new(),
        };
        match kind {
            ModuleKind::Minecraft => {
                cfg.name_color = colors::MINECRAFT_NAME;
                cfg.value_color = colors::DARK_GREEN;
            }
            ModuleKind::Fps => {
                cfg.name_color = colors::WHITE;
                cfg.value_color = colors::GREEN;
                cfg.color_high = Some(colors::GREEN);
                cfg.color_med = Some(colors::YELLOW);
                cfg.color_low = Some(colors::RED);
            }
            ModuleKind::Graphics => {
                cfg.name_color = colors::GOLD;
                cfg.value_color = colors::AQUA;
            }
            ModuleKind::Server => {
                cfg.name_color = colors::GRAY;
                cfg.value_color = colors::YELLOW;
            }
            ModuleKind::Coords => {
                cfg.name_color = colors::RED;
                cfg.value_color = colors::WHITE;
                cfg.color_x = Some(colors::RED);
                cfg.color_y = Some(colors::GREEN);
                cfg.color_z = Some(colors::AQUA);
            }
            ModuleKind::Chunks => {
                cfg.name_color = colors::CHUNKS_NAME;
                cfg.value_color = colors::YELLOW;
                cfg.total_color = Some(colors::GOLD);
                cfg.enabled_color = Some(colors::GREEN);
                cfg.disabled_color = Some(colors::RED);
            }
            ModuleKind::Location => {
                cfg.name_color = colors::DARK_GREEN;
                cfg.value_color = colors::AQUA;
            }
            ModuleKind::Entity => {
                cfg.name_color = colors::RED;
                cfg.value_color = colors::YELLOW;
                cfg.total_color = Some(colors::GOLD);
            }
            ModuleKind::Sound => {
                cfg.name_color = colors::GOLD;
                cfg.value_color = colors::AQUA;
            }
            ModuleKind::Help => {
                cfg.name_color = colors::HELP_NAME;
                cfg.value_color = colors::AQUA;
                cfg.enabled_color = Some(colors::GREEN);
                cfg.disabled_color = Some(colors::RED);
            }
            ModuleKind::System => {
                cfg.name_color = colors::GOLD;
                cfg.value_color = colors::AQUA;
                cfg.color_high = Some(colors::RED);
                cfg.color_med = Some(colors::YELLOW);
                cfg.color_low = Some(colors::GREEN);
            }
            ModuleKind::Target => {
                cfg.name_color = colors::DARK_GREEN;
                cfg.value_color = colors::YELLOW;
            }
            ModuleKind::Empty => {}
        }
        cfg
    }

    /// Whether a specific line ID inside this module is enabled.
    pub fn line_enabled(&self, id: &str) -> bool {
        !self.disabled_lines.contains(id)
    }
}

/// Complete BetterF3 configuration (general options + left and right module lists).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BetterF3Config {
    pub general: GeneralOptions,
    pub modules_left: Vec<ModuleConfig>,
    pub modules_right: Vec<ModuleConfig>,
}

impl Default for BetterF3Config {
    fn default() -> Self {
        Self {
            general: GeneralOptions::default(),
            modules_left: vec![
                ModuleConfig::for_kind(ModuleKind::Minecraft),
                ModuleConfig::for_kind(ModuleKind::Fps),
                ModuleConfig::for_kind(ModuleKind::Graphics),
                ModuleConfig::for_kind(ModuleKind::Server),
                ModuleConfig::for_kind(ModuleKind::Coords),
                ModuleConfig::for_kind(ModuleKind::Chunks),
                ModuleConfig::for_kind(ModuleKind::Location),
                ModuleConfig::for_kind(ModuleKind::Entity),
                ModuleConfig::for_kind(ModuleKind::Sound),
                ModuleConfig::for_kind(ModuleKind::Help),
            ],
            modules_right: vec![
                ModuleConfig::for_kind(ModuleKind::System),
                ModuleConfig::for_kind(ModuleKind::Empty),
                ModuleConfig::for_kind(ModuleKind::Target),
            ],
        }
    }
}

impl BetterF3Config {
    /// Register BetterF3's Options > Mods settings during `Hooks::register` and return their handles.
    pub fn register_settings(r: &mut dyn Registrar) -> SettingKeys {
        let defaults = GeneralOptions::default();
        let mut keys = SettingKeys {
            disable_mod: r
                .register_setting(
                    SettingSpec::toggle(
                        "disable_mod",
                        "config.betterf3.disable_mod",
                        defaults.disable_mod,
                    )
                    .tooltip("config.betterf3.disable_mod.tooltip"),
                )
                .ok(),
            auto_f3: r
                .register_setting(
                    SettingSpec::toggle("auto_f3", "config.betterf3.auto_f3", defaults.auto_f3)
                        .tooltip("config.betterf3.auto_f3.tooltip"),
                )
                .ok(),
            space_modules: r
                .register_setting(
                    SettingSpec::toggle(
                        "space_modules",
                        "config.betterf3.space_modules",
                        defaults.space_modules,
                    )
                    .tooltip("config.betterf3.space_modules.tooltip"),
                )
                .ok(),
            shadow_text: r
                .register_setting(
                    SettingSpec::toggle(
                        "shadow_text",
                        "config.betterf3.shadow_text",
                        defaults.shadow_text,
                    )
                    .tooltip("config.betterf3.shadow_text.tooltip"),
                )
                .ok(),
            enable_animations: r
                .register_setting(
                    SettingSpec::toggle(
                        "enable_animations",
                        "config.betterf3.enable_animations",
                        defaults.enable_animations,
                    )
                    .tooltip("config.betterf3.enable_animations.tooltip"),
                )
                .ok(),
            animation_speed: r
                .register_setting(
                    SettingSpec::range(
                        "animation_speed",
                        "config.betterf3.animation_speed",
                        0.1,
                        5.0,
                        0.1,
                        defaults.animation_speed,
                    )
                    .tooltip("config.betterf3.animation_speed.tooltip"),
                )
                .ok(),
            font_scale: r
                .register_setting(
                    SettingSpec::range(
                        "font_scale",
                        "config.betterf3.font_scale",
                        0.5,
                        2.0,
                        0.1,
                        defaults.font_scale,
                    )
                    .tooltip("config.betterf3.font_scale.tooltip"),
                )
                .ok(),
            background_color: r
                .register_setting(
                    SettingSpec::color(
                        "background_color",
                        "config.betterf3.background_color",
                        defaults.background_color,
                    )
                    .tooltip("config.betterf3.background_color.tooltip"),
                )
                .ok(),
            background_opacity: r
                .register_setting(
                    SettingSpec::range(
                        "background_opacity",
                        "config.betterf3.background_opacity",
                        0.0,
                        1.0,
                        0.05,
                        defaults.background_opacity,
                    )
                    .tooltip("config.betterf3.background_opacity.tooltip"),
                )
                .ok(),
            hide_bossbar: r
                .register_setting(
                    SettingSpec::toggle(
                        "hide_bossbar",
                        "config.betterf3.hide_bossbar",
                        defaults.hide_bossbar,
                    )
                    .tooltip("config.betterf3.hide_bossbar.tooltip"),
                )
                .ok(),
            hide_sidebar: r
                .register_setting(
                    SettingSpec::toggle(
                        "hide_sidebar",
                        "config.betterf3.hide_sidebar",
                        defaults.hide_sidebar,
                    )
                    .tooltip("config.betterf3.hide_sidebar.tooltip"),
                )
                .ok(),
            always_enable_tps: r
                .register_setting(
                    SettingSpec::toggle(
                        "always_enable_tps",
                        "config.betterf3.always_enable_tps",
                        defaults.always_enable_tps,
                    )
                    .tooltip("config.betterf3.always_enable_tps.tooltip"),
                )
                .ok(),
            always_enable_ping: r
                .register_setting(
                    SettingSpec::toggle(
                        "always_enable_ping",
                        "config.betterf3.always_enable_ping",
                        defaults.always_enable_ping,
                    )
                    .tooltip("config.betterf3.always_enable_ping.tooltip"),
                )
                .ok(),
            modules: Vec::new(),
        };

        let module_kinds = [
            ModuleKind::Minecraft,
            ModuleKind::Fps,
            ModuleKind::Graphics,
            ModuleKind::Server,
            ModuleKind::Coords,
            ModuleKind::Chunks,
            ModuleKind::Location,
            ModuleKind::Entity,
            ModuleKind::Sound,
            ModuleKind::Help,
            ModuleKind::System,
            ModuleKind::Target,
        ];
        for kind in module_kinds {
            if let (Some(key), Some(label)) = (kind.setting_key(), kind.setting_label())
                && let Ok(handle) = r.register_setting(SettingSpec::toggle(key, label, true))
            {
                keys.modules.push((kind, handle));
            }
        }
        keys
    }

    /// Overlay values currently chosen in Options > Mods onto this config.
    pub fn apply_host_settings(&mut self, host: &dyn Host, keys: &SettingKeys) {
        if let Some(k) = keys.disable_mod
            && let Ok(v) = host.setting_bool(k)
        {
            self.general.disable_mod = v;
        }
        if let Some(k) = keys.auto_f3
            && let Ok(v) = host.setting_bool(k)
        {
            self.general.auto_f3 = v;
        }
        if let Some(k) = keys.space_modules
            && let Ok(v) = host.setting_bool(k)
        {
            self.general.space_modules = v;
        }
        if let Some(k) = keys.shadow_text
            && let Ok(v) = host.setting_bool(k)
        {
            self.general.shadow_text = v;
        }
        if let Some(k) = keys.enable_animations
            && let Ok(v) = host.setting_bool(k)
        {
            self.general.enable_animations = v;
        }
        if let Some(k) = keys.animation_speed
            && let Ok(v) = host.setting_f64(k)
        {
            self.general.animation_speed = v.clamp(0.1, 5.0);
        }
        if let Some(k) = keys.font_scale
            && let Ok(v) = host.setting_f64(k)
        {
            self.general.font_scale = v.clamp(0.5, 2.0);
        }
        if let Some(k) = keys.background_color
            && let Ok(v) = host.setting_color(k)
        {
            self.general.background_color = v & 0x00FF_FFFF;
        }
        if let Some(k) = keys.background_opacity
            && let Ok(v) = host.setting_f64(k)
        {
            self.general.background_opacity = v.clamp(0.0, 1.0);
        }
        if let Some(k) = keys.hide_bossbar
            && let Ok(v) = host.setting_bool(k)
        {
            self.general.hide_bossbar = v;
        }
        if let Some(k) = keys.hide_sidebar
            && let Ok(v) = host.setting_bool(k)
        {
            self.general.hide_sidebar = v;
        }
        if let Some(k) = keys.always_enable_tps
            && let Ok(v) = host.setting_bool(k)
        {
            self.general.always_enable_tps = v;
        }
        if let Some(k) = keys.always_enable_ping
            && let Ok(v) = host.setting_bool(k)
        {
            self.general.always_enable_ping = v;
        }

        for module in self
            .modules_left
            .iter_mut()
            .chain(self.modules_right.iter_mut())
        {
            if let Some(k) = keys.module_key(module.kind)
                && let Ok(enabled) = host.setting_bool(k)
            {
                module.enabled = enabled;
            }
        }
    }

    /// Load `config/betterf3.json` if present, or write defaults.
    pub fn load_or_create(host: &dyn Host) -> Self {
        let path = host.config_dir().join(CONFIG_FILE_NAME);
        if let Ok(bytes) = fs::read(&path)
            && let Ok(parsed) = serde_json::from_slice::<Self>(&bytes)
        {
            return parsed;
        }
        let defaults = Self::default();
        defaults.save(host);
        defaults
    }

    /// Persist this configuration to `config/betterf3.json`.
    pub fn save(&self, host: &dyn Host) {
        let dir = host.config_dir();
        let _ = fs::create_dir_all(dir);
        if let Ok(bytes) = serde_json::to_vec_pretty(self) {
            let _ = fs::write(dir.join(CONFIG_FILE_NAME), bytes);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_layout_matches_betterf3_left_and_right_columns() {
        let cfg = BetterF3Config::default();
        assert_eq!(cfg.modules_left.len(), 10);
        assert_eq!(cfg.modules_left[0].kind, ModuleKind::Minecraft);
        assert_eq!(cfg.modules_left[1].kind, ModuleKind::Fps);
        assert_eq!(cfg.modules_left[4].kind, ModuleKind::Coords);
        assert_eq!(cfg.modules_right.len(), 3);
        assert_eq!(cfg.modules_right[0].kind, ModuleKind::System);
        assert_eq!(cfg.modules_right[2].kind, ModuleKind::Target);
    }

    #[test]
    fn json_roundtrip_preserves_settings_and_disabled_lines() {
        let mut cfg = BetterF3Config::default();
        cfg.general.font_scale = 1.25;
        cfg.general.space_modules = true;
        cfg.general.always_enable_tps = true;
        cfg.general.always_enable_ping = true;
        cfg.modules_left[4]
            .disabled_lines
            .insert("velocity".to_owned());

        let json = serde_json::to_string_pretty(&cfg).expect("serialize config");
        let back: BetterF3Config = serde_json::from_str(&json).expect("deserialize config");
        assert_eq!(cfg, back);
    }
}
