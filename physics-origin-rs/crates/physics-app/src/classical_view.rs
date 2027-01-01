//! Interactive Classical CAD 2D Viewport + Real-Time WebGPU Wave/Fluid Shader Backdrop.

use crate::gpu_renderer::{WaveShaderCallback, WaveUniforms};
use crate::i18n::Lang;
use crate::theme::{
    color32_to_rgba_f32, draw_canvas_pill, draw_grid_axis_labels, draw_minimal_scale_hud,
    parse_hex_color, ThemeChrome, ThemeKind, ThemePalette,
};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2 as EguiVec2};
use eframe::egui_wgpu;
use physics_core::constraints::{
    Constraint, DistanceJoint, GearJoint, PinJoint, PrismaticJoint, PulleyJoint, SpringJoint,
    WeldJoint,
};
use physics_core::optics::{get_lens_spec, trace_world_rays, LensKind, RaySource};
use physics_core::sensors::{AbsorberSink, FieldProbe, ParticleEmitter, Photogate};
use physics_core::{BodyType, ExternalForce, FieldZone, PhysicsWorld, RigidBody, ShapeKind, Vec2};
use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassicalTool {
    Select,
    Box,
    Circle,
    Particle,
    Polygon,
    Wedge,
    Arc,
    Conveyor,
    FieldZone,
    WindField,
    CentralField,
    RaySource,
    Emitter,
    GasGrid,
    Absorber,
    Photogate,
    Probe,
    Pin,
    Rod,
    Rope,
    Spring,
    Pulley,
    Prismatic,
    Weld,
    Gear,
    Velocity,
    Force,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassicalSelection {
    None,
    Body(u64),
    Constraint(u64),
    Field(u64),
    RaySource(u64),
    Emitter(u64),
    Absorber(u64),
    Photogate(u64),
    Probe(u64),
}

pub struct ClassicalViewState {
    pub cam_x: f64,
    pub cam_y: f64,
    pub scale: f64, // logical points per meter
    pub show_grid: bool,
    pub show_trails: bool,
    pub show_velocity: bool,
    pub show_forces: bool,
    pub show_com: bool,
    pub tool: ClassicalTool,
    pub selection: ClassicalSelection,
    pub drag_origin_world: Option<Vec2>,
    pub drag_target_start: Option<(ClassicalSelection, Vec2)>,
    pub joint_first_pick: Option<(Option<u64>, Vec2)>,
}

impl Default for ClassicalViewState {
    fn default() -> Self {
        Self {
            cam_x: 0.0,
            cam_y: 2.4,
            scale: 56.0,
            show_grid: true,
            show_trails: true,
            show_velocity: true,
            show_forces: false,
            show_com: false,
            tool: ClassicalTool::Select,
            selection: ClassicalSelection::None,
            drag_origin_world: None,
            drag_target_start: None,
            joint_first_pick: None,
        }
    }
}

impl ClassicalViewState {
    pub fn world_to_screen(&self, rect: Rect, wx: f64, wy: f64) -> Pos2 {
        let cx = rect.center().x as f64;
        let cy = rect.center().y as f64;
        Pos2::new(
            (cx + (wx - self.cam_x) * self.scale) as f32,
            (cy - (wy - self.cam_y) * self.scale) as f32,
        )
    }

    pub fn screen_to_world(&self, rect: Rect, pos: Pos2) -> Vec2 {
        let cx = rect.center().x as f64;
        let cy = rect.center().y as f64;
        Vec2::new(
            self.cam_x + (pos.x as f64 - cx) / self.scale,
            self.cam_y - (pos.y as f64 - cy) / self.scale,
        )
    }

    pub fn auto_fit(&mut self, world: &PhysicsWorld, rect: Rect) {
        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for b in &world.bodies {
            min_x = min_x.min(b.aabb_min_x);
            max_x = max_x.max(b.aabb_max_x);
            min_y = min_y.min(b.aabb_min_y);
            max_y = max_y.max(b.aabb_max_y);
        }
        for f in &world.fields {
            min_x = min_x.min(f.x - f.width * 0.5);
            max_x = max_x.max(f.x + f.width * 0.5);
            min_y = min_y.min(f.y - f.height * 0.5);
            max_y = max_y.max(f.y + f.height * 0.5);
        }
        for r in &world.ray_sources {
            min_x = min_x.min(r.x - 1.0);
            max_x = max_x.max(r.x + 1.0);
            min_y = min_y.min(r.y - 1.0);
            max_y = max_y.max(r.y + 1.0);
        }
        for em in &world.emitters {
            min_x = min_x.min(em.x - 1.0);
            max_x = max_x.max(em.x + 1.0);
            min_y = min_y.min(em.y - 1.0);
            max_y = max_y.max(em.y + 1.0);
        }
        for ab in &world.absorbers {
            min_x = min_x.min(ab.x - ab.width * 0.5 - 0.5);
            max_x = max_x.max(ab.x + ab.width * 0.5 + 0.5);
            min_y = min_y.min(ab.y - ab.height * 0.5 - 0.5);
            max_y = max_y.max(ab.y + ab.height * 0.5 + 0.5);
        }
        for pg in &world.photogates {
            min_x = min_x.min(pg.x - 1.0);
            max_x = max_x.max(pg.x + 1.0);
            min_y = min_y.min(pg.y - pg.length * 0.5);
            max_y = max_y.max(pg.y + pg.length * 0.5);
        }
        for pr in &world.probes {
            min_x = min_x.min(pr.x - 1.0);
            max_x = max_x.max(pr.x + 1.0);
            min_y = min_y.min(pr.y - 1.0);
            max_y = max_y.max(pr.y + 1.0);
        }
        if !min_x.is_finite() {
            self.cam_x = 0.0;
            self.cam_y = 2.4;
            self.scale = 56.0;
            return;
        }
        let span_x = (max_x - min_x).max(6.0);
        let span_y = (max_y - min_y).max(4.5);
        self.cam_x = 0.5 * (min_x + max_x);
        self.cam_y = 0.5 * (min_y + max_y);
        let sx = (rect.width() as f64 * 0.80) / span_x;
        let sy = (rect.height() as f64 * 0.78) / span_y;
        self.scale = sx.min(sy).clamp(14.0, 140.0);
    }

    pub fn render_and_interact(
        &mut self,
        ui: &mut egui::Ui,
        world: &mut PhysicsWorld,
        palette: ThemePalette,
        lang: Lang,
        is_running: bool,
        inspector_open: bool,
        snap_enabled: bool,
        snap_step: f64,
    ) -> bool {
        let mut mutated = false;
        let available = ui.available_size();
        let (rect, resp) = ui.allocate_exact_size(available, Sense::click_and_drag());
        let ppp = ui.ctx().pixels_per_point();
        let shift_held = ui.input(|i| i.modifiers.shift);
        let apply_snap = |v: Vec2| -> Vec2 {
            if snap_enabled && !shift_held && snap_step > 1e-6 {
                Vec2::new(
                    (v.x / snap_step).round() * snap_step,
                    (v.y / snap_step).round() * snap_step,
                )
            } else {
                v
            }
        };

        // 1. Real-time WebGPU WGSL Wave Interference / Hydrostatic Fluid / Grid Shader Backdrop
        let mut emitters_pos = [[0.0_f32; 4]; 8];
        let mut emitters_vel = [[0.0_f32; 4]; 8];
        let mut n_emit = 0usize;
        for b in &world.bodies {
            if b.wave_emitter && n_emit < 8 {
                emitters_pos[n_emit] = [
                    b.x as f32,
                    b.y as f32,
                    b.wave_speed as f32,
                    b.wave_freq as f32,
                ];
                emitters_vel[n_emit] = [
                    b.vx as f32,
                    b.vy as f32,
                    b.wave_phase_deg.to_radians() as f32,
                    1.0,
                ];
                n_emit += 1;
            }
        }
        let axis_rgb = color32_to_rgba_f32(palette.axis_tint);
        let uniforms = WaveUniforms {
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
            style_params: [palette.shader_style, axis_rgb[0], axis_rgb[1], axis_rgb[2]],
            fluid_params: [
                if world.buoyancy_enabled { 1.0 } else { 0.0 },
                world.fluid_level_y as f32,
                if self.show_grid { 1.0 } else { 0.0 },
                n_emit as f32,
            ],
            emitters_pos,
            emitters_vel,
        };
        let painter = ui.painter_at(rect);
        painter.add(egui_wgpu::Callback::new_paint_callback(
            rect,
            WaveShaderCallback { uniforms },
        ));

        // 1b. Crisp Coordinate Grid Axis Tick Labels
        if self.show_grid {
            draw_grid_axis_labels(
                &painter,
                rect,
                self.cam_x,
                self.cam_y,
                self.scale,
                "m",
                palette,
                inspector_open,
            );
        }

        // 2. Camera Zoom & Middle/Right Pan
        if resp.hovered() {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            if scroll.abs() > 0.01 {
                if let Some(hp) = resp.hover_pos() {
                    let before = self.screen_to_world(rect, hp);
                    let factor = (1.0 + scroll as f64 * 0.0018).clamp(0.8, 1.25);
                    self.scale = (self.scale * factor).clamp(8.0, 280.0);
                    let after = self.screen_to_world(rect, hp);
                    self.cam_x += before.x - after.x;
                    self.cam_y += before.y - after.y;
                }
            }
        }
        if resp.dragged_by(egui::PointerButton::Middle) || resp.dragged_by(egui::PointerButton::Secondary) {
            let d = resp.drag_delta();
            self.cam_x -= d.x as f64 / self.scale;
            self.cam_y += d.y as f64 / self.scale;
        }

        // Cancel 2-click joint placement on Right-Click
        if resp.clicked_by(egui::PointerButton::Secondary) && self.joint_first_pick.is_some() {
            self.joint_first_pick = None;
        }

        // 3. Interactive Left-Mouse CAD Tools
        if resp.clicked_by(egui::PointerButton::Primary) {
            if let Some(sp) = resp.interact_pointer_pos() {
                let raw_wp = self.screen_to_world(rect, sp);
                let wp = if self.tool == ClassicalTool::Select {
                    raw_wp
                } else {
                    apply_snap(raw_wp)
                };
                mutated |= self.handle_primary_click(world, wp, is_running);
            }
        }
        if resp.drag_started_by(egui::PointerButton::Primary) {
            if let Some(sp) = resp.interact_pointer_pos() {
                let wp = self.screen_to_world(rect, sp);
                let margin = 10.0 / self.scale;
                self.drag_origin_world = Some(wp);
                if self.tool == ClassicalTool::Select {
                    if let Some(pr) = world.probes.iter().rev().find(|p| p.contains_point(wp.x, wp.y, margin)) {
                        let id = pr.id;
                        self.selection = ClassicalSelection::Probe(id);
                        self.drag_target_start = Some((ClassicalSelection::Probe(id), Vec2::new(pr.x, pr.y)));
                    } else if let Some(pg) = world.photogates.iter().rev().find(|p| p.contains_point(wp.x, wp.y, margin)) {
                        let id = pg.id;
                        self.selection = ClassicalSelection::Photogate(id);
                        self.drag_target_start = Some((ClassicalSelection::Photogate(id), Vec2::new(pg.x, pg.y)));
                    } else if let Some(em) = world.emitters.iter().rev().find(|e| e.contains_point(wp.x, wp.y, margin)) {
                        let id = em.id;
                        self.selection = ClassicalSelection::Emitter(id);
                        self.drag_target_start = Some((ClassicalSelection::Emitter(id), Vec2::new(em.x, em.y)));
                    } else if let Some(rs) = world.ray_sources.iter().rev().find(|r| r.contains_point(wp.x, wp.y, margin)) {
                        let rid = rs.id;
                        self.selection = ClassicalSelection::RaySource(rid);
                        self.drag_target_start = Some((ClassicalSelection::RaySource(rid), Vec2::new(rs.x, rs.y)));
                    } else if let Some(bid) = self.pick_body(world, wp) {
                        self.selection = ClassicalSelection::Body(bid);
                        let b = world.get_body_by_id(bid).unwrap();
                        self.drag_target_start = Some((ClassicalSelection::Body(bid), Vec2::new(b.x, b.y)));
                    } else if let Some(ab) = world.absorbers.iter().rev().find(|a| a.contains_point(wp.x, wp.y, margin)) {
                        let id = ab.id;
                        self.selection = ClassicalSelection::Absorber(id);
                        self.drag_target_start = Some((ClassicalSelection::Absorber(id), Vec2::new(ab.x, ab.y)));
                    } else if let Some(fz) = world.fields.iter().rev().find(|f| f.contains_point(wp.x, wp.y)) {
                        let fid = fz.id;
                        self.selection = ClassicalSelection::Field(fid);
                        self.drag_target_start = Some((ClassicalSelection::Field(fid), Vec2::new(fz.x, fz.y)));
                    } else {
                        self.drag_target_start = None;
                    }
                } else if self.tool == ClassicalTool::Velocity || self.tool == ClassicalTool::Force {
                    if let Some(bid) = self.pick_body(world, wp) {
                        self.selection = ClassicalSelection::Body(bid);
                    }
                }
            }
        }
        if resp.dragged_by(egui::PointerButton::Primary) {
            if let Some(sp) = resp.interact_pointer_pos() {
                let wp = self.screen_to_world(rect, sp);
                if self.tool == ClassicalTool::Select {
                    if let (Some(orig), Some((target, start_pos))) = (self.drag_origin_world, self.drag_target_start) {
                        let snapped = apply_snap(Vec2::new(
                            start_pos.x + (wp.x - orig.x),
                            start_pos.y + (wp.y - orig.y),
                        ));
                        let (nx, ny) = (snapped.x, snapped.y);
                        match target {
                            ClassicalSelection::Body(bid) => {
                                if let Some(b) = world.get_body_mut_by_id(bid) {
                                    b.x = nx;
                                    b.y = ny;
                                    b.update_world_transform();
                                    mutated = true;
                                }
                            }
                            ClassicalSelection::RaySource(rid) => {
                                if let Some(rs) = world.ray_sources.iter_mut().find(|r| r.id == rid) {
                                    rs.x = nx;
                                    rs.y = ny;
                                    mutated = true;
                                }
                            }
                            ClassicalSelection::Field(fid) => {
                                if let Some(fz) = world.fields.iter_mut().find(|f| f.id == fid) {
                                    fz.x = nx;
                                    fz.y = ny;
                                    mutated = true;
                                }
                            }
                            ClassicalSelection::Emitter(eid) => {
                                if let Some(em) = world.emitters.iter_mut().find(|e| e.id == eid) {
                                    em.x = nx;
                                    em.y = ny;
                                    mutated = true;
                                }
                            }
                            ClassicalSelection::Absorber(aid) => {
                                if let Some(ab) = world.absorbers.iter_mut().find(|a| a.id == aid) {
                                    ab.x = nx;
                                    ab.y = ny;
                                    mutated = true;
                                }
                            }
                            ClassicalSelection::Photogate(pid) => {
                                if let Some(pg) = world.photogates.iter_mut().find(|p| p.id == pid) {
                                    pg.x = nx;
                                    pg.y = ny;
                                    mutated = true;
                                }
                            }
                            ClassicalSelection::Probe(pid) => {
                                if let Some(pr) = world.probes.iter_mut().find(|p| p.id == pid) {
                                    pr.x = nx;
                                    pr.y = ny;
                                    mutated = true;
                                }
                            }
                            _ => {}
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
            if let (Some(sp), Some(orig)) = (resp.interact_pointer_pos(), self.drag_origin_world) {
                let wp = self.screen_to_world(rect, sp);
                if self.tool == ClassicalTool::Velocity {
                    if let ClassicalSelection::Body(bid) = self.selection {
                        if let Some(b) = world.get_body_mut_by_id(bid) {
                            b.vx = (wp.x - b.x) * 2.5;
                            b.vy = (wp.y - b.y) * 2.5;
                            mutated = true;
                        }
                    }
                } else if self.tool == ClassicalTool::Force {
                    if let ClassicalSelection::Body(bid) = self.selection {
                        if let Some(b) = world.get_body_mut_by_id(bid) {
                            let fx = (wp.x - b.x) * 8.0;
                            let fy = (wp.y - b.y) * 8.0;
                            b.forces.push(ExternalForce {
                                id: (b.forces.len() + 1) as u64,
                                name: "外力 F".into(),
                                fx,
                                fy,
                                ..Default::default()
                            });
                            mutated = true;
                        }
                    }
                }
                let _ = orig;
            }
            self.drag_origin_world = None;
            self.drag_target_start = None;
        }

        // ==================== VECTOR OVERLAY RENDERING ====================

        // A. Electromagnetic, Wind & Central Force Field Zones
        for fz in &world.fields {
            if !fz.enabled {
                continue;
            }
            let selected = self.selection == ClassicalSelection::Field(fz.id);
            let is_central = fz.central_law != "none" && fz.central_strength != 0.0;
            let is_wind = fz.wind_drag > 0.0 || fz.local_damping > 0.0;
            let fill = if is_central {
                if fz.central_strength < 0.0 {
                    Color32::from_rgba_unmultiplied(168, 85, 247, 22)
                } else {
                    Color32::from_rgba_unmultiplied(245, 158, 11, 22)
                }
            } else if is_wind {
                Color32::from_rgba_unmultiplied(45, 212, 191, 20)
            } else if fz.ex != 0.0 || fz.ey != 0.0 {
                Color32::from_rgba_unmultiplied(250, 179, 135, 22)
            } else {
                Color32::from_rgba_unmultiplied(137, 220, 235, 20)
            };
            let stroke_col = if selected {
                palette.accent_secondary
            } else if is_central {
                if fz.central_strength < 0.0 {
                    Color32::from_rgba_unmultiplied(192, 132, 252, 155)
                } else {
                    Color32::from_rgba_unmultiplied(251, 191, 36, 155)
                }
            } else if is_wind {
                Color32::from_rgba_unmultiplied(45, 212, 191, 145)
            } else if fz.ex != 0.0 || fz.ey != 0.0 {
                Color32::from_rgba_unmultiplied(250, 179, 135, 135)
            } else {
                Color32::from_rgba_unmultiplied(137, 220, 235, 128)
            };
            let stroke_fz = Stroke::new(if selected { 2.0_f32 } else { 1.2_f32 }, stroke_col);
            let (label_pos, half_w, half_h) = if fz.shape == "circle" {
                let c_s = self.world_to_screen(rect, fz.x, fz.y);
                let r_px = (fz.radius * self.scale) as f32;
                painter.circle(c_s, r_px, fill, stroke_fz);
                (Pos2::new(c_s.x - r_px * 0.7, c_s.y - r_px + 4.0), fz.radius, fz.radius)
            } else if fz.angle.abs() > 1e-4 {
                let (sa, ca) = fz.angle.sin_cos();
                let hw = fz.width * 0.5;
                let hh = fz.height * 0.5;
                let corners = [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)];
                let pts: Vec<Pos2> = corners
                    .iter()
                    .map(|&(lx, ly)| {
                        self.world_to_screen(rect, fz.x + lx * ca - ly * sa, fz.y + lx * sa + ly * ca)
                    })
                    .collect();
                let top_left = pts[3];
                painter.add(Shape::convex_polygon(pts, fill, stroke_fz));
                (Pos2::new(top_left.x + 6.0, top_left.y + 4.0), hw, hh)
            } else {
                let min_s = self.world_to_screen(rect, fz.x - fz.width * 0.5, fz.y + fz.height * 0.5);
                let max_s = self.world_to_screen(rect, fz.x + fz.width * 0.5, fz.y - fz.height * 0.5);
                let r_zone = Rect::from_two_pos(min_s, max_s);
                painter.rect(r_zone, 4.0, fill, stroke_fz);
                (Pos2::new(r_zone.min.x + 6.0, r_zone.min.y + 4.0), fz.width * 0.5, fz.height * 0.5)
            };

            // Draw exact live-sampled B-field dots (⊙) or crosses (⊗) & AC/DC E-field arrows
            let span_min = (half_w * 2.0).min(half_h * 2.0);
            let step_m = 0.85_f64.max(span_min / 6.0);
            let (sa_f, ca_f) = fz.angle.sin_cos();
            let mut lx = -half_w + step_m * 0.5;
            while lx < half_w - 0.1 {
                let mut ly = -half_h + step_m * 0.5;
                while ly < half_h - 0.1 {
                    let gx = fz.x + lx * ca_f - ly * sa_f;
                    let gy = fz.y + lx * sa_f + ly * ca_f;
                    if let Some((s_ex, s_ey, s_bz)) = fz.sample_at(gx, gy, world.time) {
                        let sp = self.world_to_screen(rect, gx, gy);
                        if s_bz.abs() > 1e-4 {
                            let alpha_b = (70.0 + (s_bz.abs() * 32.0).min(115.0)) as u8;
                            let c_b = Color32::from_rgba_unmultiplied(137, 220, 235, alpha_b);
                            painter.circle_stroke(sp, 4.5, Stroke::new(1.0_f32, c_b));
                            if s_bz > 0.0 {
                                painter.circle_filled(sp, 1.6, c_b);
                            } else {
                                painter.line_segment([sp + EguiVec2::new(-2.8, -2.8), sp + EguiVec2::new(2.8, 2.8)], Stroke::new(1.0_f32, c_b));
                                painter.line_segment([sp + EguiVec2::new(-2.8, 2.8), sp + EguiVec2::new(2.8, -2.8)], Stroke::new(1.0_f32, c_b));
                            }
                        }
                        let mag = s_ex.hypot(s_ey);
                        if mag > 1e-4 {
                            let len_px = (6.0 + (mag * 0.45).min(8.0)) as f32;
                            let dx = ((s_ex / mag) * len_px as f64) as f32;
                            let dy = (-(s_ey / mag) * len_px as f64) as f32;
                            let c_e = Color32::from_rgba_unmultiplied(250, 179, 135, 155);
                            painter.arrow(sp - EguiVec2::new(dx * 0.5, dy * 0.5), EguiVec2::new(dx, dy), Stroke::new(1.2_f32, c_e));
                        }
                    }
                    ly += step_m;
                }
                lx += step_m;
            }
            // Render wind streamlines & central force radial rings/arrows
            if is_wind {
                let wmag = fz.wind_vx.hypot(fz.wind_vy);
                let c_w = Color32::from_rgba_unmultiplied(45, 212, 191, 155);
                if wmag > 1e-3 {
                    let ux = fz.wind_vx / wmag;
                    let uy = fz.wind_vy / wmag;
                    let len_px = (12.0 + wmag.min(12.0) * 1.4) as f32;
                    let d_sc = EguiVec2::new((ux * len_px as f64) as f32, -(uy * len_px as f64) as f32);
                    let mut lx = -half_w + step_m * 0.6;
                    while lx < half_w - 0.1 {
                        let mut ly = -half_h + step_m * 0.6;
                        while ly < half_h - 0.1 {
                            let gx = fz.x + lx * ca_f - ly * sa_f;
                            let gy = fz.y + lx * sa_f + ly * ca_f;
                            if fz.contains_point(gx, gy) {
                                let sp = self.world_to_screen(rect, gx, gy);
                                painter.arrow(sp - d_sc * 0.5, d_sc, Stroke::new(1.3_f32, c_w));
                            }
                            ly += step_m;
                        }
                        lx += step_m;
                    }
                }
            }
            if is_central {
                let cc = self.world_to_screen(rect, fz.x, fz.y);
                let r_max = ((half_w.min(half_h)) * self.scale) as f32;
                let c_cf = if fz.central_strength < 0.0 {
                    Color32::from_rgba_unmultiplied(192, 132, 252, 130)
                } else {
                    Color32::from_rgba_unmultiplied(251, 191, 36, 130)
                };
                painter.circle_filled(cc, 4.5, c_cf);
                for frac in [0.33_f32, 0.66] {
                    painter.circle_stroke(cc, r_max * frac, Stroke::new(0.9_f32, Color32::from_rgba_unmultiplied(c_cf.r(), c_cf.g(), c_cf.b(), 80)));
                }
                for k in 0..8 {
                    let a = (k as f32) * std::f32::consts::FRAC_PI_4;
                    let outer = cc + EguiVec2::new(a.cos(), a.sin()) * (r_max * 0.78);
                    let inner = cc + EguiVec2::new(a.cos(), a.sin()) * (r_max * 0.34);
                    let (p0, d) = if fz.central_strength < 0.0 {
                        (outer, inner - outer)
                    } else {
                        (inner, outer - inner)
                    };
                    painter.arrow(p0, d, Stroke::new(1.2_f32, c_cf));
                }
            }
            painter.text(
                label_pos,
                Align2::LEFT_TOP,
                &fz.name,
                FontId::proportional(11.0),
                stroke_col,
            );
        }

        // B. Wavefront Rings for Moving Doppler Emitters
        for b in &world.bodies {
            if b.wave_emitter && !b.wave_fronts.is_empty() {
                let base_col = parse_hex_color(&b.color, palette.accent);
                for &(wx, wy, t_emit) in &b.wave_fronts {
                    let age = (world.time - t_emit).max(0.0);
                    let rad_px = (age * b.wave_speed * self.scale) as f32;
                    if rad_px > 2.0 && rad_px < 1600.0 {
                        let alpha = ((1.0 - age / 4.5).clamp(0.08, 0.55) * 255.0) as u8;
                        let sp = self.world_to_screen(rect, wx, wy);
                        painter.circle_stroke(
                            sp,
                            rad_px,
                            Stroke::new(1.1_f32, Color32::from_rgba_unmultiplied(base_col.r(), base_col.g(), base_col.b(), alpha)),
                        );
                    }
                }
            }
        }

        // C. Trails
        if self.show_trails {
            for b in &world.bodies {
                if b.trail.len() < 2 {
                    continue;
                }
                let col = parse_hex_color(&b.color, palette.accent);
                let c_trail = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 140);
                let pts: Vec<Pos2> = b
                    .trail
                    .iter()
                    .map(|p| self.world_to_screen(rect, p.x, p.y))
                    .collect();
                painter.add(Shape::line(pts, Stroke::new(1.6_f32, c_trail)));
            }
        }

        // D. Rigid Bodies (Theme-Cohesive Static Material & Total-Conversion Rendering Styles!)
        for b in &world.bodies {
            let selected = self.selection == ClassicalSelection::Body(b.id);
            let base = parse_hex_color(&b.color, palette.accent);
            let is_optical = b.optical_mode == "glass" || b.optical_mode == "mirror";
            let is_static = b.body_type == BodyType::Static;

            let fill = if b.optical_mode == "glass" {
                Color32::from_rgba_unmultiplied(120, 210, 255, 58)
            } else if b.optical_mode == "mirror" {
                Color32::from_rgba_unmultiplied(210, 232, 255, 190)
            } else if is_static {
                palette.static_fill
            } else {
                match palette.chrome {
                    ThemeChrome::CrtScope => Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), 44),
                    ThemeChrome::NervHex => Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), 58),
                    ThemeChrome::ComicCel | ThemeChrome::Retro95 => Color32::from_rgb(base.r(), base.g(), base.b()),
                    ThemeChrome::LiquidGlass => Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), 190),
                    _ => Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), 218),
                }
            };

            let stroke_col = if selected {
                if palette.dark { Color32::WHITE } else { palette.accent }
            } else if b.optical_mode == "glass" {
                Color32::from_rgb(125, 211, 252)
            } else if palette.chrome == ThemeChrome::ComicCel {
                Color32::from_rgb(17, 17, 17)
            } else if palette.chrome == ThemeChrome::Retro95 {
                Color32::BLACK
            } else if is_static {
                palette.static_stroke
            } else if palette.chrome == ThemeChrome::CrtScope {
                base
            } else if palette.chrome == ThemeChrome::LiquidGlass {
                Color32::from_rgba_unmultiplied(255, 255, 255, 130)
            } else if palette.chrome == ThemeChrome::NixieBrass {
                Color32::from_rgba_unmultiplied(243, 216, 164, 185)
            } else {
                base
            };

            let stroke_w = if selected {
                2.6_f32
            } else if palette.chrome == ThemeChrome::ComicCel {
                2.4_f32
            } else if palette.chrome == ThemeChrome::CrtScope || palette.chrome == ThemeChrome::NervHex {
                1.8_f32
            } else if palette.chrome == ThemeChrome::Retro95 {
                1.5_f32
            } else {
                1.3_f32
            };
            let stroke = Stroke::new(stroke_w, stroke_col);

            match b.shape {
                ShapeKind::Circle | ShapeKind::Particle => {
                    let sp = self.world_to_screen(rect, b.x, b.y);
                    let r_px = (b.radius * self.scale) as f32;
                    if palette.chrome == ThemeChrome::ComicCel && !is_optical {
                        painter.circle_filled(sp + EguiVec2::new(3.5, 3.5), r_px, Color32::from_rgb(17, 17, 17));
                    } else if palette.chrome == ThemeChrome::CrtScope && !is_optical {
                        painter.circle_stroke(
                            sp,
                            r_px + 1.0,
                            Stroke::new(5.0_f32, Color32::from_rgba_unmultiplied(stroke_col.r(), stroke_col.g(), stroke_col.b(), 46)),
                        );
                    }
                    if b.hollow {
                        painter.circle_stroke(sp, r_px, Stroke::new((r_px * 0.28).max(2.5), base));
                    } else {
                        painter.circle(sp, r_px, fill, stroke);
                        if palette.chrome == ThemeChrome::LiquidGlass && !is_optical && r_px >= 6.0 {
                            painter.circle_filled(
                                sp + EguiVec2::new(-r_px * 0.28, -r_px * 0.28),
                                (r_px * 0.30).max(2.0),
                                Color32::from_rgba_unmultiplied(255, 255, 255, 115),
                            );
                        }
                    }
                    if b.shape == ShapeKind::Circle && !b.lock_rotation {
                        let rim = self.world_to_screen(
                            rect,
                            b.x + b.radius * b.angle.cos(),
                            b.y + b.radius * b.angle.sin(),
                        );
                        painter.line_segment([sp, rim], Stroke::new(1.6_f32, palette.text));
                    }
                    if b.charge != 0.0 {
                        let lbl = if b.charge > 0.0 { "+" } else { "−" };
                        painter.text(sp, Align2::CENTER_CENTER, lbl, FontId::proportional(13.0), Color32::WHITE);
                    }
                }
                ShapeKind::Arc => {
                    let wc = b.get_world_arc_center();
                    let segs = 48usize;
                    let mut pts = Vec::with_capacity(segs + 1);
                    for i in 0..=segs {
                        let ang = b.angle + b.arc_start + (b.arc_sweep * i as f64) / segs as f64;
                        let wx = wc.x + b.radius * ang.cos();
                        let wy = wc.y + b.radius * ang.sin();
                        pts.push(self.world_to_screen(rect, wx, wy));
                    }
                    let w_px = ((b.wall_thickness * self.scale) as f32).max(4.0);
                    painter.add(Shape::line(pts, Stroke::new(w_px, if b.optical_mode == "mirror" { Color32::from_rgb(200, 232, 255) } else { stroke.color })));
                }
                _ => {
                    if b.optical_mode == "glass" && b.lens_type != "none" {
                        self.draw_spherical_lens(&painter, rect, b, fill, stroke);
                    } else if b.world_verts.len() >= 3 {
                        let pts: Vec<Pos2> = b
                            .world_verts
                            .iter()
                            .map(|v| self.world_to_screen(rect, v.x, v.y))
                            .collect();
                        if palette.chrome == ThemeChrome::ComicCel && !is_optical {
                            let sh_pts: Vec<Pos2> = pts.iter().map(|&p| p + EguiVec2::new(3.5, 3.5)).collect();
                            painter.add(Shape::convex_polygon(sh_pts, Color32::from_rgb(17, 17, 17), Stroke::NONE));
                        } else if palette.chrome == ThemeChrome::CrtScope && !is_optical {
                            let glow = Color32::from_rgba_unmultiplied(stroke_col.r(), stroke_col.g(), stroke_col.b(), 40);
                            painter.add(Shape::closed_line(pts.clone(), Stroke::new(5.0_f32, glow)));
                        }
                        painter.add(Shape::convex_polygon(pts, fill, stroke));

                        // Lightweight 45° architectural CAD hatching on static walls in BlueprintCad (K)
                        if palette.kind == ThemeKind::BlueprintCad && is_static && !is_optical && b.shape == ShapeKind::Box {
                            let step_h = (b.width.max(b.height) / 10.0).clamp(0.35, 1.4);
                            let hw = b.width * 0.5;
                            let hh = b.height * 0.5;
                            let hcol = Color32::from_rgba_unmultiplied(186, 230, 253, 52);
                            let mut s = -hw - hh;
                            let mut count = 0;
                            while s < hw + hh && count < 18 {
                                // Line y = x - s clipped to [-hw, hw] x [-hh, hh]
                                let x0 = (-hw).max(s - hh);
                                let x1 = hw.min(s + hh);
                                if x1 > x0 + 1e-3 {
                                    let p1 = b.local_to_world(x0, x0 - s);
                                    let p2 = b.local_to_world(x1, x1 - s);
                                    painter.line_segment(
                                        [self.world_to_screen(rect, p1.x, p1.y), self.world_to_screen(rect, p2.x, p2.y)],
                                        Stroke::new(0.9_f32, hcol),
                                    );
                                    count += 1;
                                }
                                s += step_h;
                            }
                        }

                        if b.shape == ShapeKind::Conveyor {
                            let n_ticks = ((b.width / 0.75) as i32).max(3);
                            let span = b.width - b.height;
                            for k in 0..n_ticks {
                                let raw = ((k as f64 / n_ticks as f64) * span + b.belt_phase).rem_euclid(span) - span * 0.5;
                                let p1 = b.local_to_world(raw, b.height * 0.42);
                                let p2 = b.local_to_world(raw, b.height * 0.12);
                                painter.line_segment(
                                    [self.world_to_screen(rect, p1.x, p1.y), self.world_to_screen(rect, p2.x, p2.y)],
                                    Stroke::new(1.8_f32, palette.accent),
                                );
                            }
                        }
                        if b.thermostat_enabled && is_static {
                            let th_col = if b.thermostat_temp >= 2.0 {
                                Color32::from_rgb(249, 115, 22)
                            } else {
                                Color32::from_rgb(56, 189, 248)
                            };
                            let sp = self.world_to_screen(rect, b.x, b.y);
                            painter.text(
                                sp,
                                Align2::CENTER_CENTER,
                                format!("T={:.1}J", b.thermostat_temp),
                                FontId::monospace(10.5),
                                th_col,
                            );
                        }
                    }
                }
            }

            // Velocity & External Force Arrows (creamy Catppuccin/Nord pastels)
            if b.body_type == BodyType::Dynamic && self.show_velocity && b.vx.hypot(b.vy) > 0.08 {
                let sp = self.world_to_screen(rect, b.x, b.y);
                let tip = self.world_to_screen(rect, b.x + b.vx * 0.22, b.y + b.vy * 0.22);
                painter.arrow(sp, tip - sp, Stroke::new(1.8_f32, palette.accent));
            }
            if b.body_type == BodyType::Dynamic && self.show_forces {
                for f in &b.forces {
                    if !f.enabled || (f.duration > 0.0 && world.time > f.duration) {
                        continue;
                    }
                    let wf = b.get_world_force_vector(f, world.time);
                    let wp = b.local_to_world(f.local_anchor.x, f.local_anchor.y);
                    let sp = self.world_to_screen(rect, wp.x, wp.y);
                    let tip = self.world_to_screen(rect, wp.x + wf.x * 0.09, wp.y + wf.y * 0.09);
                    painter.arrow(sp, tip - sp, Stroke::new(2.0_f32, palette.danger));
                }
            }
        }

        // E. Constraints (7 Joint Types)
        for c in &world.constraints {
            if c.broken() {
                continue;
            }
            let sel_c = self.selection == ClassicalSelection::Constraint(c.id());
            let (pa, pb) = c.world_anchors(&world.bodies, &world.body_index);
            let sa = self.world_to_screen(rect, pa.x, pa.y);
            let sb = self.world_to_screen(rect, pb.x, pb.y);
            match c {
                Constraint::Pin(_) => {
                    painter.circle(
                        sa,
                        if sel_c { 6.5 } else { 5.0 },
                        if sel_c { palette.accent } else { palette.accent_secondary },
                        Stroke::new(if sel_c { 2.2_f32 } else { 1.5_f32 }, Color32::WHITE),
                    );
                }
                Constraint::Rod(d) => {
                    let col = if sel_c {
                        palette.accent
                    } else if d.rope_only {
                        Color32::from_rgb(240, 112, 118)
                    } else if palette.dark {
                        Color32::from_rgb(218, 226, 238)
                    } else {
                        Color32::from_rgb(64, 76, 98)
                    };
                    let w = if sel_c { 3.2_f32 } else if d.rope_only { 1.6_f32 } else { 2.4_f32 };
                    painter.line_segment([sa, sb], Stroke::new(w, col));
                    painter.circle_filled(sa, 3.2, col);
                    painter.circle_filled(sb, 3.2, col);
                }
                Constraint::Spring(_) => {
                    let col = if sel_c { palette.accent } else { Color32::from_rgb(238, 176, 86) };
                    self.draw_spring_zigzag(&painter, sa, sb, col);
                }
                Constraint::Pulley(p) => {
                    let p1 = self.world_to_screen(rect, p.pulley_a.x, p.pulley_a.y);
                    let p2 = self.world_to_screen(rect, p.pulley_b.x, p.pulley_b.y);
                    let rope = Stroke::new(if sel_c { 2.8_f32 } else { 2.0_f32 }, if sel_c { palette.accent } else { Color32::from_rgb(226, 176, 86) });
                    painter.line_segment([sa, p1], rope);
                    painter.line_segment([p1, p2], rope);
                    painter.line_segment([p2, sb], rope);
                    painter.circle(p1, 9.0, palette.surface, Stroke::new(2.0_f32, palette.accent));
                    painter.circle(p2, 9.0, palette.surface, Stroke::new(2.0_f32, palette.accent));
                }
                Constraint::Prismatic(pr) => {
                    let aw = match pr
                        .body_a_id
                        .and_then(|id| world.body_index.get(&id).copied())
                    {
                        Some(idx) => pr.local_axis_a.normalized().rotated(world.bodies[idx].angle),
                        None => pr.local_axis_a.normalized(),
                    };
                    let hl = pr.guide_length * 0.5;
                    let g1 = self.world_to_screen(rect, pa.x - aw.x * hl, pa.y - aw.y * hl);
                    let g2 = self.world_to_screen(rect, pa.x + aw.x * hl, pa.y + aw.y * hl);
                    painter.line_segment(
                        [g1, g2],
                        Stroke::new(
                            if sel_c { 2.4_f32 } else { 1.4_f32 },
                            if sel_c { palette.accent } else { Color32::from_rgba_unmultiplied(148, 163, 184, 110) },
                        ),
                    );
                }
                Constraint::Weld(_) => {
                    painter.circle(sa, if sel_c { 6.0 } else { 4.5 }, Color32::from_rgb(251, 113, 133), Stroke::new(1.5_f32, Color32::WHITE));
                }
                Constraint::Gear(_) => {
                    painter.line_segment([sa, sb], Stroke::new(if sel_c { 2.5_f32 } else { 1.5_f32 }, if sel_c { palette.accent } else { Color32::from_rgba_unmultiplied(245, 174, 82, 165) }));
                }
            }
            if self.show_forces {
                let mid = Pos2::new(0.5 * (sa.x + sb.x), 0.5 * (sa.y + sb.y) - 10.0);
                let force_lbl = match c {
                    Constraint::Rod(d) if d.tension_force.abs() > 1e-2 => Some(format!("T={:.1}N", d.tension_force)),
                    Constraint::Spring(s) => {
                        let fs = s.stiffness * ((pa.x - pb.x).hypot(pa.y - pb.y) - s.rest_length);
                        if fs.abs() > 1e-2 { Some(format!("Fs={:.1}N", fs)) } else { None }
                    }
                    Constraint::Pulley(p) if p.tension.abs() > 1e-2 => Some(format!("T={:.1}N", p.tension)),
                    _ => None,
                };
                if let Some(txt) = force_lbl {
                    painter.text(mid, Align2::CENTER_CENTER, txt, FontId::monospace(10.0), palette.accent_secondary);
                }
            }
        }

        // E2. Particle Emitters, Absorber Screens, Photogates & Field Probes
        for em in &world.emitters {
            let sp = self.world_to_screen(rect, em.x, em.y);
            let sel = self.selection == ClassicalSelection::Emitter(em.id);
            let (sa, ca) = em.angle.sin_cos();
            let dir_px = EguiVec2::new((ca * 22.0) as f32, -(sa * 22.0) as f32);
            let col = parse_hex_color(&em.color, palette.accent);
            painter.circle(sp, 9.0, palette.surface, Stroke::new(if sel { 2.5_f32 } else { 1.6_f32 }, if sel { Color32::WHITE } else { col }));
            painter.arrow(sp, dir_px, Stroke::new(2.0_f32, col));
            painter.text(
                Pos2::new(sp.x, sp.y + 13.0),
                Align2::CENTER_TOP,
                format!("{} ({}/{})", em.name, em.spawned_count, em.max_spawned),
                FontId::monospace(10.0),
                col,
            );
        }
        for ab in &world.absorbers {
            let sel = self.selection == ClassicalSelection::Absorber(ab.id);
            let (sa, ca) = ab.angle.sin_cos();
            let hw = ab.width * 0.5;
            let hh = ab.height * 0.5;
            let pts: Vec<Pos2> = [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)]
                .iter()
                .map(|&(lx, ly)| self.world_to_screen(rect, ab.x + lx * ca - ly * sa, ab.y + lx * sa + ly * ca))
                .collect();
            let fill = Color32::from_rgba_unmultiplied(239, 68, 68, 42);
            let st = Stroke::new(if sel { 2.4_f32 } else { 1.5_f32 }, if sel { Color32::WHITE } else { palette.danger });
            painter.add(Shape::convex_polygon(pts, fill, st));
            let sp = self.world_to_screen(rect, ab.x, ab.y);
            painter.text(
                sp,
                Align2::CENTER_CENTER,
                format!("N={}", ab.absorbed_count),
                FontId::monospace(10.5),
                palette.danger,
            );
        }
        for pg in &world.photogates {
            let sel = self.selection == ClassicalSelection::Photogate(pg.id);
            let ((ax, ay), (bx, by), _) = pg.endpoints_and_normal();
            let pa = self.world_to_screen(rect, ax, ay);
            let pb = self.world_to_screen(rect, bx, by);
            let beam_col = if pg.trigger_count > 0 { palette.success } else { Color32::from_rgb(244, 63, 94) };
            painter.line_segment([pa, pb], Stroke::new(4.5_f32, Color32::from_rgba_unmultiplied(beam_col.r(), beam_col.g(), beam_col.b(), 55)));
            painter.line_segment([pa, pb], Stroke::new(if sel { 2.4_f32 } else { 1.5_f32 }, beam_col));
            painter.circle_filled(pa, 4.5, if sel { Color32::WHITE } else { beam_col });
            painter.circle_filled(pb, 4.5, if sel { Color32::WHITE } else { beam_col });
            let lbl = if pg.trigger_count > 0 {
                format!("{} · v={:.2}m/s · t={:.3}s (Δt={:.3}s)", pg.name, pg.last_speed, pg.last_time, pg.last_dt)
            } else {
                format!("{} · 待触发", pg.name)
            };
            let top = if pa.y < pb.y { pa } else { pb };
            draw_canvas_pill(
                &painter,
                Pos2::new(top.x - 40.0, top.y - 26.0),
                &lbl,
                FontId::monospace(10.0),
                beam_col,
                Some(beam_col),
                palette,
            );
        }
        for pr in &world.probes {
            let sp = self.world_to_screen(rect, pr.x, pr.y);
            let sel = self.selection == ClassicalSelection::Probe(pr.id);
            let col = if sel { Color32::WHITE } else { palette.accent };
            painter.circle_stroke(sp, 7.0, Stroke::new(1.6_f32, col));
            painter.line_segment([sp + EguiVec2::new(-11.0, 0.0), sp + EguiVec2::new(11.0, 0.0)], Stroke::new(1.2_f32, col));
            painter.line_segment([sp + EguiVec2::new(0.0, -11.0), sp + EguiVec2::new(0.0, 11.0)], Stroke::new(1.2_f32, col));
            let rd = world.sample_probe(pr.x, pr.y);
            let lbl = if rd.bz.abs() > 1e-4 || rd.ex.hypot(rd.ey) > 1e-4 {
                format!("B={:+.2}T  E=({:+.1},{:+.1})", rd.bz, rd.ex, rd.ey)
            } else if rd.wind_vx.hypot(rd.wind_vy) > 1e-4 {
                format!("Wind=({:+.1},{:+.1})m/s", rd.wind_vx, rd.wind_vy)
            } else {
                format!("a=({:+.2},{:+.2})m/s²", rd.accel_x, rd.accel_y)
            };
            draw_canvas_pill(
                &painter,
                Pos2::new(sp.x + 12.0, sp.y - 14.0),
                &lbl,
                FontId::monospace(10.0),
                palette.text,
                Some(palette.accent),
                palette,
            );
        }

        // F. Real-Time Geometrical Optics Ray Tracing (Exact Snell + Fresnel + 7-λ Cauchy!)
        if !world.ray_sources.is_empty() {
            let segs = trace_world_rays(&world.bodies, &world.ray_sources, 32.0);
            for s in &segs {
                let p1 = self.world_to_screen(rect, s.x1, s.y1);
                let p2 = self.world_to_screen(rect, s.x2, s.y2);
                let base_col = if s.is_white_core {
                    if palette.dark {
                        Color32::from_rgb(255, 250, 232)
                    } else {
                        Color32::from_rgb(212, 146, 18)
                    }
                } else {
                    parse_hex_color(&s.color, Color32::YELLOW)
                };
                let alpha = (s.intensity.clamp(0.12, 1.0) * 235.0) as u8;
                let glow_a = (s.intensity.clamp(0.1, 1.0) * 70.0) as u8;
                painter.line_segment([p1, p2], Stroke::new(5.5_f32, Color32::from_rgba_unmultiplied(base_col.r(), base_col.g(), base_col.b(), glow_a)));
                painter.line_segment([p1, p2], Stroke::new(2.0_f32, Color32::from_rgba_unmultiplied(base_col.r(), base_col.g(), base_col.b(), alpha)));
            }
            for rs in &world.ray_sources {
                let sp = self.world_to_screen(rect, rs.x, rs.y);
                let sel = self.selection == ClassicalSelection::RaySource(rs.id);
                painter.circle(sp, 7.5, Color32::from_rgb(250, 204, 21), Stroke::new(if sel { 2.5_f32 } else { 1.5_f32 }, Color32::WHITE));
            }
        }

        // G. Center of Mass Crosshair
        if self.show_com {
            let cm = world.compute_center_of_mass();
            if cm.mass > 0.0 {
                let sp = self.world_to_screen(rect, cm.x, cm.y);
                let col = Color32::from_rgb(52, 211, 153);
                painter.circle_stroke(sp, 7.0, Stroke::new(1.8_f32, col));
                painter.line_segment([sp + EguiVec2::new(-10.0, 0.0), sp + EguiVec2::new(10.0, 0.0)], Stroke::new(1.4_f32, col));
                painter.line_segment([sp + EguiVec2::new(0.0, -10.0), sp + EguiVec2::new(0.0, 10.0)], Stroke::new(1.4_f32, col));
            }
        }

        // H. Interactive Velocity / Force Drag Preview Arrow & 2-Click Joint Preview
        if let Some((_, a_pt)) = self.joint_first_pick {
            let sa = self.world_to_screen(rect, a_pt.x, a_pt.y);
            painter.circle_stroke(sa, 6.5, Stroke::new(2.0_f32, palette.accent));
            painter.circle_filled(sa, 3.0, palette.accent_secondary);
            if let Some(hp) = resp.hover_pos() {
                let col = Color32::from_rgba_unmultiplied(palette.accent.r(), palette.accent.g(), palette.accent.b(), 195);
                if self.tool == ClassicalTool::Spring {
                    self.draw_spring_zigzag(&painter, sa, hp, col);
                } else {
                    painter.line_segment([sa, hp], Stroke::new(2.0_f32, col));
                }
            }
        }
        if let (Some(hp), Some(_orig)) = (resp.interact_pointer_pos(), self.drag_origin_world) {
            if matches!(self.tool, ClassicalTool::Velocity | ClassicalTool::Force) {
                if let ClassicalSelection::Body(bid) = self.selection {
                    if let Some(b) = world.get_body_by_id(bid) {
                        let sp = self.world_to_screen(rect, b.x, b.y);
                        let col = if self.tool == ClassicalTool::Velocity {
                            Color32::from_rgb(56, 217, 245)
                        } else {
                            Color32::from_rgb(251, 113, 133)
                        };
                        painter.arrow(sp, hp - sp, Stroke::new(2.4_f32, col));
                    }
                }
            }
        }

        // H2. Subtle non-blocking Empty Sandbox guide pill when canvas has no objects yet
        if world.bodies.is_empty()
            && world.fields.is_empty()
            && world.ray_sources.is_empty()
            && world.emitters.is_empty()
            && world.absorbers.is_empty()
            && world.photogates.is_empty()
            && world.probes.is_empty()
        {
            let vis_cx = if inspector_open {
                rect.center().x - 100.0
            } else {
                rect.center().x
            };
            let title = lang.pick(
                "空白自由实验台 · 从左侧点击放置刚体、约束、场区或光源",
                "Blank Classical Sandbox · Pick a tool on the left to build your model",
            );
            let sub_txt = lang.pick(
                "搭建后按 Ctrl+S 保存到「我的模型库」，随时一键切换回来",
                "Press Ctrl+S to save to My Models Library and switch back anytime",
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

        // I. Frosted-Glass Solver Precision HUD Pill (clear of top bar & left vertical icon dock)
        let solver_badge = if world.last_step_used_yoshida {
            lang.pick(
                "4阶 Yoshida 辛积分 · f64 WebGPU",
                "4th-Order Yoshida Symplectic · f64 WebGPU",
            )
        } else {
            lang.pick(
                "14,400 Hz SHAKE/RATTLE (1e-13m) · WebGPU",
                "14,400 Hz SHAKE/RATTLE (1e-13m) · WebGPU",
            )
        };
        draw_canvas_pill(
            &painter,
            Pos2::new(rect.min.x + 70.0, rect.min.y + 66.0),
            solver_badge,
            FontId::proportional(11.2),
            palette.text_secondary,
            Some(palette.accent),
            palette,
        );

        // J. Minimal Architectural Scale Bar & Live Cursor Coordinates (bottom-left of canvas)
        let (hx, hy) = resp
            .hover_pos()
            .map(|p| {
                let w = self.screen_to_world(rect, p);
                (w.x, w.y)
            })
            .unwrap_or((self.cam_x, self.cam_y));
        draw_minimal_scale_hud(&painter, rect, hx, hy, self.scale, "m", palette);

        // K. Sleek Floating Hover Physics Tooltip
        if let Some(hp) = resp.hover_pos() {
            let wp = self.screen_to_world(rect, hp);
            if let Some(bid) = self.pick_body(world, wp) {
                if let Some(b) = world.get_body_by_id(bid) {
                    let tip = format!(
                        "{}  ·  v = {:.2} m/s  ·  Ek = {:.2} J",
                        b.name,
                        b.vx.hypot(b.vy),
                        b.kinetic_energy()
                    );
                    let tpos = Pos2::new((hp.x + 14.0).min(rect.max.x - 240.0), (hp.y - 30.0).max(rect.min.y + 64.0));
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

        mutated
    }

    fn draw_spring_zigzag(&self, painter: &egui::Painter, a: Pos2, b: Pos2, col: Color32) {
        let d = b - a;
        let len = d.length().max(1.0);
        let dir = d / len;
        let perp = EguiVec2::new(-dir.y, dir.x);
        let coils = 10usize;
        let amp = 7.0_f32;
        let mut pts = Vec::with_capacity(coils + 3);
        pts.push(a);
        pts.push(a + dir * (len * 0.1));
        for i in 1..coils {
            let t = 0.1 + 0.8 * (i as f32 / coils as f32);
            let sgn = if i % 2 == 0 { 1.0 } else { -1.0 };
            pts.push(a + dir * (len * t) + perp * (amp * sgn));
        }
        pts.push(a + dir * (len * 0.9));
        pts.push(b);
        painter.add(Shape::line(pts, Stroke::new(1.8_f32, col)));
    }

    fn draw_spherical_lens(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        b: &RigidBody,
        fill: Color32,
        stroke: Stroke,
    ) {
        let spec = get_lens_spec(b);
        let steps = 20usize;
        let mut pts = Vec::with_capacity(steps * 2 + 2);
        let r = spec.r;
        let hh = spec.half_h;
        match spec.kind {
            LensKind::Biconvex => {
                for i in 0..=steps {
                    let y = -hh + (2.0 * hh * i as f64) / steps as f64;
                    let x = spec.cx_r + (r * r - y * y).max(0.0).sqrt();
                    let w = b.local_to_world(x, y);
                    pts.push(self.world_to_screen(rect, w.x, w.y));
                }
                for i in (0..=steps).rev() {
                    let y = -hh + (2.0 * hh * i as f64) / steps as f64;
                    let x = spec.cx_l - (r * r - y * y).max(0.0).sqrt();
                    let w = b.local_to_world(x, y);
                    pts.push(self.world_to_screen(rect, w.x, w.y));
                }
            }
            LensKind::Planoconvex => {
                for i in 0..=steps {
                    let y = -hh + (2.0 * hh * i as f64) / steps as f64;
                    let x = spec.cx_r + (r * r - y * y).max(0.0).sqrt();
                    let w = b.local_to_world(x, y);
                    pts.push(self.world_to_screen(rect, w.x, w.y));
                }
                let t1 = b.local_to_world(spec.x_flat, hh);
                let t2 = b.local_to_world(spec.x_flat, -hh);
                pts.push(self.world_to_screen(rect, t1.x, t1.y));
                pts.push(self.world_to_screen(rect, t2.x, t2.y));
            }
            LensKind::Biconcave => {
                for i in 0..=steps {
                    let y = -hh + (2.0 * hh * i as f64) / steps as f64;
                    let x = spec.cx_r - (r * r - y * y).max(0.0).sqrt();
                    let w = b.local_to_world(x, y);
                    pts.push(self.world_to_screen(rect, w.x, w.y));
                }
                for i in (0..=steps).rev() {
                    let y = -hh + (2.0 * hh * i as f64) / steps as f64;
                    let x = spec.cx_l + (r * r - y * y).max(0.0).sqrt();
                    let w = b.local_to_world(x, y);
                    pts.push(self.world_to_screen(rect, w.x, w.y));
                }
            }
        }
        if pts.len() >= 3 {
            painter.add(Shape::Path(egui::epaint::PathShape::closed_line(pts.clone(), stroke)));
            // Draw soft glass interior polyline fill using fan triangles (handles concave lenses cleanly!)
            let center = self.world_to_screen(rect, b.x, b.y);
            for i in 0..pts.len() {
                let p1 = pts[i];
                let p2 = pts[(i + 1) % pts.len()];
                painter.add(Shape::convex_polygon(vec![center, p1, p2], fill, Stroke::NONE));
            }
        }
    }

    fn pick_body(&self, world: &PhysicsWorld, wp: Vec2) -> Option<u64> {
        let margin = 8.0 / self.scale;
        for b in world.bodies.iter().rev() {
            if b.contains_point(wp.x, wp.y, margin) {
                return Some(b.id);
            }
        }
        None
    }

    fn pick_constraint(&self, world: &PhysicsWorld, wp: Vec2) -> Option<u64> {
        let tol = 10.0 / self.scale;
        let pt_seg_dist = |p: Vec2, a: Vec2, b: Vec2| -> f64 {
            let ab = Vec2::new(b.x - a.x, b.y - a.y);
            let len2 = ab.x * ab.x + ab.y * ab.y;
            if len2 < 1e-12 {
                return (p.x - a.x).hypot(p.y - a.y);
            }
            let t = (((p.x - a.x) * ab.x + (p.y - a.y) * ab.y) / len2).clamp(0.0, 1.0);
            let qx = a.x + ab.x * t;
            let qy = a.y + ab.y * t;
            (p.x - qx).hypot(p.y - qy)
        };
        for c in world.constraints.iter().rev() {
            if c.broken() {
                continue;
            }
            let (pa, pb) = c.world_anchors(&world.bodies, &world.body_index);
            let hit = match c {
                Constraint::Pin(_) | Constraint::Weld(_) => (wp.x - pa.x).hypot(wp.y - pa.y) <= tol * 1.25,
                Constraint::Prismatic(pr) => {
                    let aw = match pr.body_a_id.and_then(|id| world.body_index.get(&id).copied()) {
                        Some(idx) => pr.local_axis_a.normalized().rotated(world.bodies[idx].angle),
                        None => pr.local_axis_a.normalized(),
                    };
                    let hl = pr.guide_length * 0.5;
                    let g1 = Vec2::new(pa.x - aw.x * hl, pa.y - aw.y * hl);
                    let g2 = Vec2::new(pa.x + aw.x * hl, pa.y + aw.y * hl);
                    pt_seg_dist(wp, g1, g2) <= tol
                }
                Constraint::Pulley(pu) => {
                    pt_seg_dist(wp, pa, pu.pulley_a) <= tol
                        || pt_seg_dist(wp, pu.pulley_a, pu.pulley_b) <= tol
                        || pt_seg_dist(wp, pu.pulley_b, pb) <= tol
                }
                _ => pt_seg_dist(wp, pa, pb) <= tol,
            };
            if hit {
                return Some(c.id());
            }
        }
        None
    }

    fn handle_primary_click(&mut self, world: &mut PhysicsWorld, wp: Vec2, _is_running: bool) -> bool {
        let margin = 10.0 / self.scale;
        match self.tool {
            ClassicalTool::Select => {
                for pr in world.probes.iter().rev() {
                    if pr.contains_point(wp.x, wp.y, margin) {
                        self.selection = ClassicalSelection::Probe(pr.id);
                        return false;
                    }
                }
                for pg in world.photogates.iter().rev() {
                    if pg.contains_point(wp.x, wp.y, margin) {
                        self.selection = ClassicalSelection::Photogate(pg.id);
                        return false;
                    }
                }
                for em in world.emitters.iter().rev() {
                    if em.contains_point(wp.x, wp.y, margin) {
                        self.selection = ClassicalSelection::Emitter(em.id);
                        return false;
                    }
                }
                if let Some(bid) = self.pick_body(world, wp) {
                    self.selection = ClassicalSelection::Body(bid);
                    return false;
                }
                for rs in world.ray_sources.iter().rev() {
                    if rs.contains_point(wp.x, wp.y, margin) {
                        self.selection = ClassicalSelection::RaySource(rs.id);
                        return false;
                    }
                }
                for ab in world.absorbers.iter().rev() {
                    if ab.contains_point(wp.x, wp.y, margin) {
                        self.selection = ClassicalSelection::Absorber(ab.id);
                        return false;
                    }
                }
                if let Some(cid) = self.pick_constraint(world, wp) {
                    self.selection = ClassicalSelection::Constraint(cid);
                    return false;
                }
                for fz in world.fields.iter().rev() {
                    if fz.contains_point(wp.x, wp.y) {
                        self.selection = ClassicalSelection::Field(fz.id);
                        return false;
                    }
                }
                self.selection = ClassicalSelection::None;
                false
            }
            ClassicalTool::Box => {
                let b = RigidBody {
                    name: format!("刚体方盒_{}", world.next_body_id),
                    shape: ShapeKind::Box,
                    x: wp.x,
                    y: wp.y,
                    width: 1.0,
                    height: 0.8,
                    ..Default::default()
                };
                let id = world.add_body(b);
                self.selection = ClassicalSelection::Body(id);
                true
            }
            ClassicalTool::Circle => {
                let b = RigidBody {
                    name: format!("刚体圆球_{}", world.next_body_id),
                    shape: ShapeKind::Circle,
                    x: wp.x,
                    y: wp.y,
                    radius: 0.42,
                    ..Default::default()
                };
                let id = world.add_body(b);
                self.selection = ClassicalSelection::Body(id);
                true
            }
            ClassicalTool::Particle => {
                let b = RigidBody {
                    name: format!("理想质点_{}", world.next_body_id),
                    shape: ShapeKind::Particle,
                    x: wp.x,
                    y: wp.y,
                    radius: 0.18,
                    color: "#f5ae52".into(),
                    ..Default::default()
                };
                let id = world.add_body(b);
                self.selection = ClassicalSelection::Body(id);
                true
            }
            ClassicalTool::Polygon => {
                let b = RigidBody {
                    name: format!("正多边形/棱镜_{}", world.next_body_id),
                    shape: ShapeKind::Polygon,
                    body_type: BodyType::Static,
                    x: wp.x,
                    y: wp.y,
                    angle: PI,
                    radius: 1.35,
                    sides: 3,
                    optical_mode: "glass".into(),
                    refractive_index: 1.52,
                    dispersion: 0.045,
                    ..Default::default()
                };
                let id = world.add_body(b);
                self.selection = ClassicalSelection::Body(id);
                true
            }
            ClassicalTool::Wedge => {
                let b = RigidBody {
                    name: format!("斜面劈块_{}", world.next_body_id),
                    shape: ShapeKind::Wedge,
                    body_type: BodyType::Static,
                    x: wp.x,
                    y: wp.y,
                    width: 3.0,
                    height: 1.8,
                    ..Default::default()
                };
                let id = world.add_body(b);
                self.selection = ClassicalSelection::Body(id);
                true
            }
            ClassicalTool::Arc => {
                let b = RigidBody {
                    name: format!("圆弧轨道_{}", world.next_body_id),
                    shape: ShapeKind::Arc,
                    body_type: BodyType::Static,
                    x: wp.x,
                    y: wp.y,
                    radius: 2.2,
                    arc_start: PI,
                    arc_sweep: PI,
                    ..Default::default()
                };
                let id = world.add_body(b);
                self.selection = ClassicalSelection::Body(id);
                true
            }
            ClassicalTool::Conveyor => {
                let b = RigidBody {
                    name: format!("传送带_{}", world.next_body_id),
                    shape: ShapeKind::Conveyor,
                    body_type: BodyType::Static,
                    x: wp.x,
                    y: wp.y,
                    width: 6.0,
                    height: 0.65,
                    belt_speed: 3.5,
                    mu_static: 0.5,
                    mu_dynamic: 0.4,
                    restitution: 0.0,
                    ..Default::default()
                };
                let id = world.add_body(b);
                self.selection = ClassicalSelection::Body(id);
                true
            }
            ClassicalTool::FieldZone => {
                let id = world.add_field(FieldZone {
                    name: format!("电磁场区_{}", world.next_field_id),
                    x: wp.x,
                    y: wp.y,
                    width: 3.8,
                    height: 2.8,
                    bz: 1.5,
                    ..Default::default()
                });
                self.selection = ClassicalSelection::Field(id);
                true
            }
            ClassicalTool::WindField => {
                let id = world.add_field(FieldZone {
                    name: format!("风洞气流区_{}", world.next_field_id),
                    x: wp.x,
                    y: wp.y,
                    width: 5.0,
                    height: 3.0,
                    bz: 0.0,
                    wind_vx: 6.0,
                    wind_vy: 0.0,
                    wind_drag: 0.55,
                    ..Default::default()
                });
                self.selection = ClassicalSelection::Field(id);
                true
            }
            ClassicalTool::CentralField => {
                let id = world.add_field(FieldZone {
                    name: format!("中心引力场_{}", world.next_field_id),
                    shape: "circle".into(),
                    x: wp.x,
                    y: wp.y,
                    radius: 3.5,
                    bz: 0.0,
                    central_law: "inv_sq".into(),
                    central_strength: -16.0,
                    ..Default::default()
                });
                self.selection = ClassicalSelection::Field(id);
                true
            }
            ClassicalTool::RaySource => {
                let id = world.add_ray_source(RaySource {
                    name: format!("光源_{}", world.next_ray_id),
                    x: wp.x,
                    y: wp.y,
                    ..Default::default()
                });
                self.selection = ClassicalSelection::RaySource(id);
                true
            }
            ClassicalTool::Emitter => {
                let id = world.add_emitter(ParticleEmitter {
                    name: format!("发射器_{}", world.next_emitter_id),
                    x: wp.x,
                    y: wp.y,
                    ..Default::default()
                });
                self.selection = ClassicalSelection::Emitter(id);
                true
            }
            ClassicalTool::GasGrid => {
                let ids = world.spawn_gas_grid(wp.x, wp.y, 4, 3, 0.55, 3.2, 0.6, 0.14);
                if let Some(&first) = ids.first() {
                    self.selection = ClassicalSelection::Body(first);
                }
                true
            }
            ClassicalTool::Absorber => {
                let id = world.add_absorber(AbsorberSink {
                    name: format!("吸收板_{}", world.next_absorber_id),
                    x: wp.x,
                    y: wp.y,
                    ..Default::default()
                });
                self.selection = ClassicalSelection::Absorber(id);
                true
            }
            ClassicalTool::Photogate => {
                let id = world.add_photogate(Photogate {
                    name: format!("光电门_{}", world.next_photogate_id),
                    x: wp.x,
                    y: wp.y,
                    ..Default::default()
                });
                self.selection = ClassicalSelection::Photogate(id);
                true
            }
            ClassicalTool::Probe => {
                let id = world.add_probe(FieldProbe {
                    name: format!("探针_{}", world.next_probe_id),
                    x: wp.x,
                    y: wp.y,
                    ..Default::default()
                });
                self.selection = ClassicalSelection::Probe(id);
                true
            }
            ClassicalTool::Pin => {
                let hit_ids: Vec<u64> = world
                    .bodies
                    .iter()
                    .rev()
                    .filter(|b| b.contains_point(wp.x, wp.y, 8.0 / self.scale))
                    .map(|b| b.id)
                    .collect();
                if hit_ids.len() >= 2 {
                    let id_b = hit_ids[0];
                    let id_a = hit_ids[1];
                    let local_a = world.get_body_by_id(id_a).unwrap().world_to_local(wp.x, wp.y);
                    let local_b = world.get_body_by_id(id_b).unwrap().world_to_local(wp.x, wp.y);
                    let cid = world.add_constraint(Constraint::Pin(PinJoint {
                        name: format!("铰链_{}", world.next_constraint_id),
                        body_a_id: Some(id_a),
                        local_a,
                        body_b_id: Some(id_b),
                        local_b,
                        ..Default::default()
                    }));
                    self.selection = ClassicalSelection::Constraint(cid);
                    return true;
                } else if let Some(&id_b) = hit_ids.first() {
                    let local_b = world.get_body_by_id(id_b).unwrap().world_to_local(wp.x, wp.y);
                    let cid = world.add_constraint(Constraint::Pin(PinJoint {
                        name: format!("铰链_{}", world.next_constraint_id),
                        body_a_id: None,
                        local_a: wp,
                        body_b_id: Some(id_b),
                        local_b,
                        ..Default::default()
                    }));
                    self.selection = ClassicalSelection::Constraint(cid);
                    return true;
                }
                false
            }
            ClassicalTool::Rod | ClassicalTool::Rope | ClassicalTool::Spring | ClassicalTool::Pulley | ClassicalTool::Gear => {
                let picked = self.pick_body(world, wp);
                if let Some((a_id, a_pt)) = self.joint_first_pick.take() {
                    let local_a = a_id
                        .and_then(|id| world.get_body_by_id(id))
                        .map(|b| b.world_to_local(a_pt.x, a_pt.y))
                        .unwrap_or(a_pt);
                    let local_b = picked
                        .and_then(|id| world.get_body_by_id(id))
                        .map(|b| b.world_to_local(wp.x, wp.y))
                        .unwrap_or(wp);
                    let len = (wp.x - a_pt.x).hypot(wp.y - a_pt.y).max(0.2);
                    let cid = match self.tool {
                        ClassicalTool::Spring => world.add_constraint(Constraint::Spring(SpringJoint {
                            name: format!("弹簧_{}", world.next_constraint_id),
                            body_a_id: a_id,
                            local_a,
                            body_b_id: picked,
                            local_b,
                            rest_length: len,
                            stiffness: 45.0,
                            ..Default::default()
                        })),
                        ClassicalTool::Pulley => {
                            let top_y = a_pt.y.max(wp.y) + 2.2;
                            let p_a = Vec2::new(a_pt.x, top_y);
                            let p_b = Vec2::new(wp.x, top_y);
                            let total = (p_a.y - a_pt.y).abs() + (p_b.y - wp.y).abs();
                            world.add_constraint(Constraint::Pulley(PulleyJoint {
                                name: format!("滑轮组_{}", world.next_constraint_id),
                                body_a_id: a_id,
                                local_a,
                                body_b_id: picked,
                                local_b,
                                pulley_a: p_a,
                                pulley_b: p_b,
                                total_length: total.max(0.5),
                                ..Default::default()
                            }))
                        }
                        ClassicalTool::Gear => {
                            if let (Some(id_a), Some(id_b)) = (a_id, picked) {
                                if id_a != id_b {
                                    world.add_constraint(Constraint::Gear(GearJoint {
                                        name: format!("齿轮传动_{}", world.next_constraint_id),
                                        body_a_id: Some(id_a),
                                        body_b_id: Some(id_b),
                                        ratio: -1.0,
                                        ..Default::default()
                                    }))
                                } else {
                                    return false;
                                }
                            } else {
                                return false;
                            }
                        }
                        _ => world.add_constraint(Constraint::Rod(DistanceJoint {
                            name: if self.tool == ClassicalTool::Rope {
                                format!("轻绳_{}", world.next_constraint_id)
                            } else {
                                format!("刚杆_{}", world.next_constraint_id)
                            },
                            body_a_id: a_id,
                            local_a,
                            body_b_id: picked,
                            local_b,
                            length: len,
                            rope_only: self.tool == ClassicalTool::Rope,
                            ..Default::default()
                        })),
                    };
                    self.selection = ClassicalSelection::Constraint(cid);
                    true
                } else {
                    self.joint_first_pick = Some((picked, wp));
                    false
                }
            }
            ClassicalTool::Weld => {
                let hit_ids: Vec<u64> = world
                    .bodies
                    .iter()
                    .rev()
                    .filter(|b| b.contains_point(wp.x, wp.y, 8.0 / self.scale))
                    .map(|b| b.id)
                    .collect();
                if hit_ids.len() >= 2 {
                    let id_b = hit_ids[0];
                    let id_a = hit_ids[1];
                    let ba = world.get_body_by_id(id_a).unwrap();
                    let bb = world.get_body_by_id(id_b).unwrap();
                    let local_a = ba.world_to_local(wp.x, wp.y);
                    let local_b = bb.world_to_local(wp.x, wp.y);
                    let ref_angle = bb.angle - ba.angle;
                    let cid = world.add_constraint(Constraint::Weld(WeldJoint {
                        name: format!("焊接_{}", world.next_constraint_id),
                        body_a_id: Some(id_a),
                        local_a,
                        body_b_id: Some(id_b),
                        local_b,
                        ref_angle: Some(ref_angle),
                        ..Default::default()
                    }));
                    self.selection = ClassicalSelection::Constraint(cid);
                    return true;
                } else if let Some(&id_b) = hit_ids.first() {
                    let bb = world.get_body_by_id(id_b).unwrap();
                    let local_b = bb.world_to_local(wp.x, wp.y);
                    let ref_angle = bb.angle;
                    let cid = world.add_constraint(Constraint::Weld(WeldJoint {
                        name: format!("焊接_{}", world.next_constraint_id),
                        body_a_id: None,
                        local_a: wp,
                        body_b_id: Some(id_b),
                        local_b,
                        ref_angle: Some(ref_angle),
                        ..Default::default()
                    }));
                    self.selection = ClassicalSelection::Constraint(cid);
                    return true;
                }
                false
            }
            ClassicalTool::Prismatic => {
                if let Some(id_b) = self.pick_body(world, wp) {
                    let cid = world.add_constraint(Constraint::Prismatic(PrismaticJoint {
                        name: format!("导轨副_{}", world.next_constraint_id),
                        body_a_id: None,
                        local_a: wp,
                        local_axis_a: Vec2::new(1.0, 0.0),
                        body_b_id: Some(id_b),
                        local_b: Vec2::ZERO,
                        ..Default::default()
                    }));
                    self.selection = ClassicalSelection::Constraint(cid);
                    return true;
                }
                false
            }
            ClassicalTool::Velocity | ClassicalTool::Force => false,
        }
    }
}
