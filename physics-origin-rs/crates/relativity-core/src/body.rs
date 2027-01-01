//! RelativisticBody & RelativisticPhoton data structures with exact SR high-γ momentum state & .phso serde.

use serde::{Deserialize, Serialize};

#[inline]
pub fn lorentz_gamma(vx: f64, vy: f64, c: f64) -> f64 {
    let mut b2 = (vx * vx + vy * vy) / (c * c);
    if b2 >= 1.0 {
        b2 = 1.0 - 1e-15;
    }
    1.0 / (1.0 - b2).sqrt()
}

/// IEEE 754 ULP of a finite positive f64 (equivalent to Python's `math.ulp(c)`).
#[inline]
pub fn f64_ulp(x: f64) -> f64 {
    let ax = x.abs();
    let next = f64::from_bits(ax.to_bits() + 1);
    next - ax
}

#[inline]
pub fn hypot3(a: f64, b: f64, c: f64) -> f64 {
    let m = a.abs().max(b.abs()).max(c.abs());
    if m == 0.0 {
        return 0.0;
    }
    let sa = a / m;
    let sb = b / m;
    let sc = c / m;
    m * (sa * sa + sb * sb + sc * sc).sqrt()
}

fn default_role() -> String { "particle".to_string() }
fn default_one() -> f64 { 1.0 }
fn default_radius() -> f64 { 0.25 }
fn default_accel_dir() -> [f64; 2] { [1.0, 0.0] }
fn default_color_body() -> String { "#f5a623".to_string() }
fn default_color_photon() -> String { "#fde047".to_string() }
fn default_none() -> String { "none".to_string() }
fn default_max_trail_body() -> usize { 700 }
fn default_max_trail_photon() -> usize { 900 }
fn default_true() -> bool { true }
fn default_wl() -> f64 { 450.0 }
fn default_kx() -> f64 { 1.0 }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelativisticBody {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default = "default_role")]
    pub role: String, // "black_hole" | "star" | "particle" | "starship" | "clock" | "galaxy" | "newton_ref" | "electron"
    #[serde(default)]
    pub fixed: bool,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default)]
    pub vx: f64,
    #[serde(default)]
    pub vy: f64,
    #[serde(default)]
    pub ux: f64,
    #[serde(default)]
    pub uy: f64,
    #[serde(default = "default_one")]
    pub rest_mass: f64,
    #[serde(default)]
    pub r_s: f64,
    #[serde(default)]
    pub spin_a: f64,
    #[serde(default = "default_radius")]
    pub radius: f64,
    #[serde(default)]
    pub charge: f64,
    #[serde(default)]
    pub force_x: f64,
    #[serde(default)]
    pub force_y: f64,
    #[serde(default)]
    pub proper_accel: f64,
    #[serde(default = "default_accel_dir")]
    pub proper_accel_dir: [f64; 2],
    #[serde(default)]
    pub spring_k: f64,
    #[serde(default)]
    pub spring_ax: f64,
    #[serde(default)]
    pub spring_ay: f64,
    #[serde(default)]
    pub proper_time: f64,
    #[serde(default = "default_one")]
    pub gamma: f64,
    #[serde(default)]
    pub redshift_z: f64,
    #[serde(default = "default_one")]
    pub gr_energy: f64,
    #[serde(default)]
    pub gr_ang_mom: f64,
    #[serde(default)]
    pub kerr_r: f64,
    #[serde(default)]
    pub kerr_phi: f64,
    #[serde(default)]
    pub kerr_ur: f64,
    #[serde(default)]
    pub penrose_split_r: f64,
    #[serde(default)]
    pub penrose_done: bool,
    #[serde(default)]
    pub decay_tau0: f64,
    #[serde(default)]
    pub decayed: bool,
    #[serde(default = "default_color_body")]
    pub color: String,
    #[serde(default)]
    pub captured: bool,
    #[serde(default = "default_none")]
    pub collision_mode: String, // "none" | "elastic" | "inelastic"
    #[serde(default)]
    pub newtonian_only: bool,
    #[serde(default)]
    pub turnaround_dist: f64,
    #[serde(default)]
    pub turnaround_origin: [f64; 2],
    #[serde(default)]
    pub turnaround_done: bool,
    #[serde(default)]
    pub cruise_beta: f64,
    #[serde(default)]
    pub comoving_x: f64,
    #[serde(default)]
    pub comoving_y: f64,
    #[serde(default = "default_max_trail_body")]
    pub max_trail: usize,
    #[serde(default = "default_true")]
    pub alive: bool,

    #[serde(skip)]
    pub trail: Vec<(f64, f64)>,
}

impl Default for RelativisticBody {
    fn default() -> Self {
        Self {
            id: 0,
            name: "相对论天体".to_string(),
            role: "particle".to_string(),
            fixed: false,
            x: 0.0,
            y: 0.0,
            vx: 0.0,
            vy: 0.0,
            ux: 0.0,
            uy: 0.0,
            rest_mass: 1.0,
            r_s: 0.0,
            spin_a: 0.0,
            radius: 0.25,
            charge: 0.0,
            force_x: 0.0,
            force_y: 0.0,
            proper_accel: 0.0,
            proper_accel_dir: [1.0, 0.0],
            spring_k: 0.0,
            spring_ax: 0.0,
            spring_ay: 0.0,
            proper_time: 0.0,
            gamma: 1.0,
            redshift_z: 0.0,
            gr_energy: 1.0,
            gr_ang_mom: 0.0,
            kerr_r: 0.0,
            kerr_phi: 0.0,
            kerr_ur: 0.0,
            penrose_split_r: 0.0,
            penrose_done: false,
            decay_tau0: 0.0,
            decayed: false,
            color: "#f5a623".to_string(),
            captured: false,
            collision_mode: "none".to_string(),
            newtonian_only: false,
            turnaround_dist: 0.0,
            turnaround_origin: [0.0, 0.0],
            turnaround_done: false,
            cruise_beta: 0.0,
            comoving_x: 0.0,
            comoving_y: 0.0,
            max_trail: 700,
            alive: true,
            trail: Vec::new(),
        }
    }
}

impl RelativisticBody {
    pub fn normalize_fields(&mut self) {
        self.rest_mass = self.rest_mass.max(1e-6);
        self.r_s = self.r_s.max(0.0);
        self.spin_a = self.spin_a.clamp(-0.998, 0.998);
        self.radius = self.radius.max(0.05);
        self.spring_k = self.spring_k.max(0.0);
        self.decay_tau0 = self.decay_tau0.max(0.0);
        self.max_trail = self.max_trail.max(2);
        let pl = self.proper_accel_dir[0].hypot(self.proper_accel_dir[1]);
        if pl > 1e-12 {
            self.proper_accel_dir[0] /= pl;
            self.proper_accel_dir[1] /= pl;
        } else {
            self.proper_accel_dir = [1.0, 0.0];
        }
    }

    #[inline]
    pub fn speed(&self) -> f64 {
        self.vx.hypot(self.vy)
    }

    #[inline]
    pub fn can_apply_force(&self) -> bool {
        self.alive
            && !self.fixed
            && !self.captured
            && !self.decayed
            && self.role != "black_hole"
            && self.role != "galaxy"
    }

    #[inline]
    pub fn applied_force_per_mass(&self) -> Option<(f64, f64)> {
        if (self.force_x == 0.0 && self.force_y == 0.0 && self.proper_accel == 0.0)
            || !self.can_apply_force()
        {
            return None;
        }
        Some((
            self.force_x / self.rest_mass + self.proper_accel * self.proper_accel_dir[0],
            self.force_y / self.rest_mass + self.proper_accel * self.proper_accel_dir[1],
        ))
    }

    #[inline]
    pub fn sr_screen_velocity(ux: f64, uy: f64, gamma: f64, c: f64) -> (f64, f64) {
        let mut vx = ux / gamma;
        let mut vy = uy / gamma;
        if gamma > 1e7 {
            let spd = vx.hypot(vy);
            if spd >= c {
                let scale = (c - 2.0 * f64_ulp(c)) / spd;
                vx *= scale;
                vy *= scale;
            }
        }
        (vx, vy)
    }

    #[inline]
    pub fn sr_state(&self, c: f64) -> (f64, f64, f64) {
        if self.newtonian_only {
            return (self.vx, self.vy, 1.0);
        }
        let g = hypot3(1.0, self.ux / c, self.uy / c);
        if g == self.gamma && Self::sr_screen_velocity(self.ux, self.uy, g, c) == (self.vx, self.vy)
        {
            return (self.ux, self.uy, g);
        }
        let g2 = lorentz_gamma(self.vx, self.vy, c);
        (g2 * self.vx, g2 * self.vy, g2)
    }

    #[inline]
    pub fn set_sr_momentum_per_mass(&mut self, ux: f64, uy: f64, c: f64) {
        self.ux = ux;
        self.uy = uy;
        if self.newtonian_only {
            self.gamma = 1.0;
            self.vx = ux;
            self.vy = uy;
            return;
        }
        self.gamma = hypot3(1.0, ux / c, uy / c);
        let (vx, vy) = Self::sr_screen_velocity(ux, uy, self.gamma, c);
        self.vx = vx;
        self.vy = vy;
    }

    #[inline]
    pub fn relativistic_energy(&self, c: f64) -> f64 {
        if self.newtonian_only {
            return self.rest_mass * c * c
                + 0.5 * self.rest_mass * (self.vx * self.vx + self.vy * self.vy);
        }
        let (_, _, g) = self.sr_state(c);
        g * self.rest_mass * c * c
    }

    #[inline]
    pub fn relativistic_momentum(&self, c: f64) -> (f64, f64) {
        let (ux, uy, _) = self.sr_state(c);
        (self.rest_mass * ux, self.rest_mass * uy)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelativisticPhoton {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default = "default_kx")]
    pub kx: f64,
    #[serde(default)]
    pub ky: f64,
    #[serde(default = "default_one")]
    pub energy: f64,
    #[serde(default)]
    pub b_impact: f64,
    #[serde(default)]
    pub emit_r: f64,
    #[serde(default = "default_wl")]
    pub wavelength_nm: f64,
    #[serde(default = "default_wl")]
    pub obs_wavelength_nm: f64,
    #[serde(default)]
    pub shapiro_delay_active: bool,
    #[serde(default)]
    pub flat_reference: bool,
    #[serde(default)]
    pub compton_scatter_deg: f64,
    #[serde(default)]
    pub compton_done: bool,
    #[serde(default = "default_color_photon")]
    pub color: String,
    #[serde(default)]
    pub captured: bool,
    #[serde(default = "default_max_trail_photon")]
    pub max_trail: usize,

    #[serde(skip)]
    pub trail: Vec<(f64, f64)>,
}

impl Default for RelativisticPhoton {
    fn default() -> Self {
        Self {
            id: 0,
            name: "光子".to_string(),
            x: -15.0,
            y: 3.0,
            kx: 1.0,
            ky: 0.0,
            energy: 1.0,
            b_impact: 3.0,
            emit_r: 15.297,
            wavelength_nm: 450.0,
            obs_wavelength_nm: 450.0,
            shapiro_delay_active: false,
            flat_reference: false,
            compton_scatter_deg: 0.0,
            compton_done: false,
            color: "#fde047".to_string(),
            captured: false,
            max_trail: 900,
            trail: Vec::new(),
        }
    }
}

impl RelativisticPhoton {
    pub fn normalize_new(&mut self, preserve_affine: bool) {
        if !preserve_affine {
            let km = self.kx.hypot(self.ky);
            if km > 0.0 {
                self.kx /= km;
                self.ky /= km;
            } else {
                self.kx = 1.0;
                self.ky = 0.0;
            }
        }
        if self.energy <= 0.0 {
            self.energy = 1e-4;
        }
        if self.obs_wavelength_nm <= 0.0 {
            self.obs_wavelength_nm = self.wavelength_nm;
        }
        self.max_trail = self.max_trail.max(2);
    }
}
