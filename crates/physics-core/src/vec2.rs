//! 2D `f64` vector math and exact shoelace polygon mass-property geometry.

use serde::{Deserialize, Serialize};
use std::f64::consts::TAU;

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Vec2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    #[inline]
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    #[inline]
    pub fn dot(self, o: Self) -> f64 {
        self.x * o.x + self.y * o.y
    }

    #[inline]
    pub fn cross(self, o: Self) -> f64 {
        self.x * o.y - self.y * o.x
    }

    #[inline]
    pub fn length_sq(self) -> f64 {
        self.x * self.x + self.y * self.y
    }

    #[inline]
    pub fn length(self) -> f64 {
        self.x.hypot(self.y)
    }

    #[inline]
    pub fn normalized(self) -> Self {
        let len = self.length();
        if len > 1e-12 {
            Self::new(self.x / len, self.y / len)
        } else {
            Self::new(1.0, 0.0)
        }
    }

    #[inline]
    pub fn rotated(self, angle: f64) -> Self {
        let (s, c) = angle.sin_cos();
        Self::new(self.x * c - self.y * s, self.x * s + self.y * c)
    }
}

#[inline]
pub fn clamp_f64(val: f64, lo: f64, hi: f64) -> f64 {
    if val < lo {
        lo
    } else if val > hi {
        hi
    } else {
        val
    }
}

#[inline]
pub fn wrap_angle_diff(a: f64) -> f64 {
    (a + std::f64::consts::PI).rem_euclid(TAU) - std::f64::consts::PI
}

#[derive(Debug, Clone)]
pub struct PolygonMassProps {
    pub area: f64,
    pub centroid_offset: Vec2,
    pub local_verts: Vec<Vec2>,
    pub local_normals: Vec<Vec2>,
    pub unit_inertia: f64,
    pub bound_radius: f64,
}

/// Exact shoelace area, centroid, recentered CCW vertices, outward edge normals,
/// unit-mass moment of inertia `I / m`, and bounding radius.
pub fn compute_polygon_mass_props(raw_verts: &[Vec2]) -> PolygonMassProps {
    let mut verts: Vec<Vec2> = raw_verts.to_vec();
    let n = verts.len();
    assert!(n >= 3, "polygon requires at least 3 vertices");

    let mut twice_area = 0.0;
    for i in 0..n {
        let a = verts[i];
        let b = verts[(i + 1) % n];
        twice_area += a.x * b.y - a.y * b.x;
    }

    if twice_area < 0.0 {
        verts.reverse();
        twice_area = -twice_area;
    }

    let area = (0.5 * twice_area).max(1e-8);
    let mut cx = 0.0;
    let mut cy = 0.0;
    for i in 0..n {
        let a = verts[i];
        let b = verts[(i + 1) % n];
        let cr = a.x * b.y - a.y * b.x;
        cx += (a.x + b.x) * cr;
        cy += (a.y + b.y) * cr;
    }
    cx /= 6.0 * area;
    cy /= 6.0 * area;

    let centered: Vec<Vec2> = verts
        .iter()
        .map(|v| Vec2::new(v.x - cx, v.y - cy))
        .collect();

    let mut numer = 0.0;
    let mut denom = 0.0;
    for i in 0..n {
        let a = centered[i];
        let b = centered[(i + 1) % n];
        let cr = (a.x * b.y - a.y * b.x).abs();
        let term = a.x * a.x + a.y * a.y + a.x * b.x + a.y * b.y + b.x * b.x + b.y * b.y;
        numer += cr * term;
        denom += cr;
    }
    let unit_inertia = if denom > 1e-12 {
        numer / (6.0 * denom)
    } else {
        0.01
    };

    let mut normals = Vec::with_capacity(n);
    let mut bound_radius = 0.0_f64;
    for i in 0..n {
        let a = centered[i];
        let b = centered[(i + 1) % n];
        normals.push(Vec2::new(b.y - a.y, -(b.x - a.x)).normalized());
        bound_radius = bound_radius.max(a.length());
    }

    PolygonMassProps {
        area,
        centroid_offset: Vec2::new(cx, cy),
        local_verts: centered,
        local_normals: normals,
        unit_inertia,
        bound_radius,
    }
}
