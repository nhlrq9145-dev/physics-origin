//! Seven Holonomic & Force Kinematic Joints with ultra-tight 1e-13 SHAKE/RATTLE projection.

use crate::body::RigidBody;
use crate::vec2::{clamp_f64, wrap_angle_diff, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

fn default_true() -> bool {
    true
}
fn default_motor_speed() -> f64 {
    2.5
}
fn default_max_torque() -> f64 {
    80.0
}
fn default_length() -> f64 {
    2.0
}
fn default_stiffness() -> f64 {
    60.0
}
fn default_one() -> f64 {
    1.0
}
fn default_total_len() -> f64 {
    6.0
}
fn default_pulley_a() -> Vec2 {
    Vec2::new(-1.0, 4.0)
}
fn default_pulley_b() -> Vec2 {
    Vec2::new(1.0, 4.0)
}
fn default_axis_x() -> Vec2 {
    Vec2::new(1.0, 0.0)
}
fn default_guide_len() -> f64 {
    6.0
}
fn default_prism_motor_speed() -> f64 {
    2.0
}
fn default_prism_max_force() -> f64 {
    100.0
}

#[inline]
fn resolve_world_pt(bodies: &[RigidBody], map: &HashMap<u64, usize>, id: Option<u64>, l: Vec2) -> Vec2 {
    match id.and_then(|bid| map.get(&bid).copied()) {
        Some(idx) => bodies[idx].local_to_world(l.x, l.y),
        None => l,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Constraint {
    Pin(PinJoint),
    Rod(DistanceJoint),
    Spring(SpringJoint),
    Pulley(PulleyJoint),
    Prismatic(PrismaticJoint),
    Weld(WeldJoint),
    Gear(GearJoint),
}

impl Constraint {
    pub fn id(&self) -> u64 {
        match self {
            Self::Pin(c) => c.id,
            Self::Rod(c) => c.id,
            Self::Spring(c) => c.id,
            Self::Pulley(c) => c.id,
            Self::Prismatic(c) => c.id,
            Self::Weld(c) => c.id,
            Self::Gear(c) => c.id,
        }
    }

    pub fn set_id(&mut self, id: u64) {
        match self {
            Self::Pin(c) => c.id = id,
            Self::Rod(c) => c.id = id,
            Self::Spring(c) => c.id = id,
            Self::Pulley(c) => c.id = id,
            Self::Prismatic(c) => c.id = id,
            Self::Weld(c) => c.id = id,
            Self::Gear(c) => c.id = id,
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Self::Pin(c) => &c.name,
            Self::Rod(c) => &c.name,
            Self::Spring(c) => &c.name,
            Self::Pulley(c) => &c.name,
            Self::Prismatic(c) => &c.name,
            Self::Weld(c) => &c.name,
            Self::Gear(c) => &c.name,
        }
    }

    pub fn kind_str(&self) -> &'static str {
        match self {
            Self::Pin(_) => "pin",
            Self::Rod(_) => "rod",
            Self::Spring(_) => "spring",
            Self::Pulley(_) => "pulley",
            Self::Prismatic(_) => "prismatic",
            Self::Weld(_) => "weld",
            Self::Gear(_) => "gear",
        }
    }

    pub fn is_holonomic(&self) -> bool {
        !matches!(self, Self::Spring(_))
    }

    pub fn broken(&self) -> bool {
        match self {
            Self::Weld(w) => w.broken,
            _ => false,
        }
    }

    pub fn collide_connected(&self) -> bool {
        match self {
            Self::Pin(c) => c.collide_connected,
            Self::Rod(c) => c.collide_connected,
            Self::Spring(c) => c.collide_connected,
            Self::Pulley(c) => c.collide_connected,
            Self::Prismatic(c) => c.collide_connected,
            Self::Weld(c) => c.collide_connected,
            Self::Gear(c) => c.collide_connected,
        }
    }

    pub fn body_a_id(&self) -> Option<u64> {
        match self {
            Self::Pin(c) => c.body_a_id,
            Self::Rod(c) => c.body_a_id,
            Self::Spring(c) => c.body_a_id,
            Self::Pulley(c) => c.body_a_id,
            Self::Prismatic(c) => c.body_a_id,
            Self::Weld(c) => c.body_a_id,
            Self::Gear(c) => c.body_a_id,
        }
    }

    pub fn body_b_id(&self) -> Option<u64> {
        match self {
            Self::Pin(c) => c.body_b_id,
            Self::Rod(c) => c.body_b_id,
            Self::Spring(c) => c.body_b_id,
            Self::Pulley(c) => c.body_b_id,
            Self::Prismatic(c) => c.body_b_id,
            Self::Weld(c) => c.body_b_id,
            Self::Gear(c) => c.body_b_id,
        }
    }

    pub fn has_damping(&self) -> bool {
        match self {
            Self::Spring(s) => s.damping > 0.0,
            Self::Pin(p) => p.torsion_damping > 0.0,
            _ => false,
        }
    }

    pub fn reset_frame_impulses(&mut self) {
        match self {
            Self::Pin(c) => {
                c.frame_imp_x = 0.0;
                c.frame_imp_y = 0.0;
            }
            Self::Rod(c) => c.frame_imp = 0.0,
            Self::Pulley(c) => c.frame_imp = 0.0,
            Self::Prismatic(c) => c.frame_imp = 0.0,
            Self::Weld(c) => {
                c.pin_helper.frame_imp_x = 0.0;
                c.pin_helper.frame_imp_y = 0.0;
            }
            Self::Gear(c) => c.frame_imp = 0.0,
            Self::Spring(_) => {}
        }
    }

    pub fn finalize_frame_forces(&mut self, dt: f64) {
        if dt <= 0.0 {
            return;
        }
        match self {
            Self::Pin(c) => c.reaction_force = c.frame_imp_x.hypot(c.frame_imp_y) / dt,
            Self::Weld(c) => {
                c.reaction_force = c.pin_helper.frame_imp_x.hypot(c.pin_helper.frame_imp_y) / dt;
            }
            Self::Rod(c) => c.tension_force = c.frame_imp / dt,
            Self::Pulley(c) => c.tension = (c.frame_imp / dt).max(0.0),
            Self::Prismatic(c) => c.normal_force = c.frame_imp.abs() / dt,
            Self::Gear(c) => c.transmitted_torque = c.frame_imp.abs() / dt,
            Self::Spring(_) => {}
        }
    }

    pub fn apply_force(
        &mut self,
        bodies: &mut [RigidBody],
        map: &HashMap<u64, usize>,
        dt_kick: f64,
    ) -> f64 {
        match self {
            Self::Pin(c) => c.apply_force(bodies, map, dt_kick),
            Self::Spring(c) => c.apply_force(bodies, map, dt_kick),
            _ => 0.0,
        }
    }

    pub fn potential_energy(&mut self, bodies: &[RigidBody], map: &HashMap<u64, usize>) -> f64 {
        match self {
            Self::Pin(c) => c.potential_energy(bodies, map),
            Self::Spring(c) => c.potential_energy(bodies, map),
            _ => 0.0,
        }
    }

    pub fn capture_shake_basis(&mut self, bodies: &[RigidBody], map: &HashMap<u64, usize>) {
        match self {
            Self::Pin(c) => c.capture_shake_basis(bodies, map),
            Self::Rod(c) => c.capture_shake_basis(bodies, map),
            Self::Weld(c) => c.capture_shake_basis(bodies, map),
            _ => {}
        }
    }

    /// Returns constraint violation magnitude for convergence checking.
    pub fn solve_position(
        &mut self,
        bodies: &mut [RigidBody],
        map: &HashMap<u64, usize>,
        h: f64,
        update_vel: bool,
    ) -> f64 {
        match self {
            Self::Pin(c) => c.solve_position(bodies, map, h, update_vel),
            Self::Rod(c) => c.solve_position(bodies, map, h, update_vel),
            Self::Pulley(c) => c.solve_position(bodies, map, h, update_vel),
            Self::Prismatic(c) => c.solve_position(bodies, map, h, update_vel),
            Self::Weld(c) => c.solve_position(bodies, map, h, update_vel),
            Self::Gear(c) => c.solve_position(bodies, map, h, update_vel),
            Self::Spring(_) => 0.0,
        }
    }

    pub fn pre_step(&mut self, bodies: &[RigidBody], map: &HashMap<u64, usize>, h: f64) {
        match self {
            Self::Pin(c) => c.pre_step(bodies, map, h),
            Self::Rod(c) => c.pre_step(bodies, map, h),
            Self::Pulley(c) => c.pre_step(bodies, map, h),
            Self::Prismatic(c) => c.pre_step(bodies, map, h),
            Self::Weld(c) => c.pre_step(bodies, map, h),
            Self::Gear(c) => c.pre_step(bodies, map, h),
            Self::Spring(_) => {}
        }
    }

    /// Returns impulse change magnitude for convergence checking.
    pub fn solve_velocity(&mut self, bodies: &mut [RigidBody]) -> f64 {
        match self {
            Self::Pin(c) => c.solve_velocity(bodies),
            Self::Rod(c) => c.solve_velocity(bodies),
            Self::Pulley(c) => c.solve_velocity(bodies),
            Self::Prismatic(c) => c.solve_velocity(bodies),
            Self::Weld(c) => c.solve_velocity(bodies),
            Self::Gear(c) => c.solve_velocity(bodies),
            Self::Spring(_) => 0.0,
        }
    }

    pub fn take_snap_heat(&mut self) -> f64 {
        match self {
            Self::Rod(c) => {
                let h = c.snap_heat;
                c.snap_heat = 0.0;
                h
            }
            _ => 0.0,
        }
    }

    pub fn world_anchors(&self, bodies: &[RigidBody], map: &HashMap<u64, usize>) -> (Vec2, Vec2) {
        match self {
            Self::Pin(c) => (
                resolve_world_pt(bodies, map, c.body_a_id, c.local_a),
                resolve_world_pt(bodies, map, c.body_b_id, c.local_b),
            ),
            Self::Rod(c) => (
                resolve_world_pt(bodies, map, c.body_a_id, c.local_a),
                resolve_world_pt(bodies, map, c.body_b_id, c.local_b),
            ),
            Self::Spring(c) => (
                resolve_world_pt(bodies, map, c.body_a_id, c.local_a),
                resolve_world_pt(bodies, map, c.body_b_id, c.local_b),
            ),
            Self::Pulley(c) => (
                resolve_world_pt(bodies, map, c.body_a_id, c.local_a),
                resolve_world_pt(bodies, map, c.body_b_id, c.local_b),
            ),
            Self::Prismatic(c) => (
                resolve_world_pt(bodies, map, c.body_a_id, c.local_a),
                resolve_world_pt(bodies, map, c.body_b_id, c.local_b),
            ),
            Self::Weld(c) => (
                resolve_world_pt(bodies, map, c.body_a_id, c.local_a),
                resolve_world_pt(bodies, map, c.body_b_id, c.local_b),
            ),
            Self::Gear(c) => (
                resolve_world_pt(bodies, map, c.body_a_id, Vec2::ZERO),
                resolve_world_pt(bodies, map, c.body_b_id, Vec2::ZERO),
            ),
        }
    }
}

// =========================================================================
// 1. PinJoint (Revolute Hinge + Motor + Torsion Spring)
// =========================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PinJoint {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub body_a_id: Option<u64>,
    #[serde(default)]
    pub local_a: Vec2,
    #[serde(default)]
    pub body_b_id: Option<u64>,
    #[serde(default)]
    pub local_b: Vec2,
    #[serde(default)]
    pub collide_connected: bool,
    #[serde(default)]
    pub motor_enabled: bool,
    #[serde(default = "default_motor_speed")]
    pub motor_speed: f64,
    #[serde(default = "default_max_torque")]
    pub max_motor_torque: f64,
    #[serde(default)]
    pub torsion_stiffness: f64,
    #[serde(default)]
    pub torsion_damping: f64,
    #[serde(default)]
    pub rest_angle: Option<f64>,

    #[serde(skip)]
    pub reaction_force: f64,
    #[serde(skip)]
    pub frame_imp_x: f64,
    #[serde(skip)]
    pub frame_imp_y: f64,
    #[serde(skip)]
    pub r_a0: Vec2,
    #[serde(skip)]
    pub r_b0: Vec2,
    #[serde(skip)]
    pub has_shake: bool,
    #[serde(skip)]
    pub idx_a: Option<usize>,
    #[serde(skip)]
    pub idx_b: Option<usize>,
    #[serde(skip)]
    pub r_a: Vec2,
    #[serde(skip)]
    pub r_b: Vec2,
    #[serde(skip)]
    pub k11: f64,
    #[serde(skip)]
    pub k22: f64,
    #[serde(skip)]
    pub k12: f64,
    #[serde(skip)]
    pub h: f64,
    #[serde(skip)]
    pub imp_accum_x: f64,
    #[serde(skip)]
    pub imp_accum_y: f64,
}

impl Default for PinJoint {
    fn default() -> Self {
        Self {
            id: 0,
            name: "铰链".to_string(),
            body_a_id: None,
            local_a: Vec2::ZERO,
            body_b_id: None,
            local_b: Vec2::ZERO,
            collide_connected: false,
            motor_enabled: false,
            motor_speed: 2.5,
            max_motor_torque: 80.0,
            torsion_stiffness: 0.0,
            torsion_damping: 0.0,
            rest_angle: None,
            reaction_force: 0.0,
            frame_imp_x: 0.0,
            frame_imp_y: 0.0,
            r_a0: Vec2::ZERO,
            r_b0: Vec2::ZERO,
            has_shake: false,
            idx_a: None,
            idx_b: None,
            r_a: Vec2::ZERO,
            r_b: Vec2::ZERO,
            k11: 0.0,
            k22: 0.0,
            k12: 0.0,
            h: 1.0 / 14400.0,
            imp_accum_x: 0.0,
            imp_accum_y: 0.0,
        }
    }
}

impl PinJoint {
    fn ensure_rest_angle(&mut self, bodies: &[RigidBody], map: &HashMap<u64, usize>) {
        if self.rest_angle.is_some() {
            return;
        }
        let ang_a = self
            .body_a_id
            .and_then(|id| map.get(&id).copied())
            .map(|i| bodies[i].angle)
            .unwrap_or(0.0);
        let ang_b = self
            .body_b_id
            .and_then(|id| map.get(&id).copied())
            .map(|i| bodies[i].angle)
            .unwrap_or(0.0);
        self.rest_angle = Some(ang_b - ang_a);
    }

    pub fn apply_force(
        &mut self,
        bodies: &mut [RigidBody],
        map: &HashMap<u64, usize>,
        dt_kick: f64,
    ) -> f64 {
        if self.torsion_stiffness <= 0.0 && self.torsion_damping <= 0.0 {
            return 0.0;
        }
        self.ensure_rest_angle(bodies, map);
        let ia = self.body_a_id.and_then(|id| map.get(&id).copied());
        let ib = self.body_b_id.and_then(|id| map.get(&id).copied());
        if ia.is_none() && ib.is_none() {
            return 0.0;
        }
        let ang_a = ia.map(|i| bodies[i].angle).unwrap_or(0.0);
        let ang_b = ib.map(|i| bodies[i].angle).unwrap_or(0.0);
        let w_a = ia.map(|i| bodies[i].omega).unwrap_or(0.0);
        let w_b = ib.map(|i| bodies[i].omega).unwrap_or(0.0);
        let rel_ang = wrap_angle_diff(ang_b - ang_a - self.rest_angle.unwrap_or(0.0));
        let rel_w = w_b - w_a;
        let tau = -self.torsion_stiffness * rel_ang - self.torsion_damping * rel_w;
        if let Some(i) = ia {
            if bodies[i].inv_inertia > 0.0 {
                bodies[i].omega -= bodies[i].inv_inertia * tau * dt_kick;
            }
        }
        if let Some(i) = ib {
            if bodies[i].inv_inertia > 0.0 {
                bodies[i].omega += bodies[i].inv_inertia * tau * dt_kick;
            }
        }
        (self.torsion_damping * rel_w * rel_w * dt_kick).max(0.0)
    }

    pub fn potential_energy(&mut self, bodies: &[RigidBody], map: &HashMap<u64, usize>) -> f64 {
        if self.torsion_stiffness <= 0.0 {
            return 0.0;
        }
        self.ensure_rest_angle(bodies, map);
        let ang_a = self
            .body_a_id
            .and_then(|id| map.get(&id).copied())
            .map(|i| bodies[i].angle)
            .unwrap_or(0.0);
        let ang_b = self
            .body_b_id
            .and_then(|id| map.get(&id).copied())
            .map(|i| bodies[i].angle)
            .unwrap_or(0.0);
        let rel_ang = wrap_angle_diff(ang_b - ang_a - self.rest_angle.unwrap_or(0.0));
        0.5 * self.torsion_stiffness * rel_ang * rel_ang
    }

    pub fn capture_shake_basis(&mut self, bodies: &[RigidBody], map: &HashMap<u64, usize>) {
        self.ensure_rest_angle(bodies, map);
        self.r_a0 = match self.body_a_id.and_then(|id| map.get(&id).copied()) {
            Some(i) => {
                let p = bodies[i].local_to_world(self.local_a.x, self.local_a.y);
                Vec2::new(p.x - bodies[i].x, p.y - bodies[i].y)
            }
            None => Vec2::ZERO,
        };
        self.r_b0 = match self.body_b_id.and_then(|id| map.get(&id).copied()) {
            Some(i) => {
                let p = bodies[i].local_to_world(self.local_b.x, self.local_b.y);
                Vec2::new(p.x - bodies[i].x, p.y - bodies[i].y)
            }
            None => Vec2::ZERO,
        };
        self.has_shake = true;
    }

    pub fn solve_position(
        &mut self,
        bodies: &mut [RigidBody],
        map: &HashMap<u64, usize>,
        h: f64,
        update_vel: bool,
    ) -> f64 {
        let ia = self.body_a_id.and_then(|id| map.get(&id).copied());
        let ib = self.body_b_id.and_then(|id| map.get(&id).copied());
        if ia.is_none() && ib.is_none() {
            return 0.0;
        }
        let pa = match ia {
            Some(i) => bodies[i].local_to_world(self.local_a.x, self.local_a.y),
            None => self.local_a,
        };
        let pb = match ib {
            Some(i) => bodies[i].local_to_world(self.local_b.x, self.local_b.y),
            None => self.local_b,
        };
        let cx = pb.x - pa.x;
        let cy = pb.y - pa.y;
        let err = cx.hypot(cy);
        if err < 1e-13 {
            return err;
        }

        let (r_acx, r_acy, im_a, ii_a) = match ia {
            Some(i) => (
                pa.x - bodies[i].x,
                pa.y - bodies[i].y,
                bodies[i].inv_mass,
                bodies[i].inv_inertia,
            ),
            None => (0.0, 0.0, 0.0, 0.0),
        };
        let (r_bcx, r_bcy, im_b, ii_b) = match ib {
            Some(i) => (
                pb.x - bodies[i].x,
                pb.y - bodies[i].y,
                bodies[i].inv_mass,
                bodies[i].inv_inertia,
            ),
            None => (0.0, 0.0, 0.0, 0.0),
        };

        let (r_ax, r_ay, r_bx, r_by) = if self.has_shake {
            (self.r_a0.x, self.r_a0.y, self.r_b0.x, self.r_b0.y)
        } else {
            (r_acx, r_acy, r_bcx, r_bcy)
        };

        let k11 = im_a + im_b + ii_a * r_acy * r_ay + ii_b * r_bcy * r_by;
        let k22 = im_a + im_b + ii_a * r_acx * r_ax + ii_b * r_bcx * r_bx;
        let k12 = -ii_a * r_acx * r_ay - ii_b * r_bcx * r_by;
        let k21 = -ii_a * r_acy * r_ax - ii_b * r_bcy * r_bx;
        let det = k11 * k22 - k12 * k21;
        if det.abs() < 1e-16 {
            return err;
        }
        let inv_det = 1.0 / det;
        let lx = -(k22 * cx - k12 * cy) * inv_det;
        let ly = -(-k21 * cx + k11 * cy) * inv_det;

        if update_vel {
            self.frame_imp_x += lx / h;
            self.frame_imp_y += ly / h;
        }
        if let Some(i) = ia {
            if im_a + ii_a > 0.0 {
                let dx = -im_a * lx;
                let dy = -im_a * ly;
                let da = -ii_a * (r_ax * ly - r_ay * lx);
                bodies[i].x += dx;
                bodies[i].y += dy;
                bodies[i].angle += da;
                if update_vel {
                    bodies[i].vx += dx / h;
                    bodies[i].vy += dy / h;
                    bodies[i].omega += da / h;
                }
                bodies[i].update_world_transform();
            }
        }
        if let Some(i) = ib {
            if im_b + ii_b > 0.0 {
                let dx = im_b * lx;
                let dy = im_b * ly;
                let da = ii_b * (r_bx * ly - r_by * lx);
                bodies[i].x += dx;
                bodies[i].y += dy;
                bodies[i].angle += da;
                if update_vel {
                    bodies[i].vx += dx / h;
                    bodies[i].vy += dy / h;
                    bodies[i].omega += da / h;
                }
                bodies[i].update_world_transform();
            }
        }
        err
    }

    pub fn pre_step(&mut self, bodies: &[RigidBody], map: &HashMap<u64, usize>, h: f64) {
        self.idx_a = self.body_a_id.and_then(|id| map.get(&id).copied());
        self.idx_b = self.body_b_id.and_then(|id| map.get(&id).copied());
        self.h = h;
        self.imp_accum_x = 0.0;
        self.imp_accum_y = 0.0;
        if self.idx_a.is_none() && self.idx_b.is_none() {
            return;
        }

        let (im_a, ii_a) = match self.idx_a {
            Some(i) => {
                let p = bodies[i].local_to_world(self.local_a.x, self.local_a.y);
                self.r_a = Vec2::new(p.x - bodies[i].x, p.y - bodies[i].y);
                (bodies[i].inv_mass, bodies[i].inv_inertia)
            }
            None => {
                self.r_a = Vec2::ZERO;
                (0.0, 0.0)
            }
        };
        let (im_b, ii_b) = match self.idx_b {
            Some(i) => {
                let p = bodies[i].local_to_world(self.local_b.x, self.local_b.y);
                self.r_b = Vec2::new(p.x - bodies[i].x, p.y - bodies[i].y);
                (bodies[i].inv_mass, bodies[i].inv_inertia)
            }
            None => {
                self.r_b = Vec2::ZERO;
                (0.0, 0.0)
            }
        };

        self.k11 = im_a + im_b + ii_a * self.r_a.y * self.r_a.y + ii_b * self.r_b.y * self.r_b.y;
        self.k22 = im_a + im_b + ii_a * self.r_a.x * self.r_a.x + ii_b * self.r_b.x * self.r_b.x;
        self.k12 = -ii_a * self.r_a.x * self.r_a.y - ii_b * self.r_b.x * self.r_b.y;
    }

    pub fn solve_velocity(&mut self, bodies: &mut [RigidBody]) -> f64 {
        let (ia, ib) = (self.idx_a, self.idx_b);
        if ia.is_none() && ib.is_none() {
            return 0.0;
        }

        if self.motor_enabled {
            let ii_a = ia.map(|i| bodies[i].inv_inertia).unwrap_or(0.0);
            let ii_b = ib.map(|i| bodies[i].inv_inertia).unwrap_or(0.0);
            let inv_i = ii_a + ii_b;
            if inv_i > 1e-14 {
                let w_a = ia.map(|i| bodies[i].omega).unwrap_or(0.0);
                let w_b = ib.map(|i| bodies[i].omega).unwrap_or(0.0);
                let dw = w_b - w_a - self.motor_speed;
                let max_imp = self.max_motor_torque * self.h;
                let m_imp = clamp_f64(-dw / inv_i, -max_imp, max_imp);
                if let Some(i) = ia {
                    bodies[i].omega -= ii_a * m_imp;
                }
                if let Some(i) = ib {
                    bodies[i].omega += ii_b * m_imp;
                }
            }
        }

        let (vx_a, vy_a) = match ia {
            Some(i) => (
                bodies[i].vx - bodies[i].omega * self.r_a.y,
                bodies[i].vy + bodies[i].omega * self.r_a.x,
            ),
            None => (0.0, 0.0),
        };
        let (vx_b, vy_b) = match ib {
            Some(i) => (
                bodies[i].vx - bodies[i].omega * self.r_b.y,
                bodies[i].vy + bodies[i].omega * self.r_b.x,
            ),
            None => (0.0, 0.0),
        };

        let rhs_x = -(vx_b - vx_a);
        let rhs_y = -(vy_b - vy_a);
        let det = self.k11 * self.k22 - self.k12 * self.k12;
        if det.abs() < 1e-16 {
            return 0.0;
        }
        let inv_det = 1.0 / det;
        let jx = (self.k22 * rhs_x - self.k12 * rhs_y) * inv_det;
        let jy = (-self.k12 * rhs_x + self.k11 * rhs_y) * inv_det;

        self.imp_accum_x += jx;
        self.imp_accum_y += jy;
        self.frame_imp_x += jx;
        self.frame_imp_y += jy;
        self.reaction_force = self.imp_accum_x.hypot(self.imp_accum_y) / self.h;

        if let Some(i) = ia {
            let im = bodies[i].inv_mass;
            let ii = bodies[i].inv_inertia;
            bodies[i].vx -= im * jx;
            bodies[i].vy -= im * jy;
            bodies[i].omega -= ii * (self.r_a.x * jy - self.r_a.y * jx);
        }
        if let Some(i) = ib {
            let im = bodies[i].inv_mass;
            let ii = bodies[i].inv_inertia;
            bodies[i].vx += im * jx;
            bodies[i].vy += im * jy;
            bodies[i].omega += ii * (self.r_b.x * jy - self.r_b.y * jx);
        }
        jx.hypot(jy)
    }
}

// =========================================================================
// 2. DistanceJoint (Rigid Rod / Unilateral Rope)
// =========================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DistanceJoint {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub body_a_id: Option<u64>,
    #[serde(default)]
    pub local_a: Vec2,
    #[serde(default)]
    pub body_b_id: Option<u64>,
    #[serde(default)]
    pub local_b: Vec2,
    #[serde(default = "default_length")]
    pub length: f64,
    #[serde(default)]
    pub rope_only: bool,
    #[serde(default = "default_true")]
    pub collide_connected: bool,

    #[serde(skip)]
    pub tension_force: f64,
    #[serde(skip)]
    pub snap_heat: f64,
    #[serde(skip)]
    pub frame_imp: f64,
    #[serde(skip)]
    pub u0: Vec2,
    #[serde(skip)]
    pub r_a0: Vec2,
    #[serde(skip)]
    pub r_b0: Vec2,
    #[serde(skip)]
    pub has_shake: bool,
    #[serde(skip)]
    pub was_slack: bool,
    #[serde(skip)]
    pub idx_a: Option<usize>,
    #[serde(skip)]
    pub idx_b: Option<usize>,
    #[serde(skip)]
    pub h: f64,
    #[serde(skip)]
    pub imp_accum: f64,
    #[serde(skip)]
    pub r_a: Vec2,
    #[serde(skip)]
    pub r_b: Vec2,
    #[serde(skip)]
    pub u: Vec2,
    #[serde(skip)]
    pub eff_mass: f64,
    #[serde(skip)]
    pub slack: bool,
}

impl Default for DistanceJoint {
    fn default() -> Self {
        Self {
            id: 0,
            name: "刚杆".to_string(),
            body_a_id: None,
            local_a: Vec2::ZERO,
            body_b_id: None,
            local_b: Vec2::ZERO,
            length: 2.0,
            rope_only: false,
            collide_connected: true,
            tension_force: 0.0,
            snap_heat: 0.0,
            frame_imp: 0.0,
            u0: Vec2::new(1.0, 0.0),
            r_a0: Vec2::ZERO,
            r_b0: Vec2::ZERO,
            has_shake: false,
            was_slack: false,
            idx_a: None,
            idx_b: None,
            h: 1.0 / 14400.0,
            imp_accum: 0.0,
            r_a: Vec2::ZERO,
            r_b: Vec2::ZERO,
            u: Vec2::new(1.0, 0.0),
            eff_mass: 0.0,
            slack: false,
        }
    }
}

impl DistanceJoint {
    pub fn capture_shake_basis(&mut self, bodies: &[RigidBody], map: &HashMap<u64, usize>) {
        let ia = self.body_a_id.and_then(|id| map.get(&id).copied());
        let ib = self.body_b_id.and_then(|id| map.get(&id).copied());
        let pa = match ia {
            Some(i) => bodies[i].local_to_world(self.local_a.x, self.local_a.y),
            None => self.local_a,
        };
        let pb = match ib {
            Some(i) => bodies[i].local_to_world(self.local_b.x, self.local_b.y),
            None => self.local_b,
        };
        let dx = pb.x - pa.x;
        let dy = pb.y - pa.y;
        let dist = dx.hypot(dy);
        self.u0 = if dist > 1e-10 {
            Vec2::new(dx / dist, dy / dist)
        } else {
            Vec2::new(1.0, 0.0)
        };
        self.r_a0 = match ia {
            Some(i) => Vec2::new(pa.x - bodies[i].x, pa.y - bodies[i].y),
            None => Vec2::ZERO,
        };
        self.r_b0 = match ib {
            Some(i) => Vec2::new(pb.x - bodies[i].x, pb.y - bodies[i].y),
            None => Vec2::ZERO,
        };
        self.was_slack = self.rope_only && dist < self.length - 1e-4;
        self.snap_heat = 0.0;
        self.has_shake = true;
    }

    pub fn solve_position(
        &mut self,
        bodies: &mut [RigidBody],
        map: &HashMap<u64, usize>,
        h: f64,
        update_vel: bool,
    ) -> f64 {
        let ia = self.body_a_id.and_then(|id| map.get(&id).copied());
        let ib = self.body_b_id.and_then(|id| map.get(&id).copied());
        if ia.is_none() && ib.is_none() {
            return 0.0;
        }
        let pa = match ia {
            Some(i) => bodies[i].local_to_world(self.local_a.x, self.local_a.y),
            None => self.local_a,
        };
        let pb = match ib {
            Some(i) => bodies[i].local_to_world(self.local_b.x, self.local_b.y),
            None => self.local_b,
        };
        let dx = pb.x - pa.x;
        let dy = pb.y - pa.y;
        let dist = dx.hypot(dy);
        if dist < 1e-10 {
            return 0.0;
        }
        let c_err = dist - self.length;
        if self.rope_only && c_err <= 0.0 {
            return 0.0;
        }
        if c_err.abs() < 1e-13 {
            return c_err.abs();
        }

        let ucx = dx / dist;
        let ucy = dy / dist;
        let (r_acx, r_acy, im_a, ii_a) = match ia {
            Some(i) => (
                pa.x - bodies[i].x,
                pa.y - bodies[i].y,
                bodies[i].inv_mass,
                bodies[i].inv_inertia,
            ),
            None => (0.0, 0.0, 0.0, 0.0),
        };
        let (r_bcx, r_bcy, im_b, ii_b) = match ib {
            Some(i) => (
                pb.x - bodies[i].x,
                pb.y - bodies[i].y,
                bodies[i].inv_mass,
                bodies[i].inv_inertia,
            ),
            None => (0.0, 0.0, 0.0, 0.0),
        };

        let (ux, uy, r_ax, r_ay, r_bx, r_by) = if self.has_shake {
            (
                self.u0.x,
                self.u0.y,
                self.r_a0.x,
                self.r_a0.y,
                self.r_b0.x,
                self.r_b0.y,
            )
        } else {
            (ucx, ucy, r_acx, r_acy, r_bcx, r_bcy)
        };

        let cr_a = r_ax * uy - r_ay * ux;
        let cr_b = r_bx * uy - r_by * ux;
        let cr_ac = r_acx * ucy - r_acy * ucx;
        let cr_bc = r_bcx * ucy - r_bcy * ucx;
        let dot_u = ucx * ux + ucy * uy;
        let inv_mass = (im_a + im_b) * dot_u + ii_a * cr_ac * cr_a + ii_b * cr_bc * cr_b;
        if inv_mass.abs() < 1e-14 {
            return c_err.abs();
        }

        let lam = -c_err / inv_mass;
        let px = lam * ux;
        let py = lam * uy;
        let do_vel = update_vel && !self.was_slack;
        if do_vel {
            self.frame_imp -= lam / h;
        }

        if let Some(i) = ia {
            if im_a + ii_a > 0.0 {
                let qx = -im_a * px;
                let qy = -im_a * py;
                let qa = -ii_a * (r_ax * py - r_ay * px);
                bodies[i].x += qx;
                bodies[i].y += qy;
                bodies[i].angle += qa;
                if do_vel {
                    bodies[i].vx += qx / h;
                    bodies[i].vy += qy / h;
                    bodies[i].omega += qa / h;
                }
                bodies[i].update_world_transform();
            }
        }
        if let Some(i) = ib {
            if im_b + ii_b > 0.0 {
                let qx = im_b * px;
                let qy = im_b * py;
                let qa = ii_b * (r_bx * py - r_by * px);
                bodies[i].x += qx;
                bodies[i].y += qy;
                bodies[i].angle += qa;
                if do_vel {
                    bodies[i].vx += qx / h;
                    bodies[i].vy += qy / h;
                    bodies[i].omega += qa / h;
                }
                bodies[i].update_world_transform();
            }
        }
        c_err.abs()
    }

    pub fn pre_step(&mut self, bodies: &[RigidBody], map: &HashMap<u64, usize>, h: f64) {
        self.idx_a = self.body_a_id.and_then(|id| map.get(&id).copied());
        self.idx_b = self.body_b_id.and_then(|id| map.get(&id).copied());
        self.h = h;
        self.imp_accum = 0.0;

        let pa = match self.idx_a {
            Some(i) => bodies[i].local_to_world(self.local_a.x, self.local_a.y),
            None => self.local_a,
        };
        let pb = match self.idx_b {
            Some(i) => bodies[i].local_to_world(self.local_b.x, self.local_b.y),
            None => self.local_b,
        };
        let (im_a, ii_a) = match self.idx_a {
            Some(i) => {
                self.r_a = Vec2::new(pa.x - bodies[i].x, pa.y - bodies[i].y);
                (bodies[i].inv_mass, bodies[i].inv_inertia)
            }
            None => {
                self.r_a = Vec2::ZERO;
                (0.0, 0.0)
            }
        };
        let (im_b, ii_b) = match self.idx_b {
            Some(i) => {
                self.r_b = Vec2::new(pb.x - bodies[i].x, pb.y - bodies[i].y);
                (bodies[i].inv_mass, bodies[i].inv_inertia)
            }
            None => {
                self.r_b = Vec2::ZERO;
                (0.0, 0.0)
            }
        };

        let dx = pb.x - pa.x;
        let dy = pb.y - pa.y;
        let dist = dx.hypot(dy);
        self.u = if dist > 1e-10 {
            Vec2::new(dx / dist, dy / dist)
        } else {
            Vec2::new(1.0, 0.0)
        };

        let cr_a = self.r_a.x * self.u.y - self.r_a.y * self.u.x;
        let cr_b = self.r_b.x * self.u.y - self.r_b.y * self.u.x;
        let inv_mass = im_a + im_b + ii_a * cr_a * cr_a + ii_b * cr_b * cr_b;
        self.eff_mass = if inv_mass > 1e-14 {
            1.0 / inv_mass
        } else {
            0.0
        };
        self.slack = self.rope_only && (dist - self.length) < -1e-6;
        if self.slack {
            self.tension_force = 0.0;
        }
    }

    pub fn solve_velocity(&mut self, bodies: &mut [RigidBody]) -> f64 {
        if self.slack || self.eff_mass == 0.0 {
            return 0.0;
        }
        let (ia, ib) = (self.idx_a, self.idx_b);
        let (vx_a, vy_a) = match ia {
            Some(i) => (
                bodies[i].vx - bodies[i].omega * self.r_a.y,
                bodies[i].vy + bodies[i].omega * self.r_a.x,
            ),
            None => (0.0, 0.0),
        };
        let (vx_b, vy_b) = match ib {
            Some(i) => (
                bodies[i].vx - bodies[i].omega * self.r_b.y,
                bodies[i].vy + bodies[i].omega * self.r_b.x,
            ),
            None => (0.0, 0.0),
        };

        let v_rel = (vx_b - vx_a) * self.u.x + (vy_b - vy_a) * self.u.y;
        let mut lam = -v_rel * self.eff_mass;
        if self.rope_only {
            let nxt = (self.imp_accum + lam).min(0.0);
            lam = nxt - self.imp_accum;
            self.imp_accum = nxt;
        } else {
            self.imp_accum += lam;
        }

        self.tension_force = -self.imp_accum / self.h;
        self.frame_imp -= lam;

        let px = lam * self.u.x;
        let py = lam * self.u.y;
        let track_snap = self.was_slack && lam != 0.0;
        let ke0 = if track_snap {
            ia.map(|i| bodies[i].kinetic_energy()).unwrap_or(0.0)
                + ib.map(|i| bodies[i].kinetic_energy()).unwrap_or(0.0)
        } else {
            0.0
        };

        if let Some(i) = ia {
            let im = bodies[i].inv_mass;
            let ii = bodies[i].inv_inertia;
            bodies[i].vx -= im * px;
            bodies[i].vy -= im * py;
            bodies[i].omega -= ii * (self.r_a.x * py - self.r_a.y * px);
        }
        if let Some(i) = ib {
            let im = bodies[i].inv_mass;
            let ii = bodies[i].inv_inertia;
            bodies[i].vx += im * px;
            bodies[i].vy += im * py;
            bodies[i].omega += ii * (self.r_b.x * py - self.r_b.y * px);
        }

        if track_snap {
            let ke1 = ia.map(|i| bodies[i].kinetic_energy()).unwrap_or(0.0)
                + ib.map(|i| bodies[i].kinetic_energy()).unwrap_or(0.0);
            if ke0 > ke1 {
                self.snap_heat += ke0 - ke1;
            }
        }
        lam.abs()
    }
}

// =========================================================================
// 3. SpringJoint (Hookean Spring + Optional Viscous Damper)
// =========================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpringJoint {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub body_a_id: Option<u64>,
    #[serde(default)]
    pub local_a: Vec2,
    #[serde(default)]
    pub body_b_id: Option<u64>,
    #[serde(default)]
    pub local_b: Vec2,
    #[serde(default = "default_length")]
    pub rest_length: f64,
    #[serde(default = "default_stiffness")]
    pub stiffness: f64,
    #[serde(default)]
    pub damping: f64,
    #[serde(default = "default_true")]
    pub collide_connected: bool,

    #[serde(skip)]
    pub current_length: f64,
    #[serde(skip)]
    pub spring_force: f64,
}

impl Default for SpringJoint {
    fn default() -> Self {
        Self {
            id: 0,
            name: "弹簧".to_string(),
            body_a_id: None,
            local_a: Vec2::ZERO,
            body_b_id: None,
            local_b: Vec2::ZERO,
            rest_length: 2.0,
            stiffness: 60.0,
            damping: 0.0,
            collide_connected: true,
            current_length: 2.0,
            spring_force: 0.0,
        }
    }
}

impl SpringJoint {
    pub fn apply_force(
        &mut self,
        bodies: &mut [RigidBody],
        map: &HashMap<u64, usize>,
        h: f64,
    ) -> f64 {
        let ia = self.body_a_id.and_then(|id| map.get(&id).copied());
        let ib = self.body_b_id.and_then(|id| map.get(&id).copied());
        if ia.is_none() && ib.is_none() {
            return 0.0;
        }
        let pa = match ia {
            Some(i) => bodies[i].local_to_world(self.local_a.x, self.local_a.y),
            None => self.local_a,
        };
        let pb = match ib {
            Some(i) => bodies[i].local_to_world(self.local_b.x, self.local_b.y),
            None => self.local_b,
        };
        let dx = pb.x - pa.x;
        let dy = pb.y - pa.y;
        let dist = dx.hypot(dy);
        self.current_length = dist;
        if dist < 1e-10 {
            return 0.0;
        }
        let ux = dx / dist;
        let uy = dy / dist;

        let (r_ax, r_ay, vx_a, vy_a) = match ia {
            Some(i) => {
                let rx = pa.x - bodies[i].x;
                let ry = pa.y - bodies[i].y;
                (
                    rx,
                    ry,
                    bodies[i].vx - bodies[i].omega * ry,
                    bodies[i].vy + bodies[i].omega * rx,
                )
            }
            None => (0.0, 0.0, 0.0, 0.0),
        };
        let (r_bx, r_by, vx_b, vy_b) = match ib {
            Some(i) => {
                let rx = pb.x - bodies[i].x;
                let ry = pb.y - bodies[i].y;
                (
                    rx,
                    ry,
                    bodies[i].vx - bodies[i].omega * ry,
                    bodies[i].vy + bodies[i].omega * rx,
                )
            }
            None => (0.0, 0.0, 0.0, 0.0),
        };

        let v_rel = (vx_b - vx_a) * ux + (vy_b - vy_a) * uy;
        let f_total = self.stiffness * (dist - self.rest_length) + self.damping * v_rel;
        self.spring_force = f_total;
        let fx = f_total * ux;
        let fy = f_total * uy;

        if let Some(i) = ia {
            if bodies[i].inv_mass > 0.0 {
                let im = bodies[i].inv_mass;
                let ii = bodies[i].inv_inertia;
                bodies[i].vx += im * fx * h;
                bodies[i].vy += im * fy * h;
                bodies[i].omega += ii * (r_ax * fy - r_ay * fx) * h;
            }
        }
        if let Some(i) = ib {
            if bodies[i].inv_mass > 0.0 {
                let im = bodies[i].inv_mass;
                let ii = bodies[i].inv_inertia;
                bodies[i].vx -= im * fx * h;
                bodies[i].vy -= im * fy * h;
                bodies[i].omega -= ii * (r_bx * fy - r_by * fx) * h;
            }
        }
        (self.damping * v_rel * v_rel * h).max(0.0)
    }

    pub fn potential_energy(&self, bodies: &[RigidBody], map: &HashMap<u64, usize>) -> f64 {
        let pa = resolve_world_pt(bodies, map, self.body_a_id, self.local_a);
        let pb = resolve_world_pt(bodies, map, self.body_b_id, self.local_b);
        let stretch = (pb.x - pa.x).hypot(pb.y - pa.y) - self.rest_length;
        0.5 * self.stiffness * stretch * stretch
    }
}

// =========================================================================
// 4. PulleyJoint (Atwood Machine & Compound Pulleys)
// =========================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PulleyJoint {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub body_a_id: Option<u64>,
    #[serde(default)]
    pub local_a: Vec2,
    #[serde(default = "default_pulley_a")]
    pub pulley_a: Vec2,
    #[serde(default)]
    pub body_b_id: Option<u64>,
    #[serde(default)]
    pub local_b: Vec2,
    #[serde(default = "default_pulley_b")]
    pub pulley_b: Vec2,
    #[serde(default = "default_one")]
    pub ratio: f64,
    #[serde(default = "default_total_len")]
    pub total_length: f64,
    #[serde(default = "default_true")]
    pub collide_connected: bool,

    #[serde(skip)]
    pub tension: f64,
    #[serde(skip)]
    pub frame_imp: f64,
    #[serde(skip)]
    pub idx_a: Option<usize>,
    #[serde(skip)]
    pub idx_b: Option<usize>,
    #[serde(skip)]
    pub h: f64,
    #[serde(skip)]
    pub imp_accum: f64,
    #[serde(skip)]
    pub r_a: Vec2,
    #[serde(skip)]
    pub r_b: Vec2,
    #[serde(skip)]
    pub u_a: Vec2,
    #[serde(skip)]
    pub u_b: Vec2,
    #[serde(skip)]
    pub eff_mass: f64,
    #[serde(skip)]
    pub slack: bool,
}

impl Default for PulleyJoint {
    fn default() -> Self {
        Self {
            id: 0,
            name: "滑轮组".to_string(),
            body_a_id: None,
            local_a: Vec2::ZERO,
            pulley_a: Vec2::new(-1.0, 4.0),
            body_b_id: None,
            local_b: Vec2::ZERO,
            pulley_b: Vec2::new(1.0, 4.0),
            ratio: 1.0,
            total_length: 6.0,
            collide_connected: true,
            tension: 0.0,
            frame_imp: 0.0,
            idx_a: None,
            idx_b: None,
            h: 1.0 / 14400.0,
            imp_accum: 0.0,
            r_a: Vec2::ZERO,
            r_b: Vec2::ZERO,
            u_a: Vec2::new(0.0, -1.0),
            u_b: Vec2::new(0.0, -1.0),
            eff_mass: 0.0,
            slack: false,
        }
    }
}

impl PulleyJoint {
    pub fn solve_position(
        &mut self,
        bodies: &mut [RigidBody],
        map: &HashMap<u64, usize>,
        h: f64,
        update_vel: bool,
    ) -> f64 {
        let (Some(ia), Some(ib)) = (
            self.body_a_id.and_then(|id| map.get(&id).copied()),
            self.body_b_id.and_then(|id| map.get(&id).copied()),
        ) else {
            return 0.0;
        };
        let pa = bodies[ia].local_to_world(self.local_a.x, self.local_a.y);
        let pb = bodies[ib].local_to_world(self.local_b.x, self.local_b.y);
        let dax = pa.x - self.pulley_a.x;
        let day = pa.y - self.pulley_a.y;
        let len_a = dax.hypot(day);
        let dbx = pb.x - self.pulley_b.x;
        let dby = pb.y - self.pulley_b.y;
        let len_b = dbx.hypot(dby);
        let c_err = len_a + self.ratio * len_b - self.total_length;
        if c_err <= 1e-13 {
            return 0.0;
        }
        let (uax, uay) = if len_a > 1e-8 {
            (dax / len_a, day / len_a)
        } else {
            (0.0, -1.0)
        };
        let (ubx, uby) = if len_b > 1e-8 {
            (dbx / len_b, dby / len_b)
        } else {
            (0.0, -1.0)
        };
        let rax = pa.x - bodies[ia].x;
        let ray = pa.y - bodies[ia].y;
        let rbx = pb.x - bodies[ib].x;
        let rby = pb.y - bodies[ib].y;
        let cr_a = rax * uay - ray * uax;
        let cr_b = rbx * uby - rby * ubx;
        let inv_mass = bodies[ia].inv_mass
            + bodies[ia].inv_inertia * cr_a * cr_a
            + self.ratio * self.ratio * (bodies[ib].inv_mass + bodies[ib].inv_inertia * cr_b * cr_b);
        if inv_mass < 1e-14 {
            return c_err;
        }
        let lam = c_err / inv_mass;
        if update_vel {
            self.frame_imp += lam / h;
        }
        let q_ax = -bodies[ia].inv_mass * lam * uax;
        let q_ay = -bodies[ia].inv_mass * lam * uay;
        let q_aa = -bodies[ia].inv_inertia * lam * cr_a;
        let q_bx = -bodies[ib].inv_mass * self.ratio * lam * ubx;
        let q_by = -bodies[ib].inv_mass * self.ratio * lam * uby;
        let q_ba = -bodies[ib].inv_inertia * self.ratio * lam * cr_b;

        bodies[ia].x += q_ax;
        bodies[ia].y += q_ay;
        bodies[ia].angle += q_aa;
        bodies[ib].x += q_bx;
        bodies[ib].y += q_by;
        bodies[ib].angle += q_ba;
        if update_vel {
            bodies[ia].vx += q_ax / h;
            bodies[ia].vy += q_ay / h;
            bodies[ia].omega += q_aa / h;
            bodies[ib].vx += q_bx / h;
            bodies[ib].vy += q_by / h;
            bodies[ib].omega += q_ba / h;
        }
        bodies[ia].update_world_transform();
        bodies[ib].update_world_transform();
        c_err
    }

    pub fn pre_step(&mut self, bodies: &[RigidBody], map: &HashMap<u64, usize>, h: f64) {
        self.idx_a = self.body_a_id.and_then(|id| map.get(&id).copied());
        self.idx_b = self.body_b_id.and_then(|id| map.get(&id).copied());
        self.h = h;
        self.imp_accum = 0.0;
        let (Some(ia), Some(ib)) = (self.idx_a, self.idx_b) else {
            self.eff_mass = 0.0;
            return;
        };
        let pa = bodies[ia].local_to_world(self.local_a.x, self.local_a.y);
        let pb = bodies[ib].local_to_world(self.local_b.x, self.local_b.y);
        self.r_a = Vec2::new(pa.x - bodies[ia].x, pa.y - bodies[ia].y);
        self.r_b = Vec2::new(pb.x - bodies[ib].x, pb.y - bodies[ib].y);
        let dax = pa.x - self.pulley_a.x;
        let day = pa.y - self.pulley_a.y;
        let len_a = dax.hypot(day);
        self.u_a = if len_a > 1e-8 {
            Vec2::new(dax / len_a, day / len_a)
        } else {
            Vec2::new(0.0, -1.0)
        };
        let dbx = pb.x - self.pulley_b.x;
        let dby = pb.y - self.pulley_b.y;
        let len_b = dbx.hypot(dby);
        self.u_b = if len_b > 1e-8 {
            Vec2::new(dbx / len_b, dby / len_b)
        } else {
            Vec2::new(0.0, -1.0)
        };
        let cr_a = self.r_a.x * self.u_a.y - self.r_a.y * self.u_a.x;
        let cr_b = self.r_b.x * self.u_b.y - self.r_b.y * self.u_b.x;
        let m_a = bodies[ia].inv_mass + bodies[ia].inv_inertia * cr_a * cr_a;
        let m_b = bodies[ib].inv_mass + bodies[ib].inv_inertia * cr_b * cr_b;
        let inv_mass = m_a + self.ratio * self.ratio * m_b;
        self.eff_mass = if inv_mass > 1e-14 { 1.0 / inv_mass } else { 0.0 };
        self.slack = (len_a + self.ratio * len_b - self.total_length) < -1e-6;
        if self.slack {
            self.tension = 0.0;
        }
    }

    pub fn solve_velocity(&mut self, bodies: &mut [RigidBody]) -> f64 {
        let (Some(ia), Some(ib)) = (self.idx_a, self.idx_b) else {
            return 0.0;
        };
        if self.slack || self.eff_mass == 0.0 {
            return 0.0;
        }
        let vx_a = bodies[ia].vx - bodies[ia].omega * self.r_a.y;
        let vy_a = bodies[ia].vy + bodies[ia].omega * self.r_a.x;
        let vx_b = bodies[ib].vx - bodies[ib].omega * self.r_b.y;
        let vy_b = bodies[ib].vy + bodies[ib].omega * self.r_b.x;
        let c_dot = vx_a * self.u_a.x
            + vy_a * self.u_a.y
            + self.ratio * (vx_b * self.u_b.x + vy_b * self.u_b.y);
        let lam_raw = c_dot * self.eff_mass;
        let new_acc = (self.imp_accum + lam_raw).max(0.0);
        let lam = new_acc - self.imp_accum;
        self.imp_accum = new_acc;
        self.tension = self.imp_accum / self.h;
        self.frame_imp += lam;

        let p_ax = -lam * self.u_a.x;
        let p_ay = -lam * self.u_a.y;
        let p_bx = -self.ratio * lam * self.u_b.x;
        let p_by = -self.ratio * lam * self.u_b.y;

        let im_a = bodies[ia].inv_mass;
        let ii_a = bodies[ia].inv_inertia;
        bodies[ia].vx += im_a * p_ax;
        bodies[ia].vy += im_a * p_ay;
        bodies[ia].omega += ii_a * (self.r_a.x * p_ay - self.r_a.y * p_ax);

        let im_b = bodies[ib].inv_mass;
        let ii_b = bodies[ib].inv_inertia;
        bodies[ib].vx += im_b * p_bx;
        bodies[ib].vy += im_b * p_by;
        bodies[ib].omega += ii_b * (self.r_b.x * p_by - self.r_b.y * p_bx);
        lam.abs()
    }
}

// =========================================================================
// 5. PrismaticJoint (Linear Slider / Guide Rail)
// =========================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrismaticJoint {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub body_a_id: Option<u64>,
    #[serde(default)]
    pub local_a: Vec2,
    #[serde(default = "default_axis_x")]
    pub local_axis_a: Vec2,
    #[serde(default)]
    pub body_b_id: Option<u64>,
    #[serde(default)]
    pub local_b: Vec2,
    #[serde(default = "default_true")]
    pub lock_rotation: bool,
    #[serde(default)]
    pub ref_angle: Option<f64>,
    #[serde(default = "default_guide_len")]
    pub guide_length: f64,
    #[serde(default)]
    pub collide_connected: bool,
    #[serde(default)]
    pub motor_enabled: bool,
    #[serde(default = "default_prism_motor_speed")]
    pub motor_speed: f64,
    #[serde(default = "default_prism_max_force")]
    pub max_motor_force: f64,

    #[serde(skip)]
    pub normal_force: f64,
    #[serde(skip)]
    pub frame_imp: f64,
    #[serde(skip)]
    pub idx_a: Option<usize>,
    #[serde(skip)]
    pub idx_b: Option<usize>,
    #[serde(skip)]
    pub h: f64,
    #[serde(skip)]
    pub imp_accum: f64,
    #[serde(skip)]
    pub axis_w: Vec2,
    #[serde(skip)]
    pub perp: Vec2,
    #[serde(skip)]
    pub r_a: Vec2,
    #[serde(skip)]
    pub r_b: Vec2,
    #[serde(skip)]
    pub s_a: f64,
    #[serde(skip)]
    pub s_b: f64,
    #[serde(skip)]
    pub eff_mass_perp: f64,
    #[serde(skip)]
    pub ax_a: f64,
    #[serde(skip)]
    pub ax_b: f64,
    #[serde(skip)]
    pub eff_mass_axis: f64,
    #[serde(skip)]
    pub eff_inertia: f64,
}

impl Default for PrismaticJoint {
    fn default() -> Self {
        Self {
            id: 0,
            name: "导轨副".to_string(),
            body_a_id: None,
            local_a: Vec2::ZERO,
            local_axis_a: Vec2::new(1.0, 0.0),
            body_b_id: None,
            local_b: Vec2::ZERO,
            lock_rotation: true,
            ref_angle: None,
            guide_length: 6.0,
            collide_connected: false,
            motor_enabled: false,
            motor_speed: 2.0,
            max_motor_force: 100.0,
            normal_force: 0.0,
            frame_imp: 0.0,
            idx_a: None,
            idx_b: None,
            h: 1.0 / 14400.0,
            imp_accum: 0.0,
            axis_w: Vec2::new(1.0, 0.0),
            perp: Vec2::new(0.0, 1.0),
            r_a: Vec2::ZERO,
            r_b: Vec2::ZERO,
            s_a: 0.0,
            s_b: 0.0,
            eff_mass_perp: 0.0,
            ax_a: 0.0,
            ax_b: 0.0,
            eff_mass_axis: 0.0,
            eff_inertia: 0.0,
        }
    }
}

impl PrismaticJoint {
    fn ensure_ref_angle(&mut self, bodies: &[RigidBody], map: &HashMap<u64, usize>) {
        self.local_axis_a = self.local_axis_a.normalized();
        if self.ref_angle.is_some() {
            return;
        }
        let ang_a = self
            .body_a_id
            .and_then(|id| map.get(&id).copied())
            .map(|i| bodies[i].angle)
            .unwrap_or(0.0);
        let ang_b = self
            .body_b_id
            .and_then(|id| map.get(&id).copied())
            .map(|i| bodies[i].angle)
            .unwrap_or(0.0);
        self.ref_angle = Some(ang_b - ang_a);
    }

    pub fn solve_position(
        &mut self,
        bodies: &mut [RigidBody],
        map: &HashMap<u64, usize>,
        h: f64,
        update_vel: bool,
    ) -> f64 {
        self.ensure_ref_angle(bodies, map);
        let ia = self.body_a_id.and_then(|id| map.get(&id).copied());
        let ib = self.body_b_id.and_then(|id| map.get(&id).copied());
        if ia.is_none() && ib.is_none() {
            return 0.0;
        }

        let mut max_err = 0.0_f64;

        if self.lock_rotation {
            let ii_a = ia.map(|i| bodies[i].inv_inertia).unwrap_or(0.0);
            let ii_b = ib.map(|i| bodies[i].inv_inertia).unwrap_or(0.0);
            let inv_i = ii_a + ii_b;
            if inv_i > 1e-14 {
                let ang_a = ia.map(|i| bodies[i].angle).unwrap_or(0.0);
                let ang_b = ib.map(|i| bodies[i].angle).unwrap_or(0.0);
                let c_ang = wrap_angle_diff(ang_b - ang_a - self.ref_angle.unwrap_or(0.0));
                max_err = max_err.max(c_ang.abs());
                if c_ang.abs() > 1e-13 {
                    let imp_ang = -c_ang / inv_i;
                    if let Some(i) = ia {
                        bodies[i].angle -= ii_a * imp_ang;
                        if update_vel {
                            bodies[i].omega -= (ii_a * imp_ang) / h;
                        }
                        bodies[i].update_world_transform();
                    }
                    if let Some(i) = ib {
                        bodies[i].angle += ii_b * imp_ang;
                        if update_vel {
                            bodies[i].omega += (ii_b * imp_ang) / h;
                        }
                        bodies[i].update_world_transform();
                    }
                }
            }
        }

        let pa = match ia {
            Some(i) => bodies[i].local_to_world(self.local_a.x, self.local_a.y),
            None => self.local_a,
        };
        let pb = match ib {
            Some(i) => bodies[i].local_to_world(self.local_b.x, self.local_b.y),
            None => self.local_b,
        };
        let aw = match ia {
            Some(i) => self.local_axis_a.rotated(bodies[i].angle),
            None => self.local_axis_a,
        };
        let perp = Vec2::new(-aw.y, aw.x);
        let dx = pb.x - pa.x;
        let dy = pb.y - pa.y;
        let c_err = dx * perp.x + dy * perp.y;
        max_err = max_err.max(c_err.abs());
        if c_err.abs() < 1e-13 {
            return max_err;
        }

        let (rax, ray, im_a, ii_a) = match ia {
            Some(i) => (
                pa.x + dx - bodies[i].x,
                pa.y + dy - bodies[i].y,
                bodies[i].inv_mass,
                bodies[i].inv_inertia,
            ),
            None => (0.0, 0.0, 0.0, 0.0),
        };
        let (rbx, rby, im_b, ii_b) = match ib {
            Some(i) => (
                pb.x - bodies[i].x,
                pb.y - bodies[i].y,
                bodies[i].inv_mass,
                bodies[i].inv_inertia,
            ),
            None => (0.0, 0.0, 0.0, 0.0),
        };

        let s_a = rax * perp.y - ray * perp.x;
        let s_b = rbx * perp.y - rby * perp.x;
        let k = im_a + im_b + ii_a * s_a * s_a + ii_b * s_b * s_b;
        if k < 1e-14 {
            return max_err;
        }
        let lam = -c_err / k;
        if update_vel {
            self.frame_imp += lam / h;
        }
        let px = lam * perp.x;
        let py = lam * perp.y;

        if let Some(i) = ia {
            if im_a + ii_a > 0.0 {
                let qx = -im_a * px;
                let qy = -im_a * py;
                let qa = -ii_a * s_a * lam;
                bodies[i].x += qx;
                bodies[i].y += qy;
                bodies[i].angle += qa;
                if update_vel {
                    bodies[i].vx += qx / h;
                    bodies[i].vy += qy / h;
                    bodies[i].omega += qa / h;
                }
                bodies[i].update_world_transform();
            }
        }
        if let Some(i) = ib {
            if im_b + ii_b > 0.0 {
                let qx = im_b * px;
                let qy = im_b * py;
                let qa = ii_b * s_b * lam;
                bodies[i].x += qx;
                bodies[i].y += qy;
                bodies[i].angle += qa;
                if update_vel {
                    bodies[i].vx += qx / h;
                    bodies[i].vy += qy / h;
                    bodies[i].omega += qa / h;
                }
                bodies[i].update_world_transform();
            }
        }
        max_err
    }

    pub fn pre_step(&mut self, bodies: &[RigidBody], map: &HashMap<u64, usize>, h: f64) {
        self.ensure_ref_angle(bodies, map);
        self.idx_a = self.body_a_id.and_then(|id| map.get(&id).copied());
        self.idx_b = self.body_b_id.and_then(|id| map.get(&id).copied());
        self.h = h;
        self.imp_accum = 0.0;

        let pb = match self.idx_b {
            Some(i) => bodies[i].local_to_world(self.local_b.x, self.local_b.y),
            None => self.local_b,
        };
        self.axis_w = match self.idx_a {
            Some(i) => self.local_axis_a.rotated(bodies[i].angle),
            None => self.local_axis_a,
        };
        self.perp = Vec2::new(-self.axis_w.y, self.axis_w.x);
        let (im_a, ii_a) = match self.idx_a {
            Some(i) => {
                self.r_a = Vec2::new(pb.x - bodies[i].x, pb.y - bodies[i].y);
                (bodies[i].inv_mass, bodies[i].inv_inertia)
            }
            None => {
                self.r_a = Vec2::ZERO;
                (0.0, 0.0)
            }
        };
        let (im_b, ii_b) = match self.idx_b {
            Some(i) => {
                self.r_b = Vec2::new(pb.x - bodies[i].x, pb.y - bodies[i].y);
                (bodies[i].inv_mass, bodies[i].inv_inertia)
            }
            None => {
                self.r_b = Vec2::ZERO;
                (0.0, 0.0)
            }
        };

        self.s_a = self.r_a.x * self.perp.y - self.r_a.y * self.perp.x;
        self.s_b = self.r_b.x * self.perp.y - self.r_b.y * self.perp.x;
        let k_perp = im_a + im_b + ii_a * self.s_a * self.s_a + ii_b * self.s_b * self.s_b;
        self.eff_mass_perp = if k_perp > 1e-14 { 1.0 / k_perp } else { 0.0 };

        self.ax_a = self.r_a.x * self.axis_w.y - self.r_a.y * self.axis_w.x;
        self.ax_b = self.r_b.x * self.axis_w.y - self.r_b.y * self.axis_w.x;
        let k_axis = im_a + im_b + ii_a * self.ax_a * self.ax_a + ii_b * self.ax_b * self.ax_b;
        self.eff_mass_axis = if k_axis > 1e-14 { 1.0 / k_axis } else { 0.0 };

        let inv_i = ii_a + ii_b;
        self.eff_inertia = if inv_i > 1e-14 { 1.0 / inv_i } else { 0.0 };
    }

    pub fn solve_velocity(&mut self, bodies: &mut [RigidBody]) -> f64 {
        let (ia, ib) = (self.idx_a, self.idx_b);
        if ia.is_none() && ib.is_none() {
            return 0.0;
        }
        let mut max_d = 0.0_f64;

        if self.motor_enabled && self.eff_mass_axis > 0.0 {
            let (vx_a, vy_a) = match ia {
                Some(i) => (
                    bodies[i].vx - bodies[i].omega * self.r_a.y,
                    bodies[i].vy + bodies[i].omega * self.r_a.x,
                ),
                None => (0.0, 0.0),
            };
            let (vx_b, vy_b) = match ib {
                Some(i) => (
                    bodies[i].vx - bodies[i].omega * self.r_b.y,
                    bodies[i].vy + bodies[i].omega * self.r_b.x,
                ),
                None => (0.0, 0.0),
            };
            let v_axis = (vx_b - vx_a) * self.axis_w.x + (vy_b - vy_a) * self.axis_w.y;
            let max_imp = self.max_motor_force * self.h;
            let m_imp = clamp_f64(-(v_axis - self.motor_speed) * self.eff_mass_axis, -max_imp, max_imp);
            let mx = m_imp * self.axis_w.x;
            let my = m_imp * self.axis_w.y;
            if let Some(i) = ia {
                let im = bodies[i].inv_mass;
                let ii = bodies[i].inv_inertia;
                bodies[i].vx -= im * mx;
                bodies[i].vy -= im * my;
                bodies[i].omega -= ii * self.ax_a * m_imp;
            }
            if let Some(i) = ib {
                let im = bodies[i].inv_mass;
                let ii = bodies[i].inv_inertia;
                bodies[i].vx += im * mx;
                bodies[i].vy += im * my;
                bodies[i].omega += ii * self.ax_b * m_imp;
            }
            max_d = max_d.max(m_imp.abs());
        }

        if self.lock_rotation && self.eff_inertia > 0.0 {
            let w_a = ia.map(|i| bodies[i].omega).unwrap_or(0.0);
            let w_b = ib.map(|i| bodies[i].omega).unwrap_or(0.0);
            let j_ang = -(w_b - w_a) * self.eff_inertia;
            if let Some(i) = ia {
                bodies[i].omega -= bodies[i].inv_inertia * j_ang;
            }
            if let Some(i) = ib {
                bodies[i].omega += bodies[i].inv_inertia * j_ang;
            }
            max_d = max_d.max(j_ang.abs());
        }

        if self.eff_mass_perp > 0.0 {
            let (vx_a, vy_a) = match ia {
                Some(i) => (
                    bodies[i].vx - bodies[i].omega * self.r_a.y,
                    bodies[i].vy + bodies[i].omega * self.r_a.x,
                ),
                None => (0.0, 0.0),
            };
            let (vx_b, vy_b) = match ib {
                Some(i) => (
                    bodies[i].vx - bodies[i].omega * self.r_b.y,
                    bodies[i].vy + bodies[i].omega * self.r_b.x,
                ),
                None => (0.0, 0.0),
            };
            let v_perp = (vx_b - vx_a) * self.perp.x + (vy_b - vy_a) * self.perp.y;
            let lam = -v_perp * self.eff_mass_perp;
            self.imp_accum += lam;
            self.normal_force = self.imp_accum.abs() / self.h;
            self.frame_imp += lam;
            let px = lam * self.perp.x;
            let py = lam * self.perp.y;
            if let Some(i) = ia {
                let im = bodies[i].inv_mass;
                let ii = bodies[i].inv_inertia;
                bodies[i].vx -= im * px;
                bodies[i].vy -= im * py;
                bodies[i].omega -= ii * self.s_a * lam;
            }
            if let Some(i) = ib {
                let im = bodies[i].inv_mass;
                let ii = bodies[i].inv_inertia;
                bodies[i].vx += im * px;
                bodies[i].vy += im * py;
                bodies[i].omega += ii * self.s_b * lam;
            }
            max_d = max_d.max(lam.abs());
        }
        max_d
    }
}

// =========================================================================
// 6. WeldJoint (Rigid Weld / Ballistic Capture)
// =========================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeldJoint {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub body_a_id: Option<u64>,
    #[serde(default)]
    pub local_a: Vec2,
    #[serde(default)]
    pub body_b_id: Option<u64>,
    #[serde(default)]
    pub local_b: Vec2,
    #[serde(default)]
    pub ref_angle: Option<f64>,
    #[serde(default)]
    pub break_force: f64,
    #[serde(default)]
    pub collide_connected: bool,

    #[serde(skip)]
    pub broken: bool,
    #[serde(skip)]
    pub reaction_force: f64,
    #[serde(skip)]
    pub pin_helper: PinJoint,
    #[serde(skip)]
    pub eff_inertia: f64,
}

impl Default for WeldJoint {
    fn default() -> Self {
        Self {
            id: 0,
            name: "固接焊缝".to_string(),
            body_a_id: None,
            local_a: Vec2::ZERO,
            body_b_id: None,
            local_b: Vec2::ZERO,
            ref_angle: None,
            break_force: 0.0,
            collide_connected: false,
            broken: false,
            reaction_force: 0.0,
            pin_helper: PinJoint::default(),
            eff_inertia: 0.0,
        }
    }
}

impl WeldJoint {
    fn sync_helper(&mut self) {
        self.pin_helper.body_a_id = self.body_a_id;
        self.pin_helper.body_b_id = self.body_b_id;
        self.pin_helper.local_a = self.local_a;
        self.pin_helper.local_b = self.local_b;
    }

    fn ensure_ref_angle(&mut self, bodies: &[RigidBody], map: &HashMap<u64, usize>) {
        if self.ref_angle.is_some() {
            return;
        }
        let ang_a = self
            .body_a_id
            .and_then(|id| map.get(&id).copied())
            .map(|i| bodies[i].angle)
            .unwrap_or(0.0);
        let ang_b = self
            .body_b_id
            .and_then(|id| map.get(&id).copied())
            .map(|i| bodies[i].angle)
            .unwrap_or(0.0);
        self.ref_angle = Some(ang_b - ang_a);
    }

    pub fn capture_shake_basis(&mut self, bodies: &[RigidBody], map: &HashMap<u64, usize>) {
        if self.broken {
            return;
        }
        self.ensure_ref_angle(bodies, map);
        self.sync_helper();
        self.pin_helper.capture_shake_basis(bodies, map);
    }

    pub fn solve_position(
        &mut self,
        bodies: &mut [RigidBody],
        map: &HashMap<u64, usize>,
        h: f64,
        update_vel: bool,
    ) -> f64 {
        if self.broken {
            return 0.0;
        }
        self.ensure_ref_angle(bodies, map);
        self.sync_helper();
        let ia = self.body_a_id.and_then(|id| map.get(&id).copied());
        let ib = self.body_b_id.and_then(|id| map.get(&id).copied());
        let ii_a = ia.map(|i| bodies[i].inv_inertia).unwrap_or(0.0);
        let ii_b = ib.map(|i| bodies[i].inv_inertia).unwrap_or(0.0);
        let inv_i = ii_a + ii_b;
        let mut ang_err = 0.0_f64;
        if inv_i > 1e-14 {
            let ang_a = ia.map(|i| bodies[i].angle).unwrap_or(0.0);
            let ang_b = ib.map(|i| bodies[i].angle).unwrap_or(0.0);
            let c_ang = wrap_angle_diff(ang_b - ang_a - self.ref_angle.unwrap_or(0.0));
            ang_err = c_ang.abs();
            if ang_err > 1e-13 {
                let imp = -c_ang / inv_i;
                if let Some(i) = ia {
                    bodies[i].angle -= ii_a * imp;
                    if update_vel {
                        bodies[i].omega -= (ii_a * imp) / h;
                    }
                    bodies[i].update_world_transform();
                }
                if let Some(i) = ib {
                    bodies[i].angle += ii_b * imp;
                    if update_vel {
                        bodies[i].omega += (ii_b * imp) / h;
                    }
                    bodies[i].update_world_transform();
                }
            }
        }
        let pos_err = self.pin_helper.solve_position(bodies, map, h, update_vel);
        ang_err.max(pos_err)
    }

    pub fn pre_step(&mut self, bodies: &[RigidBody], map: &HashMap<u64, usize>, h: f64) {
        if self.broken {
            return;
        }
        self.sync_helper();
        self.pin_helper.pre_step(bodies, map, h);
        let ii_a = self.pin_helper.idx_a.map(|i| bodies[i].inv_inertia).unwrap_or(0.0);
        let ii_b = self.pin_helper.idx_b.map(|i| bodies[i].inv_inertia).unwrap_or(0.0);
        self.eff_inertia = if ii_a + ii_b > 1e-14 {
            1.0 / (ii_a + ii_b)
        } else {
            0.0
        };
    }

    pub fn solve_velocity(&mut self, bodies: &mut [RigidBody]) -> f64 {
        if self.broken {
            return 0.0;
        }
        let ia = self.pin_helper.idx_a;
        let ib = self.pin_helper.idx_b;
        let mut d = 0.0_f64;
        if self.eff_inertia > 0.0 {
            let w_a = ia.map(|i| bodies[i].omega).unwrap_or(0.0);
            let w_b = ib.map(|i| bodies[i].omega).unwrap_or(0.0);
            let j_ang = -(w_b - w_a) * self.eff_inertia;
            if let Some(i) = ia {
                bodies[i].omega -= bodies[i].inv_inertia * j_ang;
            }
            if let Some(i) = ib {
                bodies[i].omega += bodies[i].inv_inertia * j_ang;
            }
            d = j_ang.abs();
        }
        d = d.max(self.pin_helper.solve_velocity(bodies));
        self.reaction_force = self.pin_helper.reaction_force;
        if self.break_force > 0.0 && self.reaction_force > self.break_force {
            self.broken = true;
        }
        d
    }
}

// =========================================================================
// 7. GearJoint (Angular Ratio Coupling)
// =========================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GearJoint {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub body_a_id: Option<u64>,
    #[serde(default)]
    pub body_b_id: Option<u64>,
    #[serde(default = "default_one")]
    pub ratio: f64,
    #[serde(default)]
    pub theta_a0: Option<f64>,
    #[serde(default)]
    pub theta_b0: Option<f64>,
    #[serde(default)]
    pub collide_connected: bool,

    #[serde(skip)]
    pub transmitted_torque: f64,
    #[serde(skip)]
    pub frame_imp: f64,
    #[serde(skip)]
    pub idx_a: Option<usize>,
    #[serde(skip)]
    pub idx_b: Option<usize>,
    #[serde(skip)]
    pub h: f64,
    #[serde(skip)]
    pub imp_accum: f64,
    #[serde(skip)]
    pub eff_inertia: f64,
}

impl Default for GearJoint {
    fn default() -> Self {
        Self {
            id: 0,
            name: "齿轮副".to_string(),
            body_a_id: None,
            body_b_id: None,
            ratio: 1.0,
            theta_a0: None,
            theta_b0: None,
            collide_connected: false,
            transmitted_torque: 0.0,
            frame_imp: 0.0,
            idx_a: None,
            idx_b: None,
            h: 1.0 / 14400.0,
            imp_accum: 0.0,
            eff_inertia: 0.0,
        }
    }
}

impl GearJoint {
    fn ensure_ref(&mut self, bodies: &[RigidBody], map: &HashMap<u64, usize>) {
        if self.theta_a0.is_some() && self.theta_b0.is_some() {
            return;
        }
        self.theta_a0 = Some(
            self.body_a_id
                .and_then(|id| map.get(&id).copied())
                .map(|i| bodies[i].angle)
                .unwrap_or(0.0),
        );
        self.theta_b0 = Some(
            self.body_b_id
                .and_then(|id| map.get(&id).copied())
                .map(|i| bodies[i].angle)
                .unwrap_or(0.0),
        );
    }

    pub fn solve_position(
        &mut self,
        bodies: &mut [RigidBody],
        map: &HashMap<u64, usize>,
        h: f64,
        update_vel: bool,
    ) -> f64 {
        self.ensure_ref(bodies, map);
        let (Some(ia), Some(ib)) = (
            self.body_a_id.and_then(|id| map.get(&id).copied()),
            self.body_b_id.and_then(|id| map.get(&id).copied()),
        ) else {
            return 0.0;
        };
        let inv_i = bodies[ia].inv_inertia + self.ratio * self.ratio * bodies[ib].inv_inertia;
        if inv_i < 1e-14 {
            return 0.0;
        }
        let c_err = (bodies[ia].angle - self.theta_a0.unwrap_or(0.0))
            + self.ratio * (bodies[ib].angle - self.theta_b0.unwrap_or(0.0));
        if c_err.abs() < 1e-13 {
            return c_err.abs();
        }
        let lam = -c_err / inv_i;
        if update_vel {
            self.frame_imp += lam / h;
        }
        let da = bodies[ia].inv_inertia * lam;
        let db = bodies[ib].inv_inertia * self.ratio * lam;
        bodies[ia].angle += da;
        bodies[ib].angle += db;
        if update_vel {
            bodies[ia].omega += da / h;
            bodies[ib].omega += db / h;
        }
        bodies[ia].update_world_transform();
        bodies[ib].update_world_transform();
        c_err.abs()
    }

    pub fn pre_step(&mut self, bodies: &[RigidBody], map: &HashMap<u64, usize>, h: f64) {
        self.ensure_ref(bodies, map);
        self.idx_a = self.body_a_id.and_then(|id| map.get(&id).copied());
        self.idx_b = self.body_b_id.and_then(|id| map.get(&id).copied());
        self.h = h;
        self.imp_accum = 0.0;
        let (Some(ia), Some(ib)) = (self.idx_a, self.idx_b) else {
            self.eff_inertia = 0.0;
            return;
        };
        let inv_i = bodies[ia].inv_inertia + self.ratio * self.ratio * bodies[ib].inv_inertia;
        self.eff_inertia = if inv_i > 1e-14 { 1.0 / inv_i } else { 0.0 };
    }

    pub fn solve_velocity(&mut self, bodies: &mut [RigidBody]) -> f64 {
        let (Some(ia), Some(ib)) = (self.idx_a, self.idx_b) else {
            return 0.0;
        };
        if self.eff_inertia == 0.0 {
            return 0.0;
        }
        let c_dot = bodies[ia].omega + self.ratio * bodies[ib].omega;
        let lam = -c_dot * self.eff_inertia;
        self.imp_accum += lam;
        self.transmitted_torque = self.imp_accum.abs() / self.h;
        self.frame_imp += lam;
        bodies[ia].omega += bodies[ia].inv_inertia * lam;
        bodies[ib].omega += bodies[ib].inv_inertia * self.ratio * lam;
        lam.abs()
    }
}
