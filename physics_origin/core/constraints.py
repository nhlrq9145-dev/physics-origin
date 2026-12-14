"""Seven Holonomic & Force Kinematic Joints (SHAKE + RATTLE)."""

from __future__ import annotations

import math
from typing import Any

from .vec2 import Pt, clamp, normalize, rotate

_next_constraint_id = 1


def _alloc_constraint_id(requested: int | None = None) -> int:
    global _next_constraint_id
    if requested is not None and requested > 0:
        if requested >= _next_constraint_id:
            _next_constraint_id = requested + 1
        return int(requested)
    val = _next_constraint_id
    _next_constraint_id += 1
    return val


def _parse_pt(val: Any, default: Pt = (0.0, 0.0)) -> Pt:
    if val is None:
        return default
    if isinstance(val, dict):
        return (float(val.get("x", default[0])), float(val.get("y", default[1])))
    return (float(val[0]), float(val[1]))


def _resolve_world(world: Any, body_id: int | None, lx: float, ly: float) -> Pt:
    if not body_id:
        return (lx, ly)
    b = world.get_body_by_id(body_id)
    return b.local_to_world(lx, ly) if b is not None else (lx, ly)


def _wrap_angle_diff(a: float) -> float:
    d = (a + math.pi) % math.tau - math.pi
    return d


class PinJoint:
    __slots__ = (
        "id",
        "kind",
        "name",
        "body_a_id",
        "local_ax",
        "local_ay",
        "body_b_id",
        "local_bx",
        "local_by",
        "collide_connected",
        "motor_enabled",
        "motor_speed",
        "max_motor_torque",
        "torsion_stiffness",
        "torsion_damping",
        "rest_angle",
        "reaction_force",
        "broken",
        "snap_heat",
        "frame_imp_x",
        "frame_imp_y",
        "r_a0x",
        "r_a0y",
        "r_b0x",
        "r_b0y",
        "has_shake",
        "b_a",
        "b_b",
        "r_ax",
        "r_ay",
        "r_bx",
        "r_by",
        "k11",
        "k22",
        "k12",
        "h",
        "imp_accum_x",
        "imp_accum_y",
        "_zh_name",
        "_en_name",
    )

    def __init__(self, opts: dict[str, Any] | None = None) -> None:
        opts = opts or {}

        def g(c: str, s: str, d: Any = None) -> Any:
            if c in opts and opts[c] is not None:
                return opts[c]
            if s in opts and opts[s] is not None:
                return opts[s]
            return d

        self.id = _alloc_constraint_id(opts.get("id"))
        self.kind = "pin"
        self.name = str(opts.get("name") or f"铰链_{self.id}")
        self.body_a_id: int | None = g("bodyAId", "body_a_id", None)
        la = _parse_pt(g("localA", "local_a", None))
        self.local_ax, self.local_ay = la
        self.body_b_id: int | None = g("bodyBId", "body_b_id", None)
        lb = _parse_pt(g("localB", "local_b", None))
        self.local_bx, self.local_by = lb

        self.collide_connected = bool(g("collideConnected", "collide_connected", False))
        self.motor_enabled = bool(g("motorEnabled", "motor_enabled", False))
        self.motor_speed = float(g("motorSpeed", "motor_speed", 2.5))
        self.max_motor_torque = float(g("maxMotorTorque", "max_motor_torque", 80.0))
        self.torsion_stiffness = max(0.0, float(g("torsionStiffness", "torsion_stiffness", 0.0)))
        self.torsion_damping = max(0.0, float(g("torsionDamping", "torsion_damping", 0.0)))
        ra_val = g("restAngle", "rest_angle", None)
        self.rest_angle: float | None = None if ra_val is None else float(ra_val)

        self.reaction_force = 0.0
        self.broken = False
        self.snap_heat = 0.0
        self.frame_imp_x = 0.0
        self.frame_imp_y = 0.0
        self.r_a0x = self.r_a0y = self.r_b0x = self.r_b0y = 0.0
        self.has_shake = False
        self.b_a = None
        self.b_b = None
        self.r_ax = self.r_ay = self.r_bx = self.r_by = 0.0
        self.k11 = self.k22 = self.k12 = 0.0
        self.h = 1.0 / 3600.0
        self.imp_accum_x = self.imp_accum_y = 0.0
        self._zh_name: str | None = None
        self._en_name: str | None = None

    def get_world_anchors(self, world: Any) -> dict[str, Pt]:
        return {
            "pA": _resolve_world(world, self.body_a_id, self.local_ax, self.local_ay),
            "pB": _resolve_world(world, self.body_b_id, self.local_bx, self.local_by),
        }

    def ensure_rest_angle(self, world: Any) -> None:
        if self.rest_angle is not None:
            return
        a = world.get_body_by_id(self.body_a_id) if self.body_a_id else None
        b = world.get_body_by_id(self.body_b_id) if self.body_b_id else None
        self.rest_angle = (b.angle if b else 0.0) - (a.angle if a else 0.0)

    def apply_force(self, world: Any, dt_kick: float) -> float:
        if self.torsion_stiffness <= 0.0 and self.torsion_damping <= 0.0:
            return 0.0
        self.ensure_rest_angle(world)
        a = world.get_body_by_id(self.body_a_id) if self.body_a_id else None
        b = world.get_body_by_id(self.body_b_id) if self.body_b_id else None
        if a is None and b is None:
            return 0.0
        rel_ang = _wrap_angle_diff((b.angle if b else 0.0) - (a.angle if a else 0.0) - (self.rest_angle or 0.0))
        rel_w = (b.omega if b else 0.0) - (a.omega if a else 0.0)
        tau = -self.torsion_stiffness * rel_ang - self.torsion_damping * rel_w
        if a is not None and a.inv_inertia > 0.0:
            a.omega -= a.inv_inertia * tau * dt_kick
        if b is not None and b.inv_inertia > 0.0:
            b.omega += b.inv_inertia * tau * dt_kick
        return max(0.0, self.torsion_damping * rel_w * rel_w * dt_kick)

    def potential_energy(self, world: Any) -> float:
        if self.torsion_stiffness <= 0.0:
            return 0.0
        self.ensure_rest_angle(world)
        a = world.get_body_by_id(self.body_a_id) if self.body_a_id else None
        b = world.get_body_by_id(self.body_b_id) if self.body_b_id else None
        rel_ang = _wrap_angle_diff((b.angle if b else 0.0) - (a.angle if a else 0.0) - (self.rest_angle or 0.0))
        return 0.5 * self.torsion_stiffness * rel_ang * rel_ang

    def capture_shake_basis(self, world: Any) -> None:
        self.ensure_rest_angle(world)
        a = world.get_body_by_id(self.body_a_id) if self.body_a_id else None
        b = world.get_body_by_id(self.body_b_id) if self.body_b_id else None
        if a is not None:
            pax, pay = a.local_to_world(self.local_ax, self.local_ay)
            self.r_a0x = pax - a.x
            self.r_a0y = pay - a.y
        else:
            self.r_a0x = self.r_a0y = 0.0
        if b is not None:
            pbx, pby = b.local_to_world(self.local_bx, self.local_by)
            self.r_b0x = pbx - b.x
            self.r_b0y = pby - b.y
        else:
            self.r_b0x = self.r_b0y = 0.0
        self.has_shake = True

    def solve_position(self, world: Any, h: float, update_vel: bool = True) -> None:
        a = world.get_body_by_id(self.body_a_id) if self.body_a_id else None
        b = world.get_body_by_id(self.body_b_id) if self.body_b_id else None
        if a is None and b is None:
            return

        pax, pay = a.local_to_world(self.local_ax, self.local_ay) if a else (self.local_ax, self.local_ay)
        pbx, pby = b.local_to_world(self.local_bx, self.local_by) if b else (self.local_bx, self.local_by)
        cx = pbx - pax
        cy = pby - pay
        if cx * cx + cy * cy < 1e-18:
            return

        r_acx = pax - a.x if a else 0.0
        r_acy = pay - a.y if a else 0.0
        r_bcx = pbx - b.x if b else 0.0
        r_bcy = pby - b.y if b else 0.0

        if self.has_shake:
            r_ax, r_ay, r_bx, r_by = self.r_a0x, self.r_a0y, self.r_b0x, self.r_b0y
        else:
            r_ax, r_ay, r_bx, r_by = r_acx, r_acy, r_bcx, r_bcy

        im_a = a.inv_mass if a else 0.0
        ii_a = a.inv_inertia if a else 0.0
        im_b = b.inv_mass if b else 0.0
        ii_b = b.inv_inertia if b else 0.0

        k11 = im_a + im_b + ii_a * r_acy * r_ay + ii_b * r_bcy * r_by
        k22 = im_a + im_b + ii_a * r_acx * r_ax + ii_b * r_bcx * r_bx
        k12 = -ii_a * r_acx * r_ay - ii_b * r_bcx * r_by
        k21 = -ii_a * r_acy * r_ax - ii_b * r_bcy * r_bx
        det = k11 * k22 - k12 * k21
        if abs(det) < 1e-14:
            return
        inv_det = 1.0 / det

        lx = -(k22 * cx - k12 * cy) * inv_det
        ly = -(-k21 * cx + k11 * cy) * inv_det
        if update_vel:
            self.frame_imp_x += lx / h
            self.frame_imp_y += ly / h

        if a is not None and (im_a + ii_a) > 0.0:
            dx = -im_a * lx
            dy = -im_a * ly
            da = -ii_a * (r_ax * ly - r_ay * lx)
            a.x += dx
            a.y += dy
            a.angle += da
            if update_vel:
                a.vx += dx / h
                a.vy += dy / h
                a.omega += da / h
            a.update_world_transform()
        if b is not None and (im_b + ii_b) > 0.0:
            dx = im_b * lx
            dy = im_b * ly
            da = ii_b * (r_bx * ly - r_by * lx)
            b.x += dx
            b.y += dy
            b.angle += da
            if update_vel:
                b.vx += dx / h
                b.vy += dy / h
                b.omega += da / h
            b.update_world_transform()

    def pre_step(self, world: Any, h: float) -> None:
        a = world.get_body_by_id(self.body_a_id) if self.body_a_id else None
        b = world.get_body_by_id(self.body_b_id) if self.body_b_id else None
        self.b_a = a
        self.b_b = b
        self.h = h
        self.imp_accum_x = 0.0
        self.imp_accum_y = 0.0
        if a is None and b is None:
            return

        if a is not None:
            pax, pay = a.local_to_world(self.local_ax, self.local_ay)
            self.r_ax = pax - a.x
            self.r_ay = pay - a.y
        else:
            self.r_ax = self.r_ay = 0.0
        if b is not None:
            pbx, pby = b.local_to_world(self.local_bx, self.local_by)
            self.r_bx = pbx - b.x
            self.r_by = pby - b.y
        else:
            self.r_bx = self.r_by = 0.0

        im_a = a.inv_mass if a else 0.0
        ii_a = a.inv_inertia if a else 0.0
        im_b = b.inv_mass if b else 0.0
        ii_b = b.inv_inertia if b else 0.0

        self.k11 = im_a + im_b + ii_a * self.r_ay * self.r_ay + ii_b * self.r_by * self.r_by
        self.k22 = im_a + im_b + ii_a * self.r_ax * self.r_ax + ii_b * self.r_bx * self.r_bx
        self.k12 = -ii_a * self.r_ax * self.r_ay - ii_b * self.r_bx * self.r_by

    def solve_velocity(self) -> None:
        a = self.b_a
        b = self.b_b
        if a is None and b is None:
            return

        if self.motor_enabled:
            ii_a = a.inv_inertia if a else 0.0
            ii_b = b.inv_inertia if b else 0.0
            inv_i = ii_a + ii_b
            if inv_i > 1e-12:
                w_a = a.omega if a else 0.0
                w_b = b.omega if b else 0.0
                dw = w_b - w_a - self.motor_speed
                max_imp = self.max_motor_torque * self.h
                m_imp = clamp(-dw / inv_i, -max_imp, max_imp)
                if a is not None:
                    a.omega -= ii_a * m_imp
                if b is not None:
                    b.omega += ii_b * m_imp

        vx_a = a.vx - a.omega * self.r_ay if a else 0.0
        vy_a = a.vy + a.omega * self.r_ax if a else 0.0
        vx_b = b.vx - b.omega * self.r_by if b else 0.0
        vy_b = b.vy + b.omega * self.r_bx if b else 0.0

        rhs_x = -(vx_b - vx_a)
        rhs_y = -(vy_b - vy_a)
        det = self.k11 * self.k22 - self.k12 * self.k12
        if abs(det) < 1e-14:
            return
        inv_det = 1.0 / det

        jx = (self.k22 * rhs_x - self.k12 * rhs_y) * inv_det
        jy = (-self.k12 * rhs_x + self.k11 * rhs_y) * inv_det

        self.imp_accum_x += jx
        self.imp_accum_y += jy
        self.frame_imp_x += jx
        self.frame_imp_y += jy
        self.reaction_force = math.hypot(self.imp_accum_x, self.imp_accum_y) / self.h

        if a is not None:
            a.vx -= a.inv_mass * jx
            a.vy -= a.inv_mass * jy
            a.omega -= a.inv_inertia * (self.r_ax * jy - self.r_ay * jx)
        if b is not None:
            b.vx += b.inv_mass * jx
            b.vy += b.inv_mass * jy
            b.omega += b.inv_inertia * (self.r_bx * jy - self.r_by * jx)

    def serialize(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "kind": "pin",
            "name": self.name,
            "bodyAId": self.body_a_id,
            "localA": {"x": self.local_ax, "y": self.local_ay},
            "bodyBId": self.body_b_id,
            "localB": {"x": self.local_bx, "y": self.local_by},
            "collideConnected": self.collide_connected,
            "motorEnabled": self.motor_enabled,
            "motorSpeed": self.motor_speed,
            "maxMotorTorque": self.max_motor_torque,
            "torsionStiffness": self.torsion_stiffness,
            "torsionDamping": self.torsion_damping,
            "restAngle": self.rest_angle,
        }


class DistanceJoint:
    __slots__ = (
        "id",
        "kind",
        "name",
        "body_a_id",
        "local_ax",
        "local_ay",
        "body_b_id",
        "local_bx",
        "local_by",
        "length",
        "rope_only",
        "collide_connected",
        "tension_force",
        "broken",
        "snap_heat",
        "frame_imp",
        "u0x",
        "u0y",
        "r_a0x",
        "r_a0y",
        "r_b0x",
        "r_b0y",
        "has_shake",
        "was_slack",
        "b_a",
        "b_b",
        "h",
        "imp_accum",
        "r_ax",
        "r_ay",
        "r_bx",
        "r_by",
        "ux",
        "uy",
        "eff_mass",
        "slack",
        "_zh_name",
        "_en_name",
    )

    def __init__(self, opts: dict[str, Any] | None = None) -> None:
        opts = opts or {}

        def g(c: str, s: str, d: Any = None) -> Any:
            if c in opts and opts[c] is not None:
                return opts[c]
            if s in opts and opts[s] is not None:
                return opts[s]
            return d

        self.id = _alloc_constraint_id(opts.get("id"))
        self.kind = "rod"
        self.name = str(opts.get("name") or f"刚杆_{self.id}")
        self.body_a_id: int | None = g("bodyAId", "body_a_id", None)
        self.local_ax, self.local_ay = _parse_pt(g("localA", "local_a", None))
        self.body_b_id: int | None = g("bodyBId", "body_b_id", None)
        self.local_bx, self.local_by = _parse_pt(g("localB", "local_b", None))

        self.length = max(0.05, float(opts.get("length", 2.0)))
        self.rope_only = bool(g("ropeOnly", "rope_only", False))
        self.collide_connected = bool(g("collideConnected", "collide_connected", True))
        self.tension_force = 0.0
        self.broken = False
        self.snap_heat = 0.0
        self.frame_imp = 0.0
        self.u0x = 1.0
        self.u0y = 0.0
        self.r_a0x = self.r_a0y = self.r_b0x = self.r_b0y = 0.0
        self.has_shake = False
        self.was_slack = False
        self.b_a = None
        self.b_b = None
        self.h = 1.0 / 3600.0
        self.imp_accum = 0.0
        self.r_ax = self.r_ay = self.r_bx = self.r_by = 0.0
        self.ux = 1.0
        self.uy = 0.0
        self.eff_mass = 0.0
        self.slack = False
        self._zh_name: str | None = None
        self._en_name: str | None = None

    def get_world_anchors(self, world: Any) -> dict[str, Pt]:
        return {
            "pA": _resolve_world(world, self.body_a_id, self.local_ax, self.local_ay),
            "pB": _resolve_world(world, self.body_b_id, self.local_bx, self.local_by),
        }

    def capture_shake_basis(self, world: Any) -> None:
        a = world.get_body_by_id(self.body_a_id) if self.body_a_id else None
        b = world.get_body_by_id(self.body_b_id) if self.body_b_id else None
        pax, pay = a.local_to_world(self.local_ax, self.local_ay) if a else (self.local_ax, self.local_ay)
        pbx, pby = b.local_to_world(self.local_bx, self.local_by) if b else (self.local_bx, self.local_by)
        dx = pbx - pax
        dy = pby - pay
        dist = math.hypot(dx, dy)
        if dist > 1e-7:
            self.u0x, self.u0y = dx / dist, dy / dist
        else:
            self.u0x, self.u0y = 1.0, 0.0
        self.r_a0x = pax - a.x if a else 0.0
        self.r_a0y = pay - a.y if a else 0.0
        self.r_b0x = pbx - b.x if b else 0.0
        self.r_b0y = pby - b.y if b else 0.0
        self.was_slack = self.rope_only and dist < self.length - 1e-4
        self.snap_heat = 0.0
        self.has_shake = True

    def solve_position(self, world: Any, h: float, update_vel: bool = True) -> None:
        a = world.get_body_by_id(self.body_a_id) if self.body_a_id else None
        b = world.get_body_by_id(self.body_b_id) if self.body_b_id else None
        if a is None and b is None:
            return
        pax, pay = a.local_to_world(self.local_ax, self.local_ay) if a else (self.local_ax, self.local_ay)
        pbx, pby = b.local_to_world(self.local_bx, self.local_by) if b else (self.local_bx, self.local_by)
        dx = pbx - pax
        dy = pby - pay
        dist = math.hypot(dx, dy)
        if dist < 1e-7:
            return
        C = dist - self.length
        if self.rope_only and C <= 0.0:
            return
        if abs(C) < 1e-11:
            return

        ucx, ucy = dx / dist, dy / dist
        if self.has_shake:
            ux, uy = self.u0x, self.u0y
            r_ax, r_ay, r_bx, r_by = self.r_a0x, self.r_a0y, self.r_b0x, self.r_b0y
        else:
            ux, uy = ucx, ucy
            r_ax = pax - a.x if a else 0.0
            r_ay = pay - a.y if a else 0.0
            r_bx = pbx - b.x if b else 0.0
            r_by = pby - b.y if b else 0.0

        r_acx = pax - a.x if a else 0.0
        r_acy = pay - a.y if a else 0.0
        r_bcx = pbx - b.x if b else 0.0
        r_bcy = pby - b.y if b else 0.0
        im_a = a.inv_mass if a else 0.0
        ii_a = a.inv_inertia if a else 0.0
        im_b = b.inv_mass if b else 0.0
        ii_b = b.inv_inertia if b else 0.0

        cr_a = r_ax * uy - r_ay * ux
        cr_b = r_bx * uy - r_by * ux
        cr_ac = r_acx * ucy - r_acy * ucx
        cr_bc = r_bcx * ucy - r_bcy * ucx
        dot_u = ucx * ux + ucy * uy
        inv_mass = (im_a + im_b) * dot_u + ii_a * cr_ac * cr_a + ii_b * cr_bc * cr_b
        if abs(inv_mass) < 1e-12:
            return

        lam = -C / inv_mass
        px = lam * ux
        py = lam * uy
        do_vel = update_vel and not self.was_slack
        if do_vel:
            self.frame_imp -= lam / h

        if a is not None and (im_a + ii_a) > 0.0:
            qx = -im_a * px
            qy = -im_a * py
            qa = -ii_a * (r_ax * py - r_ay * px)
            a.x += qx
            a.y += qy
            a.angle += qa
            if do_vel:
                a.vx += qx / h
                a.vy += qy / h
                a.omega += qa / h
            a.update_world_transform()
        if b is not None and (im_b + ii_b) > 0.0:
            qx = im_b * px
            qy = im_b * py
            qa = ii_b * (r_bx * py - r_by * px)
            b.x += qx
            b.y += qy
            b.angle += qa
            if do_vel:
                b.vx += qx / h
                b.vy += qy / h
                b.omega += qa / h
            b.update_world_transform()

    def pre_step(self, world: Any, h: float) -> None:
        a = world.get_body_by_id(self.body_a_id) if self.body_a_id else None
        b = world.get_body_by_id(self.body_b_id) if self.body_b_id else None
        self.b_a = a
        self.b_b = b
        self.h = h
        self.imp_accum = 0.0

        pax, pay = a.local_to_world(self.local_ax, self.local_ay) if a else (self.local_ax, self.local_ay)
        pbx, pby = b.local_to_world(self.local_bx, self.local_by) if b else (self.local_bx, self.local_by)
        self.r_ax = pax - a.x if a else 0.0
        self.r_ay = pay - a.y if a else 0.0
        self.r_bx = pbx - b.x if b else 0.0
        self.r_by = pby - b.y if b else 0.0

        dx = pbx - pax
        dy = pby - pay
        dist = math.hypot(dx, dy)
        if dist > 1e-6:
            self.ux, self.uy = dx / dist, dy / dist
        else:
            self.ux, self.uy = 1.0, 0.0

        im_a = a.inv_mass if a else 0.0
        ii_a = a.inv_inertia if a else 0.0
        im_b = b.inv_mass if b else 0.0
        ii_b = b.inv_inertia if b else 0.0
        cr_a = self.r_ax * self.uy - self.r_ay * self.ux
        cr_b = self.r_bx * self.uy - self.r_by * self.ux
        inv_mass = im_a + im_b + ii_a * cr_a * cr_a + ii_b * cr_b * cr_b
        self.eff_mass = 1.0 / inv_mass if inv_mass > 1e-12 else 0.0
        self.slack = self.rope_only and (dist - self.length) < -1e-5
        if self.slack:
            self.tension_force = 0.0

    def solve_velocity(self) -> None:
        if self.slack or self.eff_mass == 0.0:
            return
        a = self.b_a
        b = self.b_b
        vx_a = a.vx - a.omega * self.r_ay if a else 0.0
        vy_a = a.vy + a.omega * self.r_ax if a else 0.0
        vx_b = b.vx - b.omega * self.r_by if b else 0.0
        vy_b = b.vy + b.omega * self.r_bx if b else 0.0

        v_rel = (vx_b - vx_a) * self.ux + (vy_b - vy_a) * self.uy
        lam = -v_rel * self.eff_mass
        if self.rope_only:
            nxt = min(0.0, self.imp_accum + lam)
            lam = nxt - self.imp_accum
            self.imp_accum = nxt
        else:
            self.imp_accum += lam

        self.tension_force = -self.imp_accum / self.h
        self.frame_imp -= lam

        px = lam * self.ux
        py = lam * self.uy
        track_snap = self.was_slack and lam != 0.0
        ke0 = (a.kinetic_energy() if a else 0.0) + (b.kinetic_energy() if b else 0.0) if track_snap else 0.0

        if a is not None:
            a.vx -= a.inv_mass * px
            a.vy -= a.inv_mass * py
            a.omega -= a.inv_inertia * (self.r_ax * py - self.r_ay * px)
        if b is not None:
            b.vx += b.inv_mass * px
            b.vy += b.inv_mass * py
            b.omega += b.inv_inertia * (self.r_bx * py - self.r_by * px)

        if track_snap:
            ke1 = (a.kinetic_energy() if a else 0.0) + (b.kinetic_energy() if b else 0.0)
            if ke0 > ke1:
                self.snap_heat += ke0 - ke1

    def serialize(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "kind": "rod",
            "name": self.name,
            "bodyAId": self.body_a_id,
            "localA": {"x": self.local_ax, "y": self.local_ay},
            "bodyBId": self.body_b_id,
            "localB": {"x": self.local_bx, "y": self.local_by},
            "length": self.length,
            "ropeOnly": self.rope_only,
            "collideConnected": self.collide_connected,
        }


class SpringJoint:
    __slots__ = (
        "id",
        "kind",
        "name",
        "body_a_id",
        "local_ax",
        "local_ay",
        "body_b_id",
        "local_bx",
        "local_by",
        "rest_length",
        "stiffness",
        "damping",
        "collide_connected",
        "current_length",
        "spring_force",
        "broken",
        "snap_heat",
        "_zh_name",
        "_en_name",
    )

    def __init__(self, opts: dict[str, Any] | None = None) -> None:
        opts = opts or {}

        def g(c: str, s: str, d: Any = None) -> Any:
            if c in opts and opts[c] is not None:
                return opts[c]
            if s in opts and opts[s] is not None:
                return opts[s]
            return d

        self.id = _alloc_constraint_id(opts.get("id"))
        self.kind = "spring"
        self.name = str(opts.get("name") or f"弹簧_{self.id}")
        self.body_a_id: int | None = g("bodyAId", "body_a_id", None)
        self.local_ax, self.local_ay = _parse_pt(g("localA", "local_a", None))
        self.body_b_id: int | None = g("bodyBId", "body_b_id", None)
        self.local_bx, self.local_by = _parse_pt(g("localB", "local_b", None))

        self.rest_length = max(0.05, float(g("restLength", "rest_length", 2.0)))
        self.stiffness = max(0.1, float(opts.get("stiffness", 60.0)))
        self.damping = max(0.0, float(opts.get("damping", 0.0)))
        self.collide_connected = bool(g("collideConnected", "collide_connected", True))
        self.current_length = self.rest_length
        self.spring_force = 0.0
        self.broken = False
        self.snap_heat = 0.0
        self._zh_name: str | None = None
        self._en_name: str | None = None

    def get_world_anchors(self, world: Any) -> dict[str, Pt]:
        return {
            "pA": _resolve_world(world, self.body_a_id, self.local_ax, self.local_ay),
            "pB": _resolve_world(world, self.body_b_id, self.local_bx, self.local_by),
        }

    def apply_force(self, world: Any, h: float) -> float:
        a = world.get_body_by_id(self.body_a_id) if self.body_a_id else None
        b = world.get_body_by_id(self.body_b_id) if self.body_b_id else None
        if a is None and b is None:
            return 0.0
        pax, pay = a.local_to_world(self.local_ax, self.local_ay) if a else (self.local_ax, self.local_ay)
        pbx, pby = b.local_to_world(self.local_bx, self.local_by) if b else (self.local_bx, self.local_by)

        dx = pbx - pax
        dy = pby - pay
        dist = math.hypot(dx, dy)
        self.current_length = dist
        if dist < 1e-6:
            return 0.0
        ux = dx / dist
        uy = dy / dist

        r_ax = pax - a.x if a else 0.0
        r_ay = pay - a.y if a else 0.0
        r_bx = pbx - b.x if b else 0.0
        r_by = pby - b.y if b else 0.0

        vx_a = a.vx - a.omega * r_ay if a else 0.0
        vy_a = a.vy + a.omega * r_ax if a else 0.0
        vx_b = b.vx - b.omega * r_by if b else 0.0
        vy_b = b.vy + b.omega * r_bx if b else 0.0

        v_rel = (vx_b - vx_a) * ux + (vy_b - vy_a) * uy
        f_total = self.stiffness * (dist - self.rest_length) + self.damping * v_rel
        self.spring_force = f_total
        fx = f_total * ux
        fy = f_total * uy

        if a is not None and a.inv_mass > 0.0:
            a.vx += a.inv_mass * fx * h
            a.vy += a.inv_mass * fy * h
            a.omega += a.inv_inertia * (r_ax * fy - r_ay * fx) * h
        if b is not None and b.inv_mass > 0.0:
            b.vx -= b.inv_mass * fx * h
            b.vy -= b.inv_mass * fy * h
            b.omega -= b.inv_inertia * (r_bx * fy - r_by * fx) * h

        return max(0.0, self.damping * v_rel * v_rel * h)

    def potential_energy(self, world: Any) -> float:
        anc = self.get_world_anchors(world)
        d = math.hypot(anc["pB"][0] - anc["pA"][0], anc["pB"][1] - anc["pA"][1])
        stretch = d - self.rest_length
        return 0.5 * self.stiffness * stretch * stretch

    def serialize(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "kind": "spring",
            "name": self.name,
            "bodyAId": self.body_a_id,
            "localA": {"x": self.local_ax, "y": self.local_ay},
            "bodyBId": self.body_b_id,
            "localB": {"x": self.local_bx, "y": self.local_by},
            "restLength": self.rest_length,
            "stiffness": self.stiffness,
            "damping": self.damping,
            "collideConnected": self.collide_connected,
        }


class PulleyJoint:
    __slots__ = (
        "id",
        "kind",
        "name",
        "body_a_id",
        "local_ax",
        "local_ay",
        "pulley_ax",
        "pulley_ay",
        "body_b_id",
        "local_bx",
        "local_by",
        "pulley_bx",
        "pulley_by",
        "ratio",
        "total_length",
        "collide_connected",
        "tension",
        "broken",
        "snap_heat",
        "frame_imp",
        "b_a",
        "b_b",
        "h",
        "imp_accum",
        "r_ax",
        "r_ay",
        "r_bx",
        "r_by",
        "u_ax",
        "u_ay",
        "u_bx",
        "u_by",
        "eff_mass",
        "_zh_name",
        "_en_name",
    )

    def __init__(self, opts: dict[str, Any] | None = None) -> None:
        opts = opts or {}

        def g(c: str, s: str, d: Any = None) -> Any:
            if c in opts and opts[c] is not None:
                return opts[c]
            if s in opts and opts[s] is not None:
                return opts[s]
            return d

        self.id = _alloc_constraint_id(opts.get("id"))
        self.kind = "pulley"
        self.name = str(opts.get("name") or f"滑轮组_{self.id}")
        self.body_a_id: int | None = g("bodyAId", "body_a_id", None)
        self.local_ax, self.local_ay = _parse_pt(g("localA", "local_a", None))
        self.pulley_ax, self.pulley_ay = _parse_pt(g("pulleyA", "pulley_a", None), (-1.0, 4.0))
        self.body_b_id: int | None = g("bodyBId", "body_b_id", None)
        self.local_bx, self.local_by = _parse_pt(g("localB", "local_b", None))
        self.pulley_bx, self.pulley_by = _parse_pt(g("pulleyB", "pulley_b", None), (1.0, 4.0))

        self.ratio = max(0.1, float(opts.get("ratio", 1.0)))
        self.total_length = max(0.2, float(g("totalLength", "total_length", 6.0)))
        self.collide_connected = bool(g("collideConnected", "collide_connected", True))
        self.tension = 0.0
        self.broken = False
        self.snap_heat = 0.0
        self.frame_imp = 0.0
        self.b_a = self.b_b = None
        self.h = 1.0 / 3600.0
        self.imp_accum = 0.0
        self.r_ax = self.r_ay = self.r_bx = self.r_by = 0.0
        self.u_ax = self.u_bx = 0.0
        self.u_ay = self.u_by = -1.0
        self.eff_mass = 0.0
        self._zh_name: str | None = None
        self._en_name: str | None = None

    def get_world_anchors(self, world: Any) -> dict[str, Pt]:
        return {
            "pA": _resolve_world(world, self.body_a_id, self.local_ax, self.local_ay),
            "pB": _resolve_world(world, self.body_b_id, self.local_bx, self.local_by),
            "sA": (self.pulley_ax, self.pulley_ay),
            "sB": (self.pulley_bx, self.pulley_by),
        }

    def solve_position(self, world: Any, h: float, update_vel: bool = True) -> None:
        a = world.get_body_by_id(self.body_a_id)
        b = world.get_body_by_id(self.body_b_id)
        if a is None or b is None:
            return
        pax, pay = a.local_to_world(self.local_ax, self.local_ay)
        pbx, pby = b.local_to_world(self.local_bx, self.local_by)
        dax, day = pax - self.pulley_ax, pay - self.pulley_ay
        len_a = math.hypot(dax, day)
        dbx, dby = pbx - self.pulley_bx, pby - self.pulley_by
        len_b = math.hypot(dbx, dby)
        C = len_a + self.ratio * len_b - self.total_length
        if C <= 1e-8:
            return
        uax, uay = (dax / len_a, day / len_a) if len_a > 1e-5 else (0.0, -1.0)
        ubx, uby = (dbx / len_b, dby / len_b) if len_b > 1e-5 else (0.0, -1.0)
        rax, ray = pax - a.x, pay - a.y
        rbx, rby = pbx - b.x, pby - b.y
        cr_a = rax * uay - ray * uax
        cr_b = rbx * uby - rby * ubx
        inv_mass = (
            a.inv_mass
            + a.inv_inertia * cr_a * cr_a
            + self.ratio * self.ratio * (b.inv_mass + b.inv_inertia * cr_b * cr_b)
        )
        if inv_mass < 1e-12:
            return
        lam = C / inv_mass
        if update_vel:
            self.frame_imp += lam / h

        q_ax = -a.inv_mass * lam * uax
        q_ay = -a.inv_mass * lam * uay
        q_aa = -a.inv_inertia * lam * cr_a
        q_bx = -b.inv_mass * self.ratio * lam * ubx
        q_by = -b.inv_mass * self.ratio * lam * uby
        q_ba = -b.inv_inertia * self.ratio * lam * cr_b

        a.x += q_ax
        a.y += q_ay
        a.angle += q_aa
        b.x += q_bx
        b.y += q_by
        b.angle += q_ba
        if update_vel:
            a.vx += q_ax / h
            a.vy += q_ay / h
            a.omega += q_aa / h
            b.vx += q_bx / h
            b.vy += q_by / h
            b.omega += q_ba / h
        a.update_world_transform()
        b.update_world_transform()

    def pre_step(self, world: Any, h: float) -> None:
        a = world.get_body_by_id(self.body_a_id)
        b = world.get_body_by_id(self.body_b_id)
        self.b_a = a
        self.b_b = b
        self.h = h
        self.imp_accum = 0.0
        if a is None or b is None:
            return
        pax, pay = a.local_to_world(self.local_ax, self.local_ay)
        pbx, pby = b.local_to_world(self.local_bx, self.local_by)
        self.r_ax, self.r_ay = pax - a.x, pay - a.y
        self.r_bx, self.r_by = pbx - b.x, pby - b.y
        dax, day = pax - self.pulley_ax, pay - self.pulley_ay
        len_a = math.hypot(dax, day)
        self.u_ax, self.u_ay = (dax / len_a, day / len_a) if len_a > 1e-5 else (0.0, -1.0)
        dbx, dby = pbx - self.pulley_bx, pby - self.pulley_by
        len_b = math.hypot(dbx, dby)
        self.u_bx, self.u_by = (dbx / len_b, dby / len_b) if len_b > 1e-5 else (0.0, -1.0)
        cr_a = self.r_ax * self.u_ay - self.r_ay * self.u_ax
        cr_b = self.r_bx * self.u_by - self.r_by * self.u_bx
        m_a = a.inv_mass + a.inv_inertia * cr_a * cr_a
        m_b = b.inv_mass + b.inv_inertia * cr_b * cr_b
        inv_mass = m_a + self.ratio * self.ratio * m_b
        self.eff_mass = 1.0 / inv_mass if inv_mass > 1e-12 else 0.0

    def solve_velocity(self) -> None:
        a = self.b_a
        b = self.b_b
        if a is None or b is None or self.eff_mass == 0.0:
            return
        vx_a = a.vx - a.omega * self.r_ay
        vy_a = a.vy + a.omega * self.r_ax
        vx_b = b.vx - b.omega * self.r_by
        vy_b = b.vy + b.omega * self.r_bx
        c_dot = vx_a * self.u_ax + vy_a * self.u_ay + self.ratio * (vx_b * self.u_bx + vy_b * self.u_by)
        lam = c_dot * self.eff_mass
        new_acc = max(0.0, self.imp_accum + lam)
        lam = new_acc - self.imp_accum
        self.imp_accum = new_acc
        self.tension = self.imp_accum / self.h
        self.frame_imp += lam

        p_ax = -lam * self.u_ax
        p_ay = -lam * self.u_ay
        p_bx = -self.ratio * lam * self.u_bx
        p_by = -self.ratio * lam * self.u_by

        a.vx += a.inv_mass * p_ax
        a.vy += a.inv_mass * p_ay
        a.omega += a.inv_inertia * (self.r_ax * p_ay - self.r_ay * p_ax)
        b.vx += b.inv_mass * p_bx
        b.vy += b.inv_mass * p_by
        b.omega += b.inv_inertia * (self.r_bx * p_by - self.r_by * p_bx)

    def serialize(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "kind": "pulley",
            "name": self.name,
            "bodyAId": self.body_a_id,
            "localA": {"x": self.local_ax, "y": self.local_ay},
            "pulleyA": {"x": self.pulley_ax, "y": self.pulley_ay},
            "bodyBId": self.body_b_id,
            "localB": {"x": self.local_bx, "y": self.local_by},
            "pulleyB": {"x": self.pulley_bx, "y": self.pulley_by},
            "ratio": self.ratio,
            "totalLength": self.total_length,
            "collideConnected": self.collide_connected,
        }


class PrismaticJoint:
    __slots__ = (
        "id",
        "kind",
        "name",
        "body_a_id",
        "local_ax",
        "local_ay",
        "local_axis_ax",
        "local_axis_ay",
        "body_b_id",
        "local_bx",
        "local_by",
        "lock_rotation",
        "ref_angle",
        "guide_length",
        "collide_connected",
        "motor_enabled",
        "motor_speed",
        "max_motor_force",
        "normal_force",
        "broken",
        "snap_heat",
        "frame_imp",
        "b_a",
        "b_b",
        "h",
        "imp_accum",
        "axis_wx",
        "axis_wy",
        "perp_x",
        "perp_y",
        "r_ax",
        "r_ay",
        "r_bx",
        "r_by",
        "s_a",
        "s_b",
        "eff_mass_perp",
        "ax_a",
        "ax_b",
        "eff_mass_axis",
        "eff_inertia",
        "_zh_name",
        "_en_name",
    )

    def __init__(self, opts: dict[str, Any] | None = None) -> None:
        opts = opts or {}

        def g(c: str, s: str, d: Any = None) -> Any:
            if c in opts and opts[c] is not None:
                return opts[c]
            if s in opts and opts[s] is not None:
                return opts[s]
            return d

        self.id = _alloc_constraint_id(opts.get("id"))
        self.kind = "prismatic"
        self.name = str(opts.get("name") or f"导轨副_{self.id}")
        self.body_a_id: int | None = g("bodyAId", "body_a_id", None)
        self.local_ax, self.local_ay = _parse_pt(g("localA", "local_a", None))
        ax, ay = _parse_pt(g("localAxisA", "local_axis_a", None), (1.0, 0.0))
        self.local_axis_ax, self.local_axis_ay = normalize(ax, ay)
        self.body_b_id: int | None = g("bodyBId", "body_b_id", None)
        self.local_bx, self.local_by = _parse_pt(g("localB", "local_b", None))

        self.lock_rotation = bool(g("lockRotation", "lock_rotation", True))
        ref_val = g("refAngle", "ref_angle", None)
        self.ref_angle: float | None = None if ref_val is None else float(ref_val)
        self.guide_length = float(g("guideLength", "guide_length", 6.0))
        self.collide_connected = bool(g("collideConnected", "collide_connected", False))
        self.motor_enabled = bool(g("motorEnabled", "motor_enabled", False))
        self.motor_speed = float(g("motorSpeed", "motor_speed", 2.0))
        self.max_motor_force = float(g("maxMotorForce", "max_motor_force", 100.0))

        self.normal_force = 0.0
        self.broken = False
        self.snap_heat = 0.0
        self.frame_imp = 0.0
        self.b_a = self.b_b = None
        self.h = 1.0 / 3600.0
        self.imp_accum = 0.0
        self.axis_wx = 1.0
        self.axis_wy = 0.0
        self.perp_x = 0.0
        self.perp_y = 1.0
        self.r_ax = self.r_ay = self.r_bx = self.r_by = 0.0
        self.s_a = self.s_b = self.eff_mass_perp = 0.0
        self.ax_a = self.ax_b = self.eff_mass_axis = self.eff_inertia = 0.0
        self._zh_name: str | None = None
        self._en_name: str | None = None

    def ensure_ref_angle(self, world: Any) -> None:
        if self.ref_angle is not None:
            return
        a = world.get_body_by_id(self.body_a_id) if self.body_a_id else None
        b = world.get_body_by_id(self.body_b_id) if self.body_b_id else None
        self.ref_angle = (b.angle if b else 0.0) - (a.angle if a else 0.0)

    def get_world_anchors(self, world: Any) -> dict[str, Pt]:
        a = world.get_body_by_id(self.body_a_id) if self.body_a_id else None
        p_a = _resolve_world(world, self.body_a_id, self.local_ax, self.local_ay)
        p_b = _resolve_world(world, self.body_b_id, self.local_bx, self.local_by)
        axis_w = rotate(self.local_axis_ax, self.local_axis_ay, a.angle) if a else (self.local_axis_ax, self.local_axis_ay)
        return {"pA": p_a, "pB": p_b, "axisW": axis_w}

    def solve_position(self, world: Any, h: float, update_vel: bool = True) -> None:
        self.ensure_ref_angle(world)
        a = world.get_body_by_id(self.body_a_id) if self.body_a_id else None
        b = world.get_body_by_id(self.body_b_id) if self.body_b_id else None
        if a is None and b is None:
            return

        if self.lock_rotation:
            ii_a = a.inv_inertia if a else 0.0
            ii_b = b.inv_inertia if b else 0.0
            inv_i = ii_a + ii_b
            if inv_i > 1e-12:
                c_ang = _wrap_angle_diff((b.angle if b else 0.0) - (a.angle if a else 0.0) - (self.ref_angle or 0.0))
                if abs(c_ang) > 1e-9:
                    imp_ang = -c_ang / inv_i
                    if a is not None:
                        a.angle -= ii_a * imp_ang
                        if update_vel:
                            a.omega -= (ii_a * imp_ang) / h
                        a.update_world_transform()
                    if b is not None:
                        b.angle += ii_b * imp_ang
                        if update_vel:
                            b.omega += (ii_b * imp_ang) / h
                        b.update_world_transform()

        pax, pay = a.local_to_world(self.local_ax, self.local_ay) if a else (self.local_ax, self.local_ay)
        pbx, pby = b.local_to_world(self.local_bx, self.local_by) if b else (self.local_bx, self.local_by)
        awx, awy = rotate(self.local_axis_ax, self.local_axis_ay, a.angle) if a else (self.local_axis_ax, self.local_axis_ay)
        perpx, perpy = -awy, awx

        dx = pbx - pax
        dy = pby - pay
        C = dx * perpx + dy * perpy
        if abs(C) < 1e-10:
            return

        rax = pax + dx - a.x if a else 0.0
        ray = pay + dy - a.y if a else 0.0
        rbx = pbx - b.x if b else 0.0
        rby = pby - b.y if b else 0.0
        im_a = a.inv_mass if a else 0.0
        ii_a = a.inv_inertia if a else 0.0
        im_b = b.inv_mass if b else 0.0
        ii_b = b.inv_inertia if b else 0.0

        s_a = rax * perpy - ray * perpx
        s_b = rbx * perpy - rby * perpx
        k = im_a + im_b + ii_a * s_a * s_a + ii_b * s_b * s_b
        if k < 1e-12:
            return
        lam = -C / k
        if update_vel:
            self.frame_imp += lam / h
        px = lam * perpx
        py = lam * perpy

        if a is not None and (im_a + ii_a) > 0.0:
            qx, qy, qa = -im_a * px, -im_a * py, -ii_a * s_a * lam
            a.x += qx
            a.y += qy
            a.angle += qa
            if update_vel:
                a.vx += qx / h
                a.vy += qy / h
                a.omega += qa / h
            a.update_world_transform()
        if b is not None and (im_b + ii_b) > 0.0:
            qx, qy, qa = im_b * px, im_b * py, ii_b * s_b * lam
            b.x += qx
            b.y += qy
            b.angle += qa
            if update_vel:
                b.vx += qx / h
                b.vy += qy / h
                b.omega += qa / h
            b.update_world_transform()

    def pre_step(self, world: Any, h: float) -> None:
        self.ensure_ref_angle(world)
        a = world.get_body_by_id(self.body_a_id) if self.body_a_id else None
        b = world.get_body_by_id(self.body_b_id) if self.body_b_id else None
        self.b_a = a
        self.b_b = b
        self.h = h
        self.imp_accum = 0.0

        pbx, pby = b.local_to_world(self.local_bx, self.local_by) if b else (self.local_bx, self.local_by)
        self.axis_wx, self.axis_wy = (
            rotate(self.local_axis_ax, self.local_axis_ay, a.angle)
            if a
            else (self.local_axis_ax, self.local_axis_ay)
        )
        self.perp_x, self.perp_y = -self.axis_wy, self.axis_wx
        self.r_ax = pbx - a.x if a else 0.0
        self.r_ay = pby - a.y if a else 0.0
        self.r_bx = pbx - b.x if b else 0.0
        self.r_by = pby - b.y if b else 0.0

        im_a = a.inv_mass if a else 0.0
        ii_a = a.inv_inertia if a else 0.0
        im_b = b.inv_mass if b else 0.0
        ii_b = b.inv_inertia if b else 0.0

        self.s_a = self.r_ax * self.perp_y - self.r_ay * self.perp_x
        self.s_b = self.r_bx * self.perp_y - self.r_by * self.perp_x
        k_perp = im_a + im_b + ii_a * self.s_a * self.s_a + ii_b * self.s_b * self.s_b
        self.eff_mass_perp = 1.0 / k_perp if k_perp > 1e-12 else 0.0

        self.ax_a = self.r_ax * self.axis_wy - self.r_ay * self.axis_wx
        self.ax_b = self.r_bx * self.axis_wy - self.r_by * self.axis_wx
        k_axis = im_a + im_b + ii_a * self.ax_a * self.ax_a + ii_b * self.ax_b * self.ax_b
        self.eff_mass_axis = 1.0 / k_axis if k_axis > 1e-12 else 0.0

        inv_i = ii_a + ii_b
        self.eff_inertia = 1.0 / inv_i if inv_i > 1e-12 else 0.0

    def solve_velocity(self) -> None:
        a = self.b_a
        b = self.b_b
        if a is None and b is None:
            return

        if self.motor_enabled and self.eff_mass_axis > 0.0:
            vx_a = a.vx - a.omega * self.r_ay if a else 0.0
            vy_a = a.vy + a.omega * self.r_ax if a else 0.0
            vx_b = b.vx - b.omega * self.r_by if b else 0.0
            vy_b = b.vy + b.omega * self.r_bx if b else 0.0
            v_axis = (vx_b - vx_a) * self.axis_wx + (vy_b - vy_a) * self.axis_wy
            max_imp = self.max_motor_force * self.h
            m_imp = clamp(-(v_axis - self.motor_speed) * self.eff_mass_axis, -max_imp, max_imp)
            mx = m_imp * self.axis_wx
            my = m_imp * self.axis_wy
            if a is not None:
                a.vx -= a.inv_mass * mx
                a.vy -= a.inv_mass * my
                a.omega -= a.inv_inertia * self.ax_a * m_imp
            if b is not None:
                b.vx += b.inv_mass * mx
                b.vy += b.inv_mass * my
                b.omega += b.inv_inertia * self.ax_b * m_imp

        if self.lock_rotation and self.eff_inertia > 0.0:
            w_a = a.omega if a else 0.0
            w_b = b.omega if b else 0.0
            j_ang = -(w_b - w_a) * self.eff_inertia
            if a is not None:
                a.omega -= a.inv_inertia * j_ang
            if b is not None:
                b.omega += b.inv_inertia * j_ang

        if self.eff_mass_perp > 0.0:
            vx_a = a.vx - a.omega * self.r_ay if a else 0.0
            vy_a = a.vy + a.omega * self.r_ax if a else 0.0
            vx_b = b.vx - b.omega * self.r_by if b else 0.0
            vy_b = b.vy + b.omega * self.r_bx if b else 0.0
            v_perp = (vx_b - vx_a) * self.perp_x + (vy_b - vy_a) * self.perp_y
            lam = -v_perp * self.eff_mass_perp
            self.imp_accum += lam
            self.normal_force = abs(self.imp_accum) / self.h
            self.frame_imp += lam
            px = lam * self.perp_x
            py = lam * self.perp_y
            if a is not None:
                a.vx -= a.inv_mass * px
                a.vy -= a.inv_mass * py
                a.omega -= a.inv_inertia * self.s_a * lam
            if b is not None:
                b.vx += b.inv_mass * px
                b.vy += b.inv_mass * py
                b.omega += b.inv_inertia * self.s_b * lam

    def serialize(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "kind": "prismatic",
            "name": self.name,
            "bodyAId": self.body_a_id,
            "localA": {"x": self.local_ax, "y": self.local_ay},
            "localAxisA": {"x": self.local_axis_ax, "y": self.local_axis_ay},
            "bodyBId": self.body_b_id,
            "localB": {"x": self.local_bx, "y": self.local_by},
            "lockRotation": self.lock_rotation,
            "refAngle": self.ref_angle,
            "guideLength": self.guide_length,
            "collideConnected": self.collide_connected,
            "motorEnabled": self.motor_enabled,
            "motorSpeed": self.motor_speed,
            "maxMotorForce": self.max_motor_force,
        }


class WeldJoint:
    __slots__ = (
        "id",
        "kind",
        "name",
        "body_a_id",
        "local_ax",
        "local_ay",
        "body_b_id",
        "local_bx",
        "local_by",
        "ref_angle",
        "break_force",
        "broken",
        "collide_connected",
        "reaction_force",
        "snap_heat",
        "_pin_helper",
        "b_a",
        "b_b",
        "eff_inertia",
        "_zh_name",
        "_en_name",
    )

    def __init__(self, opts: dict[str, Any] | None = None) -> None:
        opts = opts or {}

        def g(c: str, s: str, d: Any = None) -> Any:
            if c in opts and opts[c] is not None:
                return opts[c]
            if s in opts and opts[s] is not None:
                return opts[s]
            return d

        self.id = _alloc_constraint_id(opts.get("id"))
        self.kind = "weld"
        self.name = str(opts.get("name") or f"固接焊缝_{self.id}")
        self.body_a_id: int | None = g("bodyAId", "body_a_id", None)
        self.local_ax, self.local_ay = _parse_pt(g("localA", "local_a", None))
        self.body_b_id: int | None = g("bodyBId", "body_b_id", None)
        self.local_bx, self.local_by = _parse_pt(g("localB", "local_b", None))

        ref_val = g("refAngle", "ref_angle", None)
        self.ref_angle: float | None = None if ref_val is None else float(ref_val)
        self.break_force = float(g("breakForce", "break_force", 0.0))
        self.broken = False
        self.collide_connected = bool(g("collideConnected", "collide_connected", False))
        self.reaction_force = 0.0
        self.snap_heat = 0.0
        self._pin_helper = PinJoint(
            {
                "bodyAId": self.body_a_id,
                "localA": {"x": self.local_ax, "y": self.local_ay},
                "bodyBId": self.body_b_id,
                "localB": {"x": self.local_bx, "y": self.local_by},
            }
        )
        self.b_a = self.b_b = None
        self.eff_inertia = 0.0
        self._zh_name: str | None = None
        self._en_name: str | None = None

    def ensure_ref_angle(self, world: Any) -> None:
        if self.ref_angle is not None:
            return
        a = world.get_body_by_id(self.body_a_id) if self.body_a_id else None
        b = world.get_body_by_id(self.body_b_id) if self.body_b_id else None
        self.ref_angle = (b.angle if b else 0.0) - (a.angle if a else 0.0)

    def get_world_anchors(self, world: Any) -> dict[str, Pt]:
        return {
            "pA": _resolve_world(world, self.body_a_id, self.local_ax, self.local_ay),
            "pB": _resolve_world(world, self.body_b_id, self.local_bx, self.local_by),
        }

    def capture_shake_basis(self, world: Any) -> None:
        if self.broken:
            return
        self.ensure_ref_angle(world)
        h = self._pin_helper
        h.body_a_id = self.body_a_id
        h.body_b_id = self.body_b_id
        h.local_ax, h.local_ay = self.local_ax, self.local_ay
        h.local_bx, h.local_by = self.local_bx, self.local_by
        h.capture_shake_basis(world)

    def solve_position(self, world: Any, h: float, update_vel: bool = True) -> None:
        if self.broken:
            return
        self.ensure_ref_angle(world)
        a = world.get_body_by_id(self.body_a_id) if self.body_a_id else None
        b = world.get_body_by_id(self.body_b_id) if self.body_b_id else None
        ii_a = a.inv_inertia if a else 0.0
        ii_b = b.inv_inertia if b else 0.0
        inv_i = ii_a + ii_b
        if inv_i > 1e-12:
            c_ang = _wrap_angle_diff((b.angle if b else 0.0) - (a.angle if a else 0.0) - (self.ref_angle or 0.0))
            imp = -c_ang / inv_i
            if a is not None:
                a.angle -= ii_a * imp
                if update_vel:
                    a.omega -= (ii_a * imp) / h
                a.update_world_transform()
            if b is not None:
                b.angle += ii_b * imp
                if update_vel:
                    b.omega += (ii_b * imp) / h
                b.update_world_transform()
        self._pin_helper.solve_position(world, h, update_vel)

    def pre_step(self, world: Any, h: float) -> None:
        if self.broken:
            return
        self._pin_helper.pre_step(world, h)
        self.b_a = self._pin_helper.b_a
        self.b_b = self._pin_helper.b_b
        ii_a = self.b_a.inv_inertia if self.b_a else 0.0
        ii_b = self.b_b.inv_inertia if self.b_b else 0.0
        self.eff_inertia = 1.0 / (ii_a + ii_b) if (ii_a + ii_b) > 1e-12 else 0.0

    def solve_velocity(self) -> None:
        if self.broken:
            return
        a = self.b_a
        b = self.b_b
        if self.eff_inertia > 0.0:
            w_a = a.omega if a else 0.0
            w_b = b.omega if b else 0.0
            j_ang = -(w_b - w_a) * self.eff_inertia
            if a is not None:
                a.omega -= a.inv_inertia * j_ang
            if b is not None:
                b.omega += b.inv_inertia * j_ang
        self._pin_helper.solve_velocity()
        self.reaction_force = self._pin_helper.reaction_force
        if self.break_force > 0.0 and self.reaction_force > self.break_force:
            self.broken = True

    def serialize(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "kind": "weld",
            "name": self.name,
            "bodyAId": self.body_a_id,
            "localA": {"x": self.local_ax, "y": self.local_ay},
            "bodyBId": self.body_b_id,
            "localB": {"x": self.local_bx, "y": self.local_by},
            "refAngle": self.ref_angle,
            "breakForce": self.break_force,
            "collideConnected": self.collide_connected,
        }


class GearJoint:
    __slots__ = (
        "id",
        "kind",
        "name",
        "body_a_id",
        "body_b_id",
        "ratio",
        "theta_a0",
        "theta_b0",
        "collide_connected",
        "transmitted_torque",
        "broken",
        "snap_heat",
        "frame_imp",
        "b_a",
        "b_b",
        "h",
        "imp_accum",
        "eff_inertia",
        "_zh_name",
        "_en_name",
    )

    def __init__(self, opts: dict[str, Any] | None = None) -> None:
        opts = opts or {}

        def g(c: str, s: str, d: Any = None) -> Any:
            if c in opts and opts[c] is not None:
                return opts[c]
            if s in opts and opts[s] is not None:
                return opts[s]
            return d

        self.id = _alloc_constraint_id(opts.get("id"))
        self.kind = "gear"
        self.name = str(opts.get("name") or f"齿轮副_{self.id}")
        self.body_a_id: int | None = g("bodyAId", "body_a_id", None)
        self.body_b_id: int | None = g("bodyBId", "body_b_id", None)
        self.ratio = float(opts.get("ratio", 1.0))
        ta = g("thetaA0", "theta_a0", None)
        tb = g("thetaB0", "theta_b0", None)
        self.theta_a0: float | None = None if ta is None else float(ta)
        self.theta_b0: float | None = None if tb is None else float(tb)
        self.collide_connected = bool(g("collideConnected", "collide_connected", False))
        self.transmitted_torque = 0.0
        self.broken = False
        self.snap_heat = 0.0
        self.frame_imp = 0.0
        self.b_a = self.b_b = None
        self.h = 1.0 / 3600.0
        self.imp_accum = 0.0
        self.eff_inertia = 0.0
        self._zh_name: str | None = None
        self._en_name: str | None = None

    def ensure_ref(self, world: Any) -> None:
        if self.theta_a0 is not None and self.theta_b0 is not None:
            return
        a = world.get_body_by_id(self.body_a_id)
        b = world.get_body_by_id(self.body_b_id)
        self.theta_a0 = a.angle if a else 0.0
        self.theta_b0 = b.angle if b else 0.0

    def get_world_anchors(self, world: Any) -> dict[str, Pt]:
        a = world.get_body_by_id(self.body_a_id)
        b = world.get_body_by_id(self.body_b_id)
        return {
            "pA": (a.x, a.y) if a else (0.0, 0.0),
            "pB": (b.x, b.y) if b else (0.0, 0.0),
        }

    def solve_position(self, world: Any, h: float, update_vel: bool = True) -> None:
        self.ensure_ref(world)
        a = world.get_body_by_id(self.body_a_id)
        b = world.get_body_by_id(self.body_b_id)
        if a is None or b is None:
            return
        inv_i = a.inv_inertia + self.ratio * self.ratio * b.inv_inertia
        if inv_i < 1e-12:
            return
        C = (a.angle - (self.theta_a0 or 0.0)) + self.ratio * (b.angle - (self.theta_b0 or 0.0))
        if abs(C) < 1e-10:
            return
        lam = -C / inv_i
        if update_vel:
            self.frame_imp += lam / h
        da = a.inv_inertia * lam
        db = b.inv_inertia * self.ratio * lam
        a.angle += da
        b.angle += db
        if update_vel:
            a.omega += da / h
            b.omega += db / h
        a.update_world_transform()
        b.update_world_transform()

    def pre_step(self, world: Any, h: float) -> None:
        self.ensure_ref(world)
        a = world.get_body_by_id(self.body_a_id)
        b = world.get_body_by_id(self.body_b_id)
        self.b_a = a
        self.b_b = b
        self.h = h
        self.imp_accum = 0.0
        if a is None or b is None:
            return
        inv_i = a.inv_inertia + self.ratio * self.ratio * b.inv_inertia
        self.eff_inertia = 1.0 / inv_i if inv_i > 1e-12 else 0.0

    def solve_velocity(self) -> None:
        a = self.b_a
        b = self.b_b
        if a is None or b is None or self.eff_inertia == 0.0:
            return
        c_dot = a.omega + self.ratio * b.omega
        lam = -c_dot * self.eff_inertia
        self.imp_accum += lam
        self.transmitted_torque = abs(self.imp_accum) / self.h
        self.frame_imp += lam
        a.omega += a.inv_inertia * lam
        b.omega += b.inv_inertia * self.ratio * lam

    def serialize(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "kind": "gear",
            "name": self.name,
            "bodyAId": self.body_a_id,
            "bodyBId": self.body_b_id,
            "ratio": self.ratio,
            "thetaA0": self.theta_a0,
            "thetaB0": self.theta_b0,
            "collideConnected": self.collide_connected,
        }


def create_constraint_from_data(data: dict[str, Any]) -> Any:
    kind = data.get("kind")
    if kind == "pin":
        return PinJoint(data)
    if kind == "rod":
        return DistanceJoint(data)
    if kind == "spring":
        return SpringJoint(data)
    if kind == "pulley":
        return PulleyJoint(data)
    if kind == "prismatic":
        return PrismaticJoint(data)
    if kind == "weld":
        return WeldJoint(data)
    if kind == "gear":
        return GearJoint(data)
    return None
