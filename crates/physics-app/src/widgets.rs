//! Multi-Chrome Bespoke Scientific CAD Widgets (Adapts across Modern Glass, CRT Rack, Retro OS 95,
//! Comic Cel, NERV Tactical, Nixie Brass, and Liquid Glass — zero default clunky egui controls!).

use crate::icons::{paint_icon, Icon};
use crate::theme::{island_frame, paint_island_chrome, paint_win95_bevel, ThemeChrome, ThemePalette};
use eframe::egui::{
    self, Align2, Color32, FontId, Margin, Pos2, Rect, Response, RichText, Rounding, Sense, Stroke,
    Ui, Vec2,
};

/// Show a floating island whose frame, bevels, corner brackets, hazard stripes, or specular glass rim
/// automatically morph to match `palette.chrome`.
pub fn show_island<R>(
    ui: &mut Ui,
    palette: ThemePalette,
    rounding_override: Option<f32>,
    margin: Margin,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    let resp = island_frame(palette, rounding_override, margin).show(ui, add_contents);
    paint_island_chrome(ui.painter(), resp.response.rect, palette);
    resp
}

/// Optional classic Win95 navy titlebar strip shown at the top of major panels only in `Retro95` theme.
pub fn retro95_titlebar(ui: &mut Ui, title: &str, palette: ThemePalette) {
    if palette.chrome != ThemeChrome::Retro95 {
        return;
    }
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 20.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, Rounding::ZERO, Color32::from_rgb(0, 0, 128));
    p.text(
        Pos2::new(rect.min.x + 6.0, rect.center().y),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(11.0),
        Color32::WHITE,
    );
    ui.add_space(4.0);
}

/// Crisp square vector icon button adapting cleanly to all 7 theme chromes.
pub fn icon_button(
    ui: &mut Ui,
    icon: Icon,
    size: f32,
    active: bool,
    tooltip: &str,
    palette: ThemePalette,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let hovered = resp.hovered();
    let p = ui.painter();
    let rnd = Rounding::same(palette.control_rounding);

    match palette.chrome {
        ThemeChrome::Retro95 => {
            let fill = if active {
                Color32::from_rgb(224, 224, 224)
            } else if hovered {
                Color32::from_rgb(206, 206, 206)
            } else {
                palette.glass_bg
            };
            p.rect_filled(rect, Rounding::ZERO, fill);
            paint_win95_bevel(p, rect, !active);
        }
        ThemeChrome::ComicCel => {
            let fill = if active {
                palette.accent_secondary
            } else if hovered {
                palette.surface_hover
            } else {
                Color32::WHITE
            };
            let st = if active || hovered {
                Stroke::new(1.8_f32, Color32::from_rgb(17, 17, 17))
            } else {
                Stroke::NONE
            };
            p.rect(rect, rnd, fill, st);
        }
        _ => {
            let fill = if active {
                Color32::from_rgba_unmultiplied(
                    palette.accent.r(),
                    palette.accent.g(),
                    palette.accent.b(),
                    if palette.dark { 40 } else { 28 },
                )
            } else if hovered {
                palette.surface_hover
            } else {
                Color32::TRANSPARENT
            };
            p.rect_filled(rect, rnd, fill);
        }
    }

    let icon_col = if active {
        if palette.chrome == ThemeChrome::ComicCel {
            Color32::from_rgb(17, 17, 17)
        } else {
            palette.accent
        }
    } else if hovered {
        palette.text
    } else {
        palette.text_secondary
    };
    paint_icon(p, rect.shrink(size * 0.24), icon, icon_col);
    if tooltip.is_empty() {
        resp
    } else {
        resp.on_hover_text(tooltip)
    }
}

/// Sleek horizontal pill button with optional custom vector icon.
pub fn pill_button(
    ui: &mut Ui,
    icon: Option<Icon>,
    label: &str,
    active: bool,
    accent_override: Option<Color32>,
    palette: ThemePalette,
) -> Response {
    let accent = accent_override.unwrap_or(palette.accent);
    let font = if palette.mono_ui {
        FontId::monospace(11.5)
    } else {
        FontId::proportional(12.0)
    };
    let text_col = if active {
        match palette.chrome {
            ThemeChrome::ComicCel => Color32::from_rgb(17, 17, 17),
            ThemeChrome::LiquidGlass => Color32::from_rgb(12, 21, 38),
            _ => accent,
        }
    } else {
        palette.text_secondary
    };
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, text_col);
    let icon_w = if icon.is_some() { 15.0 } else { 0.0 };
    let gap = if icon.is_some() && !label.is_empty() { 6.0 } else { 0.0 };
    let w = 18.0 + icon_w + gap + galley.size().x;
    let h = 28.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let hovered = resp.hovered();
    let p = ui.painter();
    let rnd = Rounding::same(if palette.chrome == ThemeChrome::LiquidGlass {
        14.0
    } else {
        palette.control_rounding
    });

    match palette.chrome {
        ThemeChrome::Retro95 => {
            let fill = if active { Color32::from_rgb(224, 224, 224) } else { palette.glass_bg };
            p.rect_filled(rect, Rounding::ZERO, fill);
            paint_win95_bevel(p, rect, !active);
        }
        ThemeChrome::ComicCel => {
            let fill = if active {
                palette.accent_secondary
            } else if hovered {
                palette.surface_hover
            } else {
                Color32::WHITE
            };
            p.rect(
                rect,
                rnd,
                fill,
                if active || hovered {
                    Stroke::new(1.8_f32, Color32::from_rgb(17, 17, 17))
                } else {
                    Stroke::NONE
                },
            );
        }
        ThemeChrome::LiquidGlass => {
            let fill = if active {
                Color32::WHITE
            } else if hovered {
                palette.surface_hover
            } else {
                Color32::TRANSPARENT
            };
            p.rect_filled(rect, rnd, fill);
        }
        _ => {
            let fill = if active {
                Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), if palette.dark { 40 } else { 26 })
            } else if hovered {
                palette.surface_hover
            } else {
                Color32::TRANSPARENT
            };
            p.rect_filled(rect, rnd, fill);
        }
    }

    let mut x = rect.min.x + 9.0;
    let draw_col = if active {
        text_col
    } else if hovered {
        palette.text
    } else {
        palette.text_secondary
    };
    if let Some(ic) = icon {
        let ir = Rect::from_center_size(Pos2::new(x + 7.0, rect.center().y), Vec2::splat(13.0));
        paint_icon(p, ir, ic, draw_col);
        x += icon_w + gap;
    }
    if !label.is_empty() {
        p.galley(Pos2::new(x, rect.center().y - galley.size().y * 0.5), galley, draw_col);
    }
    resp
}

/// Theme-adaptive smooth toggle switch (pill / square hardware / Win95 bevel / comic bold!).
pub fn sleek_toggle(ui: &mut Ui, label: &str, value: &mut bool, palette: ThemePalette) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 24.0), Sense::click());
    let mut changed = false;
    if resp.clicked() {
        *value = !*value;
        changed = true;
    }
    let p = ui.painter();
    let text_col = if *value || resp.hovered() {
        palette.text
    } else {
        palette.text_secondary
    };
    let font = if palette.mono_ui {
        FontId::monospace(11.4)
    } else {
        FontId::proportional(12.0)
    };
    p.text(Pos2::new(rect.min.x, rect.center().y), Align2::LEFT_CENTER, label, font, text_col);

    let sw_w = 30.0_f32;
    let sw_h = 16.0_f32;
    let sw_rect = Rect::from_center_size(
        Pos2::new(rect.max.x - sw_w * 0.5, rect.center().y),
        Vec2::new(sw_w, sw_h),
    );
    let t = ui.ctx().animate_bool(resp.id, *value);
    let is_square = matches!(
        palette.chrome,
        ThemeChrome::CrtScope | ThemeChrome::Retro95 | ThemeChrome::NervHex
    );
    let track_r = if is_square { Rounding::same(2.0) } else { Rounding::same(sw_h * 0.5) };
    let track_col = if *value {
        palette.accent
    } else {
        palette.surface_hover
    };
    p.rect_filled(sw_rect, track_r, track_col);
    if palette.chrome == ThemeChrome::ComicCel {
        p.rect_stroke(sw_rect, track_r, Stroke::new(1.6_f32, Color32::from_rgb(17, 17, 17)));
    } else if palette.chrome == ThemeChrome::Retro95 {
        paint_win95_bevel(p, sw_rect, false);
    }

    let knob_x = egui::lerp((sw_rect.min.x + 8.0)..=(sw_rect.max.x - 8.0), t);
    let knob_col = if *value {
        palette.play_fg
    } else if palette.dark {
        palette.text
    } else {
        Color32::WHITE
    };
    if is_square {
        let kr = Rect::from_center_size(Pos2::new(knob_x, sw_rect.center().y), Vec2::splat(10.0));
        p.rect_filled(kr, Rounding::same(1.0), knob_col);
    } else {
        p.circle_filled(Pos2::new(knob_x, sw_rect.center().y), 5.6, knob_col);
    }
    changed
}

/// Sleek flush-aligned slider adapting across all 7 theme chromes.
pub fn sleek_slider(
    ui: &mut Ui,
    label: &str,
    value: &mut f64,
    range: std::ops::RangeInclusive<f64>,
    unit: &str,
    decimals: usize,
    palette: ThemePalette,
) -> bool {
    let min = *range.start();
    let max = *range.end();
    let mut changed = false;

    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        let w = ui.available_width();
        let (hdr, _) = ui.allocate_exact_size(Vec2::new(w, 16.0), Sense::hover());
        let p = ui.painter();
        let lbl_font = if palette.mono_ui {
            FontId::monospace(11.0)
        } else {
            FontId::proportional(11.5)
        };
        p.text(Pos2::new(hdr.min.x, hdr.center().y), Align2::LEFT_CENTER, label, lbl_font, palette.text_secondary);
        let val_str = if unit.is_empty() {
            format!("{:.*}", decimals, *value)
        } else {
            format!("{:.*} {unit}", decimals, *value)
        };
        p.text(Pos2::new(hdr.max.x, hdr.center().y), Align2::RIGHT_CENTER, val_str, FontId::monospace(11.0), palette.text);

        let (track_area, resp) = ui.allocate_exact_size(Vec2::new(w, 16.0), Sense::click_and_drag());
        let pad_x = 5.0_f32;
        let t_min_x = track_area.min.x + pad_x;
        let t_max_x = (track_area.max.x - pad_x).max(t_min_x + 1.0);
        let t_width = t_max_x - t_min_x;
        if (resp.clicked() || resp.dragged()) && max > min {
            if let Some(pos) = resp.interact_pointer_pos() {
                let frac = ((pos.x - t_min_x) / t_width).clamp(0.0, 1.0) as f64;
                let next = min + frac * (max - min);
                if (next - *value).abs() > 1e-12 {
                    *value = next;
                    changed = true;
                }
            }
        }
        let frac = if max > min {
            ((*value - min) / (max - min)).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
        let cy = track_area.center().y;
        let track_h = 3.5_f32;
        let bg_track = Rect::from_min_max(
            Pos2::new(t_min_x, cy - track_h * 0.5),
            Pos2::new(t_max_x, cy + track_h * 0.5),
        );
        let track_bg = if palette.chrome == ThemeChrome::Retro95 {
            Color32::from_rgb(148, 148, 148)
        } else if palette.dark {
            Color32::from_rgba_unmultiplied(255, 255, 255, 26)
        } else {
            Color32::from_rgba_unmultiplied(15, 23, 42, 26)
        };
        let p = ui.painter();
        let is_square = matches!(
            palette.chrome,
            ThemeChrome::CrtScope | ThemeChrome::Retro95 | ThemeChrome::NervHex
        );
        let r_tr = if is_square { Rounding::ZERO } else { Rounding::same(2.0) };
        p.rect_filled(bg_track, r_tr, track_bg);

        let knob_x = t_min_x + t_width * frac;
        let fill_track = Rect::from_min_max(
            Pos2::new(t_min_x, cy - track_h * 0.5),
            Pos2::new(knob_x, cy + track_h * 0.5),
        );
        p.rect_filled(fill_track, r_tr, palette.accent);

        let active = resp.hovered() || resp.dragged();
        if is_square {
            let kr = Rect::from_center_size(Pos2::new(knob_x, cy), Vec2::new(7.0, 12.0));
            let kcol = if palette.chrome == ThemeChrome::Retro95 {
                palette.glass_bg
            } else {
                palette.text
            };
            p.rect_filled(kr, Rounding::same(1.0), kcol);
            if palette.chrome == ThemeChrome::Retro95 {
                paint_win95_bevel(p, kr, true);
            }
        } else {
            if active {
                p.circle_filled(
                    Pos2::new(knob_x, cy),
                    8.2,
                    Color32::from_rgba_unmultiplied(palette.accent.r(), palette.accent.g(), palette.accent.b(), 44),
                );
            }
            let knob_col = if palette.dark { palette.text } else { Color32::WHITE };
            let r_k = if active { 5.4 } else { 4.6 };
            p.circle_filled(Pos2::new(knob_x, cy), r_k, knob_col);
            if palette.chrome == ThemeChrome::ComicCel {
                p.circle_stroke(Pos2::new(knob_x, cy), r_k, Stroke::new(1.8_f32, Color32::from_rgb(17, 17, 17)));
            } else if !palette.dark {
                p.circle_stroke(Pos2::new(knob_x, cy), r_k, Stroke::new(1.2_f32, palette.accent));
            }
        }
    });
    changed
}

pub fn sleek_slider_usize(
    ui: &mut Ui,
    label: &str,
    value: &mut usize,
    range: std::ops::RangeInclusive<usize>,
    unit: &str,
    palette: ThemePalette,
) -> bool {
    let mut f = *value as f64;
    let ch = sleek_slider(ui, label, &mut f, (*range.start() as f64)..=(*range.end() as f64), unit, 0, palette);
    if ch {
        *value = f.round().clamp(*range.start() as f64, *range.end() as f64) as usize;
    }
    ch
}

pub fn hairline_sep(ui: &mut Ui, palette: ThemePalette) {
    ui.add_space(4.0);
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(r, Rounding::ZERO, palette.hairline_soft);
    ui.add_space(4.0);
}

pub fn vertical_hairline(ui: &mut Ui, height: f32, palette: ThemePalette) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(7.0, height), Sense::hover());
    let x = r.center().x;
    ui.painter().line_segment(
        [Pos2::new(x, r.min.y + 3.0), Pos2::new(x, r.max.y - 3.0)],
        Stroke::new(1.0_f32, palette.hairline_soft),
    );
}

pub fn section_caption(ui: &mut Ui, title: &str, palette: ThemePalette) {
    ui.label(
        RichText::new(title)
            .strong()
            .size(11.0)
            .color(palette.text_muted),
    );
    ui.add_space(2.0);
}

pub fn sleek_timeline_scrubber(
    ui: &mut Ui,
    current: &mut usize,
    max_val: usize,
    width: f32,
    palette: ThemePalette,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 20.0), Sense::click_and_drag());
    let mut changed = false;
    if max_val > 0 && (resp.clicked() || resp.dragged()) {
        if let Some(pos) = resp.interact_pointer_pos() {
            let frac = ((pos.x - rect.min.x) / rect.width().max(1.0)).clamp(0.0, 1.0);
            let next = (frac * max_val as f32).round() as usize;
            if next != *current {
                *current = next;
                changed = true;
            }
        }
    }
    let frac = if max_val > 0 {
        (*current as f32 / max_val as f32).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let cy = rect.center().y;
    let p = ui.painter();
    let track_bg = if palette.chrome == ThemeChrome::Retro95 {
        Color32::from_rgb(148, 148, 148)
    } else if palette.dark {
        Color32::from_rgba_unmultiplied(255, 255, 255, 26)
    } else {
        Color32::from_rgba_unmultiplied(15, 23, 42, 26)
    };
    let is_square = matches!(
        palette.chrome,
        ThemeChrome::CrtScope | ThemeChrome::Retro95 | ThemeChrome::NervHex
    );
    let r_tr = if is_square { Rounding::ZERO } else { Rounding::same(2.0) };
    p.rect_filled(
        Rect::from_min_max(Pos2::new(rect.min.x, cy - 2.0), Pos2::new(rect.max.x, cy + 2.0)),
        r_tr,
        track_bg,
    );
    let kx = rect.min.x + rect.width() * frac;
    p.rect_filled(
        Rect::from_min_max(Pos2::new(rect.min.x, cy - 2.0), Pos2::new(kx, cy + 2.0)),
        r_tr,
        palette.accent,
    );
    let hot = resp.hovered() || resp.dragged();
    if is_square {
        let kr = Rect::from_center_size(Pos2::new(kx, cy), Vec2::new(6.0, 11.0));
        p.rect_filled(kr, Rounding::ZERO, palette.text);
    } else {
        p.circle_filled(Pos2::new(kx, cy), if hot { 5.4 } else { 4.2 }, if palette.dark { palette.text } else { Color32::WHITE });
        if hot || !palette.dark {
            p.circle_stroke(Pos2::new(kx, cy), if hot { 5.4 } else { 4.2 }, Stroke::new(1.3_f32, palette.accent));
        }
    }
    changed
}
