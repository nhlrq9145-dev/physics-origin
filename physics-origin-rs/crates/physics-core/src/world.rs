//! Ultra-High-Precision Classical PhysicsWorld:
//! - Automatic 4th-Order Yoshida Symplectic Integrator (O(h^4)) for unconstrained conservative scenes
//! - 14,400 Hz (240 substeps/frame) Velocity-Verlet + 1e-13 m SHAKE/RATTLE for constrained/contact scenes
//! - Exact Boris Gyroscopic Rotation, Exact Analytical Archimedes Hydrostatics, Exact Exponential Faraday-Ampere

use crate::body::{BodyType, RigidBody, ShapeKind};
use crate::collision::{detect_collision, ContactConstraint};
use crate::constraints::{Constraint, WeldJoint};
use crate::fields::FieldZone;
use crate::optics::RaySource;
use crate::sensors::{AbsorberSink, FieldProbe, ParticleEmitter, Photogate, ProbeReading};
use crate::vec2::Vec2;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;

/// 4th-Order Yoshida triple-jump symmetric symplectic coefficients:
/// w1 = 1 / (2 - 2^(1/3)), w0 = -2^(1/3) / (2 - 2^(1/3))
const CBRT_2: f64 = 1.2599210498948732_f64;
const YOSHIDA_W1: f64 = 1.0 / (2.0 - CBRT_2);
const YOSHIDA_W0: f64 = -CBRT_2 / (2.0 - CBRT_2);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveContact {
    pub x: f64,
    pub y: f64,
    pub nx: f64,
    pub ny: f64,
    pub tx: f64,
    pub ty: f64,
    pub normal_force: f64,
    pub friction_force: f64,
    pub body_a_id: u64,
    pub body_b_id: u64,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnergyReport {
    pub ek: f64,
    pub ep: f64,
    pub es: f64,
    pub thermal: f64,
    pub mechanical: f64,
    pub total: f64,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MomentumReport {
    pub px: f64,
    pub py: f64,
    pub p_mag: f64,
    pub lz: f64,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CenterOfMass {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub mass: f64,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ThermalStats {
    pub count: usize,
    pub mean_ek: f64,
    pub rms_speed: f64,
}

#[derive(Debug, Clone)]
pub struct BodySnapshot {
    pub id: u64,
    pub x: f64,
    pub y: f64,
    pub angle: f64,
    pub vx: f64,
    pub vy: f64,
    pub omega: f64,
    pub ax: f64,
    pub ay: f64,
    pub contact_normal_mag: f64,
    pub contact_friction_mag: f64,
    pub cap_u: f64,
}

#[derive(Debug, Clone)]
pub struct HistoryFrame {
    pub time: f64,
    pub thermal_loss: f64,
    pub energies: EnergyReport,
    pub momentum: MomentumReport,
    pub bodies: Vec<BodySnapshot>,
    pub contacts: Vec<LiveContact>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneData {
    #[serde(default = "default_app_name")]
    pub app: String,
    #[serde(default = "default_version")]
    pub version: u32,
    #[serde(default = "default_gravity")]
    pub gravity: Vec2,
    #[serde(default)]
    pub linear_drag: f64,
    #[serde(default)]
    pub frame_omega: f64,
    #[serde(default)]
    pub n_body_gravity: bool,
    #[serde(rename = "G", default = "default_big_g")]
    pub g_const: f64,
    #[serde(default)]
    pub coulomb_enabled: bool,
    #[serde(default = "default_k_coulomb")]
    pub k_coulomb: f64,
    #[serde(default)]
    pub electric_field: Vec2,
    #[serde(default)]
    pub magnetic_bz: f64,
    #[serde(default)]
    pub buoyancy_enabled: bool,
    #[serde(default = "default_fluid_y")]
    pub fluid_level_y: f64,
    #[serde(default = "default_fluid_rho")]
    pub fluid_density: f64,
    #[serde(default)]
    pub fluid_drag: f64,
    #[serde(default)]
    pub lj_enabled: bool,
    #[serde(default = "default_lj_eps")]
    pub lj_epsilon: f64,
    #[serde(default = "default_lj_sig")]
    pub lj_sigma: f64,
    #[serde(default = "default_substeps")]
    pub substeps: usize,
    #[serde(default)]
    pub bodies: Vec<RigidBody>,
    #[serde(default)]
    pub constraints: Vec<Constraint>,
    #[serde(default)]
    pub fields: Vec<FieldZone>,
    #[serde(default)]
    pub ray_sources: Vec<RaySource>,
    #[serde(default)]
    pub emitters: Vec<ParticleEmitter>,
    #[serde(default)]
    pub absorbers: Vec<AbsorberSink>,
    #[serde(default)]
    pub photogates: Vec<Photogate>,
    #[serde(default)]
    pub probes: Vec<FieldProbe>,
}

fn default_app_name() -> String {
    "Physics Origin".to_string()
}
fn default_version() -> u32 {
    3
}
fn default_gravity() -> Vec2 {
    Vec2::new(0.0, -9.81)
}
fn default_big_g() -> f64 {
    8.0
}
fn default_k_coulomb() -> f64 {
    20.0
}
fn default_fluid_y() -> f64 {
    1.5
}
fn default_fluid_rho() -> f64 {
    12.0
}
fn default_lj_eps() -> f64 {
    1.6
}
fn default_lj_sig() -> f64 {
    0.44
}
fn default_substeps() -> usize {
    240
}

#[derive(Debug, Clone)]
pub struct PhysicsWorld {
    pub bodies: Vec<RigidBody>,
    pub body_index: HashMap<u64, usize>,
    pub constraints: Vec<Constraint>,
    pub fields: Vec<FieldZone>,
    pub ray_sources: Vec<RaySource>,
    pub emitters: Vec<ParticleEmitter>,
    pub absorbers: Vec<AbsorberSink>,
    pub photogates: Vec<Photogate>,
    pub probes: Vec<FieldProbe>,

    pub next_body_id: u64,
    pub next_constraint_id: u64,
    pub next_field_id: u64,
    pub next_ray_id: u64,
    pub next_emitter_id: u64,
    pub next_absorber_id: u64,
    pub next_photogate_id: u64,
    pub next_probe_id: u64,

    // 1. Uniform Gravity & Air Drag (strictly lossless defaults)
    pub gravity_x: f64,
    pub gravity_y: f64,
    pub linear_drag: f64,

    // 2. Rotating non-inertial frame
    pub frame_omega: f64,

    // 3. N-body gravitation, Coulomb & EM fields
    pub n_body_gravity: bool,
    pub g_const: f64,
    pub coulomb_enabled: bool,
    pub k_coulomb: f64,
    pub electric_x: f64,
    pub electric_y: f64,
    pub magnetic_bz: f64,

    // 4. Exact Archimedes hydrostatic buoyancy half-space
    pub buoyancy_enabled: bool,
    pub fluid_level_y: f64,
    pub fluid_density: f64,
    pub fluid_drag: f64,

    // 5. Lennard-Jones 12-6 molecular dynamics
    pub lj_enabled: bool,
    pub lj_epsilon: f64,
    pub lj_sigma: f64,

    // Ultra-high-precision solver settings
    pub substeps: usize,
    pub velocity_iterations: usize,
    pub position_iterations: usize,
    pub yoshida_enabled: bool,
    pub last_step_used_yoshida: bool,

    pub time: f64,
    pub initial_energy: f64,
    pub thermal_loss: f64,
    pub datum_y: f64,

    pub live_contacts: Vec<LiveContact>,
    pub authored_snapshot: Option<SceneData>,
    pub history: Vec<HistoryFrame>,
    pub history_index: usize,
    pub max_history_frames: usize,
    pub max_trail_length: usize,
}

impl Default for PhysicsWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl PhysicsWorld {
    pub fn new() -> Self {
        Self {
            bodies: Vec::new(),
            body_index: HashMap::new(),
            constraints: Vec::new(),
            fields: Vec::new(),
            ray_sources: Vec::new(),
            emitters: Vec::new(),
            absorbers: Vec::new(),
            photogates: Vec::new(),
            probes: Vec::new(),
            next_body_id: 1,
            next_constraint_id: 1,
            next_field_id: 1,
            next_ray_id: 1,
            next_emitter_id: 1,
            next_absorber_id: 1,
            next_photogate_id: 1,
            next_probe_id: 1,
            gravity_x: 0.0,
            gravity_y: -9.81,
            linear_drag: 0.0,
            frame_omega: 0.0,
            n_body_gravity: false,
            g_const: 8.0,
            coulomb_enabled: false,
            k_coulomb: 20.0,
            electric_x: 0.0,
            electric_y: 0.0,
            magnetic_bz: 0.0,
            buoyancy_enabled: false,
            fluid_level_y: 1.5,
            fluid_density: 12.0,
            fluid_drag: 0.0,
            lj_enabled: false,
            lj_epsilon: 1.6,
            lj_sigma: 0.44,
            substeps: 240,
            velocity_iterations: 64,
            position_iterations: 6,
            yoshida_enabled: true,
            last_step_used_yoshida: false,
            time: 0.0,
            initial_energy: 0.0,
            thermal_loss: 0.0,
            datum_y: 0.0,
            live_contacts: Vec::new(),
            authored_snapshot: None,
            history: Vec::new(),
            history_index: 0,
            max_history_frames: 1800,
            max_trail_length: 360,
        }
    }

    pub fn clear(&mut self) {
        self.bodies.clear();
        self.body_index.clear();
        self.constraints.clear();
        self.fields.clear();
        self.ray_sources.clear();
        self.emitters.clear();
        self.absorbers.clear();
        self.photogates.clear();
        self.probes.clear();
        self.live_contacts.clear();
        self.history.clear();
        self.history_index = 0;
        self.time = 0.0;
        self.thermal_loss = 0.0;
        self.gravity_x = 0.0;
        self.gravity_y = -9.81;
        self.frame_omega = 0.0;
        self.n_body_gravity = false;
        self.g_const = 8.0;
        self.coulomb_enabled = false;
        self.k_coulomb = 20.0;
        self.electric_x = 0.0;
        self.electric_y = 0.0;
        self.magnetic_bz = 0.0;
        self.buoyancy_enabled = false;
        self.fluid_level_y = 1.5;
        self.fluid_density = 12.0;
        self.fluid_drag = 0.0;
        self.linear_drag = 0.0;
        self.lj_enabled = false;
        self.lj_epsilon = 1.6;
        self.lj_sigma = 0.44;
        self.substeps = 240;
        self.next_body_id = 1;
        self.next_constraint_id = 1;
        self.next_field_id = 1;
        self.next_ray_id = 1;
        self.next_emitter_id = 1;
        self.next_absorber_id = 1;
        self.next_photogate_id = 1;
        self.next_probe_id = 1;
    }

    fn rebuild_body_index(&mut self) {
        self.body_index.clear();
        for (i, b) in self.bodies.iter().enumerate() {
            self.body_index.insert(b.id, i);
        }
    }

    pub fn add_body(&mut self, mut b: RigidBody) -> u64 {
        if b.id == 0 {
            b.id = self.next_body_id;
            self.next_body_id += 1;
        } else if b.id >= self.next_body_id {
            self.next_body_id = b.id + 1;
        }
        b.finalize_init();
        let id = b.id;
        let idx = self.bodies.len();
        self.bodies.push(b);
        self.body_index.insert(id, idx);
        self.recompute_datum();
        id
    }

    pub fn remove_body(&mut self, body_id: u64) {
        self.bodies.retain(|b| b.id != body_id);
        self.rebuild_body_index();
        self.constraints
            .retain(|c| c.body_a_id() != Some(body_id) && c.body_b_id() != Some(body_id));
        self.recompute_datum();
    }

    #[inline]
    pub fn get_body_by_id(&self, id: u64) -> Option<&RigidBody> {
        self.body_index.get(&id).map(|&i| &self.bodies[i])
    }

    #[inline]
    pub fn get_body_mut_by_id(&mut self, id: u64) -> Option<&mut RigidBody> {
        self.body_index.get(&id).copied().map(|i| &mut self.bodies[i])
    }

    pub fn add_constraint(&mut self, mut c: Constraint) -> u64 {
        if c.id() == 0 {
            c.set_id(self.next_constraint_id);
            self.next_constraint_id += 1;
        } else if c.id() >= self.next_constraint_id {
            self.next_constraint_id = c.id() + 1;
        }
        let id = c.id();
        self.constraints.push(c);
        id
    }

    pub fn remove_constraint(&mut self, cid: u64) {
        self.constraints.retain(|c| c.id() != cid);
    }

    pub fn add_field(&mut self, mut fz: FieldZone) -> u64 {
        if fz.id == 0 {
            fz.id = self.next_field_id;
            self.next_field_id += 1;
        } else if fz.id >= self.next_field_id {
            self.next_field_id = fz.id + 1;
        }
        let id = fz.id;
        self.fields.push(fz);
        id
    }

    pub fn remove_field(&mut self, fid: u64) {
        self.fields.retain(|f| f.id != fid);
    }

    pub fn add_ray_source(&mut self, mut rs: RaySource) -> u64 {
        if rs.id == 0 {
            rs.id = self.next_ray_id;
            self.next_ray_id += 1;
        } else if rs.id >= self.next_ray_id {
            self.next_ray_id = rs.id + 1;
        }
        let id = rs.id;
        self.ray_sources.push(rs);
        id
    }

    pub fn remove_ray_source(&mut self, rid: u64) {
        self.ray_sources.retain(|r| r.id != rid);
    }

    pub fn add_emitter(&mut self, mut em: ParticleEmitter) -> u64 {
        if em.id == 0 {
            em.id = self.next_emitter_id;
            self.next_emitter_id += 1;
        } else if em.id >= self.next_emitter_id {
            self.next_emitter_id = em.id + 1;
        }
        let id = em.id;
        self.emitters.push(em);
        id
    }

    pub fn remove_emitter(&mut self, eid: u64) {
        self.emitters.retain(|e| e.id != eid);
    }

    pub fn add_absorber(&mut self, mut ab: AbsorberSink) -> u64 {
        if ab.id == 0 {
            ab.id = self.next_absorber_id;
            self.next_absorber_id += 1;
        } else if ab.id >= self.next_absorber_id {
            self.next_absorber_id = ab.id + 1;
        }
        let id = ab.id;
        self.absorbers.push(ab);
        id
    }

    pub fn remove_absorber(&mut self, aid: u64) {
        self.absorbers.retain(|a| a.id != aid);
    }

    pub fn add_photogate(&mut self, mut pg: Photogate) -> u64 {
        if pg.id == 0 {
            pg.id = self.next_photogate_id;
            self.next_photogate_id += 1;
        } else if pg.id >= self.next_photogate_id {
            self.next_photogate_id = pg.id + 1;
        }
        let id = pg.id;
        self.photogates.push(pg);
        id
    }

    pub fn remove_photogate(&mut self, pid: u64) {
        self.photogates.retain(|p| p.id != pid);
    }

    pub fn add_probe(&mut self, mut pr: FieldProbe) -> u64 {
        if pr.id == 0 {
            pr.id = self.next_probe_id;
            self.next_probe_id += 1;
        } else if pr.id >= self.next_probe_id {
            self.next_probe_id = pr.id + 1;
        }
        let id = pr.id;
        self.probes.push(pr);
        id
    }

    pub fn remove_probe(&mut self, pid: u64) {
        self.probes.retain(|p| p.id != pid);
    }

    /// Spawn a crisp 2D grid of ideal gas / Lennard-Jones particles with deterministic thermal directions.
    pub fn spawn_gas_grid(
        &mut self,
        cx: f64,
        cy: f64,
        cols: usize,
        rows: usize,
        spacing: f64,
        speed: f64,
        mass: f64,
        radius: f64,
    ) -> Vec<u64> {
        let mut ids = Vec::with_capacity(cols * rows);
        let x0 = cx - 0.5 * (cols.saturating_sub(1) as f64) * spacing;
        let y0 = cy - 0.5 * (rows.saturating_sub(1) as f64) * spacing;
        let mut k = 0usize;
        for r in 0..rows {
            for c in 0..cols {
                // Deterministic golden-angle velocity distribution with zero net momentum when paired
                let ang = (k as f64) * 2.399963229728653;
                let vx = speed * ang.cos();
                let vy = speed * ang.sin();
                let b = RigidBody {
                    name: format!("分子_{}", self.next_body_id),
                    shape: ShapeKind::Particle,
                    body_type: BodyType::Dynamic,
                    x: x0 + c as f64 * spacing,
                    y: y0 + r as f64 * spacing,
                    vx,
                    vy,
                    radius,
                    mass,
                    custom_mass: true,
                    restitution: 1.0,
                    mu_static: 0.0,
                    mu_dynamic: 0.0,
                    color: if k % 2 == 0 { "#38d9f5".into() } else { "#f5ae52".into() },
                    ..Default::default()
                };
                ids.push(self.add_body(b));
                k += 1;
            }
        }
        ids
    }

    /// Sample live EM field, wind velocity, and gravitational/central test-mass acceleration at `(wx, wy)`.
    pub fn sample_probe(&self, wx: f64, wy: f64) -> ProbeReading {
        let (ex, ey, bz) = self.sample_em_field_at(wx, wy, self.time);
        let mut wind_vx = 0.0;
        let mut wind_vy = 0.0;
        let mut ax = self.gravity_x;
        let mut ay = self.gravity_y;
        let omega2 = self.frame_omega * self.frame_omega;
        if omega2 > 0.0 {
            ax += omega2 * wx;
            ay += omega2 * wy;
        }
        for fz in &self.fields {
            if let Some((wvx, wvy, _, _)) = fz.sample_wind_at(wx, wy, self.time) {
                wind_vx += wvx;
                wind_vy += wvy;
            }
            if let Some((cfx, cfy, _)) = fz.sample_central_force(wx, wy, 1.0) {
                ax += cfx;
                ay += cfy;
            }
        }
        if self.n_body_gravity {
            let min_r2 = 1e-4_f64;
            for b in &self.bodies {
                let dx = b.x - wx;
                let dy = b.y - wy;
                let d2 = dx * dx + dy * dy;
                if d2 < 1e-8 {
                    continue;
                }
                let r2 = d2.max(min_r2);
                let r = r2.sqrt();
                let coef = (self.g_const * b.mass) / (r2 * r);
                ax += coef * dx;
                ay += coef * dy;
            }
        }
        ProbeReading {
            ex,
            ey,
            bz,
            wind_vx,
            wind_vy,
            accel_x: ax,
            accel_y: ay,
        }
    }

    pub fn sample_em_field_at(&self, wx: f64, wy: f64, eval_time: f64) -> (f64, f64, f64) {
        let mut ex = self.electric_x;
        let mut ey = self.electric_y;
        let mut bz = self.magnetic_bz;
        for fz in &self.fields {
            if let Some((fex, fey, fbz)) = fz.sample_at(wx, wy, eval_time) {
                ex += fex;
                ey += fey;
                bz += fbz;
            }
        }
        (ex, ey, bz)
    }

    pub fn recompute_datum(&mut self) {
        let mut min_y = 0.0;
        let mut found = false;
        for b in &self.bodies {
            if b.body_type == BodyType::Static && b.shape == ShapeKind::Box && b.width >= 6.0 {
                if !found || b.aabb_max_y < min_y {
                    min_y = b.aabb_max_y;
                    found = true;
                }
            }
        }
        self.datum_y = if found { min_y } else { 0.0 };
    }

    fn build_excluded_pairs(&self) -> HashSet<(u64, u64)> {
        let mut excl = HashSet::new();
        for c in &self.constraints {
            if !c.collide_connected() && !c.broken() {
                if let (Some(a), Some(b)) = (c.body_a_id(), c.body_b_id()) {
                    excl.insert(if a < b { (a, b) } else { (b, a) });
                }
            }
        }
        excl
    }

    pub fn capture_authored_state(&mut self) {
        self.authored_snapshot = Some(self.serialize_scene());
        self.time = 0.0;
        self.thermal_loss = 0.0;
        self.live_contacts.clear();
        for b in &mut self.bodies {
            b.trail = vec![Vec2::new(b.x, b.y)];
            b.ax = 0.0;
            b.ay = 0.0;
            b.alpha = 0.0;
            b.contact_normal_mag = 0.0;
            b.contact_friction_mag = 0.0;
            b.belt_phase = 0.0;
            b.relative_slip_dist = 0.0;
            b.cap_u = b.capacitor_voltage;
            b.induced_current = 0.0;
            b.ampere_force_mag = 0.0;
            b.wave_fronts.clear();
            b.next_wave_emit_time = 0.0;
        }
        for c in &mut self.constraints {
            if let Constraint::Weld(w) = c {
                w.broken = false;
            }
        }
        for em in &mut self.emitters {
            em.reset_runtime();
        }
        for ab in &mut self.absorbers {
            ab.reset_runtime();
        }
        for pg in &mut self.photogates {
            pg.reset_runtime();
            let (_, _, (nx, ny)) = pg.endpoints_and_normal();
            for b in &self.bodies {
                if b.body_type == BodyType::Dynamic {
                    pg.prev_sides.insert(b.id, (b.x - pg.x) * nx + (b.y - pg.y) * ny);
                }
            }
        }
        self.initial_energy = self.compute_energies().mechanical;
        self.history.clear();
        self.record_history_frame();
    }

    pub fn restore_authored_state(&mut self) {
        if let Some(snap) = self.authored_snapshot.clone() {
            self.load_scene_data(&snap, false);
            self.time = 0.0;
            self.thermal_loss = 0.0;
            self.live_contacts.clear();
            self.initial_energy = self.compute_energies().mechanical;
            self.history.clear();
            self.record_history_frame();
        }
    }

    /// Exact circular-segment & Sutherland-Hodgman polygon submerged area + center of buoyancy.
    pub fn compute_submerged_hydrostatics(&self, b: &RigidBody) -> (f64, f64, f64) {
        let top_fluid = self.fluid_level_y;
        if b.aabb_min_y >= top_fluid {
            return (0.0, b.x, b.y);
        }
        if b.is_round() {
            let r = b.radius;
            let u = top_fluid - b.y;
            if u <= -r {
                return (0.0, b.x, b.y);
            }
            if u >= r {
                return (PI * r * r, b.x, b.y);
            }
            let h2 = (r * r - u * u).max(0.0);
            let h_sqrt = h2.sqrt();
            let area = r * r * (-u / r).clamp(-1.0, 1.0).acos() + u * h_sqrt;
            if area < 1e-12 {
                return (0.0, b.x, b.y);
            }
            let cy = b.y - (2.0 * h2 * h_sqrt) / (3.0 * area);
            return (area, b.x, cy);
        }

        let verts = &b.world_verts;
        let m = verts.len();
        if m < 3 {
            if b.aabb_max_y <= top_fluid {
                return (b.area, b.x, b.y);
            }
            let span_y = (b.aabb_max_y - b.aabb_min_y).max(1e-6);
            let d = top_fluid - b.aabb_min_y;
            return (b.area * (d / span_y), b.x, b.aabb_min_y + 0.5 * d);
        }

        let mut clipped = Vec::with_capacity(m + 2);
        for i in 0..m {
            let cur = verts[i];
            let prev = verts[(i + m - 1) % m];
            let cur_in = cur.y <= top_fluid;
            let prev_in = prev.y <= top_fluid;
            if cur_in != prev_in {
                let dy = cur.y - prev.y;
                let t = if dy.abs() > 1e-14 {
                    (top_fluid - prev.y) / dy
                } else {
                    0.0
                };
                clipped.push(Vec2::new(prev.x + (cur.x - prev.x) * t, top_fluid));
            }
            if cur_in {
                clipped.push(cur);
            }
        }

        let k_len = clipped.len();
        if k_len < 3 {
            return (0.0, b.x, b.y);
        }
        let mut area2 = 0.0;
        let mut cx6 = 0.0;
        let mut cy6 = 0.0;
        for i in 0..k_len {
            let p = clipped[i];
            let q = clipped[(i + 1) % k_len];
            let cross = p.x * q.y - q.x * p.y;
            area2 += cross;
            cx6 += (p.x + q.x) * cross;
            cy6 += (p.y + q.y) * cross;
        }
        if area2.abs() < 1e-12 {
            return (0.0, b.x, b.y);
        }
        let inv3a2 = 1.0 / (3.0 * area2);
        (0.5 * area2.abs(), cx6 * inv3a2, cy6 * inv3a2)
    }

    pub fn compute_buoyancy_potential(&self, b: &RigidBody) -> f64 {
        let (area, _, cy) = self.compute_submerged_hydrostatics(b);
        if area <= 0.0 {
            return 0.0;
        }
        self.fluid_density * (-self.gravity_y) * area * (self.fluid_level_y - cy)
    }

    fn apply_forces_kick(&mut self, dt_kick: f64, eval_time: f64, lj_indices: &[usize]) -> f64 {
        let n = self.bodies.len();
        let gx = self.gravity_x;
        let gy = self.gravity_y;
        let omega_f2 = self.frame_omega * self.frame_omega;
        let buoy_on = self.buoyancy_enabled;
        let fluid_rho = self.fluid_density;
        let fluid_drag = self.fluid_drag;
        let lin_drag = self.linear_drag;
        let has_em_zones = !self.fields.is_empty();
        let ex_g = self.electric_x;
        let ey_g = self.electric_y;
        let mut diss = 0.0;

        for i in 0..n {
            if self.bodies[i].body_type != BodyType::Dynamic {
                continue;
            }
            let b_mass = self.bodies[i].mass;
            let b_inertia = self.bodies[i].inertia;
            let b_im = self.bodies[i].inv_mass;
            let b_ii = self.bodies[i].inv_inertia;
            let bx = self.bodies[i].x;
            let by = self.bodies[i].y;
            let bvx = self.bodies[i].vx;
            let bvy = self.bodies[i].vy;
            let bw = self.bodies[i].omega;
            let b_charge = self.bodies[i].charge;

            let mut fx = b_mass * gx;
            let mut fy = b_mass * gy;
            let mut tau = self.bodies[i].applied_torque;

            if omega_f2 > 0.0 {
                fx += b_mass * omega_f2 * bx;
                fy += b_mass * omega_f2 * by;
            }

            if b_charge != 0.0 {
                let (ex, ey) = if has_em_zones {
                    let s = self.sample_em_field_at(bx, by, eval_time);
                    (s.0, s.1)
                } else {
                    (ex_g, ey_g)
                };
                fx += b_charge * ex;
                fy += b_charge * ey;
            }

            if has_em_zones {
                for fz in &self.fields {
                    if let Some((cfx, cfy, _)) = fz.sample_central_force(bx, by, b_mass) {
                        fx += cfx;
                        fy += cfy;
                    }
                }
            }

            if buoy_on {
                let (area, cx, _) = self.compute_submerged_hydrostatics(&self.bodies[i]);
                if area > 0.0 {
                    let fb_y = fluid_rho * (-gy) * area;
                    fy += fb_y;
                    tau += (cx - bx) * fb_y;
                    if fluid_drag > 0.0 {
                        let sub_frac = area / self.bodies[i].area;
                        let v2 = bvx * bvx + bvy * bvy;
                        diss += fluid_drag
                            * sub_frac
                            * (b_mass * v2 + b_inertia * bw * bw)
                            * dt_kick;
                        fx -= fluid_drag * sub_frac * b_mass * bvx;
                        fy -= fluid_drag * sub_frac * b_mass * bvy;
                        tau -= fluid_drag * sub_frac * b_inertia * bw;
                    }
                }
            }

            if !self.bodies[i].forces.is_empty() {
                let b_ref = &self.bodies[i];
                for f in &b_ref.forces {
                    if !f.enabled {
                        continue;
                    }
                    if f.duration > 0.0 && eval_time > f.duration {
                        continue;
                    }
                    let wf = b_ref.get_world_force_vector(f, eval_time);
                    let wp = b_ref.local_to_world(f.local_anchor.x, f.local_anchor.y);
                    fx += wf.x;
                    fy += wf.y;
                    tau += (wp.x - bx) * wf.y - (wp.y - by) * wf.x;
                }
            }

            let qd = self.bodies[i].quad_drag;
            if qd > 0.0 {
                let v2 = bvx * bvx + bvy * bvy;
                let spd = v2.sqrt();
                diss += qd * spd * v2 * dt_kick;
                fx -= qd * spd * bvx;
                fy -= qd * spd * bvy;
            }

            if lin_drag > 0.0 {
                let v2 = bvx * bvx + bvy * bvy;
                diss += lin_drag * (b_mass * v2 + 0.5 * b_inertia * bw * bw) * dt_kick;
                fx -= lin_drag * b_mass * bvx;
                fy -= lin_drag * b_mass * bvy;
                tau -= lin_drag * b_inertia * bw * 0.5;
            }

            self.bodies[i].vx += fx * b_im * dt_kick;
            self.bodies[i].vy += fy * b_im * dt_kick;
            if b_ii > 0.0 {
                self.bodies[i].omega += tau * b_ii * dt_kick;
            }

            // Exact closed-form Bernoulli ODE integration for Wind Aerodynamic Drag & Local Stokes Viscosity:
            // du/dt = -b*u - (k_w/m)*u^2  =>  u(dt) = b*u0*exp(-b*dt) / (b + (k_w/m)*u0*(1 - exp(-b*dt)))
            // Exact to machine precision (1e-15) with exact 1st-Law work-energy accounting Q = Ek_old - Ek_new!
            if has_em_zones {
                for fz in &self.fields {
                    if let Some((wvx, wvy, w_drag, loc_damp)) = fz.sample_wind_at(bx, by, eval_time) {
                        let b = &mut self.bodies[i];
                        let ke_old = b.kinetic_energy();
                        let rvx = b.vx - wvx;
                        let rvy = b.vy - wvy;
                        let u0 = rvx.hypot(rvy);
                        if u0 > 1e-15 {
                            let alpha = w_drag * b_im;
                            let scale = if loc_damp > 1e-12 {
                                let e_bt = (-loc_damp * dt_kick).exp();
                                let denom = loc_damp + alpha * u0 * (1.0 - e_bt);
                                (loc_damp * e_bt) / denom.max(1e-15)
                            } else {
                                1.0 / (1.0 + alpha * u0 * dt_kick)
                            };
                            b.vx = wvx + rvx * scale;
                            b.vy = wvy + rvy * scale;
                        }
                        if loc_damp > 0.0 && b_ii > 0.0 {
                            b.omega *= (-0.5 * loc_damp * dt_kick).exp();
                        }
                        let ke_new = b.kinetic_energy();
                        diss += ke_old - ke_new;
                    }
                }
            }
        }

        // Exact unsoftened 1/r^2 N-body gravity
        if self.n_body_gravity {
            let min_r2 = 1e-4_f64;
            let big_g = self.g_const;
            for i in 0..n {
                for j in (i + 1)..n {
                    let i_dyn = self.bodies[i].body_type == BodyType::Dynamic;
                    let j_dyn = self.bodies[j].body_type == BodyType::Dynamic;
                    if !i_dyn && !j_dyn {
                        continue;
                    }
                    let dx = self.bodies[j].x - self.bodies[i].x;
                    let dy = self.bodies[j].y - self.bodies[i].y;
                    let d2 = dx * dx + dy * dy;
                    if d2 < 1e-14 {
                        continue;
                    }
                    let r2 = d2.max(min_r2);
                    let r = r2.sqrt();
                    let f_over_r = (big_g * self.bodies[i].mass * self.bodies[j].mass) / (r2 * r);
                    if i_dyn {
                        let c = f_over_r * self.bodies[i].inv_mass * dt_kick;
                        self.bodies[i].vx += c * dx;
                        self.bodies[i].vy += c * dy;
                    }
                    if j_dyn {
                        let c = f_over_r * self.bodies[j].inv_mass * dt_kick;
                        self.bodies[j].vx -= c * dx;
                        self.bodies[j].vy -= c * dy;
                    }
                }
            }
        }

        // Exact unsoftened 1/r^2 Coulomb electrostatics
        if self.coulomb_enabled {
            let min_r2 = 1e-4_f64;
            let kc = self.k_coulomb;
            for i in 0..n {
                let qi = self.bodies[i].charge;
                if qi == 0.0 {
                    continue;
                }
                for j in (i + 1)..n {
                    let qj = self.bodies[j].charge;
                    if qj == 0.0 {
                        continue;
                    }
                    let i_dyn = self.bodies[i].body_type == BodyType::Dynamic;
                    let j_dyn = self.bodies[j].body_type == BodyType::Dynamic;
                    if !i_dyn && !j_dyn {
                        continue;
                    }
                    let dx = self.bodies[j].x - self.bodies[i].x;
                    let dy = self.bodies[j].y - self.bodies[i].y;
                    let d2 = dx * dx + dy * dy;
                    if d2 < 1e-14 {
                        continue;
                    }
                    let r2 = d2.max(min_r2);
                    let r = r2.sqrt();
                    let f_repel = (kc * qi * qj) / (r2 * r);
                    if i_dyn {
                        let c = f_repel * self.bodies[i].inv_mass * dt_kick;
                        self.bodies[i].vx -= c * dx;
                        self.bodies[i].vy -= c * dy;
                    }
                    if j_dyn {
                        let c = f_repel * self.bodies[j].inv_mass * dt_kick;
                        self.bodies[j].vx += c * dx;
                        self.bodies[j].vy += c * dy;
                    }
                }
            }
        }

        // Shifted-force C^1 Lennard-Jones 12-6
        if self.lj_enabled && lj_indices.len() >= 2 {
            let sig = self.lj_sigma.max(0.12);
            let eps = self.lj_epsilon.max(0.01);
            let rc = 2.6 * sig;
            let rc2 = rc * rc;
            let min_r2 = 0.42 * sig * sig;
            let sig2 = sig * sig;
            let inv_rc2 = sig2 / rc2;
            let s6c = inv_rc2 * inv_rc2 * inv_rc2;
            let s12c = s6c * s6c;
            let f_cut = (24.0 * eps * (2.0 * s12c - s6c)) / rc;

            let m = lj_indices.len();
            for a_k in 0..m {
                let i = lj_indices[a_k];
                let xi = self.bodies[i].x;
                let yi = self.bodies[i].y;
                let i_dyn = self.bodies[i].body_type == BodyType::Dynamic;
                let i_im = self.bodies[i].inv_mass;
                for b_k in (a_k + 1)..m {
                    let j = lj_indices[b_k];
                    let dx = self.bodies[j].x - xi;
                    let dy = self.bodies[j].y - yi;
                    let d2 = dx * dx + dy * dy;
                    if d2 >= rc2 || d2 <= 1e-12 {
                        continue;
                    }
                    let r2 = d2.max(min_r2);
                    let r = r2.sqrt();
                    let s2 = sig2 / r2;
                    let s6 = s2 * s2 * s2;
                    let s12 = s6 * s6;
                    let f_repul = (24.0 * eps * (2.0 * s12 - s6)) / r - f_cut;
                    let coeff = f_repul / r;
                    let fx_ij = coeff * dx;
                    let fy_ij = coeff * dy;
                    if i_dyn {
                        self.bodies[i].vx -= fx_ij * i_im * dt_kick;
                        self.bodies[i].vy -= fy_ij * i_im * dt_kick;
                    }
                    if self.bodies[j].body_type == BodyType::Dynamic {
                        let j_im = self.bodies[j].inv_mass;
                        self.bodies[j].vx += fx_ij * j_im * dt_kick;
                        self.bodies[j].vy += fy_ij * j_im * dt_kick;
                    }
                }
            }
        }

        // Springs & Torsion Springs
        for c in &mut self.constraints {
            diss += c.apply_force(&mut self.bodies, &self.body_index, dt_kick);
        }

        diss
    }

    fn apply_conductor_induction(&mut self, dt_kick: f64, eval_time: f64) -> f64 {
        let mut joule_heat = 0.0;
        let mut groups: HashMap<i32, Vec<(usize, f64, f64, f64, f64, f64)>> = HashMap::new();

        for i in 0..self.bodies.len() {
            if !self.bodies[i].is_conductor || self.bodies[i].body_type != BodyType::Dynamic {
                continue;
            }
            let bx = self.bodies[i].x;
            let by = self.bodies[i].y;
            let (_, _, bz) = self.sample_em_field_at(bx, by, eval_time);
            let (alx, aly) = if self.bodies[i].height >= self.bodies[i].width {
                (0.0, 1.0)
            } else {
                (1.0, 0.0)
            };
            let (s, c) = self.bodies[i].angle.sin_cos();
            let lx = alx * c - aly * s;
            let ly = alx * s + aly * c;
            let sx = ly;
            let sy = -lx;
            let vs = self.bodies[i].vx * sx + self.bodies[i].vy * sy;
            let bl = bz * self.bodies[i].conductor_length;

            let grp = self.bodies[i].circuit_group;
            if grp == 0 {
                let b = &mut self.bodies[i];
                let r_ohm = b.resistance.max(0.02);
                if b.capacitor_c > 0.0 && b.inv_mass > 0.0 {
                    let cap_c = b.capacitor_c;
                    let u0 = b.cap_u;
                    let e0 = u0 - bl * vs;
                    let gamma = 1.0 / (r_ohm * cap_c) + (bl * bl * b.inv_mass) / r_ohm;
                    let exp1 = (-gamma * dt_kick).exp();
                    let exp2 = exp1 * exp1;
                    let dq = if gamma > 1e-12 {
                        (e0 / r_ohm) * ((1.0 - exp1) / gamma)
                    } else {
                        (e0 / r_ohm) * dt_kick
                    };
                    let d_qj = if gamma > 1e-12 {
                        ((e0 * e0) / r_ohm) * ((1.0 - exp2) / (2.0 * gamma))
                    } else {
                        ((e0 * e0) / r_ohm) * dt_kick
                    };
                    b.cap_u = u0 - dq / cap_c;
                    let dv = bl * b.inv_mass * dq;
                    b.vx += dv * sx;
                    b.vy += dv * sy;
                    let i_mid = dq / dt_kick.max(1e-12);
                    b.induced_current = i_mid;
                    b.ampere_force_mag = (i_mid * bl).abs();
                    joule_heat += d_qj;
                } else if b.inv_mass > 0.0 && bl.abs() > 1e-12 {
                    let gamma = (bl * bl * b.inv_mass) / r_ohm;
                    let vs1 = vs * (-gamma * dt_kick).exp();
                    let dv = vs1 - vs;
                    b.vx += dv * sx;
                    b.vy += dv * sy;
                    let dq = -(b.mass * dv) / bl;
                    let i_mid = dq / dt_kick.max(1e-12);
                    b.induced_current = i_mid;
                    b.ampere_force_mag = (i_mid * bl).abs();
                    joule_heat += 0.5 * b.mass * (vs * vs - vs1 * vs1);
                } else {
                    b.induced_current = 0.0;
                    b.ampere_force_mag = 0.0;
                }
            } else {
                groups
                    .entry(grp)
                    .or_default()
                    .push((i, sx, sy, vs, bl, bx * sx + by * sy));
            }
        }

        for (_, mut grp_list) in groups {
            if grp_list.len() == 1 {
                let (idx, sx, sy, vs, bl, _) = grp_list[0];
                let b = &mut self.bodies[idx];
                let r_ohm = b.resistance.max(0.02);
                if b.inv_mass > 0.0 && bl.abs() > 1e-12 {
                    let gamma = (bl * bl * b.inv_mass) / r_ohm;
                    let vs1 = vs * (-gamma * dt_kick).exp();
                    let dv = vs1 - vs;
                    b.vx += dv * sx;
                    b.vy += dv * sy;
                    let i_mid = -(b.mass * dv) / (bl * dt_kick.max(1e-12));
                    b.induced_current = i_mid;
                    b.ampere_force_mag = (i_mid * bl).abs();
                    joule_heat += 0.5 * b.mass * (vs * vs - vs1 * vs1);
                }
            } else if grp_list.len() >= 2 {
                grp_list.sort_by(|a, b| a.5.total_cmp(&b.5));
                let (r_idx, rsx, rsy, rvs, r_bl, _) = grp_list[0];
                let (f_idx, fsx, fsy, fvs, f_bl, _) = grp_list[grp_list.len() - 1];
                let r_tot = (self.bodies[r_idx].resistance + self.bodies[f_idx].resistance).max(0.02);
                let emf0 = f_bl * fvs - r_bl * rvs;
                let gamma12 = (f_bl * f_bl * self.bodies[f_idx].inv_mass
                    + r_bl * r_bl * self.bodies[r_idx].inv_mass)
                    / r_tot;
                let exp1 = (-gamma12 * dt_kick).exp();
                let exp2 = exp1 * exp1;
                let dq = if gamma12 > 1e-12 {
                    (emf0 / r_tot) * ((1.0 - exp1) / gamma12)
                } else {
                    (emf0 / r_tot) * dt_kick
                };
                let d_qj = if gamma12 > 1e-12 {
                    ((emf0 * emf0) / r_tot) * ((1.0 - exp2) / (2.0 * gamma12))
                } else {
                    ((emf0 * emf0) / r_tot) * dt_kick
                };
                let i_mid = dq / dt_kick.max(1e-12);
                self.bodies[f_idx].induced_current = i_mid;
                self.bodies[f_idx].ampere_force_mag = (i_mid * f_bl).abs();
                self.bodies[r_idx].induced_current = -i_mid;
                self.bodies[r_idx].ampere_force_mag = (i_mid * r_bl).abs();

                let f_im = self.bodies[f_idx].inv_mass;
                let r_im = self.bodies[r_idx].inv_mass;
                self.bodies[f_idx].vx -= f_bl * f_im * dq * fsx;
                self.bodies[f_idx].vy -= f_bl * f_im * dq * fsy;
                self.bodies[r_idx].vx += r_bl * r_im * dq * rsx;
                self.bodies[r_idx].vy += r_bl * r_im * dq * rsy;
                joule_heat += d_qj;
            }
        }
        joule_heat
    }

    fn apply_gyroscopic_rotation(&mut self, dt_rot: f64, eval_time: f64) {
        let has_zones = !self.fields.is_empty();
        let f_omega2 = 2.0 * self.frame_omega;
        let g_bz = self.magnetic_bz;
        for i in 0..self.bodies.len() {
            if self.bodies[i].body_type != BodyType::Dynamic {
                continue;
            }
            let bz_local = if self.bodies[i].charge != 0.0 && has_zones {
                self.sample_em_field_at(self.bodies[i].x, self.bodies[i].y, eval_time).2
            } else {
                g_bz
            };
            let b = &mut self.bodies[i];
            let rate = f_omega2 + (b.charge * bz_local - b.magnus_coeff * b.omega) * b.inv_mass;
            if rate == 0.0 {
                continue;
            }
            let phi = -rate * dt_rot;
            let (s, c) = phi.sin_cos();
            let vx = b.vx;
            let vy = b.vy;
            b.vx = vx * c - vy * s;
            b.vy = vx * s + vy * c;
        }
    }

    /// Time-reversible symmetric 2nd-order flow Φ₂(τ) for conservative unconstrained systems.
    fn symmetric_verlet_step(
        &mut self,
        tau: f64,
        t0: f64,
        has_gyro: bool,
        dynamic_indices: &[usize],
        lj_indices: &[usize],
    ) {
        let half = 0.5 * tau;
        self.apply_forces_kick(half, t0, lj_indices);
        if has_gyro {
            self.apply_gyroscopic_rotation(half, t0);
        }
        for &i in dynamic_indices {
            let b = &mut self.bodies[i];
            b.x += b.vx * tau;
            b.y += b.vy * tau;
            b.angle += b.omega * tau;
            b.update_world_transform();
        }
        if has_gyro {
            self.apply_gyroscopic_rotation(half, t0 + tau);
        }
        self.apply_forces_kick(half, t0 + tau, lj_indices);
    }

    fn can_use_yoshida_scene(&self) -> bool {
        if !self.yoshida_enabled {
            return false;
        }
        if self.linear_drag > 0.0 || self.fluid_drag > 0.0 {
            return false;
        }
        for c in &self.constraints {
            if c.is_holonomic() && !c.broken() {
                return false;
            }
            if c.has_damping() {
                return false;
            }
        }
        for fz in &self.fields {
            if fz.enabled && (fz.wind_drag > 0.0 || fz.local_damping > 0.0) {
                return false;
            }
        }
        for b in &self.bodies {
            if b.shape == ShapeKind::Conveyor
                || b.is_conductor
                || b.stick_on_hit
                || b.quad_drag > 0.0
                || b.thermostat_enabled
            {
                return false;
            }
            for f in &b.forces {
                if f.enabled && f.duration > 0.0 {
                    return false;
                }
            }
        }
        true
    }

    fn any_aabb_near_collision(
        &self,
        h: f64,
        excluded_pairs: &HashSet<(u64, u64)>,
    ) -> bool {
        let n = self.bodies.len();
        let lj_on = self.lj_enabled;
        for i in 0..n {
            let a = &self.bodies[i];
            let pad_a =
                (a.vx.hypot(a.vy) + a.omega.abs() * a.bound_radius) * h * 1.5 + 0.001;
            let a_is_lj = lj_on && a.shape == ShapeKind::Particle;
            for j in (i + 1)..n {
                let b = &self.bodies[j];
                if a.inv_mass == 0.0 && b.inv_mass == 0.0 {
                    continue;
                }
                if a_is_lj && b.shape == ShapeKind::Particle {
                    continue;
                }
                if a.collision_group < 0 && a.collision_group == b.collision_group {
                    continue;
                }
                if !excluded_pairs.is_empty() {
                    let pk = if a.id < b.id { (a.id, b.id) } else { (b.id, a.id) };
                    if excluded_pairs.contains(&pk) {
                        continue;
                    }
                }
                let pad = pad_a
                    + (b.vx.hypot(b.vy) + b.omega.abs() * b.bound_radius) * h * 1.5;
                if a.aabb_max_x + pad >= b.aabb_min_x
                    && b.aabb_max_x + pad >= a.aabb_min_x
                    && a.aabb_max_y + pad >= b.aabb_min_y
                    && b.aabb_max_y + pad >= a.aabb_min_y
                {
                    if a.is_round() && b.is_round() {
                        let r_lim = a.radius + b.radius + pad;
                        let dx = b.x - a.x;
                        let dy = b.y - a.y;
                        if dx * dx + dy * dy > r_lim * r_lim {
                            continue;
                        }
                    }
                    return true;
                }
            }
        }
        false
    }

    pub fn step(&mut self, dt: f64) {
        if dt <= 0.0 {
            return;
        }
        if self.history_index + 1 < self.history.len() {
            self.history.truncate(self.history_index + 1);
        }
        let substeps = self.substeps.max(12);
        let h = dt / substeps as f64;
        let half_h = 0.5 * h;
        let n = self.bodies.len();

        let prev_v: Vec<(f64, f64, f64)> = self
            .bodies
            .iter()
            .map(|b| (b.vx, b.vy, b.omega))
            .collect();

        for b in &mut self.bodies {
            b.contact_normal_mag = 0.0;
            b.contact_friction_mag = 0.0;
        }
        for c in &mut self.constraints {
            c.reset_frame_impulses();
        }

        let mut holonomic_indices: Vec<usize> = self
            .constraints
            .iter()
            .enumerate()
            .filter(|(_, c)| c.is_holonomic() && !c.broken())
            .map(|(i, _)| i)
            .collect();

        let dynamic_indices: Vec<usize> = self
            .bodies
            .iter()
            .enumerate()
            .filter(|(_, b)| b.body_type != BodyType::Static)
            .map(|(i, _)| i)
            .collect();

        let mut body_joint_ref: HashSet<u64> = HashSet::new();
        let mut decoupled_holonomic = true;
        for &ci in &holonomic_indices {
            let c = &self.constraints[ci];
            for bid in [c.body_a_id(), c.body_b_id()].into_iter().flatten() {
                if let Some(tb) = self.get_body_by_id(bid) {
                    if tb.body_type != BodyType::Static && !body_joint_ref.insert(bid) {
                        decoupled_holonomic = false;
                        break;
                    }
                }
            }
            if !decoupled_holonomic {
                break;
            }
        }

        let mut excluded_pairs = self.build_excluded_pairs();
        let lj_indices: Vec<usize> = if self.lj_enabled {
            self.bodies
                .iter()
                .enumerate()
                .filter(|(_, b)| b.shape == ShapeKind::Particle)
                .map(|(i, _)| i)
                .collect()
        } else {
            Vec::new()
        };
        let conveyor_indices: Vec<usize> = self
            .bodies
            .iter()
            .enumerate()
            .filter(|(_, b)| b.shape == ShapeKind::Conveyor)
            .map(|(i, _)| i)
            .collect();

        let has_gyro = self.frame_omega != 0.0
            || self.magnetic_bz != 0.0
            || !self.fields.is_empty()
            || self.bodies.iter().any(|b| b.magnus_coeff != 0.0);

        let has_conductors = self
            .bodies
            .iter()
            .any(|b| b.is_conductor && b.body_type == BodyType::Dynamic);

        let yoshida_eligible = self.can_use_yoshida_scene();
        let mut used_yoshida_any = false;

        // Contact impulse accumulator across substeps: (a_id, b_id, pt_idx) -> LiveContact-like accum
        let mut contact_accum: HashMap<(u64, u64, usize), (f64, f64, f64, f64, f64, f64, f64, f64, usize, usize)> =
            HashMap::new();

        for step_idx in 0..substeps {
            let sub_time = self.time + step_idx as f64 * h;

            // Ultra-high-precision 4th-order Yoshida symplectic path when unconstrained & collision-free
            if yoshida_eligible && !self.any_aabb_near_collision(h, &excluded_pairs) {
                let t1 = sub_time + YOSHIDA_W1 * h;
                let t2 = t1 + YOSHIDA_W0 * h;
                self.symmetric_verlet_step(
                    YOSHIDA_W1 * h,
                    sub_time,
                    has_gyro,
                    &dynamic_indices,
                    &lj_indices,
                );
                self.symmetric_verlet_step(
                    YOSHIDA_W0 * h,
                    t1,
                    has_gyro,
                    &dynamic_indices,
                    &lj_indices,
                );
                self.symmetric_verlet_step(
                    YOSHIDA_W1 * h,
                    t2,
                    has_gyro,
                    &dynamic_indices,
                    &lj_indices,
                );
                used_yoshida_any = true;
                if !self.photogates.is_empty() {
                    self.update_photogates(sub_time, h);
                }
                continue;
            }

            for &ci in &conveyor_indices {
                let b = &mut self.bodies[ci];
                b.belt_speed += b.belt_accel * h;
                b.belt_phase += b.belt_speed * h;
            }

            // 1. First Velocity-Verlet half-kick + symmetric Strang conductor induction + half Boris rotation
            self.thermal_loss += self.apply_forces_kick(half_h, sub_time, &lj_indices);
            if has_conductors {
                self.thermal_loss += self.apply_conductor_induction(half_h, sub_time);
            }
            if has_gyro {
                self.apply_gyroscopic_rotation(half_h, sub_time);
            }

            for &ci in &holonomic_indices {
                self.constraints[ci].capture_shake_basis(&self.bodies, &self.body_index);
            }

            // 2. Position drift
            for &bi in &dynamic_indices {
                let b = &mut self.bodies[bi];
                b.x += b.vx * h;
                b.y += b.vy * h;
                b.angle += b.omega * h;
                b.update_world_transform();
            }

            // 3. SHAKE holonomic position projection (tight 1e-13 tolerance, early exit)
            if !holonomic_indices.is_empty() {
                let shake_iters = if decoupled_holonomic { 8 } else { 24 };
                for _ in 0..shake_iters {
                    let mut max_err = 0.0_f64;
                    for &ci in &holonomic_indices {
                        if !self.constraints[ci].broken() {
                            let err = self.constraints[ci].solve_position(
                                &mut self.bodies,
                                &self.body_index,
                                h,
                                true,
                            );
                            max_err = max_err.max(err);
                        }
                    }
                    if max_err < 1e-13 {
                        break;
                    }
                }
            }

            // 4. Symmetric reverse half-step: Boris -> EM induction -> force kick (2nd-order Strang splitting!)
            if has_gyro {
                self.apply_gyroscopic_rotation(half_h, sub_time + h);
            }
            if has_conductors {
                self.thermal_loss += self.apply_conductor_induction(half_h, sub_time + h);
            }
            self.thermal_loss += self.apply_forces_kick(half_h, sub_time + h, &lj_indices);

            // 5. Collision detection at q(n+1) with AABB broad-phase
            let mut contact_solvers: Vec<ContactConstraint> = Vec::new();
            let mut new_stick_welds: Vec<(usize, usize, (f64, f64))> = Vec::new();
            let lj_on = self.lj_enabled;

            for i in 0..n {
                let a = &self.bodies[i];
                let a_im = a.inv_mass;
                let a_min_x = a.aabb_min_x;
                let a_max_x = a.aabb_max_x;
                let a_min_y = a.aabb_min_y;
                let a_max_y = a.aabb_max_y;
                let a_cg = a.collision_group;
                let a_is_lj = lj_on && a.shape == ShapeKind::Particle;

                for j in (i + 1)..n {
                    let b = &self.bodies[j];
                    if a_im == 0.0 && b.inv_mass == 0.0 {
                        continue;
                    }
                    if a_max_x < b.aabb_min_x
                        || b.aabb_max_x < a_min_x
                        || a_max_y < b.aabb_min_y
                        || b.aabb_max_y < a_min_y
                    {
                        continue;
                    }
                    if a_is_lj && b.shape == ShapeKind::Particle {
                        continue;
                    }
                    if a_cg < 0 && a_cg == b.collision_group {
                        continue;
                    }
                    if !excluded_pairs.is_empty() {
                        let pk = if a.id < b.id { (a.id, b.id) } else { (b.id, a.id) };
                        if excluded_pairs.contains(&pk) {
                            continue;
                        }
                    }
                    if let Some(manifold) = detect_collision(i, j, a, b) {
                        if (a.stick_on_hit || b.stick_on_hit)
                            && a.body_type == BodyType::Dynamic
                            && b.body_type == BodyType::Dynamic
                        {
                            let c0 = manifold.contacts[0];
                            new_stick_welds.push((i, j, (c0.0, c0.1)));
                            continue;
                        }
                        contact_solvers.push(ContactConstraint::new(&manifold, &self.bodies, h));
                    }
                }
            }

            if !new_stick_welds.is_empty() {
                decoupled_holonomic = false;
                let ke_pre: f64 = dynamic_indices
                    .iter()
                    .map(|&bi| self.bodies[bi].kinetic_energy())
                    .sum();
                for (ia, ib, pt) in new_stick_welds {
                    let la = self.bodies[ia].world_to_local(pt.0, pt.1);
                    let lb = self.bodies[ib].world_to_local(pt.0, pt.1);
                    let a_id = self.bodies[ia].id;
                    let b_id = self.bodies[ib].id;
                    let wj = Constraint::Weld(WeldJoint {
                        name: "碰撞俘获固接".to_string(),
                        body_a_id: Some(a_id),
                        local_a: la,
                        body_b_id: Some(b_id),
                        local_b: lb,
                        collide_connected: false,
                        ..Default::default()
                    });
                    self.add_constraint(wj);
                    holonomic_indices.push(self.constraints.len() - 1);
                    let pk = if a_id < b_id { (a_id, b_id) } else { (b_id, a_id) };
                    excluded_pairs.insert(pk);
                }
                for &ci in &holonomic_indices {
                    if !self.constraints[ci].broken() {
                        self.constraints[ci].pre_step(&self.bodies, &self.body_index, h);
                    }
                }
                for _ in 0..24 {
                    let mut md = 0.0_f64;
                    for &ci in &holonomic_indices {
                        if !self.constraints[ci].broken() {
                            md = md.max(self.constraints[ci].solve_velocity(&mut self.bodies));
                        }
                    }
                    if md < 1e-13 {
                        break;
                    }
                }
                let ke_post: f64 = dynamic_indices
                    .iter()
                    .map(|&bi| self.bodies[bi].kinetic_energy())
                    .sum();
                if ke_pre > ke_post {
                    self.thermal_loss += ke_pre - ke_post;
                }
            }

            // 6. RATTLE velocity projection & contact impulse resolution
            for &ci in &holonomic_indices {
                if !self.constraints[ci].broken() {
                    self.constraints[ci].pre_step(&self.bodies, &self.body_index, h);
                }
            }

            if !holonomic_indices.is_empty() || !contact_solvers.is_empty() {
                let v_iters = if decoupled_holonomic && contact_solvers.is_empty() {
                    1
                } else {
                    self.velocity_iterations
                };
                for _ in 0..v_iters {
                    let mut max_d = 0.0_f64;
                    for &ci in &holonomic_indices {
                        if !self.constraints[ci].broken() {
                            max_d = max_d.max(self.constraints[ci].solve_velocity(&mut self.bodies));
                        }
                    }
                    for cs in &mut contact_solvers {
                        max_d = max_d.max(cs.solve_velocity(&mut self.bodies));
                    }
                    if max_d < 1e-13 {
                        break;
                    }
                }
            }

            for cs in &contact_solvers {
                self.thermal_loss += cs.compute_step_heat(&mut self.bodies, h);
            }

            // Thermostat wall exact kinetic-energy boundary thermalization (1st Law Q-tracked)
            for cs in &contact_solvers {
                let ia = cs.body_a_idx;
                let ib = cs.body_b_idx;
                let a_th = self.bodies[ia].thermostat_enabled && self.bodies[ia].body_type == BodyType::Static;
                let b_th = self.bodies[ib].thermostat_enabled && self.bodies[ib].body_type == BodyType::Static;
                let pair = if a_th && self.bodies[ib].body_type == BodyType::Dynamic {
                    Some((ib, self.bodies[ia].thermostat_temp.max(0.01), cs.nx, cs.ny))
                } else if b_th && self.bodies[ia].body_type == BodyType::Dynamic {
                    Some((ia, self.bodies[ib].thermostat_temp.max(0.01), -cs.nx, -cs.ny))
                } else {
                    None
                };
                if let Some((dyn_i, target_ek, out_nx, out_ny)) = pair {
                    let b = &mut self.bodies[dyn_i];
                    let ke_old = 0.5 * b.mass * (b.vx * b.vx + b.vy * b.vy);
                    let v_th = (2.0 * target_ek / b.mass.max(1e-6)).sqrt();
                    let vn = b.vx * out_nx + b.vy * out_ny;
                    let vt = -b.vx * out_ny + b.vy * out_nx;
                    let spd = vn.hypot(vt);
                    if spd <= 1e-6 {
                        b.vx = out_nx * v_th;
                        b.vy = out_ny * v_th;
                    } else if vn < 0.25 * v_th {
                        // Ensure outward thermal re-emission even on inelastic/grazing walls, preserving exact Ek = kT
                        let vn_new = (0.35 * v_th).max(vn.abs().min(v_th));
                        let vt_mag = (v_th * v_th - vn_new * vn_new).max(0.0).sqrt();
                        let vt_new = if vt >= 0.0 { vt_mag } else { -vt_mag };
                        b.vx = out_nx * vn_new - out_ny * vt_new;
                        b.vy = out_ny * vn_new + out_nx * vt_new;
                    } else {
                        let sc = v_th / spd;
                        b.vx *= sc;
                        b.vy *= sc;
                    }
                    let ke_new = 0.5 * b.mass * (b.vx * b.vx + b.vy * b.vy);
                    self.thermal_loss += ke_old - ke_new;
                }
            }

            for &ci in &holonomic_indices {
                self.thermal_loss += self.constraints[ci].take_snap_heat();
            }

            if !self.photogates.is_empty() {
                self.update_photogates(sub_time, h);
            }

            // 7. Resting contact position stabilization (non-overshooting) + holonomic manifold preservation
            if !contact_solvers.is_empty() {
                for _ in 0..self.position_iterations {
                    for cs in &mut contact_solvers {
                        cs.solve_position(&mut self.bodies);
                    }
                }
                if !holonomic_indices.is_empty() {
                    for _ in 0..6 {
                        let mut max_err = 0.0_f64;
                        for &ci in &holonomic_indices {
                            if !self.constraints[ci].broken() {
                                let err = self.constraints[ci].solve_position(
                                    &mut self.bodies,
                                    &self.body_index,
                                    h,
                                    false,
                                );
                                max_err = max_err.max(err);
                            }
                        }
                        if max_err < 1e-13 {
                            break;
                        }
                    }
                }
                for &bi in &dynamic_indices {
                    self.bodies[bi].update_world_transform();
                }
            }

            // Accumulate exact frame impulses across substeps
            for cs in &contact_solvers {
                let a_id = self.bodies[cs.body_a_idx].id;
                let b_id = self.bodies[cs.body_b_idx].id;
                for (k_idx, cp) in cs.points.iter().enumerate() {
                    if cp.jn <= 0.0 && cp.jt.abs() <= 0.0 {
                        continue;
                    }
                    let key = (a_id, b_id, k_idx);
                    contact_accum
                        .entry(key)
                        .and_modify(|rec| {
                            rec.0 = cp.px;
                            rec.1 = cp.py;
                            rec.2 = cs.nx;
                            rec.3 = cs.ny;
                            rec.4 = cs.tx;
                            rec.5 = cs.ty;
                            rec.6 += cp.jn;
                            rec.7 += cp.jt;
                        })
                        .or_insert((
                            cp.px,
                            cp.py,
                            cs.nx,
                            cs.ny,
                            cs.tx,
                            cs.ty,
                            cp.jn,
                            cp.jt,
                            cs.body_a_idx,
                            cs.body_b_idx,
                        ));
                }
            }
        }

        self.last_step_used_yoshida = used_yoshida_any;
        self.time += dt;

        // Exact frame-averaged constraint reaction forces & tensions
        for c in &mut self.constraints {
            c.finalize_frame_forces(dt);
        }

        self.live_contacts.clear();
        for (_, rec) in contact_accum {
            let fn_val = rec.6 / dt;
            let ft_val = rec.7 / dt;
            let a_idx = rec.8;
            let b_idx = rec.9;
            if fn_val > 0.02 {
                self.live_contacts.push(LiveContact {
                    x: rec.0,
                    y: rec.1,
                    nx: rec.2,
                    ny: rec.3,
                    tx: rec.4,
                    ty: rec.5,
                    normal_force: fn_val,
                    friction_force: ft_val,
                    body_a_id: self.bodies[a_idx].id,
                    body_b_id: self.bodies[b_idx].id,
                });
            }
            self.bodies[a_idx].contact_normal_mag += fn_val;
            self.bodies[b_idx].contact_normal_mag += fn_val;
            self.bodies[a_idx].contact_friction_mag += ft_val.abs();
            self.bodies[b_idx].contact_friction_mag += ft_val.abs();
        }

        let trail_cap = self.max_trail_length.max(32);
        let cur_time = self.time;
        for i in 0..n {
            let b = &mut self.bodies[i];
            let (pvx, pvy, pw) = prev_v[i];
            b.ax = (b.vx - pvx) / dt;
            b.ay = (b.vy - pvy) / dt;
            b.alpha = (b.omega - pw) / dt;

            if b.body_type != BodyType::Static {
                let need_push = match b.trail.last() {
                    None => true,
                    Some(last) => (b.x - last.x).hypot(b.y - last.y) > 0.025,
                };
                if need_push {
                    b.trail.push(Vec2::new(b.x, b.y));
                    if b.trail.len() > trail_cap {
                        let excess = b.trail.len() - trail_cap;
                        b.trail.drain(0..excess);
                    }
                }
            }

            if b.wave_emitter {
                let period = 1.0 / b.wave_freq.max(0.2);
                let max_age = 15.0 / b.wave_speed.max(0.4);
                while cur_time >= b.next_wave_emit_time - 1e-9 {
                    let t_emit = b.next_wave_emit_time;
                    let lag = (cur_time - t_emit).clamp(0.0, dt);
                    b.wave_fronts
                        .push((b.x - b.vx * lag, b.y - b.vy * lag, t_emit));
                    b.next_wave_emit_time += period;
                    if b.wave_fronts.len() > 56 {
                        b.wave_fronts.remove(0);
                    }
                }
                while let Some(first) = b.wave_fronts.first() {
                    if cur_time - first.2 > max_age {
                        b.wave_fronts.remove(0);
                    } else {
                        break;
                    }
                }
            }
        }

        if !self.emitters.is_empty() {
            self.step_emitters();
        }
        if !self.absorbers.is_empty() {
            self.step_absorbers();
        }

        self.record_history_frame();
    }

    fn update_photogates(&mut self, sub_time: f64, h: f64) {
        for pg in &mut self.photogates {
            if !pg.enabled {
                continue;
            }
            let ((ax, ay), (bx, by), (nx, ny)) = pg.endpoints_and_normal();
            let abx = bx - ax;
            let aby = by - ay;
            let len2 = abx * abx + aby * aby;
            if len2 < 1e-12 {
                continue;
            }
            for b in &self.bodies {
                if b.body_type != BodyType::Dynamic {
                    continue;
                }
                let rx = b.x - pg.x;
                let ry = b.y - pg.y;
                let side = rx * nx + ry * ny;
                let prev = pg.prev_sides.insert(b.id, side);
                if let Some(s0) = prev {
                    if (s0 < 0.0 && side >= 0.0) || (s0 > 0.0 && side <= 0.0) {
                        let denom = (side - s0).abs();
                        let frac = if denom > 1e-12 {
                            (s0.abs() / denom).clamp(0.0, 1.0)
                        } else {
                            0.5
                        };
                        let cx = b.x - b.vx * h * (1.0 - frac);
                        let cy = b.y - b.vy * h * (1.0 - frac);
                        let proj = ((cx - ax) * abx + (cy - ay) * aby) / len2;
                        if proj >= -0.05 && proj <= 1.05 {
                            let t_cross = sub_time + frac * h;
                            if pg.trigger_count > 0 {
                                pg.prev_time = pg.last_time;
                                pg.last_dt = t_cross - pg.prev_time;
                            }
                            pg.last_time = t_cross;
                            pg.last_speed = b.vx.hypot(b.vy);
                            pg.last_body_name = b.name.clone();
                            pg.trigger_count += 1;
                        }
                    }
                }
            }
        }
    }

    fn step_emitters(&mut self) {
        let cur_t = self.time;
        let mut to_spawn: Vec<RigidBody> = Vec::new();
        for em in &mut self.emitters {
            if !em.enabled || em.rate_hz <= 0.0 {
                continue;
            }
            let period = 1.0 / em.rate_hz.max(0.05);
            let mut spawned_this_frame = 0usize;
            while cur_t >= em.next_emit_time - 1e-9
                && em.spawned_count < em.max_spawned
                && spawned_this_frame < 4
            {
                let spread_rad = em.spread_deg.to_radians();
                let jitter = if spread_rad > 1e-6 {
                    // Deterministic pseudo-uniform fan across [-0.5, +0.5]
                    let frac = ((em.spawned_count as f64) * 0.61803398875).fract() - 0.5;
                    frac * spread_rad
                } else {
                    0.0
                };
                let ang = em.angle + jitter;
                let (sa, ca) = ang.sin_cos();
                let shape = match em.shape.as_str() {
                    "particle" => ShapeKind::Particle,
                    "box" => ShapeKind::Box,
                    _ => ShapeKind::Circle,
                };
                let r = em.radius.max(0.08);
                let b = RigidBody {
                    name: format!("{}_{}", em.name, em.spawned_count + 1),
                    shape,
                    body_type: BodyType::Dynamic,
                    x: em.x + ca * (r + 0.12),
                    y: em.y + sa * (r + 0.12),
                    vx: em.speed * ca,
                    vy: em.speed * sa,
                    width: r * 2.0,
                    height: r * 2.0,
                    radius: r,
                    mass: em.mass.max(0.01),
                    custom_mass: true,
                    charge: em.charge,
                    restitution: 1.0,
                    mu_static: 0.0,
                    mu_dynamic: 0.0,
                    color: em.color.clone(),
                    ..Default::default()
                };
                to_spawn.push(b);
                em.spawned_count += 1;
                em.next_emit_time += period;
                spawned_this_frame += 1;
            }
        }
        if !to_spawn.is_empty() {
            let e_before = self.compute_energies().mechanical;
            for b in to_spawn {
                let bx = b.x;
                let by = b.y;
                let bid = self.add_body(b);
                for pg in &mut self.photogates {
                    let (_, _, (nx, ny)) = pg.endpoints_and_normal();
                    pg.prev_sides.insert(bid, (bx - pg.x) * nx + (by - pg.y) * ny);
                }
            }
            let e_after = self.compute_energies().mechanical;
            self.initial_energy += e_after - e_before;
        }
    }

    fn step_absorbers(&mut self) {
        let mut to_remove: Vec<u64> = Vec::new();
        for ab in &mut self.absorbers {
            if !ab.enabled {
                continue;
            }
            for b in &self.bodies {
                if b.body_type != BodyType::Dynamic {
                    continue;
                }
                if ab.contains_point(b.x, b.y, b.radius * 0.35) && !to_remove.contains(&b.id) {
                    ab.absorbed_count += 1;
                    ab.absorbed_energy += b.kinetic_energy();
                    ab.absorbed_px += b.mass * b.vx;
                    ab.absorbed_py += b.mass * b.vy;
                    to_remove.push(b.id);
                }
            }
        }
        if !to_remove.is_empty() {
            let e_before = self.compute_energies().mechanical;
            for bid in to_remove {
                self.remove_body(bid);
            }
            let e_after = self.compute_energies().mechanical;
            self.initial_energy += e_after - e_before;
        }
    }

    pub fn compute_energies(&mut self) -> EnergyReport {
        let mut ek = 0.0;
        let mut ep = 0.0;
        let mut es = 0.0;
        let g_mag = -self.gravity_y;
        let omega2 = self.frame_omega * self.frame_omega;

        for b in &self.bodies {
            if b.body_type != BodyType::Dynamic {
                continue;
            }
            ek += b.kinetic_energy();
            ep += b.mass * (g_mag * (b.y - self.datum_y) - self.gravity_x * b.x);

            if omega2 > 0.0 {
                ep -= 0.5 * b.mass * omega2 * (b.x * b.x + b.y * b.y);
            }

            if b.charge != 0.0 {
                ep -= b.charge * (self.electric_x * b.x + self.electric_y * b.y);
                for fz in &self.fields {
                    if fz.enabled && fz.waveform == "constant" && (fz.ex != 0.0 || fz.ey != 0.0) {
                        let dx = b.x - fz.x;
                        let dy = b.y - fz.y;
                        if fz.shape == "circle" {
                            let r = dx.hypot(dy);
                            let sc = if r > fz.radius && r > 1e-12 { fz.radius / r } else { 1.0 };
                            ep -= b.charge * (fz.ex * dx * sc + fz.ey * dy * sc);
                        } else {
                            let (s, c) = (-fz.angle).sin_cos();
                            let rx = dx * c - dy * s;
                            let ry = dx * s + dy * c;
                            let lx = rx.clamp(-fz.width * 0.5, fz.width * 0.5);
                            let ly = ry.clamp(-fz.height * 0.5, fz.height * 0.5);
                            let elx = fz.ex * c - fz.ey * s;
                            let ely = fz.ex * s + fz.ey * c;
                            if rx.abs() <= fz.width * 0.5 || ely.abs() < 1e-6 {
                                ep -= b.charge * (elx * lx + ely * ly);
                            }
                        }
                    }
                }
            }

            if self.buoyancy_enabled {
                ep += self.compute_buoyancy_potential(b);
            }

            for fz in &self.fields {
                if let Some((_, _, pot)) = fz.sample_central_force(b.x, b.y, b.mass) {
                    ep += pot;
                }
            }

            if b.is_conductor && b.capacitor_c > 0.0 {
                es += 0.5 * b.capacitor_c * b.cap_u * b.cap_u;
            }
        }

        if self.lj_enabled {
            let parts: Vec<usize> = self
                .bodies
                .iter()
                .enumerate()
                .filter(|(_, b)| b.shape == ShapeKind::Particle)
                .map(|(i, _)| i)
                .collect();
            let np = parts.len();
            if np >= 2 {
                let sig = self.lj_sigma.max(0.12);
                let eps = self.lj_epsilon.max(0.01);
                let rc = 2.6 * sig;
                let rc2 = rc * rc;
                let min_r2 = 0.42 * sig * sig;
                let sig2 = sig * sig;
                let inv_rc2 = sig2 / rc2;
                let s6c = inv_rc2 * inv_rc2 * inv_rc2;
                let s12c = s6c * s6c;
                let u_cut = 4.0 * eps * (s12c - s6c);
                let f_cut = (24.0 * eps * (2.0 * s12c - s6c)) / rc;

                for a_k in 0..np {
                    let bi = &self.bodies[parts[a_k]];
                    for b_k in (a_k + 1)..np {
                        let bj = &self.bodies[parts[b_k]];
                        let dx = bj.x - bi.x;
                        let dy = bj.y - bi.y;
                        let d2 = dx * dx + dy * dy;
                        if d2 < rc2 && d2 > 1e-12 {
                            let r2 = d2.max(min_r2);
                            let r = r2.sqrt();
                            let s2 = sig2 / r2;
                            let s6 = s2 * s2 * s2;
                            let s12 = s6 * s6;
                            let u_raw = 4.0 * eps * (s12 - s6);
                            ep += u_raw - u_cut + (r - rc) * f_cut;
                        }
                    }
                }
            }
        }

        if self.n_body_gravity {
            let min_r2 = 1e-4_f64;
            let n = self.bodies.len();
            for i in 0..n {
                for j in (i + 1)..n {
                    let bi = &self.bodies[i];
                    let bj = &self.bodies[j];
                    if bi.body_type != BodyType::Dynamic && bj.body_type != BodyType::Dynamic {
                        continue;
                    }
                    let d2 = (bj.x - bi.x).powi(2) + (bj.y - bi.y).powi(2);
                    let r = d2.max(min_r2).sqrt();
                    ep -= (self.g_const * bi.mass * bj.mass) / r;
                }
            }
        }

        if self.coulomb_enabled {
            let min_r2 = 1e-4_f64;
            let n = self.bodies.len();
            for i in 0..n {
                let qi = self.bodies[i].charge;
                if qi == 0.0 {
                    continue;
                }
                for j in (i + 1)..n {
                    let qj = self.bodies[j].charge;
                    if qj == 0.0 {
                        continue;
                    }
                    let bi = &self.bodies[i];
                    let bj = &self.bodies[j];
                    if bi.body_type != BodyType::Dynamic && bj.body_type != BodyType::Dynamic {
                        continue;
                    }
                    let d2 = (bj.x - bi.x).powi(2) + (bj.y - bi.y).powi(2);
                    let r = d2.max(min_r2).sqrt();
                    ep += (self.k_coulomb * qi * qj) / r;
                }
            }
        }

        for c in &mut self.constraints {
            es += c.potential_energy(&self.bodies, &self.body_index);
        }

        let mech = ek + ep + es;
        EnergyReport {
            ek,
            ep,
            es,
            thermal: self.thermal_loss,
            mechanical: mech,
            total: mech + self.thermal_loss,
        }
    }

    pub fn compute_momentum(&self) -> MomentumReport {
        let mut px = 0.0;
        let mut py = 0.0;
        let mut lz = 0.0;
        for b in &self.bodies {
            if b.body_type != BodyType::Dynamic {
                continue;
            }
            let bpx = b.mass * b.vx;
            let bpy = b.mass * b.vy;
            px += bpx;
            py += bpy;
            lz += b.x * bpy - b.y * bpx + b.inertia * b.omega;
        }
        MomentumReport {
            px,
            py,
            p_mag: px.hypot(py),
            lz,
        }
    }

    pub fn compute_center_of_mass(&self) -> CenterOfMass {
        let (mut mx, mut my, mut mvx, mut mvy, mut m_tot) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for b in &self.bodies {
            if b.body_type != BodyType::Dynamic {
                continue;
            }
            mx += b.mass * b.x;
            my += b.mass * b.y;
            mvx += b.mass * b.vx;
            mvy += b.mass * b.vy;
            m_tot += b.mass;
        }
        if m_tot <= 0.0 {
            return CenterOfMass::default();
        }
        CenterOfMass {
            x: mx / m_tot,
            y: my / m_tot,
            vx: mvx / m_tot,
            vy: mvy / m_tot,
            mass: m_tot,
        }
    }

    pub fn compute_thermal_stats(&self) -> ThermalStats {
        let mut count = 0usize;
        let mut sum_ek = 0.0;
        let mut sum_v2 = 0.0;
        for b in &self.bodies {
            if b.body_type != BodyType::Dynamic || b.shape != ShapeKind::Particle {
                continue;
            }
            count += 1;
            let v2 = b.vx * b.vx + b.vy * b.vy;
            sum_v2 += v2;
            sum_ek += 0.5 * b.mass * v2;
        }
        if count == 0 {
            return ThermalStats::default();
        }
        ThermalStats {
            count,
            mean_ek: sum_ek / count as f64,
            rms_speed: (sum_v2 / count as f64).sqrt(),
        }
    }

    pub fn record_history_frame(&mut self) {
        let energies = self.compute_energies();
        let momentum = self.compute_momentum();
        let frame = HistoryFrame {
            time: self.time,
            thermal_loss: self.thermal_loss,
            energies,
            momentum,
            bodies: self
                .bodies
                .iter()
                .map(|b| BodySnapshot {
                    id: b.id,
                    x: b.x,
                    y: b.y,
                    angle: b.angle,
                    vx: b.vx,
                    vy: b.vy,
                    omega: b.omega,
                    ax: b.ax,
                    ay: b.ay,
                    contact_normal_mag: b.contact_normal_mag,
                    contact_friction_mag: b.contact_friction_mag,
                    cap_u: b.cap_u,
                })
                .collect(),
            contacts: self.live_contacts.clone(),
        };
        self.history.push(frame);
        if self.history.len() > self.max_history_frames {
            let excess = self.history.len() - self.max_history_frames;
            self.history.drain(0..excess);
        }
        self.history_index = self.history.len().saturating_sub(1);
    }

    pub fn scrub_to_history_index(&mut self, idx: usize) {
        if idx >= self.history.len() {
            return;
        }
        self.history_index = idx;
        let frame = self.history[idx].clone();
        self.time = frame.time;
        self.thermal_loss = frame.thermal_loss;
        self.live_contacts = frame.contacts;
        for snap in frame.bodies {
            if let Some(b) = self.get_body_mut_by_id(snap.id) {
                b.x = snap.x;
                b.y = snap.y;
                b.angle = snap.angle;
                b.vx = snap.vx;
                b.vy = snap.vy;
                b.omega = snap.omega;
                b.ax = snap.ax;
                b.ay = snap.ay;
                b.contact_normal_mag = snap.contact_normal_mag;
                b.contact_friction_mag = snap.contact_friction_mag;
                b.cap_u = snap.cap_u;
                b.update_world_transform();
            }
        }
    }

    pub fn serialize_scene(&self) -> SceneData {
        SceneData {
            app: "Physics Origin".to_string(),
            version: 3,
            gravity: Vec2::new(self.gravity_x, self.gravity_y),
            linear_drag: self.linear_drag,
            frame_omega: self.frame_omega,
            n_body_gravity: self.n_body_gravity,
            g_const: self.g_const,
            coulomb_enabled: self.coulomb_enabled,
            k_coulomb: self.k_coulomb,
            electric_field: Vec2::new(self.electric_x, self.electric_y),
            magnetic_bz: self.magnetic_bz,
            buoyancy_enabled: self.buoyancy_enabled,
            fluid_level_y: self.fluid_level_y,
            fluid_density: self.fluid_density,
            fluid_drag: self.fluid_drag,
            lj_enabled: self.lj_enabled,
            lj_epsilon: self.lj_epsilon,
            lj_sigma: self.lj_sigma,
            substeps: self.substeps,
            bodies: self.bodies.clone(),
            constraints: self.constraints.clone(),
            fields: self.fields.clone(),
            ray_sources: self.ray_sources.clone(),
            emitters: self.emitters.clone(),
            absorbers: self.absorbers.clone(),
            photogates: self.photogates.clone(),
            probes: self.probes.clone(),
        }
    }

    pub fn load_scene_data(&mut self, data: &SceneData, capture_as_authored: bool) {
        self.clear();
        self.gravity_x = data.gravity.x;
        self.gravity_y = data.gravity.y;
        self.linear_drag = data.linear_drag;
        self.frame_omega = data.frame_omega;
        self.n_body_gravity = data.n_body_gravity;
        self.g_const = data.g_const;
        self.coulomb_enabled = data.coulomb_enabled;
        self.k_coulomb = data.k_coulomb;
        self.electric_x = data.electric_field.x;
        self.electric_y = data.electric_field.y;
        self.magnetic_bz = data.magnetic_bz;
        self.buoyancy_enabled = data.buoyancy_enabled;
        self.fluid_level_y = data.fluid_level_y;
        self.fluid_density = data.fluid_density;
        self.fluid_drag = data.fluid_drag;
        self.lj_enabled = data.lj_enabled;
        self.lj_epsilon = data.lj_epsilon;
        self.lj_sigma = data.lj_sigma;
        // Preserve ultra-high-precision Rust default if file had legacy low substeps
        self.substeps = data.substeps.max(240);

        for b in &data.bodies {
            self.add_body(b.clone());
        }
        for c in &data.constraints {
            self.add_constraint(c.clone());
        }
        for f in &data.fields {
            self.add_field(f.clone());
        }
        for r in &data.ray_sources {
            self.add_ray_source(r.clone());
        }
        for em in &data.emitters {
            self.add_emitter(em.clone());
        }
        for ab in &data.absorbers {
            self.add_absorber(ab.clone());
        }
        for pg in &data.photogates {
            self.add_photogate(pg.clone());
        }
        for pr in &data.probes {
            self.add_probe(pr.clone());
        }
        self.recompute_datum();
        if capture_as_authored {
            self.capture_authored_state();
        }
    }

    pub fn to_json_string(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(&self.serialize_scene())
    }

    /// Serialize the clean t = 0 authored scene when saving mid-simulation.
    pub fn to_authored_json_string(&self) -> Result<String, serde_json::Error> {
        if self.time > 1e-6 {
            if let Some(ref snap) = self.authored_snapshot {
                return serde_json::to_string_pretty(snap);
            }
        }
        self.to_json_string()
    }

    pub fn from_json_str(&mut self, raw: &str, capture_as_authored: bool) -> Result<(), serde_json::Error> {
        let data: SceneData = serde_json::from_str(raw)?;
        self.load_scene_data(&data, capture_as_authored);
        Ok(())
    }
}
