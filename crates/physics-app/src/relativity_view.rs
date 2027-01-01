//! Interactive Relativity 2D Viewport + Real-Time WebGPU Spacetime/Kerr/GW/FLRW Shader Backdrop.

use crate::gpu_renderer::{SpacetimeShaderCallback, SpacetimeUniforms};
use crate::i18n::Lang;
use crate::theme::{
    color32_to_rgba_f32, draw_canvas_pill, draw_grid_axis_labels, draw_minimal_scale_hud,
    parse_hex_color, ThemePalette,
};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2 as EguiVec2};
use eframe::egui_wgpu;
use physics_core::wavelength_to_rgb;
use relativity_core::{RelFieldZone, RelProbe, RelativisticBody, RelativisticPhoton, RelativisticWorld};
use std::f64::consts::TAU;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelTool {
    Select,
    BlackHole,
    KerrBh,
    Star,
    Starship,
    Electron,
    Clock,
    Photon,
    PhotonBeam,
    Galaxy,
    FieldZone,
    Probe,
    Velocity, // I: drag velocity with Shift circular-orbit snap
    Force,    // F: drag applied external force with Shift axis-lock
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelSelection {
    None,
    Body(u64),
    Photon(u64),
    Field(u64),
    Probe(u64),
}

pub struct RelativityViewState {
    pub cam_x: f64,
    pub cam_y: f64,
    pub scale: f64, // logical points per length unit
    pub show_grid: bool,
    pub show_trails: bool,
    pub show_vectors: bool,
    pub show_labels: bool,
    pub tool: RelTool,
    pub selection: RelSelection,
    pub drag_start_world: Option<(f64, f64)>,
    pub drag_target_start: Option<(RelSelection, f64, f64)>,
}

impl Default for RelativityViewState {
    fn default() -> Self {
        Self {
            cam_x: 0.0,
            cam_y: 0.0,
            scale: 28.0,
            show_grid: true,
            show_trails: true,
            show_vectors: true,
            show_labels: true,
            tool: RelTool::Select,
            selection: RelSelection::None,
            drag_start_world: None,
            drag_target_start: None,
        }
    }
}

impl RelativityViewState {
    pub fn world_to_screen(&self, rect: Rect, wx: f64, wy: f64) -> Pos2 {
        let cx = rect.center().x as f64;
        let cy = rect.center().y as f64;
        Pos2::new(
            (cx + (wx - self.cam_x) * self.scale) as f32,
            (cy - (wy - self.cam_y) * self.scale) as f32,
        )
    }

    pub fn screen_to_world(&self, rect: Rect, pos: Pos2) -> (f64, f64) {
        let cx = rect.center().x as f64;
        let cy = rect.center().y as f64;
        (
            self.cam_x + (pos.x as f64 - cx) / self.scale,
            self.cam_y - (pos.y as f64 - cy) / self.scale,
        )
    }

    pub fn auto_fit(&mut self, world: &RelativisticWorld, rect: Rect) {
        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for b in &world.bodies {
            if !b.alive {
                continue;
            }
            let r = b.radius.max(1.2);
            min_x = min_x.min(b.x - r);
            max_x = max_x.max(b.x + r);
            min_y = min_y.min(b.y - r);
            max_y = max_y.max(b.y + r);
        }
        for ph in &world.photons {
            min_x = min_x.min(ph.x - 1.0);
            max_x = max_x.max(ph.x + 1.0);
            min_y = min_y.min(ph.y - 1.0);
            max_y = max_y.max(ph.y + 1.0);
        }
        for fz in &world.fields {
            min_x = min_x.min(fz.x - fz.width * 0.5);
            max_x = max_x.max(fz.x + fz.width * 0.5);
            min_y = min_y.min(fz.y - fz.height * 0.5);
            max_y = max_y.max(fz.y + fz.height * 0.5);
        }
        for pr in &world.probes {
            min_x = min_x.min(pr.x - 1.0);
            max_x = max_x.max(pr.x + 1.0);
            min_y = min_y.min(pr.y - 1.0);
            max_y = max_y.max(pr.y + 1.0);
        }
        if !min_x.is_finite() {
            self.cam_x = 0.0;
            self.cam_y = 0.0;
            self.scale = 28.0;
            return;
        }
        let span_x = (max_x - min_x).max(12.0);
        let span_y = (max_y - min_y).max(9.0);
        self.cam_x = 0.5 * (min_x + max_x);
        self.cam_y = 0.5 * (min_y + max_y);
        let sx = (rect.width() as f64 * 0.72) / span_x;
        let sy = (rect.height() as f64 * 0.72) / span_y;
        self.scale = sx.min(sy).clamp(6.0, 90.0);
    }

    pub fn render_and_interact(
        &mut self,
        ui: &mut egui::Ui,
        world: &mut RelativisticWorld,
        palette: ThemePalette,
        lang: Lang,
        inspector_open: bool,
        snap_enabled: bool,
        snap_step: f64,
    ) -> bool {
        let mut mutated = false;
        let available = ui.available_size();
        let (rect, resp) = ui.allocate_exact_size(available, Sense::click_and_drag());
        let ppp = ui.ctx().pixels_per_point();

        // 1. Real-Time WebGPU WGSL Curved Spacetime / Kerr Ergosphere / 2.5PN GW / FLRW Shader!
        let mode_str = world.effective_physics_mode().to_string();
        let mode_id = match mode_str.as_str() {
            "gr_schwarzschild" => 0.0,
            "gr_kerr" => 1.0,
            "gr_binary_gw" => 2.0,
            "sr_kinematics" => 3.0,
            "cosmology_flrw" => 4.0,
            _ => 3.0,
        };
        let bhs: Vec<&RelativisticBody> = world
            .bodies
            .iter()
            .filter(|b| b.alive && b.role == "black_hole" && b.r_s > 0.0)
            .collect();
        let bh1 = bhs
            .first()
            .map(|b| [b.x as f32, b.y as f32, b.r_s as f32, b.spin_a as f32])
            .unwrap_or([0.0; 4]);
        let bh2 = bhs
            .get(1)
            .map(|b| [b.x as f32, b.y as f32, b.r_s as f32, 1.0])
            .unwrap_or([0.0; 4]);
        let gw_phi = if bhs.len() >= 2 {
            (bhs[0].y - bhs[1].y).atan2(bhs[0].x - bhs[1].x) as f32
        } else {
            0.0
        };

        let axis_rgb = color32_to_rgba_f32(palette.axis_tint);
        let uniforms = SpacetimeUniforms {
            viewport: [
                rect.min.x * ppp,
                rect.min.y * ppp,
                rect.width() * ppp,
                rect.height() * ppp,
            ],
            camera: [
                self.cam_x as f32,
                self.cam_y as f32,
                (self.scale as f32) * ppp,
                world.time as f32,
            ],
            bg_color: color32_to_rgba_f32(palette.bg_canvas),
            grid_color: color32_to_rgba_f32(palette.grid),
            accent_color: color32_to_rgba_f32(palette.accent),
            style_params: [palette.shader_style, axis_rgb[0], axis_rgb[1], axis_rgb[2]],
            bh1,
            bh2,
            gw_params: [
                world.gw_freq as f32,
                world.gw_strain_plus as f32,
                gw_phi,
                if world.gw_merged { 1.0 } else { 0.0 },
            ],
            cosmo_params: [
                world.scale_factor_a as f32,
                world.hubble_h as f32,
                world.decel_q as f32,
                world.cosmology_c() as f32,
            ],
            mode_flags: [
                mode_id,
                if self.show_grid { 1.0 } else { 0.0 },
                world.magnetic_bz as f32,
                world.electric_x.hypot(world.electric_y) as f32,
            ],
        };

        let painter = ui.painter_at(rect);
        painter.add(egui_wgpu::Callback::new_paint_callback(
            rect,
            SpacetimeShaderCallback { uniforms },
        ));

        // 1b. Crisp Cartesian axis numbers in flat Minkowski Special Relativity mode
        if self.show_grid && mode_str == "sr_kinematics" {
            draw_grid_axis_labels(
                &painter,
                rect,
                self.cam_x,
                self.cam_y,
                self.scale,
                "",
                palette,
                inspector_open,
            );
        }

        // 2. Camera Zoom & Middle/Right Pan
        if resp.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll.abs() > 0.01 {
                if let Some(hp) = resp.hover_pos() {
                    let (bx, by) = self.screen_to_world(rect, hp);
                    let factor = (1.0 + scroll as f64 * 0.0018).clamp(0.8, 1.25);
                    self.scale = (self.scale * factor).clamp(2.5, 220.0);
                    let (ax, ay) = self.screen_to_world(rect, hp);
                    self.cam_x += bx - ax;
                    self.cam_y += by - ay;
                }
            }
        }
        if resp.dragged_by(egui::PointerButton::Middle) || resp.dragged_by(egui::PointerButton::Secondary) {
            let d = resp.drag_delta();
            self.cam_x -= d.x as f64 / self.scale;
            self.cam_y += d.y as f64 / self.scale;
        }

        // 3. Interactive Relativity Tools (incl. I Velocity & F External Force)
        let shift_held = ui.input(|i| i.modifiers.shift);
        let apply_snap = |wx: f64, wy: f64| -> (f64, f64) {
            if snap_enabled && !shift_held && snap_step > 1e-6 {
                ((wx / snap_step).round() * snap_step, (wy / snap_step).round() * snap_step)
            } else {
                (wx, wy)
            }
        };
        if resp.clicked_by(egui::PointerButton::Primary) {
            if let Some(sp) = resp.interact_pointer_pos() {
                let (rx, ry) = self.screen_to_world(rect, sp);
                let (wx, wy) = if self.tool == RelTool::Select {
                    (rx, ry)
                } else {
                    apply_snap(rx, ry)
                };
                mutated |= self.handle_click(world, wx, wy);
            }
        }
        if resp.drag_started_by(egui::PointerButton::Primary) {
            if let Some(sp) = resp.interact_pointer_pos() {
                let (wx, wy) = self.screen_to_world(rect, sp);
                let pad = 10.0 / self.scale;
                self.drag_start_world = Some((wx, wy));
                if self.tool == RelTool::Select {
                    if let Some(pr) = world.probes.iter().rev().find(|p| p.contains_point(wx, wy, pad)) {
                        let id = pr.id;
                        self.selection = RelSelection::Probe(id);
                        self.drag_target_start = Some((RelSelection::Probe(id), pr.x, pr.y));
                    } else if let Some(bid) = self.pick_body(world, wx, wy) {
                        self.selection = RelSelection::Body(bid);
                        let b = world.get_body_by_id(bid).unwrap();
                        self.drag_target_start = Some((RelSelection::Body(bid), b.x, b.y));
                    } else if let Some(ph) = world
                        .photons
                        .iter()
                        .rev()
                        .find(|p| !p.captured && (wx - p.x).hypot(wy - p.y) <= 0.35 + pad)
                    {
                        let pid = ph.id;
                        self.selection = RelSelection::Photon(pid);
                        self.drag_target_start = Some((RelSelection::Photon(pid), ph.x, ph.y));
                    } else if let Some(fz) = world.fields.iter().rev().find(|f| f.contains_point(wx, wy)) {
                        let fid = fz.id;
                        self.selection = RelSelection::Field(fid);
                        self.drag_target_start = Some((RelSelection::Field(fid), fz.x, fz.y));
                    } else {
                        self.drag_target_start = None;
                    }
                } else if matches!(self.tool, RelTool::Velocity | RelTool::Force) {
                    if let Some(bid) = self.pick_body(world, wx, wy) {
                        self.selection = RelSelection::Body(bid);
                    }
                }
            }
        }
        if resp.dragged_by(egui::PointerButton::Primary) {
            if let Some(sp) = resp.interact_pointer_pos() {
                let (wx, wy) = self.screen_to_world(rect, sp);
                if self.tool == RelTool::Select {
                    if let (Some((ox, oy)), Some((target, sx, sy))) = (self.drag_start_world, self.drag_target_start) {
                        let (nx, ny) = apply_snap(sx + (wx - ox), sy + (wy - oy));
                        let scale_a = world.scale_factor_a;
                        match target {
                            RelSelection::Body(bid) => {
                                let mut is_bh = false;
                                if let Some(b) = world.get_body_mut_by_id(bid) {
                                    is_bh = b.role == "black_hole";
                                    b.x = nx;
                                    b.y = ny;
                                    if b.role == "galaxy" && scale_a > 0.0 {
                                        b.comoving_x = b.x / scale_a;
                                        b.comoving_y = b.y / scale_a;
                                    }
                                }
                                world.sync_gr_state_from_cartesian(if is_bh { None } else { Some(bid) });
                                mutated = true;
                            }
                            RelSelection::Photon(pid) => {
                                if let Some(ph) = world.get_photon_mut_by_id(pid) {
                                    ph.x = nx;
                                    ph.y = ny;
                                }
                                world.sync_photon_gr_state(pid);
                                mutated = true;
                            }
                            RelSelection::Field(fid) => {
                                if let Some(fz) = world.fields.iter_mut().find(|f| f.id == fid) {
                                    fz.x = nx;
                                    fz.y = ny;
                                    mutated = true;
                                }
                            }
                            RelSelection::Probe(pid) => {
                                if let Some(pr) = world.probes.iter_mut().find(|p| p.id == pid) {
                                    pr.x = nx;
                                    pr.y = ny;
                                    mutated = true;
                                }
                            }
                            RelSelection::None => {}
                        }
                    } else {
                        let d = resp.drag_delta();
                        self.cam_x -= d.x as f64 / self.scale;
                        self.cam_y += d.y as f64 / self.scale;
                    }
                }
            }
        }
        if resp.drag_stopped_by(egui::PointerButton::Primary) {
            if let (Some(sp), Some(_)) = (resp.interact_pointer_pos(), self.drag_start_world) {
                let (wx, wy) = self.screen_to_world(rect, sp);
                if let RelSelection::Body(bid) = self.selection {
                    if self.tool == RelTool::Velocity {
                        if let Some(b) = world.get_body_by_id(bid) {
                            let (bx, by) = (b.x, b.y);
                            let (mut vx, mut vy) = if shift_held {
                                if let Some(circ) = world.circular_orbit_velocity(bx, by, wy < by) {
                                    circ
                                } else {
                                    ((wx - bx) * 0.15, (wy - by) * 0.15)
                                }
                            } else {
                                ((wx - bx) * 0.15, (wy - by) * 0.15)
                            };
                            (vx, vy) = world.constrain_gr_velocity(bx, by, vx, vy);
                            let spd = vx.hypot(vy);
                            if spd >= world.c * 0.999 {
                                let sc = world.c * 0.995 / spd;
                                vx *= sc;
                                vy *= sc;
                            }
                            if let Some(bm) = world.get_body_mut_by_id(bid) {
                                bm.vx = vx;
                                bm.vy = vy;
                            }
                            world.sync_gr_state_from_cartesian(Some(bid));
                            mutated = true;
                        }
                    } else if self.tool == RelTool::Force {
                        if let Some(bm) = world.get_body_mut_by_id(bid) {
                            if bm.can_apply_force() {
                                let mut fx = (wx - bm.x) * 0.25;
                                let mut fy = (wy - bm.y) * 0.25;
                                if shift_held {
                                    if fx.abs() >= fy.abs() {
                                        fy = 0.0;
                                    } else {
                                        fx = 0.0;
                                    }
                                }
                                bm.force_x = fx;
                                bm.force_y = fy;
                                mutated = true;
                            }
                        }
                    }
                }
            }
            self.drag_start_world = None;
            self.drag_target_start = None;
        }

        // ==================== VECTOR OVERLAY RENDERING ====================

        // A0. Relativistic Local EM Field Zones
        for fz in &world.fields {
            if !fz.enabled {
                continue;
            }
            let sel = self.selection == RelSelection::Field(fz.id);
            let fill = if fz.ex != 0.0 || fz.ey != 0.0 {
                Color32::from_rgba_unmultiplied(250, 179, 135, 22)
            } else {
                Color32::from_rgba_unmultiplied(137, 220, 235, 20)
            };
            let sc = if sel {
                palette.accent_secondary
            } else if fz.ex != 0.0 || fz.ey != 0.0 {
                Color32::from_rgba_unmultiplied(250, 179, 135, 145)
            } else {
                Color32::from_rgba_unmultiplied(137, 220, 235, 140)
            };
            let st = Stroke::new(if sel { 2.2_f32 } else { 1.3_f32 }, sc);
            let (lbl_pos, hw, hh) = if fz.shape == "circle" {
                let c_s = self.world_to_screen(rect, fz.x, fz.y);
                let r_px = (fz.radius * self.scale) as f32;
                painter.circle(c_s, r_px, fill, st);
                (Pos2::new(c_s.x - r_px * 0.7, c_s.y - r_px + 4.0), fz.radius, fz.radius)
            } else {
                let (sa, ca) = fz.angle.sin_cos();
                let hw = fz.width * 0.5;
                let hh = fz.height * 0.5;
                let pts: Vec<Pos2> = [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)]
                    .iter()
                    .map(|&(lx, ly)| self.world_to_screen(rect, fz.x + lx * ca - ly * sa, fz.y + lx * sa + ly * ca))
                    .collect();
                let tl = pts[3];
                painter.add(Shape::convex_polygon(pts, fill, st));
                (Pos2::new(tl.x + 6.0, tl.y + 4.0), hw, hh)
            };
            let step_u = 1.4_f64.max((hw.min(hh) * 2.0) / 5.0);
            let (sa, ca) = fz.angle.sin_cos();
            let mut lx = -hw + step_u * 0.5;
            while lx < hw - 0.1 {
                let mut ly = -hh + step_u * 0.5;
                while ly < hh - 0.1 {
                    let gx = fz.x + lx * ca - ly * sa;
                    let gy = fz.y + lx * sa + ly * ca;
                    if fz.contains_point(gx, gy) {
                        let sp = self.world_to_screen(rect, gx, gy);
                        if fz.bz.abs() > 1e-4 {
                            let c_b = Color32::from_rgba_unmultiplied(137, 220, 235, 130);
                            painter.circle_stroke(sp, 4.5, Stroke::new(1.0_f32, c_b));
                            if fz.bz > 0.0 {
                                painter.circle_filled(sp, 1.6, c_b);
                            } else {
                                painter.line_segment([sp + EguiVec2::new(-2.8, -2.8), sp + EguiVec2::new(2.8, 2.8)], Stroke::new(1.0_f32, c_b));
                                painter.line_segment([sp + EguiVec2::new(-2.8, 2.8), sp + EguiVec2::new(2.8, -2.8)], Stroke::new(1.0_f32, c_b));
                            }
                        }
                        let mag = fz.ex.hypot(fz.ey);
                        if mag > 1e-4 {
                            let len_px = (7.0 + mag.min(5.0) * 1.4) as f32;
                            let d = EguiVec2::new(((fz.ex / mag) * len_px as f64) as f32, -((fz.ey / mag) * len_px as f64) as f32);
                            painter.arrow(sp - d * 0.5, d, Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(250, 179, 135, 155)));
                        }
                    }
                    ly += step_u;
                }
                lx += step_u;
            }
            painter.text(lbl_pos, Align2::LEFT_TOP, &fz.name, FontId::proportional(11.0), sc);
        }

        // A. Geodesic / Worldline Trails
        if self.show_trails {
            for b in &world.bodies {
                if !b.alive || b.trail.len() < 2 {
                    continue;
                }
                let col = parse_hex_color(&b.color, palette.accent);
                let c_trail = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 165);
                let pts: Vec<Pos2> = b
                    .trail
                    .iter()
                    .map(|&(x, y)| self.world_to_screen(rect, x, y))
                    .collect();
                painter.add(Shape::line(pts, Stroke::new(1.8_f32, c_trail)));
            }
            for ph in &world.photons {
                if ph.trail.len() < 2 {
                    continue;
                }
                let rgb = wavelength_to_rgb(ph.obs_wavelength_nm);
                let col = Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], 185);
                let pts: Vec<Pos2> = ph
                    .trail
                    .iter()
                    .map(|&(x, y)| self.world_to_screen(rect, x, y))
                    .collect();
                painter.add(Shape::line(pts, Stroke::new(1.6_f32, col)));
            }
        }

        // B. Relativistic Bodies
        for b in &world.bodies {
            if !b.alive {
                continue;
            }
            let sp = self.world_to_screen(rect, b.x, b.y);
            let sel = self.selection == RelSelection::Body(b.id);
            let col = parse_hex_color(&b.color, palette.accent);
            let r_px = ((b.radius * self.scale) as f32).clamp(4.0, 260.0);

            match b.role.as_str() {
                "black_hole" => {
                    let m = 0.5 * b.r_s;
                    let a = b.spin_a * m;
                    let r_plus = if b.spin_a.abs() > 1e-4 {
                        m + (m * m - a * a).max(0.0).sqrt()
                    } else {
                        b.r_s
                    };
                    let rp_px = ((r_plus * self.scale) as f32).max(8.0);
                    // Accretion halo + pure event horizon void
                    painter.circle_stroke(sp, rp_px + 4.0, Stroke::new(4.5_f32, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 70)));
                    painter.circle_filled(sp, rp_px, Color32::from_rgb(3, 4, 10));
                    painter.circle_stroke(sp, rp_px, Stroke::new(if sel { 2.8_f32 } else { 1.8_f32 }, if sel { Color32::WHITE } else { col }));
                    if b.spin_a.abs() > 1e-4 {
                        let lbl = format!("a*={:+.2}", b.spin_a);
                        painter.text(sp, Align2::CENTER_CENTER, lbl, FontId::proportional(11.0), Color32::from_rgb(216, 180, 254));
                    }
                }
                "starship" => {
                    // Real-time Lorentz length contraction L = L_0 / gamma along direction of motion!
                    let spd = b.speed();
                    let ang = if spd > 1e-4 { b.vy.atan2(b.vx) } else { 0.0 };
                    let gamma = b.gamma.max(1.0);
                    let half_l = (r_px * 1.35) / (gamma as f32).min(6.0);
                    let half_w = r_px * 0.72;
                    let (sa, ca) = (ang as f32).sin_cos();
                    let rot = |lx: f32, ly: f32| -> Pos2 {
                        Pos2::new(sp.x + lx * ca - ly * sa, sp.y - (lx * sa + ly * ca))
                    };
                    let ship_pts = vec![
                        rot(half_l, 0.0),
                        rot(-half_l, half_w),
                        rot(-half_l * 0.55, 0.0),
                        rot(-half_l, -half_w),
                    ];
                    painter.add(Shape::convex_polygon(ship_pts, col, Stroke::new(if sel { 2.4_f32 } else { 1.4_f32 }, Color32::WHITE)));
                }
                "clock" => {
                    painter.circle(sp, r_px.max(10.0), palette.surface, Stroke::new(2.0_f32, col));
                    let hand_ang = (b.proper_time * 1.4) as f32;
                    let hand = EguiVec2::new(hand_ang.sin(), -hand_ang.cos()) * (r_px.max(10.0) * 0.68);
                    painter.line_segment([sp, sp + hand], Stroke::new(2.0_f32, palette.text));
                    if self.show_labels {
                        painter.text(
                            Pos2::new(sp.x, sp.y + r_px.max(10.0) + 4.0),
                            Align2::CENTER_TOP,
                            format!("τ={:.2}", b.proper_time),
                            FontId::monospace(10.5),
                            col,
                        );
                    }
                }
                "galaxy" => {
                    // Redshift / Blueshift Hubble color coding
                    let z = b.redshift_z;
                    let g_col = if z > 0.15 {
                        Color32::from_rgb(251, 113, 133)
                    } else if z < -0.15 {
                        Color32::from_rgb(56, 217, 245)
                    } else {
                        col
                    };
                    painter.circle_filled(sp, (r_px * 1.5).clamp(4.0, 14.0), Color32::from_rgba_unmultiplied(g_col.r(), g_col.g(), g_col.b(), 55));
                    painter.circle_filled(sp, r_px.clamp(3.0, 8.0), g_col);
                    if self.show_vectors && b.speed() > 0.02 {
                        let tip = self.world_to_screen(rect, b.x + b.vx * 1.8, b.y + b.vy * 1.8);
                        painter.arrow(sp, tip - sp, Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(g_col.r(), g_col.g(), g_col.b(), 150)));
                    }
                }
                _ => {
                    // Stars, particles, electrons, Newtonian references
                    painter.circle_filled(sp, r_px * 1.65, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 42));
                    painter.circle(
                        sp,
                        r_px,
                        col,
                        Stroke::new(if sel { 2.5_f32 } else { 1.3_f32 }, if sel { Color32::WHITE } else { col }),
                    );
                }
            }

            // Velocity & Applied External Force Vectors
            if self.show_vectors && !b.fixed && b.role != "galaxy" && b.role != "black_hole" {
                let spd = b.speed();
                if spd > 1e-3 {
                    let v_len = (spd / world.c).min(1.5) * 2.2;
                    let tip = self.world_to_screen(rect, b.x + (b.vx / spd) * v_len, b.y + (b.vy / spd) * v_len);
                    painter.arrow(sp, tip - sp, Stroke::new(1.6_f32, palette.accent_secondary));
                }
                if b.force_x != 0.0 || b.force_y != 0.0 {
                    let tip = self.world_to_screen(rect, b.x + b.force_x * 2.5, b.y + b.force_y * 2.5);
                    painter.arrow(sp, tip - sp, Stroke::new(2.0_f32, palette.danger));
                }
            }
        }

        // C. Photons
        for ph in &world.photons {
            if ph.captured {
                continue;
            }
            let sp = self.world_to_screen(rect, ph.x, ph.y);
            let rgb = wavelength_to_rgb(ph.obs_wavelength_nm);
            let col = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
            painter.circle_filled(sp, 7.5, Color32::from_rgba_unmultiplied(rgb[0], rgb[1], rgb[2], 65));
            painter.circle_filled(sp, 3.6, Color32::WHITE);
            painter.circle_stroke(sp, 4.5, Stroke::new(1.5_f32, col));
        }

        // C2. Spacetime Metric / Field Probes
        for pr in &world.probes {
            let sp = self.world_to_screen(rect, pr.x, pr.y);
            let sel = self.selection == RelSelection::Probe(pr.id);
            let col = if sel { Color32::WHITE } else { palette.accent_secondary };
            painter.circle_stroke(sp, 7.5, Stroke::new(1.6_f32, col));
            painter.line_segment([sp + EguiVec2::new(-11.0, 0.0), sp + EguiVec2::new(11.0, 0.0)], Stroke::new(1.2_f32, col));
            painter.line_segment([sp + EguiVec2::new(0.0, -11.0), sp + EguiVec2::new(0.0, 11.0)], Stroke::new(1.2_f32, col));
            let rd = world.sample_rel_probe(pr.x, pr.y);
            let lbl = if mode_str == "gr_schwarzschild" || mode_str == "gr_kerr" {
                if rd.inside_horizon {
                    "视界内部 (r ≤ r+)".to_string()
                } else {
                    format!("r={:.2} α={:.3} z={:+.3}", rd.r, rd.lapse, rd.redshift_z)
                }
            } else if mode_str == "cosmology_flrw" {
                format!("v_H={:.3} χ={:.2}", rd.hubble_v, rd.comoving_r)
            } else {
                format!("B={:+.2} E=({:+.1},{:+.1})", rd.bz, rd.ex, rd.ey)
            };
            draw_canvas_pill(
                &painter,
                Pos2::new(sp.x + 12.0, sp.y - 14.0),
                &lbl,
                FontId::monospace(10.0),
                palette.text,
                Some(palette.accent_secondary),
                palette,
            );
        }

        // D. Interactive Velocity / Force Drag Preview Arrow
        if let (Some(hp), Some(_)) = (resp.interact_pointer_pos(), self.drag_start_world) {
            if matches!(self.tool, RelTool::Velocity | RelTool::Force) {
                if let RelSelection::Body(bid) = self.selection {
                    if let Some(b) = world.get_body_by_id(bid) {
                        let sp = self.world_to_screen(rect, b.x, b.y);
                        let col = if self.tool == RelTool::Velocity {
                            Color32::from_rgb(56, 217, 245)
                        } else {
                            Color32::from_rgb(251, 113, 133)
                        };
                        painter.arrow(sp, hp - sp, Stroke::new(2.5_f32, col));
                    }
                }
            }
        }

        // D2. Subtle non-blocking Empty Relativity Sandbox guide card (clear of axis ticks)
        if world.bodies.is_empty()
            && world.photons.is_empty()
            && world.fields.is_empty()
            && world.probes.is_empty()
        {
            let vis_cx = if inspector_open {
                rect.center().x - 100.0
            } else {
                rect.center().x
            };
            let title = lang.pick(
                "空白相对论时空沙盒 · 从左侧放置黑洞、恒星、星舰、光子或共动星系",
                "Blank Relativity Sandbox · Place BHs, stars, starships, photons or galaxies",
            );
            let sub_txt = lang.pick(
                "自动识别 SR / 史瓦西 / 克尔 / 双黑洞引力波 / FLRW，按 Ctrl+S 保存模型",
                "Auto-detects SR / Schwarzschild / Kerr / Binary GW / FLRW · Ctrl+S to save",
            );
            let f1 = FontId::proportional(13.0);
            let f2 = FontId::proportional(11.0);
            let w1 = painter.layout_no_wrap(title.to_string(), f1.clone(), palette.text).size().x;
            let w2 = painter.layout_no_wrap(sub_txt.to_string(), f2.clone(), palette.text_muted).size().x;
            let box_w = w1.max(w2) + 34.0;
            let card = Rect::from_center_size(
                Pos2::new(vis_cx, rect.min.y + 120.0),
                EguiVec2::new(box_w, 56.0),
            );
            let bg = Color32::from_rgba_unmultiplied(
                palette.glass_bg.r(),
                palette.glass_bg.g(),
                palette.glass_bg.b(),
                if palette.dark { 205 } else { 225 },
            );
            painter.rect(card, palette.card_rounding, bg, Stroke::new(1.0_f32, palette.hairline_soft));
            painter.text(
                Pos2::new(card.center().x, card.min.y + 19.0),
                Align2::CENTER_CENTER,
                title,
                f1,
                palette.text_secondary,
            );
            painter.text(
                Pos2::new(card.center().x, card.min.y + 39.0),
                Align2::CENTER_CENTER,
                sub_txt,
                f2,
                palette.text_muted,
            );
        }

        // E. Frosted-Glass Relativity Mode & Precision HUD Pill (clear of top bar & left vertical dock)
        let mode_label = match mode_str.as_str() {
            "gr_schwarzschild" => lang.pick("史瓦西弯曲时空 · DOPRI5 (1e-13) WebGPU", "Schwarzschild GR · DOPRI5 (1e-13) WebGPU"),
            "gr_kerr" => lang.pick("克尔自旋黑洞能层 · DOPRI5 (1e-13) WebGPU", "Kerr Spinning BH · DOPRI5 (1e-13) WebGPU"),
            "gr_binary_gw" => lang.pick("双黑洞 2.5PN 引力波场 · DOPRI5 WebGPU", "Binary BH 2.5PN GW · DOPRI5 WebGPU"),
            "cosmology_flrw" => lang.pick("FLRW 弯曲宇宙膨胀 · DOPRI5 WebGPU", "Curved FLRW Cosmology · DOPRI5 WebGPU"),
            _ => lang.pick("狭义相对论四维动量 · 解析/DOPRI5 WebGPU", "Special Relativity · Analytic/DOPRI5 WebGPU"),
        };
        let badge_rect = draw_canvas_pill(
            &painter,
            Pos2::new(rect.min.x + 70.0, rect.min.y + 66.0),
            mode_label,
            FontId::proportional(11.2),
            palette.text_secondary,
            Some(palette.accent),
            palette,
        );
        if let Some(issue) = world.scene_issue() {
            if issue != "empty" {
                let msg = match issue {
                    "static_limit" => lang.pick("警告: 静置时钟不能位于黑洞视界/静界 r ≤ r_s 内", "Warning: Static clock cannot exist inside r ≤ r_s"),
                    "galaxies_only" => lang.pick("警告: 宇宙学模式仅支持共动星系", "Warning: FLRW mode supports galaxies only"),
                    "wrong_galaxy" => lang.pick("警告: 非宇宙学模式不能混入共动星系", "Warning: Galaxies require FLRW cosmology mode"),
                    "binary_only" => lang.pick("警告: 双黑洞引力波模式需放置两颗可动黑洞", "Warning: Binary GW mode requires 2 movable BHs"),
                    "single_bh" => lang.pick("警告: 单中心广义相对论需恰好一颗固定中心黑洞", "Warning: Single-center GR needs 1 fixed central BH"),
                    "setup_binary" => lang.pick("提示: 点击右侧“设为精确圆轨道双黑洞”以启用 2.5PN 引力波", "Tip: Click 'Set Circular Binary' for 2.5PN GW"),
                    "cosmo_limit" => lang.pick("提示: 宇宙尺度因子已达演化边界 (大挤压/极值)", "Note: Cosmological scale factor reached limit"),
                    _ => lang.pick("当前场景配置超出物理模式约束", "Current scene violates physical mode constraints"),
                };
                draw_canvas_pill(
                    &painter,
                    Pos2::new(rect.min.x + 70.0, badge_rect.max.y + 6.0),
                    msg,
                    FontId::proportional(11.0),
                    palette.danger,
                    Some(palette.danger),
                    palette,
                );
            }
        }

        // F. Minimal Relativistic Scale Bar & Live Coordinate HUD (bottom-left of canvas)
        let (hx, hy) = resp
            .hover_pos()
            .map(|p| self.screen_to_world(rect, p))
            .unwrap_or((self.cam_x, self.cam_y));
        draw_minimal_scale_hud(&painter, rect, hx, hy, self.scale, &world.length_unit, palette);

        // G. Sleek Floating Hover Relativistic Tooltip
        if let Some(hp) = resp.hover_pos() {
            let (wx, wy) = self.screen_to_world(rect, hp);
            if let Some(bid) = self.pick_body(world, wx, wy) {
                if let Some(b) = world.get_body_by_id(bid) {
                    let tip = format!(
                        "{}  ·  β = {:.3}c  ·  γ = {:.3}  ·  τ = {:.2}",
                        b.name,
                        b.speed() / world.c,
                        b.gamma,
                        b.proper_time
                    );
                    let tpos = Pos2::new((hp.x + 14.0).min(rect.max.x - 260.0), (hp.y - 30.0).max(rect.min.y + 64.0));
                    draw_canvas_pill(
                        &painter,
                        tpos,
                        &tip,
                        FontId::proportional(11.0),
                        palette.text,
                        None,
                        palette,
                    );
                }
            }
        }

        let _ = TAU;
        mutated
    }

    fn pick_body(&self, world: &RelativisticWorld, wx: f64, wy: f64) -> Option<u64> {
        let pad = 12.0 / self.scale;
        for b in world.bodies.iter().rev() {
            if !b.alive {
                continue;
            }
            if (wx - b.x).hypot(wy - b.y) <= b.radius + pad {
                return Some(b.id);
            }
        }
        None
    }

    fn handle_click(&mut self, world: &mut RelativisticWorld, wx: f64, wy: f64) -> bool {
        let pad = 10.0 / self.scale;
        match self.tool {
            RelTool::Select => {
                for pr in world.probes.iter().rev() {
                    if pr.contains_point(wx, wy, pad) {
                        self.selection = RelSelection::Probe(pr.id);
                        return false;
                    }
                }
                if let Some(bid) = self.pick_body(world, wx, wy) {
                    self.selection = RelSelection::Body(bid);
                    return false;
                }
                for ph in world.photons.iter().rev() {
                    if !ph.captured && (wx - ph.x).hypot(wy - ph.y) <= 0.35 + pad {
                        self.selection = RelSelection::Photon(ph.id);
                        return false;
                    }
                }
                for fz in world.fields.iter().rev() {
                    if fz.contains_point(wx, wy) {
                        self.selection = RelSelection::Field(fz.id);
                        return false;
                    }
                }
                self.selection = RelSelection::None;
                false
            }
            RelTool::BlackHole => {
                let r_s = 1.0_f64;
                let rest_mass = r_s * world.c * world.c / (2.0 * world.g_const);
                let id = world.add_body(RelativisticBody {
                    name: format!("史瓦西黑洞_{}", world.next_id),
                    role: "black_hole".into(),
                    fixed: true,
                    x: wx,
                    y: wy,
                    r_s,
                    radius: r_s,
                    rest_mass,
                    color: "#f5a623".into(),
                    ..Default::default()
                });
                self.selection = RelSelection::Body(id);
                true
            }
            RelTool::KerrBh => {
                let r_s = 2.0_f64;
                let rest_mass = r_s * world.c * world.c / (2.0 * world.g_const);
                let id = world.add_body(RelativisticBody {
                    name: format!("克尔黑洞_{}", world.next_id),
                    role: "black_hole".into(),
                    fixed: true,
                    x: wx,
                    y: wy,
                    r_s,
                    spin_a: 0.92,
                    radius: r_s,
                    rest_mass,
                    color: "#a855f7".into(),
                    ..Default::default()
                });
                self.selection = RelSelection::Body(id);
                true
            }
            RelTool::Star => {
                let (vx, vy) = world.circular_orbit_velocity(wx, wy, false).unwrap_or((0.0, 0.25));
                let id = world.add_body(RelativisticBody {
                    name: format!("恒星探测器_{}", world.next_id),
                    role: "star".into(),
                    x: wx,
                    y: wy,
                    vx,
                    vy,
                    radius: 0.28,
                    color: "#f5a623".into(),
                    ..Default::default()
                });
                self.selection = RelSelection::Body(id);
                true
            }
            RelTool::Starship => {
                let id = world.add_body(RelativisticBody {
                    name: format!("相对论星舰_{}", world.next_id),
                    role: "starship".into(),
                    x: wx,
                    y: wy,
                    vx: 0.75,
                    radius: 0.42,
                    color: "#38d9f5".into(),
                    ..Default::default()
                });
                self.selection = RelSelection::Body(id);
                true
            }
            RelTool::Electron => {
                let id = world.add_body(RelativisticBody {
                    name: format!("自由电子_{}", world.next_id),
                    role: "electron".into(),
                    x: wx,
                    y: wy,
                    radius: 0.30,
                    charge: -1.0,
                    color: "#38d9f5".into(),
                    ..Default::default()
                });
                self.selection = RelSelection::Body(id);
                true
            }
            RelTool::Clock => {
                let id = world.add_body(RelativisticBody {
                    name: format!("原子钟_{}", world.next_id),
                    role: "clock".into(),
                    fixed: true,
                    x: wx,
                    y: wy,
                    radius: 0.30,
                    color: "#34d399".into(),
                    ..Default::default()
                });
                self.selection = RelSelection::Body(id);
                true
            }
            RelTool::Photon => {
                let id = world.add_photon(RelativisticPhoton {
                    name: format!("光子_{}", world.next_id),
                    x: wx,
                    y: wy,
                    kx: 1.0,
                    ky: 0.0,
                    wavelength_nm: 530.0,
                    obs_wavelength_nm: 530.0,
                    ..Default::default()
                });
                self.selection = RelSelection::Photon(id);
                true
            }
            RelTool::PhotonBeam => {
                let mut last_id = 0u64;
                let spacing = 1.35_f64;
                for k in -3_i32..=3_i32 {
                    let yk = wy + (k as f64) * spacing;
                    let lam = 440.0 + ((k + 3) as f64) * 42.0;
                    last_id = world.add_photon(RelativisticPhoton {
                        name: format!("光束_{}", world.next_id),
                        x: wx,
                        y: yk,
                        kx: 1.0,
                        ky: 0.0,
                        wavelength_nm: lam,
                        obs_wavelength_nm: lam,
                        ..Default::default()
                    });
                }
                if last_id > 0 {
                    self.selection = RelSelection::Photon(last_id);
                }
                true
            }
            RelTool::FieldZone => {
                let id = world.add_field(RelFieldZone {
                    name: format!("相对论电磁场_{}", world.next_id),
                    x: wx,
                    y: wy,
                    width: 6.0,
                    height: 5.0,
                    bz: 1.5,
                    ..Default::default()
                });
                self.selection = RelSelection::Field(id);
                true
            }
            RelTool::Probe => {
                let id = world.add_probe(RelProbe {
                    name: format!("时空探针_{}", world.next_id),
                    x: wx,
                    y: wy,
                    ..Default::default()
                });
                self.selection = RelSelection::Probe(id);
                true
            }
            RelTool::Galaxy => {
                let a = world.scale_factor_a.max(0.08);
                let id = world.add_body(RelativisticBody {
                    name: format!("共动星系_{}", world.next_id),
                    role: "galaxy".into(),
                    x: wx,
                    y: wy,
                    comoving_x: wx / a,
                    comoving_y: wy / a,
                    radius: 0.24,
                    color: "#f5a623".into(),
                    ..Default::default()
                });
                world.sync_cosmology(None);
                self.selection = RelSelection::Body(id);
                true
            }
            RelTool::Velocity | RelTool::Force => false,
        }
    }
}
