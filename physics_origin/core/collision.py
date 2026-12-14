"""Collision Detection (SAT, Circle, Analytical Arc Track) and Impulse Solver."""

from __future__ import annotations

import math

from .body import RigidBody
from .vec2 import Pt, clamp, normalize, rotate


def _is_round(b: RigidBody) -> bool:
    return b.shape == "circle" or b.shape == "particle"


class ContactManifold:
    __slots__ = ("body_a", "body_b", "nx", "ny", "contacts")

    def __init__(
        self,
        body_a: RigidBody,
        body_b: RigidBody,
        nx: float,
        ny: float,
        contacts: list[tuple[float, float, float]],
    ) -> None:
        self.body_a = body_a
        self.body_b = body_b
        self.nx = nx
        self.ny = ny
        # Each contact is (px, py, depth)
        self.contacts = contacts


def detect_collision(body_a: RigidBody, body_b: RigidBody) -> ContactManifold | None:
    if body_a.inv_mass == 0.0 and body_b.inv_mass == 0.0:
        return None
    if (
        body_a.aabb_max_x < body_b.aabb_min_x
        or body_a.aabb_min_x > body_b.aabb_max_x
        or body_a.aabb_max_y < body_b.aabb_min_y
        or body_a.aabb_min_y > body_b.aabb_max_y
    ):
        return None

    sa = body_a.shape
    sb = body_b.shape

    # 1. Analytical circular arc track collisions
    if sa == "arc" and _is_round(body_b):
        return _collide_arc_circle(body_a, body_b)
    if _is_round(body_a) and sb == "arc":
        m = _collide_arc_circle(body_b, body_a)
        if m is None:
            return None
        return ContactManifold(body_a, body_b, -m.nx, -m.ny, m.contacts)
    if sa == "arc" and sb != "arc":
        return _collide_arc_polygon(body_a, body_b)
    if sa != "arc" and sb == "arc":
        m = _collide_arc_polygon(body_b, body_a)
        if m is None:
            return None
        return ContactManifold(body_a, body_b, -m.nx, -m.ny, m.contacts)
    if sa == "arc" and sb == "arc":
        return None

    # 2. Round vs Round
    ra = _is_round(body_a)
    rb = _is_round(body_b)
    if ra and rb:
        return _collide_circle_circle(body_a, body_b)

    # 3. Round vs Convex Polygon
    if ra and not rb:
        m = _collide_polygon_circle(body_b, body_a)
        if m is None:
            return None
        return ContactManifold(body_a, body_b, -m.nx, -m.ny, m.contacts)
    if not ra and rb:
        return _collide_polygon_circle(body_a, body_b)

    # 4. Convex Polygon vs Convex Polygon
    return _collide_polygon_polygon(body_a, body_b)


def _collide_arc_circle(arc: RigidBody, circle: RigidBody) -> ContactManifold | None:
    lcx, lcy = arc.world_to_local(circle.x, circle.y)
    dx = lcx - arc.local_arc_cx
    dy = lcy - arc.local_arc_cy
    dist = math.hypot(dx, dy)
    R = arc.radius
    hw = arc.wall_thickness * 0.5
    r_sum = circle.radius + hw

    theta = math.atan2(dy, dx)
    if arc.is_angle_in_arc_local(theta) and dist > 1e-6:
        radial_diff = dist - R
        if abs(radial_diff) >= r_sum:
            return None
        ux = dx / dist
        uy = dy / dist
        if radial_diff < 0.0:
            nlx, nly = -ux, -uy
            depth = r_sum + radial_diff
            clx = arc.local_arc_cx + ux * (R - hw)
            cly = arc.local_arc_cy + uy * (R - hw)
        else:
            nlx, nly = ux, uy
            depth = r_sum - radial_diff
            clx = arc.local_arc_cx + ux * (R + hw)
            cly = arc.local_arc_cy + uy * (R + hw)

        wnx, wny = rotate(nlx, nly, arc.angle)
        wpx, wpy = arc.local_to_world(clx, cly)
        return ContactManifold(arc, circle, wnx, wny, [(wpx, wpy, depth)])

    if arc.arc_sweep < math.tau - 1e-4:
        best: ContactManifold | None = None
        best_depth = -1.0
        for a_ang in (arc.arc_start, arc.arc_start + arc.arc_sweep):
            cap_x = arc.local_arc_cx + R * math.cos(a_ang)
            cap_y = arc.local_arc_cy + R * math.sin(a_ang)
            cdx = lcx - cap_x
            cdy = lcy - cap_y
            c_dist = math.hypot(cdx, cdy)
            if 1e-7 < c_dist < r_sum:
                depth = r_sum - c_dist
                if depth > best_depth:
                    best_depth = depth
                    nlx = cdx / c_dist
                    nly = cdy / c_dist
                    wpx, wpy = arc.local_to_world(cap_x + nlx * hw, cap_y + nly * hw)
                    wnx, wny = rotate(nlx, nly, arc.angle)
                    best = ContactManifold(arc, circle, wnx, wny, [(wpx, wpy, depth)])
        return best

    return None


def _collide_arc_polygon(arc: RigidBody, poly: RigidBody) -> ContactManifold | None:
    hw = arc.wall_thickness * 0.5
    r_outer = arc.radius + hw
    samples = 16
    contacts: list[tuple[float, float, float]] = []
    best_nx = 0.0
    best_ny = 0.0
    found_normal = False
    lverts = poly.local_verts
    lnorms = poly.local_normals
    k_len = len(lverts)

    for i in range(samples + 1):
        ang = arc.arc_start + (arc.arc_sweep * i) / samples
        rlx = arc.local_arc_cx + r_outer * math.cos(ang)
        rly = arc.local_arc_cy + r_outer * math.sin(ang)
        rwx, rwy = arc.local_to_world(rlx, rly)
        plx, ply = poly.world_to_local(rwx, rwy)

        max_sep = -math.inf
        face_idx = 0
        inside = True
        for k in range(k_len):
            vx, vy = lverts[k]
            nx, ny = lnorms[k]
            sep = (plx - vx) * nx + (ply - vy) * ny
            if sep > 0.0:
                inside = False
                break
            if sep > max_sep:
                max_sep = sep
                face_idx = k

        if inside:
            pnx, pny = poly.world_normals[face_idx]
            best_nx = -pnx
            best_ny = -pny
            found_normal = True
            contacts.append((rwx, rwy, -max_sep))

    if not contacts or not found_normal:
        return None
    contacts.sort(key=lambda c: c[2], reverse=True)
    return ContactManifold(arc, poly, best_nx, best_ny, contacts[:2])


def _collide_circle_circle(a: RigidBody, b: RigidBody) -> ContactManifold | None:
    dx = b.x - a.x
    dy = b.y - a.y
    dist_sq = dx * dx + dy * dy
    r_sum = a.radius + b.radius
    if dist_sq >= r_sum * r_sum:
        return None
    dist = math.sqrt(dist_sq)
    if dist > 1e-8:
        nx = dx / dist
        ny = dy / dist
    else:
        nx, ny = 0.0, 1.0
    depth = r_sum - dist
    px = a.x + nx * (a.radius - depth * 0.5)
    py = a.y + ny * (a.radius - depth * 0.5)
    return ContactManifold(a, b, nx, ny, [(px, py, depth)])


def _collide_polygon_circle(poly: RigidBody, circle: RigidBody) -> ContactManifold | None:
    lcx, lcy = poly.world_to_local(circle.x, circle.y)
    verts = poly.local_verts
    norms = poly.local_normals
    n = len(verts)

    max_sep = -math.inf
    face_idx = 0
    rad = circle.radius

    for i in range(n):
        vx, vy = verts[i]
        nx, ny = norms[i]
        sep = (lcx - vx) * nx + (lcy - vy) * ny
        if sep > rad:
            return None
        if sep > max_sep:
            max_sep = sep
            face_idx = i

    v1x, v1y = verts[face_idx]
    v2x, v2y = verts[(face_idx + 1) % n]

    if max_sep < 1e-8:
        wnx, wny = poly.world_normals[face_idx]
        depth = rad - max_sep
        return ContactManifold(
            poly,
            circle,
            wnx,
            wny,
            [(circle.x - wnx * rad, circle.y - wny * rad, depth)],
        )

    ex = v2x - v1x
    ey = v2y - v1y
    e_len_sq = ex * ex + ey * ey or 1e-8
    u = ((lcx - v1x) * ex + (lcy - v1y) * ey) / e_len_sq
    if u <= 0.0:
        clx, cly = v1x, v1y
    elif u >= 1.0:
        clx, cly = v2x, v2y
    else:
        clx, cly = v1x + ex * u, v1y + ey * u

    dx = lcx - clx
    dy = lcy - cly
    if dx * dx + dy * dy >= rad * rad:
        return None

    cwx, cwy = poly.local_to_world(clx, cly)
    wdx = circle.x - cwx
    wdy = circle.y - cwy
    w_dist = math.hypot(wdx, wdy)
    if w_dist > 1e-8:
        wnx, wny = wdx / w_dist, wdy / w_dist
    else:
        wnx, wny = poly.world_normals[face_idx]
    return ContactManifold(poly, circle, wnx, wny, [(cwx, cwy, rad - w_dist)])


def _find_axis_least_penetration(poly_a: RigidBody, poly_b: RigidBody) -> tuple[float, int]:
    best_dist = -math.inf
    best_idx = 0
    verts_a = poly_a.world_verts
    norms_a = poly_a.world_normals
    verts_b = poly_b.world_verts
    nb = len(verts_b)

    for i in range(len(verts_a)):
        nx, ny = norms_a[i]
        vx, vy = verts_a[i]
        min_proj = math.inf
        for j in range(nb):
            bx, by = verts_b[j]
            proj = (bx - vx) * nx + (by - vy) * ny
            if proj < min_proj:
                min_proj = proj
        if min_proj > best_dist:
            best_dist = min_proj
            best_idx = i
    return (best_dist, best_idx)


def _clip_segment_to_line(v_in: list[Pt], nx: float, ny: float, offset: float) -> list[Pt]:
    out: list[Pt] = []
    x0, y0 = v_in[0]
    x1, y1 = v_in[1]
    d0 = nx * x0 + ny * y0 - offset
    d1 = nx * x1 + ny * y1 - offset
    if d0 <= 0.0:
        out.append((x0, y0))
    if d1 <= 0.0:
        out.append((x1, y1))
    if d0 * d1 < 0.0:
        alpha = d0 / (d0 - d1)
        out.append((x0 + (x1 - x0) * alpha, y0 + (y1 - y0) * alpha))
    return out


def _collide_polygon_polygon(poly_a: RigidBody, poly_b: RigidBody) -> ContactManifold | None:
    sep_a, idx_a = _find_axis_least_penetration(poly_a, poly_b)
    if sep_a >= 0.0:
        return None
    sep_b, idx_b = _find_axis_least_penetration(poly_b, poly_a)
    if sep_b >= 0.0:
        return None

    if sep_a >= sep_b * 0.98 - 1e-4:
        ref_poly, inc_poly, ref_idx, flip = poly_a, poly_b, idx_a, False
    else:
        ref_poly, inc_poly, ref_idx, flip = poly_b, poly_a, idx_b, True

    ref_verts = ref_poly.world_verts
    v1x, v1y = ref_verts[ref_idx]
    v2x, v2y = ref_verts[(ref_idx + 1) % len(ref_verts)]
    rnx, rny = ref_poly.world_normals[ref_idx]
    stx, sty = normalize(v2x - v1x, v2y - v1y)

    min_dot = math.inf
    inc_idx = 0
    inc_norms = inc_poly.world_normals
    for i in range(len(inc_norms)):
        inx, iny = inc_norms[i]
        d = rnx * inx + rny * iny
        if d < min_dot:
            min_dot = d
            inc_idx = i

    inc_verts = inc_poly.world_verts
    inc_edge: list[Pt] = [inc_verts[inc_idx], inc_verts[(inc_idx + 1) % len(inc_verts)]]

    nsx, nsy = -stx, -sty
    inc_edge = _clip_segment_to_line(inc_edge, nsx, nsy, nsx * v1x + nsy * v1y)
    if len(inc_edge) < 2:
        return None
    inc_edge = _clip_segment_to_line(inc_edge, stx, sty, stx * v2x + sty * v2y)
    if len(inc_edge) < 2:
        return None

    front_offset = rnx * v1x + rny * v1y
    contacts: list[tuple[float, float, float]] = []
    for px, py in inc_edge:
        sep = rnx * px + rny * py - front_offset
        if sep <= 0.0:
            contacts.append((px, py, -sep))

    if not contacts:
        return None
    if flip:
        return ContactManifold(poly_a, poly_b, -rnx, -rny, contacts)
    return ContactManifold(poly_a, poly_b, rnx, rny, contacts)


class ContactPoint:
    __slots__ = (
        "px",
        "py",
        "depth",
        "r_ax",
        "r_ay",
        "r_bx",
        "r_by",
        "surf_diff_x",
        "surf_diff_y",
        "mass_normal",
        "mass_tangent",
        "velocity_bias",
        "vn0",
        "vt0",
        "jn",
        "jt",
        "was_static",
    )

    def __init__(
        self,
        px: float,
        py: float,
        depth: float,
        r_ax: float,
        r_ay: float,
        r_bx: float,
        r_by: float,
        surf_diff_x: float,
        surf_diff_y: float,
        mass_normal: float,
        mass_tangent: float,
        velocity_bias: float,
        vn0: float,
        vt0: float,
    ) -> None:
        self.px = px
        self.py = py
        self.depth = depth
        self.r_ax = r_ax
        self.r_ay = r_ay
        self.r_bx = r_bx
        self.r_by = r_by
        self.surf_diff_x = surf_diff_x
        self.surf_diff_y = surf_diff_y
        self.mass_normal = mass_normal
        self.mass_tangent = mass_tangent
        self.velocity_bias = velocity_bias
        self.vn0 = vn0
        self.vt0 = vt0
        self.jn = 0.0
        self.jt = 0.0
        self.was_static = False


def _belt_surface_vel(body: RigidBody, px: float, py: float) -> Pt:
    if body.shape != "conveyor" or body.belt_speed == 0.0:
        return (0.0, 0.0)
    _, ly = body.world_to_local(px, py)
    sign = 1.0 if ly >= 0.0 else -1.0
    v = body.belt_speed * sign
    return (math.cos(body.angle) * v, math.sin(body.angle) * v)


class ContactConstraint:
    __slots__ = (
        "body_a",
        "body_b",
        "nx",
        "ny",
        "tx",
        "ty",
        "h",
        "mu_static",
        "mu_dynamic",
        "restitution",
        "points",
    )

    def __init__(self, manifold: ContactManifold, h: float) -> None:
        a = manifold.body_a
        b = manifold.body_b
        self.body_a = a
        self.body_b = b
        nx = manifold.nx
        ny = manifold.ny
        tx = -ny
        ty = nx
        self.nx = nx
        self.ny = ny
        self.tx = tx
        self.ty = ty
        self.h = h

        self.mu_static = math.sqrt(a.mu_static * b.mu_static)
        self.mu_dynamic = math.sqrt(a.mu_dynamic * b.mu_dynamic)
        self.restitution = min(a.restitution, b.restitution)
        rest_thresh = -0.025 if self.restitution >= 0.99 else -0.12

        pts: list[ContactPoint] = []
        im_a = a.inv_mass
        ii_a = a.inv_inertia
        im_b = b.inv_mass
        ii_b = b.inv_inertia

        for px, py, depth in manifold.contacts:
            r_ax = px - a.x
            r_ay = py - a.y
            r_bx = px - b.x
            r_by = py - b.y

            rn_a = r_ax * ny - r_ay * nx
            rn_b = r_bx * ny - r_by * nx
            k_n = im_a + im_b + ii_a * rn_a * rn_a + ii_b * rn_b * rn_b

            rt_a = r_ax * ty - r_ay * tx
            rt_b = r_bx * ty - r_by * tx
            k_t = im_a + im_b + ii_a * rt_a * rt_a + ii_b * rt_b * rt_b

            sax, say = _belt_surface_vel(a, px, py)
            sbx, sby = _belt_surface_vel(b, px, py)

            rvx = (b.vx - b.omega * r_by + sbx) - (a.vx - a.omega * r_ay + sax)
            rvy = (b.vy + b.omega * r_bx + sby) - (a.vy + a.omega * r_ax + say)
            vn = rvx * nx + rvy * ny
            vt0 = rvx * tx + rvy * ty
            v_bias = -self.restitution * vn if vn < rest_thresh else 0.0

            pts.append(
                ContactPoint(
                    px,
                    py,
                    depth,
                    r_ax,
                    r_ay,
                    r_bx,
                    r_by,
                    sbx - sax,
                    sby - say,
                    1.0 / k_n if k_n > 1e-12 else 0.0,
                    1.0 / k_t if k_t > 1e-12 else 0.0,
                    v_bias,
                    vn,
                    vt0,
                )
            )
        self.points = pts

    def solve_velocity(self) -> None:
        a = self.body_a
        b = self.body_b
        nx = self.nx
        ny = self.ny
        tx = self.tx
        ty = self.ty
        im_a = a.inv_mass
        ii_a = a.inv_inertia
        im_b = b.inv_mass
        ii_b = b.inv_inertia
        has_fric = self.mu_static > 0.0 or self.mu_dynamic > 0.0
        mu_s = self.mu_static
        mu_d = self.mu_dynamic

        for cp in self.points:
            # 1. Normal impulse FIRST
            rvx_n = b.vx - b.omega * cp.r_by - (a.vx - a.omega * cp.r_ay)
            rvy_n = b.vy + b.omega * cp.r_bx - (a.vy + a.omega * cp.r_ax)
            vn = rvx_n * nx + rvy_n * ny

            d_jn = (-vn + cp.velocity_bias) * cp.mass_normal
            new_jn = cp.jn + d_jn
            if new_jn < 0.0:
                new_jn = 0.0
            apply_jn = new_jn - cp.jn
            cp.jn = new_jn

            px_n = apply_jn * nx
            py_n = apply_jn * ny

            if im_a:
                a.vx -= im_a * px_n
                a.vy -= im_a * py_n
            if ii_a:
                a.omega -= ii_a * (cp.r_ax * py_n - cp.r_ay * px_n)
            if im_b:
                b.vx += im_b * px_n
                b.vy += im_b * py_n
            if ii_b:
                b.omega += ii_b * (cp.r_bx * py_n - cp.r_by * px_n)

            # 2. Tangential friction impulse
            if has_fric:
                rvx = b.vx - b.omega * cp.r_by - (a.vx - a.omega * cp.r_ay) + cp.surf_diff_x
                rvy = b.vy + b.omega * cp.r_bx - (a.vy + a.omega * cp.r_ax) + cp.surf_diff_y
                vt = rvx * tx + rvy * ty
                d_jt = -vt * cp.mass_tangent
                cand_jt = cp.jt + d_jt
                max_s = mu_s * cp.jn
                if abs(cand_jt) <= max_s and abs(cp.vt0) < 0.06:
                    new_jt = cand_jt
                    cp.was_static = True
                else:
                    max_d = mu_d * cp.jn
                    new_jt = clamp(cand_jt, -max_d, max_d)
                    cp.was_static = False

                apply_jt = new_jt - cp.jt
                cp.jt = new_jt
                px_t = apply_jt * tx
                py_t = apply_jt * ty

                if im_a:
                    a.vx -= im_a * px_t
                    a.vy -= im_a * py_t
                if ii_a:
                    a.omega -= ii_a * (cp.r_ax * py_t - cp.r_ay * px_t)
                if im_b:
                    b.vx += im_b * px_t
                    b.vy += im_b * py_t
                if ii_b:
                    b.omega += ii_b * (cp.r_bx * py_t - cp.r_by * px_t)

    def compute_step_heat(self, h: float) -> float:
        a = self.body_a
        b = self.body_b
        nx = self.nx
        ny = self.ny
        tx = self.tx
        ty = self.ty
        heat = 0.0
        n_pts = len(self.points)
        for cp in self.points:
            rvx = b.vx - b.omega * cp.r_by - (a.vx - a.omega * cp.r_ay) + cp.surf_diff_x
            rvy = b.vy + b.omega * cp.r_bx - (a.vy + a.omega * cp.r_ax) + cp.surf_diff_y
            vt_post = rvx * tx + rvy * ty
            vn_post = rvx * nx + rvy * ny
            vt_avg = 0.5 * (cp.vt0 + vt_post)

            if not cp.was_static and abs(cp.jt) > 1e-9 and abs(vt_avg) > 1e-5:
                heat += abs(cp.jt * vt_avg)

            if not cp.was_static and cp.jn > 1e-6:
                if a.shape == "conveyor" and b.type == "dynamic":
                    b.relative_slip_dist += (abs(vt_avg) * h) / n_pts
                elif b.shape == "conveyor" and a.type == "dynamic":
                    a.relative_slip_dist += (abs(vt_avg) * h) / n_pts

            if self.restitution < 0.999 and cp.vn0 < -0.12 and cp.jn > 0.0:
                loss = 0.5 * cp.jn * (abs(cp.vn0) - abs(vn_post))
                if loss > 0.0:
                    heat += loss
        return heat

    def solve_position(self) -> None:
        a = self.body_a
        b = self.body_b
        nx = self.nx
        ny = self.ny
        im_a = a.inv_mass
        ii_a = a.inv_inertia
        im_b = b.inv_mass
        ii_b = b.inv_inertia

        for cp in self.points:
            rvx = b.vx - b.omega * cp.r_by - (a.vx - a.omega * cp.r_ay)
            rvy = b.vy + b.omega * cp.r_bx - (a.vy + a.omega * cp.r_ax)
            if rvx * nx + rvy * ny > 0.025:
                continue
            corr = (cp.depth - 0.0002) * 0.35
            if corr <= 0.0:
                continue
            imp = min(corr, 0.08) * cp.mass_normal
            px = imp * nx
            py = imp * ny

            if im_a:
                a.x -= im_a * px
                a.y -= im_a * py
            if ii_a:
                a.angle -= ii_a * (cp.r_ax * py - cp.r_ay * px)
            if im_b:
                b.x += im_b * px
                b.y += im_b * py
            if ii_b:
                b.angle += ii_b * (cp.r_bx * py - cp.r_by * px)
