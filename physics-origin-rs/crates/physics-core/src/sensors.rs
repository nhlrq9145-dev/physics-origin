//! Interactive Lab Apparatus & Measurement Instruments:
//! - ParticleEmitter (continuous beam / electron gun / projectile launcher)
//! - AbsorberSink (particle detector screen / energy & momentum sink)
//! - Photogate (exact linear-interpolated beam crossing timer & velocity gate)
//! - FieldProbe (live spatial field & acceleration probe)

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

fn default_true() -> bool {
    true
}
fn default_one() -> f64 {
    1.0
}
fn default_emit_rate() -> f64 {
    2.5
}
fn default_emit_speed() -> f64 {
    6.0
}
fn default_emit_radius() -> f64 {
    0.22
}
fn default_emit_shape() -> String {
    "circle".to_string()
}
fn default_emit_color() -> String {
    "#38d9f5".to_string()
}
fn default_max_spawned() -> usize {
    40
}
fn default_gate_len() -> f64 {
    2.4
}
fn default_abs_w() -> f64 {
    0.5
}
fn default_abs_h() -> f64 {
    3.2
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParticleEmitter {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default)]
    pub angle: f64,
    #[serde(default = "default_emit_rate")]
    pub rate_hz: f64,
    #[serde(default = "default_emit_speed")]
    pub speed: f64,
    #[serde(default)]
    pub spread_deg: f64,
    #[serde(default = "default_one")]
    pub mass: f64,
    #[serde(default = "default_emit_radius")]
    pub radius: f64,
    #[serde(default)]
    pub charge: f64,
    #[serde(default = "default_emit_shape")]
    pub shape: String, // "particle" | "circle" | "box"
    #[serde(default = "default_emit_color")]
    pub color: String,
    #[serde(default = "default_max_spawned")]
    pub max_spawned: usize,
    #[serde(default = "default_true")]
    pub enabled: bool,

    #[serde(skip)]
    pub next_emit_time: f64,
    #[serde(skip)]
    pub spawned_count: usize,
}

impl Default for ParticleEmitter {
    fn default() -> Self {
        Self {
            id: 0,
            name: "粒子发射器".to_string(),
            x: -4.0,
            y: 3.0,
            angle: 0.0,
            rate_hz: 2.5,
            speed: 6.0,
            spread_deg: 0.0,
            mass: 1.0,
            radius: 0.22,
            charge: 0.0,
            shape: "circle".to_string(),
            color: "#38d9f5".to_string(),
            max_spawned: 40,
            enabled: true,
            next_emit_time: 0.0,
            spawned_count: 0,
        }
    }
}

impl ParticleEmitter {
    pub fn contains_point(&self, wx: f64, wy: f64, margin: f64) -> bool {
        (wx - self.x).hypot(wy - self.y) <= 0.38 + margin
    }

    pub fn reset_runtime(&mut self) {
        self.next_emit_time = 0.0;
        self.spawned_count = 0;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AbsorberSink {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default = "default_abs_w")]
    pub width: f64,
    #[serde(default = "default_abs_h")]
    pub height: f64,
    #[serde(default)]
    pub angle: f64,
    #[serde(default = "default_true")]
    pub enabled: bool,

    #[serde(skip)]
    pub absorbed_count: usize,
    #[serde(skip)]
    pub absorbed_energy: f64,
    #[serde(skip)]
    pub absorbed_px: f64,
    #[serde(skip)]
    pub absorbed_py: f64,
}

impl Default for AbsorberSink {
    fn default() -> Self {
        Self {
            id: 0,
            name: "吸收探测板".to_string(),
            x: 5.0,
            y: 2.5,
            width: 0.5,
            height: 3.2,
            angle: 0.0,
            enabled: true,
            absorbed_count: 0,
            absorbed_energy: 0.0,
            absorbed_px: 0.0,
            absorbed_py: 0.0,
        }
    }
}

impl AbsorberSink {
    pub fn contains_point(&self, wx: f64, wy: f64, pad: f64) -> bool {
        let dx = wx - self.x;
        let dy = wy - self.y;
        let (s, c) = (-self.angle).sin_cos();
        let lx = dx * c - dy * s;
        let ly = dx * s + dy * c;
        lx.abs() <= self.width * 0.5 + pad && ly.abs() <= self.height * 0.5 + pad
    }

    pub fn reset_runtime(&mut self) {
        self.absorbed_count = 0;
        self.absorbed_energy = 0.0;
        self.absorbed_px = 0.0;
        self.absorbed_py = 0.0;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Photogate {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default)]
    pub angle: f64, // 0 = vertical laser beam (measures horizontal passage)
    #[serde(default = "default_gate_len")]
    pub length: f64,
    #[serde(default = "default_true")]
    pub enabled: bool,

    #[serde(skip)]
    pub trigger_count: usize,
    #[serde(skip)]
    pub last_time: f64,
    #[serde(skip)]
    pub prev_time: f64,
    #[serde(skip)]
    pub last_dt: f64,
    #[serde(skip)]
    pub last_speed: f64,
    #[serde(skip)]
    pub last_body_name: String,
    #[serde(skip)]
    pub prev_sides: HashMap<u64, f64>,
}

impl Default for Photogate {
    fn default() -> Self {
        Self {
            id: 0,
            name: "光电门".to_string(),
            x: 0.0,
            y: 2.0,
            angle: 0.0,
            length: 2.4,
            enabled: true,
            trigger_count: 0,
            last_time: 0.0,
            prev_time: 0.0,
            last_dt: 0.0,
            last_speed: 0.0,
            last_body_name: String::new(),
            prev_sides: HashMap::new(),
        }
    }
}

impl Photogate {
    /// Returns laser endpoints `(ax, ay, bx, by)` and unit normal `(nx, ny)` perpendicular to the beam.
    pub fn endpoints_and_normal(&self) -> ((f64, f64), (f64, f64), (f64, f64)) {
        // Default angle = 0 -> vertical beam along +Y, normal along +X
        let (sa, ca) = self.angle.sin_cos();
        let tx = -sa;
        let ty = ca;
        let nx = ca;
        let ny = sa;
        let hl = self.length.max(0.2) * 0.5;
        (
            (self.x - tx * hl, self.y - ty * hl),
            (self.x + tx * hl, self.y + ty * hl),
            (nx, ny),
        )
    }

    pub fn contains_point(&self, wx: f64, wy: f64, margin: f64) -> bool {
        let ((ax, ay), (bx, by), _) = self.endpoints_and_normal();
        let abx = bx - ax;
        let aby = by - ay;
        let len2 = abx * abx + aby * aby;
        if len2 < 1e-12 {
            return (wx - self.x).hypot(wy - self.y) <= margin + 0.2;
        }
        let t = (((wx - ax) * abx + (wy - ay) * aby) / len2).clamp(0.0, 1.0);
        let qx = ax + abx * t;
        let qy = ay + aby * t;
        (wx - qx).hypot(wy - qy) <= margin + 0.16
    }

    pub fn reset_runtime(&mut self) {
        self.trigger_count = 0;
        self.last_time = 0.0;
        self.prev_time = 0.0;
        self.last_dt = 0.0;
        self.last_speed = 0.0;
        self.last_body_name.clear();
        self.prev_sides.clear();
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldProbe {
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

impl Default for FieldProbe {
    fn default() -> Self {
        Self {
            id: 0,
            name: "场强探针".to_string(),
            x: 0.0,
            y: 2.5,
            enabled: true,
        }
    }
}

impl FieldProbe {
    pub fn contains_point(&self, wx: f64, wy: f64, margin: f64) -> bool {
        (wx - self.x).hypot(wy - self.y) <= 0.30 + margin
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ProbeReading {
    pub ex: f64,
    pub ey: f64,
    pub bz: f64,
    pub wind_vx: f64,
    pub wind_vy: f64,
    pub accel_x: f64,
    pub accel_y: f64,
}
