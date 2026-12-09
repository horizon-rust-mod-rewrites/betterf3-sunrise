//! BetterF3 configuration model, JSON persistence, and Sunrise Options > Mods bindings.

use std::collections::BTreeSet;

use mod_api::{ClientHost, ConfigPath, Registrar, SettingSpec};
use serde::{Deserialize, Serialize};

use crate::colors;

/// File name inside the game's `config/` directory (`config/betterf3.json`).
pub const CONFIG_FILE_NAME: &str = "betterf3.json";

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
    /// Register BetterF3's Options > Mods settings during `Hooks::register`.
    pub fn register_settings(r: &mut dyn Registrar) {
        let defaults = GeneralOptions::default();
        let specs = [
            SettingSpec::toggle("disable_mod", "config.betterf3.disable_mod", defaults.disable_mod)
                .tooltip("config.betterf3.disable_mod.tooltip"),
            SettingSpec::toggle("auto_f3", "config.betterf3.auto_f3", defaults.auto_f3)
                .tooltip("config.betterf3.auto_f3.tooltip"),
            SettingSpec::toggle(
                "space_modules",
                "config.betterf3.space_modules",
                defaults.space_modules,
            )
            .tooltip("config.betterf3.space_modules.tooltip"),
            SettingSpec::toggle("shadow_text", "config.betterf3.shadow_text", defaults.shadow_text)
                .tooltip("config.betterf3.shadow_text.tooltip"),
            SettingSpec::toggle(
                "enable_animations",
                "config.betterf3.enable_animations",
                defaults.enable_animations,
            )
            .tooltip("config.betterf3.enable_animations.tooltip"),
            SettingSpec::range(
                "animation_speed",
                "config.betterf3.animation_speed",
                0.1,
                5.0,
                0.1,
                defaults.animation_speed,
            )
            .tooltip("config.betterf3.animation_speed.tooltip"),
            SettingSpec::range(
                "font_scale",
                "config.betterf3.font_scale",
                0.5,
                2.0,
                0.1,
                defaults.font_scale,
            )
            .tooltip("config.betterf3.font_scale.tooltip"),
            SettingSpec::color(
                "background_color",
                "config.betterf3.background_color",
                defaults.background_color,
            )
            .tooltip("config.betterf3.background_color.tooltip"),
            SettingSpec::range(
                "background_opacity",
                "config.betterf3.background_opacity",
                0.0,
                1.0,
                0.05,
                defaults.background_opacity,
            )
            .tooltip("config.betterf3.background_opacity.tooltip"),
            SettingSpec::toggle(
                "hide_bossbar",
                "config.betterf3.hide_bossbar",
                defaults.hide_bossbar,
            )
            .tooltip("config.betterf3.hide_bossbar.tooltip"),
            SettingSpec::toggle(
                "hide_sidebar",
                "config.betterf3.hide_sidebar",
                defaults.hide_sidebar,
            )
            .tooltip("config.betterf3.hide_sidebar.tooltip"),
        ];
        for spec in specs {
            let _ = r.register_setting(spec);
        }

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
            if let (Some(key), Some(label)) = (kind.setting_key(), kind.setting_label()) {
                let _ = r.register_setting(SettingSpec::toggle(key, label, true));
            }
        }
    }

    /// Overlay values currently chosen in Options > Mods onto this config.
    pub fn apply_host_settings(&mut self, host: &dyn ClientHost) {
        if let Some(v) = host.setting_bool("disable_mod") {
            self.general.disable_mod = v;
        }
        if let Some(v) = host.setting_bool("auto_f3") {
            self.general.auto_f3 = v;
        }
        if let Some(v) = host.setting_bool("space_modules") {
            self.general.space_modules = v;
        }
        if let Some(v) = host.setting_bool("shadow_text") {
            self.general.shadow_text = v;
        }
        if let Some(v) = host.setting_bool("enable_animations") {
            self.general.enable_animations = v;
        }
        if let Some(v) = host.setting_f64("animation_speed") {
            self.general.animation_speed = v.clamp(0.1, 5.0);
        }
        if let Some(v) = host.setting_f64("font_scale") {
            self.general.font_scale = v.clamp(0.5, 2.0);
        }
        if let Some(v) = host.setting_color("background_color") {
            self.general.background_color = v & 0x00FF_FFFF;
        }
        if let Some(v) = host.setting_f64("background_opacity") {
            self.general.background_opacity = v.clamp(0.0, 1.0);
        }
        if let Some(v) = host.setting_bool("hide_bossbar") {
            self.general.hide_bossbar = v;
        }
        if let Some(v) = host.setting_bool("hide_sidebar") {
            self.general.hide_sidebar = v;
        }

        for module in self
            .modules_left
            .iter_mut()
            .chain(self.modules_right.iter_mut())
        {
            if let Some(key) = module.kind.setting_key()
                && let Some(enabled) = host.setting_bool(key)
            {
                module.enabled = enabled;
            }
        }
    }

    /// Load `config/betterf3.json` if present, or write defaults.
    pub fn load_or_create(host: &dyn ClientHost) -> Self {
        let Ok(path) = ConfigPath::new(CONFIG_FILE_NAME) else {
            return Self::default();
        };
        let files = host.config_files();
        if let Ok(bytes) = files.read(&path)
            && let Ok(parsed) = serde_json::from_slice::<Self>(&bytes)
        {
            return parsed;
        }
        let defaults = Self::default();
        defaults.save(host);
        defaults
    }

    /// Persist this configuration to `config/betterf3.json`.
    pub fn save(&self, host: &dyn ClientHost) {
        let Ok(path) = ConfigPath::new(CONFIG_FILE_NAME) else {
            return;
        };
        if let Ok(bytes) = serde_json::to_vec_pretty(self) {
            let _ = host.config_files().write(&path, &bytes);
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
        cfg.modules_left[4]
            .disabled_lines
            .insert("velocity".to_owned());

        let json = serde_json::to_string_pretty(&cfg).expect("serialize config");
        let back: BetterF3Config = serde_json::from_str(&json).expect("deserialize config");
        assert_eq!(cfg, back);
    }
}
