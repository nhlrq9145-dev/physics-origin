//! Spatially Bounded Electromagnetic Field Zones (E, B, ∇B, RF AC).

use serde::{Deserialize, Serialize};
use std::f64::consts::TAU;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldZone {
    pub id: u64,
    pub name: String,
    pub shape: String, // "rect" | "circle"
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub radius: f64,
    pub angle: f64,
    pub ex: f64,
    pub ey: f64,
    pub bz: f64,
    #[serde(default)]
    pub grad_bx: f64,
    #[serde(default)]
    pub grad_by: f64,
    #[serde(default = "default_waveform")]
    pub waveform: String, // "constant" | "sine"
    #[serde(default = "default_one")]
    pub freq: f64,
    #[serde(default)]
    pub phase_deg: f64,
    // Wind / Local Viscous Fluid Velocity Field
    #[serde(default)]
    pub wind_vx: f64,
    #[serde(default)]
    pub wind_vy: f64,
    #[serde(default)]
    pub wind_drag: f64,
    #[serde(default)]
    pub local_damping: f64,
    // Radial Central Force Source ("none" | "inv_sq" | "harmonic")
    #[serde(default = "default_none_law")]
    pub central_law: String,
    #[serde(default)]
    pub central_strength: f64,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_waveform() -> String {
    "constant".to_string()
}
fn default_none_law() -> String {
    "none".to_string()
}
fn default_one() -> f64 {
    1.0
}
fn default_true() -> bool {
    true
}

impl Default for FieldZone {
    fn default() -> Self {
        Self {
            id: 0,
            name: "电磁场区".to_string(),
            shape: "rect".to_string(),
            x: 0.0,
            y: 2.4,
            width: 3.6,
            height: 2.8,
            radius: 1.8,
            angle: 0.0,
            ex: 0.0,
            ey: 0.0,
            bz: 1.0,
            grad_bx: 0.0,
            grad_by: 0.0,
            waveform: "constant".to_string(),
            freq: 1.0,
            phase_deg: 0.0,
            wind_vx: 0.0,
            wind_vy: 0.0,
            wind_drag: 0.0,
            local_damping: 0.0,
            central_law: "none".to_string(),
            central_strength: 0.0,
            enabled: true,
        }
    }
}

impl FieldZone {
    pub fn contains_point(&self, wx: f64, wy: f64) -> bool {
        if !self.enabled {
            return false;
        }
        let dx = wx - self.x;
        let dy = wy - self.y;
        if self.shape == "circle" {
            return dx * dx + dy * dy <= self.radius * self.radius;
        }
        if self.angle == 0.0 {
            return dx.abs() <= self.width * 0.5 && dy.abs() <= self.height * 0.5;
        }
        let (s, c) = (-self.angle).sin_cos();
        let lx = dx * c - dy * s;
        let ly = dx * s + dy * c;
        lx.abs() <= self.width * 0.5 && ly.abs() <= self.height * 0.5
    }

    pub fn sample_at(&self, wx: f64, wy: f64, eval_time: f64) -> Option<(f64, f64, f64)> {
        if !self.enabled {
            return None;
        }
        let dx = wx - self.x;
        let dy = wy - self.y;
        let (lx, ly) = if self.shape == "circle" {
            if dx * dx + dy * dy > self.radius * self.radius {
                return None;
            }
            if self.angle == 0.0 {
                (dx, dy)
            } else {
                let (s, c) = (-self.angle).sin_cos();
                (dx * c - dy * s, dx * s + dy * c)
            }
        } else {
            let (lx, ly) = if self.angle == 0.0 {
                (dx, dy)
            } else {
                let (s, c) = (-self.angle).sin_cos();
                (dx * c - dy * s, dx * s + dy * c)
            };
            if lx.abs() > self.width * 0.5 || ly.abs() > self.height * 0.5 {
                return None;
            }
            (lx, ly)
        };

        let mut mod_val = 1.0;
        if self.waveform == "sine" {
            let f = if self.freq != 0.0 { self.freq } else { 1.0 };
            mod_val = (TAU * f * eval_time + self.phase_deg.to_radians()).cos();
        }

        let mut bz_base = self.bz;
        if self.grad_bx != 0.0 || self.grad_by != 0.0 {
            bz_base += self.grad_bx * lx + self.grad_by * ly;
        }

        let bz_out = if self.waveform == "sine" && self.ex == 0.0 && self.ey == 0.0 {
            bz_base * mod_val
        } else {
            bz_base
        };
        Some((self.ex * mod_val, self.ey * mod_val, bz_out))
    }

    /// Sample wind velocity and local aerodynamic / Stokes damping inside this zone.
    pub fn sample_wind_at(&self, wx: f64, wy: f64, eval_time: f64) -> Option<(f64, f64, f64, f64)> {
        if !self.enabled || (self.wind_drag <= 0.0 && self.local_damping <= 0.0) {
            return None;
        }
        if !self.contains_point(wx, wy) {
            return None;
        }
        let mod_val = if self.waveform == "sine" {
            let f = if self.freq != 0.0 { self.freq } else { 1.0 };
            (TAU * f * eval_time + self.phase_deg.to_radians()).cos()
        } else {
            1.0
        };
        Some((
            self.wind_vx * mod_val,
            self.wind_vy * mod_val,
            self.wind_drag.max(0.0),
            self.local_damping.max(0.0),
        ))
    }

    /// Sample exact conservative radial central force `(fx, fy, potential_energy)` toward/away from zone center.
    /// Potential is C^0-continuous at the effective zone boundary so energy conservation holds cleanly.
    pub fn sample_central_force(&self, wx: f64, wy: f64, mass: f64) -> Option<(f64, f64, f64)> {
        if !self.enabled || self.central_law == "none" || self.central_strength == 0.0 {
            return None;
        }
        if !self.contains_point(wx, wy) {
            return None;
        }
        let dx = wx - self.x;
        let dy = wy - self.y;
        let r2 = dx * dx + dy * dy;
        let r_bound = if self.shape == "circle" {
            self.radius.max(0.25)
        } else {
            0.5 * self.width.hypot(self.height).max(0.5)
        };
        let k = self.central_strength;
        match self.central_law.as_str() {
            "inv_sq" => {
                // Softened exact central potential U(r) = k*m/sqrt(r^2+eps^2) - k*m/sqrt(R^2+eps^2)
                // F = -grad(U) = k*m / (r^2 + eps^2)^(3/2) * (dx, dy)  [k < 0 attractive, k > 0 repulsive]
                let eps2 = 0.25_f64 * 0.25_f64;
                let rs2 = r2 + eps2;
                let rs = rs2.sqrt();
                let r_edge = (r_bound * r_bound + eps2).sqrt();
                let coeff = (k * mass) / (rs2 * rs);
                let pot = k * mass * (1.0 / rs - 1.0 / r_edge);
                Some((coeff * dx, coeff * dy, pot))
            }
            "harmonic" => {
                // Exact isotropic harmonic potential U(r) = -0.5 * k * m * (r^2 - R^2)
                // F = -grad(U) = k * m * (dx, dy)  [k < 0 attractive Hooke well, k > 0 repulsive]
                let pot = -0.5 * k * mass * (r2 - r_bound * r_bound);
                Some((k * mass * dx, k * mass * dy, pot))
            }
            _ => None,
        }
    }
}
