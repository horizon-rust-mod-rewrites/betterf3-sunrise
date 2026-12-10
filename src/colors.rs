//! Color palette constants and color utility functions matching BetterF3's formatting.

/// Legacy Minecraft ChatFormatting RGB colors (`0xRRGGBB`).
pub const DARK_GREEN: u32 = 0x00AA00;
pub const GOLD: u32 = 0xFFAA00;
pub const GRAY: u32 = 0xAAAAAA;
pub const GREEN: u32 = 0x55FF55;
pub const AQUA: u32 = 0x55FFFF;
pub const RED: u32 = 0xFF5555;
pub const YELLOW: u32 = 0xFFFF55;
pub const WHITE: u32 = 0xFFFFFF;

/// BetterF3 custom module colors (`0xRRGGBB`).
pub const MINECRAFT_NAME: u32 = 0xA0522D;
pub const CHUNKS_NAME: u32 = 0x00AAFF;
pub const HELP_NAME: u32 = 0xFDFD96;
pub const DEFAULT_BG_RGB: u32 = 0x505050;
pub const DEFAULT_BG_OPACITY: f64 = 0.435; // 0x6F / 255.0

/// Combine an `0xRRGGBB` color with an opacity in `[0.0, 1.0]` into `0xAARRGGBB`.
pub fn with_opacity(rgb: u32, opacity: f64) -> u32 {
    let clamped = opacity.clamp(0.0, 1.0);
    let alpha = (clamped * 255.0).round() as u32;
    (alpha << 24) | (rgb & 0x00FF_FFFF)
}

/// Convert an `0xRRGGBB` color to opaque `0xFFRRGGBB`.
pub const fn opaque(rgb: u32) -> u32 {
    0xFF00_0000 | (rgb & 0x00FF_FFFF)
}

/// Select the BetterF3 FPS color tier (`>= 60` high, `>= 20` medium, `< 20` low).
pub const fn fps_color(fps: f32, high: u32, med: u32, low: u32) -> u32 {
    if fps >= 60.0 {
        high
    } else if fps >= 20.0 {
        med
    } else {
        low
    }
}

/// Select the BetterF3 memory usage color tier (`>= 90%` high/red, `>= 60%` med/yellow, `< 60%` low/green).
pub const fn memory_color(percent: f64, high: u32, med: u32, low: u32) -> u32 {
    if percent >= 90.0 {
        high
    } else if percent >= 60.0 {
        med
    } else {
        low
    }
}

/// Select the BetterF3 latency color tier (`< 60` green, `< 150` yellow, `>= 150` red).
pub const fn ping_color(ms: u32) -> u32 {
    if ms < 60 {
        GREEN
    } else if ms < 150 {
        YELLOW
    } else {
        RED
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composes_argb_with_opacity() {
        assert_eq!(with_opacity(0x505050, 0.0), 0x0050_5050);
        assert_eq!(with_opacity(0x505050, 1.0), 0xFF50_5050);
        assert_eq!(with_opacity(0x505050, 0.435), 0x6F50_5050);
    }

    #[test]
    fn classifies_fps_colors() {
        assert_eq!(fps_color(120.0, GREEN, YELLOW, RED), GREEN);
        assert_eq!(fps_color(60.0, GREEN, YELLOW, RED), GREEN);
        assert_eq!(fps_color(35.0, GREEN, YELLOW, RED), YELLOW);
        assert_eq!(fps_color(15.0, GREEN, YELLOW, RED), RED);
    }

    #[test]
    fn classifies_memory_colors() {
        assert_eq!(memory_color(95.0, RED, YELLOW, GREEN), RED);
        assert_eq!(memory_color(72.0, RED, YELLOW, GREEN), YELLOW);
        assert_eq!(memory_color(40.0, RED, YELLOW, GREEN), GREEN);
    }

    #[test]
    fn classifies_ping_colors() {
        assert_eq!(ping_color(25), GREEN);
        assert_eq!(ping_color(100), YELLOW);
        assert_eq!(ping_color(200), RED);
    }
}
