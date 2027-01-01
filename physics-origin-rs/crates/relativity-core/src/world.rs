//! Ultra-High-Precision RelativisticWorld (DOPRI5 rtol=1e-13/atol=1e-14):
//! - Schwarzschild timelike & null geodesics + Shapiro coordinate delay + local ZAMO forces
//! - Kerr equatorial spinning BH geodesics (timelike & null) + ZAMO forces + Wald Penrose split
//! - Binary BH 1PN + exact 1.0x 2.5PN Peters-Mathews / Damour-Deruelle GW inspiral & merger
//! - Special Relativity (exact hyperbolic forces, centered Boris, DOPRI5 spring, bisected muon decay,
//!   moving-target Compton scattering, swept 4-momentum collisions, diagonal Twin Paradox)
//! - Exact 2nd-order Curved FLRW Cosmology (cosmology_c = 0.306601394 Gpc/Gyr)

use crate::body::{hypot3, RelativisticBody, RelativisticPhoton};
use crate::dopri5::integrate_dopri5;
use crate::fields::{RelFieldZone, RelProbe, RelProbeReading};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::f64::consts::PI;

const DOPRI_RTOL: f64 = 1e-13;
const DOPRI_ATOL: f64 = 1e-14;
const MIN_SCALE: f64 = 0.08;
const MAX_SCALE: f64 = 1e9;

#[derive(Debug, Clone, Copy, Default)]
pub struct RelTelemetry {
    pub total_e: f64,
    pub rest_e: f64,
    pub kinetic_e: f64,
    pub px: f64,
    pub py: f64,
    pub max_beta: f64,
    pub max_gamma: f64,
    pub target_beta: f64,
    pub target_gamma: f64,
    pub target_tau: f64,
    pub target_z: f64,
    pub gw_strain: f64,
    pub gw_freq: f64,
    pub gw_ecc: f64,
    pub scale_a: f64,
    pub hubble_h: f64,
    pub decel_q: f64,
}

#[derive(Debug, Clone)]
pub struct RelBodySnap {
    pub id: u64,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub ux: f64,
    pub uy: f64,
    pub proper_time: f64,
    pub gamma: f64,
    pub redshift_z: f64,
    pub captured: bool,
    pub alive: bool,
    pub rest_mass: f64,
    pub r_s: f64,
    pub radius: f64,
    pub turnaround_done: bool,
    pub kerr_r: f64,
    pub kerr_phi: f64,
    pub kerr_ur: f64,
    pub gr_energy: f64,
    pub gr_ang_mom: f64,
    pub penrose_done: bool,
    pub decayed: bool,
    pub color: String,
    pub force_x: f64,
    pub force_y: f64,
    pub trail_tip: Option<(f64, f64)>,
}

#[derive(Debug, Clone)]
pub struct RelPhotonSnap {
    pub id: u64,
    pub x: f64,
    pub y: f64,
    pub kx: f64,
    pub ky: f64,
    pub obs_wavelength_nm: f64,
    pub captured: bool,
    pub energy: f64,
    pub compton_done: bool,
    pub compton_scatter_deg: f64,
    pub trail_tip: Option<(f64, f64)>,
}

#[derive(Debug, Clone)]
pub struct RelHistoryFrame {
    pub time: f64,
    pub scale_a: f64,
    pub a_dot: f64,
    pub hubble_h: f64,
    pub decel_q: f64,
    pub gw_strain: f64,
    pub gw_freq: f64,
    pub gw_ecc: f64,
    pub gw_merged: bool,
    pub bodies: Vec<RelBodySnap>,
    pub photons: Vec<RelPhotonSnap>,
}

fn def_app() -> String { "Physics Origin".to_string() }
fn def_realm() -> String { "relativity".to_string() }
fn def_ver() -> u32 { 3 }
fn def_mode() -> String { "gr_schwarzschild".to_string() }
fn def_one() -> f64 { 1.0 }
fn def_len_u() -> String { "r_s".to_string() }
fn def_time_u() -> String { "r_s/c".to_string() }
fn def_a() -> f64 { 0.30 }
fn def_h0() -> f64 { 0.070 }
fn def_om() -> f64 { 0.30 }
fn def_ol() -> f64 { 0.70 }
fn def_sub() -> usize { 24 }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelSceneData {
    #[serde(default = "def_app")]
    pub app: String,
    #[serde(default = "def_realm")]
    pub realm: String,
    #[serde(default = "def_ver")]
    pub version: u32,
    #[serde(default)]
    pub time: f64,
    #[serde(default = "def_mode")]
    pub physics_mode: String,
    #[serde(default = "def_one")]
    pub c: f64,
    #[serde(rename = "G", default = "def_one")]
    pub g_const: f64,
    #[serde(default = "def_len_u")]
    pub length_unit: String,
    #[serde(default = "def_time_u")]
    pub time_unit: String,
    #[serde(default)]
    pub electric_x: f64,
    #[serde(default)]
    pub electric_y: f64,
    #[serde(default)]
    pub magnetic_bz: f64,
    #[serde(default = "def_one")]
    pub gw_strength: f64,
    #[serde(default)]
    pub gw_merged: bool,
    #[serde(default)]
    pub gw_freq: f64,
    #[serde(default)]
    pub gw_strain_plus: f64,
    #[serde(default)]
    pub gw_eccentricity: f64,
    #[serde(default = "def_a")]
    pub scale_factor_a: f64,
    #[serde(default)]
    pub hubble_h: f64,
    #[serde(default)]
    pub decel_q: f64,
    #[serde(default)]
    pub a_dot: f64,
    #[serde(default = "def_h0")]
    pub hubble_h0: f64,
    #[serde(default = "def_om")]
    pub omega_m: f64,
    #[serde(default = "def_ol")]
    pub omega_lambda: f64,
    #[serde(default)]
    pub omega_k: f64,
    #[serde(default = "def_sub")]
    pub substeps: usize,
    #[serde(default = "def_one")]
    pub time_scale: f64,
    #[serde(default)]
    pub bodies: Vec<RelativisticBody>,
    #[serde(default)]
    pub photons: Vec<RelativisticPhoton>,
    #[serde(default)]
    pub fields: Vec<RelFieldZone>,
    #[serde(default)]
    pub probes: Vec<RelProbe>,
}

#[derive(Debug, Clone)]
pub struct RelativisticWorld {
    pub bodies: Vec<RelativisticBody>,
    pub photons: Vec<RelativisticPhoton>,
    pub fields: Vec<RelFieldZone>,
    pub probes: Vec<RelProbe>,
    pub future_bodies: HashMap<u64, RelativisticBody>,
    pub next_id: u64,

    pub physics_mode: String,
    pub c: f64,
    pub g_const: f64,
    pub length_unit: String,
    pub time_unit: String,

    pub electric_x: f64,
    pub electric_y: f64,
    pub magnetic_bz: f64,

    pub gw_strength: f64,
    pub gw_strain_plus: f64,
    pub gw_freq: f64,
    pub gw_merged: bool,
    pub gw_eccentricity: f64,

    pub scale_factor_a: f64,
    pub a_dot: f64,
    pub hubble_h0: f64,
    pub omega_m: f64,
    pub omega_lambda: f64,
    pub omega_k: f64,
    pub hubble_h: f64,
    pub decel_q: f64,

    pub time: f64,
    pub substeps: usize,
    pub time_scale: f64,
    pub max_history_frames: usize,
    pub max_trail_length: usize,
    pub history: Vec<RelHistoryFrame>,
    pub history_index: isize,
    pub authored_snapshot: Option<RelSceneData>,
    pub initial_energy: f64,
}

impl Default for RelativisticWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl RelativisticWorld {
    pub fn new() -> Self {
        let a0 = 0.40_f64;
        let h0 = 0.070_f64;
        let om = 0.30_f64;
        let ol = 0.70_f64;
        let h_init = h0 * (om / (a0 * a0 * a0) + ol).sqrt();
        Self {
            bodies: Vec::new(),
            photons: Vec::new(),
            fields: Vec::new(),
            probes: Vec::new(),
            future_bodies: HashMap::new(),
            next_id: 1,
            physics_mode: "auto".to_string(),
            c: 1.0,
            g_const: 1.0,
            length_unit: "r_s".to_string(),
            time_unit: "r_s/c".to_string(),
            electric_x: 0.0,
            electric_y: 0.0,
            magnetic_bz: 0.0,
            gw_strength: 1.0,
            gw_strain_plus: 0.0,
            gw_freq: 0.0,
            gw_merged: false,
            gw_eccentricity: 0.0,
            scale_factor_a: a0,
            a_dot: h_init * a0,
            hubble_h0: h0,
            omega_m: om,
            omega_lambda: ol,
            omega_k: 0.0,
            hubble_h: h_init,
            decel_q: 0.0,
            time: 0.0,
            substeps: 24,
            time_scale: 1.0,
            max_history_frames: 1800,
            max_trail_length: 700,
            history: Vec::new(),
            history_index: -1,
            authored_snapshot: None,
            initial_energy: 0.0,
        }
    }

    pub fn clear(&mut self) {
        let a0 = 0.40_f64;
        let h0 = 0.070_f64;
        let om = 0.30_f64;
        let ol = 0.70_f64;
        let h_init = h0 * (om / (a0 * a0 * a0) + ol).sqrt();
        self.bodies.clear();
        self.photons.clear();
        self.fields.clear();
        self.probes.clear();
        self.future_bodies.clear();
        self.history.clear();
        self.history_index = -1;
        self.authored_snapshot = None;
        self.next_id = 1;
        self.physics_mode = "auto".to_string();
        self.c = 1.0;
        self.g_const = 1.0;
        self.length_unit = "r_s".to_string();
        self.time_unit = "r_s/c".to_string();
        self.electric_x = 0.0;
        self.electric_y = 0.0;
        self.magnetic_bz = 0.0;
        self.gw_strength = 1.0;
        self.gw_strain_plus = 0.0;
        self.gw_freq = 0.0;
        self.gw_merged = false;
        self.gw_eccentricity = 0.0;
        self.scale_factor_a = a0;
        self.a_dot = h_init * a0;
        self.hubble_h0 = h0;
        self.omega_m = om;
        self.omega_lambda = ol;
        self.omega_k = 0.0;
        self.hubble_h = h_init;
        self.decel_q = 0.0;
        self.time = 0.0;
        self.substeps = 24;
        self.time_scale = 1.0;
        self.initial_energy = 0.0;
    }

    fn alloc_id(&mut self, req: u64) -> u64 {
        if req > 0 {
            if req >= self.next_id {
                self.next_id = req + 1;
            }
            req
        } else {
            let v = self.next_id;
            self.next_id += 1;
            v
        }
    }

    /// Add body without altering its saved integrator state (used by load_scene_data and internal fragments).
    pub fn add_body_raw(&mut self, mut b: RelativisticBody) -> u64 {
        b.id = self.alloc_id(b.id);
        b.normalize_fields();
        if !b.fixed && b.role != "galaxy" && b.trail.is_empty() {
            b.trail.push((b.x, b.y));
        }
        let id = b.id;
        self.bodies.push(b);
        id
    }

    /// Add a newly authored body using screen/Cartesian velocity (or canonical Kerr/Schwarzschild coords if specified).
    pub fn add_body(&mut self, mut b: RelativisticBody) -> u64 {
        let had_id = b.id > 0;
        let has_canonical_u = b.ux != 0.0 || b.uy != 0.0;
        let has_canonical_kerr = b.kerr_r > 0.0 && (b.kerr_ur != 0.0 || b.gr_ang_mom != 0.0 || b.gr_energy != 1.0);
        b.id = self.alloc_id(b.id);
        if b.turnaround_origin == [0.0, 0.0] && (b.x != 0.0 || b.y != 0.0) {
            b.turnaround_origin = [b.x, b.y];
        }
        b.normalize_fields();
        if !b.fixed && b.role != "galaxy" && b.trail.is_empty() {
            b.trail.push((b.x, b.y));
        }
        let id = b.id;
        self.bodies.push(b);

        if !had_id {
            let idx = self.bodies.len() - 1;
            let mode = self.effective_physics_mode().to_string();
            if self.bodies[idx].role == "galaxy" && self.scale_factor_a > 0.0 {
                if self.bodies[idx].comoving_x == 0.0 && self.bodies[idx].comoving_y == 0.0
                    && (self.bodies[idx].x != 0.0 || self.bodies[idx].y != 0.0)
                {
                    let a = self.scale_factor_a;
                    self.bodies[idx].comoving_x = self.bodies[idx].x / a;
                    self.bodies[idx].comoving_y = self.bodies[idx].y / a;
                }
            }
            if mode == "gr_schwarzschild" || mode == "gr_kerr" {
                if let Some((bh_x, bh_y, bh_rs, bh_spin)) = self.primary_bh_params() {
                    if self.bodies[idx].role == "black_hole" {
                        self.sync_gr_state_from_cartesian(None);
                    } else if mode == "gr_kerr" && has_canonical_kerr && self.bodies[idx].kerr_r > bh_rs * 0.5 {
                        let m = 0.5 * bh_rs;
                        let a = m * bh_spin;
                        Self::refresh_kerr_velocity(&mut self.bodies[idx], m, a, self.c);
                    } else if mode == "gr_schwarzschild" && has_canonical_u && !self.bodies[idx].newtonian_only {
                        Self::refresh_schwarzschild_velocity(&mut self.bodies[idx], bh_x, bh_y, bh_rs, self.c);
                    } else {
                        self.sync_gr_state_from_cartesian(Some(id));
                    }
                }
            } else if mode == "sr_kinematics" && !has_canonical_u {
                self.sync_gr_state_from_cartesian(Some(id));
            }
        }
        id
    }

    pub fn add_photon_raw(&mut self, mut ph: RelativisticPhoton) -> u64 {
        ph.id = self.alloc_id(ph.id);
        ph.normalize_new(true);
        if ph.trail.is_empty() {
            ph.trail.push((ph.x, ph.y));
        }
        let id = ph.id;
        self.photons.push(ph);
        id
    }

    pub fn add_photon(&mut self, mut ph: RelativisticPhoton) -> u64 {
        let had_id = ph.id > 0;
        let had_emit_r = ph.emit_r > 0.0 && (ph.emit_r - 15.297).abs() > 1e-6;
        ph.id = self.alloc_id(ph.id);
        ph.normalize_new(had_id);
        if ph.trail.is_empty() {
            ph.trail.push((ph.x, ph.y));
        }
        let id = ph.id;
        self.photons.push(ph);
        if !had_id && !had_emit_r {
            self.sync_photon_gr_state(id);
        }
        id
    }

    pub fn remove_body(&mut self, id: u64) {
        let was_bh = self
            .bodies
            .iter()
            .any(|b| b.id == id && b.role == "black_hole");
        self.bodies.retain(|b| b.id != id);
        if was_bh {
            self.sync_gr_state_from_cartesian(None);
        }
    }

    pub fn remove_photon(&mut self, id: u64) {
        self.photons.retain(|p| p.id != id);
    }

    pub fn add_field(&mut self, mut fz: RelFieldZone) -> u64 {
        fz.id = self.alloc_id(fz.id);
        let id = fz.id;
        self.fields.push(fz);
        id
    }

    pub fn remove_field(&mut self, id: u64) {
        self.fields.retain(|f| f.id != id);
    }

    pub fn add_probe(&mut self, mut pr: RelProbe) -> u64 {
        pr.id = self.alloc_id(pr.id);
        let id = pr.id;
        self.probes.push(pr);
        id
    }

    pub fn remove_probe(&mut self, id: u64) {
        self.probes.retain(|p| p.id != id);
    }

    pub fn sample_em_at(&self, wx: f64, wy: f64) -> (f64, f64, f64) {
        let mut ex = self.electric_x;
        let mut ey = self.electric_y;
        let mut bz = self.magnetic_bz;
        for fz in &self.fields {
            if fz.contains_point(wx, wy) {
                ex += fz.ex;
                ey += fz.ey;
                bz += fz.bz;
            }
        }
        (ex, ey, bz)
    }

    pub fn sample_rel_probe(&self, wx: f64, wy: f64) -> RelProbeReading {
        let (ex, ey, bz) = self.sample_em_at(wx, wy);
        let mode = self.effective_physics_mode();
        let mut out = RelProbeReading {
            ex,
            ey,
            bz,
            lapse: 1.0,
            ..Default::default()
        };
        if mode == "gr_schwarzschild" || mode == "gr_kerr" {
            if let Some((bh_x, bh_y, r_s, spin_a)) = self.primary_bh_params() {
                let r = (wx - bh_x).hypot(wy - bh_y);
                out.r = r;
                let m = 0.5 * r_s;
                let a = if mode == "gr_kerr" { m * spin_a } else { 0.0 };
                let r_plus = m + (m * m - a * a).max(0.0).sqrt();
                if r <= r_plus * 1.001 {
                    out.inside_horizon = true;
                    out.lapse = 0.0;
                    out.redshift_z = f64::INFINITY;
                } else {
                    let (lapse, omega, _, _) = Self::kerr_frame(r, m, a);
                    out.lapse = lapse;
                    out.redshift_z = 1.0 / lapse.max(1e-9) - 1.0;
                    out.frame_drag_omega = omega;
                    if let Some((cvx, cvy)) = self.circular_orbit_velocity(wx, wy, false) {
                        out.circ_beta = cvx.hypot(cvy) / self.c.max(1e-9);
                    }
                }
            }
        } else if mode == "cosmology_flrw" {
            let r = wx.hypot(wy);
            out.r = r;
            out.hubble_v = self.hubble_h * r;
            out.comoving_r = r / self.scale_factor_a.max(1e-6);
        } else {
            out.r = wx.hypot(wy);
        }
        out
    }

    pub fn get_body_by_id(&self, id: u64) -> Option<&RelativisticBody> {
        self.bodies.iter().find(|b| b.id == id)
    }

    pub fn get_body_mut_by_id(&mut self, id: u64) -> Option<&mut RelativisticBody> {
        self.bodies.iter_mut().find(|b| b.id == id)
    }

    pub fn get_photon_by_id(&self, id: u64) -> Option<&RelativisticPhoton> {
        self.photons.iter().find(|p| p.id == id)
    }

    pub fn get_photon_mut_by_id(&mut self, id: u64) -> Option<&mut RelativisticPhoton> {
        self.photons.iter_mut().find(|p| p.id == id)
    }

    pub fn get_primary_black_hole(&self) -> Option<&RelativisticBody> {
        self.bodies
            .iter()
            .find(|b| b.alive && b.role == "black_hole" && b.r_s > 0.0)
    }

    fn primary_bh_params(&self) -> Option<(f64, f64, f64, f64)> {
        self.get_primary_black_hole()
            .map(|bh| (bh.x, bh.y, bh.r_s, bh.spin_a))
    }

    pub fn effective_physics_mode(&self) -> &str {
        if self.physics_mode != "auto" {
            return &self.physics_mode;
        }
        if self.bodies.iter().any(|b| b.alive && b.role == "galaxy") {
            return "cosmology_flrw";
        }
        let dyn_bhs = self
            .bodies
            .iter()
            .filter(|b| b.alive && b.role == "black_hole" && !b.fixed && b.r_s > 0.0)
            .count();
        if dyn_bhs >= 2 || (self.gw_merged && dyn_bhs == 1) {
            return "gr_binary_gw";
        }
        if self
            .bodies
            .iter()
            .any(|b| b.alive && b.role == "black_hole" && b.r_s > 0.0 && b.spin_a.abs() > 1e-4)
        {
            return "gr_kerr";
        }
        if self
            .bodies
            .iter()
            .any(|b| b.alive && b.role == "black_hole" && b.r_s > 0.0)
        {
            return "gr_schwarzschild";
        }
        "sr_kinematics"
    }

    #[inline]
    pub fn kerr_frame(r: f64, m: f64, a: f64) -> (f64, f64, f64, f64) {
        let delta = (r * r - 2.0 * m * r + a * a).max(1e-16);
        let gpp = r * r + a * a + 2.0 * m * a * a / r;
        ((delta / gpp).sqrt(), 2.0 * m * a / (r * gpp), r / delta.sqrt(), gpp.sqrt())
    }

    pub fn circular_orbit_velocity(&self, x: f64, y: f64, clockwise: bool) -> Option<(f64, f64)> {
        let mode = self.effective_physics_mode();
        if mode != "gr_schwarzschild" && mode != "gr_kerr" {
            return None;
        }
        let (bh_x, bh_y, bh_rs, bh_spin) = self.primary_bh_params()?;
        let dx = x - bh_x;
        let dy = y - bh_y;
        let r = dx.hypot(dy);
        let m = 0.5 * bh_rs;
        let a = if mode == "gr_kerr" { m * bh_spin } else { 0.0 };
        let sign = if clockwise { -1.0 } else { 1.0 };
        if r <= m || (r - 3.0 * m) * r.sqrt() + 2.0 * sign * a * m.sqrt() <= 1e-12 {
            return None;
        }
        let omega = sign * self.c / ((r.powi(3) / m).sqrt() + sign * a);
        Some((-dy * omega, dx * omega))
    }

    fn project_gr_velocity(
        &self,
        dx: f64,
        dy: f64,
        mut vx: f64,
        mut vy: f64,
        m: f64,
        a: f64,
    ) -> Option<(f64, f64, f64, f64, f64, f64, f64)> {
        let r = dx.hypot(dy);
        let horizon = m + (m * m - a * a).max(0.0).sqrt();
        if r <= horizon * 1.001 {
            return None;
        }
        let cp = dx / r;
        let sp = dy / r;
        let (lapse, omega, radial, azimuthal) = Self::kerr_frame(r, m, a);
        let mut vr = (vx * cp + vy * sp) / self.c;
        let mut w = (vy * cp - vx * sp) / (r * self.c);
        let mut vr_local = radial * vr / lapse;
        let mut vt_local = azimuthal * (w - omega) / lapse;
        let speed = vr_local.hypot(vt_local);
        if speed >= 1.0 {
            let scale = 0.999 / speed;
            vr_local *= scale;
            vt_local *= scale;
            vr = vr_local * lapse / radial;
            w = omega + vt_local * lapse / azimuthal;
            vx = self.c * (vr * cp - r * w * sp);
            vy = self.c * (vr * sp + r * w * cp);
        }
        let gamma_local = 1.0 / (1.0 - vr_local * vr_local - vt_local * vt_local).max(1e-15).sqrt();
        let gamma = gamma_local / lapse;
        let ang_mom = gamma_local * vt_local * azimuthal;
        let energy = gamma_local * lapse + omega * ang_mom;
        Some((vx, vy, gamma, energy, ang_mom, 1.0 / lapse - 1.0, vr * gamma))
    }

    pub fn constrain_gr_velocity(&self, x: f64, y: f64, vx: f64, vy: f64) -> (f64, f64) {
        let mode = self.effective_physics_mode();
        if mode != "gr_schwarzschild" && mode != "gr_kerr" {
            return (vx, vy);
        }
        let Some((bh_x, bh_y, bh_rs, bh_spin)) = self.primary_bh_params() else {
            return (vx, vy);
        };
        let m = 0.5 * bh_rs;
        let a = if mode == "gr_kerr" { m * bh_spin } else { 0.0 };
        match self.project_gr_velocity(x - bh_x, y - bh_y, vx, vy, m, a) {
            Some(st) => (st.0, st.1),
            None => (vx, vy),
        }
    }

    pub fn sync_photon_gr_state(&mut self, pid: u64) {
        let mode = self.effective_physics_mode().to_string();
        if mode != "gr_schwarzschild" && mode != "gr_kerr" {
            return;
        }
        let Some((bh_x, bh_y, _, _)) = self.primary_bh_params() else {
            return;
        };
        if let Some(ph) = self.photons.iter_mut().find(|p| p.id == pid) {
            let dx = ph.x - bh_x;
            let dy = ph.y - bh_y;
            ph.emit_r = dx.hypot(dy);
            ph.b_impact = (dx * ph.ky - dy * ph.kx).abs();
            ph.obs_wavelength_nm = ph.wavelength_nm;
            ph.captured = false;
        }
    }

    /// Rebuild GR/SR kinematic state after editing. Passing `None` or the primary BH ID refreshes all objects.
    pub fn sync_gr_state_from_cartesian(&mut self, obj_id: Option<u64>) {
        let mode = self.effective_physics_mode().to_string();
        if mode == "sr_kinematics" {
            let c = self.c;
            for b in &mut self.bodies {
                if obj_id.is_some() && Some(b.id) != obj_id {
                    continue;
                }
                if !b.alive || b.fixed {
                    b.ux = 0.0;
                    b.uy = 0.0;
                    b.gamma = 1.0;
                    continue;
                }
                if !b.newtonian_only && b.speed() >= c {
                    let sc = (0.999999 * c) / b.speed();
                    b.vx *= sc;
                    b.vy *= sc;
                }
                let (ux, uy, g) = b.sr_state(c);
                b.ux = ux;
                b.uy = uy;
                b.gamma = g;
            }
            return;
        }
        if mode != "gr_schwarzschild" && mode != "gr_kerr" {
            return;
        }
        let Some((bh_x, bh_y, bh_rs, bh_spin)) = self.primary_bh_params() else {
            return;
        };
        let bh_id = self.get_primary_black_hole().map(|b| b.id);
        let all_objects = obj_id.is_none() || obj_id == bh_id;
        let m = 0.5 * bh_rs;
        let a = if mode == "gr_kerr" { m * bh_spin } else { 0.0 };

        for i in 0..self.bodies.len() {
            if !all_objects && Some(self.bodies[i].id) != obj_id {
                continue;
            }
            if all_objects && self.bodies[i].captured {
                continue;
            }
            if self.bodies[i].role == "black_hole"
                || !self.bodies[i].alive
                || self.bodies[i].newtonian_only
            {
                continue;
            }
            let dx = self.bodies[i].x - bh_x;
            let dy = self.bodies[i].y - bh_y;
            let r = dx.hypot(dy);
            self.bodies[i].captured = false;
            if self.bodies[i].fixed {
                Self::advance_static_clock(&mut self.bodies[i], r, bh_rs, 0.0);
                continue;
            }
            let (vx, vy) = (self.bodies[i].vx, self.bodies[i].vy);
            if let Some((nvx, nvy, gamma, energy, ang_mom, z, ur)) =
                self.project_gr_velocity(dx, dy, vx, vy, m, a)
            {
                let b = &mut self.bodies[i];
                b.vx = nvx;
                b.vy = nvy;
                b.gamma = gamma;
                b.ux = nvx * gamma;
                b.uy = nvy * gamma;
                b.gr_ang_mom = b.rest_mass * ang_mom;
                b.gr_energy = b.rest_mass * energy;
                b.redshift_z = z;
                b.kerr_ur = ur;
                b.kerr_r = r;
                b.kerr_phi = dy.atan2(dx);
            }
        }

        if all_objects {
            for ph in &mut self.photons {
                if ph.captured {
                    continue;
                }
                let dx = ph.x - bh_x;
                let dy = ph.y - bh_y;
                ph.emit_r = dx.hypot(dy);
                ph.b_impact = (dx * ph.ky - dy * ph.kx).abs();
                ph.obs_wavelength_nm = ph.wavelength_nm;
                ph.captured = false;
            }
        }
    }

    #[inline]
    fn advance_static_clock(b: &mut RelativisticBody, r: f64, r_s: f64, h: f64) {
        if r <= r_s {
            return;
        }
        let rate = (1.0 - r_s / r).sqrt();
        b.proper_time += rate * h;
        b.gamma = 1.0 / rate;
        b.redshift_z = b.gamma - 1.0;
    }

    #[inline]
    fn refresh_schwarzschild_velocity(
        b: &mut RelativisticBody,
        bh_x: f64,
        bh_y: f64,
        r_s: f64,
        c: f64,
    ) {
        let dx = b.x - bh_x;
        let dy = b.y - bh_y;
        let r = dx.hypot(dy);
        if r <= r_s * 1.001 {
            return;
        }
        let f = 1.0 - r_s / r;
        let l_ang = (dx * b.uy - dy * b.ux) / c;
        let ur = (dx * b.ux + dy * b.uy) / (r * c);
        let energy = (ur * ur + f * (1.0 + (l_ang / r).powi(2))).sqrt();
        b.gamma = energy / f;
        b.redshift_z = 1.0 / f.sqrt() - 1.0;
        b.vx = b.ux / b.gamma;
        b.vy = b.uy / b.gamma;
        b.gr_energy = b.rest_mass * energy;
        b.gr_ang_mom = b.rest_mass * l_ang;
    }

    #[inline]
    fn refresh_kerr_velocity(b: &mut RelativisticBody, m: f64, a: f64, c: f64) {
        let (lapse, omega, _, azimuthal) = Self::kerr_frame(b.kerr_r, m, a);
        b.gamma = (b.gr_energy - omega * b.gr_ang_mom) / (b.rest_mass * lapse * lapse);
        b.redshift_z = 1.0 / lapse - 1.0;
        let uphi = omega * b.gamma + b.gr_ang_mom / (b.rest_mass * azimuthal * azimuthal);
        let (sp, cp) = b.kerr_phi.sin_cos();
        b.ux = c * (b.kerr_ur * cp - b.kerr_r * uphi * sp);
        b.uy = c * (b.kerr_ur * sp + b.kerr_r * uphi * cp);
        b.vx = b.ux / b.gamma;
        b.vy = b.uy / b.gamma;
    }

    // ==================== BINARY HELPER & SCENE VALIDATION ====================

    pub fn binary_pair_indices(&self) -> Option<(usize, usize)> {
        if !self.photons.is_empty() {
            return None;
        }
        let alive: Vec<usize> = self
            .bodies
            .iter()
            .enumerate()
            .filter(|(_, b)| b.alive)
            .map(|(i, _)| i)
            .collect();
        if alive.len() != 2 {
            return None;
        }
        if self.bodies[alive[0]].role == "black_hole" && self.bodies[alive[1]].role == "black_hole"
        {
            Some((alive[0], alive[1]))
        } else {
            None
        }
    }

    pub fn circular_binary_speed(&self) -> Option<f64> {
        let (ia, ib) = self.binary_pair_indices()?;
        let (a, b) = (&self.bodies[ia], &self.bodies[ib]);
        let r = (b.x - a.x).hypot(b.y - a.y);
        let gm = self.g_const * (a.rest_mass + b.rest_mass);
        if r <= (1.08 * (a.r_s + b.r_s)).max(4.0 * gm / (self.c * self.c)) {
            return None;
        }
        Some((gm / (r - 3.0 * gm / (self.c * self.c))).sqrt())
    }

    pub fn set_circular_binary(&mut self) {
        let Some((ia, ib)) = self.binary_pair_indices() else {
            return;
        };
        let Some(speed) = self.circular_binary_speed() else {
            return;
        };
        let dx = self.bodies[ib].x - self.bodies[ia].x;
        let dy = self.bodies[ib].y - self.bodies[ia].y;
        let r = dx.hypot(dy);
        let ma = self.bodies[ia].rest_mass;
        let mb = self.bodies[ib].rest_mass;
        let rate = speed / (r * (ma + mb));
        self.bodies[ia].fixed = false;
        self.bodies[ia].vx = -dy * rate * (-mb);
        self.bodies[ia].vy = dx * rate * (-mb);
        self.bodies[ib].fixed = false;
        self.bodies[ib].vx = -dy * rate * ma;
        self.bodies[ib].vy = dx * rate * ma;
        if self.physics_mode != "auto" {
            self.physics_mode = "gr_binary_gw".to_string();
        }
        self.gw_merged = false;
        self.gw_eccentricity = 0.0;
        self.gw_strain_plus = 0.0;
        self.gw_freq = speed / (PI * r);
    }

    pub fn scene_issue(&self) -> Option<&'static str> {
        let mode = self.effective_physics_mode();
        let alive: Vec<&RelativisticBody> = self.bodies.iter().filter(|b| b.alive).collect();
        let holes: Vec<&RelativisticBody> = alive.iter().copied().filter(|b| b.role == "black_hole").collect();
        if mode == "cosmology_flrw" {
            if !self.photons.is_empty() || alive.iter().any(|b| b.role != "galaxy") {
                return Some("galaxies_only");
            }
            if self.cosmology_finished() {
                return Some("cosmo_limit");
            }
        } else if alive.iter().any(|b| b.role == "galaxy") {
            return Some("wrong_galaxy");
        } else if mode == "gr_binary_gw" {
            let req = if self.gw_merged { 1 } else { 2 };
            if !self.photons.is_empty()
                || alive.len() != req
                || holes.len() != req
                || holes.iter().any(|h| h.fixed)
            {
                return Some("binary_only");
            }
        } else if mode == "gr_schwarzschild" || mode == "gr_kerr" {
            if self.binary_pair_indices().is_some() {
                return Some("setup_binary");
            }
            if holes.len() != 1 || !holes[0].fixed || holes[0].r_s <= 0.0 {
                return Some("single_bh");
            }
            let bh = holes[0];
            for b in &alive {
                if b.id == bh.id {
                    continue;
                }
                if b.fixed && (b.x - bh.x).hypot(b.y - bh.y) <= bh.r_s {
                    return Some("static_limit");
                }
                if b.newtonian_only && mode == "gr_kerr" {
                    return Some("kerr_newton");
                }
                if !b.fixed
                    && (b.spring_k > 0.0
                        || b.decay_tau0 > 0.0
                        || b.collision_mode != "none"
                        || b.turnaround_dist > 0.0)
                {
                    return Some("sr_only");
                }
            }
        } else if mode == "sr_kinematics" && !holes.is_empty() {
            return Some("no_bh");
        }
        if alive.is_empty() && self.photons.is_empty() {
            return Some("empty");
        }
        None
    }

    // ==================== MAIN STEP DISPATCH ====================

    pub fn step(&mut self, dt_visual: f64) {
        let dt = dt_visual * self.time_scale;
        if dt <= 0.0 {
            return;
        }
        if self.history_index >= 0 && (self.history_index as usize) + 1 < self.history.len() {
            self.history.truncate(self.history_index as usize + 1);
            self.future_bodies.clear();
        }
        let mut n_sub = self.substeps.max(4);
        let mode = self.effective_physics_mode().to_string();
        if mode == "gr_schwarzschild" || mode == "gr_kerr" {
            if let Some((_, _, rs, _)) = self.primary_bh_params() {
                let min_sub = ((self.c * dt) / (0.08 * rs)).ceil() as usize;
                n_sub = n_sub.max(min_sub);
            }
        }
        let h = dt / n_sub as f64;

        match mode.as_str() {
            "gr_schwarzschild" => {
                for _ in 0..n_sub {
                    self.substep_gr_schwarzschild(h);
                }
            }
            "gr_kerr" => {
                for _ in 0..n_sub {
                    self.substep_gr_kerr(h);
                }
            }
            "gr_binary_gw" => {
                for _ in 0..n_sub {
                    self.substep_gr_binary_gw(h);
                }
            }
            "sr_kinematics" => {
                for _ in 0..n_sub {
                    self.substep_sr_kinematics(h);
                }
            }
            "cosmology_flrw" => {
                for _ in 0..n_sub {
                    self.substep_cosmology_flrw(h);
                }
                self.update_cosmology_outputs();
            }
            _ => {
                for _ in 0..n_sub {
                    self.substep_sr_kinematics(h);
                }
            }
        }

        self.time += dt;

        let cap = self.max_trail_length.max(80);
        for b in &mut self.bodies {
            if !b.fixed && b.alive && !b.captured && !b.decayed && b.role != "galaxy" {
                let push = match b.trail.last() {
                    None => true,
                    Some(&(lx, ly)) => (b.x - lx).hypot(b.y - ly) > 0.03,
                };
                if push {
                    b.trail.push((b.x, b.y));
                    let limit = cap.min(b.max_trail.max(2));
                    if b.trail.len() > limit {
                        let excess = b.trail.len() - limit;
                        b.trail.drain(0..excess);
                    }
                }
            }
        }
        for ph in &mut self.photons {
            if !ph.captured {
                let push = match ph.trail.last() {
                    None => true,
                    Some(&(lx, ly)) => (ph.x - lx).hypot(ph.y - ly) > 0.04,
                };
                if push {
                    ph.trail.push((ph.x, ph.y));
                    if ph.trail.len() > ph.max_trail {
                        let excess = ph.trail.len() - ph.max_trail;
                        ph.trail.drain(0..excess);
                    }
                }
            }
        }

        self.record_history_frame();
    }

    // ---------- 1. Ultra-High-Precision DOPRI5 Schwarzschild Geodesics ----------

    fn substep_gr_schwarzschild(&mut self, h: f64) {
        let Some((bh_x, bh_y, r_s, _)) = self.primary_bh_params() else {
            self.substep_sr_kinematics(h);
            return;
        };
        let c = self.c;

        // Massive bodies
        for i in 0..self.bodies.len() {
            if self.bodies[i].captured
                || self.bodies[i].role == "black_hole"
                || !self.bodies[i].alive
                || self.bodies[i].decayed
            {
                continue;
            }
            let x0 = self.bodies[i].x - bh_x;
            let y0 = self.bodies[i].y - bh_y;
            let r0 = x0.hypot(y0);
            if self.bodies[i].fixed {
                Self::advance_static_clock(&mut self.bodies[i], r0, r_s, h);
                continue;
            }
            let newton = self.bodies[i].newtonian_only;
            if !newton && r0 <= r_s * 1.001 {
                let b = &mut self.bodies[i];
                b.captured = true;
                b.vx = 0.0;
                b.vy = 0.0;
                b.ux = 0.0;
                b.uy = 0.0;
                continue;
            }
            let (ux0, uy0) = if newton {
                (self.bodies[i].vx, self.bodies[i].vy)
            } else {
                (self.bodies[i].ux, self.bodies[i].uy)
            };
            let drive = self.bodies[i].applied_force_per_mass();
            let gm = 0.5 * r_s * c * c;

            // Exact continuous forced or free geodesic integrated via DOPRI5 (rtol=1e-13, atol=1e-14)!
            let y_init = [x0, y0, ux0, uy0, 0.0];
            let (y_out, aborted) = if let Some((ax_f, ay_f)) = drive {
                integrate_dopri5(
                    y_init,
                    h,
                    DOPRI_RTOL,
                    DOPRI_ATOL,
                    256,
                    |s| {
                        let (px, py, u, v) = (s[0], s[1], s[2], s[3]);
                        let rr = px.hypot(py);
                        if rr <= r_s * (if newton { 0.5 } else { 1.0001 }) {
                            return [0.0; 5];
                        }
                        if newton {
                            let acc = -gm / (rr * rr * rr);
                            [u, v, acc * px + ax_f, acc * py + ay_f, 1.0]
                        } else {
                            let f_r = 1.0 - r_s / rr;
                            let lapse = f_r.sqrt();
                            let l_ang = px * v - py * u;
                            let ur = (px * u + py * v) / rr;
                            let e_val = (ur * ur + f_r * (c * c + (l_ang / rr).powi(2))).sqrt().max(1e-15);
                            let scale = c * f_r / e_val;
                            let acc = -(gm + 1.5 * r_s * l_ang * l_ang / (rr * rr)) * scale / (rr * rr * rr);
                            let rad_adj = (lapse - 1.0) * (px * ax_f + py * ay_f) / (rr * rr);
                            let fux = lapse * (ax_f + px * rad_adj);
                            let fuy = lapse * (ay_f + py * rad_adj);
                            [scale * u, scale * v, acc * px + fux, acc * py + fuy, scale]
                        }
                    },
                    |s| !newton && s[0].hypot(s[1]) <= r_s * 1.001,
                )
            } else {
                // Free geodesic: L and E are strictly conserved constants
                let (e_const, corr_const) = if newton {
                    (1.0, 0.0)
                } else {
                    let l_ang = x0 * uy0 - y0 * ux0;
                    let ur = (x0 * ux0 + y0 * uy0) / r0;
                    let e_val = (ur * ur + (1.0 - r_s / r0) * (c * c + (l_ang / r0).powi(2))).sqrt().max(1e-15);
                    (e_val, 1.5 * r_s * l_ang * l_ang)
                };
                integrate_dopri5(
                    y_init,
                    h,
                    DOPRI_RTOL,
                    DOPRI_ATOL,
                    256,
                    |s| {
                        let (px, py, u, v) = (s[0], s[1], s[2], s[3]);
                        let rr = px.hypot(py);
                        if rr <= r_s * (if newton { 0.5 } else { 1.0001 }) {
                            return [0.0; 5];
                        }
                        let scale = if newton { 1.0 } else { c * (1.0 - r_s / rr) / e_const };
                        let acc = -(gm + corr_const / (rr * rr)) * scale / (rr * rr * rr);
                        [scale * u, scale * v, acc * px, acc * py, scale]
                    },
                    |s| !newton && s[0].hypot(s[1]) <= r_s * 1.001,
                )
            };

            let b = &mut self.bodies[i];
            b.x = bh_x + y_out[0];
            b.y = bh_y + y_out[1];
            b.proper_time += y_out[4];
            let r_new = y_out[0].hypot(y_out[1]);
            b.captured = !newton && (aborted || r_new <= r_s * 1.001);
            if newton {
                b.vx = y_out[2];
                b.vy = y_out[3];
                b.gamma = 1.0;
            } else if b.captured {
                b.vx = 0.0;
                b.vy = 0.0;
                b.ux = 0.0;
                b.uy = 0.0;
            } else {
                b.ux = y_out[2];
                b.uy = y_out[3];
                Self::refresh_schwarzschild_velocity(b, bh_x, bh_y, r_s, c);
            }
        }

        // Null geodesic photons
        for ph in &mut self.photons {
            if ph.captured {
                continue;
            }
            if ph.flat_reference {
                ph.x += ph.kx * c * h;
                ph.y += ph.ky * c * h;
                continue;
            }
            let x0 = ph.x - bh_x;
            let y0 = ph.y - bh_y;
            let r0 = x0.hypot(y0);
            if r0 <= r_s * 1.001 {
                ph.captured = true;
                continue;
            }
            let l_ang = x0 * ph.ky - y0 * ph.kx;
            let kr = (x0 * ph.kx + y0 * ph.ky) / r0;
            let e_val = (kr * kr + (1.0 - r_s / r0) * (l_ang / r0).powi(2)).sqrt().max(1e-15);
            let corr = 1.5 * r_s * l_ang * l_ang;

            let (y_out, aborted) = integrate_dopri5(
                [x0, y0, ph.kx, ph.ky],
                h,
                DOPRI_RTOL,
                DOPRI_ATOL,
                256,
                |s| {
                    let (px, py, u, v) = (s[0], s[1], s[2], s[3]);
                    let rr = px.hypot(py);
                    if rr <= r_s * 1.0001 {
                        return [0.0; 4];
                    }
                    let scale = c * (1.0 - r_s / rr) / e_val;
                    let acc = -(corr / (rr * rr)) * scale / (rr * rr * rr);
                    [scale * u, scale * v, acc * px, acc * py]
                },
                |s| s[0].hypot(s[1]) <= r_s * 1.001,
            );

            ph.x = bh_x + y_out[0];
            ph.y = bh_y + y_out[1];
            ph.kx = y_out[2];
            ph.ky = y_out[3];
            let r_new = y_out[0].hypot(y_out[1]);
            ph.captured = aborted || r_new <= r_s * 1.001;
            if !ph.captured {
                let f_emit = 1.0 - r_s / ph.emit_r.max(r_s * 1.001);
                ph.obs_wavelength_nm = ph.wavelength_nm * ((1.0 - r_s / r_new) / f_emit).sqrt();
            }
        }
    }

    // ---------- 2. Ultra-High-Precision DOPRI5 Kerr Equatorial Geodesics + ZAMO Forces + Penrose ----------

    fn substep_gr_kerr(&mut self, h: f64) {
        let Some((bx, by, r_s, spin_a)) = self.primary_bh_params() else {
            self.substep_sr_kinematics(h);
            return;
        };
        let m = 0.5 * r_s;
        let a = spin_a * m;
        let r_plus = m + (m * m - a * a).max(0.0).sqrt();
        let cutoff = r_plus * 1.001;
        let c = self.c;
        let dt = c * h;
        let mut new_fragments: Vec<RelativisticBody> = Vec::new();

        // Massive bodies
        for i in 0..self.bodies.len() {
            if self.bodies[i].captured
                || self.bodies[i].role == "black_hole"
                || !self.bodies[i].alive
                || self.bodies[i].decayed
            {
                continue;
            }
            let dx = self.bodies[i].x - bx;
            let dy = self.bodies[i].y - by;
            let r0_xy = dx.hypot(dy);
            if self.bodies[i].fixed {
                Self::advance_static_clock(&mut self.bodies[i], r0_xy, r_s, h);
                continue;
            }
            if r0_xy <= cutoff {
                let b = &mut self.bodies[i];
                b.captured = true;
                b.vx = 0.0;
                b.vy = 0.0;
                b.ux = 0.0;
                b.uy = 0.0;
                b.kerr_ur = 0.0;
                continue;
            }

            let drive = self.bodies[i].applied_force_per_mass();
            let r0 = self.bodies[i].kerr_r;
            let phi0 = self.bodies[i].kerr_phi;
            let ur0 = self.bodies[i].kerr_ur;
            let rest_m = self.bodies[i].rest_mass;
            let e0_spec = self.bodies[i].gr_energy / rest_m;
            let l0_spec = self.bodies[i].gr_ang_mom / rest_m;

            let (r_new, ur_new, phi_new, l_new_spec, e_new_spec, dtau_c, aborted) =
                if let Some((ax_f, ay_f)) = drive {
                    // Exact continuous forced Kerr geodesic in [r, ur, phi, L_spec, tau_c] with exact on-shell E!
                    let (y_out, ab) = integrate_dopri5(
                        [r0, ur0, phi0, l0_spec, 0.0],
                        dt,
                        DOPRI_RTOL,
                        DOPRI_ATOL,
                        256,
                        |s| {
                            let rr = s[0].max(cutoff);
                            let ur_v = s[1];
                            let ph_v = s[2];
                            let l_v = s[3];
                            let (lapse, omega, radial, azimuthal) = Self::kerr_frame(rr, m, a);
                            let pr = radial * ur_v;
                            let pt = l_v / azimuthal;
                            let e_v = lapse * hypot3(1.0, pr, pt) + omega * l_v;
                            let delta = rr * rr - 2.0 * m * rr + a * a;
                            let c2 = a * a * (e_v * e_v - 1.0) - l_v * l_v;
                            let c3 = 3.0 * m * (l_v - a * e_v).powi(2);
                            let dur_geod = -(m + (c2 + c3 / rr) / rr) / (rr * rr);
                            let dphi = ((1.0 - 2.0 * m / rr) * l_v + (2.0 * m * a / rr) * e_v) / delta;
                            let denom = ((rr * rr + a * a + (2.0 * m * a * a) / rr) * e_v
                                - (2.0 * m * a / rr) * l_v)
                                .max(1e-15);
                            let inv_dt = delta / denom;

                            let (sp, cp) = ph_v.sin_cos();
                            let a_rad = cp * ax_f + sp * ay_f;
                            let a_phi = cp * ay_f - sp * ax_f;
                            let dur_force = (lapse / (c * c * radial)) * a_rad;
                            let dl_force = (lapse * azimuthal / (c * c)) * a_phi;
                            [
                                ur_v * inv_dt,
                                dur_geod * inv_dt + dur_force,
                                dphi * inv_dt,
                                dl_force,
                                inv_dt,
                            ]
                        },
                        |s| s[0] <= cutoff,
                    );
                    let rr = y_out[0].max(cutoff);
                    let (lapse, omega, radial, azimuthal) = Self::kerr_frame(rr, m, a);
                    let e_fin = lapse * hypot3(1.0, radial * y_out[1], y_out[3] / azimuthal)
                        + omega * y_out[3];
                    (y_out[0], y_out[1], y_out[2], y_out[3], e_fin, y_out[4], ab)
                } else {
                    // Exact free Kerr geodesic: E and L are identically conserved!
                    let c2 = a * a * (e0_spec * e0_spec - 1.0) - l0_spec * l0_spec;
                    let c3 = 3.0 * m * (l0_spec - a * e0_spec).powi(2);
                    let (y_out, ab) = integrate_dopri5(
                        [r0, ur0, phi0, 0.0],
                        dt,
                        DOPRI_RTOL,
                        DOPRI_ATOL,
                        256,
                        |s| {
                            let rr = s[0].max(cutoff);
                            let ur_v = s[1];
                            let delta = rr * rr - 2.0 * m * rr + a * a;
                            let dur = -(m + (c2 + c3 / rr) / rr) / (rr * rr);
                            let dphi =
                                ((1.0 - 2.0 * m / rr) * l0_spec + (2.0 * m * a / rr) * e0_spec)
                                    / delta;
                            let denom = ((rr * rr + a * a + (2.0 * m * a * a) / rr) * e0_spec
                                - (2.0 * m * a / rr) * l0_spec)
                                .max(1e-15);
                            let inv_dt = delta / denom;
                            [ur_v * inv_dt, dur * inv_dt, dphi * inv_dt, inv_dt]
                        },
                        |s| s[0] <= cutoff,
                    );
                    (y_out[0], y_out[1], y_out[2], l0_spec, e0_spec, y_out[3], ab)
                };

            let (sp, cp) = phi_new.sin_cos();
            let b = &mut self.bodies[i];
            b.x = bx + r_new * cp;
            b.y = by + r_new * sp;
            b.kerr_r = r_new;
            b.kerr_phi = phi_new;
            b.kerr_ur = ur_new;
            b.gr_ang_mom = rest_m * l_new_spec;
            b.gr_energy = rest_m * e_new_spec;
            b.proper_time += dtau_c / c;
            b.captured = aborted || r_new <= cutoff;
            if b.captured {
                b.vx = 0.0;
                b.vy = 0.0;
                b.ux = 0.0;
                b.uy = 0.0;
                b.kerr_ur = 0.0;
                continue;
            }
            Self::refresh_kerr_velocity(b, m, a, c);

            // Penrose Ergosphere Split Trigger (r_+ < r <= penrose_split_r < 2M)
            if b.penrose_split_r > 0.0
                && !b.penrose_done
                && b.kerr_r > cutoff
                && b.kerr_r <= b.penrose_split_r
                && b.penrose_split_r < r_s
            {
                b.penrose_done = true;
                let r_sp = b.kerr_r;
                let delta_sp = (r_sp * r_sp - 2.0 * m * r_sp + a * a).max(1e-5);
                let big_a = (r_sp * r_sp + a * a).powi(2) - a * a * delta_sp;
                let alpha_z = ((r_sp * r_sp * delta_sp) / big_a).sqrt();
                let omega_z = (2.0 * m * a * r_sp) / big_a;
                let sqrt_a = big_a.sqrt();
                let sqrt_d = delta_sp.sqrt();

                let m0_tot = b.rest_mass;
                let e0_tot = b.gr_energy;
                let l0_tot = b.gr_ang_mom;
                let pr0_tot = m0_tot * b.kerr_ur;

                let e0_z = (e0_tot - omega_z * l0_tot) / alpha_z;
                let pphi0_z = (l0_tot * r_sp) / sqrt_a;
                let pr0_z = (pr0_tot * r_sp) / sqrt_d;
                let vx_z = pr0_z / e0_z;
                let vy_z = pphi0_z / e0_z;
                let v2_z = (vx_z * vx_z + vy_z * vy_z).min(0.9999);
                let g_z = 1.0 / (1.0 - v2_z).sqrt();

                let mf = 0.15 * m0_tot;
                let e_rest = 0.5 * m0_tot;
                let p_rest = (e_rest * e_rest - mf * mf).max(1e-9).sqrt();
                let psi = 0.18_f64;
                let pa_r_rest = -p_rest * psi.sin();
                let pa_phi_rest = -p_rest * psi.cos();

                let boost_to_zamo = |er: f64, pxr: f64, pyr: f64| -> (f64, f64, f64) {
                    if v2_z < 1e-14 {
                        return (er, pxr, pyr);
                    }
                    let vdp = vx_z * pxr + vy_z * pyr;
                    let ez = g_z * (er + vdp);
                    let fac = ((g_z - 1.0) / v2_z) * vdp + g_z * er;
                    (ez, pxr + fac * vx_z, pyr + fac * vy_z)
                };

                let (ea_z, pra_z, pphia_z) = boost_to_zamo(e_rest, pa_r_rest, pa_phi_rest);
                let (eb_z, prb_z, pphib_z) = boost_to_zamo(e_rest, -pa_r_rest, -pa_phi_rest);

                let l_a = (pphia_z * sqrt_a) / r_sp;
                let e_a = alpha_z * ea_z + omega_z * l_a;
                let ur_a = (pra_z * sqrt_d) / (r_sp * mf);

                let l_b = (pphib_z * sqrt_a) / r_sp;
                let e_b = alpha_z * eb_z + omega_z * l_b;
                let ur_b = (prb_z * sqrt_d) / (r_sp * mf);

                b.rest_mass = mf;
                b.gr_energy = e_b;
                b.gr_ang_mom = l_b;
                b.kerr_ur = ur_b;
                b.color = "#34d399".to_string();
                Self::refresh_kerr_velocity(b, m, a, c);

                let mut frag_a = RelativisticBody {
                    name: "负能量抛弃碎片 A (E_A < 0 坠入黑洞!)".to_string(),
                    role: "particle".to_string(),
                    fixed: false,
                    x: b.x,
                    y: b.y,
                    rest_mass: mf,
                    gr_energy: e_a,
                    gr_ang_mom: l_a,
                    kerr_r: r_sp,
                    kerr_phi: b.kerr_phi,
                    kerr_ur: ur_a,
                    radius: 0.22,
                    color: "#fb7185".to_string(),
                    max_trail: 700,
                    ..Default::default()
                };
                Self::refresh_kerr_velocity(&mut frag_a, m, a, c);
                new_fragments.push(frag_a);
            }
        }

        // Kerr Null Geodesic Photons (v2.2.0 feature, upgraded to DOPRI5!)
        for ph in &mut self.photons {
            if ph.captured {
                continue;
            }
            if ph.flat_reference {
                ph.x += dt * ph.kx;
                ph.y += dt * ph.ky;
                continue;
            }
            let dx = ph.x - bx;
            let dy = ph.y - by;
            let r0 = dx.hypot(dy);
            if r0 <= cutoff {
                ph.captured = true;
                continue;
            }
            let (lapse, omega, radial, azimuthal) = Self::kerr_frame(r0, m, a);
            let ur0 = (dx * ph.kx + dy * ph.ky) / r0;
            let uphi0 = (dx * ph.ky - dy * ph.kx) / (r0 * r0);
            let l_null = azimuthal * azimuthal * uphi0;
            let e_null = lapse * (radial * ur0).hypot(azimuthal * uphi0) + omega * l_null;
            let phi0 = dy.atan2(dx);
            let c2 = a * a * e_null * e_null - l_null * l_null;
            let c3 = 3.0 * m * (l_null - a * e_null).powi(2);

            let (y_out, ab) = integrate_dopri5(
                [r0, ur0, phi0],
                dt,
                DOPRI_RTOL,
                DOPRI_ATOL,
                256,
                |s| {
                    let rr = s[0].max(cutoff);
                    let ur_v = s[1];
                    let delta = rr * rr - 2.0 * m * rr + a * a;
                    let dur = -((c2 + c3 / rr) / rr) / (rr * rr);
                    let dphi =
                        ((1.0 - 2.0 * m / rr) * l_null + (2.0 * m * a / rr) * e_null) / delta;
                    let denom = ((rr * rr + a * a + (2.0 * m * a * a) / rr) * e_null
                        - (2.0 * m * a / rr) * l_null)
                        .max(1e-15);
                    let inv_dt = delta / denom;
                    [ur_v * inv_dt, dur * inv_dt, dphi * inv_dt]
                },
                |s| s[0] <= cutoff,
            );

            let (r_new, ur_new, phi_new) = (y_out[0], y_out[1], y_out[2]);
            let (sp, cp) = phi_new.sin_cos();
            ph.x = bx + r_new * cp;
            ph.y = by + r_new * sp;
            ph.captured = ab || r_new <= cutoff;
            if !ph.captured {
                let (lapse_n, omega_n, _, az_n) = Self::kerr_frame(r_new, m, a);
                let vt = r_new * l_null / (az_n * az_n);
                ph.kx = ur_new * cp - vt * sp;
                ph.ky = ur_new * sp + vt * cp;
                let (le, we, _, _) = Self::kerr_frame(ph.emit_r.max(cutoff), m, a);
                ph.obs_wavelength_nm = ph.wavelength_nm * (e_null - we * l_null) * lapse_n
                    / (le * (e_null - omega_n * l_null).max(1e-15));
            }
        }

        for nf in new_fragments {
            self.add_body_raw(nf);
        }
    }

    // ---------- 3. Ultra-High-Precision DOPRI5 Binary BH 1PN + 2.5PN GW Inspiral ----------

    fn substep_gr_binary_gw(&mut self, h: f64) {
        let bh_indices: Vec<usize> = self
            .bodies
            .iter()
            .enumerate()
            .filter(|(_, b)| b.alive && b.role == "black_hole" && !b.fixed && b.r_s > 0.0)
            .map(|(i, _)| i)
            .collect();

        if bh_indices.len() < 2 || self.gw_merged {
            self.gw_strain_plus *= (-h * 1.8).exp();
            if self.gw_merged && bh_indices.len() == 1 {
                let idx = bh_indices[0];
                let vx = self.bodies[idx].vx;
                let vy = self.bodies[idx].vy;
                self.bodies[idx].x += vx * h;
                self.bodies[idx].y += vy * h;
            }
            return;
        }

        let (i1, i2) = (bh_indices[0], bh_indices[1]);
        let m1 = self.bodies[i1].rest_mass;
        let m2 = self.bodies[i2].rest_mass;
        let big_m = m1 + m2;
        let mu = (m1 * m2) / big_m;
        let mut cmx = (m1 * self.bodies[i1].x + m2 * self.bodies[i2].x) / big_m;
        let mut cmy = (m1 * self.bodies[i1].y + m2 * self.bodies[i2].y) / big_m;
        let cmvx = (m1 * self.bodies[i1].vx + m2 * self.bodies[i2].vx) / big_m;
        let cmvy = (m1 * self.bodies[i1].vy + m2 * self.bodies[i2].vy) / big_m;
        let g_c = self.g_const;
        let c = self.c;
        let gw_str = self.gw_strength;
        let contact = (self.bodies[i1].r_s + self.bodies[i2].r_s) * 1.08;

        let do_merge = |w: &mut Self, h_step: f64| {
            w.gw_merged = true;
            w.gw_freq = 0.0;
            w.gw_eccentricity = 0.0;
            let nx = cmx + cmvx * h_step;
            let ny = cmy + cmvy * h_step;
            w.bodies[i1].x = nx;
            w.bodies[i1].y = ny;
            w.bodies[i2].x = nx;
            w.bodies[i2].y = ny;
            w.bodies[i1].vx = cmvx;
            w.bodies[i1].vy = cmvy;
            w.bodies[i2].vx = 0.0;
            w.bodies[i2].vy = 0.0;
            let eta_sym = mu / big_m; // 0.25 for equal-mass, -> 0 for extreme mass ratio
            w.bodies[i1].rest_mass = big_m * (1.0 - 0.20 * eta_sym);
            let rs_new = 2.0 * g_c * w.bodies[i1].rest_mass / (c * c);
            w.bodies[i1].r_s = rs_new;
            w.bodies[i1].radius = rs_new;
            w.bodies[i2].alive = false;
        };

        let rx0 = self.bodies[i1].x - self.bodies[i2].x;
        let ry0 = self.bodies[i1].y - self.bodies[i2].y;
        if rx0.hypot(ry0) <= contact {
            do_merge(self, h);
            return;
        }

        let max_dt = 0.04 * contact / c;
        if h > max_dt {
            let parts = (h / max_dt) as usize + 1;
            let sub_h = h / parts as f64;
            for _ in 0..parts {
                self.substep_gr_binary_gw(sub_h);
            }
            return;
        }

        let vx0 = self.bodies[i1].vx - self.bodies[i2].vx;
        let vy0 = self.bodies[i1].vy - self.bodies[i2].vy;

        let (y_out, aborted) = integrate_dopri5(
            [rx0, ry0, vx0, vy0],
            h,
            DOPRI_RTOL,
            DOPRI_ATOL,
            256,
            |s| {
                let (rx, ry, vx, vy) = (s[0], s[1], s[2], s[3]);
                let r = rx.hypot(ry);
                if r < 1e-4 {
                    return [0.0; 4];
                }
                let gm_r = (g_c * big_m) / r;
                let gm_r3 = gm_r / (r * r);
                let l_rel = rx * vy - ry * vx;
                let gr_1pn = (3.0 * g_c * big_m * l_rel * l_rel) / (c * c * r.powi(5));
                let v2 = vx * vx + vy * vy;
                let rdot = (rx * vx + ry * vy) / r;
                let pref = gw_str * (8.0 / 5.0) * (g_c * g_c * big_m * mu) / (c.powi(5) * r.powi(3));
                let rad_r = pref * (3.0 * v2 + (17.0 / 3.0) * gm_r) * rdot / r;
                let rad_v = -pref * (v2 + 3.0 * gm_r);
                let ax = -(gm_r3 + gr_1pn) * rx + rad_r * rx + rad_v * vx;
                let ay = -(gm_r3 + gr_1pn) * ry + rad_r * ry + rad_v * vy;
                [vx, vy, ax, ay]
            },
            |s| s[0].hypot(s[1]) <= contact,
        );

        let (rx, ry, mut vx, mut vy) = (y_out[0], y_out[1], y_out[2], y_out[3]);
        let r_sep = rx.hypot(ry);
        if aborted || r_sep <= contact {
            do_merge(self, h);
            return;
        }

        for fraction in [m2 / big_m, -m1 / big_m] {
            let dx = fraction * vx;
            let dy = fraction * vy;
            let speed2 = (cmvx + dx).powi(2) + (cmvy + dy).powi(2);
            if speed2 >= c * c {
                let u2 = dx * dx + dy * dy;
                let dot = cmvx * dx + cmvy * dy;
                let margin = (c * c - cmvx * cmvx - cmvy * cmvy).max(0.0);
                let scale = ((dot * dot + u2 * margin).sqrt() - dot) / u2.max(1e-20);
                vx *= scale * 0.999;
                vy *= scale * 0.999;
            }
        }

        cmx += cmvx * h;
        cmy += cmvy * h;
        self.bodies[i1].x = cmx + (m2 / big_m) * rx;
        self.bodies[i1].y = cmy + (m2 / big_m) * ry;
        self.bodies[i2].x = cmx - (m1 / big_m) * rx;
        self.bodies[i2].y = cmy - (m1 / big_m) * ry;
        self.bodies[i1].vx = cmvx + (m2 / big_m) * vx;
        self.bodies[i1].vy = cmvy + (m2 / big_m) * vy;
        self.bodies[i2].vx = cmvx - (m1 / big_m) * vx;
        self.bodies[i2].vy = cmvy - (m1 / big_m) * vy;

        let l_spec = (rx * vy - ry * vx).abs();
        let omega = l_spec / (r_sep * r_sep).max(1e-4);
        self.gw_freq = omega / PI;

        // Exact linearized GR quadrupole strain h_+ ∝ (2G / c^4 D) * (I_xx'' - I_yy'')
        // where (I_xx'' - I_yy'') / 2 = mu * (vx^2 - vy^2 + rx * ax - ry * ay).
        let r_safe = r_sep.max(1e-4);
        let gm_r3 = (g_c * big_m) / (r_safe * r_safe * r_safe);
        let gr_1pn = (3.0 * g_c * big_m * l_spec * l_spec) / (c * c * r_safe.powi(5));
        let ax_q = -(gm_r3 + gr_1pn) * rx;
        let ay_q = -(gm_r3 + gr_1pn) * ry;
        let d2_q_diff = (vx * vx - vy * vy) + (rx * ax_q - ry * ay_q);
        // Normalized at fiducial face-on observer distance D = 1.25 * (2GM/c^2):
        // Equal-mass circular orbit gives |h_+| = 1.6 * v_orb^2, while properly scaling with eta = mu/M
        // and capturing exact eccentric periapsis quadrupole bursts!
        let eta_sym = mu / big_m;
        self.gw_strain_plus = (-3.2 * eta_sym * d2_q_diff / (c * c)).clamp(-2.5, 2.5);

        let e_orb = 0.5 * (vx * vx + vy * vy)
            - (g_c * big_m) / r_sep.max(1e-4)
            - (g_c * big_m * l_spec * l_spec) / (c * c * r_sep.max(1e-4).powi(3));
        let ecc2 = 1.0 + (2.0 * e_orb * l_spec * l_spec) / (g_c * big_m).powi(2);
        self.gw_eccentricity = ecc2.max(0.0).sqrt();
    }

    // ---------- 4. Special Relativity ----------

    fn substep_sr_kinematics(&mut self, h: f64) {
        let c = self.c;
        if c * h > 0.05 {
            let has_photons = !self.photons.is_empty();
            let min_radius = self
                .bodies
                .iter()
                .filter(|b| {
                    b.alive
                        && !b.decayed
                        && (b.collision_mode != "none" || (has_photons && b.role == "electron"))
                })
                .map(|b| b.radius)
                .fold(f64::INFINITY, f64::min);
            if c * h > min_radius {
                let parts = (c * h / min_radius) as usize + 1;
                let sub_h = h / parts as f64;
                for _ in 0..parts {
                    self.substep_sr_kinematics(sub_h);
                }
                return;
            }
        }

        let has_zones = !self.fields.is_empty();
        for i in 0..self.bodies.len() {
            if !self.bodies[i].alive || self.bodies[i].decayed || self.bodies[i].captured {
                continue;
            }
            if self.bodies[i].fixed {
                self.bodies[i].proper_time += h;
                self.bodies[i].gamma = 1.0;
                continue;
            }
            let (ex, ey, bz) = if has_zones {
                self.sample_em_at(self.bodies[i].x, self.bodies[i].y)
            } else {
                (self.electric_x, self.electric_y, self.magnetic_bz)
            };
            // Subdivide substep into 16 micro-steps when crossing a localized RelFieldZone boundary
            // so relativistic electric work Δ(γmc²) = q·E·L and cyclotron entry points stay ultra-accurate!
            if has_zones && self.bodies[i].decay_tau0 <= 0.0 && self.bodies[i].charge != 0.0 {
                let pred_x = self.bodies[i].x + self.bodies[i].vx * h;
                let pred_y = self.bodies[i].y + self.bodies[i].vy * h;
                let (ex2, ey2, bz2) = self.sample_em_at(pred_x, pred_y);
                if (ex - ex2).abs() > 1e-12 || (ey - ey2).abs() > 1e-12 || (bz - bz2).abs() > 1e-12 {
                    let micro_h = h / 16.0;
                    for _ in 0..16 {
                        let (mx, my, mbz) = self.sample_em_at(self.bodies[i].x, self.bodies[i].y);
                        Self::advance_sr_body(&mut self.bodies[i], micro_h, c, mx, my, mbz);
                    }
                    continue;
                }
            }
            let b = &mut self.bodies[i];
            if b.decay_tau0 <= 0.0 {
                Self::advance_sr_body(b, h, c, ex, ey, bz);
                continue;
            }
            let before = (
                b.x,
                b.y,
                b.vx,
                b.vy,
                b.ux,
                b.uy,
                b.gamma,
                b.proper_time,
                b.turnaround_done,
            );
            Self::advance_sr_body(b, h, c, ex, ey, bz);
            if b.proper_time >= b.decay_tau0 {
                let (mut lo, mut hi) = (0.0, h);
                for _ in 0..48 {
                    let mid = 0.5 * (lo + hi);
                    b.x = before.0;
                    b.y = before.1;
                    b.vx = before.2;
                    b.vy = before.3;
                    b.ux = before.4;
                    b.uy = before.5;
                    b.gamma = before.6;
                    b.proper_time = before.7;
                    b.turnaround_done = before.8;
                    Self::advance_sr_body(b, mid, c, ex, ey, bz);
                    if b.proper_time < b.decay_tau0 {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                b.proper_time = b.decay_tau0;
                b.decayed = true;
                b.set_sr_momentum_per_mass(0.0, 0.0, c);
                b.color = "#64748b".to_string();
            }
        }

        // SR Photons & Moving-Target Compton Scattering
        for ph in &mut self.photons {
            if ph.captured {
                continue;
            }
            ph.x += ph.kx * c * h;
            ph.y += ph.ky * c * h;
            if !ph.compton_done {
                for el in &mut self.bodies {
                    if el.role != "electron" || !el.alive || el.fixed || el.decayed || el.captured {
                        continue;
                    }
                    let hit_r = el.radius;
                    if (ph.x - el.x).hypot(ph.y - el.y) <= hit_r {
                        if ph.compton_scatter_deg.abs() < 1e-6 {
                            let rx_e = ph.x - el.x;
                            let ry_e = ph.y - el.y;
                            let b_signed = ry_e * ph.kx - rx_e * ph.ky;
                            let b_frac = (b_signed / hit_r.max(1e-4)).clamp(-0.95, 0.95);
                            let th_deg = (2.0 * b_frac.abs().acos()).to_degrees();
                            ph.compton_scatter_deg =
                                th_deg.clamp(25.0, 165.0) * if b_signed >= 0.0 { 1.0 } else { -1.0 };
                        }
                        Self::resolve_compton_scattering(ph, el, c);
                        break;
                    }
                }
            }
        }

        // Relativistic 4-Momentum Body-Body Collisions
        let n = self.bodies.len();
        for i in 0..n {
            if !self.bodies[i].alive
                || self.bodies[i].fixed
                || self.bodies[i].decayed
                || self.bodies[i].captured
                || self.bodies[i].collision_mode == "none"
            {
                continue;
            }
            for j in (i + 1)..n {
                if !self.bodies[j].alive
                    || self.bodies[j].fixed
                    || self.bodies[j].decayed
                    || self.bodies[j].captured
                    || self.bodies[j].collision_mode == "none"
                {
                    continue;
                }
                let dx = self.bodies[j].x - self.bodies[i].x;
                let dy = self.bodies[j].y - self.bodies[i].y;
                let r_sum = self.bodies[i].radius + self.bodies[j].radius;
                let d2 = dx * dx + dy * dy;
                if d2 > r_sum * r_sum || d2 < 1e-12 {
                    continue;
                }
                let d = d2.sqrt();
                let (nx, ny) = (dx / d, dy / d);
                if (self.bodies[j].vx - self.bodies[i].vx) * nx
                    + (self.bodies[j].vy - self.bodies[i].vy) * ny
                    >= 0.0
                {
                    continue;
                }
                let inel = self.bodies[i].collision_mode == "inelastic"
                    || self.bodies[j].collision_mode == "inelastic";
                let (left, right) = self.bodies.split_at_mut(j);
                if inel {
                    Self::resolve_sr_inelastic(&mut left[i], &mut right[0], c);
                } else {
                    Self::resolve_sr_elastic(&mut left[i], &mut right[0], nx, ny, c);
                }
            }
        }
    }

    fn advance_sr_body(
        b: &mut RelativisticBody,
        h: f64,
        c: f64,
        ex: f64,
        ey: f64,
        mag_bz: f64,
    ) {
        let qm = b.charge / b.rest_mass;
        let (mut ax, mut ay) = b.applied_force_per_mass().unwrap_or((0.0, 0.0));
        ax += qm * ex;
        ay += qm * ey;
        let bz = qm * mag_bz;
        let (ux, uy, g0) = b.sr_state(c);

        if bz != 0.0 || b.spring_k > 0.0 {
            // Exact relativistic Lorentz + Hookean spring ODE integrated via DOPRI5 (rtol=1e-13, atol=1e-14)!
            // Eliminates O(dt^2) Boris gyrofrequency & Larmor radius drift while preserving gamma to machine precision.
            let k = b.spring_k / b.rest_mass;
            let (sax, say, newton) = (b.spring_ax, b.spring_ay, b.newtonian_only);
            let (y_out, _) = integrate_dopri5(
                [b.x, b.y, ux, uy, 0.0],
                h,
                DOPRI_RTOL,
                DOPRI_ATOL,
                256,
                |s| {
                    let inv_g = if newton {
                        1.0
                    } else {
                        1.0 / hypot3(1.0, s[2] / c, s[3] / c)
                    };
                    let vx_s = s[2] * inv_g;
                    let vy_s = s[3] * inv_g;
                    [
                        vx_s,
                        vy_s,
                        ax - k * (s[0] - sax) + bz * vy_s,
                        ay - k * (s[1] - say) - bz * vx_s,
                        inv_g,
                    ]
                },
                |_| false,
            );
            b.x = y_out[0];
            b.y = y_out[1];
            b.proper_time += y_out[4];
            b.set_sr_momentum_per_mass(y_out[2], y_out[3], c);
        } else if ax != 0.0 || ay != 0.0 {
            // Exact closed-form analytical relativistic hyperbolic worldline!
            let a = ax.hypot(ay);
            let (nx, ny) = (ax / a, ay / a);
            let u0 = ux * nx + uy * ny;
            let ut = -ux * ny + uy * nx;
            let u1 = u0 + a * h;
            b.set_sr_momentum_per_mass(ux + ax * h, uy + ay * h, c);
            let g1 = b.gamma;
            let dtau = if b.newtonian_only {
                h
            } else if a * h > 0.95 * c * (g0 + g1) {
                let transverse = c.hypot(ut);
                (c / a) * ((u1 / transverse).asinh() - (u0 / transverse).asinh())
            } else {
                (2.0 * c / a) * (a * h / (c * (g0 + g1))).atanh()
            };
            let ds = h * (u0 + u1) / (g0 + g1);
            b.x += nx * ds - ny * ut * dtau;
            b.y += ny * ds + nx * ut * dtau;
            b.proper_time += dtau;
        } else {
            b.ux = ux;
            b.uy = uy;
            b.gamma = g0;
            if b.turnaround_dist > 0.0 && b.speed() > 0.0 {
                Self::advance_twin_trip(b, h);
            } else {
                b.x += b.vx * h;
                b.y += b.vy * h;
                b.proper_time += h / g0;
            }
        }
    }

    fn advance_twin_trip(b: &mut RelativisticBody, mut h: f64) {
        let [ox, oy] = b.turnaround_origin;
        let speed = b.speed();
        let mut distance = (b.x - ox).hypot(b.y - oy);
        if !b.turnaround_done {
            let outbound = ((b.turnaround_dist - distance) / speed).max(0.0);
            let dt = h.min(outbound);
            b.x += b.vx * dt;
            b.y += b.vy * dt;
            b.proper_time += dt / b.gamma;
            if h < outbound {
                return;
            }
            h -= dt;
            b.turnaround_done = true;
            b.vx = -b.vx;
            b.vy = -b.vy;
            b.ux = -b.ux;
            b.uy = -b.uy;
            distance = (b.x - ox).hypot(b.y - oy);
        }
        let inbound = distance / speed;
        let dt = h.min(inbound);
        b.proper_time += dt / b.gamma;
        if h < inbound {
            b.x += b.vx * dt;
            b.y += b.vy * dt;
        } else {
            b.x = ox;
            b.y = oy;
            b.vx = 0.0;
            b.vy = 0.0;
            b.ux = 0.0;
            b.uy = 0.0;
            b.gamma = 1.0;
            b.proper_time += h - dt;
        }
    }

    fn resolve_compton_scattering(ph: &mut RelativisticPhoton, el: &mut RelativisticBody, c: f64) {
        let c2 = c * c;
        let me = el.rest_mass;
        let eg = ph.energy;
        let th = ph.compton_scatter_deg.to_radians();
        let in_ang = ph.ky.atan2(ph.kx);
        let out_ang = in_ang + th;

        let ee = el.relativistic_energy(c);
        let (px, py) = el.relativistic_momentum(c);

        let energy_gap = |kx: f64, ky: f64| -> f64 {
            let projection = c * (px * kx + py * ky);
            if projection > ee * 0.5 {
                let transverse = c * (px * ky - py * kx);
                ((me * c2).powi(2) + transverse * transverse) / (ee + projection)
            } else {
                ee - projection
            }
        };

        let incoming = energy_gap(ph.kx, ph.ky);
        let (so, co) = out_ang.sin_cos();
        let outgoing = energy_gap(co, so);
        let eg_p = eg * incoming / (outgoing + 2.0 * eg * (0.5 * th).sin().powi(2));
        let (pg_x, pg_y) = ((eg / c) * ph.kx, (eg / c) * ph.ky);
        ph.kx = co;
        ph.ky = so;
        let (pg_px, pg_py) = ((eg_p / c) * co, (eg_p / c) * so);

        ph.obs_wavelength_nm = ph.wavelength_nm * (eg / eg_p);
        ph.energy = eg_p;
        ph.compton_done = true;

        let pe_x = px + pg_x - pg_px;
        let pe_y = py + pg_y - pg_py;
        el.set_sr_momentum_per_mass(pe_x / me, pe_y / me, c);
    }

    fn resolve_sr_inelastic(a: &mut RelativisticBody, b: &mut RelativisticBody, c: f64) {
        let c2 = c * c;
        let ea = a.relativistic_energy(c);
        let eb = b.relativistic_energy(c);
        let (pax, pay) = a.relativistic_momentum(c);
        let (pbx, pby) = b.relativistic_momentum(c);
        let et = ea + eb;
        let (pxt, pyt) = (pax + pbx, pay + pby);
        let m_rest = ((et * et) / (c2 * c2) - (pxt * pxt + pyt * pyt) / c2).max(1e-9).sqrt();
        a.rest_mass = m_rest;
        a.set_sr_momentum_per_mass(pxt / m_rest, pyt / m_rest, c);
        a.x = (ea * a.x + eb * b.x) / et;
        a.y = (ea * a.y + eb * b.y) / et;
        a.radius = a.radius.max(b.radius) * 1.28;
        a.force_x += b.force_x;
        a.force_y += b.force_y;
        a.color = "#f5a623".to_string();
        b.alive = false;
    }

    fn resolve_sr_elastic(
        a: &mut RelativisticBody,
        b: &mut RelativisticBody,
        nx: f64,
        ny: f64,
        c: f64,
    ) {
        let ea = a.relativistic_energy(c);
        let eb = b.relativistic_energy(c);
        let (pax, pay) = a.relativistic_momentum(c);
        let (pbx, pby) = b.relativistic_momentum(c);
        let et = ea + eb;
        let bx_cm = (pax + pbx) * c / et;
        let by_cm = (pay + pby) * c / et;
        let g_cm = 1.0 / (1.0 - bx_cm * bx_cm - by_cm * by_cm).max(1e-9).sqrt();

        let boost = |e: f64, px: f64, py: f64, bx: f64, by: f64, g: f64| -> (f64, f64, f64) {
            let bm2 = bx * bx + by * by;
            if bm2 < 1e-14 {
                return (e, px, py);
            }
            let bdp = bx * px + by * py;
            let e_p = g * (e - c * bdp);
            let fac = ((g - 1.0) / bm2) * bdp - (g * e) / c;
            (e_p, px + fac * bx, py + fac * by)
        };

        let (ea_cm, pax_cm, pay_cm) = boost(ea, pax, pay, bx_cm, by_cm, g_cm);
        let (eb_cm, _, _) = boost(eb, pbx, pby, bx_cm, by_cm, g_cm);
        let p_dot_n = pax_cm * nx + pay_cm * ny;
        if p_dot_n <= 0.0 {
            return;
        }
        let pax_n = pax_cm - 2.0 * p_dot_n * nx;
        let pay_n = pay_cm - 2.0 * p_dot_n * ny;
        let (_, pax_f, pay_f) = boost(ea_cm, pax_n, pay_n, -bx_cm, -by_cm, g_cm);
        let (_, pbx_f, pby_f) = boost(eb_cm, -pax_n, -pay_n, -bx_cm, -by_cm, g_cm);
        a.set_sr_momentum_per_mass(pax_f / a.rest_mass, pay_f / a.rest_mass, c);
        b.set_sr_momentum_per_mass(pbx_f / b.rest_mass, pby_f / b.rest_mass, c);
    }

    // ---------- 5. Ultra-High-Precision DOPRI5 Curved FLRW Cosmology ----------

    pub fn cosmology_finished(&self) -> bool {
        (self.scale_factor_a <= MIN_SCALE && self.a_dot == 0.0) || self.scale_factor_a >= MAX_SCALE
    }

    pub fn cosmology_c(&self) -> f64 {
        if self.length_unit == "Gpc" && self.time_unit == "Gyr" {
            let metres_per_parsec = 149_597_870_700.0 * 648_000.0 / PI;
            299_792_458.0 * (365.25 * 86_400.0) / metres_per_parsec
        } else {
            self.c
        }
    }

    pub fn cosmology_rate2(a: f64, omega_m: f64, omega_lambda: f64) -> f64 {
        if a <= 0.0 {
            return f64::NEG_INFINITY;
        }
        omega_m / a + (1.0 - omega_m - omega_lambda) + omega_lambda * a * a
    }

    pub fn sync_cosmology(&mut self, contracting: Option<bool>) -> bool {
        let a = self.scale_factor_a;
        if a <= 0.0 || self.hubble_h0 <= 0.0 {
            return false;
        }
        let rate2 = Self::cosmology_rate2(a, self.omega_m, self.omega_lambda);
        if !rate2.is_finite() || rate2 < -1e-12 {
            return false;
        }
        let is_contracting = contracting.unwrap_or(self.a_dot < 0.0);
        self.omega_k = 1.0 - self.omega_m - self.omega_lambda;
        self.a_dot = (if is_contracting { -1.0 } else { 1.0 })
            * self.hubble_h0
            * rate2.max(0.0).sqrt();
        self.update_cosmology_outputs();
        true
    }

    pub fn update_cosmology_outputs(&mut self) {
        let a = self.scale_factor_a;
        self.hubble_h = self.a_dot / a;
        if self.hubble_h != 0.0 {
            let ratio = self.hubble_h0 / self.hubble_h;
            self.decel_q = ratio * ratio * (0.5 * self.omega_m / (a * a * a) - self.omega_lambda);
        } else {
            self.decel_q = 0.0;
        }
        let hubble_over_c = self.hubble_h / self.cosmology_c();
        for b in &mut self.bodies {
            if b.role == "galaxy" {
                b.x = a * b.comoving_x;
                b.y = a * b.comoving_y;
                b.vx = self.hubble_h * b.x;
                b.vy = self.hubble_h * b.y;
                b.redshift_z = hubble_over_c * b.x.hypot(b.y);
            }
        }
    }

    fn substep_cosmology_flrw(&mut self, h: f64) {
        if self.cosmology_finished() {
            return;
        }
        let h0_2 = self.hubble_h0 * self.hubble_h0;
        let om = self.omega_m;
        let ol = self.omega_lambda;

        let (y_out, _) = integrate_dopri5(
            [self.scale_factor_a, self.a_dot],
            h,
            DOPRI_RTOL,
            DOPRI_ATOL,
            256,
            |s| {
                let av = s[0].max(1e-6);
                [s[1], h0_2 * (-0.5 * om / (av * av) + ol * av)]
            },
            |s| (s[0] <= MIN_SCALE && s[1] < 0.0) || s[0] >= MAX_SCALE,
        );
        self.scale_factor_a = y_out[0];
        self.a_dot = y_out[1];
        if self.scale_factor_a <= MIN_SCALE && self.a_dot < 0.0 {
            self.scale_factor_a = MIN_SCALE;
            self.a_dot = 0.0;
        } else if self.scale_factor_a >= MAX_SCALE {
            self.a_dot *= MAX_SCALE / self.scale_factor_a;
            self.scale_factor_a = MAX_SCALE;
        }
    }

    // ==================== TELEMETRY, HISTORY & SERIALIZATION ====================

    pub fn compute_rel_telemetry(&self, selected_body_id: Option<u64>) -> RelTelemetry {
        let c = self.c;
        let mut total_e = 0.0;
        let mut total_rest = 0.0;
        let mut total_px = 0.0;
        let mut total_py = 0.0;
        let mut max_beta = 0.0_f64;
        let mut max_gamma = 1.0_f64;

        let mode = self.effective_physics_mode();
        let bh_params = self.primary_bh_params();

        for b in &self.bodies {
            if !b.alive || b.role == "galaxy" || (b.role == "black_hole" && b.fixed) {
                continue;
            }
            if mode == "gr_kerr" && !b.fixed {
                total_e += b.gr_energy;
                total_rest += b.rest_mass * c * c;
            } else if mode == "gr_schwarzschild" && !b.fixed && !b.newtonian_only {
                let (bh_x, bh_y, r_s) = bh_params
                    .map(|(x, y, rs, _)| (x, y, rs))
                    .unwrap_or((0.0, 0.0, 1.0));
                let dx = b.x - bh_x;
                let dy = b.y - bh_y;
                let r = dx.hypot(dy).max(r_s * 1.01);
                let f_r = (1.0 - r_s / r).max(1e-4);
                let l_ang = dx * b.uy - dy * b.ux;
                let ur = (dx * b.ux + dy * b.uy) / r;
                let e_gr = (ur * ur + f_r * (c * c + l_ang * l_ang / (r * r))).max(0.0).sqrt();
                total_e += b.rest_mass * e_gr;
                total_rest += b.rest_mass * c * c;
            } else if !b.newtonian_only {
                let mut e_b = b.relativistic_energy(c);
                if b.spring_k > 0.0 {
                    e_b += 0.5
                        * b.spring_k
                        * ((b.x - b.spring_ax).powi(2) + (b.y - b.spring_ay).powi(2));
                }
                total_e += e_b;
                total_rest += b.rest_mass * c * c;
                let (px, py) = b.relativistic_momentum(c);
                total_px += px;
                total_py += py;
            }
            if b.newtonian_only {
                continue;
            }
            let beta = b.speed() / c;
            max_beta = max_beta.max(beta);
            max_gamma = max_gamma.max(b.gamma);
        }

        if mode == "sr_kinematics" {
            for ph in &self.photons {
                if !ph.captured {
                    total_e += ph.energy;
                    total_px += (ph.energy / c) * ph.kx;
                    total_py += (ph.energy / c) * ph.ky;
                }
            }
        }

        let target = selected_body_id
            .and_then(|id| self.get_body_by_id(id))
            .or_else(|| {
                self.bodies
                    .iter()
                    .find(|b| b.alive && !b.fixed && b.role != "black_hole")
            })
            .or_else(|| self.bodies.first());

        RelTelemetry {
            total_e,
            rest_e: total_rest,
            kinetic_e: total_e - total_rest,
            px: total_px,
            py: total_py,
            max_beta,
            max_gamma,
            target_beta: target.map(|t| t.speed() / c).unwrap_or(0.0),
            target_gamma: target.map(|t| t.gamma).unwrap_or(1.0),
            target_tau: target.map(|t| t.proper_time).unwrap_or(self.time),
            target_z: target.map(|t| t.redshift_z).unwrap_or(0.0),
            gw_strain: self.gw_strain_plus,
            gw_freq: self.gw_freq,
            gw_ecc: self.gw_eccentricity,
            scale_a: self.scale_factor_a,
            hubble_h: self.hubble_h,
            decel_q: self.decel_q,
        }
    }

    pub fn capture_authored_state(&mut self) {
        if self.gw_merged
            && self
                .bodies
                .iter()
                .filter(|b| b.alive && b.role == "black_hole")
                .count()
                != 1
        {
            self.gw_merged = false;
        }
        let mode = self.effective_physics_mode().to_string();
        let c = self.c;
        for b in &mut self.bodies {
            b.trail = if b.fixed || b.role == "galaxy" {
                Vec::new()
            } else {
                vec![(b.x, b.y)]
            };
            if mode == "sr_kinematics" {
                b.redshift_z = 0.0;
                if !b.newtonian_only && b.speed() >= c {
                    let scale = 0.999999 * c / b.speed();
                    b.vx *= scale;
                    b.vy *= scale;
                }
                if b.fixed {
                    b.ux = 0.0;
                    b.uy = 0.0;
                    b.gamma = 1.0;
                } else {
                    let (ux, uy, g) = b.sr_state(c);
                    b.ux = ux;
                    b.uy = uy;
                    b.gamma = g;
                }
            }
        }
        for ph in &mut self.photons {
            if mode == "sr_kinematics" || ph.flat_reference {
                let norm = ph.kx.hypot(ph.ky);
                if norm > 0.0 && (norm - 1.0).abs() > 1e-14 {
                    ph.kx /= norm;
                    ph.ky /= norm;
                }
                if !ph.compton_done {
                    ph.obs_wavelength_nm = ph.wavelength_nm;
                }
            }
            ph.trail = vec![(ph.x, ph.y)];
        }
        self.time = 0.0;
        self.history.clear();
        self.future_bodies.clear();
        self.initial_energy = self.compute_rel_telemetry(None).total_e;
        self.authored_snapshot = Some(self.serialize_scene());
        self.record_history_frame();
    }

    pub fn restore_authored_state(&mut self) {
        if let Some(snap) = self.authored_snapshot.clone() {
            self.load_scene_data(&snap);
            self.authored_snapshot = Some(snap);
            self.record_history_frame();
        }
    }

    pub fn record_history_frame(&mut self) {
        let frame = RelHistoryFrame {
            time: self.time,
            scale_a: self.scale_factor_a,
            a_dot: self.a_dot,
            hubble_h: self.hubble_h,
            decel_q: self.decel_q,
            gw_strain: self.gw_strain_plus,
            gw_freq: self.gw_freq,
            gw_ecc: self.gw_eccentricity,
            gw_merged: self.gw_merged,
            bodies: self
                .bodies
                .iter()
                .map(|b| RelBodySnap {
                    id: b.id,
                    x: b.x,
                    y: b.y,
                    vx: b.vx,
                    vy: b.vy,
                    ux: b.ux,
                    uy: b.uy,
                    proper_time: b.proper_time,
                    gamma: b.gamma,
                    redshift_z: b.redshift_z,
                    captured: b.captured,
                    alive: b.alive,
                    rest_mass: b.rest_mass,
                    r_s: b.r_s,
                    radius: b.radius,
                    turnaround_done: b.turnaround_done,
                    kerr_r: b.kerr_r,
                    kerr_phi: b.kerr_phi,
                    kerr_ur: b.kerr_ur,
                    gr_energy: b.gr_energy,
                    gr_ang_mom: b.gr_ang_mom,
                    penrose_done: b.penrose_done,
                    decayed: b.decayed,
                    color: b.color.clone(),
                    force_x: b.force_x,
                    force_y: b.force_y,
                    trail_tip: b.trail.last().copied(),
                })
                .collect(),
            photons: self
                .photons
                .iter()
                .map(|ph| RelPhotonSnap {
                    id: ph.id,
                    x: ph.x,
                    y: ph.y,
                    kx: ph.kx,
                    ky: ph.ky,
                    obs_wavelength_nm: ph.obs_wavelength_nm,
                    captured: ph.captured,
                    energy: ph.energy,
                    compton_done: ph.compton_done,
                    compton_scatter_deg: ph.compton_scatter_deg,
                    trail_tip: ph.trail.last().copied(),
                })
                .collect(),
        };
        self.history.push(frame);
        if self.history.len() > self.max_history_frames {
            let excess = self.history.len() - self.max_history_frames;
            self.history.drain(0..excess);
        }
        self.history_index = (self.history.len() as isize) - 1;
    }

    pub fn scrub_to_history_index(&mut self, idx: usize) {
        if idx >= self.history.len() {
            return;
        }
        let fr = self.history[idx].clone();
        self.history_index = idx as isize;
        self.time = fr.time;
        self.scale_factor_a = fr.scale_a;
        self.a_dot = fr.a_dot;
        self.hubble_h = fr.hubble_h;
        self.decel_q = fr.decel_q;
        self.gw_strain_plus = fr.gw_strain;
        self.gw_freq = fr.gw_freq;
        self.gw_eccentricity = fr.gw_ecc;
        self.gw_merged = fr.gw_merged;

        let mut available: HashMap<u64, RelativisticBody> = std::mem::take(&mut self.future_bodies);
        for b in self.bodies.drain(..) {
            available.insert(b.id, b);
        }
        for sn in &fr.bodies {
            if let Some(mut b) = available.remove(&sn.id) {
                b.x = sn.x;
                b.y = sn.y;
                b.vx = sn.vx;
                b.vy = sn.vy;
                b.ux = sn.ux;
                b.uy = sn.uy;
                b.proper_time = sn.proper_time;
                b.gamma = sn.gamma;
                b.redshift_z = sn.redshift_z;
                b.captured = sn.captured;
                b.alive = sn.alive;
                b.rest_mass = sn.rest_mass;
                b.r_s = sn.r_s;
                b.radius = sn.radius;
                b.turnaround_done = sn.turnaround_done;
                b.kerr_r = sn.kerr_r;
                b.kerr_phi = sn.kerr_phi;
                b.kerr_ur = sn.kerr_ur;
                b.gr_energy = sn.gr_energy;
                b.gr_ang_mom = sn.gr_ang_mom;
                b.penrose_done = sn.penrose_done;
                b.decayed = sn.decayed;
                b.color = sn.color.clone();
                b.force_x = sn.force_x;
                b.force_y = sn.force_y;
                b.trail.clear();
                self.bodies.push(b);
            }
        }
        self.future_bodies = available;

        for sn in &fr.photons {
            if let Some(ph) = self.photons.iter_mut().find(|p| p.id == sn.id) {
                ph.x = sn.x;
                ph.y = sn.y;
                ph.kx = sn.kx;
                ph.ky = sn.ky;
                ph.obs_wavelength_nm = sn.obs_wavelength_nm;
                ph.captured = sn.captured;
                ph.energy = sn.energy;
                ph.compton_done = sn.compton_done;
                ph.compton_scatter_deg = sn.compton_scatter_deg;
                ph.trail.clear();
            }
        }

        // Reconstruct trails via reverse scan
        let cap = self.max_trail_length.max(80);
        for b in &mut self.bodies {
            if b.fixed || b.role == "galaxy" {
                continue;
            }
            let limit = cap.min(b.max_trail.max(2));
            for i in (0..=idx).rev() {
                if let Some(sn) = self.history[i].bodies.iter().find(|s| s.id == b.id) {
                    if let Some(pt) = sn.trail_tip {
                        if b.trail.last().copied() != Some(pt) {
                            b.trail.push(pt);
                            if b.trail.len() >= limit {
                                break;
                            }
                        }
                    }
                }
            }
            b.trail.reverse();
        }
        for ph in &mut self.photons {
            let limit = ph.max_trail.max(2);
            for i in (0..=idx).rev() {
                if let Some(sn) = self.history[i].photons.iter().find(|s| s.id == ph.id) {
                    if let Some(pt) = sn.trail_tip {
                        if ph.trail.last().copied() != Some(pt) {
                            ph.trail.push(pt);
                            if ph.trail.len() >= limit {
                                break;
                            }
                        }
                    }
                }
            }
            ph.trail.reverse();
        }
    }

    pub fn serialize_scene(&self) -> RelSceneData {
        RelSceneData {
            app: "Physics Origin".to_string(),
            realm: "relativity".to_string(),
            version: 3,
            time: self.time,
            physics_mode: self.physics_mode.clone(),
            c: self.c,
            g_const: self.g_const,
            length_unit: self.length_unit.clone(),
            time_unit: self.time_unit.clone(),
            electric_x: self.electric_x,
            electric_y: self.electric_y,
            magnetic_bz: self.magnetic_bz,
            gw_strength: self.gw_strength,
            gw_merged: self.gw_merged,
            gw_freq: self.gw_freq,
            gw_strain_plus: self.gw_strain_plus,
            gw_eccentricity: self.gw_eccentricity,
            scale_factor_a: self.scale_factor_a,
            hubble_h: self.hubble_h,
            decel_q: self.decel_q,
            a_dot: self.a_dot,
            hubble_h0: self.hubble_h0,
            omega_m: self.omega_m,
            omega_lambda: self.omega_lambda,
            omega_k: self.omega_k,
            substeps: self.substeps,
            time_scale: self.time_scale,
            bodies: self.bodies.clone(),
            photons: self.photons.clone(),
            fields: self.fields.clone(),
            probes: self.probes.clone(),
        }
    }

    pub fn load_scene_data(&mut self, data: &RelSceneData) {
        self.clear();
        self.time = data.time;
        self.physics_mode = data.physics_mode.clone();
        self.c = data.c;
        self.g_const = data.g_const;
        self.length_unit = data.length_unit.clone();
        self.time_unit = data.time_unit.clone();
        self.electric_x = data.electric_x;
        self.electric_y = data.electric_y;
        self.magnetic_bz = data.magnetic_bz;
        self.gw_strength = data.gw_strength;
        self.gw_merged = data.gw_merged;
        self.gw_freq = data.gw_freq;
        self.gw_strain_plus = data.gw_strain_plus;
        self.gw_eccentricity = data.gw_eccentricity;
        self.scale_factor_a = data.scale_factor_a;
        self.hubble_h = data.hubble_h;
        self.decel_q = data.decel_q;
        self.a_dot = data.a_dot;
        self.hubble_h0 = data.hubble_h0;
        self.omega_m = data.omega_m;
        self.omega_lambda = data.omega_lambda;
        self.omega_k = if data.omega_k != 0.0 || (data.omega_m + data.omega_lambda - 1.0).abs() < 1e-12 {
            data.omega_k
        } else {
            1.0 - data.omega_m - data.omega_lambda
        };
        self.substeps = data.substeps;
        self.time_scale = data.time_scale;
        for b in &data.bodies {
            self.add_body_raw(b.clone());
        }
        for ph in &data.photons {
            self.add_photon_raw(ph.clone());
        }
        for fz in &data.fields {
            self.add_field(fz.clone());
        }
        for pr in &data.probes {
            self.add_probe(pr.clone());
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

    pub fn from_json_str(&mut self, raw: &str) -> Result<(), serde_json::Error> {
        let data: RelSceneData = serde_json::from_str(raw)?;
        self.load_scene_data(&data);
        Ok(())
    }
}
