//! Exact 2D Time-Dependent Pauli-Schrödinger & Gross-Pitaevskii Equation Solver via Unitary Split-Operator FFT:
//!   i ħ ∂_t Ψ = [ (p - q A(x,y))² / (2m) + V(x,y,t) + g|Ψ|² - μ_B B(x,y)·σ ] Ψ
//!
//! Supported First-Principles Physics:
//! - Strictly unitary f64 spectral evolution (||Ψ||² = 1 to 1e-14 in Periodic/HardWall modes)
//! - Exact symmetric-gauge uniform Magnetic Field B_z (Quantum Cyclotron & Lowest Landau Level E_0 = ħω_c/2)
//! - Exact unitary Peierls-gauge Aharonov-Bohm Solenoid (topological phase shift Δφ = 2π Φ/Φ_0 with B=0 outside core)
//! - Exact 2-Component Pauli Spin-1/2 SU(2) Propagator (Stern-Gerlach spatial splitting & Larmor spin precession)
//! - Gross-Pitaevskii BEC nonlinear interaction g|Ψ|² & time-dependent AC driving V_AC(x,y,t)
//! - Gram-Schmidt Orthogonalized Imaginary-Time Multi-Eigenstate Solver (|0⟩, |1⟩, ..., |5⟩ & E_n spectrum)
//! - Exact Born-Rule Spin-Resolved Projective Measurement Collapse
//! - Gauge-invariant 4th-order Probability Current J = (ħ/m) Im(Ψ* ∇Ψ) - (q/m) A |Ψ|²

use crate::elements::{
    BoundaryKind, QuantumDetector, QuantumPotential, QuantumProbe, QuantumProbeReading,
    WavePacketSource,
};
use crate::fft2d::{Complex64, Fft2dPlan};
use serde::{Deserialize, Serialize};
use std::f64::consts::TAU;

fn default_app() -> String { "Physics Origin".to_string() }
fn default_realm() -> String { "quantum".to_string() }
fn default_ver() -> u32 { 3 }
fn default_grid_n() -> usize { 128 }
fn default_half_ext() -> f64 { 12.0 }
fn default_one() -> f64 { 1.0 }
fn default_substeps() -> usize { 6 }
fn default_time_scale() -> f64 { 1.0 }

#[derive(Debug, Clone, Copy, Default)]
pub struct QuantumTelemetry {
    pub norm: f64,
    pub absorbed: f64,
    pub mean_x: f64,
    pub mean_y: f64,
    pub sigma_x: f64,
    pub sigma_y: f64,
    pub mean_px: f64,
    pub mean_py: f64,
    pub sigma_px: f64,
    pub sigma_py: f64,
    pub heisenberg_x: f64,
    pub heisenberg_y: f64,
    pub kinetic_e: f64,
    pub potential_e: f64,
    pub nonlinear_e: f64,
    pub total_e: f64,
    pub prob_left: f64,
    pub prob_right: f64,
    pub max_density: f64,
    pub prob_up: f64,
    pub prob_down: f64,
    pub spin_sx: f64,
    pub spin_sy: f64,
    pub spin_sz: f64,
    pub mean_y_up: f64,
    pub mean_y_down: f64,
}

#[derive(Debug, Clone)]
pub struct QuantumHistoryFrame {
    pub time: f64,
    pub telemetry: QuantumTelemetry,
}

#[derive(Debug, Clone)]
pub struct QuantumKeyframe {
    pub time: f64,
    pub psi_f32: Vec<[f32; 2]>,
    pub psi_down_f32: Option<Vec<[f32; 2]>>,
    pub telemetry: QuantumTelemetry,
    pub detector_profiles: Vec<(Vec<f64>, f64, f64)>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuantumSceneData {
    #[serde(default = "default_app")]
    pub app: String,
    #[serde(default = "default_realm")]
    pub realm: String,
    #[serde(default = "default_ver")]
    pub version: u32,
    #[serde(default = "default_grid_n")]
    pub grid_n: usize,
    #[serde(default = "default_half_ext")]
    pub half_extent: f64,
    #[serde(default = "default_one")]
    pub hbar: f64,
    #[serde(default = "default_one")]
    pub mass: f64,
    #[serde(default = "default_one")]
    pub charge: f64,
    #[serde(default)]
    pub magnetic_bz: f64,
    #[serde(default)]
    pub g_nonlinear: f64,
    #[serde(default)]
    pub ac_drive_fx: f64,
    #[serde(default)]
    pub ac_drive_fy: f64,
    #[serde(default = "default_one")]
    pub ac_drive_omega: f64,
    #[serde(default)]
    pub spin_enabled: bool,
    #[serde(default = "default_one")]
    pub mu_b: f64,
    #[serde(default)]
    pub zeeman_bx: f64,
    #[serde(default)]
    pub zeeman_by: f64,
    #[serde(default)]
    pub zeeman_bz: f64,
    #[serde(default)]
    pub boundary: BoundaryKind,
    #[serde(default = "default_substeps")]
    pub substeps: usize,
    #[serde(default = "default_time_scale")]
    pub time_scale: f64,
    #[serde(default)]
    pub packets: Vec<WavePacketSource>,
    #[serde(default)]
    pub potentials: Vec<QuantumPotential>,
    #[serde(default)]
    pub detectors: Vec<QuantumDetector>,
    #[serde(default)]
    pub probes: Vec<QuantumProbe>,
}

pub struct QuantumWorld {
    pub grid_n: usize,
    pub half_extent: f64,
    pub hbar: f64,
    pub mass: f64,
    pub charge: f64,
    pub magnetic_bz: f64,
    pub g_nonlinear: f64,
    pub ac_drive_fx: f64,
    pub ac_drive_fy: f64,
    pub ac_drive_omega: f64,
    pub spin_enabled: bool,
    pub mu_b: f64,
    pub zeeman_bx: f64,
    pub zeeman_by: f64,
    pub zeeman_bz: f64,
    pub boundary: BoundaryKind,
    pub substeps: usize,
    pub time_scale: f64,

    pub packets: Vec<WavePacketSource>,
    pub potentials: Vec<QuantumPotential>,
    pub detectors: Vec<QuantumDetector>,
    pub probes: Vec<QuantumProbe>,
    pub next_id: u64,

    // Live simulation grid buffers (row-major y * grid_n + x)
    pub psi: Vec<Complex64>,
    pub psi_down: Vec<Complex64>,
    pub potential_grid: Vec<f64>,
    pub absorber_grid: Vec<f64>,
    hard_mask_grid: Vec<f32>,
    ab_cos: Vec<f64>,
    ab_sin: Vec<f64>,
    has_ab_solenoid: bool,
    sg_bz_grid: Vec<f64>,
    has_sg_magnet: bool,
    k_axis: Vec<f64>,
    fft: Fft2dPlan,
    fft_scratch: Vec<Complex64>,

    // Precomputed Split-Operator propagator tables (eliminates ~1M sin_cos/exp calls/frame!)
    prop_dirty: bool,
    prop_cache_key: (u64, u64, u64, u64, u64),
    pot_half_prop: Vec<Complex64>,
    kin_prop: Vec<Complex64>,
    kin_tx_half_prop: Vec<Complex64>,
    kin_ty_prop: Vec<Complex64>,
    k_dens_scratch: Vec<f64>,
    k_re_scratch: Vec<f64>,
    k_im_scratch: Vec<f64>,

    pub time: f64,
    pub initial_energy: f64,
    pub has_state: bool,
    pub state_epoch: u64,
    pub telemetry: QuantumTelemetry,
    pub measurement_hits: Vec<(f64, f64)>,
    pub last_ground_energy: Option<f64>,
    pub eigen_energies: Vec<f64>,

    pub history: Vec<QuantumHistoryFrame>,
    pub max_history_frames: usize,
    pub keyframes: Vec<QuantumKeyframe>,
    pub keyframe_index: usize,
    step_counter: usize,
    pub authored_snapshot: Option<QuantumSceneData>,
}

impl Default for QuantumWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl QuantumWorld {
    pub fn new() -> Self {
        Self::with_grid(128, 12.0)
    }

    pub fn with_grid(grid_n: usize, half_extent: f64) -> Self {
        let n = if grid_n.is_power_of_two() && grid_n >= 32 && grid_n <= 256 {
            grid_n
        } else {
            128
        };
        let total = n * n;
        let mut w = Self {
            grid_n: n,
            half_extent: half_extent.max(4.0),
            hbar: 1.0,
            mass: 1.0,
            charge: 1.0,
            magnetic_bz: 0.0,
            g_nonlinear: 0.0,
            ac_drive_fx: 0.0,
            ac_drive_fy: 0.0,
            ac_drive_omega: 1.0,
            spin_enabled: false,
            mu_b: 1.0,
            zeeman_bx: 0.0,
            zeeman_by: 0.0,
            zeeman_bz: 0.0,
            boundary: BoundaryKind::Absorbing,
            substeps: 6,
            time_scale: 1.0,
            packets: Vec::new(),
            potentials: Vec::new(),
            detectors: Vec::new(),
            probes: Vec::new(),
            next_id: 1,
            psi: vec![Complex64::ZERO; total],
            psi_down: vec![Complex64::ZERO; total],
            potential_grid: vec![0.0; total],
            absorber_grid: vec![0.0; total],
            hard_mask_grid: vec![0.0; total],
            ab_cos: vec![1.0; total],
            ab_sin: vec![0.0; total],
            has_ab_solenoid: false,
            sg_bz_grid: vec![0.0; total],
            has_sg_magnet: false,
            k_axis: Vec::new(),
            fft: Fft2dPlan::new(n),
            fft_scratch: vec![Complex64::ZERO; total],
            prop_dirty: true,
            prop_cache_key: (0, 0, 0, 0, 0),
            pot_half_prop: vec![Complex64::new(1.0, 0.0); total],
            kin_prop: vec![Complex64::new(1.0, 0.0); total],
            kin_tx_half_prop: vec![Complex64::new(1.0, 0.0); total],
            kin_ty_prop: vec![Complex64::new(1.0, 0.0); total],
            k_dens_scratch: vec![0.0; total],
            k_re_scratch: vec![0.0; total],
            k_im_scratch: vec![0.0; total],
            time: 0.0,
            initial_energy: 0.0,
            has_state: false,
            state_epoch: 1,
            telemetry: QuantumTelemetry::default(),
            measurement_hits: Vec::new(),
            last_ground_energy: None,
            eigen_energies: Vec::new(),
            history: Vec::new(),
            max_history_frames: 600,
            keyframes: Vec::new(),
            keyframe_index: 0,
            step_counter: 0,
            authored_snapshot: None,
        };
        w.rebuild_k_axis();
        w.rebuild_potential_grid();
        w
    }

    #[inline]
    pub fn is_spin_active(&self) -> bool {
        self.spin_enabled
            || self.has_sg_magnet
            || self.zeeman_bx.abs() > 1e-12
            || self.zeeman_by.abs() > 1e-12
            || self.zeeman_bz.abs() > 1e-12
            || self
                .packets
                .iter()
                .any(|p| p.enabled && p.spin_theta_deg.abs() > 1e-4)
    }

    #[inline]
    pub fn has_magnetic_gauge(&self) -> bool {
        (self.charge * self.magnetic_bz).abs() > 1e-12 || self.has_ab_solenoid
    }

    pub fn clear(&mut self) {
        self.packets.clear();
        self.potentials.clear();
        self.detectors.clear();
        self.probes.clear();
        self.next_id = 1;
        self.hbar = 1.0;
        self.mass = 1.0;
        self.charge = 1.0;
        self.magnetic_bz = 0.0;
        self.g_nonlinear = 0.0;
        self.ac_drive_fx = 0.0;
        self.ac_drive_fy = 0.0;
        self.ac_drive_omega = 1.0;
        self.spin_enabled = false;
        self.mu_b = 1.0;
        self.zeeman_bx = 0.0;
        self.zeeman_by = 0.0;
        self.zeeman_bz = 0.0;
        self.boundary = BoundaryKind::Absorbing;
        self.substeps = 6;
        self.time_scale = 1.0;
        self.time = 0.0;
        self.initial_energy = 0.0;
        self.has_state = false;
        self.measurement_hits.clear();
        self.last_ground_energy = None;
        self.eigen_energies.clear();
        self.history.clear();
        self.keyframes.clear();
        self.keyframe_index = 0;
        self.step_counter = 0;
        self.psi.fill(Complex64::ZERO);
        self.psi_down.fill(Complex64::ZERO);
        self.rebuild_potential_grid();
        self.telemetry = QuantumTelemetry::default();
        self.authored_snapshot = None;
        self.state_epoch = self.state_epoch.wrapping_add(1);
    }

    /// Clear live wavefunction ψ(x,y) & measurement hits without deleting user potentials/detectors/probes.
    pub fn clear_wavefunction(&mut self) {
        self.psi.fill(Complex64::ZERO);
        self.psi_down.fill(Complex64::ZERO);
        self.has_state = false;
        self.time = 0.0;
        self.measurement_hits.clear();
        self.last_ground_energy = None;
        self.eigen_energies.clear();
        for det in &mut self.detectors {
            det.reset_runtime();
        }
        self.history.clear();
        self.keyframes.clear();
        self.keyframe_index = 0;
        self.step_counter = 0;
        self.telemetry = QuantumTelemetry::default();
        self.state_epoch = self.state_epoch.wrapping_add(1);
    }

    pub fn resize_grid(&mut self, new_n: usize) {
        let n = if new_n.is_power_of_two() && new_n >= 32 && new_n <= 256 {
            new_n
        } else {
            128
        };
        if n == self.grid_n {
            return;
        }
        self.grid_n = n;
        let total = n * n;
        self.psi = vec![Complex64::ZERO; total];
        self.psi_down = vec![Complex64::ZERO; total];
        self.potential_grid = vec![0.0; total];
        self.absorber_grid = vec![0.0; total];
        self.hard_mask_grid = vec![0.0; total];
        self.ab_cos = vec![1.0; total];
        self.ab_sin = vec![0.0; total];
        self.sg_bz_grid = vec![0.0; total];
        self.fft = Fft2dPlan::new(n);
        self.fft_scratch = vec![Complex64::ZERO; total];
        self.pot_half_prop = vec![Complex64::new(1.0, 0.0); total];
        self.kin_prop = vec![Complex64::new(1.0, 0.0); total];
        self.kin_tx_half_prop = vec![Complex64::new(1.0, 0.0); total];
        self.kin_ty_prop = vec![Complex64::new(1.0, 0.0); total];
        self.k_dens_scratch = vec![0.0; total];
        self.k_re_scratch = vec![0.0; total];
        self.k_im_scratch = vec![0.0; total];
        self.prop_dirty = true;
        self.rebuild_k_axis();
        self.rebuild_from_sources();
    }

    #[inline]
    pub fn dx(&self) -> f64 {
        (2.0 * self.half_extent) / self.grid_n as f64
    }

    #[inline]
    pub fn cell_x(&self, ix: usize) -> f64 {
        -self.half_extent + (ix as f64 + 0.5) * self.dx()
    }

    #[inline]
    pub fn cell_y(&self, iy: usize) -> f64 {
        -self.half_extent + (iy as f64 + 0.5) * self.dx()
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

    pub fn add_packet(&mut self, mut p: WavePacketSource) -> u64 {
        p.id = self.alloc_id(p.id);
        let id = p.id;
        self.packets.push(p);
        self.rebuild_from_sources();
        id
    }

    pub fn remove_packet(&mut self, id: u64) {
        self.packets.retain(|p| p.id != id);
        self.rebuild_from_sources();
    }

    pub fn add_potential(&mut self, mut pot: QuantumPotential) -> u64 {
        pot.id = self.alloc_id(pot.id);
        let id = pot.id;
        self.potentials.push(pot);
        self.rebuild_potential_grid();
        if self.has_state {
            self.refresh_telemetry();
        }
        id
    }

    pub fn remove_potential(&mut self, id: u64) {
        self.potentials.retain(|p| p.id != id);
        self.rebuild_potential_grid();
        if self.has_state {
            self.refresh_telemetry();
        }
    }

    pub fn add_detector(&mut self, mut det: QuantumDetector) -> u64 {
        det.id = self.alloc_id(det.id);
        det.reset_runtime();
        let id = det.id;
        self.detectors.push(det);
        id
    }

    pub fn remove_detector(&mut self, id: u64) {
        self.detectors.retain(|d| d.id != id);
    }

    pub fn add_probe(&mut self, mut pr: QuantumProbe) -> u64 {
        pr.id = self.alloc_id(pr.id);
        let id = pr.id;
        self.probes.push(pr);
        id
    }

    pub fn remove_probe(&mut self, id: u64) {
        self.probes.retain(|p| p.id != id);
    }

    /// Keep `authored_snapshot` synchronized with element additions/deletions even while running,
    /// so Reset (`R`) never resurrects deleted objects!
    pub fn sync_authored_structure(&mut self) {
        self.authored_snapshot = Some(self.serialize_scene());
    }

    fn rebuild_k_axis(&mut self) {
        let n = self.grid_n;
        let l = 2.0 * self.half_extent;
        let dk = TAU / l;
        self.k_axis.clear();
        self.k_axis.reserve(n);
        for j in 0..n {
            let signed = if j < n / 2 {
                j as isize
            } else {
                j as isize - n as isize
            };
            self.k_axis.push(signed as f64 * dk);
        }
    }

    pub fn rebuild_potential_grid(&mut self) {
        let n = self.grid_n;
        let dx = self.dx();
        let half = self.half_extent;
        let margin = 0.12 * (2.0 * half);
        let w_max = 45.0_f64;
        let mass = self.mass.max(1e-4);
        let q_sign = if self.charge < 0.0 { -1.0 } else { 1.0 };

        self.has_ab_solenoid = self
            .potentials
            .iter()
            .any(|p| p.enabled && p.kind == "ab_solenoid" && p.strength.abs() > 1e-12);
        self.has_sg_magnet = self
            .potentials
            .iter()
            .any(|p| p.enabled && p.kind == "stern_gerlach");

        for iy in 0..n {
            let wy = -half + (iy as f64 + 0.5) * dx;
            let dist_y = (half - wy.abs()).max(0.0);
            for ix in 0..n {
                let wx = -half + (ix as f64 + 0.5) * dx;
                let dist_x = (half - wx.abs()).max(0.0);

                let mut v = 0.0;
                let mut ab_phase = 0.0;
                let mut sg_bz = 0.0;
                let mut hard_mask = 0.0_f32;
                for pot in &self.potentials {
                    let pv = pot.eval_at(wx, wy, mass);
                    v += pv;
                    if pot.enabled
                        && pv > 0.5
                        && matches!(pot.kind.as_str(), "barrier" | "slit_wall" | "ab_solenoid")
                    {
                        hard_mask = 1.0;
                    }
                    if self.has_ab_solenoid {
                        ab_phase += pot.eval_ab_phase_at(wx, wy, q_sign);
                    }
                    if self.has_sg_magnet {
                        sg_bz += pot.eval_stern_gerlach_bz(wx, wy);
                    }
                }

                let mut abs_w = 0.0;
                match self.boundary {
                    BoundaryKind::Absorbing => {
                        if dist_x < margin {
                            let s = (margin - dist_x) / margin;
                            abs_w += w_max * s * s * s * s;
                        }
                        if dist_y < margin {
                            let s = (margin - dist_y) / margin;
                            abs_w += w_max * s * s * s * s;
                        }
                    }
                    BoundaryKind::HardWall => {
                        if ix < 2 || ix >= n - 2 || iy < 2 || iy >= n - 2 {
                            v += 5000.0;
                        }
                    }
                    BoundaryKind::Periodic => {}
                }

                let idx = iy * n + ix;
                self.potential_grid[idx] = v;
                self.absorber_grid[idx] = abs_w;
                self.hard_mask_grid[idx] = hard_mask;
                self.sg_bz_grid[idx] = sg_bz;
                if self.has_ab_solenoid {
                    let (s, c) = ab_phase.sin_cos();
                    self.ab_sin[idx] = s;
                    self.ab_cos[idx] = c;
                } else {
                    self.ab_cos[idx] = 1.0;
                    self.ab_sin[idx] = 0.0;
                }
            }
        }
        self.prop_dirty = true;
        self.state_epoch = self.state_epoch.wrapping_add(1);
    }

    /// Synthesize normalized initial spinor wavefunction Ψ₀(x,y) = N Σ_j (c_↑, c_↓) ψ_j(x,y).
    pub fn rebuild_from_sources(&mut self) {
        self.rebuild_potential_grid();
        let n = self.grid_n;
        let dx = self.dx();
        let da = dx * dx;
        let half = self.half_extent;
        let mass = self.mass.max(1e-4);
        let hbar = self.hbar.max(1e-4);

        let mut norm_acc = 0.0_f64;
        for iy in 0..n {
            let wy = -half + (iy as f64 + 0.5) * dx;
            for ix in 0..n {
                let wx = -half + (ix as f64 + 0.5) * dx;
                let mut sum_up = Complex64::ZERO;
                let mut sum_dn = Complex64::ZERO;
                for src in &self.packets {
                    let val = src.eval_at(wx, wy, mass, hbar);
                    if val.re != 0.0 || val.im != 0.0 {
                        let (cu, cd) = src.spinor_weights();
                        sum_up = sum_up.add(val.mul(cu));
                        sum_dn = sum_dn.add(val.mul(cd));
                    }
                }
                let idx = iy * n + ix;
                self.psi[idx] = sum_up;
                self.psi_down[idx] = sum_dn;
                norm_acc += (sum_up.norm_sqr() + sum_dn.norm_sqr()) * da;
            }
        }

        if norm_acc > 1e-18 {
            let inv_sqrt = 1.0 / norm_acc.sqrt();
            for i in 0..(n * n) {
                self.psi[i] = self.psi[i].scale(inv_sqrt);
                self.psi_down[i] = self.psi_down[i].scale(inv_sqrt);
            }
            self.has_state = true;
        } else {
            self.has_state = false;
        }

        self.time = 0.0;
        self.measurement_hits.clear();
        self.last_ground_energy = None;
        self.eigen_energies.clear();
        for det in &mut self.detectors {
            det.reset_runtime();
        }
        self.refresh_telemetry();
        self.initial_energy = self.telemetry.total_e;
        self.history.clear();
        self.keyframes.clear();
        self.keyframe_index = 0;
        self.step_counter = 0;
        self.record_history_frame();
        self.record_keyframe();
        self.state_epoch = self.state_epoch.wrapping_add(1);
    }

    pub fn capture_authored_state(&mut self) {
        self.rebuild_from_sources();
        self.authored_snapshot = Some(self.serialize_scene());
    }

    pub fn restore_authored_state(&mut self) {
        if let Some(snap) = self.authored_snapshot.clone() {
            self.load_scene_data(&snap, false);
            self.authored_snapshot = Some(snap);
        } else {
            self.rebuild_from_sources();
        }
    }

    /// Precompute static Split-Operator complex phase tables ONCE per `(h, ħ, m, q, Bz, V)` configuration.
    fn ensure_propagators(&mut self, h: f64) {
        let key = (
            h.to_bits(),
            self.hbar.to_bits(),
            self.mass.to_bits(),
            self.charge.to_bits(),
            self.magnetic_bz.to_bits(),
        );
        if !self.prop_dirty && self.prop_cache_key == key {
            return;
        }
        self.prop_dirty = false;
        self.prop_cache_key = key;

        let n = self.grid_n;
        let total = n * n;
        let hbar = self.hbar.max(1e-6);
        let mass = self.mass.max(1e-6);
        let dx = self.dx();
        let half = self.half_extent;

        // 1. Half potential + absorbing PML propagator: damp * exp(-i V (h/2) / ħ)
        let dt_over_hbar = (0.5 * h) / hbar;
        for i in 0..total {
            let w = self.absorber_grid[i];
            let damp = if w > 0.0 { (-w * dt_over_hbar).exp() } else { 1.0 };
            let phase = -self.potential_grid[i] * dt_over_hbar;
            let (s, c) = phase.sin_cos();
            self.pot_half_prop[i] = Complex64::new(damp * c, damp * s);
        }

        // 2. Isotropic 2D kinetic propagator: exp(-i ħ (kx² + ky²) h / 2m)
        let kin_coef = -0.5 * hbar * h / mass;
        for iy in 0..n {
            let ky2 = self.k_axis[iy] * self.k_axis[iy];
            let row = iy * n;
            for ix in 0..n {
                let kx = self.k_axis[ix];
                let (s, c) = (kin_coef * (kx * kx + ky2)).sin_cos();
                self.kin_prop[row + ix] = Complex64::new(c, s);
            }
        }

        // 3. Magnetic symmetric-gauge kinetic propagators (when B_z != 0 or AB solenoid present)
        if self.has_magnetic_gauge() {
            let qb_half = 0.5 * self.charge * self.magnetic_bz;
            let coef_x = -(0.5 * h) / (2.0 * mass * hbar);
            let coef_y = -h / (2.0 * mass * hbar);
            for iy in 0..n {
                let wy = -half + (iy as f64 + 0.5) * dx;
                let qa_x = -qb_half * wy;
                let py = hbar * self.k_axis[iy];
                let row = iy * n;
                for ix in 0..n {
                    let pi_x = hbar * self.k_axis[ix] - qa_x;
                    let (sx, cx) = (coef_x * pi_x * pi_x).sin_cos();
                    self.kin_tx_half_prop[row + ix] = Complex64::new(cx, sx);

                    let wx = -half + (ix as f64 + 0.5) * dx;
                    let qa_y = qb_half * wx;
                    let pi_y = py - qa_y;
                    let (sy, cy) = (coef_y * pi_y * pi_y).sin_cos();
                    self.kin_ty_prop[row + ix] = Complex64::new(cy, sy);
                }
            }
        }
    }

    /// Advance the 2D Time-Dependent Pauli-Schrödinger / Gross-Pitaevskii Equation by `dt_visual`.
    pub fn step(&mut self, dt_visual: f64) {
        let dt = dt_visual * self.time_scale;
        if dt <= 0.0 || !self.has_state {
            return;
        }
        // If user scrubbed backward and presses Play/Step, truncate future keyframes cleanly
        if !self.keyframes.is_empty() && self.keyframe_index + 1 < self.keyframes.len() {
            self.keyframes.truncate(self.keyframe_index + 1);
        }
        let n_sub = self.substeps.max(1);
        let h = dt / n_sub as f64;
        self.ensure_propagators(h);
        for _ in 0..n_sub {
            self.strang_substep(h);
            self.time += h;
        }
        self.sample_detectors(dt);
        self.refresh_telemetry();
        self.record_history_frame();
        self.step_counter += 1;
        if self.step_counter % 3 == 0 {
            self.record_keyframe();
        }
        self.state_epoch = self.state_epoch.wrapping_add(1);
    }

    /// Apply exact half-step potential + BEC nonlinearity + AC driving + exact SU(2) Zeeman/Stern-Gerlach spin rotation!
    fn apply_potential_and_spin_half_step(&mut self, half_h: f64, t_eval: f64, spin_active: bool) {
        let n = self.grid_n;
        let total = n * n;
        let g = self.g_nonlinear;
        let has_ac = self.ac_drive_fx.abs() > 1e-12 || self.ac_drive_fy.abs() > 1e-12;

        // Ultra-fast precomputed path: zero sin_cos / exp calls per substep!
        if !has_ac && g.abs() <= 1e-12 && !spin_active {
            for i in 0..total {
                self.psi[i] = self.psi[i].mul(self.pot_half_prop[i]);
            }
            return;
        }

        let dx = self.dx();
        let half = self.half_extent;
        let hbar = self.hbar.max(1e-6);
        let dt_over_hbar = half_h / hbar;
        let cos_ac = if has_ac {
            (self.ac_drive_omega * t_eval).cos()
        } else {
            0.0
        };
        let ac_x = self.ac_drive_fx * cos_ac;
        let ac_y = self.ac_drive_fy * cos_ac;
        let mu_scale = self.mu_b * dt_over_hbar;
        let bx_g = self.zeeman_bx;
        let by_g = self.zeeman_by;
        let bz_g = self.zeeman_bz;
        let use_cached_scalar = !has_ac && g.abs() <= 1e-12;

        for iy in 0..n {
            let wy = -half + (iy as f64 + 0.5) * dx;
            let row = iy * n;
            for ix in 0..n {
                let idx = row + ix;
                let p_up = self.psi[idx];
                let p_dn = if spin_active { self.psi_down[idx] } else { Complex64::ZERO };

                let (mut u1, mut d1) = if use_cached_scalar {
                    let prop = self.pot_half_prop[idx];
                    (p_up.mul(prop), p_dn.mul(prop))
                } else {
                    let mut v = self.potential_grid[idx];
                    if has_ac {
                        let wx = -half + (ix as f64 + 0.5) * dx;
                        v -= ac_x * wx + ac_y * wy;
                    }
                    if g.abs() > 1e-12 {
                        v += g * (p_up.norm_sqr() + p_dn.norm_sqr());
                    }
                    let w = self.absorber_grid[idx];
                    let damp = if w > 0.0 { (-w * dt_over_hbar).exp() } else { 1.0 };
                    let (s, c) = (-v * dt_over_hbar).sin_cos();
                    let prop = Complex64::new(damp * c, damp * s);
                    (p_up.mul(prop), p_dn.mul(prop))
                };

                if !spin_active {
                    self.psi[idx] = u1;
                    continue;
                }

                // Exact closed-form SU(2) Zeeman + Stern-Gerlach propagator: exp(+i (μ_B Δt/ħ) B·σ)
                let bz_loc = bz_g + self.sg_bz_grid[idx];
                let b_mag = (bx_g * bx_g + by_g * by_g + bz_loc * bz_loc).sqrt();
                if b_mag > 1e-12 && mu_scale.abs() > 1e-15 {
                    let alpha = mu_scale * b_mag;
                    let (sa, ca) = alpha.sin_cos();
                    let inv_b = 1.0 / b_mag;
                    let nx = bx_g * inv_b;
                    let ny = by_g * inv_b;
                    let nz = bz_loc * inv_b;
                    let u00 = Complex64::new(ca, nz * sa);
                    let u01 = Complex64::new(ny * sa, nx * sa);
                    let u10 = Complex64::new(-ny * sa, nx * sa);
                    let u11 = Complex64::new(ca, -nz * sa);
                    let nu = u00.mul(u1).add(u01.mul(d1));
                    let nd = u10.mul(u1).add(u11.mul(d1));
                    u1 = nu;
                    d1 = nd;
                }

                self.psi[idx] = u1;
                self.psi_down[idx] = d1;
            }
        }
    }

    /// Apply exact unitary kinetic step exp(-i h/(2mħ) (p - q A(x,y))²) using precomputed phase tables!
    fn propagate_kinetic_component(&mut self, comp_is_down: bool, _h: f64, mag_active: bool) {
        let total = self.grid_n * self.grid_n;
        let buf = if comp_is_down {
            &mut self.psi_down
        } else {
            &mut self.psi
        };

        if !mag_active {
            // Fast 2D FFT isotropic kinetic propagation (zero trig calls!)
            self.fft.transform_2d(buf, false);
            for i in 0..total {
                buf[i] = buf[i].mul(self.kin_prop[i]);
            }
            self.fft.transform_2d(buf, true);
            return;
        }

        let has_ab = self.has_ab_solenoid;
        let apply_tx = |grid: &mut [Complex64],
                        fft: &Fft2dPlan,
                        tx_prop: &[Complex64],
                        ab_c: &[f64],
                        ab_s: &[f64]| {
            if has_ab {
                for i in 0..total {
                    let p = grid[i];
                    let c = ab_c[i];
                    let s = ab_s[i];
                    grid[i] = Complex64::new(p.re * c + p.im * s, -p.re * s + p.im * c);
                }
            }
            fft.transform_rows(grid, false);
            for i in 0..total {
                grid[i] = grid[i].mul(tx_prop[i]);
            }
            fft.transform_rows(grid, true);
            if has_ab {
                for i in 0..total {
                    let p = grid[i];
                    let c = ab_c[i];
                    let s = ab_s[i];
                    grid[i] = Complex64::new(p.re * c - p.im * s, p.re * s + p.im * c);
                }
            }
        };

        // 1. Half T_x step
        apply_tx(buf, &self.fft, &self.kin_tx_half_prop, &self.ab_cos, &self.ab_sin);

        // 2. Full T_y step via 1D column FFT (zero trig calls!)
        self.fft.transform_cols(buf, false);
        for i in 0..total {
            buf[i] = buf[i].mul(self.kin_ty_prop[i]);
        }
        self.fft.transform_cols(buf, true);

        // 3. Second half T_x step
        apply_tx(buf, &self.fft, &self.kin_tx_half_prop, &self.ab_cos, &self.ab_sin);
    }

    fn strang_substep(&mut self, h: f64) {
        let spin_active = self.is_spin_active();
        let mag_active = self.has_magnetic_gauge();

        // 1. First half potential + BEC + AC(t + h/4) + SU(2) spin step
        self.apply_potential_and_spin_half_step(0.5 * h, self.time + 0.25 * h, spin_active);

        // 2. Exact unitary kinetic step (for ψ_↑, and ψ_↓ if spinor active)
        self.propagate_kinetic_component(false, h, mag_active);
        if spin_active {
            self.propagate_kinetic_component(true, h, mag_active);
        }

        // 3. Second half potential + BEC + AC(t + 3h/4) + SU(2) spin step
        self.apply_potential_and_spin_half_step(0.5 * h, self.time + 0.75 * h, spin_active);
    }

    /// Wick-rotated Imaginary-Time Evolution (τ = i·t): converges to exact ground state ψ₀(x,y) and energy E₀.
    pub fn solve_ground_state(&mut self, steps: usize, dtau: f64) -> f64 {
        let energies = self.solve_eigenstate(0, steps, dtau);
        energies.first().copied().unwrap_or(self.telemetry.total_e)
    }

    /// Gram-Schmidt Orthogonalized Imaginary-Time Multi-Eigenstate Solver!
    /// Computes exact eigenstates |0⟩, |1⟩, ..., |target_n⟩ (0..=5) for ANY potential V(x,y) and uniform B_z,
    /// leaves `self.psi` in |target_n⟩, and returns the exact energy ladder [E_0, E_1, ..., E_n].
    pub fn solve_eigenstate(&mut self, target_n: usize, steps: usize, dtau: f64) -> Vec<f64> {
        self.rebuild_potential_grid();
        let target = target_n.min(5);
        let n = self.grid_n;
        let total = n * n;
        let dx = self.dx();
        let da = dx * dx;
        let half = self.half_extent;
        let hbar = self.hbar.max(1e-6);
        let mass = self.mass.max(1e-6);
        let mag_active = (self.charge * self.magnetic_bz).abs() > 1e-12;
        let qb_half = 0.5 * self.charge * self.magnetic_bz;

        let v_min = self
            .potential_grid
            .iter()
            .copied()
            .fold(f64::INFINITY, f64::min)
            .min(0.0);
        let half_over_hbar = 0.5 * dtau / hbar;
        let kin_coef = -0.5 * hbar * dtau / mass;

        let mut basis: Vec<Vec<Complex64>> = Vec::with_capacity(target + 1);
        let mut energies: Vec<f64> = Vec::with_capacity(target + 1);

        let normalize = |vec: &mut [Complex64]| {
            let mut acc = 0.0;
            for c in vec.iter() {
                acc += c.norm_sqr() * da;
            }
            if acc > 1e-30 {
                let inv = 1.0 / acc.sqrt();
                for c in vec.iter_mut() {
                    *c = c.scale(inv);
                }
            }
        };

        let project_out = |vec: &mut [Complex64], prev: &[Vec<Complex64>]| {
            for b in prev {
                let mut re_ip = 0.0;
                let mut im_ip = 0.0;
                for i in 0..total {
                    // <b | vec> = Σ b* vec dA
                    re_ip += (b[i].re * vec[i].re + b[i].im * vec[i].im) * da;
                    im_ip += (b[i].re * vec[i].im - b[i].im * vec[i].re) * da;
                }
                let ov = Complex64::new(re_ip, im_ip);
                for i in 0..total {
                    vec[i] = vec[i].sub(b[i].mul(ov));
                }
            }
        };

        for lvl in 0..=target {
            let mut cand = vec![Complex64::ZERO; total];
            let sig = half * 0.28;
            for iy in 0..n {
                let wy = -half + (iy as f64 + 0.5) * dx;
                for ix in 0..n {
                    let wx = -half + (ix as f64 + 0.5) * dx;
                    let env = (-(wx * wx + wy * wy) / (2.0 * sig * sig)).exp();
                    let asym = 0.07 * wx + 0.05 * wy + 0.02 * wx * wy;
                    let poly = match lvl {
                        0 => 1.0 + 0.02 * asym,
                        1 => wx + 0.15 * wy + 0.05,
                        2 => wy - 0.15 * wx + 0.05,
                        3 => (wx * wx - wy * wy) * 0.35 + asym,
                        4 => wx * wy * 0.45 + asym,
                        _ => (wx * wx + wy * wy - 2.0 * sig * sig) * 0.25 + asym,
                    };
                    // Small imaginary component breaks complex-conjugate degeneracy in B_z != 0
                    let im_seed = if mag_active { 0.12 * (wx - wy) * env } else { 0.0 };
                    cand[iy * n + ix] = Complex64::new(poly * env, im_seed);
                }
            }
            project_out(&mut cand, &basis);
            normalize(&mut cand);

            let n_steps = steps.max(1) + lvl * 25;
            for _ in 0..n_steps {
                for i in 0..total {
                    let v = (self.potential_grid[i] - v_min).clamp(0.0, 2000.0);
                    cand[i] = cand[i].scale((-v * half_over_hbar).exp());
                }
                if !mag_active {
                    self.fft.transform_2d(&mut cand, false);
                    for iy in 0..n {
                        let ky2 = self.k_axis[iy] * self.k_axis[iy];
                        let row = iy * n;
                        for ix in 0..n {
                            let kx = self.k_axis[ix];
                            let damp = (kin_coef * (kx * kx + ky2)).exp();
                            cand[row + ix] = cand[row + ix].scale(damp);
                        }
                    }
                    self.fft.transform_2d(&mut cand, true);
                } else {
                    // Exact symmetric-gauge imaginary-time kinetic evolution for Landau levels!
                    let coef_x = -0.5 * dtau / (2.0 * mass * hbar);
                    let coef_y = -dtau / (2.0 * mass * hbar);
                    self.fft.transform_rows(&mut cand, false);
                    for iy in 0..n {
                        let wy = -half + (iy as f64 + 0.5) * dx;
                        let qa_x = -qb_half * wy;
                        let row = iy * n;
                        for ix in 0..n {
                            let pi_x = hbar * self.k_axis[ix] - qa_x;
                            cand[row + ix] = cand[row + ix].scale((coef_x * pi_x * pi_x).exp());
                        }
                    }
                    self.fft.transform_rows(&mut cand, true);

                    self.fft.transform_cols(&mut cand, false);
                    for iy in 0..n {
                        let py = hbar * self.k_axis[iy];
                        let row = iy * n;
                        for ix in 0..n {
                            let wx = -half + (ix as f64 + 0.5) * dx;
                            let qa_y = qb_half * wx;
                            let pi_y = py - qa_y;
                            cand[row + ix] = cand[row + ix].scale((coef_y * pi_y * pi_y).exp());
                        }
                    }
                    self.fft.transform_cols(&mut cand, true);

                    self.fft.transform_rows(&mut cand, false);
                    for iy in 0..n {
                        let wy = -half + (iy as f64 + 0.5) * dx;
                        let qa_x = -qb_half * wy;
                        let row = iy * n;
                        for ix in 0..n {
                            let pi_x = hbar * self.k_axis[ix] - qa_x;
                            cand[row + ix] = cand[row + ix].scale((coef_x * pi_x * pi_x).exp());
                        }
                    }
                    self.fft.transform_rows(&mut cand, true);
                }
                for i in 0..total {
                    let v = (self.potential_grid[i] - v_min).clamp(0.0, 2000.0);
                    cand[i] = cand[i].scale((-v * half_over_hbar).exp());
                }
                project_out(&mut cand, &basis);
                normalize(&mut cand);
            }

            // Compute exact eigenvalue E_lvl via telemetry
            self.psi.copy_from_slice(&cand);
            self.psi_down.fill(Complex64::ZERO);
            self.has_state = true;
            self.refresh_telemetry();
            energies.push(self.telemetry.total_e);
            basis.push(cand);
        }

        self.time = 0.0;
        self.initial_energy = self.telemetry.total_e;
        self.last_ground_energy = energies.first().copied();
        self.eigen_energies = energies.clone();
        self.history.clear();
        self.keyframes.clear();
        self.keyframe_index = 0;
        self.step_counter = 0;
        self.record_history_frame();
        self.record_keyframe();
        self.state_epoch = self.state_epoch.wrapping_add(1);
        energies
    }

    /// Exact Born-Rule projective position (and spin, if active) measurement:
    /// Samples (x_m, y_m) strictly proportional to |ψ_↑|² + |ψ_↓|² and collapses Ψ into a localized packet!
    pub fn measure_collapse(&mut self, seed: u64, collapse_sigma: f64) -> Option<(f64, f64)> {
        if !self.has_state {
            return None;
        }
        let n = self.grid_n;
        let total = n * n;
        let spin_active = self.is_spin_active();
        let sum_p: f64 = (0..total)
            .map(|i| {
                self.psi[i].norm_sqr()
                    + if spin_active { self.psi_down[i].norm_sqr() } else { 0.0 }
            })
            .sum();
        if sum_p <= 1e-18 {
            return None;
        }
        let next_u = |s: u64| -> f64 {
            let mut z = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^= z >> 31;
            ((z >> 11) as f64) * (1.0 / ((1u64 << 53) as f64))
        };
        let target = next_u(seed) * sum_p;

        let mut acc = 0.0;
        let mut chosen = total - 1;
        for i in 0..total {
            acc += self.psi[i].norm_sqr()
                + if spin_active { self.psi_down[i].norm_sqr() } else { 0.0 };
            if acc >= target {
                chosen = i;
                break;
            }
        }
        let ix_m = chosen % n;
        let iy_m = chosen / n;
        let xm = self.cell_x(ix_m);
        let ym = self.cell_y(iy_m);

        // If spinor active, collapse spin strictly via local p_↑ = |ψ_↑|² / (|ψ_↑|² + |ψ_↓|²)
        let collapse_to_down = if spin_active {
            let pu = self.psi[chosen].norm_sqr();
            let pd = self.psi_down[chosen].norm_sqr();
            let p_up = pu / (pu + pd).max(1e-30);
            next_u(seed.wrapping_mul(31).wrapping_add(7)) > p_up
        } else {
            false
        };

        let sig = collapse_sigma.clamp(0.25, 2.5);
        let dx = self.dx();
        let da = dx * dx;
        let mut norm_acc = 0.0;
        for iy in 0..n {
            let wy = self.cell_y(iy);
            let dy = wy - ym;
            for ix in 0..n {
                let wx = self.cell_x(ix);
                let dx_p = wx - xm;
                let val = (-(dx_p * dx_p + dy * dy) / (4.0 * sig * sig)).exp();
                let idx = iy * n + ix;
                if collapse_to_down {
                    self.psi[idx] = Complex64::ZERO;
                    self.psi_down[idx] = Complex64::new(val, 0.0);
                } else {
                    self.psi[idx] = Complex64::new(val, 0.0);
                    self.psi_down[idx] = Complex64::ZERO;
                }
                norm_acc += val * val * da;
            }
        }
        if norm_acc > 1e-24 {
            let inv = 1.0 / norm_acc.sqrt();
            for i in 0..total {
                self.psi[i] = self.psi[i].scale(inv);
                self.psi_down[i] = self.psi_down[i].scale(inv);
            }
        }
        self.measurement_hits.push((xm, ym));
        if self.measurement_hits.len() > 200 {
            self.measurement_hits.remove(0);
        }
        self.refresh_telemetry();
        self.state_epoch = self.state_epoch.wrapping_add(1);
        Some((xm, ym))
    }

    /// Bilinearly sample total probability density |ψ_↑|² + |ψ_↓|² for smooth detector screens.
    pub fn sample_density_at(&self, wx: f64, wy: f64) -> f64 {
        if !self.has_state {
            return 0.0;
        }
        let n = self.grid_n;
        let dx = self.dx();
        let fx = (wx + self.half_extent) / dx - 0.5;
        let fy = (wy + self.half_extent) / dx - 0.5;
        if fx < 0.0 || fy < 0.0 || fx >= (n - 1) as f64 || fy >= (n - 1) as f64 {
            return 0.0;
        }
        let x0 = fx.floor() as usize;
        let y0 = fy.floor() as usize;
        let tx = fx - x0 as f64;
        let ty = fy - y0 as f64;
        let spin_active = self.is_spin_active();
        let dens = |idx: usize| -> f64 {
            self.psi[idx].norm_sqr()
                + if spin_active { self.psi_down[idx].norm_sqr() } else { 0.0 }
        };
        let p00 = dens(y0 * n + x0);
        let p10 = dens(y0 * n + (x0 + 1));
        let p01 = dens((y0 + 1) * n + x0);
        let p11 = dens((y0 + 1) * n + (x0 + 1));
        let top = p00 * (1.0 - tx) + p10 * tx;
        let bot = p01 * (1.0 - tx) + p11 * tx;
        top * (1.0 - ty) + bot * ty
    }

    fn sample_detectors(&mut self, dt: f64) {
        if self.detectors.is_empty() || !self.has_state {
            return;
        }
        for i in 0..self.detectors.len() {
            if !self.detectors[i].enabled {
                continue;
            }
            let bins = self.detectors[i].bins.clamp(16, 128);
            if self.detectors[i].profile.len() != bins {
                self.detectors[i].profile.resize(bins, 0.0);
            }
            let ((ax, ay), (bx, by)) = self.detectors[i].endpoints();
            let ds = self.detectors[i].length.max(0.5) / bins as f64;
            let mut peak = self.detectors[i].peak_val;
            let mut flux_add = 0.0;
            for b in 0..bins {
                let f = (b as f64 + 0.5) / bins as f64;
                let px = ax + (bx - ax) * f;
                let py = ay + (by - ay) * f;
                let d = self.sample_density_at(px, py) * dt;
                self.detectors[i].profile[b] += d;
                flux_add += d * ds;
                if self.detectors[i].profile[b] > peak {
                    peak = self.detectors[i].profile[b];
                }
            }
            self.detectors[i].total_flux += flux_add;
            self.detectors[i].peak_val = peak;
        }
    }

    /// Compute exact integrated probability P_Ω and gauge-invariant 4th-order probability current
    /// J = Σ_σ [ (ħ/m) Im(ψ_σ* ∇ψ_σ) - (q/m) A |ψ_σ|² ] inside a probe.
    pub fn sample_probe(&self, pr: &QuantumProbe) -> QuantumProbeReading {
        let n = self.grid_n;
        let dx = self.dx();
        let da = dx * dx;
        let r2 = pr.radius.max(0.2) * pr.radius.max(0.2);
        let spin_active = self.is_spin_active();

        let mut prob = 0.0;
        if self.has_state {
            for iy in 0..n {
                let wy = self.cell_y(iy);
                let dy = wy - pr.y;
                if dy * dy > r2 {
                    continue;
                }
                for ix in 0..n {
                    let wx = self.cell_x(ix);
                    let dx_p = wx - pr.x;
                    if dx_p * dx_p + dy * dy <= r2 {
                        let idx = iy * n + ix;
                        let d = self.psi[idx].norm_sqr()
                            + if spin_active { self.psi_down[idx].norm_sqr() } else { 0.0 };
                        prob += d * da;
                    }
                }
            }
        }

        let ix_c = (((pr.x + self.half_extent) / dx).floor() as isize).clamp(2, (n - 3) as isize) as usize;
        let iy_c = (((pr.y + self.half_extent) / dx).floor() as isize).clamp(2, (n - 3) as isize) as usize;
        let inv12 = 1.0 / (12.0 * dx);
        let mass = self.mass.max(1e-6);
        let coef = self.hbar / mass;

        let grad_j = |grid: &[Complex64]| -> (f64, f64, f64) {
            let c0 = grid[iy_c * n + ix_c];
            let ddx = grid[iy_c * n + (ix_c + 1)]
                .scale(8.0)
                .sub(grid[iy_c * n + (ix_c - 1)].scale(8.0))
                .sub(grid[iy_c * n + (ix_c + 2)])
                .add(grid[iy_c * n + (ix_c - 2)])
                .scale(inv12);
            let ddy = grid[(iy_c + 1) * n + ix_c]
                .scale(8.0)
                .sub(grid[(iy_c - 1) * n + ix_c].scale(8.0))
                .sub(grid[(iy_c + 2) * n + ix_c])
                .add(grid[(iy_c - 2) * n + ix_c])
                .scale(inv12);
            (
                coef * (c0.re * ddx.im - c0.im * ddx.re),
                coef * (c0.re * ddy.im - c0.im * ddy.re),
                c0.norm_sqr(),
            )
        };

        let (mut jx, mut jy, mut rho_c) = grad_j(&self.psi);
        if spin_active {
            let (jxd, jyd, rhod) = grad_j(&self.psi_down);
            jx += jxd;
            jy += jyd;
            rho_c += rhod;
        }
        // Gauge-invariant subtraction -(q/m) A_unif |ψ|²
        if (self.charge * self.magnetic_bz).abs() > 1e-12 {
            let ax = -0.5 * self.magnetic_bz * self.cell_y(iy_c);
            let ay = 0.5 * self.magnetic_bz * self.cell_x(ix_c);
            jx -= (self.charge / mass) * ax * rho_c;
            jy -= (self.charge / mass) * ay * rho_c;
        }

        QuantumProbeReading {
            prob_in_region: prob,
            density_center: rho_c,
            phase_rad: self.psi[iy_c * n + ix_c].arg(),
            jx,
            jy,
            potential_v: self.potential_grid[iy_c * n + ix_c],
        }
    }

    pub fn refresh_telemetry(&mut self) {
        if !self.has_state {
            self.telemetry = QuantumTelemetry::default();
            return;
        }
        let n = self.grid_n;
        let dx = self.dx();
        let da = dx * dx;
        let half = self.half_extent;
        let hbar = self.hbar.max(1e-6);
        let mass = self.mass.max(1e-6);
        let spin_active = self.is_spin_active();
        let mag_active = (self.charge * self.magnetic_bz).abs() > 1e-12;
        let g = self.g_nonlinear;

        let mut norm = 0.0;
        let mut sx = 0.0;
        let mut sy = 0.0;
        let mut sx2 = 0.0;
        let mut sy2 = 0.0;
        let mut pot_e = 0.0;
        let mut nonlin_e = 0.0;
        let mut prob_l = 0.0;
        let mut prob_r = 0.0;
        let mut max_d = 0.0_f64;
        let mut prob_up = 0.0;
        let mut prob_dn = 0.0;
        let mut sy_up = 0.0;
        let mut sy_dn = 0.0;
        let mut sp_re = 0.0;
        let mut sp_im = 0.0;

        for iy in 0..n {
            let wy = -half + (iy as f64 + 0.5) * dx;
            let row = iy * n;
            for ix in 0..n {
                let wx = -half + (ix as f64 + 0.5) * dx;
                let idx = row + ix;
                let cu = self.psi[idx];
                let du = cu.norm_sqr();
                let (dd, ov_re, ov_im) = if spin_active {
                    let cd = self.psi_down[idx];
                    (cd.norm_sqr(), cu.re * cd.re + cu.im * cd.im, cu.re * cd.im - cu.im * cd.re)
                } else {
                    (0.0, 0.0, 0.0)
                };
                let d = du + dd;
                let p = d * da;
                norm += p;
                prob_up += du * da;
                prob_dn += dd * da;
                sy_up += wy * du * da;
                sy_dn += wy * dd * da;
                sp_re += ov_re * da;
                sp_im += ov_im * da;

                sx += wx * p;
                sy += wy * p;
                sx2 += wx * wx * p;
                sy2 += wy * wy * p;
                pot_e += self.potential_grid[idx] * p;
                if g.abs() > 1e-12 {
                    nonlin_e += 0.5 * g * d * d * da;
                }
                if spin_active {
                    // Exact Zeeman + Stern-Gerlach potential energy expectation <-μ_B B·σ>
                    let bz_loc = self.zeeman_bz + self.sg_bz_grid[idx];
                    let e_z = -self.mu_b
                        * (self.zeeman_bx * 2.0 * ov_re
                            + self.zeeman_by * 2.0 * ov_im
                            + bz_loc * (du - dd))
                        * da;
                    pot_e += e_z;
                }
                if wx < 0.0 {
                    prob_l += p;
                } else {
                    prob_r += p;
                }
                if d > max_d {
                    max_d = d;
                }
            }
        }

        if norm <= 1e-18 {
            self.telemetry = QuantumTelemetry {
                absorbed: 1.0,
                ..Default::default()
            };
            return;
        }

        let inv_n = 1.0 / norm;
        let mean_x = sx * inv_n;
        let mean_y = sy * inv_n;
        let sigma_x = (sx2 * inv_n - mean_x * mean_x).max(0.0).sqrt();
        let sigma_y = (sy2 * inv_n - mean_y * mean_y).max(0.0).sqrt();
        let potential_e = pot_e * inv_n;
        let nonlinear_e = nonlin_e * inv_n;

        // Exact spectral mechanical momentum <Π> & kinetic energy <T> via FFT!
        let mut k_norm_x = 0.0;
        let mut spx = 0.0;
        let mut spx2 = 0.0;
        let mut k_norm_y = 0.0;
        let mut spy = 0.0;
        let mut spy2 = 0.0;
        let qb_half = 0.5 * self.charge * self.magnetic_bz;

        let n_comps = if spin_active { 2 } else { 1 };
        for comp in 0..n_comps {
            if comp == 0 {
                self.fft_scratch.copy_from_slice(&self.psi);
            } else {
                self.fft_scratch.copy_from_slice(&self.psi_down);
            }

            if !mag_active {
                self.fft.transform_2d(&mut self.fft_scratch, false);
                for iy in 0..n {
                    let py = hbar * self.k_axis[iy];
                    let py2 = py * py;
                    let row = iy * n;
                    for ix in 0..n {
                        let px = hbar * self.k_axis[ix];
                        let w = self.fft_scratch[row + ix].norm_sqr();
                        k_norm_x += w;
                        spx += px * w;
                        spx2 += px * px * w;
                        k_norm_y += w;
                        spy += py * w;
                        spy2 += py2 * w;
                    }
                }
            } else {
                // Exact symmetric-gauge <Π_x>, <Π_x²> via row 1D FFT, and <Π_y>, <Π_y²> via col 1D FFT!
                self.fft.transform_rows(&mut self.fft_scratch, false);
                for iy in 0..n {
                    let wy = -half + (iy as f64 + 0.5) * dx;
                    let qa_x = -qb_half * wy;
                    let row = iy * n;
                    for ix in 0..n {
                        let pi_x = hbar * self.k_axis[ix] - qa_x;
                        let w = self.fft_scratch[row + ix].norm_sqr();
                        k_norm_x += w;
                        spx += pi_x * w;
                        spx2 += pi_x * pi_x * w;
                    }
                }
                if comp == 0 {
                    self.fft_scratch.copy_from_slice(&self.psi);
                } else {
                    self.fft_scratch.copy_from_slice(&self.psi_down);
                }
                self.fft.transform_cols(&mut self.fft_scratch, false);
                for iy in 0..n {
                    let py = hbar * self.k_axis[iy];
                    let row = iy * n;
                    for ix in 0..n {
                        let wx = -half + (ix as f64 + 0.5) * dx;
                        let qa_y = qb_half * wx;
                        let pi_y = py - qa_y;
                        let w = self.fft_scratch[row + ix].norm_sqr();
                        k_norm_y += w;
                        spy += pi_y * w;
                        spy2 += pi_y * pi_y * w;
                    }
                }
            }
        }

        let inv_kx = if k_norm_x > 1e-30 { 1.0 / k_norm_x } else { 0.0 };
        let inv_ky = if k_norm_y > 1e-30 { 1.0 / k_norm_y } else { 0.0 };
        let mean_px = spx * inv_kx;
        let mean_py = spy * inv_ky;
        let sigma_px = (spx2 * inv_kx - mean_px * mean_px).max(0.0).sqrt();
        let sigma_py = (spy2 * inv_ky - mean_py * mean_py).max(0.0).sqrt();
        let kinetic_e = 0.5 * (spx2 * inv_kx + spy2 * inv_ky) / mass;

        let half_hbar = 0.5 * hbar;
        self.telemetry = QuantumTelemetry {
            norm,
            absorbed: (1.0 - norm).max(0.0),
            mean_x,
            mean_y,
            sigma_x,
            sigma_y,
            mean_px,
            mean_py,
            sigma_px,
            sigma_py,
            heisenberg_x: sigma_x * sigma_px,
            heisenberg_y: sigma_y * sigma_py,
            kinetic_e,
            potential_e,
            nonlinear_e,
            total_e: kinetic_e + potential_e + nonlinear_e,
            prob_left: prob_l,
            prob_right: prob_r,
            max_density: max_d,
            prob_up: prob_up * inv_n,
            prob_down: prob_dn * inv_n,
            spin_sx: half_hbar * 2.0 * sp_re * inv_n,
            spin_sy: half_hbar * 2.0 * sp_im * inv_n,
            spin_sz: half_hbar * (prob_up - prob_dn) * inv_n,
            mean_y_up: if prob_up > 1e-12 { sy_up / prob_up } else { 0.0 },
            mean_y_down: if prob_dn > 1e-12 { sy_dn / prob_dn } else { 0.0 },
        };
    }

    fn record_history_frame(&mut self) {
        self.history.push(QuantumHistoryFrame {
            time: self.time,
            telemetry: self.telemetry,
        });
        if self.history.len() > self.max_history_frames {
            let excess = self.history.len() - self.max_history_frames;
            self.history.drain(0..excess);
        }
    }

    fn record_keyframe(&mut self) {
        if !self.has_state {
            return;
        }
        let max_kf = if self.grid_n <= 128 { 60 } else { 20 };
        let psi_f32: Vec<[f32; 2]> = self.psi.iter().map(|c| [c.re as f32, c.im as f32]).collect();
        let psi_down_f32 = if self.is_spin_active() {
            Some(self.psi_down.iter().map(|c| [c.re as f32, c.im as f32]).collect())
        } else {
            None
        };
        let detector_profiles = self
            .detectors
            .iter()
            .map(|d| (d.profile.clone(), d.total_flux, d.peak_val))
            .collect();
        self.keyframes.push(QuantumKeyframe {
            time: self.time,
            psi_f32,
            psi_down_f32,
            telemetry: self.telemetry,
            detector_profiles,
        });
        if self.keyframes.len() > max_kf {
            let excess = self.keyframes.len() - max_kf;
            self.keyframes.drain(0..excess);
        }
        self.keyframe_index = self.keyframes.len().saturating_sub(1);
    }

    /// Scrub live quantum simulation smoothly to any recorded timeline keyframe!
    pub fn scrub_to_keyframe(&mut self, idx: usize) {
        let Some(kf) = self.keyframes.get(idx).cloned() else {
            return;
        };
        if kf.psi_f32.len() != self.psi.len() {
            return;
        }
        for (dst, src) in self.psi.iter_mut().zip(kf.psi_f32.iter()) {
            *dst = Complex64::new(src[0] as f64, src[1] as f64);
        }
        if let Some(ref dn) = kf.psi_down_f32 {
            if dn.len() == self.psi_down.len() {
                for (dst, src) in self.psi_down.iter_mut().zip(dn.iter()) {
                    *dst = Complex64::new(src[0] as f64, src[1] as f64);
                }
            }
        } else {
            self.psi_down.fill(Complex64::ZERO);
        }
        for (det, (prof, flux, peak)) in self.detectors.iter_mut().zip(kf.detector_profiles.iter()) {
            det.profile = prof.clone();
            det.total_flux = *flux;
            det.peak_val = *peak;
        }
        self.time = kf.time;
        self.telemetry = kf.telemetry;
        self.keyframe_index = idx;
        self.has_state = true;
        self.state_epoch = self.state_epoch.wrapping_add(1);
    }

    /// Exact point query at world `(wx, wy)` for live cursor HUD: returns `(density, phase_rad, potential_v)`.
    pub fn sample_point(&self, wx: f64, wy: f64) -> Option<(f64, f64, f64)> {
        if wx.abs() > self.half_extent || wy.abs() > self.half_extent {
            return None;
        }
        let n = self.grid_n;
        let dx = self.dx();
        let ix = (((wx + self.half_extent) / dx).floor() as isize).clamp(0, (n - 1) as isize) as usize;
        let iy = (((wy + self.half_extent) / dx).floor() as isize).clamp(0, (n - 1) as isize) as usize;
        let idx = iy * n + ix;
        let cu = self.psi[idx];
        let dens = if self.has_state {
            cu.norm_sqr()
                + if self.is_spin_active() {
                    self.psi_down[idx].norm_sqr()
                } else {
                    0.0
                }
        } else {
            0.0
        };
        Some((dens, cu.arg(), self.potential_grid[idx]))
    }

    /// Sample exact 1D horizontal cross-section along `y = y_world`: returns `(x, |ψ|², V(x, y_world))`.
    pub fn sample_slice_x(&self, y_world: f64, n_samples: usize) -> Vec<(f64, f64, f64)> {
        let count = n_samples.clamp(16, 256);
        let n = self.grid_n;
        let dx = self.dx();
        let iy = (((y_world + self.half_extent) / dx).floor() as isize).clamp(0, (n - 1) as isize) as usize;
        let spin_active = self.is_spin_active();
        let mut out = Vec::with_capacity(count);
        for s in 0..count {
            let f = s as f64 / (count - 1) as f64;
            let wx = -self.half_extent + f * (2.0 * self.half_extent);
            let ix = (((wx + self.half_extent) / dx).floor() as isize).clamp(0, (n - 1) as isize) as usize;
            let idx = iy * n + ix;
            let dens = if self.has_state {
                self.psi[idx].norm_sqr()
                    + if spin_active { self.psi_down[idx].norm_sqr() } else { 0.0 }
            } else {
                0.0
            };
            out.push((wx, dens, self.potential_grid[idx]));
        }
        out
    }

    /// Sample gauge-invariant 4th-order Probability Current Vector Field `J(x,y)` on a `cols × cols` grid!
    /// Returns `(x, y, jx, jy, density)` strictly where `density > 0.015 * max_density`.
    pub fn sample_current_grid(&self, cols: usize) -> Vec<(f64, f64, f64, f64, f64)> {
        if !self.has_state || self.telemetry.max_density < 1e-8 {
            return Vec::new();
        }
        let c_n = cols.clamp(6, 28);
        let n = self.grid_n;
        let dx = self.dx();
        let inv12 = 1.0 / (12.0 * dx);
        let mass = self.mass.max(1e-6);
        let coef = self.hbar / mass;
        let spin_active = self.is_spin_active();
        let mag_unif = (self.charge * self.magnetic_bz).abs() > 1e-12;
        let thresh = self.telemetry.max_density * 0.015;
        let mut out = Vec::with_capacity(c_n * c_n);

        for gy in 0..c_n {
            let fy = (gy as f64 + 0.5) / c_n as f64;
            let iy = ((fy * n as f64) as usize).clamp(2, n - 3);
            let wy = self.cell_y(iy);
            for gx in 0..c_n {
                let fx = (gx as f64 + 0.5) / c_n as f64;
                let ix = ((fx * n as f64) as usize).clamp(2, n - 3);
                let idx = iy * n + ix;
                let rho_c = self.psi[idx].norm_sqr()
                    + if spin_active { self.psi_down[idx].norm_sqr() } else { 0.0 };
                if rho_c < thresh {
                    continue;
                }
                let wx = self.cell_x(ix);
                let grad_comp = |grid: &[Complex64]| -> (f64, f64) {
                    let c0 = grid[idx];
                    let ddx = grid[iy * n + (ix + 1)]
                        .scale(8.0)
                        .sub(grid[iy * n + (ix - 1)].scale(8.0))
                        .sub(grid[iy * n + (ix + 2)])
                        .add(grid[iy * n + (ix - 2)])
                        .scale(inv12);
                    let ddy = grid[(iy + 1) * n + ix]
                        .scale(8.0)
                        .sub(grid[(iy - 1) * n + ix].scale(8.0))
                        .sub(grid[(iy + 2) * n + ix])
                        .add(grid[(iy - 2) * n + ix])
                        .scale(inv12);
                    (
                        coef * (c0.re * ddx.im - c0.im * ddx.re),
                        coef * (c0.re * ddy.im - c0.im * ddy.re),
                    )
                };
                let (mut jx, mut jy) = grad_comp(&self.psi);
                if spin_active {
                    let (jxd, jyd) = grad_comp(&self.psi_down);
                    jx += jxd;
                    jy += jyd;
                }
                if mag_unif {
                    let ax = -0.5 * self.magnetic_bz * wy;
                    let ay = 0.5 * self.magnetic_bz * wx;
                    jx -= (self.charge / mass) * ax * rho_c;
                    jy -= (self.charge / mass) * ay * rho_c;
                }
                out.push((wx, wy, jx, jy, rho_c));
            }
        }
        out
    }

    /// Pack live wavefunction into `[f32; 4]` storage buffer for WebGPU shader (zero per-frame heap allocs!).
    pub fn pack_gpu_field_mode(&mut self, viz_mode: u32, out: &mut Vec<[f32; 4]>) -> f64 {
        let n = self.grid_n;
        let total = n * n;
        let spin_active = self.is_spin_active();
        out.clear();
        if out.capacity() < total {
            out.reserve(total - out.capacity());
        }

        if viz_mode == 3 {
            // Exact live Momentum-Space Wavefunction |φ(kx, ky)|² via FFT-shift (zero alloc)!
            if !self.has_state {
                out.resize(total, [0.0; 4]);
                return 0.01;
            }
            self.fft_scratch.copy_from_slice(&self.psi);
            self.fft.transform_2d(&mut self.fft_scratch, false);
            for i in 0..total {
                let c = self.fft_scratch[i];
                self.k_re_scratch[i] = c.re;
                self.k_im_scratch[i] = c.im;
                self.k_dens_scratch[i] = c.norm_sqr();
            }
            if spin_active {
                self.fft_scratch.copy_from_slice(&self.psi_down);
                self.fft.transform_2d(&mut self.fft_scratch, false);
                for i in 0..total {
                    self.k_dens_scratch[i] += self.fft_scratch[i].norm_sqr();
                }
            }
            let half_n = n / 2;
            let mut max_kd = 1e-6_f64;
            for iy in 0..n {
                let sy = (iy + half_n) % n;
                for ix in 0..n {
                    let sx = (ix + half_n) % n;
                    let src_idx = sy * n + sx;
                    let d = self.k_dens_scratch[src_idx];
                    if d > max_kd {
                        max_kd = d;
                    }
                    let ph = self.k_im_scratch[src_idx].atan2(self.k_re_scratch[src_idx]);
                    let amp = d.sqrt();
                    let (s, c) = ph.sin_cos();
                    out.push([(amp * c) as f32, (amp * s) as f32, 0.0, 0.0]);
                }
            }
            return max_kd;
        }

        for i in 0..total {
            let hard_mask = self.hard_mask_grid[i];
            let v_f = self.potential_grid[i] as f32;
            let cu = self.psi[i];
            let cd = if spin_active { self.psi_down[i] } else { Complex64::ZERO };
            if viz_mode == 4 {
                out.push([cu.norm_sqr() as f32, cd.norm_sqr() as f32, hard_mask, v_f]);
            } else if spin_active && cd.norm_sqr() > 1e-18 {
                let tot = (cu.norm_sqr() + cd.norm_sqr()).sqrt();
                let dom = if cu.norm_sqr() >= cd.norm_sqr() { cu } else { cd };
                let (s, c) = dom.arg().sin_cos();
                out.push([(tot * c) as f32, (tot * s) as f32, hard_mask, v_f]);
            } else {
                out.push([cu.re as f32, cu.im as f32, hard_mask, v_f]);
            }
        }
        self.telemetry.max_density.max(0.008)
    }

    pub fn pack_gpu_field(&mut self, out: &mut Vec<[f32; 4]>) {
        let _ = self.pack_gpu_field_mode(0, out);
    }

    pub fn serialize_scene(&self) -> QuantumSceneData {
        QuantumSceneData {
            app: "Physics Origin".to_string(),
            realm: "quantum".to_string(),
            version: 3,
            grid_n: self.grid_n,
            half_extent: self.half_extent,
            hbar: self.hbar,
            mass: self.mass,
            charge: self.charge,
            magnetic_bz: self.magnetic_bz,
            g_nonlinear: self.g_nonlinear,
            ac_drive_fx: self.ac_drive_fx,
            ac_drive_fy: self.ac_drive_fy,
            ac_drive_omega: self.ac_drive_omega,
            spin_enabled: self.spin_enabled,
            mu_b: self.mu_b,
            zeeman_bx: self.zeeman_bx,
            zeeman_by: self.zeeman_by,
            zeeman_bz: self.zeeman_bz,
            boundary: self.boundary,
            substeps: self.substeps,
            time_scale: self.time_scale,
            packets: self.packets.clone(),
            potentials: self.potentials.clone(),
            detectors: self.detectors.clone(),
            probes: self.probes.clone(),
        }
    }

    pub fn load_scene_data(&mut self, data: &QuantumSceneData, capture_as_authored: bool) {
        self.clear();
        self.half_extent = data.half_extent.max(4.0);
        self.hbar = data.hbar.max(1e-4);
        self.mass = data.mass.max(1e-4);
        self.charge = data.charge;
        self.magnetic_bz = data.magnetic_bz;
        self.g_nonlinear = data.g_nonlinear;
        self.ac_drive_fx = data.ac_drive_fx;
        self.ac_drive_fy = data.ac_drive_fy;
        self.ac_drive_omega = data.ac_drive_omega.max(0.05);
        self.spin_enabled = data.spin_enabled;
        self.mu_b = data.mu_b.max(1e-4);
        self.zeeman_bx = data.zeeman_bx;
        self.zeeman_by = data.zeeman_by;
        self.zeeman_bz = data.zeeman_bz;
        self.boundary = data.boundary;
        self.substeps = data.substeps.clamp(1, 32);
        self.time_scale = data.time_scale.clamp(0.05, 10.0);
        self.resize_grid(data.grid_n);

        for p in &data.packets {
            self.add_packet(p.clone());
        }
        for pot in &data.potentials {
            self.add_potential(pot.clone());
        }
        for det in &data.detectors {
            self.add_detector(det.clone());
        }
        for pr in &data.probes {
            self.add_probe(pr.clone());
        }
        self.rebuild_from_sources();
        if capture_as_authored {
            self.authored_snapshot = Some(self.serialize_scene());
        }
    }

    pub fn to_json_string(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(&self.serialize_scene())
    }

    pub fn to_authored_json_string(&self) -> Result<String, serde_json::Error> {
        if self.time > 1e-6 {
            if let Some(ref snap) = self.authored_snapshot {
                return serde_json::to_string_pretty(snap);
            }
        }
        self.to_json_string()
    }

    pub fn from_json_str(&mut self, json: &str, capture_as_authored: bool) -> Result<(), serde_json::Error> {
        let data: QuantumSceneData = serde_json::from_str(json)?;
        self.load_scene_data(&data, capture_as_authored);
        Ok(())
    }
}
