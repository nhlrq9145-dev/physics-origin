//! Localized Relativistic Electromagnetic Field Zones & Spacetime Metric Probes.

use serde::{Deserialize, Serialize};

fn default_true() -> bool {
    true
}
fn default_rect() -> String {
    "rect".to_string()
}
fn default_w() -> f64 {
    6.0
}
fn default_h() -> f64 {
    5.0
}
fn default_r() -> f64 {
    3.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelFieldZone {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default = "default_rect")]
    pub shape: String, // "rect" | "circle"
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
    #[serde(default)]
    pub ex: f64,
    #[serde(default)]
    pub ey: f64,
    #[serde(default)]
    pub bz: f64,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Default for RelFieldZone {
    fn default() -> Self {
        Self {
            id: 0,
            name: "相对论电磁场区".to_string(),
            shape: "rect".to_string(),
            x: 0.0,
            y: 0.0,
            width: 6.0,
            height: 5.0,
            radius: 3.0,
            angle: 0.0,
            ex: 0.0,
            ey: 0.0,
            bz: 1.5,
            enabled: true,
        }
    }
}

impl RelFieldZone {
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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelProbe {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

impl Default for RelProbe {
    fn default() -> Self {
        Self {
            id: 0,
            name: "时空探针".to_string(),
            x: 4.0,
            y: 0.0,
            enabled: true,
        }
    }
}

impl RelProbe {
    pub fn contains_point(&self, wx: f64, wy: f64, pad: f64) -> bool {
        (wx - self.x).hypot(wy - self.y) <= 0.45 + pad
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct RelProbeReading {
    pub inside_horizon: bool,
    pub r: f64,
    pub lapse: f64,
    pub redshift_z: f64,
    pub frame_drag_omega: f64,
    pub circ_beta: f64,
    pub ex: f64,
    pub ey: f64,
    pub bz: f64,
    pub hubble_v: f64,
    pub comoving_r: f64,
}
