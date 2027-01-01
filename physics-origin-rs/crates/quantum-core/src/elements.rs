//! Composable Quantum Sandbox Building Blocks:
//! - WavePacketSource (Gaussian wavepacket or exact 2D Hermite-Gaussian harmonic eigenmode)
//! - QuantumPotential (Barrier/Well, Multi-Slit Wall, 2D Harmonic Well, Coulomb Atom, Circular Dot, Linear Slope, Periodic Lattice)
//! - QuantumDetector (Time-integrated probability fringe screen)
//! - QuantumProbe (Regional probability & probability current J probe)

use crate::fft2d::Complex64;
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

fn default_true() -> bool { true }
fn default_one() -> f64 { 1.0 }
fn default_gaussian() -> String { "gaussian".to_string() }
fn default_sigma() -> f64 { 1.2 }
fn default_barrier() -> String { "barrier".to_string() }
fn default_w() -> f64 { 0.8 }
fn default_h() -> f64 { 14.0 }
fn default_r() -> f64 { 2.5 }
fn default_v0() -> f64 { 20.0 }
fn default_slit_count() -> usize { 2 }
fn default_slit_width() -> f64 { 1.0 }
fn default_slit_sep() -> f64 { 2.8 }
fn default_softness() -> f64 { 0.35 }
fn default_det_len() -> f64 { 16.0 }
fn default_det_bins() -> usize { 64 }
fn default_probe_r() -> f64 { 1.5 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BoundaryKind {
    Absorbing,
    Periodic,
    HardWall,
}

impl Default for BoundaryKind {
    fn default() -> Self {
        Self::Absorbing
    }
}

/// Physicist's Hermite polynomial H_n(x) for n = 0..=8.
pub fn hermite_poly(n: usize, x: f64) -> f64 {
    match n {
        0 => 1.0,
        1 => 2.0 * x,
        _ => {
            let mut h_prev2 = 1.0;
            let mut h_prev1 = 2.0 * x;
            for k in 2..=n.min(8) {
                let h_cur = 2.0 * x * h_prev1 - 2.0 * ((k - 1) as f64) * h_prev2;
                h_prev2 = h_prev1;
                h_prev1 = h_cur;
            }
            h_prev1
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WavePacketSource {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default = "default_gaussian")]
    pub kind: String, // "gaussian" | "hermite"
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default)]
    pub kx: f64,
    #[serde(default)]
    pub ky: f64,
    #[serde(default = "default_sigma")]
    pub sigma_x: f64,
    #[serde(default = "default_sigma")]
    pub sigma_y: f64,
    #[serde(default = "default_one")]
    pub amplitude: f64,
    #[serde(default)]
    pub phase_deg: f64,
    #[serde(default)]
    pub nx: usize,
    #[serde(default)]
    pub ny: usize,
    #[serde(default = "default_one")]
    pub omega_ref: f64,
    /// Spin-1/2 Bloch sphere polar angle θ in degrees (0° = |↑⟩, 90° = (|↑⟩ + e^{iφ}|↓⟩)/√2, 180° = |↓⟩)
    #[serde(default)]
    pub spin_theta_deg: f64,
    /// Spin-1/2 Bloch sphere azimuthal angle φ in degrees
    #[serde(default)]
    pub spin_phi_deg: f64,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Default for WavePacketSource {
    fn default() -> Self {
        Self {
            id: 0,
            name: "高斯波包".to_string(),
            kind: "gaussian".to_string(),
            x: -5.0,
            y: 0.0,
            kx: 4.0,
            ky: 0.0,
            sigma_x: 1.2,
            sigma_y: 1.2,
            amplitude: 1.0,
            phase_deg: 0.0,
            nx: 0,
            ny: 0,
            omega_ref: 1.0,
            spin_theta_deg: 0.0,
            spin_phi_deg: 0.0,
            enabled: true,
        }
    }
}

impl WavePacketSource {
    pub fn contains_point(&self, wx: f64, wy: f64, margin: f64) -> bool {
        let r = self.sigma_x.max(self.sigma_y).clamp(0.75, 2.5);
        (wx - self.x).hypot(wy - self.y) <= r + margin
    }

    /// Spinor amplitudes `(c_up, c_down)` on the Bloch sphere: `c_up = cos(θ/2)`, `c_down = e^{iφ} sin(θ/2)`.
    pub fn spinor_weights(&self) -> (Complex64, Complex64) {
        let half_th = 0.5 * self.spin_theta_deg.to_radians();
        let c_up = Complex64::new(half_th.cos(), 0.0);
        let c_dn = Complex64::from_polar(half_th.sin(), self.spin_phi_deg.to_radians());
        (c_up, c_dn)
    }

    pub fn eval_at(&self, wx: f64, wy: f64, mass: f64, hbar: f64) -> Complex64 {
        if !self.enabled || self.amplitude == 0.0 {
            return Complex64::ZERO;
        }
        let dx = wx - self.x;
        let dy = wy - self.y;
        let phase = self.kx * dx + self.ky * dy + self.phase_deg.to_radians();
        let env = if self.kind == "hermite" {
            let om = self.omega_ref.max(0.05);
            let alpha = (mass * om / hbar.max(1e-6)).sqrt();
            let xi_x = alpha * dx;
            let xi_y = alpha * dy;
            let hx = hermite_poly(self.nx.min(8), xi_x);
            let hy = hermite_poly(self.ny.min(8), xi_y);
            // Normalization weight (2^n n!)^(-1/2) so superposing different (nx, ny) keeps equal relative weight
            let norm_1d = |n: usize| -> f64 {
                let mut fact = 1.0_f64;
                for k in 2..=n {
                    fact *= k as f64;
                }
                1.0 / ((2.0_f64.powi(n as i32) * fact).sqrt())
            };
            self.amplitude
                * norm_1d(self.nx.min(8))
                * norm_1d(self.ny.min(8))
                * hx
                * hy
                * (-0.5 * (xi_x * xi_x + xi_y * xi_y)).exp()
        } else {
            let sx = self.sigma_x.max(0.15);
            let sy = self.sigma_y.max(0.15);
            self.amplitude * (-(dx * dx) / (4.0 * sx * sx) - (dy * dy) / (4.0 * sy * sy)).exp()
        };
        Complex64::from_polar(env, phase)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuantumPotential {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub name: String,
    /// Potential kind:
    /// "barrier" | "slit_wall" | "harmonic_well" | "double_well" | "coulomb" | "circular_well"
    /// | "linear_slope" | "lattice" | "ab_solenoid" | "stern_gerlach"
    #[serde(default = "default_barrier")]
    pub kind: String,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default = "default_w")]
    pub width: f64,
    #[serde(default = "default_h")]
    pub height: f64,
    #[serde(default = "default_r")]
    pub radius: f64,
    #[serde(default)]
    pub angle: f64,
    /// Barrier height V0, Coulomb charge Z (<0 attract), Harmonic ωx, or Linear force Fx
    #[serde(default = "default_v0")]
    pub strength: f64,
    /// Harmonic ωy (if >0 else = ωx) or Linear force Fy
    #[serde(default)]
    pub strength_y: f64,
    #[serde(default = "default_slit_count")]
    pub slit_count: usize,
    #[serde(default = "default_slit_width")]
    pub slit_width: f64,
    #[serde(default = "default_slit_sep")]
    pub slit_sep: f64,
    #[serde(default = "default_softness")]
    pub softness: f64,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Default for QuantumPotential {
    fn default() -> Self {
        Self {
            id: 0,
            name: "势垒".to_string(),
            kind: "barrier".to_string(),
            x: 0.0,
            y: 0.0,
            width: 0.8,
            height: 14.0,
            radius: 2.5,
            angle: 0.0,
            strength: 20.0,
            strength_y: 0.0,
            slit_count: 2,
            slit_width: 1.0,
            slit_sep: 2.8,
            softness: 0.35,
            enabled: true,
        }
    }
}

impl QuantumPotential {
    pub fn eval_at(&self, wx: f64, wy: f64, mass: f64) -> f64 {
        if !self.enabled {
            return 0.0;
        }
        let dx = wx - self.x;
        let dy = wy - self.y;
        let (sa, ca) = (-self.angle).sin_cos();
        let lx = dx * ca - dy * sa;
        let ly = dx * sa + dy * ca;

        match self.kind.as_str() {
            "barrier" => {
                if lx.abs() <= self.width * 0.5 && ly.abs() <= self.height * 0.5 {
                    self.strength
                } else {
                    0.0
                }
            }
            "slit_wall" => {
                if lx.abs() > self.width * 0.5 || ly.abs() > self.height * 0.5 {
                    return 0.0;
                }
                let n = self.slit_count.clamp(1, 5);
                let hw = self.slit_width.max(0.15) * 0.5;
                let sep = self.slit_sep.max(self.slit_width + 0.2);
                let center_off = 0.5 * (n as f64 - 1.0) * sep;
                for k in 0..n {
                    let sy = (k as f64) * sep - center_off;
                    if (ly - sy).abs() <= hw {
                        return 0.0; // Open slit aperture!
                    }
                }
                self.strength
            }
            "harmonic_well" => {
                let wx_o = self.strength;
                let wy_o = if self.strength_y.abs() > 1e-6 { self.strength_y } else { wx_o };
                0.5 * mass * (wx_o * wx_o * lx * lx + wy_o * wy_o * ly * ly)
            }
            "double_well" => {
                // Canonical symmetric quartic double-well V = V0 * ((lx/a)^2 - 1)^2 + 1/2 m ω_y^2 ly^2
                let a = (self.slit_sep * 0.5).max(0.4);
                let u = lx / a;
                let t = u * u - 1.0;
                let wy_o = if self.strength_y.abs() > 1e-6 { self.strength_y } else { 0.8 };
                self.strength * t * t + 0.5 * mass * wy_o * wy_o * ly * ly
            }
            "ab_solenoid" => {
                // Impenetrable core keeping ψ strictly outside the localized magnetic flux tube!
                let r_core = self.radius.clamp(0.35, 3.0);
                if dx * dx + dy * dy <= r_core * r_core {
                    200.0
                } else {
                    0.0
                }
            }
            "stern_gerlach" => {
                // Spin-dependent Zeeman potential is applied via eval_spin_bz_at (scalar V = 0)
                0.0
            }
            "coulomb" => {
                let a = self.softness.max(0.25);
                self.strength / (dx * dx + dy * dy + a * a).sqrt()
            }
            "circular_well" => {
                if dx * dx + dy * dy <= self.radius * self.radius {
                    self.strength
                } else {
                    0.0
                }
            }
            "linear_slope" => {
                // V(x,y) = -F_x*(x - x0) - F_y*(y - y0) => F = -grad V = (F_x, F_y)
                -(self.strength * dx + self.strength_y * dy)
            }
            "lattice" => {
                if lx.abs() > self.width * 0.5 || ly.abs() > self.height * 0.5 {
                    return 0.0;
                }
                let a = self.slit_sep.max(0.5);
                let cx = (PI * lx / a).cos();
                let cy = (PI * ly / a).cos();
                self.strength * cx * cx * cy * cy
            }
            _ => 0.0,
        }
    }

    /// Aharonov-Bohm topological gauge phase θ(x,y) = (q Φ / ħ) G(x-xs) S(y-ys) for exact unitary Peierls evolution.
    /// Here `strength` is magnetic flux in units of the flux quantum Φ₀ = h/|q| (so strength=0.5 flips double-slit fringes!).
    pub fn eval_ab_phase_at(&self, wx: f64, wy: f64, charge_sign: f64) -> f64 {
        if !self.enabled || self.kind != "ab_solenoid" || self.strength.abs() < 1e-12 {
            return 0.0;
        }
        let w = (self.radius.clamp(0.35, 3.0) * 0.42).max(0.18);
        let gx = 0.5 * (1.0 + ((wx - self.x) / w).tanh());
        let sy = 0.5 * (1.0 + ((wy - self.y) / w).tanh());
        let phi_rad = std::f64::consts::TAU * self.strength * charge_sign;
        phi_rad * gx * sy
    }

    /// Evaluate Stern-Gerlach inhomogeneous magnetic field B_z(x,y) = G_y * (y - y0) + G_x * (x - x0) inside magnet aperture.
    pub fn eval_stern_gerlach_bz(&self, wx: f64, wy: f64) -> f64 {
        if !self.enabled || self.kind != "stern_gerlach" {
            return 0.0;
        }
        let dx = wx - self.x;
        let dy = wy - self.y;
        let (sa, ca) = (-self.angle).sin_cos();
        let lx = dx * ca - dy * sa;
        let ly = dx * sa + dy * ca;
        if lx.abs() <= self.width * 0.5 && ly.abs() <= self.height * 0.5 {
            // Smooth entrance/exit taper along lx to prevent unphysical sharp edges
            let hw = (self.width * 0.5).max(0.2);
            let edge = ((hw - lx.abs()) / (0.18 * hw).max(0.15)).clamp(0.0, 1.0);
            let smooth = edge * edge * (3.0 - 2.0 * edge);
            // strength = vertical gradient G_y (splits spin-up +y vs spin-down -y), strength_y = bias B0
            smooth * (self.strength * ly + self.strength_y)
        } else {
            0.0
        }
    }

    pub fn contains_point(&self, wx: f64, wy: f64, margin: f64) -> bool {
        let dx = wx - self.x;
        let dy = wy - self.y;
        match self.kind.as_str() {
            "harmonic_well" | "coulomb" | "linear_slope" => dx.hypot(dy) <= 2.2 + margin,
            "double_well" => dx.hypot(dy) <= (self.slit_sep * 0.65).max(2.2) + margin,
            "circular_well" | "ab_solenoid" => dx.hypot(dy) <= self.radius.max(0.8) + margin,
            _ => {
                let (sa, ca) = (-self.angle).sin_cos();
                let lx = dx * ca - dy * sa;
                let ly = dx * sa + dy * ca;
                lx.abs() <= self.width * 0.5 + margin && ly.abs() <= self.height * 0.5 + margin
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuantumDetector {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default)]
    pub angle: f64, // 0 = vertical screen along Y
    #[serde(default = "default_det_len")]
    pub length: f64,
    #[serde(default = "default_det_bins")]
    pub bins: usize,
    #[serde(default = "default_true")]
    pub enabled: bool,

    #[serde(skip)]
    pub profile: Vec<f64>,
    #[serde(skip)]
    pub total_flux: f64,
    #[serde(skip)]
    pub peak_val: f64,
}

impl Default for QuantumDetector {
    fn default() -> Self {
        Self {
            id: 0,
            name: "干涉探测屏".to_string(),
            x: 6.5,
            y: 0.0,
            angle: 0.0,
            length: 16.0,
            bins: 64,
            enabled: true,
            profile: vec![0.0; 64],
            total_flux: 0.0,
            peak_val: 0.0,
        }
    }
}

impl QuantumDetector {
    pub fn endpoints(&self) -> ((f64, f64), (f64, f64)) {
        let (sa, ca) = self.angle.sin_cos();
        let tx = -sa;
        let ty = ca;
        let hl = self.length.max(0.5) * 0.5;
        ((self.x - tx * hl, self.y - ty * hl), (self.x + tx * hl, self.y + ty * hl))
    }

    pub fn contains_point(&self, wx: f64, wy: f64, margin: f64) -> bool {
        let ((ax, ay), (bx, by)) = self.endpoints();
        let abx = bx - ax;
        let aby = by - ay;
        let len2 = abx * abx + aby * aby;
        if len2 < 1e-12 {
            return (wx - self.x).hypot(wy - self.y) <= margin + 0.3;
        }
        let t = (((wx - ax) * abx + (wy - ay) * aby) / len2).clamp(0.0, 1.0);
        let qx = ax + abx * t;
        let qy = ay + aby * t;
        (wx - qx).hypot(wy - qy) <= margin + 0.35
    }

    pub fn reset_runtime(&mut self) {
        let b = self.bins.clamp(16, 128);
        self.profile.clear();
        self.profile.resize(b, 0.0);
        self.total_flux = 0.0;
        self.peak_val = 0.0;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuantumProbe {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default = "default_probe_r")]
    pub radius: f64,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Default for QuantumProbe {
    fn default() -> Self {
        Self {
            id: 0,
            name: "量子概率探针".to_string(),
            x: 3.5,
            y: 0.0,
            radius: 1.5,
            enabled: true,
        }
    }
}

impl QuantumProbe {
    pub fn contains_point(&self, wx: f64, wy: f64, margin: f64) -> bool {
        (wx - self.x).hypot(wy - self.y) <= self.radius.max(0.4) + margin
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct QuantumProbeReading {
    pub prob_in_region: f64,
    pub density_center: f64,
    pub phase_rad: f64,
    pub jx: f64,
    pub jy: f64,
    pub potential_v: f64,
}
