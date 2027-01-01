//! Frameless Floating Smoked-Glass Oscilloscope HUD (Zero Ugly egui::Window Titlebar).

use crate::i18n::Lang;
use crate::icons::{paint_icon, Icon};
use crate::theme::{paint_win95_bevel, ThemeChrome, ThemePalette};
use crate::widgets::{icon_button, pill_button, retro95_titlebar, show_island};
use eframe::egui::{
    self, Align2, Color32, FontId, Margin, Pos2, Rect, RichText, Rounding, Sense, Shape, Stroke,
    Vec2 as EguiVec2,
};
use physics_core::PhysicsWorld;
use quantum_core::QuantumWorld;
use relativity_core::RelativisticWorld;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeTab {
    Energy,
    Momentum,
    CrossSection,
}

pub struct OscilloscopeState {
    pub visible: bool,
    pub tab: ScopeTab,
}

impl Default for OscilloscopeState {
    fn default() -> Self {
        Self {
            visible: true,
            tab: ScopeTab::Energy,
        }
    }
}

fn draw_legend(ui: &mut egui::Ui, palette: ThemePalette, items: &[(&str, Color32)]) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        for &(label, col) in items {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let (r, _) = ui.allocate_exact_size(EguiVec2::new(6.0, 6.0), Sense::hover());
                ui.painter().circle_filled(r.center(), 2.8, col);
                ui.label(RichText::new(label).size(10.2).color(palette.text_muted));
            });
        }
    });
}

impl OscilloscopeState {
    pub fn show_classical(
        &mut self,
        ctx: &egui::Context,
        world: &PhysicsWorld,
        inspector_open: bool,
        palette: ThemePalette,
        lang: Lang,
    ) {
        if !self.visible {
            return;
        }
        let right_offset = if inspector_open { -318.0 } else { -16.0 };
        egui::Area::new(egui::Id::new("frameless_classical_scope"))
            .anchor(Align2::RIGHT_BOTTOM, [right_offset, -72.0])
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                show_island(ui, palette, None, Margin::symmetric(12.0, 10.0), |ui| {
                    ui.set_width(332.0);
                    retro95_titlebar(ui, lang.pick("实时物理示波器", "Physics Oscilloscope"), palette);
                    // Minimal custom header (no ugly window chrome!)
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(EguiVec2::splat(14.0), Sense::hover());
                        paint_icon(ui.painter(), ir, Icon::ScopeChart, palette.accent);
                        ui.label(RichText::new(lang.pick("示波器", "Scope")).strong().size(12.0).color(palette.text));
                        ui.add_space(6.0);
                        if pill_button(ui, None, lang.pick("能量", "Energy"), self.tab == ScopeTab::Energy, None, palette).clicked() {
                            self.tab = ScopeTab::Energy;
                        }
                        if pill_button(ui, None, lang.pick("动量", "Mom"), self.tab == ScopeTab::Momentum, None, palette).clicked() {
                            self.tab = ScopeTab::Momentum;
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if icon_button(ui, Icon::Close, 22.0, false, lang.pick("隐藏示波器", "Hide Scope"), palette).clicked() {
                                self.visible = false;
                            }
                        });
                    });
                    ui.add_space(5.0);

                    let (rect, _) = ui.allocate_exact_size(EguiVec2::new(ui.available_width(), 96.0), Sense::hover());
                    let painter = ui.painter_at(rect);
                    draw_plot_backdrop(&painter, rect, palette);

                    let hist = &world.history;
                    if hist.len() < 2 {
                        painter.text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            lang.pick("运行仿真以采集曲线", "Run simulation to sample"),
                            FontId::proportional(11.0),
                            palette.text_muted,
                        );
                        return;
                    }
                    let start = hist.len().saturating_sub(240);
                    let slice = &hist[start..];

                    if self.tab != ScopeTab::Momentum {
                        let s_tot: Vec<f64> = slice.iter().map(|f| f.energies.total).collect();
                        let s_ek: Vec<f64> = slice.iter().map(|f| f.energies.ek).collect();
                        let s_ep: Vec<f64> = slice.iter().map(|f| f.energies.ep + f.energies.es).collect();
                        let s_q: Vec<f64> = slice.iter().map(|f| f.energies.thermal).collect();
                        let c_tot = palette.accent_secondary;
                        let c_ek = palette.accent;
                        let c_ep = palette.success;
                        let c_q = palette.danger;
                        draw_series(&painter, rect, palette, &[
                            (&s_tot, c_tot),
                            (&s_ek, c_ek),
                            (&s_ep, c_ep),
                            (&s_q, c_q),
                        ]);
                        ui.add_space(4.0);
                        draw_legend(ui, palette, &[
                            (lang.pick("总能 E", "E"), c_tot),
                            (lang.pick("动能 Ek", "Ek"), c_ek),
                            (lang.pick("势能 Ep", "Ep"), c_ep),
                            (lang.pick("热耗 Q", "Q"), c_q),
                        ]);
                    } else {
                        let s_px: Vec<f64> = slice.iter().map(|f| f.momentum.px).collect();
                        let s_py: Vec<f64> = slice.iter().map(|f| f.momentum.py).collect();
                        let s_lz: Vec<f64> = slice.iter().map(|f| f.momentum.lz).collect();
                        let c_px = palette.accent;
                        let c_py = palette.success;
                        let c_lz = palette.accent_secondary;
                        draw_series(&painter, rect, palette, &[
                            (&s_px, c_px),
                            (&s_py, c_py),
                            (&s_lz, c_lz),
                        ]);
                        ui.add_space(4.0);
                        draw_legend(ui, palette, &[("Px", c_px), ("Py", c_py), ("Lz", c_lz)]);
                    }
                });
            });
    }

    pub fn show_relativity(
        &mut self,
        ctx: &egui::Context,
        world: &RelativisticWorld,
        inspector_open: bool,
        palette: ThemePalette,
        lang: Lang,
    ) {
        if !self.visible {
            return;
        }
        let right_offset = if inspector_open { -318.0 } else { -16.0 };
        egui::Area::new(egui::Id::new("frameless_rel_scope"))
            .anchor(Align2::RIGHT_BOTTOM, [right_offset, -72.0])
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                show_island(ui, palette, None, Margin::symmetric(12.0, 10.0), |ui| {
                    ui.set_width(332.0);
                    retro95_titlebar(ui, lang.pick("相对论时空示波器", "Spacetime Oscilloscope"), palette);
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(EguiVec2::splat(14.0), Sense::hover());
                        paint_icon(ui.painter(), ir, Icon::ScopeChart, palette.accent);
                        ui.label(RichText::new(lang.pick("时空示波器", "Spacetime Scope")).strong().size(12.0).color(palette.text));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if icon_button(ui, Icon::Close, 22.0, false, lang.pick("隐藏示波器", "Hide Scope"), palette).clicked() {
                                self.visible = false;
                            }
                        });
                    });
                    ui.add_space(5.0);

                    let (rect, _) = ui.allocate_exact_size(EguiVec2::new(ui.available_width(), 96.0), Sense::hover());
                    let painter = ui.painter_at(rect);
                    draw_plot_backdrop(&painter, rect, palette);

                    let hist = &world.history;
                    if hist.len() < 2 {
                        painter.text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            lang.pick("运行仿真以采集时空曲线", "Run simulation to sample"),
                            FontId::proportional(11.0),
                            palette.text_muted,
                        );
                        return;
                    }
                    let start = hist.len().saturating_sub(240);
                    let slice = &hist[start..];
                    let mode = world.effective_physics_mode();
                    if mode == "gr_binary_gw" {
                        let s_h: Vec<f64> = slice.iter().map(|f| f.gw_strain).collect();
                        let s_f: Vec<f64> = slice.iter().map(|f| f.gw_freq * 8.0).collect();
                        let c_h = palette.accent;
                        let c_f = palette.accent_secondary;
                        draw_series(&painter, rect, palette, &[(&s_h, c_h), (&s_f, c_f)]);
                        ui.add_space(4.0);
                        draw_legend(ui, palette, &[
                            (lang.pick("引力波应变 h+", "Strain h+"), c_h),
                            (lang.pick("啁啾频率 8·f_GW", "Chirp 8·f_GW"), c_f),
                        ]);
                    } else if mode == "cosmology_flrw" {
                        let s_a: Vec<f64> = slice.iter().map(|f| f.scale_a).collect();
                        let s_h: Vec<f64> = slice.iter().map(|f| f.hubble_h).collect();
                        let c_a = palette.accent_secondary;
                        let c_h = palette.danger;
                        draw_series(&painter, rect, palette, &[(&s_a, c_a), (&s_h, c_h)]);
                        ui.add_space(4.0);
                        draw_legend(ui, palette, &[
                            (lang.pick("尺度因子 a(t)", "Scale a(t)"), c_a),
                            (lang.pick("哈勃参数 H(t)", "Hubble H(t)"), c_h),
                        ]);
                    } else {
                        let s_g: Vec<f64> = slice
                            .iter()
                            .map(|f| {
                                f.bodies
                                    .iter()
                                    .filter(|b| b.alive && b.gamma.is_finite())
                                    .map(|b| b.gamma)
                                    .fold(1.0_f64, f64::max)
                            })
                            .collect();
                        let s_t: Vec<f64> = slice
                            .iter()
                            .map(|f| {
                                f.bodies
                                    .iter()
                                    .find(|b| b.alive && b.r_s == 0.0)
                                    .map(|b| b.proper_time)
                                    .unwrap_or(f.time)
                            })
                            .collect();
                        let c_g = palette.accent;
                        let c_t = palette.accent_secondary;
                        draw_series(&painter, rect, palette, &[(&s_g, c_g), (&s_t, c_t)]);
                        ui.add_space(4.0);
                        draw_legend(ui, palette, &[
                            (lang.pick("洛伦兹因子 γ_max", "Lorentz γ_max"), c_g),
                            (lang.pick("固有时 τ", "Proper Time τ"), c_t),
                        ]);
                    }
                });
            });
    }

    pub fn show_quantum(
        &mut self,
        ctx: &egui::Context,
        world: &QuantumWorld,
        inspector_open: bool,
        palette: ThemePalette,
        lang: Lang,
    ) {
        if !self.visible {
            return;
        }
        let right_offset = if inspector_open { -318.0 } else { -16.0 };
        egui::Area::new(egui::Id::new("frameless_quantum_scope"))
            .anchor(Align2::RIGHT_BOTTOM, [right_offset, -72.0])
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                show_island(ui, palette, None, Margin::symmetric(12.0, 10.0), |ui| {
                    ui.set_width(332.0);
                    retro95_titlebar(ui, lang.pick("量子力学实时示波器", "Quantum Oscilloscope"), palette);
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(EguiVec2::splat(14.0), Sense::hover());
                        paint_icon(ui.painter(), ir, Icon::ScopeChart, palette.accent);
                        ui.label(RichText::new(lang.pick("量子示波器", "Quantum Scope")).strong().size(12.0).color(palette.text));
                        ui.add_space(6.0);
                        if pill_button(ui, None, lang.pick("能量", "Energy"), self.tab == ScopeTab::Energy, None, palette).clicked() {
                            self.tab = ScopeTab::Energy;
                        }
                        if pill_button(ui, None, lang.pick("透射", "T/Δ"), self.tab == ScopeTab::Momentum, None, palette).clicked() {
                            self.tab = ScopeTab::Momentum;
                        }
                        if pill_button(ui, None, lang.pick("1D 截面", "1D Slice"), self.tab == ScopeTab::CrossSection, Some(palette.accent_secondary), palette).clicked() {
                            self.tab = ScopeTab::CrossSection;
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if icon_button(ui, Icon::Close, 22.0, false, lang.pick("隐藏示波器", "Hide Scope"), palette).clicked() {
                                self.visible = false;
                            }
                        });
                    });
                    ui.add_space(5.0);

                    let (rect, _) = ui.allocate_exact_size(EguiVec2::new(ui.available_width(), 96.0), Sense::hover());
                    let painter = ui.painter_at(rect);
                    draw_plot_backdrop(&painter, rect, palette);

                    if self.tab == ScopeTab::CrossSection {
                        // Textbook live 1D cross-section along y=0: V(x), horizontal Energy E=<H>, and |ψ(x,0)|²!
                        let slice = world.sample_slice_x(0.0, 128);
                        if !world.has_state && slice.iter().all(|s| s.2.abs() < 1e-6) {
                            painter.text(
                                rect.center(),
                                Align2::CENTER_CENTER,
                                lang.pick("放置波包或势场查看 1D 截面", "Place packet or potential for 1D slice"),
                                FontId::proportional(11.0),
                                palette.text_muted,
                            );
                            return;
                        }
                        let inner = rect.shrink2(EguiVec2::new(6.0, 8.0));
                        let e_val = world.telemetry.total_e;
                        let mut v_lo = 0.0_f64.min(e_val);
                        let mut v_hi = 1.0_f64.max(e_val * 1.25);
                        let mut max_rho = 1e-5_f64;
                        for &(_, r, v) in &slice {
                            let vc = v.clamp(-60.0, 100.0);
                            v_lo = v_lo.min(vc);
                            v_hi = v_hi.max(vc);
                            if r > max_rho {
                                max_rho = r;
                            }
                        }
                        let v_span = (v_hi - v_lo).max(1.0);
                        let map_y = |val: f64| -> f32 {
                            let frac = ((val - v_lo) / v_span).clamp(0.0, 1.0) as f32;
                            inner.max.y - inner.height() * frac
                        };
                        let n = slice.len();
                        let mut v_pts = Vec::with_capacity(n);
                        let mut r_pts = Vec::with_capacity(n);
                        let base_y = map_y(0.0);
                        let c_psi = palette.accent;
                        let c_v = palette.text_secondary;
                        let c_e = palette.accent_secondary;
                        let fill_psi = Color32::from_rgba_unmultiplied(c_psi.r(), c_psi.g(), c_psi.b(), 54);
                        for (i, &(_, r, v)) in slice.iter().enumerate() {
                            let x = inner.min.x + inner.width() * (i as f32 / (n - 1) as f32);
                            v_pts.push(Pos2::new(x, map_y(v.clamp(-60.0, 100.0))));
                            let ry = inner.max.y - inner.height() * ((r / max_rho).clamp(0.0, 1.0) as f32 * 0.88);
                            r_pts.push(Pos2::new(x, ry));
                            if i % 2 == 0 && r > max_rho * 0.015 {
                                painter.line_segment([Pos2::new(x, inner.max.y), Pos2::new(x, ry)], Stroke::new(1.5_f32, fill_psi));
                            }
                        }
                        // Zero potential baseline
                        painter.line_segment(
                            [Pos2::new(inner.min.x, base_y), Pos2::new(inner.max.x, base_y)],
                            Stroke::new(0.8_f32, palette.hairline),
                        );
                        // Potential V(x, 0) curve
                        painter.add(Shape::line(v_pts, Stroke::new(1.4_f32, c_v)));
                        // Total Energy horizontal reference line E = <H>
                        if world.has_state {
                            let ey = map_y(e_val);
                            painter.line_segment(
                                [Pos2::new(inner.min.x, ey), Pos2::new(inner.max.x, ey)],
                                Stroke::new(1.3_f32, c_e),
                            );
                            painter.text(
                                Pos2::new(inner.max.x - 4.0, (ey - 2.0).max(inner.min.y + 8.0)),
                                Align2::RIGHT_BOTTOM,
                                format!("E={e_val:.2}"),
                                FontId::monospace(9.2),
                                c_e,
                            );
                        }
                        // Probability density |ψ(x, 0)|² curve
                        if world.has_state {
                            painter.add(Shape::line(r_pts, Stroke::new(1.8_f32, c_psi)));
                        }
                        ui.add_space(4.0);
                        draw_legend(ui, palette, &[
                            ("|ψ(x,0)|²", c_psi),
                            ("V(x,0)", c_v),
                            (lang.pick("总能 E", "Energy E"), c_e),
                        ]);
                        return;
                    }

                    let hist = &world.history;
                    if hist.len() < 2 {
                        painter.text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            lang.pick("运行量子演化以采集曲线", "Run TDSE to sample"),
                            FontId::proportional(11.0),
                            palette.text_muted,
                        );
                        return;
                    }
                    let start = hist.len().saturating_sub(240);
                    let slice = &hist[start..];

                    if self.tab != ScopeTab::Momentum {
                        let s_h: Vec<f64> = slice.iter().map(|f| f.telemetry.total_e).collect();
                        let s_t: Vec<f64> = slice.iter().map(|f| f.telemetry.kinetic_e).collect();
                        let s_v: Vec<f64> = slice.iter().map(|f| f.telemetry.potential_e).collect();
                        let c_h = palette.accent_secondary;
                        let c_t = palette.accent;
                        let c_v = palette.success;
                        draw_series(&painter, rect, palette, &[(&s_h, c_h), (&s_t, c_t), (&s_v, c_v)]);
                        ui.add_space(4.0);
                        draw_legend(ui, palette, &[
                            (lang.pick("总能 <H>", "<H>"), c_h),
                            (lang.pick("动能 <T>", "<T>"), c_t),
                            (lang.pick("势能 <V>", "<V>"), c_v),
                        ]);
                    } else {
                        let s_tr: Vec<f64> = slice.iter().map(|f| f.telemetry.prob_right).collect();
                        let s_norm: Vec<f64> = slice.iter().map(|f| f.telemetry.norm).collect();
                        let s_hb: Vec<f64> = slice.iter().map(|f| f.telemetry.heisenberg_x).collect();
                        let c_tr = palette.accent;
                        let c_n = palette.success;
                        let c_hb = palette.accent_secondary;
                        draw_series(&painter, rect, palette, &[(&s_tr, c_tr), (&s_norm, c_n), (&s_hb, c_hb)]);
                        ui.add_space(4.0);
                        draw_legend(ui, palette, &[
                            (lang.pick("透射 P(x>0)", "T(x>0)"), c_tr),
                            (lang.pick("模 ||ψ||²", "||ψ||²"), c_n),
                            ("Δx·Δpx", c_hb),
                        ]);
                    }
                });
            });
    }
}

fn draw_plot_backdrop(painter: &egui::Painter, rect: Rect, palette: ThemePalette) {
    let fill = match palette.chrome {
        ThemeChrome::Retro95 => Color32::from_rgb(0, 24, 0),
        ThemeChrome::NixieBrass => Color32::from_rgb(10, 5, 3),
        ThemeChrome::ComicCel => Color32::from_rgb(255, 251, 235),
        _ if palette.dark => Color32::from_rgba_unmultiplied(
            palette.bg_canvas.r(),
            palette.bg_canvas.g(),
            palette.bg_canvas.b(),
            210,
        ),
        _ => palette.surface,
    };
    let rnd = Rounding::same(palette.card_rounding);
    painter.rect_filled(rect, rnd, fill);
    if palette.chrome == ThemeChrome::Retro95 {
        paint_win95_bevel(painter, rect, false);
    } else if palette.chrome == ThemeChrome::ComicCel {
        painter.rect_stroke(rect, rnd, Stroke::new(1.8_f32, Color32::from_rgb(17, 17, 17)));
    }
    for k in 1..4 {
        let f = k as f32 / 4.0;
        let y = rect.min.y + rect.height() * f;
        painter.line_segment(
            [Pos2::new(rect.min.x + 4.0, y), Pos2::new(rect.max.x - 4.0, y)],
            Stroke::new(0.7_f32, palette.hairline_soft),
        );
    }
}

fn draw_series(painter: &egui::Painter, rect: Rect, palette: ThemePalette, series: &[(&[f64], Color32)]) {
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for (vals, _) in series {
        for &v in *vals {
            if v.is_finite() {
                lo = lo.min(v);
                hi = hi.max(v);
            }
        }
    }
    if !lo.is_finite() || !hi.is_finite() {
        return;
    }
    if (hi - lo).abs() < 1e-6 {
        lo -= 1.0;
        hi += 1.0;
    } else {
        let pad = (hi - lo) * 0.14;
        lo -= pad;
        hi += pad;
    }
    let span = hi - lo;
    let inner = rect.shrink2(EguiVec2::new(6.0, 8.0));

    if lo < 0.0 && hi > 0.0 {
        let z_frac = ((0.0 - lo) / span) as f32;
        let zy = inner.max.y - inner.height() * z_frac;
        painter.line_segment(
            [Pos2::new(inner.min.x, zy), Pos2::new(inner.max.x, zy)],
            Stroke::new(0.9_f32, palette.hairline),
        );
    }

    for (idx, (vals, col)) in series.iter().enumerate() {
        let n = vals.len();
        if n < 2 {
            continue;
        }
        let mut pts = Vec::with_capacity(n);
        for (i, &v) in vals.iter().enumerate() {
            let x = inner.min.x + inner.width() * (i as f32 / (n - 1) as f32);
            let frac = ((v - lo) / span).clamp(0.0, 1.0) as f32;
            let y = inner.max.y - inner.height() * frac;
            pts.push(Pos2::new(x, y));
        }
        if idx == 0 {
            let glow = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 36);
            painter.add(Shape::line(pts.clone(), Stroke::new(4.5_f32, glow)));
        }
        painter.add(Shape::line(pts, Stroke::new(1.7_f32, *col)));
    }

    painter.text(
        Pos2::new(rect.min.x + 7.0, rect.min.y + 4.0),
        Align2::LEFT_TOP,
        format!("{hi:.2}"),
        FontId::monospace(9.5),
        palette.text_muted,
    );
    painter.text(
        Pos2::new(rect.min.x + 7.0, rect.max.y - 4.0),
        Align2::LEFT_BOTTOM,
        format!("{lo:.2}"),
        FontId::monospace(9.5),
        palette.text_muted,
    );
}
