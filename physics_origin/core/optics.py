"""Geometrical Optics Engine: Snell's Law, Fresnel Reflectance, TIR, Cauchy Dispersion & Spherical Lenses."""

from __future__ import annotations

import math
from typing import Any

from .body import RigidBody

_next_ray_source_id = 1
WHITE_SPECTRUM_NM: tuple[int, ...] = (680, 625, 585, 535, 492, 452, 410)


def _alloc_ray_source_id(requested: int | None = None) -> int:
    global _next_ray_source_id
    if requested is not None and requested > 0:
        if requested >= _next_ray_source_id:
            _next_ray_source_id = requested + 1
        return int(requested)
    val = _next_ray_source_id
    _next_ray_source_id += 1
    return val


def wavelength_to_hex(nm: float) -> str:
    if nm >= 645:
        return "#ff4d5a"
    if nm >= 600:
        return "#ff8c3a"
    if nm >= 565:
        return "#ffd43b"
    if nm >= 510:
        return "#38e578"
    if nm >= 475:
        return "#2ad4f5"
    if nm >= 435:
        return "#5c7cfa"
    return "#b166ff"


def refractive_index_at_wavelength(body: RigidBody, wavelength_nm: float) -> float:
    n0 = max(1.0, body.refractive_index)
    disp = body.dispersion
    if abs(disp) < 1e-6:
        return n0
    lam = max(380.0, min(750.0, wavelength_nm or 589.0))
    inv_lam2 = 1e6 / (lam * lam)
    inv_d2 = 1e6 / (589.0 * 589.0)
    cauchy_norm = (inv_lam2 - inv_d2) / 3.0
    return max(1.001, n0 + disp * cauchy_norm * 2.2)


class RaySource:
    __slots__ = (
        "id",
        "name",
        "x",
        "y",
        "angle",
        "mode",
        "ray_count",
        "spread",
        "wavelength_nm",
        "max_bounces",
        "enabled",
        "_zh_name",
        "_en_name",
    )

    def __init__(self, opts: dict[str, Any] | None = None) -> None:
        opts = opts or {}

        def g(camel: str, snake: str, default: Any = None) -> Any:
            if camel in opts and opts[camel] is not None:
                return opts[camel]
            if snake in opts and opts[snake] is not None:
                return opts[snake]
            return default

        self.id: int = _alloc_ray_source_id(opts.get("id"))
        self.name: str = str(opts.get("name") or f"光学光源_{self.id}")
        self.x: float = float(opts.get("x", -5.5))
        self.y: float = float(opts.get("y", 2.5))
        self.angle: float = float(opts.get("angle", 0.0))
        self.mode: str = str(opts.get("mode") or "parallel")
        self.ray_count: int = max(1, min(25, round(float(g("rayCount", "ray_count", 7)))))
        self.spread: float = float(opts.get("spread", 1.6))
        self.wavelength_nm: float = float(g("wavelengthNm", "wavelength_nm", 532.0))
        self.max_bounces: int = int(g("maxBounces", "max_bounces", 16))
        self.enabled: bool = opts.get("enabled", True) is not False
        self._zh_name: str | None = None
        self._en_name: str | None = None

    def contains_point(self, wx: float, wy: float, pad: float = 0.25) -> bool:
        return math.hypot(wx - self.x, wy - self.y) <= 0.28 + pad

    def emit_initial_rays(self) -> list[dict[str, Any]]:
        if not self.enabled:
            return []
        rays: list[dict[str, Any]] = []
        cos_a = math.cos(self.angle)
        sin_a = math.sin(self.angle)
        perp_x = -sin_a
        perp_y = cos_a

        if self.mode == "single":
            rays.append(
                {
                    "ox": self.x,
                    "oy": self.y,
                    "dx": cos_a,
                    "dy": sin_a,
                    "wavelength_nm": self.wavelength_nm,
                    "color": wavelength_to_hex(self.wavelength_nm),
                    "is_white_parent": False,
                    "intensity": 1.0,
                    "depth": 0,
                    "max_bounces": self.max_bounces,
                }
            )
        elif self.mode == "white":
            for nm in WHITE_SPECTRUM_NM:
                rays.append(
                    {
                        "ox": self.x,
                        "oy": self.y,
                        "dx": cos_a,
                        "dy": sin_a,
                        "wavelength_nm": float(nm),
                        "color": wavelength_to_hex(nm),
                        "is_white_parent": True,
                        "intensity": 0.95,
                        "depth": 0,
                        "max_bounces": self.max_bounces,
                    }
                )
        elif self.mode == "parallel":
            count = max(1, self.ray_count)
            half_w = max(0.05, self.spread * 0.5)
            col = wavelength_to_hex(self.wavelength_nm)
            for i in range(count):
                u = 0.0 if count == 1 else (i / (count - 1)) * 2.0 - 1.0
                off = u * half_w
                rays.append(
                    {
                        "ox": self.x + perp_x * off,
                        "oy": self.y + perp_y * off,
                        "dx": cos_a,
                        "dy": sin_a,
                        "wavelength_nm": self.wavelength_nm,
                        "color": col,
                        "is_white_parent": False,
                        "intensity": 0.92,
                        "depth": 0,
                        "max_bounces": self.max_bounces,
                    }
                )
        elif self.mode == "fan":
            count = max(2, self.ray_count)
            half_cone = max(0.05, min(math.pi * 0.95, self.spread * 0.5))
            col = wavelength_to_hex(self.wavelength_nm)
            for i in range(count):
                u = (i / (count - 1)) * 2.0 - 1.0
                ang = self.angle + u * half_cone
                rays.append(
                    {
                        "ox": self.x,
                        "oy": self.y,
                        "dx": math.cos(ang),
                        "dy": math.sin(ang),
                        "wavelength_nm": self.wavelength_nm,
                        "color": col,
                        "is_white_parent": False,
                        "intensity": 0.9,
                        "depth": 0,
                        "max_bounces": self.max_bounces,
                    }
                )
        return rays

    def serialize(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "name": self.name,
            "x": self.x,
            "y": self.y,
            "angle": self.angle,
            "mode": self.mode,
            "rayCount": self.ray_count,
            "spread": self.spread,
            "wavelengthNm": self.wavelength_nm,
            "maxBounces": self.max_bounces,
            "enabled": self.enabled,
        }


def get_lens_spec(body: RigidBody) -> dict[str, Any]:
    half_h = max(0.2, body.height * 0.5)
    R = max(half_h * 1.06, body.lens_radius or 2.8)
    sag = R - math.sqrt(max(0.0, R * R - half_h * half_h))
    if body.lens_type == "biconvex":
        tc = max(2.0 * sag + 0.08, body.width)
        return {
            "kind": "biconvex",
            "half_h": half_h,
            "R": R,
            "sag": sag,
            "tc": tc,
            "cx_l": R - tc * 0.5,
            "cx_r": -R + tc * 0.5,
            "half_edge": tc * 0.5 - sag,
        }
    if body.lens_type == "planoconvex":
        tc = max(sag + 0.1, body.width)
        x_flat = -tc * 0.5
        cx_r = x_flat + tc - R
        return {
            "kind": "planoconvex",
            "half_h": half_h,
            "R": R,
            "sag": sag,
            "tc": tc,
            "x_flat": x_flat,
            "cx_r": cx_r,
            "x_rim_r": cx_r + math.sqrt(max(0.0, R * R - half_h * half_h)),
        }
    tw = max(0.12, min(body.width * 0.45, 0.36))
    half_edge = tw * 0.5 + sag
    return {
        "kind": "biconcave",
        "half_h": half_h,
        "R": R,
        "sag": sag,
        "tw": tw,
        "cx_l": -R - tw * 0.5,
        "cx_r": R + tw * 0.5,
        "half_edge": half_edge,
    }


def _intersect_ray_lens_local(
    ox: float, oy: float, dx: float, dy: float, spec: dict[str, Any]
) -> tuple[float, float, float] | None:
    EPS = 1e-5
    best_t = math.inf
    best_nx = 0.0
    best_ny = 0.0
    R = spec["R"]
    R2 = R * R
    half_h = spec["half_h"]

    def solve_circle(cx: float, r_sign: float, check_fn) -> None:
        nonlocal best_t, best_nx, best_ny
        fx = ox - cx
        fy = oy
        b = fx * dx + fy * dy
        c = fx * fx + fy * fy - R2
        disc = b * b - c
        if disc < 0.0:
            return
        s = math.sqrt(disc)
        inv_r = (1.0 / R) * r_sign
        for t in (-b - s, -b + s):
            if EPS < t < best_t:
                px = ox + dx * t
                py = oy + dy * t
                if abs(py) <= half_h + 1e-5 and check_fn(px, py):
                    best_t = t
                    best_nx = (px - cx) * inv_r
                    best_ny = py * inv_r

    kind = spec["kind"]
    if kind == "biconvex":
        cx_r = spec["cx_r"]
        cx_l = spec["cx_l"]
        solve_circle(cx_l, 1.0, lambda px, py: (px - cx_r) ** 2 + py * py <= R2 + 1e-4)
        solve_circle(cx_r, 1.0, lambda px, py: (px - cx_l) ** 2 + py * py <= R2 + 1e-4)
        half_edge = spec["half_edge"]
        if abs(dy) > 1e-8 and half_edge > 1e-4:
            for sy in (-1.0, 1.0):
                t = (sy * half_h - oy) / dy
                if EPS < t < best_t:
                    px = ox + dx * t
                    if abs(px) <= half_edge + 1e-5:
                        best_t = t
                        best_nx = 0.0
                        best_ny = sy
    elif kind == "planoconvex":
        x_flat = spec["x_flat"]
        if abs(dx) > 1e-8:
            t = (x_flat - ox) / dx
            if EPS < t < best_t:
                py = oy + dy * t
                if abs(py) <= half_h + 1e-5:
                    best_t = t
                    best_nx = -1.0
                    best_ny = 0.0
        solve_circle(spec["cx_r"], 1.0, lambda px, py: px >= x_flat - 1e-4)
        x_rim_r = spec["x_rim_r"]
        if abs(dy) > 1e-8:
            for sy in (-1.0, 1.0):
                t = (sy * half_h - oy) / dy
                if EPS < t < best_t:
                    px = ox + dx * t
                    if x_flat - 1e-5 <= px <= x_rim_r + 1e-5:
                        best_t = t
                        best_nx = 0.0
                        best_ny = sy
    else:
        solve_circle(spec["cx_l"], -1.0, lambda px, py: px <= 0.0)
        solve_circle(spec["cx_r"], -1.0, lambda px, py: px >= 0.0)
        half_edge = spec["half_edge"]
        if abs(dy) > 1e-8:
            for sy in (-1.0, 1.0):
                t = (sy * half_h - oy) / dy
                if EPS < t < best_t:
                    px = ox + dx * t
                    if abs(px) <= half_edge + 1e-5:
                        best_t = t
                        best_nx = 0.0
                        best_ny = sy

    if best_t == math.inf:
        return None
    return (best_t, best_nx, best_ny)


def _intersect_ray_body(
    ox: float, oy: float, dx: float, dy: float, body: RigidBody
) -> tuple[float, float, float, RigidBody] | None:
    EPS = 1e-5

    # 1. Analytical spherical lens
    if body.optical_mode == "glass" and body.lens_type and body.lens_type != "none":
        c = math.cos(-body.angle)
        s = math.sin(-body.angle)
        rx = ox - body.x
        ry = oy - body.y
        lox = rx * c - ry * s
        loy = rx * s + ry * c
        ldx = dx * c - dy * s
        ldy = dx * s + dy * c
        hit = _intersect_ray_lens_local(lox, loy, ldx, ldy, get_lens_spec(body))
        if hit is None:
            return None
        t, hnx, hny = hit
        wc = math.cos(body.angle)
        ws = math.sin(body.angle)
        return (t, hnx * wc - hny * ws, hnx * ws + hny * wc, body)

    # 2. Analytical circle / rod lens
    if body.shape in ("circle", "particle"):
        fx = ox - body.x
        fy = oy - body.y
        R = body.radius
        b = fx * dx + fy * dy
        c = fx * fx + fy * fy - R * R
        if c > 0.0 and b > 0.0:
            return None
        disc = b * b - c
        if disc < 0.0:
            return None
        s = math.sqrt(disc)
        t = -b - s
        if t <= EPS:
            t = -b + s
        if t <= EPS:
            return None
        px = ox + dx * t
        py = oy + dy * t
        return (t, (px - body.x) / R, (py - body.y) / R, body)

    # 3. Analytical spherical / circular arc mirror
    if body.shape == "arc":
        wcx, wcy = body.get_world_arc_center()
        R = body.radius
        fx = ox - wcx
        fy = oy - wcy
        b = fx * dx + fy * dy
        c = fx * fx + fy * fy - R * R
        disc = b * b - c
        if disc < 0.0:
            return None
        s = math.sqrt(disc)
        start_a = (body.arc_start + body.angle) % math.tau
        for t in (-b - s, -b + s):
            if t <= EPS:
                continue
            px = ox + dx * t
            py = oy + dy * t
            ang = math.atan2(py - wcy, px - wcx) % math.tau
            rel = (ang - start_a) % math.tau
            if rel <= body.arc_sweep + 1e-4:
                return (t, (px - wcx) / R, (py - wcy) / R, body)
        return None

    # 4. Exact convex polygon
    verts = body.world_verts
    norms = body.world_normals
    m = len(verts)
    if m < 3:
        return None

    fbx = ox - body.x
    fby = oy - body.y
    proj = -(fbx * dx + fby * dy)
    perp2 = fbx * fbx + fby * fby - proj * proj
    br = body.bound_radius + 0.05
    if perp2 > br * br:
        return None

    best_t = math.inf
    best_nx = 0.0
    best_ny = 0.0

    for i in range(m):
        ax, ay = verts[i]
        bx, by = verts[(i + 1) % m]
        ex = bx - ax
        ey = by - ay
        denom = dx * ey - dy * ex
        if abs(denom) < 1e-10:
            continue
        aox = ax - ox
        aoy = ay - oy
        t = (aox * ey - aoy * ex) / denom
        if t <= EPS or t >= best_t:
            continue
        u = (aox * dy - aoy * dx) / denom
        if -1e-6 <= u <= 1.0 + 1e-6:
            best_t = t
            best_nx, best_ny = norms[i]

    if best_t == math.inf:
        return None
    return (best_t, best_nx, best_ny, body)


def trace_world_rays(world: Any, max_range: float = 28.0) -> list[dict[str, Any]]:
    if not world.ray_sources:
        return []

    optical_bodies = [b for b in world.bodies if b.optical_mode and b.optical_mode != "none"]
    segments: list[dict[str, Any]] = []
    queue: list[dict[str, Any]] = []

    for src in world.ray_sources:
        queue.extend(src.emit_initial_rays())

    guard = 0
    while queue and guard < 900:
        guard += 1
        ray = queue.pop()
        if ray["intensity"] < 0.03 or ray["depth"] > ray["max_bounces"]:
            continue

        ox = ray["ox"]
        oy = ray["oy"]
        dx = ray["dx"]
        dy = ray["dy"]

        closest = None
        for ob in optical_bodies:
            hit = _intersect_ray_body(ox, oy, dx, dy, ob)
            if hit is not None and (closest is None or hit[0] < closest[0]):
                closest = hit

        is_white_core = bool(ray["is_white_parent"] and ray["depth"] == 0)
        seg_col = "#fff8eb" if is_white_core else ray["color"]
        seg_int = 0.28 if is_white_core else ray["intensity"]

        if closest is None or closest[0] > max_range:
            segments.append(
                {
                    "x1": ox,
                    "y1": oy,
                    "x2": ox + dx * max_range,
                    "y2": oy + dy * max_range,
                    "color": seg_col,
                    "intensity": seg_int,
                    "is_white_core": is_white_core,
                    "wavelength_nm": ray["wavelength_nm"],
                }
            )
            continue

        hit_t, cnx, cny, hit_body = closest
        hx = ox + dx * hit_t
        hy = oy + dy * hit_t

        segments.append(
            {
                "x1": ox,
                "y1": oy,
                "x2": hx,
                "y2": hy,
                "color": seg_col,
                "intensity": seg_int,
                "is_white_core": is_white_core,
                "wavelength_nm": ray["wavelength_nm"],
            }
        )

        if hit_body.optical_mode == "absorber":
            continue

        dot_out = dx * cnx + dy * cny
        entering = dot_out < 0.0
        nx = cnx if entering else -cnx
        ny = cny if entering else -cny
        cos_i = min(1.0, max(0.0, -(dx * nx + dy * ny)))

        rdx = dx + 2.0 * cos_i * nx
        rdy = dy + 2.0 * cos_i * ny
        r_len = math.hypot(rdx, rdy) or 1.0
        rdx /= r_len
        rdy /= r_len

        if hit_body.optical_mode == "mirror":
            queue.append(
                {
                    "ox": hx + nx * 1e-4,
                    "oy": hy + ny * 1e-4,
                    "dx": rdx,
                    "dy": rdy,
                    "wavelength_nm": ray["wavelength_nm"],
                    "color": ray["color"],
                    "is_white_parent": ray["is_white_parent"],
                    "intensity": ray["intensity"] * 0.97,
                    "depth": ray["depth"] + 1,
                    "max_bounces": ray["max_bounces"],
                }
            )
            continue

        # Dielectric refraction (Snell + Fresnel + TIR)
        n_glass = refractive_index_at_wavelength(hit_body, ray["wavelength_nm"])
        n1 = 1.0 if entering else n_glass
        n2 = n_glass if entering else 1.0
        eta = n1 / n2
        k = 1.0 - eta * eta * (1.0 - cos_i * cos_i)

        if k < 0.0:
            # Total internal reflection
            queue.append(
                {
                    "ox": hx + nx * 1e-4,
                    "oy": hy + ny * 1e-4,
                    "dx": rdx,
                    "dy": rdy,
                    "wavelength_nm": ray["wavelength_nm"],
                    "color": ray["color"],
                    "is_white_parent": False,
                    "intensity": ray["intensity"] * 0.98,
                    "depth": ray["depth"] + 1,
                    "max_bounces": ray["max_bounces"],
                }
            )
        else:
            cos_t = math.sqrt(k)
            rs = (n1 * cos_i - n2 * cos_t) / (n1 * cos_i + n2 * cos_t + 1e-12)
            rp = (n1 * cos_t - n2 * cos_i) / (n1 * cos_t + n2 * cos_i + 1e-12)
            refl = min(1.0, 0.5 * (rs * rs + rp * rp))

            tdx = eta * dx + (eta * cos_i - cos_t) * nx
            tdy = eta * dy + (eta * cos_i - cos_t) * ny
            t_len = math.hypot(tdx, tdy) or 1.0
            tdx /= t_len
            tdy /= t_len

            queue.append(
                {
                    "ox": hx - nx * 1e-4,
                    "oy": hy - ny * 1e-4,
                    "dx": tdx,
                    "dy": tdy,
                    "wavelength_nm": ray["wavelength_nm"],
                    "color": ray["color"],
                    "is_white_parent": False,
                    "intensity": ray["intensity"] * (1.0 - refl),
                    "depth": ray["depth"] + 1,
                    "max_bounces": ray["max_bounces"],
                }
            )

            allow_partial_refl = (
                (not ray["is_white_parent"])
                or ray["depth"] > 0
                or ray["wavelength_nm"] == 585.0
            )
            if allow_partial_refl and ray["intensity"] * refl > 0.04 and ray["depth"] < 6:
                queue.append(
                    {
                        "ox": hx + nx * 1e-4,
                        "oy": hy + ny * 1e-4,
                        "dx": rdx,
                        "dy": rdy,
                        "wavelength_nm": ray["wavelength_nm"],
                        "color": "#e2e8f0"
                        if (ray["is_white_parent"] and ray["depth"] == 0)
                        else ray["color"],
                        "is_white_parent": False,
                        "intensity": max(0.08, ray["intensity"] * refl * 1.4),
                        "depth": ray["depth"] + 1,
                        "max_bounces": ray["max_bounces"],
                    }
                )

    return segments
