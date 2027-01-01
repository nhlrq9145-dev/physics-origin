//! Exact Geometrical Optics Engine: Snell's Law, Fresnel Reflectance, TIR, 7-λ Cauchy Dispersion & Spherical Lenses.

use crate::body::{RigidBody, ShapeKind};
use serde::{Deserialize, Serialize};
use std::f64::consts::{PI, TAU};

pub const WHITE_SPECTRUM_NM: [f64; 7] = [680.0, 625.0, 585.0, 535.0, 492.0, 452.0, 410.0];

pub fn wavelength_to_hex(nm: f64) -> &'static str {
    if nm >= 645.0 {
        "#ff4d5a"
    } else if nm >= 600.0 {
        "#ff8c3a"
    } else if nm >= 565.0 {
        "#ffd43b"
    } else if nm >= 510.0 {
        "#38e578"
    } else if nm >= 475.0 {
        "#2ad4f5"
    } else if nm >= 435.0 {
        "#5c7cfa"
    } else {
        "#b166ff"
    }
}

pub fn wavelength_to_rgb(nm: f64) -> [u8; 3] {
    if nm >= 645.0 {
        [255, 77, 90]
    } else if nm >= 600.0 {
        [255, 140, 58]
    } else if nm >= 565.0 {
        [255, 212, 59]
    } else if nm >= 510.0 {
        [56, 229, 120]
    } else if nm >= 475.0 {
        [42, 212, 245]
    } else if nm >= 435.0 {
        [92, 124, 250]
    } else {
        [177, 102, 255]
    }
}

#[inline]
pub fn refractive_index_at_wavelength(body: &RigidBody, wavelength_nm: f64) -> f64 {
    let n0 = body.refractive_index.max(1.0);
    let disp = body.dispersion;
    if disp.abs() < 1e-6 {
        return n0;
    }
    let lam = if wavelength_nm > 0.0 {
        wavelength_nm.clamp(380.0, 750.0)
    } else {
        589.0
    };
    let inv_lam2 = 1e6 / (lam * lam);
    let inv_d2 = 1e6 / (589.0 * 589.0);
    let cauchy_norm = (inv_lam2 - inv_d2) / 3.0;
    (n0 + disp * cauchy_norm * 2.2).max(1.001)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RaySource {
    pub id: u64,
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub angle: f64,
    pub mode: String, // "single" | "parallel" | "fan" | "white"
    pub ray_count: usize,
    pub spread: f64,
    pub wavelength_nm: f64,
    pub max_bounces: usize,
    pub enabled: bool,
}

impl Default for RaySource {
    fn default() -> Self {
        Self {
            id: 0,
            name: "光学光源".to_string(),
            x: -5.5,
            y: 2.5,
            angle: 0.0,
            mode: "parallel".to_string(),
            ray_count: 7,
            spread: 1.6,
            wavelength_nm: 532.0,
            max_bounces: 16,
            enabled: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RaySegment {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
    pub color: String,
    pub intensity: f64,
    pub is_white_core: bool,
    pub wavelength_nm: f64,
}

#[derive(Debug, Clone)]
struct ActiveRay {
    ox: f64,
    oy: f64,
    dx: f64,
    dy: f64,
    wavelength_nm: f64,
    color: String,
    is_white_parent: bool,
    intensity: f64,
    depth: usize,
    max_bounces: usize,
}

impl RaySource {
    pub fn contains_point(&self, wx: f64, wy: f64, pad: f64) -> bool {
        (wx - self.x).hypot(wy - self.y) <= 0.28 + pad
    }

    fn emit_initial_rays(&self, out: &mut Vec<ActiveRay>) {
        if !self.enabled {
            return;
        }
        let (sin_a, cos_a) = self.angle.sin_cos();
        let perp_x = -sin_a;
        let perp_y = cos_a;

        match self.mode.as_str() {
            "single" => {
                out.push(ActiveRay {
                    ox: self.x,
                    oy: self.y,
                    dx: cos_a,
                    dy: sin_a,
                    wavelength_nm: self.wavelength_nm,
                    color: wavelength_to_hex(self.wavelength_nm).to_string(),
                    is_white_parent: false,
                    intensity: 1.0,
                    depth: 0,
                    max_bounces: self.max_bounces,
                });
            }
            "white" => {
                for &nm in &WHITE_SPECTRUM_NM {
                    out.push(ActiveRay {
                        ox: self.x,
                        oy: self.y,
                        dx: cos_a,
                        dy: sin_a,
                        wavelength_nm: nm,
                        color: wavelength_to_hex(nm).to_string(),
                        is_white_parent: true,
                        intensity: 0.95,
                        depth: 0,
                        max_bounces: self.max_bounces,
                    });
                }
            }
            "parallel" => {
                let count = self.ray_count.max(1);
                let half_w = (self.spread * 0.5).max(0.05);
                let col = wavelength_to_hex(self.wavelength_nm).to_string();
                for i in 0..count {
                    let u = if count == 1 {
                        0.0
                    } else {
                        (i as f64 / (count - 1) as f64) * 2.0 - 1.0
                    };
                    let off = u * half_w;
                    out.push(ActiveRay {
                        ox: self.x + perp_x * off,
                        oy: self.y + perp_y * off,
                        dx: cos_a,
                        dy: sin_a,
                        wavelength_nm: self.wavelength_nm,
                        color: col.clone(),
                        is_white_parent: false,
                        intensity: 0.92,
                        depth: 0,
                        max_bounces: self.max_bounces,
                    });
                }
            }
            "fan" => {
                let count = self.ray_count.max(2);
                let half_cone = (self.spread * 0.5).clamp(0.05, PI * 0.95);
                let col = wavelength_to_hex(self.wavelength_nm).to_string();
                for i in 0..count {
                    let u = (i as f64 / (count - 1) as f64) * 2.0 - 1.0;
                    let ang = self.angle + u * half_cone;
                    let (sa, ca) = ang.sin_cos();
                    out.push(ActiveRay {
                        ox: self.x,
                        oy: self.y,
                        dx: ca,
                        dy: sa,
                        wavelength_nm: self.wavelength_nm,
                        color: col.clone(),
                        is_white_parent: false,
                        intensity: 0.9,
                        depth: 0,
                        max_bounces: self.max_bounces,
                    });
                }
            }
            _ => {}
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum LensKind {
    Biconvex,
    Planoconvex,
    Biconcave,
}

#[derive(Debug, Clone, Copy)]
pub struct LensSpec {
    pub kind: LensKind,
    pub half_h: f64,
    pub r: f64,
    pub sag: f64,
    pub cx_l: f64,
    pub cx_r: f64,
    pub half_edge: f64,
    pub x_flat: f64,
    pub x_rim_r: f64,
}

pub fn get_lens_spec(body: &RigidBody) -> LensSpec {
    let half_h = (body.height * 0.5).max(0.2);
    let r = body.lens_radius.max(half_h * 1.06);
    let sag = r - (r * r - half_h * half_h).max(0.0).sqrt();
    if body.lens_type == "biconvex" {
        let tc = body.width.max(2.0 * sag + 0.08);
        LensSpec {
            kind: LensKind::Biconvex,
            half_h,
            r,
            sag,
            cx_l: r - tc * 0.5,
            cx_r: -r + tc * 0.5,
            half_edge: tc * 0.5 - sag,
            x_flat: 0.0,
            x_rim_r: 0.0,
        }
    } else if body.lens_type == "planoconvex" {
        let tc = body.width.max(sag + 0.1);
        let x_flat = -tc * 0.5;
        let cx_r = x_flat + tc - r;
        let x_rim_r = cx_r + (r * r - half_h * half_h).max(0.0).sqrt();
        LensSpec {
            kind: LensKind::Planoconvex,
            half_h,
            r,
            sag,
            cx_l: 0.0,
            cx_r,
            half_edge: 0.0,
            x_flat,
            x_rim_r,
        }
    } else {
        let tw = (body.width * 0.45).min(0.36).max(0.12);
        let half_edge = tw * 0.5 + sag;
        LensSpec {
            kind: LensKind::Biconcave,
            half_h,
            r,
            sag,
            cx_l: -r - tw * 0.5,
            cx_r: r + tw * 0.5,
            half_edge,
            x_flat: 0.0,
            x_rim_r: 0.0,
        }
    }
}

fn intersect_ray_lens_local(ox: f64, oy: f64, dx: f64, dy: f64, spec: LensSpec) -> Option<(f64, f64, f64)> {
    const EPS: f64 = 1e-5;
    let mut best_t = f64::INFINITY;
    let mut best_nx = 0.0;
    let mut best_ny = 0.0;
    let r = spec.r;
    let r2 = r * r;
    let half_h = spec.half_h;

    let mut solve_circle = |cx: f64, r_sign: f64, check: &dyn Fn(f64, f64) -> bool| {
        let fx = ox - cx;
        let fy = oy;
        let b = fx * dx + fy * dy;
        let c = fx * fx + fy * fy - r2;
        let disc = b * b - c;
        if disc < 0.0 {
            return;
        }
        let s = disc.sqrt();
        let inv_r = (1.0 / r) * r_sign;
        for t in [-b - s, -b + s] {
            if t > EPS && t < best_t {
                let px = ox + dx * t;
                let py = oy + dy * t;
                if py.abs() <= half_h + 1e-5 && check(px, py) {
                    best_t = t;
                    best_nx = (px - cx) * inv_r;
                    best_ny = py * inv_r;
                }
            }
        }
    };

    match spec.kind {
        LensKind::Biconvex => {
            let cx_r = spec.cx_r;
            let cx_l = spec.cx_l;
            solve_circle(cx_l, 1.0, &|px, py| (px - cx_r).powi(2) + py * py <= r2 + 1e-4);
            solve_circle(cx_r, 1.0, &|px, py| (px - cx_l).powi(2) + py * py <= r2 + 1e-4);
            if dy.abs() > 1e-8 && spec.half_edge > 1e-4 {
                for sy in [-1.0, 1.0] {
                    let t = (sy * half_h - oy) / dy;
                    if t > EPS && t < best_t {
                        let px = ox + dx * t;
                        if px.abs() <= spec.half_edge + 1e-5 {
                            best_t = t;
                            best_nx = 0.0;
                            best_ny = sy;
                        }
                    }
                }
            }
        }
        LensKind::Planoconvex => {
            let x_flat = spec.x_flat;
            solve_circle(spec.cx_r, 1.0, &|px, _py| px >= x_flat - 1e-4);
            if dx.abs() > 1e-8 {
                let t = (x_flat - ox) / dx;
                if t > EPS && t < best_t {
                    let py = oy + dy * t;
                    if py.abs() <= half_h + 1e-5 {
                        best_t = t;
                        best_nx = -1.0;
                        best_ny = 0.0;
                    }
                }
            }
            if dy.abs() > 1e-8 {
                for sy in [-1.0, 1.0] {
                    let t = (sy * half_h - oy) / dy;
                    if t > EPS && t < best_t {
                        let px = ox + dx * t;
                        if px >= x_flat - 1e-5 && px <= spec.x_rim_r + 1e-5 {
                            best_t = t;
                            best_nx = 0.0;
                            best_ny = sy;
                        }
                    }
                }
            }
        }
        LensKind::Biconcave => {
            solve_circle(spec.cx_l, -1.0, &|px, _py| px <= 0.0);
            solve_circle(spec.cx_r, -1.0, &|px, _py| px >= 0.0);
            if dy.abs() > 1e-8 {
                for sy in [-1.0, 1.0] {
                    let t = (sy * half_h - oy) / dy;
                    if t > EPS && t < best_t {
                        let px = ox + dx * t;
                        if px.abs() <= spec.half_edge + 1e-5 {
                            best_t = t;
                            best_nx = 0.0;
                            best_ny = sy;
                        }
                    }
                }
            }
        }
    }

    if best_t.is_finite() {
        Some((best_t, best_nx, best_ny))
    } else {
        None
    }
}

fn intersect_ray_body(ox: f64, oy: f64, dx: f64, dy: f64, body: &RigidBody) -> Option<(f64, f64, f64)> {
    const EPS: f64 = 1e-5;

    // 1. Spherical lens
    if body.optical_mode == "glass" && body.lens_type != "none" && !body.lens_type.is_empty() {
        let (s, c) = (-body.angle).sin_cos();
        let rx = ox - body.x;
        let ry = oy - body.y;
        let lox = rx * c - ry * s;
        let loy = rx * s + ry * c;
        let ldx = dx * c - dy * s;
        let ldy = dx * s + dy * c;
        let (t, hnx, hny) = intersect_ray_lens_local(lox, loy, ldx, ldy, get_lens_spec(body))?;
        let (ws, wc) = body.angle.sin_cos();
        return Some((t, hnx * wc - hny * ws, hnx * ws + hny * wc));
    }

    // 2. Circle / Rod lens
    if body.is_round() {
        let fx = ox - body.x;
        let fy = oy - body.y;
        let r = body.radius;
        let b = fx * dx + fy * dy;
        let c = fx * fx + fy * fy - r * r;
        if c > 0.0 && b > 0.0 {
            return None;
        }
        let disc = b * b - c;
        if disc < 0.0 {
            return None;
        }
        let s = disc.sqrt();
        let mut t = -b - s;
        if t <= EPS {
            t = -b + s;
        }
        if t <= EPS {
            return None;
        }
        let px = ox + dx * t;
        let py = oy + dy * t;
        return Some((t, (px - body.x) / r, (py - body.y) / r));
    }

    // 3. Spherical / Circular arc mirror
    if body.shape == ShapeKind::Arc {
        let wc = body.get_world_arc_center();
        let r = body.radius;
        let fx = ox - wc.x;
        let fy = oy - wc.y;
        let b = fx * dx + fy * dy;
        let c = fx * fx + fy * fy - r * r;
        let disc = b * b - c;
        if disc < 0.0 {
            return None;
        }
        let s = disc.sqrt();
        let start_a = (body.arc_start + body.angle).rem_euclid(TAU);
        for t in [-b - s, -b + s] {
            if t <= EPS {
                continue;
            }
            let px = ox + dx * t;
            let py = oy + dy * t;
            let ang = (py - wc.y).atan2(px - wc.x).rem_euclid(TAU);
            let rel = (ang - start_a).rem_euclid(TAU);
            if rel <= body.arc_sweep + 1e-4 {
                return Some((t, (px - wc.x) / r, (py - wc.y) / r));
            }
        }
        return None;
    }

    // 4. Convex polygon
    let verts = &body.world_verts;
    let norms = &body.world_normals;
    let m = verts.len();
    if m < 3 {
        return None;
    }
    let fbx = ox - body.x;
    let fby = oy - body.y;
    let proj = -(fbx * dx + fby * dy);
    let perp2 = fbx * fbx + fby * fby - proj * proj;
    let br = body.bound_radius + 0.05;
    if perp2 > br * br {
        return None;
    }

    let mut best_t = f64::INFINITY;
    let mut best_nx = 0.0;
    let mut best_ny = 0.0;
    for i in 0..m {
        let a = verts[i];
        let b = verts[(i + 1) % m];
        let ex = b.x - a.x;
        let ey = b.y - a.y;
        let denom = dx * ey - dy * ex;
        if denom.abs() < 1e-10 {
            continue;
        }
        let aox = a.x - ox;
        let aoy = a.y - oy;
        let t = (aox * ey - aoy * ex) / denom;
        if t <= EPS || t >= best_t {
            continue;
        }
        let u = (aox * dy - aoy * dx) / denom;
        if (-1e-6..=1.0 + 1e-6).contains(&u) {
            best_t = t;
            best_nx = norms[i].x;
            best_ny = norms[i].y;
        }
    }
    if best_t.is_finite() {
        Some((best_t, best_nx, best_ny))
    } else {
        None
    }
}

pub fn trace_world_rays(bodies: &[RigidBody], ray_sources: &[RaySource], max_range: f64) -> Vec<RaySegment> {
    if ray_sources.is_empty() {
        return Vec::new();
    }
    let optical_indices: Vec<usize> = bodies
        .iter()
        .enumerate()
        .filter(|(_, b)| !b.optical_mode.is_empty() && b.optical_mode != "none")
        .map(|(i, _)| i)
        .collect();

    let mut segments = Vec::new();
    let mut queue = Vec::new();
    for src in ray_sources {
        src.emit_initial_rays(&mut queue);
    }

    let mut guard = 0usize;
    while let Some(ray) = queue.pop() {
        guard += 1;
        if guard > 1200 {
            break;
        }
        if ray.intensity < 0.03 || ray.depth > ray.max_bounces {
            continue;
        }

        let mut closest: Option<(f64, f64, f64, usize)> = None;
        for &bi in &optical_indices {
            if let Some((t, nx, ny)) = intersect_ray_body(ray.ox, ray.oy, ray.dx, ray.dy, &bodies[bi]) {
                if closest.is_none() || t < closest.unwrap().0 {
                    closest = Some((t, nx, ny, bi));
                }
            }
        }

        let is_white_core = ray.is_white_parent && ray.depth == 0;
        let seg_col = if is_white_core {
            "#fff8eb".to_string()
        } else {
            ray.color.clone()
        };
        let seg_int = if is_white_core { 0.28 } else { ray.intensity };

        let Some((hit_t, cnx, cny, hit_bi)) = closest else {
            segments.push(RaySegment {
                x1: ray.ox,
                y1: ray.oy,
                x2: ray.ox + ray.dx * max_range,
                y2: ray.oy + ray.dy * max_range,
                color: seg_col,
                intensity: seg_int,
                is_white_core,
                wavelength_nm: ray.wavelength_nm,
            });
            continue;
        };
        if hit_t > max_range {
            segments.push(RaySegment {
                x1: ray.ox,
                y1: ray.oy,
                x2: ray.ox + ray.dx * max_range,
                y2: ray.oy + ray.dy * max_range,
                color: seg_col,
                intensity: seg_int,
                is_white_core,
                wavelength_nm: ray.wavelength_nm,
            });
            continue;
        }

        let hit_body = &bodies[hit_bi];
        let hx = ray.ox + ray.dx * hit_t;
        let hy = ray.oy + ray.dy * hit_t;
        segments.push(RaySegment {
            x1: ray.ox,
            y1: ray.oy,
            x2: hx,
            y2: hy,
            color: seg_col,
            intensity: seg_int,
            is_white_core,
            wavelength_nm: ray.wavelength_nm,
        });

        if hit_body.optical_mode == "absorber" {
            continue;
        }

        let dot_out = ray.dx * cnx + ray.dy * cny;
        let entering = dot_out < 0.0;
        let (nx, ny) = if entering { (cnx, cny) } else { (-cnx, -cny) };
        let cos_i = (-(ray.dx * nx + ray.dy * ny)).clamp(0.0, 1.0);

        let mut rdx = ray.dx + 2.0 * cos_i * nx;
        let mut rdy = ray.dy + 2.0 * cos_i * ny;
        let r_len = rdx.hypot(rdy).max(1e-12);
        rdx /= r_len;
        rdy /= r_len;

        if hit_body.optical_mode == "mirror" {
            queue.push(ActiveRay {
                ox: hx + nx * 1e-4,
                oy: hy + ny * 1e-4,
                dx: rdx,
                dy: rdy,
                wavelength_nm: ray.wavelength_nm,
                color: ray.color,
                is_white_parent: ray.is_white_parent,
                intensity: ray.intensity * 0.97,
                depth: ray.depth + 1,
                max_bounces: ray.max_bounces,
            });
            continue;
        }

        // Exact Snell's Law + Fresnel Reflectance + Total Internal Reflection
        let n_glass = refractive_index_at_wavelength(hit_body, ray.wavelength_nm);
        let (n1, n2) = if entering { (1.0, n_glass) } else { (n_glass, 1.0) };
        let eta = n1 / n2;
        let k = 1.0 - eta * eta * (1.0 - cos_i * cos_i);

        if k < 0.0 {
            queue.push(ActiveRay {
                ox: hx + nx * 1e-4,
                oy: hy + ny * 1e-4,
                dx: rdx,
                dy: rdy,
                wavelength_nm: ray.wavelength_nm,
                color: ray.color,
                is_white_parent: false,
                intensity: ray.intensity * 0.98,
                depth: ray.depth + 1,
                max_bounces: ray.max_bounces,
            });
        } else {
            let cos_t = k.sqrt();
            let rs = (n1 * cos_i - n2 * cos_t) / (n1 * cos_i + n2 * cos_t + 1e-12);
            let rp = (n1 * cos_t - n2 * cos_i) / (n1 * cos_t + n2 * cos_i + 1e-12);
            let refl = (0.5 * (rs * rs + rp * rp)).min(1.0);

            let mut tdx = eta * ray.dx + (eta * cos_i - cos_t) * nx;
            let mut tdy = eta * ray.dy + (eta * cos_i - cos_t) * ny;
            let t_len = tdx.hypot(tdy).max(1e-12);
            tdx /= t_len;
            tdy /= t_len;

            queue.push(ActiveRay {
                ox: hx - nx * 1e-4,
                oy: hy - ny * 1e-4,
                dx: tdx,
                dy: tdy,
                wavelength_nm: ray.wavelength_nm,
                color: ray.color.clone(),
                is_white_parent: false,
                intensity: ray.intensity * (1.0 - refl),
                depth: ray.depth + 1,
                max_bounces: ray.max_bounces,
            });

            let allow_partial = !ray.is_white_parent || ray.depth > 0 || (ray.wavelength_nm - 585.0).abs() < 1e-3;
            if allow_partial && ray.intensity * refl > 0.04 && ray.depth < 6 {
                queue.push(ActiveRay {
                    ox: hx + nx * 1e-4,
                    oy: hy + ny * 1e-4,
                    dx: rdx,
                    dy: rdy,
                    wavelength_nm: ray.wavelength_nm,
                    color: if ray.is_white_parent && ray.depth == 0 {
                        "#e2e8f0".to_string()
                    } else {
                        ray.color
                    },
                    is_white_parent: false,
                    intensity: (ray.intensity * refl * 1.4).max(0.08),
                    depth: ray.depth + 1,
                    max_bounces: ray.max_bounces,
                });
            }
        }
    }
    segments
}
