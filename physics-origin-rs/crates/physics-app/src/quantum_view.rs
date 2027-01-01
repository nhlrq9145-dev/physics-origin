//! Interactive 2D Quantum Mechanics Viewport + Real-Time WebGPU Wavefunction Shader.
//! Supports placing/editing Wavepackets, Hermite Eigenmodes, Barriers, Multi-Slit Walls,
//! Harmonic/Coulomb/Circular/Linear/Lattice Potentials, Live Interference Detector Screens & Probability Current Probes.

use crate::gpu_renderer::{QuantumShaderCallback, QuantumUniforms};
use crate::i18n::Lang;
use crate::icons::Icon;
use crate::theme::{
    color32_to_rgba_f32, draw_canvas_pill, draw_grid_axis_labels, draw_minimal_scale_hud,
    ThemePalette,
};
use crate::widgets::{pill_button, show_island};
use eframe::egui::{
    self, Align2, Color32, FontId, Margin, Order, Pos2, Rect, Rounding, Sense, Shape, Stroke,
    Vec2 as EguiVec2,
};
use eframe::egui_wgpu;
use quantum_core::{
    QuantumDetector, QuantumPotential, QuantumProbe, QuantumWorld, WavePacketSource,
};
use std::f64::consts::TAU;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuantumTool {
    Select,
    GaussianPacket,
    HermiteMode,
    Barrier,
    SlitWall,
    HarmonicWell,
    DoubleWell,
    AbSolenoid,
    SternGerlach,
    CoulombWell,
    CircularWell,
    LinearSlope,
    Lattice,
    Detector,
    Probe,
    Momentum, // I: drag wavevector k arrow on a wavepacket
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuantumSelection {
    None,
    Packet(u64),
    Potential(u64),
    Detector(u64),
    Probe(u64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuantumVizMode {
    PhaseDomain,      // 0: Complex arg(ψ) phase wheel + |ψ| luminance
    Probability,      // 1: |ψ(x,y)|² probability density heatmap
    RealWave,         // 2: Signed Re(ψ) wave crests & nodal lines
    MomentumSpace,    // 3: Live FFT-shifted |φ(kx, ky)|² momentum density
    SpinPolarization, // 4: Pauli Spin-1/2 Sz (|ψ_↑|² cyan vs |ψ_↓|² magenta)
}

impl QuantumVizMode {
    pub fn as_u32(self) -> u32 {
        match self {
            Self::PhaseDomain => 0,
            Self::Probability => 1,
            Self::RealWave => 2,
            Self::MomentumSpace => 3,
            Self::SpinPolarization => 4,
        }
    }

    pub fn as_f32(self) -> f32 {
        self.as_u32() as f32
    }
}

pub struct QuantumViewState {
    pub cam_x: f64,
    pub cam_y: f64,
    pub scale: f64, // logical points per length unit
    pub show_grid: bool,
    pub show_potential: bool,
    pub show_overlays: bool,
    pub show_centroid: bool,
    pub show_current_field: bool,
    pub show_legend: bool,
    pub viz_mode: QuantumVizMode,
    pub tool: QuantumTool,
    pub selection: QuantumSelection,
    pub drag_start_world: Option<(f64, f64)>,
    pub drag_target_start: Option<(QuantumSelection, f64, f64)>,
    pub drag_resize_active: bool,
    pub context_menu: Option<(QuantumSelection, Pos2)>,
    pub measure_seed: u64,

    // Cached GPU field buffer (zero CPU repacking/allocation when paused!)
    gpu_cache: Arc<Vec<[f32; 4]>>,
    gpu_cache_epoch: u64,
    gpu_cache_mode: u32,
    gpu_cache_max_d: f32,
}

impl Default for QuantumViewState {
    fn default() -> Self {
        Self {
            cam_x: 0.0,
            cam_y: 0.0,
            scale: 28.0,
            show_grid: true,
            show_potential: true,
            show_overlays: true,
            show_centroid: true,
            show_current_field: false,
            show_legend: true,
            viz_mode: QuantumVizMode::PhaseDomain,
            tool: QuantumTool::Select,
            selection: QuantumSelection::None,
            drag_start_world: None,
            drag_target_start: None,
            drag_resize_active: false,
            context_menu: None,
            measure_seed: 1337,
            gpu_cache: Arc::new(Vec::new()),
            gpu_cache_epoch: 0,
            gpu_cache_mode: u32::MAX,
            gpu_cache_max_d: 0.01,
        }
    }
}

fn draw_arrow(painter: &egui::Painter, p0: Pos2, p1: Pos2, stroke: Stroke) {
    painter.line_segment([p0, p1], stroke);
    let d = p1 - p0;
    let len = d.length();
    if len < 3.0 {
        return;
    }
    let dir = d / len;
    let perp = EguiVec2::new(-dir.y, dir.x);
    let head = (len * 0.28).clamp(5.0, 11.0);
    let left = p1 - dir * head + perp * (head * 0.45);
    let right = p1 - dir * head - perp * (head * 0.45);
    painter.add(Shape::line(vec![left, p1, right], stroke));
}

fn rotated_rect_pts(
    cx: f64,
    cy: f64,
    w: f64,
    h: f64,
    angle: f64,
    to_scr: impl Fn(f64, f64) -> Pos2,
) -> Vec<Pos2> {
    let (sa, ca) = angle.sin_cos();
    let hw = w * 0.5;
    let hh = h * 0.5;
    [(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)]
        .into_iter()
        .map(|(lx, ly)| to_scr(cx + lx * ca - ly * sa, cy + lx * sa + ly * ca))
        .collect()
}

impl QuantumViewState {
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

    pub fn auto_fit(&mut self, world: &QuantumWorld, rect: Rect) {
        self.cam_x = 0.0;
        self.cam_y = 0.0;
        let span = (2.0 * world.half_extent).max(8.0);
        let sx = (rect.width() as f64 * 0.88) / span;
        let sy = (rect.height() as f64 * 0.88) / span;
        self.scale = sx.min(sy).clamp(8.0, 90.0);
    }

    pub fn render_and_interact(
        &mut self,
        ui: &mut egui::Ui,
        world: &mut QuantumWorld,
        palette: ThemePalette,
        lang: Lang,
        running: bool,
        inspector_open: bool,
        snap_enabled: bool,
        snap_step: f64,
    ) -> bool {
        let mut mutated = false;
        let available = ui.available_size();
        let (rect, resp) = ui.allocate_exact_size(available, Sense::click_and_drag());
        let ppp = ui.ctx().pixels_per_point();

        // 1. Cached zero-alloc GPU buffer upload (skips CPU packing completely when paused!)
        let mode_u32 = self.viz_mode.as_u32();
        if self.gpu_cache_epoch != world.state_epoch || self.gpu_cache_mode != mode_u32 {
            let mut buf = Vec::with_capacity(world.grid_n * world.grid_n);
            let md = world.pack_gpu_field_mode(mode_u32, &mut buf) as f32;
            self.gpu_cache = Arc::new(buf);
            self.gpu_cache_epoch = world.state_epoch;
            self.gpu_cache_mode = mode_u32;
            self.gpu_cache_max_d = md;
        }
        let max_d = self.gpu_cache_max_d;

        let v_scale = world
            .potentials
            .iter()
            .filter(|p| p.enabled)
            .map(|p| match p.kind.as_str() {
                "harmonic_well" => (0.5 * world.mass * p.strength * p.strength * 25.0).clamp(6.0, 40.0),
                "double_well" => (p.strength * 2.5).clamp(6.0, 40.0),
                "linear_slope" => (p.strength.hypot(p.strength_y) * 8.0).clamp(6.0, 40.0),
                _ => p.strength.abs().clamp(6.0, 60.0),
            })
            .fold(16.0_f64, f64::max);

        let show_pot_now = self.show_potential && self.viz_mode != QuantumVizMode::MomentumSpace;
        let axis_rgb = color32_to_rgba_f32(palette.axis_tint);
        let uniforms = QuantumUniforms {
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
            domain_params: [
                world.half_extent as f32,
                world.grid_n as f32,
                max_d,
                self.viz_mode.as_f32(),
            ],
            extra_params: [
                if self.show_grid { 1.0 } else { 0.0 },
                if show_pot_now { 1.0 } else { 0.0 },
                v_scale as f32,
                if world.has_state { 1.0 } else { 0.0 },
            ],
        };

        let painter = ui.painter_at(rect);
        painter.add(egui_wgpu::Callback::new_paint_callback(
            rect,
            QuantumShaderCallback {
                uniforms,
                field_data: Arc::clone(&self.gpu_cache),
            },
        ));

        if self.show_grid {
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
                    let factor = (1.0 + scroll as f64 * 0.0022).clamp(0.75, 1.35);
                    self.scale = (self.scale * factor).clamp(8.0, 120.0);
                    let (ax, ay) = self.screen_to_world(rect, hp);
                    self.cam_x += bx - ax;
                    self.cam_y += by - ay;
                }
            }
        }
        if resp.dragged_by(egui::PointerButton::Middle)
            || resp.dragged_by(egui::PointerButton::Secondary)
        {
            let d = resp.drag_delta();
            self.cam_x -= d.x as f64 / self.scale;
            self.cam_y += d.y as f64 / self.scale;
        }

        // Snap helper (Grid Snap G, Shift bypasses)
        let shift_down = ui.input(|i| i.modifiers.shift);
        let apply_snap = |wx: f64, wy: f64| -> (f64, f64) {
            if snap_enabled && !shift_down && snap_step > 1e-6 {
                ((wx / snap_step).round() * snap_step, (wy / snap_step).round() * snap_step)
            } else {
                (wx, wy)
            }
        };

        // 3. Left-Click Placement / Selection / Dragging / Momentum Drag
        let pick_margin = (14.0 / self.scale).max(0.35);
        let hit_test = |w: &QuantumWorld, wx: f64, wy: f64| -> QuantumSelection {
            for pr in w.probes.iter().rev() {
                if pr.contains_point(wx, wy, pick_margin) {
                    return QuantumSelection::Probe(pr.id);
                }
            }
            for det in w.detectors.iter().rev() {
                if det.contains_point(wx, wy, pick_margin) {
                    return QuantumSelection::Detector(det.id);
                }
            }
            for pk in w.packets.iter().rev() {
                if pk.contains_point(wx, wy, pick_margin) {
                    return QuantumSelection::Packet(pk.id);
                }
            }
            for pot in w.potentials.iter().rev() {
                if pot.contains_point(wx, wy, pick_margin) {
                    return QuantumSelection::Potential(pot.id);
                }
            }
            QuantumSelection::None
        };

        // Clean Right-Click on object -> quick context menu (Delete / Select); on empty canvas -> back to Select tool
        if resp.clicked_by(egui::PointerButton::Secondary) {
            if let Some(pos) = resp.interact_pointer_pos() {
                let (raw_wx, raw_wy) = self.screen_to_world(rect, pos);
                let hit = hit_test(world, raw_wx, raw_wy);
                if hit != QuantumSelection::None {
                    self.selection = hit;
                    self.context_menu = Some((hit, pos));
                } else {
                    self.context_menu = None;
                    self.tool = QuantumTool::Select;
                }
            }
        }

        if resp.clicked_by(egui::PointerButton::Primary) {
            self.context_menu = None;
            if let Some(pos) = resp.interact_pointer_pos() {
                let (raw_wx, raw_wy) = self.screen_to_world(rect, pos);
                let (wx, wy) = apply_snap(raw_wx, raw_wy);
                let half = world.half_extent - 0.5;
                let cx = wx.clamp(-half, half);
                let cy = wy.clamp(-half, half);

                match self.tool {
                    QuantumTool::Select | QuantumTool::Momentum => {
                        self.selection = hit_test(world, raw_wx, raw_wy);
                    }
                    QuantumTool::GaussianPacket => {
                        let id = world.add_packet(WavePacketSource {
                            name: format!("{} {}", lang.pick("高斯波包", "Gaussian Packet"), world.packets.len() + 1),
                            kind: "gaussian".to_string(),
                            x: cx,
                            y: cy,
                            kx: 4.5,
                            ky: 0.0,
                            sigma_x: 1.2,
                            sigma_y: 1.2,
                            ..Default::default()
                        });
                        self.selection = QuantumSelection::Packet(id);
                        mutated = true;
                    }
                    QuantumTool::HermiteMode => {
                        let id = world.add_packet(WavePacketSource {
                            name: format!("{} {}", lang.pick("本征态模", "Hermite Mode"), world.packets.len() + 1),
                            kind: "hermite".to_string(),
                            x: cx,
                            y: cy,
                            kx: 0.0,
                            ky: 0.0,
                            nx: 1,
                            ny: 0,
                            omega_ref: 0.8,
                            ..Default::default()
                        });
                        self.selection = QuantumSelection::Packet(id);
                        mutated = true;
                    }
                    QuantumTool::Barrier => {
                        let id = world.add_potential(QuantumPotential {
                            name: format!("{} {}", lang.pick("隧穿势垒", "Tunnel Barrier"), world.potentials.len() + 1),
                            kind: "barrier".to_string(),
                            x: cx,
                            y: cy,
                            width: 0.8,
                            height: 16.0,
                            strength: 14.0,
                            ..Default::default()
                        });
                        self.selection = QuantumSelection::Potential(id);
                        mutated = true;
                    }
                    QuantumTool::SlitWall => {
                        let id = world.add_potential(QuantumPotential {
                            name: format!("{} {}", lang.pick("双缝挡板", "Double-Slit Wall"), world.potentials.len() + 1),
                            kind: "slit_wall".to_string(),
                            x: cx,
                            y: cy,
                            width: 0.7,
                            height: 22.0,
                            strength: 80.0,
                            slit_count: 2,
                            slit_width: 0.9,
                            slit_sep: 2.6,
                            ..Default::default()
                        });
                        self.selection = QuantumSelection::Potential(id);
                        mutated = true;
                    }
                    QuantumTool::HarmonicWell => {
                        let id = world.add_potential(QuantumPotential {
                            name: format!("{} {}", lang.pick("谐振子势阱", "Harmonic Well"), world.potentials.len() + 1),
                            kind: "harmonic_well".to_string(),
                            x: cx,
                            y: cy,
                            strength: 0.8,
                            strength_y: 0.8,
                            ..Default::default()
                        });
                        self.selection = QuantumSelection::Potential(id);
                        mutated = true;
                    }
                    QuantumTool::DoubleWell => {
                        let id = world.add_potential(QuantumPotential {
                            name: format!("{} {}", lang.pick("双势阱", "Double Well"), world.potentials.len() + 1),
                            kind: "double_well".to_string(),
                            x: cx,
                            y: cy,
                            strength: 5.0,
                            strength_y: 1.0,
                            slit_sep: 3.6,
                            ..Default::default()
                        });
                        self.selection = QuantumSelection::Potential(id);
                        mutated = true;
                    }
                    QuantumTool::AbSolenoid => {
                        let id = world.add_potential(QuantumPotential {
                            name: format!("{} {}", lang.pick("AB 磁通螺线管", "AB Solenoid"), world.potentials.len() + 1),
                            kind: "ab_solenoid".to_string(),
                            x: cx,
                            y: cy,
                            radius: 0.5,
                            strength: 0.5, // Half flux quantum Φ₀/2 flips fringes!
                            ..Default::default()
                        });
                        self.selection = QuantumSelection::Potential(id);
                        mutated = true;
                    }
                    QuantumTool::SternGerlach => {
                        world.spin_enabled = true;
                        self.viz_mode = QuantumVizMode::SpinPolarization;
                        let id = world.add_potential(QuantumPotential {
                            name: format!("{} {}", lang.pick("施特恩-格拉赫磁体", "Stern-Gerlach Magnet"), world.potentials.len() + 1),
                            kind: "stern_gerlach".to_string(),
                            x: cx,
                            y: cy,
                            width: 10.0,
                            height: 18.0,
                            strength: 2.5,
                            strength_y: 0.0,
                            ..Default::default()
                        });
                        self.selection = QuantumSelection::Potential(id);
                        mutated = true;
                    }
                    QuantumTool::CoulombWell => {
                        let id = world.add_potential(QuantumPotential {
                            name: format!("{} {}", lang.pick("库仑原子核势", "Coulomb Atom"), world.potentials.len() + 1),
                            kind: "coulomb".to_string(),
                            x: cx,
                            y: cy,
                            strength: -16.0,
                            softness: 0.45,
                            ..Default::default()
                        });
                        self.selection = QuantumSelection::Potential(id);
                        mutated = true;
                    }
                    QuantumTool::CircularWell => {
                        let id = world.add_potential(QuantumPotential {
                            name: format!("{} {}", lang.pick("圆形量子点阱", "Quantum Dot"), world.potentials.len() + 1),
                            kind: "circular_well".to_string(),
                            x: cx,
                            y: cy,
                            radius: 2.8,
                            strength: -14.0,
                            ..Default::default()
                        });
                        self.selection = QuantumSelection::Potential(id);
                        mutated = true;
                    }
                    QuantumTool::LinearSlope => {
                        let id = world.add_potential(QuantumPotential {
                            name: format!("{} {}", lang.pick("匀强斜坡势", "Linear Force Field"), world.potentials.len() + 1),
                            kind: "linear_slope".to_string(),
                            x: cx,
                            y: cy,
                            strength: 0.0,
                            strength_y: -1.5,
                            ..Default::default()
                        });
                        self.selection = QuantumSelection::Potential(id);
                        mutated = true;
                    }
                    QuantumTool::Lattice => {
                        let id = world.add_potential(QuantumPotential {
                            name: format!("{} {}", lang.pick("周期晶格势", "Crystal Lattice"), world.potentials.len() + 1),
                            kind: "lattice".to_string(),
                            x: cx,
                            y: cy,
                            width: 10.0,
                            height: 12.0,
                            strength: 12.0,
                            slit_sep: 2.2,
                            ..Default::default()
                        });
                        self.selection = QuantumSelection::Potential(id);
                        mutated = true;
                    }
                    QuantumTool::Detector => {
                        let id = world.add_detector(QuantumDetector {
                            name: format!("{} {}", lang.pick("干涉探测屏", "Detector Screen"), world.detectors.len() + 1),
                            x: cx,
                            y: cy,
                            length: 16.0,
                            bins: 64,
                            ..Default::default()
                        });
                        self.selection = QuantumSelection::Detector(id);
                        mutated = true;
                    }
                    QuantumTool::Probe => {
                        let id = world.add_probe(QuantumProbe {
                            name: format!("{} {}", lang.pick("概率流探针", "Quantum Probe"), world.probes.len() + 1),
                            x: cx,
                            y: cy,
                            radius: 1.5,
                            ..Default::default()
                        });
                        self.selection = QuantumSelection::Probe(id);
                        mutated = true;
                    }
                }
            }
        }

        // Helper: compute active corner/radius resize handle world position for selected element
        let resize_handle_world = |w: &QuantumWorld, sel: QuantumSelection| -> Option<(f64, f64)> {
            match sel {
                QuantumSelection::Potential(id) => w.potentials.iter().find(|p| p.id == id).and_then(|pot| match pot.kind.as_str() {
                    "barrier" | "slit_wall" | "lattice" | "stern_gerlach" => {
                        let (sa, ca) = pot.angle.sin_cos();
                        let lx = pot.width * 0.5;
                        let ly = pot.height * 0.5;
                        Some((pot.x + lx * ca - ly * sa, pot.y + lx * sa + ly * ca))
                    }
                    "circular_well" | "ab_solenoid" => Some((pot.x + pot.radius, pot.y)),
                    "double_well" => Some((pot.x + pot.slit_sep * 0.5, pot.y)),
                    _ => None,
                }),
                QuantumSelection::Detector(id) => w.detectors.iter().find(|d| d.id == id).map(|det| det.endpoints().1),
                QuantumSelection::Probe(id) => w.probes.iter().find(|p| p.id == id).map(|pr| (pr.x + pr.radius, pr.y)),
                QuantumSelection::Packet(id) => w.packets.iter().find(|p| p.id == id && p.kind == "gaussian").map(|pk| (pk.x + pk.sigma_x, pk.y)),
                QuantumSelection::None => None,
            }
        };

        // Dragging objects (Select), corner resize handle (Select), or wavevector k (Momentum I)
        if resp.drag_started_by(egui::PointerButton::Primary) {
            self.context_menu = None;
            self.drag_resize_active = false;
            if let Some(pos) = resp.interact_pointer_pos() {
                let (wx, wy) = self.screen_to_world(rect, pos);
                // First check active resize handle (within 13px)
                let hit_handle = if self.tool == QuantumTool::Select && self.viz_mode != QuantumVizMode::MomentumSpace {
                    resize_handle_world(world, self.selection)
                        .map(|(hx, hy)| self.world_to_screen(rect, hx, hy).distance(pos) <= 13.0)
                        .unwrap_or(false)
                } else {
                    false
                };
                if hit_handle {
                    self.drag_resize_active = true;
                    self.drag_start_world = Some((wx, wy));
                    self.drag_target_start = Some((self.selection, 0.0, 0.0));
                } else {
                    let hit = hit_test(world, wx, wy);
                    if hit != QuantumSelection::None {
                        self.selection = hit;
                        let origin = match hit {
                            QuantumSelection::Packet(id) => world.packets.iter().find(|p| p.id == id).map(|p| (p.x, p.y)),
                            QuantumSelection::Potential(id) => world.potentials.iter().find(|p| p.id == id).map(|p| (p.x, p.y)),
                            QuantumSelection::Detector(id) => world.detectors.iter().find(|d| d.id == id).map(|d| (d.x, d.y)),
                            QuantumSelection::Probe(id) => world.probes.iter().find(|p| p.id == id).map(|p| (p.x, p.y)),
                            QuantumSelection::None => None,
                        };
                        if let Some((ox, oy)) = origin {
                            self.drag_start_world = Some((wx, wy));
                            self.drag_target_start = Some((hit, ox, oy));
                        }
                    }
                }
            }
        }

        if resp.dragged_by(egui::PointerButton::Primary) {
            if let (Some(pos), Some((sx, sy)), Some((sel, ox, oy))) = (
                resp.interact_pointer_pos(),
                self.drag_start_world,
                self.drag_target_start,
            ) {
                let (wx, wy) = self.screen_to_world(rect, pos);
                let half = world.half_extent - 0.3;
                if self.drag_resize_active {
                    match sel {
                        QuantumSelection::Potential(id) => {
                            if let Some(pot) = world.potentials.iter_mut().find(|p| p.id == id) {
                                let dx = wx - pot.x;
                                let dy = wy - pot.y;
                                match pot.kind.as_str() {
                                    "barrier" | "slit_wall" | "lattice" | "stern_gerlach" => {
                                        let (sa, ca) = (-pot.angle).sin_cos();
                                        let lx = (dx * ca - dy * sa).abs();
                                        let ly = (dx * sa + dy * ca).abs();
                                        pot.width = (2.0 * lx).clamp(0.25, 22.0);
                                        pot.height = (2.0 * ly).clamp(0.6, 24.0);
                                    }
                                    "circular_well" => pot.radius = dx.hypot(dy).clamp(0.4, 10.0),
                                    "ab_solenoid" => pot.radius = dx.hypot(dy).clamp(0.35, 2.5),
                                    "double_well" => pot.slit_sep = (2.0 * dx.abs()).clamp(1.2, 8.0),
                                    _ => {}
                                }
                            }
                            world.rebuild_potential_grid();
                            if world.has_state {
                                world.refresh_telemetry();
                            }
                            mutated = true;
                        }
                        QuantumSelection::Detector(id) => {
                            if let Some(det) = world.detectors.iter_mut().find(|d| d.id == id) {
                                det.length = (2.0 * (wx - det.x).hypot(wy - det.y)).clamp(2.0, 22.0);
                                if !running {
                                    det.reset_runtime();
                                }
                            }
                            mutated = true;
                        }
                        QuantumSelection::Probe(id) => {
                            if let Some(pr) = world.probes.iter_mut().find(|p| p.id == id) {
                                pr.radius = (wx - pr.x).hypot(wy - pr.y).clamp(0.3, 6.0);
                            }
                            mutated = true;
                        }
                        QuantumSelection::Packet(id) => {
                            if let Some(pk) = world.packets.iter_mut().find(|p| p.id == id) {
                                let r = (wx - pk.x).hypot(wy - pk.y).clamp(0.35, 4.0);
                                pk.sigma_x = r;
                                pk.sigma_y = r;
                            }
                            if !running && world.time < 1e-4 {
                                world.rebuild_from_sources();
                            }
                            mutated = true;
                        }
                        QuantumSelection::None => {}
                    }
                } else {
                    match self.tool {
                    QuantumTool::Select => {
                        let (nx, ny) = apply_snap(ox + (wx - sx), oy + (wy - sy));
                        let nx = nx.clamp(-half, half);
                        let ny = ny.clamp(-half, half);
                        match sel {
                            QuantumSelection::Packet(id) => {
                                if let Some(pk) = world.packets.iter_mut().find(|p| p.id == id) {
                                    pk.x = nx;
                                    pk.y = ny;
                                }
                                if !running {
                                    world.rebuild_from_sources();
                                }
                                mutated = true;
                            }
                            QuantumSelection::Potential(id) => {
                                if let Some(pot) = world.potentials.iter_mut().find(|p| p.id == id) {
                                    pot.x = nx;
                                    pot.y = ny;
                                }
                                world.rebuild_potential_grid();
                                if world.has_state {
                                    world.refresh_telemetry();
                                }
                                mutated = true;
                            }
                            QuantumSelection::Detector(id) => {
                                if let Some(det) = world.detectors.iter_mut().find(|d| d.id == id) {
                                    det.x = nx;
                                    det.y = ny;
                                    if !running {
                                        det.reset_runtime();
                                    }
                                }
                                mutated = true;
                            }
                            QuantumSelection::Probe(id) => {
                                if let Some(pr) = world.probes.iter_mut().find(|p| p.id == id) {
                                    pr.x = nx;
                                    pr.y = ny;
                                }
                                mutated = true;
                            }
                            QuantumSelection::None => {}
                        }
                    }
                    QuantumTool::Momentum => {
                        if let QuantumSelection::Packet(id) = sel {
                            if let Some(pk) = world.packets.iter_mut().find(|p| p.id == id) {
                                let mut dkx = (wx - pk.x) * 1.4;
                                let mut dky = (wy - pk.y) * 1.4;
                                if shift_down {
                                    if dkx.abs() >= dky.abs() {
                                        dky = 0.0;
                                    } else {
                                        dkx = 0.0;
                                    }
                                }
                                pk.kx = dkx.clamp(-14.0, 14.0);
                                pk.ky = dky.clamp(-14.0, 14.0);
                            }
                            if !running {
                                world.rebuild_from_sources();
                            }
                            mutated = true;
                        }
                    }
                    _ => {}
                }
                }
            }
        }
        if resp.drag_stopped_by(egui::PointerButton::Primary) {
            self.drag_start_world = None;
            self.drag_target_start = None;
            self.drag_resize_active = false;
        }

        // 4. Crisp Vector Overlays (hidden in Momentum Space mode where k-space spectrum is shown cleanly)
        let to_scr = |wx: f64, wy: f64| self.world_to_screen(rect, wx, wy);
        let in_k_space = self.viz_mode == QuantumVizMode::MomentumSpace;

        if in_k_space {
            let k_pill = lang.pick(
                "动量空间 |φ(kx, ky)|² · 中心原点 k=(0,0)",
                "Momentum Space |φ(kx, ky)|² · Origin k=(0,0)",
            );
            let kp_font = FontId::monospace(10.5);
            let kp_w = painter
                .layout_no_wrap(k_pill.to_string(), kp_font.clone(), palette.text)
                .size()
                .x
                + 34.0;
            draw_canvas_pill(
                &painter,
                Pos2::new(rect.center().x - kp_w * 0.5, rect.min.y + 66.0),
                k_pill,
                kp_font,
                palette.text,
                Some(palette.accent),
                palette,
            );
        }

        // 4a. Potentials outlines & interactive handles
        if self.show_overlays && !in_k_space {
            for pot in &world.potentials {
                let is_sel = self.selection == QuantumSelection::Potential(pot.id);
                let col = if !pot.enabled {
                    palette.text_muted
                } else if is_sel {
                    palette.accent
                } else if pot.strength < 0.0 {
                    Color32::from_rgb(56, 189, 248)
                } else {
                    palette.text_secondary
                };
                let sw: f32 = if is_sel { 2.0_f32 } else { 1.15_f32 };

                match pot.kind.as_str() {
                    "barrier" | "lattice" => {
                        let pts = rotated_rect_pts(pot.x, pot.y, pot.width, pot.height, pot.angle, to_scr);
                        painter.add(Shape::closed_line(pts, Stroke::new(sw, col)));
                        if pot.kind == "lattice" {
                            let c = to_scr(pot.x, pot.y);
                            painter.text(
                                Pos2::new(c.x, c.y - (pot.height * 0.5 * self.scale) as f32 - 8.0),
                                Align2::CENTER_BOTTOM,
                                format!("{} (a={:.1})", pot.name, pot.slit_sep),
                                FontId::proportional(10.0),
                                col,
                            );
                        }
                    }
                    "slit_wall" => {
                        // Draw solid wall segments leaving exact slits visibly open!
                        let n_slit = pot.slit_count.clamp(1, 5);
                        let hw_slit = pot.slit_width.max(0.15) * 0.5;
                        let sep = pot.slit_sep.max(pot.slit_width + 0.2);
                        let center_off = 0.5 * (n_slit as f64 - 1.0) * sep;
                        let half_h = pot.height * 0.5;
                        let mut cuts: Vec<(f64, f64)> = (0..n_slit)
                            .map(|k| {
                                let sy = k as f64 * sep - center_off;
                                ((sy - hw_slit).max(-half_h), (sy + hw_slit).min(half_h))
                            })
                            .collect();
                        cuts.sort_by(|a, b| a.0.total_cmp(&b.0));

                        let (sa, ca) = pot.angle.sin_cos();
                        let mut cur_y = -half_h;
                        let draw_seg = |y0: f64, y1: f64| {
                            if y1 - y0 < 0.04 {
                                return;
                            }
                            let mid_y = 0.5 * (y0 + y1);
                            let seg_h = y1 - y0;
                            let cx = pot.x - mid_y * sa;
                            let cy = pot.y + mid_y * ca;
                            let pts = rotated_rect_pts(cx, cy, pot.width, seg_h, pot.angle, to_scr);
                            let fill = Color32::from_rgba_unmultiplied(
                                col.r(),
                                col.g(),
                                col.b(),
                                if palette.dark { 72 } else { 54 },
                            );
                            painter.add(Shape::convex_polygon(pts, fill, Stroke::new(sw, col)));
                        };
                        for (s0, s1) in cuts {
                            draw_seg(cur_y, s0);
                            cur_y = cur_y.max(s1);
                        }
                        draw_seg(cur_y, half_h);
                    }
                    "circular_well" => {
                        let c = to_scr(pot.x, pot.y);
                        let r_px = (pot.radius * self.scale) as f32;
                        painter.circle_stroke(c, r_px, Stroke::new(sw, col));
                        painter.circle_filled(c, 3.0, col);
                    }
                    "harmonic_well" => {
                        let c = to_scr(pot.x, pot.y);
                        for k in 1..=3 {
                            let r_px = (k as f64 * 1.6 * self.scale) as f32;
                            painter.circle_stroke(
                                c,
                                r_px,
                                Stroke::new(
                                    if is_sel && k == 1 { 1.8_f32 } else { 0.85_f32 },
                                    Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), if k == 1 { 180 } else { 95 }),
                                ),
                            );
                        }
                        painter.circle_filled(c, 3.5, col);
                        painter.text(
                            Pos2::new(c.x, c.y + 12.0),
                            Align2::CENTER_TOP,
                            format!("ω=({:.2},{:.2})", pot.strength, if pot.strength_y.abs() > 1e-6 { pot.strength_y } else { pot.strength }),
                            FontId::monospace(9.8),
                            col,
                        );
                    }
                    "double_well" => {
                        let a = (pot.slit_sep * 0.5).max(0.4);
                        let c = to_scr(pot.x, pot.y);
                        let p_l = to_scr(pot.x - a, pot.y);
                        let p_r = to_scr(pot.x + a, pot.y);
                        painter.line_segment([p_l, p_r], Stroke::new(1.1_f32, col));
                        painter.circle_stroke(p_l, (0.7 * self.scale) as f32, Stroke::new(sw, col));
                        painter.circle_stroke(p_r, (0.7 * self.scale) as f32, Stroke::new(sw, col));
                        painter.circle_filled(p_l, 3.0, col);
                        painter.circle_filled(p_r, 3.0, col);
                        painter.text(
                            Pos2::new(c.x, c.y + 18.0),
                            Align2::CENTER_TOP,
                            format!("V₀={:.1} · 2a={:.1}", pot.strength, pot.slit_sep),
                            FontId::monospace(9.8),
                            col,
                        );
                    }
                    "ab_solenoid" => {
                        let c = to_scr(pot.x, pot.y);
                        let r_px = (pot.radius.clamp(0.35, 3.0) * self.scale) as f32;
                        let ab_col = if is_sel { palette.accent } else { Color32::from_rgb(192, 132, 252) };
                        painter.circle_filled(c, r_px, Color32::from_rgba_unmultiplied(15, 18, 28, 225));
                        painter.circle_stroke(c, r_px, Stroke::new(sw + 0.6_f32, ab_col));
                        painter.circle_filled(c, 3.0, ab_col);
                        painter.text(
                            Pos2::new(c.x, c.y - r_px - 8.0),
                            Align2::CENTER_BOTTOM,
                            format!("Φ={:+.2}Φ₀", pot.strength),
                            FontId::monospace(10.0),
                            ab_col,
                        );
                    }
                    "stern_gerlach" => {
                        let sg_col = if is_sel { palette.accent } else { Color32::from_rgb(244, 114, 182) };
                        let pts = rotated_rect_pts(pot.x, pot.y, pot.width, pot.height, pot.angle, to_scr);
                        let fill = Color32::from_rgba_unmultiplied(sg_col.r(), sg_col.g(), sg_col.b(), if palette.dark { 20 } else { 14 });
                        painter.add(Shape::convex_polygon(pts, fill, Stroke::new(sw, sg_col)));
                        let top = to_scr(pot.x, pot.y + pot.height * 0.5);
                        let bot = to_scr(pot.x, pot.y - pot.height * 0.5);
                        painter.text(
                            Pos2::new(top.x, top.y + 8.0),
                            Align2::CENTER_TOP,
                            format!("N (|↑>) · ∂Bz/∂y={:+.1}", pot.strength),
                            FontId::monospace(10.0),
                            Color32::from_rgb(56, 189, 248),
                        );
                        painter.text(
                            Pos2::new(bot.x, bot.y - 8.0),
                            Align2::CENTER_BOTTOM,
                            "S (|↓>)",
                            FontId::monospace(10.0),
                            sg_col,
                        );
                    }
                    "coulomb" => {
                        let c = to_scr(pot.x, pot.y);
                        painter.circle_filled(c, 5.5, col);
                        painter.circle_stroke(c, 13.0, Stroke::new(sw, col));
                        painter.text(
                            Pos2::new(c.x, c.y + 16.0),
                            Align2::CENTER_TOP,
                            format!("Z={:+.1}", pot.strength),
                            FontId::monospace(9.8),
                            col,
                        );
                    }
                    "linear_slope" => {
                        let c = to_scr(pot.x, pot.y);
                        painter.circle_stroke(c, 8.0, Stroke::new(sw, col));
                        let fmag = pot.strength.hypot(pot.strength_y).max(1e-4);
                        let tip = to_scr(
                            pot.x + (pot.strength / fmag) * 2.2,
                            pot.y + (pot.strength_y / fmag) * 2.2,
                        );
                        draw_arrow(&painter, c, tip, Stroke::new(2.0_f32, col));
                        painter.text(
                            Pos2::new(c.x, c.y - 12.0),
                            Align2::CENTER_BOTTOM,
                            format!("F=({:+.1},{:+.1})", pot.strength, pot.strength_y),
                            FontId::monospace(9.8),
                            col,
                        );
                    }
                    _ => {}
                }
            }

            // 4b. Wavepacket Source Markers (full ring+k at t=0 or selected; subtle clickable anchor while evolved!)
            for pk in &world.packets {
                let is_sel = self.selection == QuantumSelection::Packet(pk.id);
                let c = to_scr(pk.x, pk.y);
                let col = if is_sel { palette.accent } else { palette.accent_secondary };
                if (running || world.time > 1e-4) && !is_sel {
                    // Subtle always-clickable source anchor dot so user can still select/right-click delete!
                    painter.circle_stroke(
                        c,
                        4.5,
                        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 110)),
                    );
                    continue;
                }
                let r_px = (pk.sigma_x.max(pk.sigma_y).clamp(0.5, 2.5) * self.scale) as f32;
                painter.circle_stroke(
                    c,
                    r_px,
                    Stroke::new(
                        if is_sel { 1.8_f32 } else { 1.0_f32 },
                        Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), if is_sel { 220 } else { 130 }),
                    ),
                );
                painter.circle_filled(c, 3.2, col);
                let kmag = pk.kx.hypot(pk.ky);
                if kmag > 0.05 {
                    let tip = to_scr(pk.x + pk.kx * 0.55, pk.y + pk.ky * 0.55);
                    draw_arrow(&painter, c, tip, Stroke::new(2.0_f32, col));
                    painter.text(
                        Pos2::new(tip.x + 6.0, tip.y - 6.0),
                        Align2::LEFT_BOTTOM,
                        format!("k=({:.1},{:.1})", pk.kx, pk.ky),
                        FontId::monospace(9.8),
                        col,
                    );
                } else if pk.kind == "hermite" {
                    painter.text(
                        Pos2::new(c.x, c.y - r_px - 4.0),
                        Align2::CENTER_BOTTOM,
                        format!("|{},{}>", pk.nx, pk.ny),
                        FontId::monospace(10.0),
                        col,
                    );
                }
            }
        }

        // 4c. Live Quantum Interference Detector Screens + Real-Time Fringe Curve!
        if !in_k_space {
        for det in &world.detectors {
            let is_sel = self.selection == QuantumSelection::Detector(det.id);
            let ((ax, ay), (bx, by)) = det.endpoints();
            let pa = to_scr(ax, ay);
            let pb = to_scr(bx, by);
            let base_col = if is_sel { palette.accent } else { Color32::from_rgb(56, 226, 198) };
            painter.line_segment([pa, pb], Stroke::new(if is_sel { 2.8_f32 } else { 2.0_f32 }, base_col));
            painter.circle_filled(pa, 3.2, base_col);
            painter.circle_filled(pb, 3.2, base_col);

            // Plot accumulated probability fringe profile along screen normal!
            let bins = det.profile.len();
            if bins >= 2 && det.peak_val > 1e-8 {
                let (sa, ca) = det.angle.sin_cos();
                // Screen normal pointing outward (right for vertical screen angle=0)
                let nx = ca;
                let ny = sa;
                let max_h_world = 2.6_f64;
                let mut curve_pts = Vec::with_capacity(bins);
                for (i, &val) in det.profile.iter().enumerate() {
                    let f = (i as f64 + 0.5) / bins as f64;
                    let sx = ax + (bx - ax) * f;
                    let sy = ay + (by - ay) * f;
                    let h = (val / det.peak_val).clamp(0.0, 1.0) * max_h_world;
                    curve_pts.push(to_scr(sx + nx * h, sy + ny * h));
                }
                // Soft glow ribbon + crisp interference fringe line
                let glow = Color32::from_rgba_unmultiplied(base_col.r(), base_col.g(), base_col.b(), 64);
                for (i, &val) in det.profile.iter().enumerate() {
                    let f = (i as f64 + 0.5) / bins as f64;
                    let sx = ax + (bx - ax) * f;
                    let sy = ay + (by - ay) * f;
                    let h = (val / det.peak_val).clamp(0.0, 1.0) * max_h_world;
                    if h > 0.03 {
                        painter.line_segment(
                            [to_scr(sx, sy), to_scr(sx + nx * h, sy + ny * h)],
                            Stroke::new(2.2_f32, glow),
                        );
                    }
                }
                painter.add(Shape::line(curve_pts, Stroke::new(2.0_f32, base_col)));
            }

            let det_txt = format!("{} · Φ={:.3}", det.name, det.total_flux);
            let det_font = FontId::monospace(10.0);
            let det_w = painter.layout_no_wrap(det_txt.clone(), det_font.clone(), palette.text).size().x + 34.0;
            draw_canvas_pill(
                &painter,
                Pos2::new(pb.x - det_w * 0.5, pb.y - 26.0),
                &det_txt,
                det_font,
                palette.text,
                Some(base_col),
                palette,
            );
        }

        // 4d. Quantum Regional Probability & Probability Current J Probes
        for pr in &world.probes {
            let is_sel = self.selection == QuantumSelection::Probe(pr.id);
            let c = to_scr(pr.x, pr.y);
            let r_px = (pr.radius * self.scale) as f32;
            let col = if is_sel { palette.accent } else { Color32::from_rgb(250, 204, 21) };
            let fill = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), if palette.dark { 22 } else { 18 });
            painter.circle_filled(c, r_px, fill);
            painter.circle_stroke(c, r_px, Stroke::new(if is_sel { 2.0_f32 } else { 1.3_f32 }, col));

            let rd = world.sample_probe(pr);
            let jmag = rd.jx.hypot(rd.jy);
            if jmag > 1e-4 {
                let scale_j = (1.6 / jmag.max(0.4)).min(6.0);
                let tip = to_scr(pr.x + rd.jx * scale_j, pr.y + rd.jy * scale_j);
                draw_arrow(&painter, c, tip, Stroke::new(1.9_f32, col));
            }
            let pr_txt = format!("P={:.1}% · |J|={:.2}", rd.prob_in_region * 100.0, jmag);
            let pr_font = FontId::monospace(10.0);
            let pr_w = painter.layout_no_wrap(pr_txt.clone(), pr_font.clone(), palette.text).size().x + 34.0;
            draw_canvas_pill(
                &painter,
                Pos2::new(c.x - pr_w * 0.5, c.y - r_px - 28.0),
                &pr_txt,
                pr_font,
                palette.text,
                Some(col),
                palette,
            );
        }

        // 4e. Ehrenfest Centroid <x>,<y> + 1σ Uncertainty Ellipse
        if self.show_centroid && world.has_state && world.telemetry.norm > 0.02 {
            let tel = world.telemetry;
            let cc = to_scr(tel.mean_x, tel.mean_y);
            let col = if palette.dark {
                Color32::from_rgba_unmultiplied(248, 250, 252, 210)
            } else {
                Color32::from_rgba_unmultiplied(15, 23, 42, 200)
            };
            // 1σ ellipse
            let rx = (tel.sigma_x * self.scale).clamp(4.0, 260.0);
            let ry = (tel.sigma_y * self.scale).clamp(4.0, 260.0);
            let mut ell = Vec::with_capacity(33);
            for i in 0..=32 {
                let a = i as f64 * TAU / 32.0;
                ell.push(Pos2::new(
                    cc.x + (a.cos() * rx) as f32,
                    cc.y - (a.sin() * ry) as f32,
                ));
            }
            painter.add(Shape::line(
                ell,
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 110)),
            ));
            // Crisp crosshair
            painter.line_segment([Pos2::new(cc.x - 6.0, cc.y), Pos2::new(cc.x + 6.0, cc.y)], Stroke::new(1.5_f32, col));
            painter.line_segment([Pos2::new(cc.x, cc.y - 6.0), Pos2::new(cc.x, cc.y + 6.0)], Stroke::new(1.5_f32, col));
        }

        // 4f. Born-Rule Measurement Collapse Hit Markers
        for (idx, &(hx, hy)) in world.measurement_hits.iter().enumerate() {
            let p = to_scr(hx, hy);
            let is_latest = idx + 1 == world.measurement_hits.len();
            let col = if is_latest {
                Color32::from_rgb(244, 63, 94)
            } else {
                Color32::from_rgba_unmultiplied(244, 63, 94, 145)
            };
            let r: f32 = if is_latest { 5.5_f32 } else { 3.2_f32 };
            painter.add(Shape::closed_line(
                vec![
                    Pos2::new(p.x, p.y - r),
                    Pos2::new(p.x + r, p.y),
                    Pos2::new(p.x, p.y + r),
                    Pos2::new(p.x - r, p.y),
                ],
                Stroke::new(if is_latest { 2.0_f32 } else { 1.2_f32 }, col),
            ));
            if is_latest {
                painter.circle_filled(p, 2.2, col);
            }
        }

        // 4f2. Live Probability Current Streamlines J(x,y) Vector Field Overlay!
        if self.show_current_field && world.has_state {
            let j_pts = world.sample_current_grid(18);
            let max_j = j_pts
                .iter()
                .map(|v| v.2.hypot(v.3))
                .fold(1e-5_f64, f64::max);
            let j_col_base = if palette.dark {
                Color32::from_rgb(250, 204, 21)
            } else {
                Color32::from_rgb(217, 119, 6)
            };
            for (wx, wy, jx, jy, _) in j_pts {
                let mag = jx.hypot(jy);
                if mag < max_j * 0.04 {
                    continue;
                }
                let norm_m = (mag / max_j).sqrt().clamp(0.2, 1.0);
                let len_w = 0.32 + 0.72 * norm_m;
                let p0 = to_scr(wx, wy);
                let p1 = to_scr(wx + (jx / mag) * len_w, wy + (jy / mag) * len_w);
                let alpha = (95.0 + 145.0 * norm_m) as u8;
                let jc = Color32::from_rgba_unmultiplied(j_col_base.r(), j_col_base.g(), j_col_base.b(), alpha);
                draw_arrow(&painter, p0, p1, Stroke::new(1.35_f32, jc));
            }
        }

        // 4f3. Crisp Direct Drag-Resize Handle on Selected Element
        if self.tool == QuantumTool::Select {
            if let Some((hx, hy)) = resize_handle_world(world, self.selection) {
                let hp = to_scr(hx, hy);
                let h_rect = Rect::from_center_size(hp, EguiVec2::splat(9.0));
                painter.rect_filled(h_rect, Rounding::same(2.0), palette.bg_canvas);
                painter.rect_stroke(h_rect, Rounding::same(2.0), Stroke::new(1.8_f32, palette.accent));
            }
        }
        } // end !in_k_space

        // 4g. Floating Right-Click Context Menu for Instant 1-Click Delete!
        if let Some((target, menu_pos)) = self.context_menu {
            let mut do_delete = false;
            let mut do_close = false;
            egui::Area::new(egui::Id::new("quantum_canvas_ctx_menu"))
                .fixed_pos(menu_pos + EguiVec2::new(6.0, 6.0))
                .order(Order::Foreground)
                .show(ui.ctx(), |ui| {
                    show_island(ui, palette, None, Margin::symmetric(8.0, 6.0), |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            if pill_button(
                                ui,
                                Some(Icon::Trash),
                                lang.pick("删除此元件", "Delete"),
                                true,
                                Some(palette.danger),
                                palette,
                            )
                            .clicked()
                            {
                                do_delete = true;
                            }
                            if pill_button(
                                ui,
                                None,
                                lang.pick("取消", "Cancel"),
                                false,
                                None,
                                palette,
                            )
                            .clicked()
                            {
                                do_close = true;
                            }
                        });
                    });
                });
            if do_delete {
                match target {
                    QuantumSelection::Packet(id) => world.remove_packet(id),
                    QuantumSelection::Potential(id) => world.remove_potential(id),
                    QuantumSelection::Detector(id) => world.remove_detector(id),
                    QuantumSelection::Probe(id) => world.remove_probe(id),
                    QuantumSelection::None => {}
                }
                world.sync_authored_structure();
                if self.selection == target {
                    self.selection = QuantumSelection::None;
                }
                self.context_menu = None;
                mutated = true;
            } else if do_close {
                self.context_menu = None;
            }
        }

        // 5. Empty-Canvas Guidance Pill (when completely blank)
        if world.packets.is_empty()
            && world.potentials.is_empty()
            && world.detectors.is_empty()
            && world.probes.is_empty()
        {
            let guide = lang.pick(
                "量子力学空白画布 · 左侧放置高斯波包 / 双缝 / 势垒 / 势阱 / 探测屏，按 Ctrl+S 存入模型库",
                "Blank Quantum Canvas · Place Wavepackets, Slits, Barriers, Wells & Detectors · Ctrl+S to Save",
            );
            let g_font = FontId::proportional(11.8);
            let g_sz = painter.layout_no_wrap(guide.to_string(), g_font.clone(), palette.text_secondary).size();
            let g_pos = Pos2::new(rect.center().x - (g_sz.x + 34.0) * 0.5, rect.center().y - 14.0);
            draw_canvas_pill(
                &painter,
                g_pos,
                guide,
                g_font,
                palette.text_secondary,
                Some(Color32::from_rgb(45, 212, 191)),
                palette,
            );
        }

        // 6. Minimal Scale Bar HUD + Live Cursor Quantum Probe + Phase/Spin Color Legend
        let (hx, hy) = resp
            .hover_pos()
            .map(|p| self.screen_to_world(rect, p))
            .unwrap_or((self.cam_x, self.cam_y));
        draw_minimal_scale_hud(&painter, rect, hx, hy, self.scale, "a₀", palette);

        if resp.hovered() {
            if let Some((dens, ph, vv)) = world.sample_point(hx, hy) {
                let probe_str = if world.has_state {
                    format!("|ψ|²={dens:.4} · φ={:+.0}° · V={vv:+.2}", ph.to_degrees())
                } else {
                    format!("V(x,y)={vv:+.2}")
                };
                painter.text(
                    Pos2::new(rect.min.x + 70.0, rect.max.y - 38.0),
                    Align2::LEFT_BOTTOM,
                    probe_str,
                    FontId::monospace(10.0),
                    palette.text_secondary,
                );
            }
        }

        // 7. Sleek Scientific Color Legend Bar (Phase Wheel / Spin Polarization / Density / Re ψ)
        if self.show_legend && world.has_state {
            let bar_w = 128.0_f32;
            let bar_h = 7.0_f32;
            let x0 = rect.min.x + 70.0;
            let y0 = rect.max.y - 60.0;
            let segs = 24usize;
            for s in 0..segs {
                let f = (s as f32 + 0.5) / segs as f32;
                let col = match self.viz_mode {
                    QuantumVizMode::PhaseDomain => {
                        let a = std::f32::consts::TAU * f;
                        let r = (0.54 + 0.46 * a.cos()).clamp(0.0, 1.0);
                        let g = (0.54 + 0.46 * (a + std::f32::consts::TAU / 3.0).cos()).clamp(0.0, 1.0);
                        let b = (0.54 + 0.46 * (a + 2.0 * std::f32::consts::TAU / 3.0).cos()).clamp(0.0, 1.0);
                        Color32::from_rgb((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
                    }
                    QuantumVizMode::SpinPolarization => {
                        if f < 0.5 {
                            let t = f * 2.0;
                            Color32::from_rgb(
                                (250.0 * (1.0 - t) + 245.0 * t) as u8,
                                (76.0 * (1.0 - t) + 230.0 * t) as u8,
                                (153.0 * (1.0 - t) + 184.0 * t) as u8,
                            )
                        } else {
                            let t = (f - 0.5) * 2.0;
                            Color32::from_rgb(
                                (245.0 * (1.0 - t) + 36.0 * t) as u8,
                                (230.0 * (1.0 - t) + 214.0 * t) as u8,
                                (184.0 * (1.0 - t) + 250.0 * t) as u8,
                            )
                        }
                    }
                    QuantumVizMode::RealWave => {
                        if f < 0.5 {
                            let t = 1.0 - f * 2.0;
                            Color32::from_rgb((120.0 + 130.0 * t) as u8, (120.0 - 20.0 * t) as u8, (120.0 + 28.0 * t) as u8)
                        } else {
                            let t = (f - 0.5) * 2.0;
                            Color32::from_rgb((120.0 - 68.0 * t) as u8, (120.0 + 90.0 * t) as u8, (120.0 + 130.0 * t) as u8)
                        }
                    }
                    QuantumVizMode::Probability | QuantumVizMode::MomentumSpace => {
                        let r = (25.0 + 230.0 * f.powf(1.4)) as u8;
                        let g = (55.0 + 185.0 * (f * 1.15).min(1.0)) as u8;
                        let b = (148.0 + 100.0 * (1.0 - (f - 0.5).abs() * 1.6).max(0.0)) as u8;
                        Color32::from_rgb(r, g, b)
                    }
                };
                let sx0 = x0 + bar_w * (s as f32 / segs as f32);
                let sx1 = x0 + bar_w * ((s + 1) as f32 / segs as f32);
                painter.rect_filled(Rect::from_min_max(Pos2::new(sx0, y0), Pos2::new(sx1, y0 + bar_h)), Rounding::ZERO, col);
            }
            painter.rect_stroke(
                Rect::from_min_size(Pos2::new(x0, y0), EguiVec2::new(bar_w, bar_h)),
                Rounding::same(1.5),
                Stroke::new(0.8_f32, palette.hairline),
            );
            let (l_txt, c_txt, r_txt) = match self.viz_mode {
                QuantumVizMode::PhaseDomain => ("-π", "arg ψ", "+π"),
                QuantumVizMode::SpinPolarization => ("|↓>", "Sz", "|↑>"),
                QuantumVizMode::RealWave => ("-", "Re ψ", "+"),
                QuantumVizMode::Probability => ("0", "|ψ|²", "max"),
                QuantumVizMode::MomentumSpace => ("0", "|φ(k)|²", "max"),
            };
            painter.text(Pos2::new(x0, y0 - 2.0), Align2::LEFT_BOTTOM, l_txt, FontId::monospace(9.2), palette.text_muted);
            painter.text(Pos2::new(x0 + bar_w * 0.5, y0 - 2.0), Align2::CENTER_BOTTOM, c_txt, FontId::monospace(9.2), palette.text_secondary);
            painter.text(Pos2::new(x0 + bar_w, y0 - 2.0), Align2::RIGHT_BOTTOM, r_txt, FontId::monospace(9.2), palette.text_muted);
        }

        mutated
    }
}
