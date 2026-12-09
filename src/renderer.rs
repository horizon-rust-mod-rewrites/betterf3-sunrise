//! BetterF3 HUD renderer using Sunrise's `DrawContext` and `ClientHost::text_width`.

use mod_api::{ClientHost, DrawContext, Text};

use crate::colors;
use crate::config::GeneralOptions;
use crate::text::StyledLine;

/// Standard Minecraft bitmap font line height in unscaled GUI pixels.
const LINE_HEIGHT: f32 = 9.0;

/// Draw both left and right BetterF3 columns with background bars, scaling, and slide offset.
pub fn draw_hud(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    general: &GeneralOptions,
    left: &[StyledLine],
    right: &[StyledLine],
    anim_offset: f32,
) {
    let [gui_w, _gui_h] = draw.size();
    let scale = general.font_scale.clamp(0.5, 2.0) as f32;
    let bg_argb = colors::with_opacity(general.background_color, general.background_opacity);
    let shadow = general.shadow_text;

    draw_column(host, draw, left, false, gui_w, scale, anim_offset, bg_argb, shadow);
    draw_column(host, draw, right, true, gui_w, scale, anim_offset, bg_argb, shadow);
}

#[allow(clippy::too_many_arguments)]
fn draw_column(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    lines: &[StyledLine],
    right_aligned: bool,
    gui_w: f32,
    scale: f32,
    anim_offset: f32,
    bg_argb: u32,
    shadow: bool,
) {
    let line_step = LINE_HEIGHT * scale;
    let pad = 1.0 * scale;

    for (idx, line) in lines.iter().enumerate() {
        if line.is_empty() {
            continue;
        }
        let plain = line.to_plain_string();
        let unscaled_w = measure_width(host, &plain);
        if unscaled_w <= 0.0 {
            continue;
        }
        let scaled_w = unscaled_w * scale;
        let y = 2.0 * scale + line_step * (idx as f32);

        let x = if right_aligned {
            gui_w - 2.0 * scale - scaled_w + anim_offset
        } else {
            2.0 * scale - anim_offset
        };

        if (bg_argb >> 24) > 0 {
            draw.fill(
                [x - pad, y - pad, scaled_w + pad * 2.0, line_step],
                bg_argb,
            );
        }

        let mut cursor_x = x;
        for seg in &line.segments {
            if seg.text.is_empty() {
                continue;
            }
            let seg_w = measure_width(host, &seg.text) * scale;
            draw.text_scaled(&seg.text, [cursor_x, y], scale, colors::opaque(seg.rgb), shadow);
            cursor_x += seg_w;
        }
    }
}

fn measure_width(host: &dyn ClientHost, text: &str) -> f32 {
    host.text_width(&Text::literal(text))
        .map(|w| w as f32)
        .unwrap_or_else(|_| (text.chars().count() as f32) * 6.0)
}
