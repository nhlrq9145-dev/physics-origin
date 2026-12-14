"""RigidBody, Material Presets (ideal lossless default), and ExternalForce."""

from __future__ import annotations

import math
from typing import Any

from .vec2 import Pt, clamp, compute_polygon_mass_props, rotate

MATERIALS: dict[str, dict[str, Any]] = {
    "ideal": {
        "id": "ideal",
        "name": "理想无损刚体",
        "density": 10.0,
        "muStatic": 0.0,
        "muDynamic": 0.0,
        "restitution": 1.0,
        "color": "#56b4f5",
    },
    "ideal_brass": {
        "id": "ideal_brass",
        "name": "理想黄铜配重",
        "density": 25.0,
        "muStatic": 0.0,
        "muDynamic": 0.0,
        "restitution": 1.0,
        "color": "#e6b85c",
    },
    "aluminum": {
        "id": "aluminum",
        "name": "阳极铝合金",
        "density": 12.0,
        "muStatic": 0.45,
        "muDynamic": 0.34,
        "restitution": 0.25,
        "color": "#5b9bd5",
    },
    "steel": {
        "id": "steel",
        "name": "精密钢材",
        "density": 28.0,
        "muStatic": 0.55,
        "muDynamic": 0.42,
        "restitution": 0.20,
        "color": "#8fa3b8",
    },
    "brass": {
        "id": "brass",
        "name": "有损黄铜",
        "density": 36.0,
        "muStatic": 0.42,
        "muDynamic": 0.32,
        "restitution": 0.22,
        "color": "#d99b43",
    },
    "wood": {
        "id": "wood",
        "name": "硬质橡木",
        "density": 6.5,
        "muStatic": 0.50,
        "muDynamic": 0.38,
        "restitution": 0.30,
        "color": "#c98b5b",
    },
    "rubber": {
        "id": "rubber",
        "name": "高弹橡胶",
        "density": 9.5,
        "muStatic": 0.85,
        "muDynamic": 0.72,
        "restitution": 0.86,
        "color": "#e66c7e",
    },
    "ice": {
        "id": "ice",
        "name": "光滑冰体",
        "density": 8.0,
        "muStatic": 0.0,
        "muDynamic": 0.0,
        "restitution": 0.15,
        "color": "#67e8f9",
    },
    "stone": {
        "id": "stone",
        "name": "花岗岩基座",
        "density": 24.0,
        "muStatic": 0.62,
        "muDynamic": 0.50,
        "restitution": 0.12,
        "color": "#475569",
    },
}

_next_body_id = 1
_next_force_id = 1


def _alloc_body_id(requested: int | None = None) -> int:
    global _next_body_id
    if requested is not None and requested > 0:
        if requested >= _next_body_id:
            _next_body_id = requested + 1
        return int(requested)
    val = _next_body_id
    _next_body_id += 1
    return val


def _alloc_force_id(requested: int | None = None) -> int:
    global _next_force_id
    if requested is not None and requested > 0:
        if requested >= _next_force_id:
            _next_force_id = requested + 1
        return int(requested)
    val = _next_force_id
    _next_force_id += 1
    return val


def _parse_pt(val: Any, default: Pt = (0.0, 0.0)) -> Pt:
    if val is None:
        return default
    if isinstance(val, dict):
        return (float(val.get("x", default[0])), float(val.get("y", default[1])))
    return (float(val[0]), float(val[1]))


class ExternalForce:
    __slots__ = (
        "id",
        "name",
        "fx",
        "fy",
        "local_anchor_x",
        "local_anchor_y",
        "space",
        "waveform",
        "freq",
        "phase_deg",
        "enabled",
        "duration",
        "_zh_name",
        "_en_name",
    )

    def __init__(self, opts: dict[str, Any] | None = None) -> None:
        opts = opts or {}
        self.id: int = _alloc_force_id(opts.get("id"))
        self.name: str = str(opts.get("name") or "外力 F")
        self.fx: float = float(opts.get("fx", 10.0))
        self.fy: float = float(opts.get("fy", 0.0))
        anchor = _parse_pt(opts.get("localAnchor", opts.get("local_anchor")))
        self.local_anchor_x: float = anchor[0]
        self.local_anchor_y: float = anchor[1]
        self.space: str = str(opts.get("space") or "world")
        self.waveform: str = str(opts.get("waveform") or "constant")
        self.freq: float = float(opts.get("freq", 1.0))
        self.phase_deg: float = float(opts.get("phaseDeg", opts.get("phase_deg", 0.0)))
        self.enabled: bool = opts.get("enabled", True) is not False
        self.duration: float = float(opts.get("duration", 0.0))
        self._zh_name: str | None = None
        self._en_name: str | None = None

    def serialize(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "name": self.name,
            "fx": self.fx,
            "fy": self.fy,
            "localAnchor": {"x": self.local_anchor_x, "y": self.local_anchor_y},
            "space": self.space,
            "waveform": self.waveform,
            "freq": self.freq,
            "phaseDeg": self.phase_deg,
            "enabled": self.enabled,
            "duration": self.duration,
        }


class RigidBody:
    __slots__ = (
        "id",
        "name",
        "shape",
        "type",
        "x",
        "y",
        "angle",
        "vx",
        "vy",
        "omega",
        "ax",
        "ay",
        "alpha",
        "contact_normal_mag",
        "contact_friction_mag",
        "width",
        "height",
        "radius",
        "sides",
        "flip_x",
        "hollow",
        "lock_rotation",
        "raw_poly",
        "arc_start",
        "arc_sweep",
        "wall_thickness",
        "local_arc_cx",
        "local_arc_cy",
        "charge",
        "belt_speed",
        "belt_accel",
        "belt_phase",
        "relative_slip_dist",
        "is_conductor",
        "conductor_length",
        "resistance",
        "circuit_group",
        "capacitor_c",
        "capacitor_voltage",
        "cap_u",
        "induced_current",
        "ampere_force_mag",
        "magnus_coeff",
        "quad_drag",
        "wave_emitter",
        "wave_speed",
        "wave_freq",
        "wave_phase_deg",
        "wave_fronts",
        "next_wave_emit_time",
        "optical_mode",
        "refractive_index",
        "dispersion",
        "lens_type",
        "lens_radius",
        "stick_on_hit",
        "collision_group",
        "material",
        "density",
        "mu_static",
        "mu_dynamic",
        "restitution",
        "color",
        "custom_mass",
        "mass",
        "inv_mass",
        "inertia",
        "inv_inertia",
        "area",
        "unit_inertia",
        "forces",
        "applied_torque",
        "local_verts",
        "local_normals",
        "world_verts",
        "world_normals",
        "bound_radius",
        "aabb_min_x",
        "aabb_min_y",
        "aabb_max_x",
        "aabb_max_y",
        "trail",
        "max_trail",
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

        self.id: int = _alloc_body_id(opts.get("id"))
        self.name: str = str(opts.get("name") or f"刚体_{self.id}")
        self.shape: str = str(opts.get("shape") or "box")
        default_type = "static" if self.shape == "conveyor" else "dynamic"
        self.type: str = str(opts.get("type") or default_type)

        # Pose (m, rad)
        self.x: float = float(opts.get("x", 0.0))
        self.y: float = float(opts.get("y", 0.0))
        self.angle: float = float(opts.get("angle", 0.0))

        # Velocities (m/s, rad/s)
        self.vx: float = float(opts.get("vx", 0.0))
        self.vy: float = float(opts.get("vy", 0.0))
        self.omega: float = float(opts.get("omega", 0.0))

        # Live telemetry
        self.ax: float = 0.0
        self.ay: float = 0.0
        self.alpha: float = 0.0
        self.contact_normal_mag: float = 0.0
        self.contact_friction_mag: float = 0.0

        # Geometry
        self.width: float = float(opts.get("width", 1.2))
        self.height: float = float(opts.get("height", 0.7))
        self.radius: float = float(
            opts.get("radius", 0.16 if self.shape == "particle" else 0.45)
        )
        self.sides: int = max(3, min(12, round(float(opts.get("sides", 6)))))
        self.flip_x: bool = bool(g("flipX", "flip_x", False))
        self.hollow: bool = bool(opts.get("hollow", False))
        self.lock_rotation: bool = bool(
            g("lockRotation", "lock_rotation", self.shape == "particle")
        )
        raw_poly = g("rawPoly", "raw_poly", None)
        self.raw_poly: list[Pt] | None = (
            [_parse_pt(v) for v in raw_poly] if raw_poly else None
        )

        # Analytical circular arc track
        self.arc_start: float = float(g("arcStart", "arc_start", math.pi))
        self.arc_sweep: float = clamp(
            float(g("arcSweep", "arc_sweep", math.pi)), 0.2, math.tau
        )
        self.wall_thickness: float = max(
            0.06, float(g("wallThickness", "wall_thickness", 0.18))
        )
        self.local_arc_cx: float = 0.0
        self.local_arc_cy: float = 0.0

        # Charge q (C)
        self.charge: float = float(opts.get("charge", 0.0))

        # Conveyor belt
        self.belt_speed: float = float(g("beltSpeed", "belt_speed", 3.5))
        self.belt_accel: float = float(g("beltAccel", "belt_accel", 0.0))
        self.belt_phase: float = 0.0
        self.relative_slip_dist: float = 0.0

        # Conducting rod / Capacitor railgun
        self.is_conductor: bool = bool(g("isConductor", "is_conductor", False))
        self.conductor_length: float = float(
            g("conductorLength", "conductor_length", 1.6)
        )
        self.resistance: float = max(0.02, float(opts.get("resistance", 1.0)))
        self.circuit_group: int = int(g("circuitGroup", "circuit_group", 0))
        self.capacitor_c: float = float(g("capacitorC", "capacitor_c", 0.0))
        self.capacitor_voltage: float = float(
            g("capacitorVoltage", "capacitor_voltage", 0.0)
        )
        self.cap_u: float = self.capacitor_voltage
        self.induced_current: float = 0.0
        self.ampere_force_mag: float = 0.0

        # Aerodynamics
        self.magnus_coeff: float = float(g("magnusCoeff", "magnus_coeff", 0.0))
        self.quad_drag: float = float(g("quadDrag", "quad_drag", 0.0))

        # Acoustic / Phase wave emitter
        self.wave_emitter: bool = bool(g("waveEmitter", "wave_emitter", False))
        self.wave_speed: float = max(0.4, float(g("waveSpeed", "wave_speed", 3.0)))
        self.wave_freq: float = max(0.2, float(g("waveFreq", "wave_freq", 2.5)))
        self.wave_phase_deg: float = float(g("wavePhaseDeg", "wave_phase_deg", 0.0))
        self.wave_fronts: list[tuple[float, float, float]] = []
        self.next_wave_emit_time: float = 0.0

        # Geometrical optics
        self.optical_mode: str = str(g("opticalMode", "optical_mode", "none"))
        self.refractive_index: float = float(
            g("refractiveIndex", "refractive_index", 1.52)
        )
        self.dispersion: float = float(opts.get("dispersion", 0.045))
        self.lens_type: str = str(g("lensType", "lens_type", "none"))
        self.lens_radius: float = max(0.5, float(g("lensRadius", "lens_radius", 2.8)))

        # Collisions
        self.stick_on_hit: bool = bool(g("stickOnHit", "stick_on_hit", False))
        self.collision_group: int = int(g("collisionGroup", "collision_group", 0))

        # Material defaults (strictly ideal lossless except conveyor belt!)
        default_mat = "rubber" if self.shape == "conveyor" else "ideal"
        req_mat = opts.get("material")
        mat_key = req_mat if req_mat in MATERIALS else default_mat
        mat = MATERIALS[mat_key]
        self.material: str = mat_key
        self.density: float = float(opts.get("density", mat["density"]))
        self.mu_static: float = float(
            g("muStatic", "mu_static", 0.50 if self.shape == "conveyor" else mat["muStatic"])
        )
        self.mu_dynamic: float = float(
            g("muDynamic", "mu_dynamic", 0.40 if self.shape == "conveyor" else mat["muDynamic"])
        )
        self.restitution: float = float(
            opts.get("restitution", 0.0 if self.shape == "conveyor" else mat["restitution"])
        )
        self.color: str = str(opts.get("color") or mat["color"])

        # Mass properties
        self.custom_mass: bool = bool(
            g("customMass", "custom_mass", self.shape == "particle")
        )
        self.mass: float = float(opts.get("mass", 1.0))
        self.inv_mass: float = 0.0
        self.inertia: float = 1.0
        self.inv_inertia: float = 0.0
        self.area: float = 1.0
        self.unit_inertia: float = 0.1

        # Forces & torque
        self.forces: list[ExternalForce] = [
            f if isinstance(f, ExternalForce) else ExternalForce(f)
            for f in (opts.get("forces") or [])
        ]
        self.applied_torque: float = float(g("appliedTorque", "applied_torque", 0.0))

        # Cached geometry
        self.local_verts: list[Pt] = []
        self.local_normals: list[Pt] = []
        self.world_verts: list[Pt] = []
        self.world_normals: list[Pt] = []
        self.bound_radius: float = 1.0
        self.aabb_min_x: float = 0.0
        self.aabb_min_y: float = 0.0
        self.aabb_max_x: float = 0.0
        self.aabb_max_y: float = 0.0

        self.trail: list[Pt] = []
        self.max_trail: int = 320
        self._zh_name: str | None = None
        self._en_name: str | None = None

        self.rebuild_geometry()

    def apply_material_preset(self, mat_key: str) -> None:
        mat = MATERIALS.get(mat_key)
        if not mat:
            return
        self.material = mat_key
        self.density = float(mat["density"])
        self.mu_static = float(mat["muStatic"])
        self.mu_dynamic = float(mat["muDynamic"])
        self.restitution = float(mat["restitution"])
        self.color = str(mat["color"])
        self.update_mass_properties()

    def rebuild_geometry(self) -> None:
        if self.shape in ("circle", "particle"):
            self.radius = max(0.05, self.radius)
            self.area = math.pi * self.radius * self.radius
            if self.shape == "particle":
                self.unit_inertia = 0.0
                self.lock_rotation = True
            else:
                self.unit_inertia = (
                    self.radius * self.radius
                    if self.hollow
                    else 0.5 * self.radius * self.radius
                )
            self.bound_radius = self.radius
            self.local_verts = []
            self.local_normals = []
        elif self.shape == "arc":
            self.radius = max(0.25, self.radius)
            self.wall_thickness = max(0.06, self.wall_thickness)
            self.arc_sweep = clamp(self.arc_sweep, 0.2, math.tau)
            R = self.radius
            half_sweep = self.arc_sweep * 0.5
            mid_angle = self.arc_start + half_sweep
            self.area = max(0.05, R * self.arc_sweep * self.wall_thickness)
            if self.type == "static":
                self.local_arc_cx = 0.0
                self.local_arc_cy = 0.0
                self.unit_inertia = R * R
                self.bound_radius = R + self.wall_thickness * 0.5
            else:
                d_cm = (R * math.sin(half_sweep)) / half_sweep if half_sweep > 1e-5 else R
                cx = d_cm * math.cos(mid_angle)
                cy = d_cm * math.sin(mid_angle)
                self.local_arc_cx = -cx
                self.local_arc_cy = -cy
                self.unit_inertia = max(
                    0.02 * R * R,
                    R * R + 0.25 * self.wall_thickness * self.wall_thickness - d_cm * d_cm,
                )
                self.bound_radius = R + d_cm + self.wall_thickness
            self.local_verts = []
            self.local_normals = []
        elif self.shape in ("box", "conveyor"):
            self.width = max(1.0 if self.shape == "conveyor" else 0.08, self.width)
            self.height = max(0.36 if self.shape == "conveyor" else 0.08, self.height)
            hx = self.width * 0.5
            hy = self.height * 0.5
            if self.shape == "conveyor":
                r_end = hy
                flat_half = max(0.1, hx - r_end)
                raw: list[Pt] = []
                cap_steps = 5
                for i in range(cap_steps + 1):
                    ang = -math.pi * 0.5 + (math.pi * i) / cap_steps
                    raw.append((flat_half + math.cos(ang) * r_end, math.sin(ang) * r_end))
                for i in range(cap_steps + 1):
                    ang = math.pi * 0.5 + (math.pi * i) / cap_steps
                    raw.append((-flat_half + math.cos(ang) * r_end, math.sin(ang) * r_end))
            else:
                raw = [(-hx, -hy), (hx, -hy), (hx, hy), (-hx, hy)]
            props = compute_polygon_mass_props(raw)
            self.area = props["area"]
            self.local_verts = props["local_verts"]
            self.local_normals = props["local_normals"]
            self.unit_inertia = props["unit_inertia"]
            self.bound_radius = props["bound_radius"]
        elif self.shape == "wedge":
            self.width = max(0.12, self.width)
            self.height = max(0.12, self.height)
            w = self.width
            h = self.height
            if self.flip_x:
                raw = [(-w * 0.5, -h * 0.5), (w * 0.5, -h * 0.5), (w * 0.5, h * 0.5)]
            else:
                raw = [(-w * 0.5, -h * 0.5), (w * 0.5, -h * 0.5), (-w * 0.5, h * 0.5)]
            props = compute_polygon_mass_props(raw)
            self.area = props["area"]
            self.local_verts = props["local_verts"]
            self.local_normals = props["local_normals"]
            self.unit_inertia = props["unit_inertia"]
            self.bound_radius = props["bound_radius"]
        elif self.shape == "polygon":
            raw_p = self.raw_poly
            if not raw_p or len(raw_p) < 3:
                self.radius = max(0.1, self.radius)
                n = max(3, min(12, round(self.sides or 6)))
                raw_p = [
                    (
                        math.cos((i * math.tau) / n - math.pi * 0.5) * self.radius,
                        math.sin((i * math.tau) / n - math.pi * 0.5) * self.radius,
                    )
                    for i in range(n)
                ]
            props = compute_polygon_mass_props(raw_p)
            self.area = props["area"]
            self.local_verts = props["local_verts"]
            self.local_normals = props["local_normals"]
            self.unit_inertia = props["unit_inertia"]
            self.bound_radius = props["bound_radius"]

        self.update_mass_properties()
        self.update_world_transform()

    def update_mass_properties(self) -> None:
        if self.type != "dynamic":
            if not self.custom_mass:
                self.mass = max(0.01, self.area * self.density)
            self.inertia = max(1e-5, self.mass * max(1e-4, self.unit_inertia))
            self.inv_mass = 0.0
            self.inv_inertia = 0.0
            return

        if not self.custom_mass:
            self.mass = max(0.02, self.area * self.density)
        else:
            self.mass = max(0.01, self.mass)

        if self.shape == "particle" or self.lock_rotation:
            self.inertia = 0.0
            self.inv_inertia = 0.0
        else:
            self.inertia = max(1e-5, self.mass * self.unit_inertia)
            self.inv_inertia = 1.0 / self.inertia
        self.inv_mass = 1.0 / self.mass

    def get_world_arc_center(self) -> Pt:
        return self.local_to_world(self.local_arc_cx, self.local_arc_cy)

    def update_world_transform(self) -> None:
        if self.shape in ("circle", "particle"):
            r = self.radius
            self.aabb_min_x = self.x - r
            self.aabb_min_y = self.y - r
            self.aabb_max_x = self.x + r
            self.aabb_max_y = self.y + r
            return

        if self.shape == "arc":
            wcx, wcy = self.get_world_arc_center()
            ext = self.radius + self.wall_thickness * 0.55
            self.aabb_min_x = wcx - ext
            self.aabb_min_y = wcy - ext
            self.aabb_max_x = wcx + ext
            self.aabb_max_y = wcy + ext
            return

        c = math.cos(self.angle)
        s = math.sin(self.angle)
        bx = self.x
        by = self.y
        lverts = self.local_verts
        lnorms = self.local_normals
        wverts: list[Pt] = []
        wnorms: list[Pt] = []

        min_x = math.inf
        min_y = math.inf
        max_x = -math.inf
        max_y = -math.inf

        for i in range(len(lverts)):
            lx, ly = lverts[i]
            wx = bx + lx * c - ly * s
            wy = by + lx * s + ly * c
            wverts.append((wx, wy))

            nx, ny = lnorms[i]
            wnorms.append((nx * c - ny * s, nx * s + ny * c))

            if wx < min_x:
                min_x = wx
            if wy < min_y:
                min_y = wy
            if wx > max_x:
                max_x = wx
            if wy > max_y:
                max_y = wy

        self.world_verts = wverts
        self.world_normals = wnorms
        self.aabb_min_x = min_x
        self.aabb_min_y = min_y
        self.aabb_max_x = max_x
        self.aabb_max_y = max_y

    def local_to_world(self, lx: float, ly: float) -> Pt:
        c = math.cos(self.angle)
        s = math.sin(self.angle)
        return (self.x + lx * c - ly * s, self.y + lx * s + ly * c)

    def world_to_local(self, wx: float, wy: float) -> Pt:
        dx = wx - self.x
        dy = wy - self.y
        c = math.cos(-self.angle)
        s = math.sin(-self.angle)
        return (dx * c - dy * s, dx * s + dy * c)

    def is_angle_in_arc_local(self, theta_local: float) -> bool:
        if self.arc_sweep >= math.tau - 1e-4:
            return True
        diff = (theta_local - self.arc_start) % math.tau
        return diff <= self.arc_sweep

    def contains_point(self, wx: float, wy: float, margin: float = 0.0) -> bool:
        if self.shape in ("circle", "particle"):
            pad = 0.08 if self.shape == "particle" else 0.0
            return math.hypot(wx - self.x, wy - self.y) <= self.radius + margin + pad
        if self.shape == "arc":
            lx, ly = self.world_to_local(wx, wy)
            dx = lx - self.local_arc_cx
            dy = ly - self.local_arc_cy
            d = math.hypot(dx, dy)
            half_w = self.wall_thickness * 0.5 + margin + 0.08
            if abs(d - self.radius) > half_w:
                return False
            return self.is_angle_in_arc_local(math.atan2(dy, dx))
        lx, ly = self.world_to_local(wx, wy)
        for (vx, vy), (nx, ny) in zip(self.local_verts, self.local_normals):
            if (lx - vx) * nx + (ly - vy) * ny > margin:
                return False
        return True

    def add_force(self, opts: dict[str, Any] | None = None) -> ExternalForce:
        data = dict(opts or {})
        if "name" not in data:
            data["name"] = f"外力 F{len(self.forces) + 1}"
        f = ExternalForce(data)
        self.forces.append(f)
        return f

    def get_world_force_vector(self, f: ExternalForce, eval_time: float = 0.0) -> Pt:
        mod = 1.0
        if f.waveform == "sine":
            phase_rad = math.radians(f.phase_deg)
            mod = math.cos(math.tau * (f.freq or 1.0) * eval_time + phase_rad)
        bx = f.fx * mod
        by = f.fy * mod
        if f.space == "local":
            return rotate(bx, by, self.angle)
        return (bx, by)

    def kinetic_energy(self) -> float:
        if self.type != "dynamic":
            return 0.0
        return (
            0.5 * self.mass * (self.vx * self.vx + self.vy * self.vy)
            + 0.5 * self.inertia * self.omega * self.omega
        )

    def serialize(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "name": self.name,
            "shape": self.shape,
            "type": self.type,
            "x": self.x,
            "y": self.y,
            "angle": self.angle,
            "vx": self.vx,
            "vy": self.vy,
            "omega": self.omega,
            "width": self.width,
            "height": self.height,
            "radius": self.radius,
            "sides": self.sides,
            "flipX": self.flip_x,
            "hollow": self.hollow,
            "lockRotation": self.lock_rotation,
            "arcStart": self.arc_start,
            "arcSweep": self.arc_sweep,
            "wallThickness": self.wall_thickness,
            "charge": self.charge,
            "beltSpeed": self.belt_speed,
            "beltAccel": self.belt_accel,
            "isConductor": self.is_conductor,
            "conductorLength": self.conductor_length,
            "resistance": self.resistance,
            "circuitGroup": self.circuit_group,
            "capacitorC": self.capacitor_c,
            "capacitorVoltage": self.capacitor_voltage,
            "magnusCoeff": self.magnus_coeff,
            "quadDrag": self.quad_drag,
            "waveEmitter": self.wave_emitter,
            "waveSpeed": self.wave_speed,
            "waveFreq": self.wave_freq,
            "wavePhaseDeg": self.wave_phase_deg,
            "opticalMode": self.optical_mode,
            "refractiveIndex": self.refractive_index,
            "dispersion": self.dispersion,
            "lensType": self.lens_type,
            "lensRadius": self.lens_radius,
            "stickOnHit": self.stick_on_hit,
            "collisionGroup": self.collision_group,
            "rawPoly": [{"x": vx, "y": vy} for vx, vy in self.raw_poly]
            if self.raw_poly
            else None,
            "material": self.material,
            "density": self.density,
            "muStatic": self.mu_static,
            "muDynamic": self.mu_dynamic,
            "restitution": self.restitution,
            "color": self.color,
            "customMass": self.custom_mass,
            "mass": self.mass,
            "appliedTorque": self.applied_torque,
            "forces": [f.serialize() for f in self.forces],
        }
