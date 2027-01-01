//! RigidBody, 9 Material Presets (ideal lossless default), and ExternalForce.

use crate::vec2::{clamp_f64, compute_polygon_mass_props, Vec2};
use serde::{Deserialize, Serialize};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

#[derive(Debug, Clone, Copy)]
pub struct MaterialPreset {
    pub id: &'static str,
    pub zh_name: &'static str,
    pub en_name: &'static str,
    pub density: f64,
    pub mu_static: f64,
    pub mu_dynamic: f64,
    pub restitution: f64,
    pub color: &'static str,
}

pub const MATERIALS: &[MaterialPreset] = &[
    MaterialPreset { id: "ideal", zh_name: "理想无损刚体", en_name: "Ideal Lossless (e=1, μ=0)", density: 10.0, mu_static: 0.0, mu_dynamic: 0.0, restitution: 1.0, color: "#56b4f5" },
    MaterialPreset { id: "ideal_brass", zh_name: "理想黄铜配重", en_name: "Ideal Brass Weight (e=1, μ=0)", density: 25.0, mu_static: 0.0, mu_dynamic: 0.0, restitution: 1.0, color: "#e6b85c" },
    MaterialPreset { id: "aluminum", zh_name: "阳极铝合金", en_name: "Anodized Aluminum", density: 12.0, mu_static: 0.45, mu_dynamic: 0.34, restitution: 0.25, color: "#5b9bd5" },
    MaterialPreset { id: "steel", zh_name: "精密钢材", en_name: "Precision Steel", density: 28.0, mu_static: 0.55, mu_dynamic: 0.42, restitution: 0.20, color: "#8fa3b8" },
    MaterialPreset { id: "brass", zh_name: "有损黄铜", en_name: "Damped Brass", density: 36.0, mu_static: 0.42, mu_dynamic: 0.32, restitution: 0.22, color: "#d99b43" },
    MaterialPreset { id: "wood", zh_name: "硬质橡木", en_name: "Hardwood Oak", density: 6.5, mu_static: 0.50, mu_dynamic: 0.38, restitution: 0.30, color: "#c98b5b" },
    MaterialPreset { id: "rubber", zh_name: "高弹橡胶", en_name: "High-Bounce Rubber", density: 9.5, mu_static: 0.85, mu_dynamic: 0.72, restitution: 0.86, color: "#e66c7e" },
    MaterialPreset { id: "ice", zh_name: "光滑冰体", en_name: "Frictionless Ice", density: 8.0, mu_static: 0.0, mu_dynamic: 0.0, restitution: 0.15, color: "#67e8f9" },
    MaterialPreset { id: "stone", zh_name: "花岗岩基座", en_name: "Granite Base", density: 24.0, mu_static: 0.62, mu_dynamic: 0.50, restitution: 0.12, color: "#475569" },
];

pub fn find_material(id: &str) -> &'static MaterialPreset {
    MATERIALS
        .iter()
        .find(|m| m.id == id)
        .unwrap_or(&MATERIALS[0])
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShapeKind {
    Box,
    Circle,
    Particle,
    Wedge,
    Polygon,
    Arc,
    Conveyor,
}

impl Default for ShapeKind {
    fn default() -> Self {
        Self::Box
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BodyType {
    Dynamic,
    Static,
    Kinematic,
}

impl Default for BodyType {
    fn default() -> Self {
        Self::Dynamic
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalForce {
    pub id: u64,
    pub name: String,
    pub fx: f64,
    pub fy: f64,
    #[serde(default)]
    pub local_anchor: Vec2,
    #[serde(default = "default_world_space")]
    pub space: String, // "world" | "local"
    #[serde(default = "default_const_wf")]
    pub waveform: String, // "constant" | "sine"
    #[serde(default = "default_one")]
    pub freq: f64,
    #[serde(default)]
    pub phase_deg: f64,
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub duration: f64,
}

fn default_world_space() -> String {
    "world".to_string()
}
fn default_const_wf() -> String {
    "constant".to_string()
}
fn default_one() -> f64 {
    1.0
}
fn default_true() -> bool {
    true
}

impl Default for ExternalForce {
    fn default() -> Self {
        Self {
            id: 0,
            name: "外力 F".to_string(),
            fx: 10.0,
            fy: 0.0,
            local_anchor: Vec2::ZERO,
            space: "world".to_string(),
            waveform: "constant".to_string(),
            freq: 1.0,
            phase_deg: 0.0,
            enabled: true,
            duration: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RigidBody {
    pub id: u64,
    pub name: String,
    pub shape: ShapeKind,
    #[serde(rename = "type")]
    pub body_type: BodyType,

    pub x: f64,
    pub y: f64,
    pub angle: f64,
    pub vx: f64,
    pub vy: f64,
    pub omega: f64,

    // Live telemetry (not required in JSON)
    #[serde(skip)]
    pub ax: f64,
    #[serde(skip)]
    pub ay: f64,
    #[serde(skip)]
    pub alpha: f64,
    #[serde(skip)]
    pub contact_normal_mag: f64,
    #[serde(skip)]
    pub contact_friction_mag: f64,

    // Geometry
    pub width: f64,
    pub height: f64,
    pub radius: f64,
    pub sides: usize,
    #[serde(default)]
    pub flip_x: bool,
    #[serde(default)]
    pub hollow: bool,
    #[serde(default)]
    pub lock_rotation: bool,
    #[serde(default)]
    pub raw_poly: Option<Vec<Vec2>>,

    // Analytical circular arc track
    #[serde(default = "default_pi")]
    pub arc_start: f64,
    #[serde(default = "default_pi")]
    pub arc_sweep: f64,
    #[serde(default = "default_wall_thick")]
    pub wall_thickness: f64,
    #[serde(skip)]
    pub local_arc_cx: f64,
    #[serde(skip)]
    pub local_arc_cy: f64,

    // Electromagnetism
    #[serde(default)]
    pub charge: f64,

    // Conveyor belt
    #[serde(default = "default_belt_speed")]
    pub belt_speed: f64,
    #[serde(default)]
    pub belt_accel: f64,
    #[serde(skip)]
    pub belt_phase: f64,
    #[serde(skip)]
    pub relative_slip_dist: f64,

    // Faraday-Ampere conductor / Capacitor railgun
    #[serde(default)]
    pub is_conductor: bool,
    #[serde(default = "default_cond_len")]
    pub conductor_length: f64,
    #[serde(default = "default_one")]
    pub resistance: f64,
    #[serde(default)]
    pub circuit_group: i32,
    #[serde(default)]
    pub capacitor_c: f64,
    #[serde(default)]
    pub capacitor_voltage: f64,
    #[serde(skip)]
    pub cap_u: f64,
    #[serde(skip)]
    pub induced_current: f64,
    #[serde(skip)]
    pub ampere_force_mag: f64,

    // Aerodynamics
    #[serde(default)]
    pub magnus_coeff: f64,
    #[serde(default)]
    pub quad_drag: f64,

    // Wave / Doppler emitter
    #[serde(default)]
    pub wave_emitter: bool,
    #[serde(default = "default_wave_spd")]
    pub wave_speed: f64,
    #[serde(default = "default_wave_freq")]
    pub wave_freq: f64,
    #[serde(default)]
    pub wave_phase_deg: f64,
    #[serde(skip)]
    pub wave_fronts: Vec<(f64, f64, f64)>,
    #[serde(skip)]
    pub next_wave_emit_time: f64,

    // Geometrical Optics
    #[serde(default = "default_none_str")]
    pub optical_mode: String, // "none" | "glass" | "mirror" | "absorber"
    #[serde(default = "default_ior")]
    pub refractive_index: f64,
    #[serde(default = "default_disp")]
    pub dispersion: f64,
    #[serde(default = "default_none_str")]
    pub lens_type: String, // "none" | "biconvex" | "planoconvex" | "biconcave"
    #[serde(default = "default_lens_r")]
    pub lens_radius: f64,

    // Collisions
    #[serde(default)]
    pub stick_on_hit: bool,
    #[serde(default)]
    pub collision_group: i32,

    // Thermostat Wall (thermal reservoir boundary)
    #[serde(default)]
    pub thermostat_enabled: bool,
    #[serde(default = "default_thermostat_temp")]
    pub thermostat_temp: f64,

    // Material & mass properties
    #[serde(default = "default_mat_str")]
    pub material: String,
    pub density: f64,
    pub mu_static: f64,
    pub mu_dynamic: f64,
    pub restitution: f64,
    pub color: String,
    #[serde(default)]
    pub custom_mass: bool,
    pub mass: f64,
    #[serde(skip)]
    pub inv_mass: f64,
    #[serde(skip)]
    pub inertia: f64,
    #[serde(skip)]
    pub inv_inertia: f64,
    #[serde(skip)]
    pub area: f64,
    #[serde(skip)]
    pub unit_inertia: f64,

    #[serde(default)]
    pub forces: Vec<ExternalForce>,
    #[serde(default)]
    pub applied_torque: f64,

    // Cached geometry
    #[serde(skip)]
    pub local_verts: Vec<Vec2>,
    #[serde(skip)]
    pub local_normals: Vec<Vec2>,
    #[serde(skip)]
    pub world_verts: Vec<Vec2>,
    #[serde(skip)]
    pub world_normals: Vec<Vec2>,
    #[serde(skip)]
    pub bound_radius: f64,
    #[serde(skip)]
    pub aabb_min_x: f64,
    #[serde(skip)]
    pub aabb_min_y: f64,
    #[serde(skip)]
    pub aabb_max_x: f64,
    #[serde(skip)]
    pub aabb_max_y: f64,
    #[serde(skip)]
    pub trail: Vec<Vec2>,
    #[serde(skip)]
    pub max_trail: usize,
}

fn default_pi() -> f64 { PI }
fn default_wall_thick() -> f64 { 0.18 }
fn default_belt_speed() -> f64 { 3.5 }
fn default_cond_len() -> f64 { 1.6 }
fn default_wave_spd() -> f64 { 3.0 }
fn default_wave_freq() -> f64 { 2.5 }
fn default_none_str() -> String { "none".to_string() }
fn default_ior() -> f64 { 1.52 }
fn default_disp() -> f64 { 0.045 }
fn default_lens_r() -> f64 { 2.8 }
fn default_thermostat_temp() -> f64 { 2.0 }
fn default_mat_str() -> String { "ideal".to_string() }

impl Default for RigidBody {
    fn default() -> Self {
        let mut b = Self {
            id: 0,
            name: "刚体".to_string(),
            shape: ShapeKind::Box,
            body_type: BodyType::Dynamic,
            x: 0.0,
            y: 0.0,
            angle: 0.0,
            vx: 0.0,
            vy: 0.0,
            omega: 0.0,
            ax: 0.0,
            ay: 0.0,
            alpha: 0.0,
            contact_normal_mag: 0.0,
            contact_friction_mag: 0.0,
            width: 1.2,
            height: 0.7,
            radius: 0.45,
            sides: 6,
            flip_x: false,
            hollow: false,
            lock_rotation: false,
            raw_poly: None,
            arc_start: PI,
            arc_sweep: PI,
            wall_thickness: 0.18,
            local_arc_cx: 0.0,
            local_arc_cy: 0.0,
            charge: 0.0,
            belt_speed: 3.5,
            belt_accel: 0.0,
            belt_phase: 0.0,
            relative_slip_dist: 0.0,
            is_conductor: false,
            conductor_length: 1.6,
            resistance: 1.0,
            circuit_group: 0,
            capacitor_c: 0.0,
            capacitor_voltage: 0.0,
            cap_u: 0.0,
            induced_current: 0.0,
            ampere_force_mag: 0.0,
            magnus_coeff: 0.0,
            quad_drag: 0.0,
            wave_emitter: false,
            wave_speed: 3.0,
            wave_freq: 2.5,
            wave_phase_deg: 0.0,
            wave_fronts: Vec::new(),
            next_wave_emit_time: 0.0,
            optical_mode: "none".to_string(),
            refractive_index: 1.52,
            dispersion: 0.045,
            lens_type: "none".to_string(),
            lens_radius: 2.8,
            stick_on_hit: false,
            collision_group: 0,
            thermostat_enabled: false,
            thermostat_temp: 2.0,
            material: "ideal".to_string(),
            density: 10.0,
            mu_static: 0.0,
            mu_dynamic: 0.0,
            restitution: 1.0,
            color: "#56b4f5".to_string(),
            custom_mass: false,
            mass: 1.0,
            inv_mass: 1.0,
            inertia: 1.0,
            inv_inertia: 1.0,
            area: 1.0,
            unit_inertia: 0.1,
            forces: Vec::new(),
            applied_torque: 0.0,
            local_verts: Vec::new(),
            local_normals: Vec::new(),
            world_verts: Vec::new(),
            world_normals: Vec::new(),
            bound_radius: 1.0,
            aabb_min_x: 0.0,
            aabb_min_y: 0.0,
            aabb_max_x: 0.0,
            aabb_max_y: 0.0,
            trail: Vec::new(),
            max_trail: 320,
        };
        b.rebuild_geometry();
        b
    }
}

impl RigidBody {
    pub fn apply_material_preset(&mut self, mat_key: &str) {
        let m = find_material(mat_key);
        self.material = m.id.to_string();
        self.density = m.density;
        self.mu_static = m.mu_static;
        self.mu_dynamic = m.mu_dynamic;
        self.restitution = m.restitution;
        self.color = m.color.to_string();
        self.update_mass_properties();
    }

    pub fn finalize_init(&mut self) {
        self.cap_u = self.capacitor_voltage;
        self.resistance = self.resistance.max(0.02);
        if self.shape == ShapeKind::Particle {
            self.lock_rotation = true;
        }
        self.rebuild_geometry();
    }

    pub fn rebuild_geometry(&mut self) {
        match self.shape {
            ShapeKind::Circle | ShapeKind::Particle => {
                self.radius = self.radius.max(0.05);
                self.area = PI * self.radius * self.radius;
                if self.shape == ShapeKind::Particle {
                    self.unit_inertia = 0.0;
                    self.lock_rotation = true;
                } else {
                    self.unit_inertia = if self.hollow {
                        self.radius * self.radius
                    } else {
                        0.5 * self.radius * self.radius
                    };
                }
                self.bound_radius = self.radius;
                self.local_verts.clear();
                self.local_normals.clear();
            }
            ShapeKind::Arc => {
                self.radius = self.radius.max(0.25);
                self.wall_thickness = self.wall_thickness.max(0.06);
                self.arc_sweep = clamp_f64(self.arc_sweep, 0.2, TAU);
                let r = self.radius;
                let half_sweep = self.arc_sweep * 0.5;
                let mid_angle = self.arc_start + half_sweep;
                self.area = (r * self.arc_sweep * self.wall_thickness).max(0.05);
                if self.body_type == BodyType::Static {
                    self.local_arc_cx = 0.0;
                    self.local_arc_cy = 0.0;
                    self.unit_inertia = r * r;
                    self.bound_radius = r + self.wall_thickness * 0.5;
                } else {
                    let d_cm = if half_sweep > 1e-5 {
                        (r * half_sweep.sin()) / half_sweep
                    } else {
                        r
                    };
                    let cx = d_cm * mid_angle.cos();
                    let cy = d_cm * mid_angle.sin();
                    self.local_arc_cx = -cx;
                    self.local_arc_cy = -cy;
                    self.unit_inertia = (r * r + 0.25 * self.wall_thickness * self.wall_thickness
                        - d_cm * d_cm)
                        .max(0.02 * r * r);
                    self.bound_radius = r + d_cm + self.wall_thickness;
                }
                self.local_verts.clear();
                self.local_normals.clear();
            }
            ShapeKind::Box | ShapeKind::Conveyor => {
                let min_w = if self.shape == ShapeKind::Conveyor { 1.0 } else { 0.08 };
                let min_h = if self.shape == ShapeKind::Conveyor { 0.36 } else { 0.08 };
                self.width = self.width.max(min_w);
                self.height = self.height.max(min_h);
                let hx = self.width * 0.5;
                let hy = self.height * 0.5;
                let raw: Vec<Vec2> = if self.shape == ShapeKind::Conveyor {
                    let r_end = hy;
                    let flat_half = (hx - r_end).max(0.1);
                    let cap_steps = 5usize;
                    let mut pts = Vec::with_capacity((cap_steps + 1) * 2);
                    for i in 0..=cap_steps {
                        let ang = -FRAC_PI_2 + (PI * i as f64) / cap_steps as f64;
                        pts.push(Vec2::new(flat_half + ang.cos() * r_end, ang.sin() * r_end));
                    }
                    for i in 0..=cap_steps {
                        let ang = FRAC_PI_2 + (PI * i as f64) / cap_steps as f64;
                        pts.push(Vec2::new(-flat_half + ang.cos() * r_end, ang.sin() * r_end));
                    }
                    pts
                } else {
                    vec![
                        Vec2::new(-hx, -hy),
                        Vec2::new(hx, -hy),
                        Vec2::new(hx, hy),
                        Vec2::new(-hx, hy),
                    ]
                };
                let props = compute_polygon_mass_props(&raw);
                self.area = props.area;
                self.local_verts = props.local_verts;
                self.local_normals = props.local_normals;
                self.unit_inertia = props.unit_inertia;
                self.bound_radius = props.bound_radius;
            }
            ShapeKind::Wedge => {
                self.width = self.width.max(0.12);
                self.height = self.height.max(0.12);
                let w = self.width;
                let h = self.height;
                let raw = if self.flip_x {
                    vec![
                        Vec2::new(-w * 0.5, -h * 0.5),
                        Vec2::new(w * 0.5, -h * 0.5),
                        Vec2::new(w * 0.5, h * 0.5),
                    ]
                } else {
                    vec![
                        Vec2::new(-w * 0.5, -h * 0.5),
                        Vec2::new(w * 0.5, -h * 0.5),
                        Vec2::new(-w * 0.5, h * 0.5),
                    ]
                };
                let props = compute_polygon_mass_props(&raw);
                self.area = props.area;
                self.local_verts = props.local_verts;
                self.local_normals = props.local_normals;
                self.unit_inertia = props.unit_inertia;
                self.bound_radius = props.bound_radius;
            }
            ShapeKind::Polygon => {
                let raw_p: Vec<Vec2> = match &self.raw_poly {
                    Some(v) if v.len() >= 3 => v.clone(),
                    _ => {
                        self.radius = self.radius.max(0.1);
                        let n = self.sides.clamp(3, 12);
                        (0..n)
                            .map(|i| {
                                let a = (i as f64 * TAU) / n as f64 - FRAC_PI_2;
                                Vec2::new(a.cos() * self.radius, a.sin() * self.radius)
                            })
                            .collect()
                    }
                };
                let props = compute_polygon_mass_props(&raw_p);
                self.area = props.area;
                self.local_verts = props.local_verts;
                self.local_normals = props.local_normals;
                self.unit_inertia = props.unit_inertia;
                self.bound_radius = props.bound_radius;
            }
        }
        self.update_mass_properties();
        self.update_world_transform();
    }

    pub fn update_mass_properties(&mut self) {
        if self.body_type != BodyType::Dynamic {
            if !self.custom_mass {
                self.mass = (self.area * self.density).max(0.01);
            }
            self.inertia = (self.mass * self.unit_inertia.max(1e-4)).max(1e-5);
            self.inv_mass = 0.0;
            self.inv_inertia = 0.0;
            return;
        }
        if !self.custom_mass {
            self.mass = (self.area * self.density).max(0.02);
        } else {
            self.mass = self.mass.max(0.01);
        }
        if self.shape == ShapeKind::Particle || self.lock_rotation {
            self.inertia = 0.0;
            self.inv_inertia = 0.0;
        } else {
            self.inertia = (self.mass * self.unit_inertia).max(1e-5);
            self.inv_inertia = 1.0 / self.inertia;
        }
        self.inv_mass = 1.0 / self.mass;
    }

    #[inline]
    pub fn is_round(&self) -> bool {
        matches!(self.shape, ShapeKind::Circle | ShapeKind::Particle)
    }

    #[inline]
    pub fn local_to_world(&self, lx: f64, ly: f64) -> Vec2 {
        let (s, c) = self.angle.sin_cos();
        Vec2::new(self.x + lx * c - ly * s, self.y + lx * s + ly * c)
    }

    #[inline]
    pub fn world_to_local(&self, wx: f64, wy: f64) -> Vec2 {
        let dx = wx - self.x;
        let dy = wy - self.y;
        let (s, c) = (-self.angle).sin_cos();
        Vec2::new(dx * c - dy * s, dx * s + dy * c)
    }

    #[inline]
    pub fn get_world_arc_center(&self) -> Vec2 {
        self.local_to_world(self.local_arc_cx, self.local_arc_cy)
    }

    #[inline]
    pub fn is_angle_in_arc_local(&self, theta_local: f64) -> bool {
        if self.arc_sweep >= TAU - 1e-4 {
            return true;
        }
        let diff = (theta_local - self.arc_start).rem_euclid(TAU);
        diff <= self.arc_sweep
    }

    pub fn update_world_transform(&mut self) {
        if self.is_round() {
            let r = self.radius;
            self.aabb_min_x = self.x - r;
            self.aabb_min_y = self.y - r;
            self.aabb_max_x = self.x + r;
            self.aabb_max_y = self.y + r;
            return;
        }
        if self.shape == ShapeKind::Arc {
            let wc = self.get_world_arc_center();
            let ext = self.radius + self.wall_thickness * 0.55;
            self.aabb_min_x = wc.x - ext;
            self.aabb_min_y = wc.y - ext;
            self.aabb_max_x = wc.x + ext;
            self.aabb_max_y = wc.y + ext;
            return;
        }

        let (s, c) = self.angle.sin_cos();
        let n = self.local_verts.len();
        self.world_verts.resize(n, Vec2::ZERO);
        self.world_normals.resize(n, Vec2::ZERO);
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;

        for i in 0..n {
            let lv = self.local_verts[i];
            let wx = self.x + lv.x * c - lv.y * s;
            let wy = self.y + lv.x * s + lv.y * c;
            self.world_verts[i] = Vec2::new(wx, wy);

            let ln = self.local_normals[i];
            self.world_normals[i] = Vec2::new(ln.x * c - ln.y * s, ln.x * s + ln.y * c);

            min_x = min_x.min(wx);
            min_y = min_y.min(wy);
            max_x = max_x.max(wx);
            max_y = max_y.max(wy);
        }
        self.aabb_min_x = min_x;
        self.aabb_min_y = min_y;
        self.aabb_max_x = max_x;
        self.aabb_max_y = max_y;
    }

    pub fn contains_point(&self, wx: f64, wy: f64, margin: f64) -> bool {
        if self.is_round() {
            let pad = if self.shape == ShapeKind::Particle { 0.08 } else { 0.0 };
            return (wx - self.x).hypot(wy - self.y) <= self.radius + margin + pad;
        }
        if self.shape == ShapeKind::Arc {
            let l = self.world_to_local(wx, wy);
            let dx = l.x - self.local_arc_cx;
            let dy = l.y - self.local_arc_cy;
            let d = dx.hypot(dy);
            let half_w = self.wall_thickness * 0.5 + margin + 0.08;
            if (d - self.radius).abs() > half_w {
                return false;
            }
            return self.is_angle_in_arc_local(dy.atan2(dx));
        }
        let l = self.world_to_local(wx, wy);
        for (v, n) in self.local_verts.iter().zip(self.local_normals.iter()) {
            if (l.x - v.x) * n.x + (l.y - v.y) * n.y > margin {
                return false;
            }
        }
        true
    }

    #[inline]
    pub fn get_world_force_vector(&self, f: &ExternalForce, eval_time: f64) -> Vec2 {
        let mod_val = if f.waveform == "sine" {
            let fq = if f.freq != 0.0 { f.freq } else { 1.0 };
            (TAU * fq * eval_time + f.phase_deg.to_radians()).cos()
        } else {
            1.0
        };
        let b = Vec2::new(f.fx * mod_val, f.fy * mod_val);
        if f.space == "local" {
            b.rotated(self.angle)
        } else {
            b
        }
    }

    #[inline]
    pub fn kinetic_energy(&self) -> f64 {
        if self.body_type != BodyType::Dynamic {
            return 0.0;
        }
        0.5 * self.mass * (self.vx * self.vx + self.vy * self.vy)
            + 0.5 * self.inertia * self.omega * self.omega
    }
}
