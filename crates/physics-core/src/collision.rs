//! Exact Collision Detection (SAT, Circle, Analytical Arc Track) and Impulse Solver.

use crate::body::{BodyType, RigidBody, ShapeKind};
use crate::vec2::{clamp_f64, Vec2};
use std::f64::consts::TAU;

#[derive(Debug, Clone)]
pub struct ContactManifold {
    pub body_a_idx: usize,
    pub body_b_idx: usize,
    pub nx: f64,
    pub ny: f64,
    /// Each contact is (px, py, depth)
    pub contacts: Vec<(f64, f64, f64)>,
}

pub fn detect_collision(
    a_idx: usize,
    b_idx: usize,
    body_a: &RigidBody,
    body_b: &RigidBody,
) -> Option<ContactManifold> {
    if body_a.inv_mass == 0.0 && body_b.inv_mass == 0.0 {
        return None;
    }
    if body_a.aabb_max_x < body_b.aabb_min_x
        || body_a.aabb_min_x > body_b.aabb_max_x
        || body_a.aabb_max_y < body_b.aabb_min_y
        || body_a.aabb_min_y > body_b.aabb_max_y
    {
        return None;
    }

    let sa = body_a.shape;
    let sb = body_b.shape;

    // 1. Analytical circular arc track collisions
    if sa == ShapeKind::Arc && body_b.is_round() {
        return collide_arc_circle(a_idx, b_idx, body_a, body_b);
    }
    if body_a.is_round() && sb == ShapeKind::Arc {
        let mut m = collide_arc_circle(b_idx, a_idx, body_b, body_a)?;
        m.body_a_idx = a_idx;
        m.body_b_idx = b_idx;
        m.nx = -m.nx;
        m.ny = -m.ny;
        return Some(m);
    }
    if sa == ShapeKind::Arc && sb != ShapeKind::Arc {
        return collide_arc_polygon(a_idx, b_idx, body_a, body_b);
    }
    if sa != ShapeKind::Arc && sb == ShapeKind::Arc {
        let mut m = collide_arc_polygon(b_idx, a_idx, body_b, body_a)?;
        m.body_a_idx = a_idx;
        m.body_b_idx = b_idx;
        m.nx = -m.nx;
        m.ny = -m.ny;
        return Some(m);
    }
    if sa == ShapeKind::Arc && sb == ShapeKind::Arc {
        return None;
    }

    // 2. Round vs Round
    let ra = body_a.is_round();
    let rb = body_b.is_round();
    if ra && rb {
        return collide_circle_circle(a_idx, b_idx, body_a, body_b);
    }

    // 3. Round vs Convex Polygon
    if ra && !rb {
        let mut m = collide_polygon_circle(b_idx, a_idx, body_b, body_a)?;
        m.body_a_idx = a_idx;
        m.body_b_idx = b_idx;
        m.nx = -m.nx;
        m.ny = -m.ny;
        return Some(m);
    }
    if !ra && rb {
        return collide_polygon_circle(a_idx, b_idx, body_a, body_b);
    }

    // 4. Convex Polygon vs Convex Polygon
    collide_polygon_polygon(a_idx, b_idx, body_a, body_b)
}

fn collide_arc_circle(
    a_idx: usize,
    b_idx: usize,
    arc: &RigidBody,
    circle: &RigidBody,
) -> Option<ContactManifold> {
    let lc = arc.world_to_local(circle.x, circle.y);
    let dx = lc.x - arc.local_arc_cx;
    let dy = lc.y - arc.local_arc_cy;
    let dist = dx.hypot(dy);
    let r = arc.radius;
    let hw = arc.wall_thickness * 0.5;
    let r_sum = circle.radius + hw;

    let theta = dy.atan2(dx);
    if arc.is_angle_in_arc_local(theta) && dist > 1e-6 {
        let radial_diff = dist - r;
        if radial_diff.abs() >= r_sum {
            return None;
        }
        let ux = dx / dist;
        let uy = dy / dist;
        let (nlx, nly, depth, clx, cly) = if radial_diff < 0.0 {
            (
                -ux,
                -uy,
                r_sum + radial_diff,
                arc.local_arc_cx + ux * (r - hw),
                arc.local_arc_cy + uy * (r - hw),
            )
        } else {
            (
                ux,
                uy,
                r_sum - radial_diff,
                arc.local_arc_cx + ux * (r + hw),
                arc.local_arc_cy + uy * (r + hw),
            )
        };
        let wn = Vec2::new(nlx, nly).rotated(arc.angle);
        let wp = arc.local_to_world(clx, cly);
        return Some(ContactManifold {
            body_a_idx: a_idx,
            body_b_idx: b_idx,
            nx: wn.x,
            ny: wn.y,
            contacts: vec![(wp.x, wp.y, depth)],
        });
    }

    if arc.arc_sweep < TAU - 1e-4 {
        let mut best: Option<ContactManifold> = None;
        let mut best_depth = -1.0_f64;
        for a_ang in [arc.arc_start, arc.arc_start + arc.arc_sweep] {
            let cap_x = arc.local_arc_cx + r * a_ang.cos();
            let cap_y = arc.local_arc_cy + r * a_ang.sin();
            let cdx = lc.x - cap_x;
            let cdy = lc.y - cap_y;
            let c_dist = cdx.hypot(cdy);
            if c_dist > 1e-7 && c_dist < r_sum {
                let depth = r_sum - c_dist;
                if depth > best_depth {
                    best_depth = depth;
                    let nlx = cdx / c_dist;
                    let nly = cdy / c_dist;
                    let wp = arc.local_to_world(cap_x + nlx * hw, cap_y + nly * hw);
                    let wn = Vec2::new(nlx, nly).rotated(arc.angle);
                    best = Some(ContactManifold {
                        body_a_idx: a_idx,
                        body_b_idx: b_idx,
                        nx: wn.x,
                        ny: wn.y,
                        contacts: vec![(wp.x, wp.y, depth)],
                    });
                }
            }
        }
        return best;
    }

    None
}

fn collide_arc_polygon(
    a_idx: usize,
    b_idx: usize,
    arc: &RigidBody,
    poly: &RigidBody,
) -> Option<ContactManifold> {
    let hw = arc.wall_thickness * 0.5;
    let r_outer = arc.radius + hw;
    let samples = 24usize;
    let mut contacts: Vec<(f64, f64, f64)> = Vec::new();
    let mut best_nx = 0.0;
    let mut best_ny = 0.0;
    let mut found_normal = false;
    let k_len = poly.local_verts.len();

    for i in 0..=samples {
        let ang = arc.arc_start + (arc.arc_sweep * i as f64) / samples as f64;
        let rlx = arc.local_arc_cx + r_outer * ang.cos();
        let rly = arc.local_arc_cy + r_outer * ang.sin();
        let rw = arc.local_to_world(rlx, rly);
        let pl = poly.world_to_local(rw.x, rw.y);

        let mut max_sep = f64::NEG_INFINITY;
        let mut face_idx = 0usize;
        let mut inside = true;
        for k in 0..k_len {
            let v = poly.local_verts[k];
            let n = poly.local_normals[k];
            let sep = (pl.x - v.x) * n.x + (pl.y - v.y) * n.y;
            if sep > 0.0 {
                inside = false;
                break;
            }
            if sep > max_sep {
                max_sep = sep;
                face_idx = k;
            }
        }
        if inside {
            let pn = poly.world_normals[face_idx];
            best_nx = -pn.x;
            best_ny = -pn.y;
            found_normal = true;
            contacts.push((rw.x, rw.y, -max_sep));
        }
    }

    if contacts.is_empty() || !found_normal {
        return None;
    }
    contacts.sort_by(|x, y| y.2.total_cmp(&x.2));
    contacts.truncate(2);
    Some(ContactManifold {
        body_a_idx: a_idx,
        body_b_idx: b_idx,
        nx: best_nx,
        ny: best_ny,
        contacts,
    })
}

fn collide_circle_circle(
    a_idx: usize,
    b_idx: usize,
    a: &RigidBody,
    b: &RigidBody,
) -> Option<ContactManifold> {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let dist_sq = dx * dx + dy * dy;
    let r_sum = a.radius + b.radius;
    if dist_sq >= r_sum * r_sum {
        return None;
    }
    let dist = dist_sq.sqrt();
    let (nx, ny) = if dist > 1e-12 {
        (dx / dist, dy / dist)
    } else {
        (0.0, 1.0)
    };
    let depth = r_sum - dist;
    let px = a.x + nx * (a.radius - depth * 0.5);
    let py = a.y + ny * (a.radius - depth * 0.5);
    Some(ContactManifold {
        body_a_idx: a_idx,
        body_b_idx: b_idx,
        nx,
        ny,
        contacts: vec![(px, py, depth)],
    })
}

fn collide_polygon_circle(
    p_idx: usize,
    c_idx: usize,
    poly: &RigidBody,
    circle: &RigidBody,
) -> Option<ContactManifold> {
    let lc = poly.world_to_local(circle.x, circle.y);
    let n = poly.local_verts.len();
    if n == 0 {
        return None;
    }

    let mut max_sep = f64::NEG_INFINITY;
    let mut face_idx = 0usize;
    let rad = circle.radius;

    for i in 0..n {
        let v = poly.local_verts[i];
        let norm = poly.local_normals[i];
        let sep = (lc.x - v.x) * norm.x + (lc.y - v.y) * norm.y;
        if sep > rad {
            return None;
        }
        if sep > max_sep {
            max_sep = sep;
            face_idx = i;
        }
    }

    let v1 = poly.local_verts[face_idx];
    let v2 = poly.local_verts[(face_idx + 1) % n];

    if max_sep < 1e-8 {
        let wn = poly.world_normals[face_idx];
        let depth = rad - max_sep;
        return Some(ContactManifold {
            body_a_idx: p_idx,
            body_b_idx: c_idx,
            nx: wn.x,
            ny: wn.y,
            contacts: vec![(circle.x - wn.x * rad, circle.y - wn.y * rad, depth)],
        });
    }

    let ex = v2.x - v1.x;
    let ey = v2.y - v1.y;
    let e_len_sq = (ex * ex + ey * ey).max(1e-12);
    let u = ((lc.x - v1.x) * ex + (lc.y - v1.y) * ey) / e_len_sq;
    let (clx, cly) = if u <= 0.0 {
        (v1.x, v1.y)
    } else if u >= 1.0 {
        (v2.x, v2.y)
    } else {
        (v1.x + ex * u, v1.y + ey * u)
    };

    let dx = lc.x - clx;
    let dy = lc.y - cly;
    if dx * dx + dy * dy >= rad * rad {
        return None;
    }

    let cw = poly.local_to_world(clx, cly);
    let wdx = circle.x - cw.x;
    let wdy = circle.y - cw.y;
    let w_dist = wdx.hypot(wdy);
    let (wnx, wny) = if w_dist > 1e-10 {
        (wdx / w_dist, wdy / w_dist)
    } else {
        let wn = poly.world_normals[face_idx];
        (wn.x, wn.y)
    };
    Some(ContactManifold {
        body_a_idx: p_idx,
        body_b_idx: c_idx,
        nx: wnx,
        ny: wny,
        contacts: vec![(cw.x, cw.y, rad - w_dist)],
    })
}

fn find_axis_least_penetration(poly_a: &RigidBody, poly_b: &RigidBody) -> (f64, usize) {
    let mut best_dist = f64::NEG_INFINITY;
    let mut best_idx = 0usize;
    let na = poly_a.world_verts.len();
    let nb = poly_b.world_verts.len();

    for i in 0..na {
        let norm = poly_a.world_normals[i];
        let va = poly_a.world_verts[i];
        let mut min_proj = f64::INFINITY;
        for j in 0..nb {
            let vb = poly_b.world_verts[j];
            let proj = (vb.x - va.x) * norm.x + (vb.y - va.y) * norm.y;
            if proj < min_proj {
                min_proj = proj;
            }
        }
        if min_proj > best_dist {
            best_dist = min_proj;
            best_idx = i;
        }
    }
    (best_dist, best_idx)
}

fn clip_segment_to_line(v_in: [Vec2; 2], nx: f64, ny: f64, offset: f64) -> Vec<Vec2> {
    let mut out = Vec::with_capacity(2);
    let p0 = v_in[0];
    let p1 = v_in[1];
    let d0 = nx * p0.x + ny * p0.y - offset;
    let d1 = nx * p1.x + ny * p1.y - offset;
    if d0 <= 0.0 {
        out.push(p0);
    }
    if d1 <= 0.0 {
        out.push(p1);
    }
    if d0 * d1 < 0.0 {
        let alpha = d0 / (d0 - d1);
        out.push(Vec2::new(
            p0.x + (p1.x - p0.x) * alpha,
            p0.y + (p1.y - p0.y) * alpha,
        ));
    }
    out
}

fn collide_polygon_polygon(
    a_idx: usize,
    b_idx: usize,
    poly_a: &RigidBody,
    poly_b: &RigidBody,
) -> Option<ContactManifold> {
    if poly_a.world_verts.is_empty() || poly_b.world_verts.is_empty() {
        return None;
    }
    let (sep_a, idx_a) = find_axis_least_penetration(poly_a, poly_b);
    if sep_a >= 0.0 {
        return None;
    }
    let (sep_b, idx_b) = find_axis_least_penetration(poly_b, poly_a);
    if sep_b >= 0.0 {
        return None;
    }

    let (ref_poly, inc_poly, ref_idx, flip) = if sep_a >= sep_b * 0.98 - 1e-4 {
        (poly_a, poly_b, idx_a, false)
    } else {
        (poly_b, poly_a, idx_b, true)
    };

    let n_ref = ref_poly.world_verts.len();
    let v1 = ref_poly.world_verts[ref_idx];
    let v2 = ref_poly.world_verts[(ref_idx + 1) % n_ref];
    let rn = ref_poly.world_normals[ref_idx];
    let st = Vec2::new(v2.x - v1.x, v2.y - v1.y).normalized();

    let mut min_dot = f64::INFINITY;
    let mut inc_idx = 0usize;
    for (i, inc_n) in inc_poly.world_normals.iter().enumerate() {
        let d = rn.x * inc_n.x + rn.y * inc_n.y;
        if d < min_dot {
            min_dot = d;
            inc_idx = i;
        }
    }

    let n_inc = inc_poly.world_verts.len();
    let inc_e = [
        inc_poly.world_verts[inc_idx],
        inc_poly.world_verts[(inc_idx + 1) % n_inc],
    ];

    let clip1 = clip_segment_to_line(inc_e, -st.x, -st.y, -st.x * v1.x - st.y * v1.y);
    if clip1.len() < 2 {
        return None;
    }
    let clip2 = clip_segment_to_line([clip1[0], clip1[1]], st.x, st.y, st.x * v2.x + st.y * v2.y);
    if clip2.len() < 2 {
        return None;
    }

    let front_offset = rn.x * v1.x + rn.y * v1.y;
    let mut contacts = Vec::with_capacity(2);
    for p in clip2 {
        let sep = rn.x * p.x + rn.y * p.y - front_offset;
        if sep <= 0.0 {
            contacts.push((p.x, p.y, -sep));
        }
    }
    if contacts.is_empty() {
        return None;
    }
    let (nx, ny) = if flip { (-rn.x, -rn.y) } else { (rn.x, rn.y) };
    Some(ContactManifold {
        body_a_idx: a_idx,
        body_b_idx: b_idx,
        nx,
        ny,
        contacts,
    })
}

#[derive(Debug, Clone)]
pub struct ContactPoint {
    pub px: f64,
    pub py: f64,
    pub depth: f64,
    pub r_ax: f64,
    pub r_ay: f64,
    pub r_bx: f64,
    pub r_by: f64,
    pub surf_diff_x: f64,
    pub surf_diff_y: f64,
    pub mass_normal: f64,
    pub mass_tangent: f64,
    pub velocity_bias: f64,
    pub vn0: f64,
    pub vt0: f64,
    pub jn: f64,
    pub jt: f64,
    pub was_static: bool,
}

#[inline]
fn belt_surface_vel(body: &RigidBody, px: f64, py: f64) -> (f64, f64) {
    if body.shape != ShapeKind::Conveyor || body.belt_speed == 0.0 {
        return (0.0, 0.0);
    }
    let l = body.world_to_local(px, py);
    let sign = if l.y >= 0.0 { 1.0 } else { -1.0 };
    let v = body.belt_speed * sign;
    let (s, c) = body.angle.sin_cos();
    (c * v, s * v)
}

#[derive(Debug, Clone)]
pub struct ContactConstraint {
    pub body_a_idx: usize,
    pub body_b_idx: usize,
    pub nx: f64,
    pub ny: f64,
    pub tx: f64,
    pub ty: f64,
    pub h: f64,
    pub mu_static: f64,
    pub mu_dynamic: f64,
    pub restitution: f64,
    pub points: Vec<ContactPoint>,
}

impl ContactConstraint {
    pub fn new(manifold: &ContactManifold, bodies: &[RigidBody], h: f64) -> Self {
        let a = &bodies[manifold.body_a_idx];
        let b = &bodies[manifold.body_b_idx];
        let nx = manifold.nx;
        let ny = manifold.ny;
        let tx = -ny;
        let ty = nx;

        let mu_static = (a.mu_static * b.mu_static).sqrt();
        let mu_dynamic = (a.mu_dynamic * b.mu_dynamic).sqrt();
        let restitution = a.restitution.min(b.restitution);
        let rest_thresh = if restitution >= 0.99 { -0.015 } else { -0.10 };

        let im_a = a.inv_mass;
        let ii_a = a.inv_inertia;
        let im_b = b.inv_mass;
        let ii_b = b.inv_inertia;

        let mut points = Vec::with_capacity(manifold.contacts.len());
        for &(px, py, depth) in &manifold.contacts {
            let r_ax = px - a.x;
            let r_ay = py - a.y;
            let r_bx = px - b.x;
            let r_by = py - b.y;

            let rn_a = r_ax * ny - r_ay * nx;
            let rn_b = r_bx * ny - r_by * nx;
            let k_n = im_a + im_b + ii_a * rn_a * rn_a + ii_b * rn_b * rn_b;

            let rt_a = r_ax * ty - r_ay * tx;
            let rt_b = r_bx * ty - r_by * tx;
            let k_t = im_a + im_b + ii_a * rt_a * rt_a + ii_b * rt_b * rt_b;

            let (sax, say) = belt_surface_vel(a, px, py);
            let (sbx, sby) = belt_surface_vel(b, px, py);

            let rvx = (b.vx - b.omega * r_by + sbx) - (a.vx - a.omega * r_ay + sax);
            let rvy = (b.vy + b.omega * r_bx + sby) - (a.vy + a.omega * r_ax + say);
            let vn = rvx * nx + rvy * ny;
            let vt0 = rvx * tx + rvy * ty;
            let v_bias = if vn < rest_thresh {
                -restitution * vn
            } else {
                0.0
            };

            points.push(ContactPoint {
                px,
                py,
                depth,
                r_ax,
                r_ay,
                r_bx,
                r_by,
                surf_diff_x: sbx - sax,
                surf_diff_y: sby - say,
                mass_normal: if k_n > 1e-14 { 1.0 / k_n } else { 0.0 },
                mass_tangent: if k_t > 1e-14 { 1.0 / k_t } else { 0.0 },
                velocity_bias: v_bias,
                vn0: vn,
                vt0,
                jn: 0.0,
                jt: 0.0,
                was_static: false,
            });
        }

        Self {
            body_a_idx: manifold.body_a_idx,
            body_b_idx: manifold.body_b_idx,
            nx,
            ny,
            tx,
            ty,
            h,
            mu_static,
            mu_dynamic,
            restitution,
            points,
        }
    }

    /// Returns max impulse change magnitude for early-exit convergence checks.
    pub fn solve_velocity(&mut self, bodies: &mut [RigidBody]) -> f64 {
        let (a_idx, b_idx) = (self.body_a_idx, self.body_b_idx);
        let nx = self.nx;
        let ny = self.ny;
        let tx = self.tx;
        let ty = self.ty;
        let has_fric = self.mu_static > 0.0 || self.mu_dynamic > 0.0;
        let mu_s = self.mu_static;
        let mu_d = self.mu_dynamic;

        let im_a = bodies[a_idx].inv_mass;
        let ii_a = bodies[a_idx].inv_inertia;
        let im_b = bodies[b_idx].inv_mass;
        let ii_b = bodies[b_idx].inv_inertia;

        let mut max_delta = 0.0_f64;

        for cp in &mut self.points {
            // 1. Normal impulse FIRST
            let (avx, avy, aw) = (bodies[a_idx].vx, bodies[a_idx].vy, bodies[a_idx].omega);
            let (bvx, bvy, bw) = (bodies[b_idx].vx, bodies[b_idx].vy, bodies[b_idx].omega);
            let rvx_n = (bvx - bw * cp.r_by) - (avx - aw * cp.r_ay);
            let rvy_n = (bvy + bw * cp.r_bx) - (avy + aw * cp.r_ax);
            let vn = rvx_n * nx + rvy_n * ny;

            let d_jn = (-vn + cp.velocity_bias) * cp.mass_normal;
            let new_jn = (cp.jn + d_jn).max(0.0);
            let apply_jn = new_jn - cp.jn;
            cp.jn = new_jn;
            max_delta = max_delta.max(apply_jn.abs());

            let px_n = apply_jn * nx;
            let py_n = apply_jn * ny;

            if im_a > 0.0 {
                bodies[a_idx].vx -= im_a * px_n;
                bodies[a_idx].vy -= im_a * py_n;
            }
            if ii_a > 0.0 {
                bodies[a_idx].omega -= ii_a * (cp.r_ax * py_n - cp.r_ay * px_n);
            }
            if im_b > 0.0 {
                bodies[b_idx].vx += im_b * px_n;
                bodies[b_idx].vy += im_b * py_n;
            }
            if ii_b > 0.0 {
                bodies[b_idx].omega += ii_b * (cp.r_bx * py_n - cp.r_by * px_n);
            }

            // 2. Tangential friction impulse
            if has_fric {
                let (avx, avy, aw) = (bodies[a_idx].vx, bodies[a_idx].vy, bodies[a_idx].omega);
                let (bvx, bvy, bw) = (bodies[b_idx].vx, bodies[b_idx].vy, bodies[b_idx].omega);
                let rvx = (bvx - bw * cp.r_by) - (avx - aw * cp.r_ay) + cp.surf_diff_x;
                let rvy = (bvy + bw * cp.r_bx) - (avy + aw * cp.r_ax) + cp.surf_diff_y;
                let vt = rvx * tx + rvy * ty;
                let d_jt = -vt * cp.mass_tangent;
                let cand_jt = cp.jt + d_jt;
                let max_s = mu_s * cp.jn;
                let new_jt = if cand_jt.abs() <= max_s && cp.vt0.abs() < 0.06 {
                    cp.was_static = true;
                    cand_jt
                } else {
                    let max_d = mu_d * cp.jn;
                    cp.was_static = false;
                    clamp_f64(cand_jt, -max_d, max_d)
                };

                let apply_jt = new_jt - cp.jt;
                cp.jt = new_jt;
                max_delta = max_delta.max(apply_jt.abs());

                let px_t = apply_jt * tx;
                let py_t = apply_jt * ty;

                if im_a > 0.0 {
                    bodies[a_idx].vx -= im_a * px_t;
                    bodies[a_idx].vy -= im_a * py_t;
                }
                if ii_a > 0.0 {
                    bodies[a_idx].omega -= ii_a * (cp.r_ax * py_t - cp.r_ay * px_t);
                }
                if im_b > 0.0 {
                    bodies[b_idx].vx += im_b * px_t;
                    bodies[b_idx].vy += im_b * py_t;
                }
                if ii_b > 0.0 {
                    bodies[b_idx].omega += ii_b * (cp.r_bx * py_t - cp.r_by * px_t);
                }
            }
        }

        max_delta
    }

    pub fn compute_step_heat(&self, bodies: &mut [RigidBody], h: f64) -> f64 {
        let a_idx = self.body_a_idx;
        let b_idx = self.body_b_idx;
        let nx = self.nx;
        let ny = self.ny;
        let tx = self.tx;
        let ty = self.ty;
        let mut heat = 0.0;
        let n_pts = self.points.len().max(1) as f64;

        let a_shape = bodies[a_idx].shape;
        let b_shape = bodies[b_idx].shape;
        let a_type = bodies[a_idx].body_type;
        let b_type = bodies[b_idx].body_type;
        let (avx, avy, aw) = (bodies[a_idx].vx, bodies[a_idx].vy, bodies[a_idx].omega);
        let (bvx, bvy, bw) = (bodies[b_idx].vx, bodies[b_idx].vy, bodies[b_idx].omega);

        let mut slip_a = 0.0;
        let mut slip_b = 0.0;

        for cp in &self.points {
            let rvx = (bvx - bw * cp.r_by) - (avx - aw * cp.r_ay) + cp.surf_diff_x;
            let rvy = (bvy + bw * cp.r_bx) - (avy + aw * cp.r_ax) + cp.surf_diff_y;
            let vt_post = rvx * tx + rvy * ty;
            let vn_post = rvx * nx + rvy * ny;
            let vt_avg = 0.5 * (cp.vt0 + vt_post);

            if !cp.was_static && cp.jt.abs() > 1e-10 && vt_avg.abs() > 1e-6 {
                heat += (cp.jt * vt_avg).abs();
            }

            if !cp.was_static && cp.jn > 1e-7 {
                if a_shape == ShapeKind::Conveyor && b_type == BodyType::Dynamic {
                    slip_b += (vt_avg.abs() * h) / n_pts;
                } else if b_shape == ShapeKind::Conveyor && a_type == BodyType::Dynamic {
                    slip_a += (vt_avg.abs() * h) / n_pts;
                }
            }

            if self.restitution < 0.999 && cp.vn0 < -0.10 && cp.jn > 0.0 {
                let loss = 0.5 * cp.jn * (cp.vn0.abs() - vn_post.abs());
                if loss > 0.0 {
                    heat += loss;
                }
            }
        }

        if slip_a > 0.0 {
            bodies[a_idx].relative_slip_dist += slip_a;
        }
        if slip_b > 0.0 {
            bodies[b_idx].relative_slip_dist += slip_b;
        }
        heat
    }

    pub fn solve_position(&mut self, bodies: &mut [RigidBody]) {
        let a_idx = self.body_a_idx;
        let b_idx = self.body_b_idx;
        let nx = self.nx;
        let ny = self.ny;
        let im_a = bodies[a_idx].inv_mass;
        let ii_a = bodies[a_idx].inv_inertia;
        let im_b = bodies[b_idx].inv_mass;
        let ii_b = bodies[b_idx].inv_inertia;

        for cp in &mut self.points {
            let (avx, avy, aw) = (bodies[a_idx].vx, bodies[a_idx].vy, bodies[a_idx].omega);
            let (bvx, bvy, bw) = (bodies[b_idx].vx, bodies[b_idx].vy, bodies[b_idx].omega);
            let rvx = (bvx - bw * cp.r_by) - (avx - aw * cp.r_ay);
            let rvy = (bvy + bw * cp.r_bx) - (avy + aw * cp.r_ax);
            if rvx * nx + rvy * ny > 0.025 {
                continue;
            }
            // Ultra-tight resting slop: 1e-5 m; decrement remaining cp.depth so multi-iteration solver NEVER overshoots!
            let corr = ((cp.depth - 1e-5) * 0.4).min(0.08);
            if corr <= 0.0 {
                continue;
            }
            let imp = corr * cp.mass_normal;
            let px = imp * nx;
            let py = imp * ny;

            if im_a > 0.0 {
                bodies[a_idx].x -= im_a * px;
                bodies[a_idx].y -= im_a * py;
            }
            if ii_a > 0.0 {
                bodies[a_idx].angle -= ii_a * (cp.r_ax * py - cp.r_ay * px);
            }
            if im_b > 0.0 {
                bodies[b_idx].x += im_b * px;
                bodies[b_idx].y += im_b * py;
            }
            if ii_b > 0.0 {
                bodies[b_idx].angle += ii_b * (cp.r_bx * py - cp.r_by * px);
            }
            // Exact normal separation achieved by this impulse is `corr` (since imp = corr / k_n).
            cp.depth = (cp.depth - corr).max(0.0);
        }
    }
}
