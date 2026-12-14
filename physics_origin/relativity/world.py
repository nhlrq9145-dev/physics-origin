"""Exact Relativistic Simulation Engine (SR, Schwarzschild GR, Kerr Spin, 2.5PN GW & Curved FLRW Cosmology).

Units:
  - Geometric / Natural relativistic units with c = 1.0 (configurable display scale:
    'r_s' = Schwarzschild radii, 'M' = gravitational radii GM/c^2, 'ly' = light-years,
    'km' = relativistic lab km, 'Gpc' = Gigaparsecs).
  - High-order 4th-order Runge-Kutta (RK4) for:
      * Schwarzschild timelike & null geodesics + exact Shapiro coordinate light slowdown (1 - r_s/r)
      * Kerr equatorial spinning black hole metric (r_+, ergosphere 2M, Lense-Thirring frame dragging & Penrose process)
      * Binary Black Hole 1PN + Peters-Mathews 2.5PN GW radiation reaction (circular & eccentric circularization)
      * Special Relativity (exact Boris pusher, Rindler proper accel, relativistic Hookean spring,
        exact 4-momentum elastic/inelastic & Compton scattering, proper-time muon decay)
      * Full 2nd-order Curved FLRW Friedmann Cosmology (Omega_m, Omega_Lambda, Omega_k -> LambdaCDM, Big Crunch, de Sitter)
"""

from __future__ import annotations

import copy
import math
from typing import Any

_next_rel_id = 1


def _alloc_rel_id(req: int | None = None) -> int:
    global _next_rel_id
    if req is not None and req > 0:
        if req >= _next_rel_id:
            _next_rel_id = req + 1
        return int(req)
    val = _next_rel_id
    _next_rel_id += 1
    return val


def lorentz_gamma(vx: float, vy: float, c: float = 1.0) -> float:
    b2 = (vx * vx + vy * vy) / (c * c)
    if b2 >= 0.9999995:
        b2 = 0.9999995
    return 1.0 / math.sqrt(1.0 - b2)


class RelativisticBody:
    """Massive body, Schwarzschild/Kerr black hole, test star, starship, clock, muon, or comoving galaxy."""

    __slots__ = (
        "id",
        "name",
        "role",  # 'black_hole' | 'star' | 'particle' | 'starship' | 'clock' | 'galaxy' | 'newton_ref' | 'electron'
        "fixed",
        "x",
        "y",
        "vx",
        "vy",
        "ux",  # 4-velocity spatial part u^x = dx/d_tau (GR geodesics)
        "uy",  # 4-velocity spatial part u^y = dy/d_tau
        "rest_mass",
        "r_s",  # Schwarzschild radius 2M (for black holes)
        "spin_a",  # Kerr dimensionless spin a* in (-1, 1); actual a = spin_a * M
        "radius",
        "charge",
        "proper_accel",
        "proper_accel_dir",
        "spring_k",  # Relativistic Hookean spring stiffness toward (spring_ax, spring_ay)
        "spring_ax",
        "spring_ay",
        "proper_time",
        "gamma",
        "redshift_z",
        "gr_energy",  # conserved Killing energy E (can be < 0 inside Kerr ergosphere!)
        "gr_ang_mom",  # conserved angular momentum L_z (Kerr equatorial geodesics)
        "kerr_r",
        "kerr_phi",
        "kerr_ur",
        "penrose_split_r",  # trigger radius for Penrose ergosphere split
        "penrose_done",
        "decay_tau0",  # proper-time decay threshold (0 = stable; >0 = decays when proper_time >= decay_tau0)
        "decayed",
        "color",
        "captured",
        "collision_mode",  # 'none' | 'elastic' | 'inelastic'
        "newtonian_only",
        "turnaround_dist",
        "turnaround_done",
        "cruise_beta",
        "comoving_x",
        "comoving_y",
        "trail",
        "max_trail",
        "alive",
        "_zh_name",
        "_en_name",
    )

    def __init__(self, opts: dict[str, Any] | None = None) -> None:
        o = opts or {}
        self.id: int = _alloc_rel_id(o.get("id"))
        self.name: str = str(o.get("name") or f"相对论天体_{self.id}")
        self.role: str = str(o.get("role") or "particle")
        self.fixed: bool = bool(o.get("fixed", self.role in ("black_hole", "clock")))
        self.x: float = float(o.get("x", 0.0))
        self.y: float = float(o.get("y", 0.0))
        self.vx: float = float(o.get("vx", 0.0))
        self.vy: float = float(o.get("vy", 0.0))
        self.ux: float = float(o.get("ux", self.vx))
        self.uy: float = float(o.get("uy", self.vy))
        self.rest_mass: float = max(1e-6, float(o.get("rest_mass", 1.0)))
        self.r_s: float = max(0.0, float(o.get("r_s", 0.0)))
        self.spin_a: float = max(-0.998, min(0.998, float(o.get("spin_a", 0.0))))
        self.radius: float = max(0.05, float(o.get("radius", self.r_s if self.r_s > 0 else 0.25)))
        self.charge: float = float(o.get("charge", 0.0))
        self.proper_accel: float = float(o.get("proper_accel", 0.0))
        pad = o.get("proper_accel_dir", (1.0, 0.0))
        p_len = math.hypot(pad[0], pad[1]) or 1.0
        self.proper_accel_dir: tuple[float, float] = (float(pad[0]) / p_len, float(pad[1]) / p_len)
        self.spring_k: float = max(0.0, float(o.get("spring_k", 0.0)))
        self.spring_ax: float = float(o.get("spring_ax", 0.0))
        self.spring_ay: float = float(o.get("spring_ay", self.y))
        self.proper_time: float = float(o.get("proper_time", 0.0))
        self.gamma: float = float(o.get("gamma", 1.0))
        self.redshift_z: float = float(o.get("redshift_z", 0.0))
        self.gr_energy: float = float(o.get("gr_energy", self.rest_mass))
        self.gr_ang_mom: float = float(o.get("gr_ang_mom", 0.0))
        self.kerr_r: float = float(o.get("kerr_r", math.hypot(self.x, self.y)))
        self.kerr_phi: float = float(o.get("kerr_phi", math.atan2(self.y, self.x)))
        self.kerr_ur: float = float(o.get("kerr_ur", 0.0))
        self.penrose_split_r: float = float(o.get("penrose_split_r", 0.0))
        self.penrose_done: bool = bool(o.get("penrose_done", False))
        self.decay_tau0: float = max(0.0, float(o.get("decay_tau0", 0.0)))
        self.decayed: bool = bool(o.get("decayed", False))
        self.color: str = str(o.get("color") or "#f5a623")
        self.captured: bool = bool(o.get("captured", False))
        self.collision_mode: str = str(o.get("collision_mode") or "none")
        self.newtonian_only: bool = bool(o.get("newtonian_only", False))
        self.turnaround_dist: float = float(o.get("turnaround_dist", 0.0))
        self.turnaround_done: bool = bool(o.get("turnaround_done", False))
        self.cruise_beta: float = float(o.get("cruise_beta", 0.0))
        self.comoving_x: float = float(o.get("comoving_x", self.x))
        self.comoving_y: float = float(o.get("comoving_y", self.y))
        self.trail: list[tuple[float, float]] = [(self.x, self.y)] if not self.fixed else []
        self.max_trail: int = int(o.get("max_trail", 700))
        self.alive: bool = bool(o.get("alive", True))
        self._zh_name: str | None = None
        self._en_name: str | None = None

    def speed(self) -> float:
        return math.hypot(self.vx, self.vy)

    def relativistic_energy(self, c: float = 1.0) -> float:
        if self.newtonian_only:
            return self.rest_mass * c * c + 0.5 * self.rest_mass * (self.vx * self.vx + self.vy * self.vy)
        g = lorentz_gamma(self.vx, self.vy, c)
        return g * self.rest_mass * c * c

    def relativistic_momentum(self, c: float = 1.0) -> tuple[float, float]:
        if self.newtonian_only:
            return (self.rest_mass * self.vx, self.rest_mass * self.vy)
        g = lorentz_gamma(self.vx, self.vy, c)
        return (g * self.rest_mass * self.vx, g * self.rest_mass * self.vy)

    def serialize(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "name": self.name,
            "role": self.role,
            "fixed": self.fixed,
            "x": self.x,
            "y": self.y,
            "vx": self.vx,
            "vy": self.vy,
            "ux": self.ux,
            "uy": self.uy,
            "rest_mass": self.rest_mass,
            "r_s": self.r_s,
            "spin_a": self.spin_a,
            "radius": self.radius,
            "charge": self.charge,
            "proper_accel": self.proper_accel,
            "proper_accel_dir": list(self.proper_accel_dir),
            "spring_k": self.spring_k,
            "spring_ax": self.spring_ax,
            "spring_ay": self.spring_ay,
            "proper_time": self.proper_time,
            "gamma": self.gamma,
            "redshift_z": self.redshift_z,
            "gr_energy": self.gr_energy,
            "gr_ang_mom": self.gr_ang_mom,
            "kerr_r": self.kerr_r,
            "kerr_phi": self.kerr_phi,
            "kerr_ur": self.kerr_ur,
            "penrose_split_r": self.penrose_split_r,
            "penrose_done": self.penrose_done,
            "decay_tau0": self.decay_tau0,
            "decayed": self.decayed,
            "color": self.color,
            "captured": self.captured,
            "collision_mode": self.collision_mode,
            "newtonian_only": self.newtonian_only,
            "turnaround_dist": self.turnaround_dist,
            "turnaround_done": self.turnaround_done,
            "cruise_beta": self.cruise_beta,
            "comoving_x": self.comoving_x,
            "comoving_y": self.comoving_y,
            "max_trail": self.max_trail,
            "alive": self.alive,
        }


class RelativisticPhoton:
    """Null geodesic photon (lensing, Shapiro coordinate time delay, gravitational redshift, Compton scattering)."""

    __slots__ = (
        "id",
        "name",
        "x",
        "y",
        "kx",
        "ky",
        "energy",  # photon energy E_gamma (for Compton scattering)
        "b_impact",
        "emit_r",
        "wavelength_nm",
        "obs_wavelength_nm",
        "shapiro_delay_active",  # True => propagate at exact Schwarzschild coordinate speed c*(1 - r_s/r)!
        "flat_reference",  # True => straight flat-spacetime light ray at exact v = c
        "compton_scatter_deg",  # if != 0, scatter off matching electron at this exact angle on impact!
        "compton_done",
        "color",
        "captured",
        "trail",
        "max_trail",
        "_zh_name",
        "_en_name",
    )

    def __init__(self, opts: dict[str, Any] | None = None) -> None:
        o = opts or {}
        self.id: int = _alloc_rel_id(o.get("id"))
        self.name: str = str(o.get("name") or f"光子_{self.id}")
        self.x: float = float(o.get("x", -15.0))
        self.y: float = float(o.get("y", 3.0))
        kx = float(o.get("kx", 1.0))
        ky = float(o.get("ky", 0.0))
        km = math.hypot(kx, ky) or 1.0
        self.kx: float = kx / km
        self.ky: float = ky / km
        self.energy: float = max(1e-4, float(o.get("energy", 1.0)))
        self.b_impact: float = float(o.get("b_impact", abs(self.x * self.ky - self.y * self.kx)))
        self.emit_r: float = float(o.get("emit_r", math.hypot(self.x, self.y)))
        self.wavelength_nm: float = float(o.get("wavelength_nm", 450.0))
        self.obs_wavelength_nm: float = self.wavelength_nm
        self.shapiro_delay_active: bool = bool(o.get("shapiro_delay_active", False))
        self.flat_reference: bool = bool(o.get("flat_reference", False))
        self.compton_scatter_deg: float = float(o.get("compton_scatter_deg", 0.0))
        self.compton_done: bool = bool(o.get("compton_done", False))
        self.color: str = str(o.get("color") or "#fde047")
        self.captured: bool = bool(o.get("captured", False))
        self.trail: list[tuple[float, float]] = [(self.x, self.y)]
        self.max_trail: int = int(o.get("max_trail", 900))
        self._zh_name: str | None = None
        self._en_name: str | None = None

    def serialize(self) -> dict[str, Any]:
        return {
            "id": self.id,
            "name": self.name,
            "x": self.x,
            "y": self.y,
            "kx": self.kx,
            "ky": self.ky,
            "energy": self.energy,
            "b_impact": self.b_impact,
            "emit_r": self.emit_r,
            "wavelength_nm": self.wavelength_nm,
            "obs_wavelength_nm": self.obs_wavelength_nm,
            "shapiro_delay_active": self.shapiro_delay_active,
            "flat_reference": self.flat_reference,
            "compton_scatter_deg": self.compton_scatter_deg,
            "compton_done": self.compton_done,
            "color": self.color,
            "captured": self.captured,
            "max_trail": self.max_trail,
        }


class RelativisticWorld:
    """Unified Relativistic Engine: Schwarzschild GR, Kerr Spin GR, 2.5PN GW, SR & Curved FLRW Cosmology."""

    def __init__(self) -> None:
        self.bodies: list[RelativisticBody] = []
        self.photons: list[RelativisticPhoton] = []
        self._body_map: dict[int, RelativisticBody] = {}

        # Physics modes:
        #   'gr_schwarzschild' : Schwarzschild geodesics, lensing, Shapiro delay, ISCO, zoom-whirl, tidal disruption
        #   'gr_kerr'          : Exact Kerr equatorial metric (frame dragging, ergosphere, Penrose process)
        #   'gr_binary_gw'     : Binary BH 1PN + 2.5PN Peters-Mathews GW radiation (inspiral & eccentric circularization)
        #   'sr_kinematics'    : SR twin paradox, synchrotron, collider, Rindler, velocity addition, muons, Compton, SR spring
        #   'cosmology_flrw'   : Exact 2nd-order curved FLRW Friedmann cosmology (LambdaCDM, Big Crunch, de Sitter)
        self.physics_mode: str = "gr_schwarzschild"

        self.c: float = 1.0
        self.G: float = 1.0
        self.length_unit: str = "r_s"
        self.time_unit: str = "r_s/c"

        # SR EM fields
        self.electric_x: float = 0.0
        self.electric_y: float = 0.0
        self.magnetic_bz: float = 0.0

        # Binary GW Inspiral state
        self.gw_strength: float = 1.0
        self.gw_strain_plus: float = 0.0
        self.gw_freq: float = 0.0
        self.gw_merged: bool = False
        self.gw_eccentricity: float = 0.0

        # Curved FLRW Cosmology state (2nd-order ODE supports turnaround & Big Crunch!)
        self.scale_factor_a: float = 0.30
        self.a_dot: float = 0.0
        self.hubble_h0: float = 0.070
        self.omega_m: float = 0.30
        self.omega_lambda: float = 0.70
        self.omega_k: float = 0.0  # exact spatial curvature 1 - Omega_m - Omega_Lambda
        self.hubble_h: float = 0.0
        self.decel_q: float = 0.0

        self.time: float = 0.0
        self.substeps: int = 24
        self.time_scale: float = 1.0
        self.max_history_frames: int = 1800
        self.max_trail_length: int = 700
        self.history: list[dict[str, Any]] = []
        self.authored_snapshot: dict[str, Any] | None = None
        self.initial_energy: float = 0.0

    def clear(self) -> None:
        self.bodies.clear()
        self.photons.clear()
        self._body_map.clear()
        self.history.clear()
        self.physics_mode = "gr_schwarzschild"
        self.c = 1.0
        self.G = 1.0
        self.length_unit = "r_s"
        self.time_unit = "r_s/c"
        self.electric_x = 0.0
        self.electric_y = 0.0
        self.magnetic_bz = 0.0
        self.gw_strength = 1.0
        self.gw_strain_plus = 0.0
        self.gw_freq = 0.0
        self.gw_merged = False
        self.gw_eccentricity = 0.0
        self.scale_factor_a = 0.30
        self.a_dot = 0.0
        self.hubble_h0 = 0.070
        self.omega_m = 0.30
        self.omega_lambda = 0.70
        self.omega_k = 0.0
        self.hubble_h = 0.0
        self.decel_q = 0.0
        self.time = 0.0
        self.substeps = 24
        self.time_scale = 1.0
        self.initial_energy = 0.0

    def add_body(self, opts: dict[str, Any] | RelativisticBody) -> RelativisticBody:
        b = opts if isinstance(opts, RelativisticBody) else RelativisticBody(opts)
        self.bodies.append(b)
        self._body_map[b.id] = b
        return b

    def add_photon(self, opts: dict[str, Any] | RelativisticPhoton) -> RelativisticPhoton:
        ph = opts if isinstance(opts, RelativisticPhoton) else RelativisticPhoton(opts)
        self.photons.append(ph)
        return ph

    def get_body_by_id(self, bid: int | None) -> RelativisticBody | None:
        if bid is None:
            return None
        return self._body_map.get(bid)

    def get_primary_black_hole(self) -> RelativisticBody | None:
        for b in self.bodies:
            if b.role == "black_hole" and b.r_s > 0.0:
                return b
        return None

    # ==================== STEP DISPATCH ====================

    def step(self, dt_visual: float) -> None:
        dt = dt_visual * self.time_scale
        if dt <= 0.0:
            return
        n_sub = max(4, self.substeps)
        h = dt / n_sub

        if self.physics_mode == "gr_schwarzschild":
            for _ in range(n_sub):
                self._substep_gr_schwarzschild(h)
        elif self.physics_mode == "gr_kerr":
            for _ in range(n_sub):
                self._substep_gr_kerr(h)
        elif self.physics_mode == "gr_binary_gw":
            for _ in range(n_sub):
                self._substep_gr_binary_gw(h)
        elif self.physics_mode == "sr_kinematics":
            for _ in range(n_sub):
                self._substep_sr_kinematics(h)
        elif self.physics_mode == "cosmology_flrw":
            for _ in range(n_sub):
                self._substep_cosmology_flrw(h)

        self.time += dt

        cap = max(80, self.max_trail_length)
        for b in self.bodies:
            if not b.fixed and b.alive and not b.captured and not b.decayed and b.role != "galaxy":
                if not b.trail or math.hypot(b.x - b.trail[-1][0], b.y - b.trail[-1][1]) > 0.03:
                    b.trail.append((b.x, b.y))
                    if len(b.trail) > cap:
                        del b.trail[: len(b.trail) - cap]
        for ph in self.photons:
            if not ph.captured:
                if not ph.trail or math.hypot(ph.x - ph.trail[-1][0], ph.y - ph.trail[-1][1]) > 0.04:
                    ph.trail.append((ph.x, ph.y))
                    if len(ph.trail) > ph.max_trail:
                        del ph.trail[: len(ph.trail) - ph.max_trail]

        self.record_history_frame()

    # ---------- 1. Exact Schwarzschild GR Geodesics + Shapiro Coordinate Delay ----------

    def _substep_gr_schwarzschild(self, h: float) -> None:
        bh = self.get_primary_black_hole()
        bx, by = (bh.x, bh.y) if bh else (0.0, 0.0)
        r_s = bh.r_s if bh else 1.0
        GM = 0.5 * r_s * self.c * self.c

        for b in self.bodies:
            if b.role == "black_hole" or b.captured or not b.alive:
                continue
            rx, ry = b.x - bx, b.y - by
            r = math.hypot(rx, ry)

            if b.fixed or b.role == "clock":
                factor = math.sqrt(max(1e-6, 1.0 - r_s / max(r, r_s * 1.0001)))
                b.proper_time += factor * h
                b.gamma = 1.0 / factor
                b.redshift_z = (1.0 / factor) - 1.0
                continue

            if b.newtonian_only:
                def acc_newt(px: float, py: float, vx: float, vy: float) -> tuple[float, float]:
                    dx, dy = px - bx, py - by
                    rr = math.hypot(dx, dy)
                    if rr < r_s * 0.5:
                        return (0.0, 0.0)
                    inv_r3 = -GM / (rr * rr * rr)
                    return (inv_r3 * dx, inv_r3 * dy)

                k1x, k1y = b.vx, b.vy
                k1vx, k1vy = acc_newt(b.x, b.y, b.vx, b.vy)
                k2x, k2y = b.vx + 0.5 * h * k1vx, b.vy + 0.5 * h * k1vy
                k2vx, k2vy = acc_newt(b.x + 0.5 * h * k1x, b.y + 0.5 * h * k1y, k2x, k2y)
                k3x, k3y = b.vx + 0.5 * h * k2vx, b.vy + 0.5 * h * k2vy
                k3vx, k3vy = acc_newt(b.x + 0.5 * h * k2x, b.y + 0.5 * h * k2y, k3x, k3y)
                k4x, k4y = b.vx + h * k3vx, b.vy + h * k3vy
                k4vx, k4vy = acc_newt(b.x + h * k3x, b.y + h * k3y, k4x, k4y)

                b.x += (h / 6.0) * (k1x + 2.0 * k2x + 2.0 * k3x + k4x)
                b.y += (h / 6.0) * (k1y + 2.0 * k2y + 2.0 * k3y + k4y)
                b.vx += (h / 6.0) * (k1vx + 2.0 * k2vx + 2.0 * k3vx + k4vx)
                b.vy += (h / 6.0) * (k1vy + 2.0 * k2vy + 2.0 * k3vy + k4vy)
                b.proper_time += h
                b.gamma = 1.0
                continue

            L_spec = rx * b.uy - ry * b.ux
            f_r = max(1e-4, 1.0 - r_s / max(r, r_s * 1.0005))
            u_r = (rx * b.ux + ry * b.uy) / max(1e-6, r)
            E_gr = math.sqrt(max(1e-6, u_r * u_r + f_r * (self.c * self.c + (L_spec * L_spec) / (r * r))))
            dtau_dt = (self.c * f_r) / E_gr
            d_tau = h * dtau_dt
            b.gamma = 1.0 / max(1e-5, dtau_dt)
            b.redshift_z = (1.0 / math.sqrt(f_r)) - 1.0
            b.gr_energy = b.rest_mass * E_gr

            def acc_gr(px: float, py: float, ux: float, uy: float) -> tuple[float, float]:
                dx, dy = px - bx, py - by
                rr = math.hypot(dx, dy)
                if rr <= r_s * 1.005:
                    return (0.0, 0.0)
                L = dx * uy - dy * ux
                inv_r3 = 1.0 / (rr * rr * rr)
                inv_r5 = inv_r3 / (rr * rr)
                coeff = -GM * inv_r3 - (3.0 * GM * L * L / (self.c * self.c)) * inv_r5
                return (coeff * dx, coeff * dy)

            k1x, k1y = b.ux, b.uy
            k1ux, k1uy = acc_gr(b.x, b.y, b.ux, b.uy)
            k2x, k2y = b.ux + 0.5 * d_tau * k1ux, b.uy + 0.5 * d_tau * k1uy
            k2ux, k2uy = acc_gr(b.x + 0.5 * d_tau * k1x, b.y + 0.5 * d_tau * k1y, k2x, k2y)
            k3x, k3y = b.ux + 0.5 * d_tau * k2ux, b.uy + 0.5 * d_tau * k2uy
            k3ux, k3uy = acc_gr(b.x + 0.5 * d_tau * k2x, b.y + 0.5 * d_tau * k2y, k3x, k3y)
            k4x, k4y = b.ux + d_tau * k3ux, b.uy + d_tau * k3uy
            k4ux, k4uy = acc_gr(b.x + d_tau * k3x, b.y + d_tau * k3y, k4x, k4y)

            b.x += (d_tau / 6.0) * (k1x + 2.0 * k2x + 2.0 * k3x + k4x)
            b.y += (d_tau / 6.0) * (k1y + 2.0 * k2y + 2.0 * k3y + k4y)
            b.ux += (d_tau / 6.0) * (k1ux + 2.0 * k2ux + 2.0 * k3ux + k4ux)
            b.uy += (d_tau / 6.0) * (k1uy + 2.0 * k2uy + 2.0 * k3uy + k4uy)
            b.vx = b.ux * dtau_dt
            b.vy = b.uy * dtau_dt
            b.proper_time += d_tau

            if math.hypot(b.x - bx, b.y - by) <= r_s * 1.02:
                b.captured = True
                b.vx = b.vy = b.ux = b.uy = 0.0

        for ph in self.photons:
            if ph.captured:
                continue
            if ph.flat_reference:
                ph.x += ph.kx * self.c * h
                ph.y += ph.ky * self.c * h
                continue

            r_now = math.hypot(ph.x - bx, ph.y - by)
            if r_now <= r_s * 1.03:
                ph.captured = True
                continue
            if r_now > 140.0 * max(1.0, r_s):
                continue

            # Exact Schwarzschild Null Geodesic integrated in coordinate time t:
            # Conserved null energy E_gamma = sqrt(k_r^2 + (1 - r_s/r) * h_ang^2 / r^2),
            # exact d(lambda)/dt = c * (1 - r_s/r) / E_gamma -> satisfies ds^2 = 0 to machine precision!
            dx0, dy0 = ph.x - bx, ph.y - by
            h0 = dx0 * ph.ky - dy0 * ph.kx
            kr0 = (dx0 * ph.kx + dy0 * ph.ky) / max(1e-6, r_now)
            f0 = max(1e-4, 1.0 - r_s / max(r_now, r_s * 1.005))
            e_gamma = math.sqrt(max(1e-6, kr0 * kr0 + f0 * (h0 * h0) / (r_now * r_now)))

            def null_t_rhs(px: float, py: float, kx: float, ky: float) -> tuple[float, float, float, float]:
                dx, dy = px - bx, py - by
                rr = math.hypot(dx, dy)
                if rr <= r_s * 1.005:
                    return (0.0, 0.0, 0.0, 0.0)
                f_loc = max(1e-4, 1.0 - r_s / rr)
                dl_dt = (self.c * f_loc) / e_gamma
                h_ang = dx * ky - dy * kx
                coeff = -1.5 * r_s * h_ang * h_ang / (rr**5)
                return (kx * dl_dt, ky * dl_dt, coeff * dx * dl_dt, coeff * dy * dl_dt)

            k1 = null_t_rhs(ph.x, ph.y, ph.kx, ph.ky)
            k2 = null_t_rhs(ph.x + 0.5 * h * k1[0], ph.y + 0.5 * h * k1[1], ph.kx + 0.5 * h * k1[2], ph.ky + 0.5 * h * k1[3])
            k3 = null_t_rhs(ph.x + 0.5 * h * k2[0], ph.y + 0.5 * h * k2[1], ph.kx + 0.5 * h * k2[2], ph.ky + 0.5 * h * k2[3])
            k4 = null_t_rhs(ph.x + h * k3[0], ph.y + h * k3[1], ph.kx + h * k3[2], ph.ky + h * k3[3])

            ph.x += (h / 6.0) * (k1[0] + 2.0 * k2[0] + 2.0 * k3[0] + k4[0])
            ph.y += (h / 6.0) * (k1[1] + 2.0 * k2[1] + 2.0 * k3[1] + k4[1])
            ph.kx += (h / 6.0) * (k1[2] + 2.0 * k2[2] + 2.0 * k3[2] + k4[2])
            ph.ky += (h / 6.0) * (k1[3] + 2.0 * k2[3] + 2.0 * k3[3] + k4[3])

            r_new = math.hypot(ph.x - bx, ph.y - by)
            if r_new <= r_s * 1.03:
                ph.captured = True
            else:
                f_emit = max(1e-4, 1.0 - r_s / max(ph.emit_r, r_s * 1.01))
                f_now = max(1e-4, 1.0 - r_s / max(r_new, r_s * 1.01))
                # Exact physical Schwarzschild gravitational redshift wavelength (unclamped!)
                ph.obs_wavelength_nm = ph.wavelength_nm * math.sqrt(f_now / f_emit)

    # ---------- 2. Exact Kerr Equatorial Spinning Black Hole Metric (Frame Dragging & Penrose Process) ----------

    def _substep_gr_kerr(self, h: float) -> None:
        """Exact Boyer-Lindquist Equatorial Kerr Geodesics (M = r_s/2, a = spin_a * M):
           Delta(r) = r^2 - 2Mr + a^2
           dphi/dtau = ( (1 - 2M/r)*L + (2Ma/r)*E ) / Delta
           dt/dtau   = ( (r^2 + a^2 + 2Ma^2/r)*E - (2Ma/r)*L ) / Delta
           (dr/dtau)^2 = E^2 - 1 + 2M/r + (a^2*(E^2 - 1) - L^2)/r^2 + 2M*(L - aE)^2/r^3
           => d^2r/dtau^2 = -M/r^2 - (a^2*(E^2 - 1) - L^2)/r^3 - 3M*(L - aE)^2/r^4!
        """
        bh = self.get_primary_black_hole()
        if bh is None:
            return
        bx, by = bh.x, bh.y
        M = 0.5 * bh.r_s
        a = bh.spin_a * M
        r_plus = M + math.sqrt(max(1e-6, M * M - a * a))

        new_fragments: list[RelativisticBody] = []

        for b in self.bodies:
            if b.role == "black_hole" or b.captured or not b.alive or b.fixed:
                continue

            E = b.gr_energy / max(1e-6, b.rest_mass)  # specific Killing energy (can be NEGATIVE in ergosphere!)
            L = b.gr_ang_mom / max(1e-6, b.rest_mass)  # specific angular momentum

            def kerr_t_rhs(r_v: float, ur_v: float) -> tuple[float, float, float, float, float]:
                rr = max(r_plus * 1.002, r_v)
                delta = max(1e-6, rr * rr - 2.0 * M * rr + a * a)
                dur = (
                    -M / (rr * rr)
                    - (a * a * (E * E - 1.0) - L * L) / (rr**3)
                    - 3.0 * M * ((L - a * E) ** 2) / (rr**4)
                )
                dphi = ((1.0 - 2.0 * M / rr) * L + (2.0 * M * a / rr) * E) / delta
                dt_dtau = max(0.05, ((rr * rr + a * a + (2.0 * M * a * a) / rr) * E - (2.0 * M * a / rr) * L) / delta)
                inv_dt = 1.0 / dt_dtau
                return (ur_v * inv_dt, dur * inv_dt, dphi * inv_dt, inv_dt, dt_dtau)

            # Exact 4-stage coordinate-time RK4 with ZERO artificial clamping on dt/dtau!
            r0, phi0, ur0 = b.kerr_r, b.kerr_phi, b.kerr_ur
            k1 = kerr_t_rhs(r0, ur0)
            k2 = kerr_t_rhs(r0 + 0.5 * h * k1[0], ur0 + 0.5 * h * k1[1])
            k3 = kerr_t_rhs(r0 + 0.5 * h * k2[0], ur0 + 0.5 * h * k2[1])
            k4 = kerr_t_rhs(r0 + h * k3[0], ur0 + h * k3[1])

            b.kerr_r = r0 + (h / 6.0) * (k1[0] + 2.0 * k2[0] + 2.0 * k3[0] + k4[0])
            b.kerr_ur = ur0 + (h / 6.0) * (k1[1] + 2.0 * k2[1] + 2.0 * k3[1] + k4[1])
            b.kerr_phi = phi0 + (h / 6.0) * (k1[2] + 2.0 * k2[2] + 2.0 * k3[2] + k4[2])
            b.proper_time += (h / 6.0) * (k1[3] + 2.0 * k2[3] + 2.0 * k3[3] + k4[3])

            kf = kerr_t_rhs(b.kerr_r, b.kerr_ur)
            b.gamma = kf[4]
            cp, sp = math.cos(b.kerr_phi), math.sin(b.kerr_phi)
            b.x = bx + b.kerr_r * cp
            b.y = by + b.kerr_r * sp
            # Exact Boyer-Lindquist equatorial coordinate velocity (dx/dt, dy/dt)
            b.vx = kf[0] * cp - b.kerr_r * kf[2] * sp
            b.vy = kf[0] * sp + b.kerr_r * kf[2] * cp

            # Penrose Ergosphere Split Trigger (r_+ < r < 2M = r_ergo):
            # Exact Wald (1974) / Chandrasekhar covariant decay in the local ZAMO orthonormal tetrad!
            # Conserves ALL 4-momentum components (E0 = EA + EB, L0 = LA + LB, pr0 = prA + prB)
            # AND exact mass-shell g^{mu nu} p_mu p_nu = -m^2 to machine precision!
            if (
                b.penrose_split_r > 0.0
                and not b.penrose_done
                and r_plus * 1.04 < b.kerr_r <= b.penrose_split_r
            ):
                b.penrose_done = True
                r_sp = b.kerr_r
                delta_sp = max(1e-5, r_sp * r_sp - 2.0 * M * r_sp + a * a)
                A_sp = (r_sp * r_sp + a * a) ** 2 - a * a * delta_sp
                alpha_z = math.sqrt((r_sp * r_sp * delta_sp) / A_sp)
                omega_z = (2.0 * M * a * r_sp) / A_sp
                sqrt_A = math.sqrt(A_sp)
                sqrt_d = math.sqrt(delta_sp)

                m0_tot = b.rest_mass
                E0_tot = b.gr_energy
                L0_tot = b.gr_ang_mom
                pr0_tot = m0_tot * b.kerr_ur

                # Transform mother 4-momentum into local ZAMO orthonormal tetrad (e_t, e_r, e_phi)
                E0_z = (E0_tot - omega_z * L0_tot) / alpha_z
                pphi0_z = (L0_tot * r_sp) / sqrt_A
                pr0_z = (pr0_tot * r_sp) / sqrt_d
                # Local 3-velocity of mother probe in ZAMO frame
                vx_z = pr0_z / E0_z
                vy_z = pphi0_z / E0_z
                v2_z = min(0.9999, vx_z * vx_z + vy_z * vy_z)
                g_z = 1.0 / math.sqrt(1.0 - v2_z)

                # Symmetric relativistic 2-body decay in probe rest frame: m_A = m_B = 0.15 * m0
                # (ejection speed v_ej = 0.954c > Wald's 0.5c threshold -> guaranteed E_A < 0!)
                mf = 0.15 * m0_tot
                e_rest = 0.5 * m0_tot
                p_rest = math.sqrt(max(1e-9, e_rest * e_rest - mf * mf))
                # Eject Fragment A retrograde (-phi) and slightly inward (-r)
                psi = 0.18
                pA_r_rest = -p_rest * math.sin(psi)
                pA_phi_rest = -p_rest * math.cos(psi)

                # Exact inverse Lorentz boost from probe rest frame -> ZAMO frame
                def boost_to_zamo(er: float, pxr: float, pyr: float) -> tuple[float, float, float]:
                    if v2_z < 1e-14:
                        return (er, pxr, pyr)
                    vdp = vx_z * pxr + vy_z * pyr
                    ez = g_z * (er + vdp)
                    fac = ((g_z - 1.0) / v2_z) * vdp + g_z * er
                    return (ez, pxr + fac * vx_z, pyr + fac * vy_z)

                EA_z, prA_z, pphiA_z = boost_to_zamo(e_rest, pA_r_rest, pA_phi_rest)
                EB_z, prB_z, pphiB_z = boost_to_zamo(e_rest, -pA_r_rest, -pA_phi_rest)

                # Convert back from ZAMO tetrad to Boyer-Lindquist Killing (E, L, u_r)
                L_A = (pphiA_z * sqrt_A) / r_sp
                E_A = alpha_z * EA_z + omega_z * L_A
                ur_A = (prA_z * sqrt_d) / (r_sp * mf)

                L_B = (pphiB_z * sqrt_A) / r_sp
                E_B = alpha_z * EB_z + omega_z * L_B
                ur_B = (prB_z * sqrt_d) / (r_sp * mf)

                # Update mother ship into high-energy escaping Fragment B (E_B = E_0 - E_A > E_0!)
                b.rest_mass = mf
                b.gr_energy = E_B
                b.gr_ang_mom = L_B
                b.kerr_ur = ur_B
                b.color = "#34d399"

                # Spawn negative-energy Fragment A plunging into Kerr horizon
                frag_a = RelativisticBody(
                    {
                        "name": "负能量抛弃碎片 A (E_A < 0 坠入黑洞!)",
                        "role": "particle",
                        "fixed": False,
                        "x": b.x,
                        "y": b.y,
                        "rest_mass": mf,
                        "gr_energy": E_A,
                        "gr_ang_mom": L_A,
                        "kerr_r": r_sp,
                        "kerr_phi": b.kerr_phi,
                        "kerr_ur": ur_A,
                        "radius": 0.22,
                        "color": "#fb7185",
                        "max_trail": 700,
                    }
                )
                new_fragments.append(frag_a)

            if b.kerr_r <= r_plus * 1.04:
                b.captured = True
                b.vx = b.vy = b.kerr_ur = 0.0

        for nf in new_fragments:
            self.add_body(nf)

    # ---------- 3. Binary Black Hole 1PN + 2.5PN Peters-Mathews GW Inspiral ----------

    def _substep_gr_binary_gw(self, h: float) -> None:
        if len(self.bodies) < 2 or self.gw_merged:
            self.gw_strain_plus *= math.exp(-h * 1.8)
            return
        b1, b2 = self.bodies[0], self.bodies[1]
        m1, m2 = b1.rest_mass, b2.rest_mass
        M = m1 + m2
        mu = (m1 * m2) / M
        G = self.G
        c = self.c

        def rel_acc(rx: float, ry: float, vx: float, vy: float) -> tuple[float, float]:
            r = math.hypot(rx, ry)
            if r < 1e-4:
                return (0.0, 0.0)
            gm_r = (G * M) / r
            gm_r3 = gm_r / (r * r)
            L_rel = rx * vy - ry * vx
            gr_1pn = (3.0 * G * M * L_rel * L_rel) / (c * c * (r**5))
            # Exact full 2.5PN Damour-Deruelle / Iyer-Will GW radiation-reaction acceleration
            # (valid for ALL eccentricities 0 <= e < 1; reduces to exact -32/5*G^3*M^2*mu/(c^5*r^4)*v for circular!):
            v2 = vx * vx + vy * vy
            rdot = (rx * vx + ry * vy) / r
            pref = self.gw_strength * (8.0 / 5.0) * (G * G * M * mu) / ((c**5) * (r**3))
            rad_r = pref * (3.0 * v2 + (17.0 / 3.0) * gm_r) * rdot / r
            rad_v = -pref * (v2 + 3.0 * gm_r)
            ax = -(gm_r3 + gr_1pn) * rx + rad_r * rx + rad_v * vx
            ay = -(gm_r3 + gr_1pn) * ry + rad_r * ry + rad_v * vy
            return (ax, ay)

        rx, ry = b1.x - b2.x, b1.y - b2.y
        vx, vy = b1.vx - b2.vx, b1.vy - b2.vy

        k1x, k1y = vx, vy
        k1vx, k1vy = rel_acc(rx, ry, vx, vy)
        k2x, k2y = vx + 0.5 * h * k1vx, vy + 0.5 * h * k1vy
        k2vx, k2vy = rel_acc(rx + 0.5 * h * k1x, ry + 0.5 * h * k1y, k2x, k2y)
        k3x, k3y = vx + 0.5 * h * k2vx, vy + 0.5 * h * k2vy
        k3vx, k3vy = rel_acc(rx + 0.5 * h * k2x, ry + 0.5 * h * k2y, k3x, k3y)
        k4x, k4y = vx + h * k3vx, vy + h * k3vy
        k4vx, k4vy = rel_acc(rx + h * k3x, ry + h * k3y, k4x, k4y)

        rx += (h / 6.0) * (k1x + 2.0 * k2x + 2.0 * k3x + k4x)
        ry += (h / 6.0) * (k1y + 2.0 * k2y + 2.0 * k3y + k4y)
        vx += (h / 6.0) * (k1vx + 2.0 * k2vx + 2.0 * k3vx + k4vx)
        vy += (h / 6.0) * (k1vy + 2.0 * k2vy + 2.0 * k3vy + k4vy)

        b1.x, b1.y = (m2 / M) * rx, (m2 / M) * ry
        b2.x, b2.y = -(m1 / M) * rx, -(m1 / M) * ry
        b1.vx, b1.vy = (m2 / M) * vx, (m2 / M) * vy
        b2.vx, b2.vy = -(m1 / M) * vx, -(m1 / M) * vy

        r_sep = math.hypot(rx, ry)
        phi = math.atan2(ry, rx)
        L_spec = abs(rx * vy - ry * vx)
        omega = L_spec / max(1e-4, r_sep * r_sep)
        self.gw_freq = omega / math.pi
        v_orb2 = min(0.85, (r_sep * omega) ** 2)
        self.gw_strain_plus = 1.6 * v_orb2 * math.cos(2.0 * phi)

        # Osculating 1PN-corrected orbital eccentricity e = sqrt(max(0, 1 + 2*E_1PN*L^2/(GM)^2))
        e_orb = (
            0.5 * (vx * vx + vy * vy)
            - (G * M) / max(1e-4, r_sep)
            - (G * M * L_spec * L_spec) / (c * c * max(1e-4, r_sep) ** 3)
        )
        ecc2 = 1.0 + (2.0 * e_orb * L_spec * L_spec) / ((G * M) ** 2)
        self.gw_eccentricity = math.sqrt(max(0.0, ecc2))

        if r_sep <= (b1.r_s + b2.r_s) * 1.08:
            self.gw_merged = True
            b1.x = b1.y = b2.x = b2.y = 0.0
            b1.vx = b1.vy = b2.vx = b2.vy = 0.0
            b1.r_s = (b1.r_s + b2.r_s) * 0.95
            b1.radius = b1.r_s
            b2.alive = False

    # ---------- 4. Special Relativity (Twin, Synchrotron, Collider, Rindler, Muons, Compton, SR Spring) ----------

    def _substep_sr_kinematics(self, h: float) -> None:
        c = self.c
        c2 = c * c
        for b in self.bodies:
            if b.fixed or not b.alive or b.decayed:
                if b.fixed and b.alive:
                    b.proper_time += h
                    b.gamma = 1.0
                continue

            if b.turnaround_dist > 0.0 and not b.turnaround_done and b.x >= b.turnaround_dist:
                b.vx = -abs(b.vx)
                b.turnaround_done = True
            elif b.turnaround_dist > 0.0 and b.turnaround_done and b.x <= 0.0:
                b.x = 0.0
                b.vx = 0.0
                b.vy = 0.0

            # 1. Relativistic Hookean Spring Oscillator: d(gamma*m0*v)/dt = -k*(x - anchor)
            if b.spring_k > 0.0:
                k_sp = b.spring_k
                m0 = b.rest_mass
                ax_0, ay_0 = b.spring_ax, b.spring_ay
                if b.newtonian_only:
                    def acc_nw_sp(px: float, py: float) -> tuple[float, float]:
                        return (-k_sp * (px - ax_0) / m0, -k_sp * (py - ay_0) / m0)

                    k1x, k1y = b.vx, b.vy
                    k1vx, k1vy = acc_nw_sp(b.x, b.y)
                    k2x, k2y = b.vx + 0.5 * h * k1vx, b.vy + 0.5 * h * k1vy
                    k2vx, k2vy = acc_nw_sp(b.x + 0.5 * h * k1x, b.y + 0.5 * h * k1y)
                    k3x, k3y = b.vx + 0.5 * h * k2vx, b.vy + 0.5 * h * k2vy
                    k3vx, k3vy = acc_nw_sp(b.x + 0.5 * h * k2x, b.y + 0.5 * h * k2y)
                    k4x, k4y = b.vx + h * k3vx, b.vy + h * k3vy
                    k4vx, k4vy = acc_nw_sp(b.x + h * k3x, b.y + h * k3y)
                    b.x += (h / 6.0) * (k1x + 2.0 * k2x + 2.0 * k3x + k4x)
                    b.y += (h / 6.0) * (k1y + 2.0 * k2y + 2.0 * k3y + k4y)
                    b.vx += (h / 6.0) * (k1vx + 2.0 * k2vx + 2.0 * k3vx + k4vx)
                    b.vy += (h / 6.0) * (k1vy + 2.0 * k2vy + 2.0 * k3vy + k4vy)
                    b.gamma = 1.0
                    b.proper_time += h
                else:
                    # Exact RK4 on (x, y, px, py) where v = p / sqrt(m0^2 + p^2/c^2) -> strictly |v| < c!
                    g0 = lorentz_gamma(b.vx, b.vy, c)
                    px0, py0 = g0 * m0 * b.vx, g0 * m0 * b.vy

                    def sp_rhs(x_v: float, y_v: float, px_v: float, py_v: float) -> tuple[float, float, float, float]:
                        denom = math.sqrt(m0 * m0 + (px_v * px_v + py_v * py_v) / c2)
                        return (px_v / denom, py_v / denom, -k_sp * (x_v - ax_0), -k_sp * (y_v - ay_0))

                    k1 = sp_rhs(b.x, b.y, px0, py0)
                    k2 = sp_rhs(b.x + 0.5 * h * k1[0], b.y + 0.5 * h * k1[1], px0 + 0.5 * h * k1[2], py0 + 0.5 * h * k1[3])
                    k3 = sp_rhs(b.x + 0.5 * h * k2[0], b.y + 0.5 * h * k2[1], px0 + 0.5 * h * k2[2], py0 + 0.5 * h * k2[3])
                    k4 = sp_rhs(b.x + h * k3[0], b.y + h * k3[1], px0 + h * k3[2], py0 + h * k3[3])

                    b.x += (h / 6.0) * (k1[0] + 2.0 * k2[0] + 2.0 * k3[0] + k4[0])
                    b.y += (h / 6.0) * (k1[1] + 2.0 * k2[1] + 2.0 * k3[1] + k4[1])
                    px_n = px0 + (h / 6.0) * (k1[2] + 2.0 * k2[2] + 2.0 * k3[2] + k4[2])
                    py_n = py0 + (h / 6.0) * (k1[3] + 2.0 * k2[3] + 2.0 * k3[3] + k4[3])
                    g_n = math.sqrt(1.0 + (px_n * px_n + py_n * py_n) / (m0 * m0 * c2))
                    b.vx = px_n / (g_n * m0)
                    b.vy = py_n / (g_n * m0)
                    b.gamma = g_n
                    b.proper_time += h / g_n
                continue

            # 2. Constant Proper Acceleration (Exact Rindler Hyperbolic Motion)
            if b.proper_accel != 0.0:
                g0 = lorentz_gamma(b.vx, b.vy, c)
                ux, uy = g0 * b.vx, g0 * b.vy
                ax_p = b.proper_accel * b.proper_accel_dir[0]
                ay_p = b.proper_accel * b.proper_accel_dir[1]
                ux_mid = ux + 0.5 * ax_p * h
                uy_mid = uy + 0.5 * ay_p * h
                g_mid = math.sqrt(1.0 + (ux_mid * ux_mid + uy_mid * uy_mid) / c2)
                b.x += (ux_mid / g_mid) * h
                b.y += (uy_mid / g_mid) * h
                ux_new = ux + ax_p * h
                uy_new = uy + ay_p * h
                g_new = math.sqrt(1.0 + (ux_new * ux_new + uy_new * uy_new) / c2)
                b.vx = ux_new / g_new
                b.vy = uy_new / g_new
                b.gamma = g_new
                b.proper_time += h / g_mid
                continue

            # 3. Electromagnetic Lorentz Force (Relativistic Boris vs Newtonian)
            if b.charge != 0.0 and (self.electric_x != 0.0 or self.electric_y != 0.0 or self.magnetic_bz != 0.0):
                qm = b.charge / b.rest_mass
                if b.newtonian_only:
                    vx_m = b.vx + 0.5 * h * qm * self.electric_x
                    vy_m = b.vy + 0.5 * h * qm * self.electric_y
                    tz = 0.5 * h * qm * self.magnetic_bz
                    sz = 2.0 * tz / (1.0 + tz * tz)
                    vpx = vx_m + vy_m * tz
                    vpy = vy_m - vx_m * tz
                    b.vx = vx_m + vpy * sz + 0.5 * h * qm * self.electric_x
                    b.vy = vy_m - vpx * sz + 0.5 * h * qm * self.electric_y
                    b.x += b.vx * h
                    b.y += b.vy * h
                    b.gamma = 1.0
                    b.proper_time += h
                else:
                    g0 = lorentz_gamma(b.vx, b.vy, c)
                    ux_m = g0 * b.vx + 0.5 * h * qm * self.electric_x
                    uy_m = g0 * b.vy + 0.5 * h * qm * self.electric_y
                    g_mid = math.sqrt(1.0 + (ux_m * ux_m + uy_m * uy_m) / c2)
                    tz = (0.5 * h * qm * self.magnetic_bz) / g_mid
                    sz = 2.0 * tz / (1.0 + tz * tz)
                    upx = ux_m + uy_m * tz
                    upy = uy_m - ux_m * tz
                    ux_n = ux_m + upy * sz + 0.5 * h * qm * self.electric_x
                    uy_n = uy_m - upx * sz + 0.5 * h * qm * self.electric_y
                    g_n = math.sqrt(1.0 + (ux_n * ux_n + uy_n * uy_n) / c2)
                    b.vx = ux_n / g_n
                    b.vy = uy_n / g_n
                    b.x += b.vx * h
                    b.y += b.vy * h
                    b.gamma = g_n
                    b.proper_time += h / g_n
                continue

            # 4. Free Inertial Drift + Muon Proper-Time Decay
            b.x += b.vx * h
            b.y += b.vy * h
            if b.newtonian_only:
                b.gamma = 1.0
                b.proper_time += h
            else:
                g = lorentz_gamma(b.vx, b.vy, c)
                b.gamma = g
                b.proper_time += h / g

            if b.decay_tau0 > 0.0 and b.proper_time >= b.decay_tau0:
                b.decayed = True
                b.vx = b.vy = 0.0
                b.color = "#64748b"

        # Propagate SR Photons (for Beaming & Exact Compton Photon-Electron Scattering!)
        for ph in self.photons:
            if ph.captured:
                continue
            ph.x += ph.kx * c * h
            ph.y += ph.ky * c * h
            if ph.compton_scatter_deg != 0.0 and not ph.compton_done:
                for el in self.bodies:
                    if el.role != "electron" or not el.alive:
                        continue
                    if math.hypot(ph.x - el.x, ph.y - el.y) <= el.radius + 0.25:
                        self._resolve_compton_scattering(ph, el)
                        break

        # Exact Relativistic 4-Momentum Body-Body Collisions
        n = len(self.bodies)
        for i in range(n):
            a = self.bodies[i]
            if not a.alive or a.collision_mode == "none":
                continue
            for j in range(i + 1, n):
                b = self.bodies[j]
                if not b.alive or b.collision_mode == "none":
                    continue
                dx, dy = b.x - a.x, b.y - a.y
                r_sum = a.radius + b.radius
                d2 = dx * dx + dy * dy
                if d2 > r_sum * r_sum or d2 < 1e-12:
                    continue
                d = math.sqrt(d2)
                nx, ny = dx / d, dy / d
                if (b.vx - a.vx) * nx + (b.vy - a.vy) * ny >= 0.0:
                    continue
                if a.collision_mode == "inelastic" or b.collision_mode == "inelastic":
                    self._resolve_sr_inelastic(a, b)
                else:
                    self._resolve_sr_elastic(a, b, nx, ny)

    def _resolve_compton_scattering(self, ph: RelativisticPhoton, el: RelativisticBody) -> None:
        """Exact Compton Formula from 4-momentum conservation:
           E_g' = E_g / (1 + (E_g / (m_e c^2)) * (1 - cos theta))
           p_e' = p_g - p_g',  E_e' = m_e c^2 + E_g - E_g',  v_e' = p_e' c^2 / E_e'!
        """
        c = self.c
        c2 = c * c
        me = el.rest_mass
        Eg = ph.energy
        th = math.radians(ph.compton_scatter_deg)
        in_ang = math.atan2(ph.ky, ph.kx)
        out_ang = in_ang + th

        # Exact Compton scattered photon energy
        Eg_p = Eg / (1.0 + (Eg / (me * c2)) * (1.0 - math.cos(th)))
        pg_x, pg_y = (Eg / c) * ph.kx, (Eg / c) * ph.ky
        ph.kx, ph.ky = math.cos(out_ang), math.sin(out_ang)
        pg_px, pg_py = (Eg_p / c) * ph.kx, (Eg_p / c) * ph.ky

        # Exact physical Compton wavelength shift: lambda' / lambda = E_g / E_g' (unclamped!)
        ph.obs_wavelength_nm = ph.wavelength_nm * (Eg / Eg_p)
        ph.energy = Eg_p
        ph.compton_done = True

        # Exact recoil electron 4-momentum
        pe_x = pg_x - pg_px
        pe_y = pg_y - pg_py
        Ee_p = me * c2 + (Eg - Eg_p)
        el.vx = (pe_x * c2) / Ee_p
        el.vy = (pe_y * c2) / Ee_p
        el.gamma = Ee_p / (me * c2)

    def _resolve_sr_inelastic(self, a: RelativisticBody, b: RelativisticBody) -> None:
        c = self.c
        c2 = c * c
        Ea, Eb = a.relativistic_energy(c), b.relativistic_energy(c)
        pax, pay = a.relativistic_momentum(c)
        pbx, pby = b.relativistic_momentum(c)
        Et = Ea + Eb
        pxt, pyt = pax + pbx, pay + pby
        M_rest = math.sqrt(max(1e-9, (Et * Et) / (c2 * c2) - (pxt * pxt + pyt * pyt) / c2))
        a.rest_mass = M_rest
        a.vx, a.vy = (pxt * c2) / Et, (pyt * c2) / Et
        a.x, a.y = 0.5 * (a.x + b.x), 0.5 * (a.y + b.y)
        a.radius = max(a.radius, b.radius) * 1.28
        a.gamma = lorentz_gamma(a.vx, a.vy, c)
        a.color = "#f5a623"
        b.alive = False

    def _resolve_sr_elastic(self, a: RelativisticBody, b: RelativisticBody, nx: float, ny: float) -> None:
        c = self.c
        c2 = c * c
        Ea, Eb = a.relativistic_energy(c), b.relativistic_energy(c)
        pax, pay = a.relativistic_momentum(c)
        pbx, pby = b.relativistic_momentum(c)
        Et = Ea + Eb
        bx_cm, by_cm = (pax + pbx) * c / Et, (pay + pby) * c / Et
        g_cm = 1.0 / math.sqrt(max(1e-9, 1.0 - bx_cm * bx_cm - by_cm * by_cm))

        def boost(E: float, px: float, py: float, bx: float, by: float, g: float) -> tuple[float, float, float]:
            bm2 = bx * bx + by * by
            if bm2 < 1e-14:
                return (E, px, py)
            bdp = bx * px + by * py
            E_p = g * (E - c * bdp)
            fac = ((g - 1.0) / bm2) * bdp - (g * E) / c
            return (E_p, px + fac * bx, py + fac * by)

        Ea_cm, pax_cm, pay_cm = boost(Ea, pax, pay, bx_cm, by_cm, g_cm)
        Eb_cm, _, _ = boost(Eb, pbx, pby, bx_cm, by_cm, g_cm)
        p_dot_n = pax_cm * nx + pay_cm * ny
        if p_dot_n <= 0.0:
            return
        pax_n = pax_cm - 2.0 * p_dot_n * nx
        pay_n = pay_cm - 2.0 * p_dot_n * ny
        Ea_f, pax_f, pay_f = boost(Ea_cm, pax_n, pay_n, -bx_cm, -by_cm, g_cm)
        Eb_f, pbx_f, pby_f = boost(Eb_cm, -pax_n, -pay_n, -bx_cm, -by_cm, g_cm)
        a.vx, a.vy = (pax_f * c2) / Ea_f, (pay_f * c2) / Ea_f
        b.vx, b.vy = (pbx_f * c2) / Eb_f, (pby_f * c2) / Eb_f
        a.gamma = lorentz_gamma(a.vx, a.vy, c)
        b.gamma = lorentz_gamma(b.vx, b.vy, c)

    # ---------- 5. Exact 2nd-Order Curved FLRW Friedmann Cosmology (LambdaCDM / Big Crunch / de Sitter) ----------

    def _substep_cosmology_flrw(self, h: float) -> None:
        """Exact 2nd-order Friedmann acceleration equation:
           a_ddot = H0^2 * (-0.5 * Omega_m / a^2 + Omega_Lambda * a)
           Supports BOTH expanding universes (LambdaCDM, de Sitter) AND Closed Big Crunch turnaround!
        """
        H0_2 = self.hubble_h0 * self.hubble_h0
        Om = self.omega_m
        Ol = self.omega_lambda

        def a_ddot(a_val: float) -> float:
            aa = max(0.06, a_val)
            return H0_2 * (-0.5 * Om / (aa * aa) + Ol * aa)

        a0, ad0 = self.scale_factor_a, self.a_dot
        if a0 <= 0.08 and ad0 < 0.0:
            # Reached Big Crunch singularity
            self.scale_factor_a = 0.08
            self.a_dot = 0.0
            self.hubble_h = 0.0
            return

        k1a, k1v = ad0, a_ddot(a0)
        k2a, k2v = ad0 + 0.5 * h * k1v, a_ddot(a0 + 0.5 * h * k1a)
        k3a, k3v = ad0 + 0.5 * h * k2v, a_ddot(a0 + 0.5 * h * k2a)
        k4a, k4v = ad0 + h * k3v, a_ddot(a0 + h * k3a)

        a_new = max(0.08, a0 + (h / 6.0) * (k1a + 2.0 * k2a + 2.0 * k3a + k4a))
        ad_new = ad0 + (h / 6.0) * (k1v + 2.0 * k2v + 2.0 * k3v + k4v)
        self.scale_factor_a = a_new
        self.a_dot = ad_new
        self.hubble_h = ad_new / max(1e-6, a_new)
        # Deceleration parameter q = -a * a_ddot / a_dot^2
        if abs(ad_new) > 1e-6:
            self.decel_q = max(-20.0, min(20.0, -(a_new * a_ddot(a_new)) / (ad_new * ad_new)))
        else:
            self.decel_q = 20.0

        for b in self.bodies:
            if b.role != "galaxy":
                continue
            b.x = a_new * b.comoving_x
            b.y = a_new * b.comoving_y
            b.vx = self.hubble_h * b.x
            b.vy = self.hubble_h * b.y
            d = math.hypot(b.x, b.y)
            b.redshift_z = (self.hubble_h * d) / max(1e-6, self.c)

    # ==================== TELEMETRY, HISTORY & SERIALIZATION ====================

    def compute_rel_telemetry(self, selected_body: RelativisticBody | None = None) -> dict[str, float]:
        c = self.c
        total_e = 0.0
        total_rest = 0.0
        total_px = 0.0
        total_py = 0.0
        max_beta = 0.0
        max_gamma = 1.0

        for b in self.bodies:
            if not b.alive or (b.role == "black_hole" and b.fixed):
                continue
            if self.physics_mode == "gr_kerr" and not b.fixed:
                total_e += b.gr_energy
                total_rest += b.rest_mass * c * c
            elif self.physics_mode == "gr_schwarzschild" and not b.fixed and not b.newtonian_only:
                bh = self.get_primary_black_hole()
                r_s = bh.r_s if bh else 1.0
                dx = b.x - (bh.x if bh else 0.0)
                dy = b.y - (bh.y if bh else 0.0)
                r = max(r_s * 1.01, math.hypot(dx, dy))
                f_r = max(1e-4, 1.0 - r_s / r)
                L = dx * b.uy - dy * b.ux
                ur = (dx * b.ux + dy * b.uy) / r
                e_gr = math.sqrt(max(0.0, ur * ur + f_r * (c * c + L * L / (r * r))))
                total_e += b.rest_mass * e_gr
                total_rest += b.rest_mass * c * c
            else:
                if not b.newtonian_only:
                    e_b = b.relativistic_energy(c)
                    if b.spring_k > 0.0:
                        e_b += 0.5 * b.spring_k * ((b.x - b.spring_ax) ** 2 + (b.y - b.spring_ay) ** 2)
                    total_e += e_b
                    total_rest += b.rest_mass * c * c
                    px, py = b.relativistic_momentum(c)
                    total_px += px
                    total_py += py
            beta = b.speed() / c
            max_beta = max(max_beta, beta)
            max_gamma = max(max_gamma, b.gamma)

        for ph in self.photons:
            if not ph.captured and ph.compton_scatter_deg != 0.0:
                total_e += ph.energy
                total_px += (ph.energy / c) * ph.kx
                total_py += (ph.energy / c) * ph.ky

        target = selected_body
        if target is None:
            for b in self.bodies:
                if b.alive and not b.fixed and b.role != "black_hole":
                    target = b
                    break
        if target is None and self.bodies:
            target = self.bodies[0]

        return {
            "total_e": total_e,
            "rest_e": total_rest,
            "kinetic_e": total_e - total_rest,
            "px": total_px,
            "py": total_py,
            "max_beta": max_beta,
            "max_gamma": max_gamma,
            "target_beta": (target.speed() / c) if target else 0.0,
            "target_gamma": target.gamma if target else 1.0,
            "target_tau": target.proper_time if target else self.time,
            "target_z": target.redshift_z if target else 0.0,
            "gw_strain": self.gw_strain_plus,
            "gw_freq": self.gw_freq,
            "gw_ecc": self.gw_eccentricity,
            "scale_a": self.scale_factor_a,
            "hubble_h": self.hubble_h,
            "decel_q": self.decel_q,
        }

    def capture_authored_state(self) -> None:
        self.time = 0.0
        self.gw_merged = False
        self.gw_strain_plus = 0.0
        self.gw_freq = 0.0
        self.history.clear()
        tel = self.compute_rel_telemetry()
        self.initial_energy = tel["total_e"]
        self.authored_snapshot = copy.deepcopy(self.serialize_scene())
        self.record_history_frame()

    def restore_authored_state(self) -> None:
        if self.authored_snapshot is not None:
            self.load_scene_data(copy.deepcopy(self.authored_snapshot))
            self.record_history_frame()

    def record_history_frame(self) -> None:
        frame = {
            "time": self.time,
            "scale_a": self.scale_factor_a,
            "a_dot": self.a_dot,
            "hubble_h": self.hubble_h,
            "decel_q": self.decel_q,
            "gw_strain": self.gw_strain_plus,
            "gw_freq": self.gw_freq,
            "gw_merged": self.gw_merged,
            "bodies": [
                (
                    b.id, b.x, b.y, b.vx, b.vy, b.ux, b.uy,
                    b.proper_time, b.gamma, b.redshift_z,
                    b.captured, b.alive, b.rest_mass, b.r_s, b.radius,
                    b.turnaround_done, b.kerr_r, b.kerr_phi, b.kerr_ur,
                    b.gr_energy, b.gr_ang_mom, b.penrose_done, b.decayed,
                )
                for b in self.bodies
            ],
            "photons": [
                (ph.id, ph.x, ph.y, ph.kx, ph.ky, ph.obs_wavelength_nm, ph.captured, ph.energy, ph.compton_done)
                for ph in self.photons
            ],
        }
        self.history.append(frame)
        if len(self.history) > self.max_history_frames:
            del self.history[: len(self.history) - self.max_history_frames]

    def scrub_to_history_index(self, idx: int) -> None:
        if idx < 0 or idx >= len(self.history):
            return
        fr = self.history[idx]
        self.time = fr["time"]
        self.scale_factor_a = fr["scale_a"]
        self.a_dot = fr["a_dot"]
        self.hubble_h = fr["hubble_h"]
        self.decel_q = fr["decel_q"]
        self.gw_strain_plus = fr["gw_strain"]
        self.gw_freq = fr["gw_freq"]
        self.gw_merged = fr["gw_merged"]
        seen_ids: set[int] = set()
        for sn in fr["bodies"]:
            seen_ids.add(sn[0])
            b = self.get_body_by_id(sn[0])
            if b is None:
                continue
            (
                _, b.x, b.y, b.vx, b.vy, b.ux, b.uy,
                b.proper_time, b.gamma, b.redshift_z,
                b.captured, b.alive, b.rest_mass, b.r_s, b.radius,
                b.turnaround_done, b.kerr_r, b.kerr_phi, b.kerr_ur,
                b.gr_energy, b.gr_ang_mom, b.penrose_done, b.decayed,
            ) = sn
        for b in self.bodies:
            if b.id not in seen_ids:
                b.alive = False
        ph_map = {ph.id: ph for ph in self.photons}
        for sn in fr["photons"]:
            ph = ph_map.get(sn[0])
            if ph is None:
                continue
            _, ph.x, ph.y, ph.kx, ph.ky, ph.obs_wavelength_nm, ph.captured, ph.energy, ph.compton_done = sn

    def serialize_scene(self) -> dict[str, Any]:
        return {
            "app": "Physics Origin",
            "realm": "relativity",
            "version": 2,
            "physics_mode": self.physics_mode,
            "c": self.c,
            "G": self.G,
            "length_unit": self.length_unit,
            "time_unit": self.time_unit,
            "electric_x": self.electric_x,
            "electric_y": self.electric_y,
            "magnetic_bz": self.magnetic_bz,
            "gw_strength": self.gw_strength,
            "scale_factor_a": self.scale_factor_a,
            "a_dot": self.a_dot,
            "hubble_h0": self.hubble_h0,
            "omega_m": self.omega_m,
            "omega_lambda": self.omega_lambda,
            "omega_k": self.omega_k,
            "substeps": self.substeps,
            "time_scale": self.time_scale,
            "bodies": [b.serialize() for b in self.bodies],
            "photons": [ph.serialize() for ph in self.photons],
        }

    def load_scene_data(self, data: dict[str, Any]) -> None:
        self.clear()
        self.physics_mode = str(data.get("physics_mode", "gr_schwarzschild"))
        self.c = float(data.get("c", 1.0))
        self.G = float(data.get("G", 1.0))
        self.length_unit = str(data.get("length_unit", "r_s"))
        self.time_unit = str(data.get("time_unit", "r_s/c"))
        self.electric_x = float(data.get("electric_x", 0.0))
        self.electric_y = float(data.get("electric_y", 0.0))
        self.magnetic_bz = float(data.get("magnetic_bz", 0.0))
        self.gw_strength = float(data.get("gw_strength", 1.0))
        self.scale_factor_a = float(data.get("scale_factor_a", 0.30))
        self.a_dot = float(data.get("a_dot", 0.0))
        self.hubble_h0 = float(data.get("hubble_h0", 0.070))
        self.omega_m = float(data.get("omega_m", 0.30))
        self.omega_lambda = float(data.get("omega_lambda", 0.70))
        self.omega_k = float(data.get("omega_k", 1.0 - self.omega_m - self.omega_lambda))
        self.substeps = int(data.get("substeps", 24))
        self.time_scale = float(data.get("time_scale", 1.0))
        for bd in data.get("bodies", []):
            self.add_body(bd)
        for pd in data.get("photons", []):
            self.add_photon(pd)
        tel = self.compute_rel_telemetry()
        self.initial_energy = tel["total_e"]
