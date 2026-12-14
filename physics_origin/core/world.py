"""Symplectic Velocity-Verlet + SHAKE/RATTLE + Boris PhysicsWorld (with NumPy pair acceleration)."""

from __future__ import annotations

import math
from typing import Any

import numpy as np

from .body import RigidBody
from .collision import ContactConstraint, detect_collision
from .constraints import WeldJoint, create_constraint_from_data
from .fields import FieldZone
from .optics import RaySource


class PhysicsWorld:
    def __init__(self) -> None:
        self.bodies: list[RigidBody] = []
        self._body_map: dict[int, RigidBody] = {}
        self.constraints: list[Any] = []
        self.fields: list[FieldZone] = []
        self.ray_sources: list[RaySource] = []

        # 1. Uniform Gravity & Air Drag (strictly lossless defaults)
        self.gravity_x: float = 0.0
        self.gravity_y: float = -9.81
        self.linear_drag: float = 0.0

        # 2. Rotating non-inertial frame
        self.frame_omega: float = 0.0

        # 3. N-body gravitation, Coulomb & EM fields
        self.n_body_gravity: bool = False
        self.G: float = 8.0
        self.coulomb_enabled: bool = False
        self.k_coulomb: float = 20.0
        self.electric_x: float = 0.0
        self.electric_y: float = 0.0
        self.magnetic_bz: float = 0.0

        # 4. Exact Archimedes hydrostatic buoyancy half-space
        self.buoyancy_enabled: bool = False
        self.fluid_level_y: float = 1.5
        self.fluid_density: float = 12.0
        self.fluid_drag: float = 0.0

        # 5. Lennard-Jones 12-6 molecular dynamics
        self.lj_enabled: bool = False
        self.lj_epsilon: float = 1.6
        self.lj_sigma: float = 0.44

        # Solver settings
        self.substeps: int = 60
        self.velocity_iterations: int = 16
        self.position_iterations: int = 4

        self.time: float = 0.0
        self.initial_energy: float = 0.0
        self.thermal_loss: float = 0.0
        self.datum_y: float = 0.0

        self.live_contacts: list[dict[str, Any]] = []
        self.authored_snapshot: dict[str, Any] | None = None
        self.history: list[dict[str, Any]] = []
        self.max_history_frames: int = 1800
        self.max_trail_length: int = 320

    def clear(self) -> None:
        self.bodies.clear()
        self._body_map.clear()
        self.constraints.clear()
        self.fields.clear()
        self.ray_sources.clear()
        self.live_contacts.clear()
        self.history.clear()
        self.time = 0.0
        self.thermal_loss = 0.0
        self.frame_omega = 0.0
        self.n_body_gravity = False
        self.coulomb_enabled = False
        self.electric_x = 0.0
        self.electric_y = 0.0
        self.magnetic_bz = 0.0
        self.buoyancy_enabled = False
        self.fluid_drag = 0.0
        self.linear_drag = 0.0
        self.lj_enabled = False

    def add_body(self, opts_or_body: RigidBody | dict[str, Any]) -> RigidBody:
        b = opts_or_body if isinstance(opts_or_body, RigidBody) else RigidBody(opts_or_body)
        self.bodies.append(b)
        self._body_map[b.id] = b
        self.recompute_datum()
        return b

    def remove_body(self, body_id: int) -> None:
        self.bodies = [b for b in self.bodies if b.id != body_id]
        self._body_map.pop(body_id, None)
        self.constraints = [
            c for c in self.constraints if c.body_a_id != body_id and c.body_b_id != body_id
        ]
        self.recompute_datum()

    def get_body_by_id(self, body_id: int | None) -> RigidBody | None:
        if body_id is None:
            return None
        return self._body_map.get(body_id)

    def add_constraint(self, c: Any) -> Any:
        self.constraints.append(c)
        return c

    def remove_constraint(self, cid: int) -> None:
        self.constraints = [c for c in self.constraints if c.id != cid]

    def get_constraint_by_id(self, cid: int | None) -> Any:
        if cid is None:
            return None
        for c in self.constraints:
            if c.id == cid:
                return c
        return None

    def add_field(self, opts_or_fz: FieldZone | dict[str, Any]) -> FieldZone:
        fz = opts_or_fz if isinstance(opts_or_fz, FieldZone) else FieldZone(opts_or_fz)
        self.fields.append(fz)
        return fz

    def remove_field(self, fid: int) -> None:
        self.fields = [f for f in self.fields if f.id != fid]

    def get_field_by_id(self, fid: int | None) -> FieldZone | None:
        if fid is None:
            return None
        for f in self.fields:
            if f.id == fid:
                return f
        return None

    def add_ray_source(self, opts_or_rs: RaySource | dict[str, Any]) -> RaySource:
        rs = opts_or_rs if isinstance(opts_or_rs, RaySource) else RaySource(opts_or_rs)
        self.ray_sources.append(rs)
        return rs

    def remove_ray_source(self, rid: int) -> None:
        self.ray_sources = [r for r in self.ray_sources if r.id != rid]

    def get_ray_source_by_id(self, rid: int | None) -> RaySource | None:
        if rid is None:
            return None
        for r in self.ray_sources:
            if r.id == rid:
                return r
        return None

    def sample_em_field_at(self, wx: float, wy: float, eval_time: float = 0.0) -> tuple[float, float, float]:
        ex = self.electric_x
        ey = self.electric_y
        bz = self.magnetic_bz
        for fz in self.fields:
            s = fz.sample_at(wx, wy, eval_time)
            if s is not None:
                ex += s[0]
                ey += s[1]
                bz += s[2]
        return (ex, ey, bz)

    def recompute_datum(self) -> None:
        min_y = 0.0
        found = False
        for b in self.bodies:
            if b.type == "static" and b.shape == "box" and b.width >= 6.0:
                if not found or b.aabb_max_y < min_y:
                    min_y = b.aabb_max_y
                    found = True
        self.datum_y = min_y if found else 0.0

    def _build_excluded_pairs(self) -> set[tuple[int, int]]:
        excl: set[tuple[int, int]] = set()
        for c in self.constraints:
            if not c.collide_connected and not c.broken:
                a_id = c.body_a_id
                b_id = c.body_b_id
                if a_id and b_id:
                    excl.add((a_id, b_id) if a_id < b_id else (b_id, a_id))
        return excl

    def capture_authored_state(self) -> None:
        self.authored_snapshot = self.serialize_scene()
        self.time = 0.0
        self.thermal_loss = 0.0
        self.live_contacts.clear()
        for b in self.bodies:
            b.trail = [(b.x, b.y)]
            b.ax = 0.0
            b.ay = 0.0
            b.alpha = 0.0
            b.contact_normal_mag = 0.0
            b.contact_friction_mag = 0.0
            b.belt_phase = 0.0
            b.relative_slip_dist = 0.0
            b.cap_u = b.capacitor_voltage
            b.induced_current = 0.0
            b.ampere_force_mag = 0.0
            b.wave_fronts = []
            b.next_wave_emit_time = 0.0
        for c in self.constraints:
            if c.kind == "weld":
                c.broken = False
        self.initial_energy = self.compute_energies()["mechanical"]
        self.history.clear()
        self.record_history_frame()

    def restore_authored_state(self) -> None:
        if self.authored_snapshot is None:
            return
        self.load_scene_data(self.authored_snapshot, capture_as_authored=False)
        self.time = 0.0
        self.thermal_loss = 0.0
        self.live_contacts.clear()
        self.initial_energy = self.compute_energies()["mechanical"]
        self.history.clear()
        self.record_history_frame()

    def compute_submerged_hydrostatics(self, b: RigidBody) -> tuple[float, float, float]:
        """Exact circular-segment & Sutherland-Hodgman polygon submerged area + center of buoyancy."""
        top_fluid = self.fluid_level_y
        if b.aabb_min_y >= top_fluid:
            return (0.0, b.x, b.y)

        if b.shape in ("circle", "particle"):
            R = b.radius
            u = top_fluid - b.y
            if u <= -R:
                return (0.0, b.x, b.y)
            if u >= R:
                return (math.pi * R * R, b.x, b.y)
            h2 = max(0.0, R * R - u * u)
            h_sqrt = math.sqrt(h2)
            area = R * R * math.acos(max(-1.0, min(1.0, -u / R))) + u * h_sqrt
            if area < 1e-10:
                return (0.0, b.x, b.y)
            cy = b.y - (2.0 * h2 * h_sqrt) / (3.0 * area)
            return (area, b.x, cy)

        verts = b.world_verts
        m = len(verts)
        if m < 3:
            if b.aabb_max_y <= top_fluid:
                return (b.area, b.x, b.y)
            span_y = max(1e-5, b.aabb_max_y - b.aabb_min_y)
            d = top_fluid - b.aabb_min_y
            return (b.area * (d / span_y), b.x, b.aabb_min_y + 0.5 * d)

        clipped: list[tuple[float, float]] = []
        for i in range(m):
            cur = verts[i]
            prev = verts[i - 1]
            cur_in = cur[1] <= top_fluid
            prev_in = prev[1] <= top_fluid
            if cur_in != prev_in:
                dy = cur[1] - prev[1]
                t = (top_fluid - prev[1]) / dy if abs(dy) > 1e-12 else 0.0
                clipped.append((prev[0] + (cur[0] - prev[0]) * t, top_fluid))
            if cur_in:
                clipped.append(cur)

        k_len = len(clipped)
        if k_len < 3:
            return (0.0, b.x, b.y)

        area2 = 0.0
        cx6 = 0.0
        cy6 = 0.0
        for i in range(k_len):
            px, py = clipped[i]
            qx, qy = clipped[(i + 1) % k_len]
            cross = px * qy - qx * py
            area2 += cross
            cx6 += (px + qx) * cross
            cy6 += (py + qy) * cross
        if abs(area2) < 1e-10:
            return (0.0, b.x, b.y)
        inv3a2 = 1.0 / (3.0 * area2)
        return (0.5 * abs(area2), cx6 * inv3a2, cy6 * inv3a2)

    def compute_buoyancy_potential(self, b: RigidBody) -> float:
        area, _, cy = self.compute_submerged_hydrostatics(b)
        if area <= 0.0:
            return 0.0
        return self.fluid_density * (-self.gravity_y) * area * (self.fluid_level_y - cy)

    def _apply_lj_kick_numpy(self, particles: list[RigidBody], dt_kick: float) -> None:
        n_p = len(particles)
        sig = max(0.12, self.lj_sigma)
        eps = max(0.01, self.lj_epsilon)
        rc = 2.6 * sig
        rc2 = rc * rc
        min_r2 = 0.42 * sig * sig
        sig2 = sig * sig
        inv_rc2 = sig2 / rc2
        s6c = inv_rc2 * inv_rc2 * inv_rc2
        s12c = s6c * s6c
        f_cut = (24.0 * eps * (2.0 * s12c - s6c)) / rc

        xs = np.fromiter((p.x for p in particles), dtype=np.float64, count=n_p)
        ys = np.fromiter((p.y for p in particles), dtype=np.float64, count=n_p)
        dx = xs[None, :] - xs[:, None]
        dy = ys[None, :] - ys[:, None]
        d2 = dx * dx + dy * dy
        mask = (d2 < rc2) & (d2 > 1e-10)
        if not np.any(mask):
            return

        r2 = np.where(mask, np.maximum(d2, min_r2), 1.0)
        r = np.sqrt(r2)
        s2 = sig2 / r2
        s6 = s2 * s2 * s2
        s12 = s6 * s6
        f_repul = np.where(mask, (24.0 * eps * (2.0 * s12 - s6)) / r - f_cut, 0.0)
        # On particle i, force from j is -f_repul * (x_j - x_i)/r
        coeff = -f_repul / r
        fx = np.sum(coeff * dx, axis=1)
        fy = np.sum(coeff * dy, axis=1)

        for idx, p in enumerate(particles):
            if p.type == "dynamic":
                p.vx += float(fx[idx]) * p.inv_mass * dt_kick
                p.vy += float(fy[idx]) * p.inv_mass * dt_kick

    def apply_forces_kick(
        self,
        dt_kick: float,
        eval_time: float,
        lj_particles: list[RigidBody] | None = None,
    ) -> float:
        bodies = self.bodies
        n = len(bodies)
        gx = self.gravity_x
        gy = self.gravity_y
        omega_f2 = self.frame_omega * self.frame_omega
        buoy_on = self.buoyancy_enabled
        lin_drag = self.linear_drag
        has_em_zones = bool(self.fields)
        ex_g = self.electric_x
        ey_g = self.electric_y
        diss = 0.0

        for b in bodies:
            if b.type != "dynamic":
                continue
            fx = b.mass * gx
            fy = b.mass * gy
            tau = b.applied_torque

            if omega_f2 > 0.0:
                fx += b.mass * omega_f2 * b.x
                fy += b.mass * omega_f2 * b.y

            if b.charge != 0.0:
                if has_em_zones:
                    ex, ey, _ = self.sample_em_field_at(b.x, b.y, eval_time)
                else:
                    ex, ey = ex_g, ey_g
                fx += b.charge * ex
                fy += b.charge * ey

            if buoy_on:
                area, cx, _ = self.compute_submerged_hydrostatics(b)
                if area > 0.0:
                    fb_y = self.fluid_density * (-gy) * area
                    fy += fb_y
                    tau += (cx - b.x) * fb_y
                    if self.fluid_drag > 0.0:
                        sub_frac = area / b.area
                        v2 = b.vx * b.vx + b.vy * b.vy
                        diss += (
                            self.fluid_drag
                            * sub_frac
                            * (b.mass * v2 + b.inertia * b.omega * b.omega)
                            * dt_kick
                        )
                        fx -= self.fluid_drag * sub_frac * b.mass * b.vx
                        fy -= self.fluid_drag * sub_frac * b.mass * b.vy
                        tau -= self.fluid_drag * sub_frac * b.inertia * b.omega

            if b.forces:
                for f in b.forces:
                    if not f.enabled:
                        continue
                    if f.duration > 0.0 and eval_time > f.duration:
                        continue
                    wfx, wfy = b.get_world_force_vector(f, eval_time)
                    wpx, wpy = b.local_to_world(f.local_anchor_x, f.local_anchor_y)
                    fx += wfx
                    fy += wfy
                    tau += (wpx - b.x) * wfy - (wpy - b.y) * wfx

            if b.quad_drag > 0.0:
                v2 = b.vx * b.vx + b.vy * b.vy
                spd = math.sqrt(v2)
                diss += b.quad_drag * spd * v2 * dt_kick
                fx -= b.quad_drag * spd * b.vx
                fy -= b.quad_drag * spd * b.vy

            if lin_drag > 0.0:
                v2 = b.vx * b.vx + b.vy * b.vy
                diss += lin_drag * (b.mass * v2 + 0.5 * b.inertia * b.omega * b.omega) * dt_kick
                fx -= lin_drag * b.mass * b.vx
                fy -= lin_drag * b.mass * b.vy
                tau -= lin_drag * b.inertia * b.omega * 0.5

            b.vx += fx * b.inv_mass * dt_kick
            b.vy += fy * b.inv_mass * dt_kick
            if b.inv_inertia:
                b.omega += tau * b.inv_inertia * dt_kick

        # Exact unsoftened 1/r² N-body gravity
        if self.n_body_gravity:
            min_r2 = 1e-4
            G = self.G
            for i in range(n):
                bi = bodies[i]
                for j in range(i + 1, n):
                    bj = bodies[j]
                    if bi.type != "dynamic" and bj.type != "dynamic":
                        continue
                    dx = bj.x - bi.x
                    dy = bj.y - bi.y
                    d2 = dx * dx + dy * dy
                    if d2 < 1e-12:
                        continue
                    r2 = min_r2 if d2 < min_r2 else d2
                    r = math.sqrt(r2)
                    f_over_r = (G * bi.mass * bj.mass) / (r2 * r)
                    if bi.type == "dynamic":
                        bi.vx += f_over_r * dx * bi.inv_mass * dt_kick
                        bi.vy += f_over_r * dy * bi.inv_mass * dt_kick
                    if bj.type == "dynamic":
                        bj.vx -= f_over_r * dx * bj.inv_mass * dt_kick
                        bj.vy -= f_over_r * dy * bj.inv_mass * dt_kick

        # Exact unsoftened 1/r² Coulomb electrostatics
        if self.coulomb_enabled:
            min_r2 = 1e-4
            kc = self.k_coulomb
            for i in range(n):
                bi = bodies[i]
                if bi.charge == 0.0:
                    continue
                for j in range(i + 1, n):
                    bj = bodies[j]
                    if bj.charge == 0.0:
                        continue
                    if bi.type != "dynamic" and bj.type != "dynamic":
                        continue
                    dx = bj.x - bi.x
                    dy = bj.y - bi.y
                    d2 = dx * dx + dy * dy
                    if d2 < 1e-12:
                        continue
                    r2 = min_r2 if d2 < min_r2 else d2
                    r = math.sqrt(r2)
                    f_repel = (kc * bi.charge * bj.charge) / (r2 * r)
                    if bi.type == "dynamic":
                        bi.vx -= f_repel * dx * bi.inv_mass * dt_kick
                        bi.vy -= f_repel * dy * bi.inv_mass * dt_kick
                    if bj.type == "dynamic":
                        bj.vx += f_repel * dx * bj.inv_mass * dt_kick
                        bj.vy += f_repel * dy * bj.inv_mass * dt_kick

        # Shifted-force C¹ Lennard-Jones 12-6
        if self.lj_enabled:
            parts = lj_particles if lj_particles is not None else [b for b in bodies if b.shape == "particle"]
            if len(parts) >= 2:
                self._apply_lj_kick_numpy(parts, dt_kick)

        # Springs & Torsion springs
        for c in self.constraints:
            if hasattr(c, "apply_force"):
                diss += c.apply_force(self, dt_kick)

        # Faraday-Ampere exact exponential induction
        diss += self.apply_conductor_induction(dt_kick, eval_time)
        return diss

    def apply_conductor_induction(self, dt_kick: float, eval_time: float) -> float:
        joule_heat = 0.0
        groups: dict[int, list[tuple[RigidBody, float, float, float, float, float]]] = {}

        for b in self.bodies:
            if not b.is_conductor or b.type != "dynamic":
                continue
            _, _, bz = self.sample_em_field_at(b.x, b.y, eval_time)
            alx, aly = (0.0, 1.0) if b.height >= b.width else (1.0, 0.0)
            c = math.cos(b.angle)
            s = math.sin(b.angle)
            lx = alx * c - aly * s
            ly = alx * s + aly * c
            sx = ly
            sy = -lx
            vs = b.vx * sx + b.vy * sy
            BL = bz * b.conductor_length

            if b.circuit_group == 0:
                R = max(0.02, b.resistance)
                if b.capacitor_c > 0.0 and b.inv_mass > 0.0:
                    C = b.capacitor_c
                    u0 = b.cap_u
                    e0 = u0 - BL * vs
                    gamma = 1.0 / (R * C) + (BL * BL * b.inv_mass) / R
                    exp1 = math.exp(-gamma * dt_kick)
                    exp2 = exp1 * exp1
                    dq = (e0 / R) * ((1.0 - exp1) / gamma) if gamma > 1e-10 else (e0 / R) * dt_kick
                    d_qj = (
                        ((e0 * e0) / R) * ((1.0 - exp2) / (2.0 * gamma))
                        if gamma > 1e-10
                        else ((e0 * e0) / R) * dt_kick
                    )
                    b.cap_u = u0 - dq / C
                    dv = BL * b.inv_mass * dq
                    b.vx += dv * sx
                    b.vy += dv * sy
                    i_mid = dq / max(1e-9, dt_kick)
                    b.induced_current = i_mid
                    b.ampere_force_mag = abs(i_mid * BL)
                    joule_heat += d_qj
                elif b.inv_mass > 0.0 and abs(BL) > 1e-9:
                    gamma = (BL * BL * b.inv_mass) / R
                    vs1 = vs * math.exp(-gamma * dt_kick)
                    dv = vs1 - vs
                    b.vx += dv * sx
                    b.vy += dv * sy
                    dq = -(b.mass * dv) / BL
                    i_mid = dq / max(1e-9, dt_kick)
                    b.induced_current = i_mid
                    b.ampere_force_mag = abs(i_mid * BL)
                    joule_heat += 0.5 * b.mass * (vs * vs - vs1 * vs1)
                else:
                    b.induced_current = 0.0
                    b.ampere_force_mag = 0.0
            else:
                groups.setdefault(b.circuit_group, []).append(
                    (b, sx, sy, vs, BL, b.x * sx + b.y * sy)
                )

        for grp_list in groups.values():
            if len(grp_list) == 1:
                b, sx, sy, vs, BL, _ = grp_list[0]
                R = max(0.02, b.resistance)
                if b.inv_mass > 0.0 and abs(BL) > 1e-9:
                    gamma = (BL * BL * b.inv_mass) / R
                    vs1 = vs * math.exp(-gamma * dt_kick)
                    dv = vs1 - vs
                    b.vx += dv * sx
                    b.vy += dv * sy
                    i_mid = -(b.mass * dv) / (BL * max(1e-9, dt_kick))
                    b.induced_current = i_mid
                    b.ampere_force_mag = abs(i_mid * BL)
                    joule_heat += 0.5 * b.mass * (vs * vs - vs1 * vs1)
            elif len(grp_list) >= 2:
                grp_list.sort(key=lambda item: item[5])
                rear_b, rsx, rsy, rvs, r_bl, _ = grp_list[0]
                front_b, fsx, fsy, fvs, f_bl, _ = grp_list[-1]
                r_tot = max(0.02, rear_b.resistance + front_b.resistance)
                emf0 = f_bl * fvs - r_bl * rvs
                gamma12 = (f_bl * f_bl * front_b.inv_mass + r_bl * r_bl * rear_b.inv_mass) / r_tot
                exp1 = math.exp(-gamma12 * dt_kick)
                exp2 = exp1 * exp1
                dq = (
                    (emf0 / r_tot) * ((1.0 - exp1) / gamma12)
                    if gamma12 > 1e-10
                    else (emf0 / r_tot) * dt_kick
                )
                d_qj = (
                    ((emf0 * emf0) / r_tot) * ((1.0 - exp2) / (2.0 * gamma12))
                    if gamma12 > 1e-10
                    else ((emf0 * emf0) / r_tot) * dt_kick
                )
                i_mid = dq / max(1e-9, dt_kick)
                front_b.induced_current = i_mid
                front_b.ampere_force_mag = abs(i_mid * f_bl)
                rear_b.induced_current = -i_mid
                rear_b.ampere_force_mag = abs(i_mid * r_bl)

                front_b.vx -= f_bl * front_b.inv_mass * dq * fsx
                front_b.vy -= f_bl * front_b.inv_mass * dq * fsy
                rear_b.vx += r_bl * rear_b.inv_mass * dq * rsx
                rear_b.vy += r_bl * rear_b.inv_mass * dq * rsy
                joule_heat += d_qj

        return joule_heat

    def apply_gyroscopic_rotation(self, dt_rot: float, eval_time: float = 0.0) -> None:
        has_zones = bool(self.fields)
        f_omega2 = 2.0 * self.frame_omega
        g_bz = self.magnetic_bz
        for b in self.bodies:
            if b.type != "dynamic":
                continue
            bz_local = g_bz
            if b.charge != 0.0 and has_zones:
                bz_local = self.sample_em_field_at(b.x, b.y, eval_time)[2]
            rate = f_omega2 + (b.charge * bz_local - b.magnus_coeff * b.omega) * b.inv_mass
            if rate == 0.0:
                continue
            phi = -rate * dt_rot
            c = math.cos(phi)
            s = math.sin(phi)
            vx, vy = b.vx, b.vy
            b.vx = vx * c - vy * s
            b.vy = vx * s + vy * c

    def step(self, dt: float) -> None:
        if dt <= 0.0:
            return
        substeps = max(12, self.substeps)
        h = dt / substeps
        half_h = 0.5 * h
        bodies = self.bodies
        n = len(bodies)

        prev_vx = [b.vx for b in bodies]
        prev_vy = [b.vy for b in bodies]
        prev_w = [b.omega for b in bodies]
        for b in bodies:
            b.contact_normal_mag = 0.0
            b.contact_friction_mag = 0.0

        for c in self.constraints:
            if hasattr(c, "frame_imp"):
                c.frame_imp = 0.0
            if hasattr(c, "frame_imp_x"):
                c.frame_imp_x = 0.0
                c.frame_imp_y = 0.0
            if hasattr(c, "_pin_helper") and c._pin_helper is not None:
                c._pin_helper.frame_imp_x = 0.0
                c._pin_helper.frame_imp_y = 0.0

        holonomic = [c for c in self.constraints if c.kind != "spring" and not c.broken]
        dynamic_bodies = [b for b in bodies if b.type != "static"]
        shake_basis_joints = [hj for hj in holonomic if hasattr(hj, "capture_shake_basis")]
        # Detect whether all holonomic joints act on disjoint dynamic bodies (1-pass exact convergence)
        body_joint_ref: set[int] = set()
        decoupled_holonomic = True
        for hj in holonomic:
            for bid in (hj.body_a_id, hj.body_b_id):
                if bid is not None:
                    tb = self._body_map.get(bid)
                    if tb is not None and tb.type != "static":
                        if bid in body_joint_ref:
                            decoupled_holonomic = False
                            break
                        body_joint_ref.add(bid)
            if not decoupled_holonomic:
                break
        excluded_pairs = self._build_excluded_pairs()
        lj_particles = [b for b in bodies if b.shape == "particle"] if self.lj_enabled else None
        conveyors = [b for b in bodies if b.shape == "conveyor"]
        has_gyro = (
            self.frame_omega != 0.0
            or self.magnetic_bz != 0.0
            or bool(self.fields)
            or any(b.magnus_coeff != 0.0 for b in bodies)
        )
        contact_accum: dict[tuple[int, int, int], list[Any]] = {}

        for step_idx in range(substeps):
            sub_time = self.time + step_idx * h

            for conv in conveyors:
                conv.belt_speed += conv.belt_accel * h
                conv.belt_phase += conv.belt_speed * h

            # 1. First Velocity-Verlet half-kick + half Boris rotation
            self.thermal_loss += self.apply_forces_kick(half_h, sub_time, lj_particles)
            if has_gyro:
                self.apply_gyroscopic_rotation(half_h, sub_time)

            for hj in shake_basis_joints:
                hj.capture_shake_basis(self)

            # 2. Position drift
            for b in dynamic_bodies:
                b.x += b.vx * h
                b.y += b.vy * h
                b.angle += b.omega * h
                b.update_world_transform()

            # 3. SHAKE holonomic position projection
            if holonomic:
                shake_iters = 1 if decoupled_holonomic else 10
                for _ in range(shake_iters):
                    for hj in holonomic:
                        if not hj.broken:
                            hj.solve_position(self, h, True)

            # 4. Second half Boris rotation + second Velocity-Verlet half-kick
            if has_gyro:
                self.apply_gyroscopic_rotation(half_h, sub_time + h)
            self.thermal_loss += self.apply_forces_kick(half_h, sub_time + h, lj_particles)

            # 5. Collision detection at q(n+1) with inline AABB broad-phase culling
            contact_solvers: list[ContactConstraint] = []
            new_stick_welds: list[tuple[RigidBody, RigidBody, tuple[float, float]]] | None = None
            lj_on = self.lj_enabled

            for i in range(n):
                a = bodies[i]
                a_im = a.inv_mass
                a_min_x = a.aabb_min_x
                a_max_x = a.aabb_max_x
                a_min_y = a.aabb_min_y
                a_max_y = a.aabb_max_y
                a_cg = a.collision_group
                a_is_lj = lj_on and a.shape == "particle"
                for j in range(i + 1, n):
                    b = bodies[j]
                    if a_im == 0.0 and b.inv_mass == 0.0:
                        continue
                    if (
                        a_max_x < b.aabb_min_x
                        or b.aabb_max_x < a_min_x
                        or a_max_y < b.aabb_min_y
                        or b.aabb_max_y < a_min_y
                    ):
                        continue
                    if a_is_lj and b.shape == "particle":
                        continue
                    if a_cg < 0 and a_cg == b.collision_group:
                        continue
                    if excluded_pairs:
                        pk = (a.id, b.id) if a.id < b.id else (b.id, a.id)
                        if pk in excluded_pairs:
                            continue
                    manifold = detect_collision(a, b)
                    if manifold is not None:
                        if (a.stick_on_hit or b.stick_on_hit) and a.type == "dynamic" and b.type == "dynamic":
                            if new_stick_welds is None:
                                new_stick_welds = []
                            c0 = manifold.contacts[0]
                            new_stick_welds.append((a, b, (c0[0], c0[1])))
                            continue
                        contact_solvers.append(ContactConstraint(manifold, h))

            if new_stick_welds:
                decoupled_holonomic = False
                ke_pre = sum(b.kinetic_energy() for b in dynamic_bodies)
                for sw_a, sw_b, pt in new_stick_welds:
                    la = sw_a.world_to_local(pt[0], pt[1])
                    lb = sw_b.world_to_local(pt[0], pt[1])
                    wj = WeldJoint(
                        {
                            "name": "碰撞俘获固接",
                            "bodyAId": sw_a.id,
                            "localA": {"x": la[0], "y": la[1]},
                            "bodyBId": sw_b.id,
                            "localB": {"x": lb[0], "y": lb[1]},
                            "collideConnected": False,
                        }
                    )
                    self.constraints.append(wj)
                    holonomic.append(wj)
                    if hasattr(wj, "capture_shake_basis"):
                        shake_basis_joints.append(wj)
                    pk = (sw_a.id, sw_b.id) if sw_a.id < sw_b.id else (sw_b.id, sw_a.id)
                    excluded_pairs.add(pk)
                for hj in holonomic:
                    if not hj.broken:
                        hj.pre_step(self, h)
                for _ in range(20):
                    for hj in holonomic:
                        if not hj.broken:
                            hj.solve_velocity()
                ke_post = sum(b.kinetic_energy() for b in dynamic_bodies)
                if ke_pre > ke_post:
                    self.thermal_loss += ke_pre - ke_post

            # 6. RATTLE velocity projection & contact impulse resolution
            for hj in holonomic:
                if not hj.broken:
                    hj.pre_step(self, h)

            if holonomic or contact_solvers:
                v_iters = 1 if (decoupled_holonomic and not contact_solvers) else self.velocity_iterations
                for _ in range(v_iters):
                    for hj in holonomic:
                        if not hj.broken:
                            hj.solve_velocity()
                    for cs in contact_solvers:
                        cs.solve_velocity()

            for cs in contact_solvers:
                self.thermal_loss += cs.compute_step_heat(h)
            for hj in holonomic:
                if hj.snap_heat > 0.0:
                    self.thermal_loss += hj.snap_heat
                    hj.snap_heat = 0.0

            # 7. Resting contact position stabilization
            if contact_solvers:
                for _ in range(self.position_iterations):
                    for cs in contact_solvers:
                        cs.solve_position()
                for b in dynamic_bodies:
                    b.update_world_transform()

            # Accumulate exact frame impulses across substeps
            for cs in contact_solvers:
                for k_idx, cp in enumerate(cs.points):
                    if cp.jn <= 0.0 and abs(cp.jt) <= 0.0:
                        continue
                    key = (cs.body_a.id, cs.body_b.id, k_idx)
                    rec = contact_accum.get(key)
                    if rec is None:
                        contact_accum[key] = [
                            cp.px,
                            cp.py,
                            cs.nx,
                            cs.ny,
                            cs.tx,
                            cs.ty,
                            cp.jn,
                            cp.jt,
                            cs.body_a,
                            cs.body_b,
                        ]
                    else:
                        rec[0] = cp.px
                        rec[1] = cp.py
                        rec[2] = cs.nx
                        rec[3] = cs.ny
                        rec[4] = cs.tx
                        rec[5] = cs.ty
                        rec[6] += cp.jn
                        rec[7] += cp.jt

        self.time += dt

        # Exact frame-averaged constraint reaction forces & tensions
        for c in self.constraints:
            if c.kind == "pin":
                c.reaction_force = math.hypot(c.frame_imp_x, c.frame_imp_y) / dt
            elif c.kind == "weld":
                c.reaction_force = (
                    math.hypot(c._pin_helper.frame_imp_x, c._pin_helper.frame_imp_y) / dt
                )
            elif c.kind == "rod":
                c.tension_force = c.frame_imp / dt
            elif c.kind == "pulley":
                c.tension = max(0.0, c.frame_imp / dt)
            elif c.kind == "prismatic":
                c.normal_force = abs(c.frame_imp) / dt
            elif c.kind == "gear":
                c.transmitted_torque = abs(c.frame_imp) / dt

        self.live_contacts = []
        for rec in contact_accum.values():
            fn = rec[6] / dt
            ft = rec[7] / dt
            ba = rec[8]
            bb = rec[9]
            if fn > 0.02:
                self.live_contacts.append(
                    {
                        "x": rec[0],
                        "y": rec[1],
                        "nx": rec[2],
                        "ny": rec[3],
                        "tx": rec[4],
                        "ty": rec[5],
                        "normalForce": fn,
                        "frictionForce": ft,
                        "bodyAId": ba.id,
                        "bodyBId": bb.id,
                    }
                )
            ba.contact_normal_mag += fn
            bb.contact_normal_mag += fn
            ba.contact_friction_mag += abs(ft)
            bb.contact_friction_mag += abs(ft)

        trail_cap = self.max_trail_length or 320
        for i in range(n):
            b = bodies[i]
            b.ax = (b.vx - prev_vx[i]) / dt
            b.ay = (b.vy - prev_vy[i]) / dt
            b.alpha = (b.omega - prev_w[i]) / dt

            if b.type != "static":
                if not b.trail or math.hypot(b.x - b.trail[-1][0], b.y - b.trail[-1][1]) > 0.025:
                    b.trail.append((b.x, b.y))
                    if len(b.trail) > trail_cap:
                        del b.trail[: len(b.trail) - trail_cap]

            if b.wave_emitter:
                period = 1.0 / max(0.2, b.wave_freq or 2.0)
                max_age = 15.0 / max(0.4, b.wave_speed or 3.0)
                while self.time >= b.next_wave_emit_time - 1e-9:
                    t_emit = b.next_wave_emit_time
                    lag = max(0.0, min(dt, self.time - t_emit))
                    b.wave_fronts.append((b.x - b.vx * lag, b.y - b.vy * lag, t_emit))
                    b.next_wave_emit_time += period
                    if len(b.wave_fronts) > 56:
                        b.wave_fronts.pop(0)
                while b.wave_fronts and (self.time - b.wave_fronts[0][2]) > max_age:
                    b.wave_fronts.pop(0)

        self.record_history_frame()

    def compute_energies(self) -> dict[str, float]:
        ek = 0.0
        ep = 0.0
        es = 0.0
        g_mag = -self.gravity_y
        omega2 = self.frame_omega * self.frame_omega

        for b in self.bodies:
            if b.type != "dynamic":
                continue
            ek += b.kinetic_energy()
            ep += b.mass * (g_mag * (b.y - self.datum_y) - self.gravity_x * b.x)

            if omega2 > 0.0:
                ep -= 0.5 * b.mass * omega2 * (b.x * b.x + b.y * b.y)

            if b.charge != 0.0:
                ep -= b.charge * (self.electric_x * b.x + self.electric_y * b.y)
                for fz in self.fields:
                    if fz.enabled and fz.waveform == "constant" and (fz.ex != 0.0 or fz.ey != 0.0):
                        dx = b.x - fz.x
                        dy = b.y - fz.y
                        c = math.cos(-fz.angle)
                        s = math.sin(-fz.angle)
                        rx = dx * c - dy * s
                        ry = dx * s + dy * c
                        lx = max(-fz.width * 0.5, min(fz.width * 0.5, rx))
                        ly = max(-fz.height * 0.5, min(fz.height * 0.5, ry))
                        elx = fz.ex * c - fz.ey * s
                        ely = fz.ex * s + fz.ey * c
                        if abs(rx) <= fz.width * 0.5 or abs(ely) < 1e-6:
                            ep -= b.charge * (elx * lx + ely * ly)

            if self.buoyancy_enabled:
                ep += self.compute_buoyancy_potential(b)

            if b.is_conductor and b.capacitor_c > 0.0:
                es += 0.5 * b.capacitor_c * b.cap_u * b.cap_u

        if self.lj_enabled:
            parts = [b for b in self.bodies if b.shape == "particle"]
            n_p = len(parts)
            if n_p >= 2:
                sig = max(0.12, self.lj_sigma)
                eps = max(0.01, self.lj_epsilon)
                rc = 2.6 * sig
                rc2 = rc * rc
                min_r2 = 0.42 * sig * sig
                sig2 = sig * sig
                inv_rc2 = sig2 / rc2
                s6c = inv_rc2 * inv_rc2 * inv_rc2
                s12c = s6c * s6c
                u_cut = 4.0 * eps * (s12c - s6c)
                f_cut = (24.0 * eps * (2.0 * s12c - s6c)) / rc
                xs = np.fromiter((p.x for p in parts), dtype=np.float64, count=n_p)
                ys = np.fromiter((p.y for p in parts), dtype=np.float64, count=n_p)
                dx = xs[None, :] - xs[:, None]
                dy = ys[None, :] - ys[:, None]
                d2 = dx * dx + dy * dy
                iu, ju = np.triu_indices(n_p, k=1)
                d2_pairs = d2[iu, ju]
                valid = (d2_pairs < rc2) & (d2_pairs > 1e-10)
                if np.any(valid):
                    r2 = np.maximum(d2_pairs[valid], min_r2)
                    r = np.sqrt(r2)
                    s2 = sig2 / r2
                    s6 = s2 * s2 * s2
                    s12 = s6 * s6
                    u_raw = 4.0 * eps * (s12 - s6)
                    ep += float(np.sum(u_raw - u_cut + (r - rc) * f_cut))

        if self.n_body_gravity:
            min_r2 = 1e-4
            n = len(self.bodies)
            for i in range(n):
                bi = self.bodies[i]
                for j in range(i + 1, n):
                    bj = self.bodies[j]
                    if bi.type != "dynamic" and bj.type != "dynamic":
                        continue
                    d2 = (bj.x - bi.x) ** 2 + (bj.y - bi.y) ** 2
                    r = math.sqrt(min_r2 if d2 < min_r2 else d2)
                    ep -= (self.G * bi.mass * bj.mass) / r

        if self.coulomb_enabled:
            min_r2 = 1e-4
            n = len(self.bodies)
            for i in range(n):
                bi = self.bodies[i]
                if bi.charge == 0.0:
                    continue
                for j in range(i + 1, n):
                    bj = self.bodies[j]
                    if bj.charge == 0.0:
                        continue
                    if bi.type != "dynamic" and bj.type != "dynamic":
                        continue
                    d2 = (bj.x - bi.x) ** 2 + (bj.y - bi.y) ** 2
                    r = math.sqrt(min_r2 if d2 < min_r2 else d2)
                    ep += (self.k_coulomb * bi.charge * bj.charge) / r

        for c in self.constraints:
            if hasattr(c, "potential_energy"):
                es += c.potential_energy(self)

        mech = ek + ep + es
        return {
            "ek": ek,
            "ep": ep,
            "es": es,
            "thermal": self.thermal_loss,
            "mechanical": mech,
            "total": mech + self.thermal_loss,
        }

    def compute_momentum(self) -> dict[str, float]:
        px = 0.0
        py = 0.0
        lz = 0.0
        for b in self.bodies:
            if b.type != "dynamic":
                continue
            bpx = b.mass * b.vx
            bpy = b.mass * b.vy
            px += bpx
            py += bpy
            lz += b.x * bpy - b.y * bpx + b.inertia * b.omega
        return {"px": px, "py": py, "pMag": math.hypot(px, py), "lz": lz}

    def compute_center_of_mass(self) -> dict[str, float]:
        mx = my = mvx = mvy = m_tot = 0.0
        for b in self.bodies:
            if b.type != "dynamic":
                continue
            mx += b.mass * b.x
            my += b.mass * b.y
            mvx += b.mass * b.vx
            mvy += b.mass * b.vy
            m_tot += b.mass
        if m_tot <= 0.0:
            return {"x": 0.0, "y": 0.0, "vx": 0.0, "vy": 0.0, "mass": 0.0}
        return {
            "x": mx / m_tot,
            "y": my / m_tot,
            "vx": mvx / m_tot,
            "vy": mvy / m_tot,
            "mass": m_tot,
        }

    def compute_thermal_stats(self) -> dict[str, float]:
        count = 0
        sum_ek = 0.0
        sum_v2 = 0.0
        for b in self.bodies:
            if b.type != "dynamic" or b.shape != "particle":
                continue
            count += 1
            v2 = b.vx * b.vx + b.vy * b.vy
            sum_v2 += v2
            sum_ek += 0.5 * b.mass * v2
        if count == 0:
            return {"count": 0, "meanEk": 0.0, "rmsSpeed": 0.0}
        return {
            "count": count,
            "meanEk": sum_ek / count,
            "rmsSpeed": math.sqrt(sum_v2 / count),
        }

    def record_history_frame(self) -> None:
        frame = {
            "time": self.time,
            "thermalLoss": self.thermal_loss,
            "energies": self.compute_energies(),
            "momentum": self.compute_momentum(),
            "bodies": [
                (
                    b.id,
                    b.x,
                    b.y,
                    b.angle,
                    b.vx,
                    b.vy,
                    b.omega,
                    b.ax,
                    b.ay,
                    b.contact_normal_mag,
                    b.contact_friction_mag,
                    b.cap_u,
                )
                for b in self.bodies
            ],
            "contacts": [dict(c) for c in self.live_contacts],
        }
        self.history.append(frame)
        if len(self.history) > self.max_history_frames:
            del self.history[: len(self.history) - self.max_history_frames]

    def scrub_to_history_index(self, idx: int) -> None:
        if idx < 0 or idx >= len(self.history):
            return
        frame = self.history[idx]
        self.time = frame["time"]
        self.thermal_loss = frame["thermalLoss"]
        self.live_contacts = [dict(c) for c in frame["contacts"]]
        for snap in frame["bodies"]:
            b = self.get_body_by_id(snap[0])
            if b is None:
                continue
            b.x = snap[1]
            b.y = snap[2]
            b.angle = snap[3]
            b.vx = snap[4]
            b.vy = snap[5]
            b.omega = snap[6]
            b.ax = snap[7]
            b.ay = snap[8]
            b.contact_normal_mag = snap[9]
            b.contact_friction_mag = snap[10]
            b.cap_u = snap[11]
            b.update_world_transform()

    def serialize_scene(self) -> dict[str, Any]:
        return {
            "app": "Physics Origin",
            "version": 2,
            "gravity": {"x": self.gravity_x, "y": self.gravity_y},
            "linearDrag": self.linear_drag,
            "frameOmega": self.frame_omega,
            "nBodyGravity": self.n_body_gravity,
            "G": self.G,
            "coulombEnabled": self.coulomb_enabled,
            "kCoulomb": self.k_coulomb,
            "electricField": {"x": self.electric_x, "y": self.electric_y},
            "magneticBz": self.magnetic_bz,
            "buoyancyEnabled": self.buoyancy_enabled,
            "fluidLevelY": self.fluid_level_y,
            "fluidDensity": self.fluid_density,
            "fluidDrag": self.fluid_drag,
            "ljEnabled": self.lj_enabled,
            "ljEpsilon": self.lj_epsilon,
            "ljSigma": self.lj_sigma,
            "substeps": self.substeps,
            "bodies": [b.serialize() for b in self.bodies],
            "constraints": [c.serialize() for c in self.constraints],
            "fields": [f.serialize() for f in self.fields],
            "raySources": [r.serialize() for r in self.ray_sources],
        }

    def load_scene_data(self, data: dict[str, Any], capture_as_authored: bool = True) -> None:
        self.clear()
        grav = data.get("gravity")
        if isinstance(grav, dict):
            self.gravity_x = float(grav.get("x", 0.0))
            self.gravity_y = float(grav.get("y", -9.81))
        self.linear_drag = float(data.get("linearDrag", 0.0))
        self.frame_omega = float(data.get("frameOmega", 0.0))
        self.n_body_gravity = bool(data.get("nBodyGravity", False))
        self.G = float(data.get("G", 8.0))
        self.coulomb_enabled = bool(data.get("coulombEnabled", False))
        self.k_coulomb = float(data.get("kCoulomb", 20.0))
        ef = data.get("electricField")
        if isinstance(ef, dict):
            self.electric_x = float(ef.get("x", 0.0))
            self.electric_y = float(ef.get("y", 0.0))
        self.magnetic_bz = float(data.get("magneticBz", 0.0))
        self.buoyancy_enabled = bool(data.get("buoyancyEnabled", False))
        self.fluid_level_y = float(data.get("fluidLevelY", 1.5))
        self.fluid_density = float(data.get("fluidDensity", 12.0))
        self.fluid_drag = float(data.get("fluidDrag", 0.0))
        self.lj_enabled = bool(data.get("ljEnabled", False))
        self.lj_epsilon = float(data.get("ljEpsilon", 1.6))
        self.lj_sigma = float(data.get("ljSigma", 0.44))
        self.substeps = int(data.get("substeps", 60))

        for b_data in data.get("bodies") or []:
            self.add_body(RigidBody(b_data))
        for c_data in data.get("constraints") or []:
            c = create_constraint_from_data(c_data)
            if c is not None:
                self.add_constraint(c)
        for f_data in data.get("fields") or []:
            self.add_field(FieldZone(f_data))
        for r_data in data.get("raySources") or []:
            self.add_ray_source(RaySource(r_data))

        self.recompute_datum()
        if capture_as_authored:
            self.capture_authored_state()
