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
    if b2 >= 1.0:
        b2 = 1.0 - 1e-15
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
        "ux",  # 4-velocity spatial part u^x = dx/d_tau (SR momentum per mass, GR geodesics)
        "uy",  # 4-velocity spatial part u^y = dy/d_tau
        "rest_mass",
        "r_s",  # Schwarzschild radius 2M (for black holes)
        "spin_a",  # Kerr dimensionless spin a* in (-1, 1); actual a = spin_a * M
        "radius",
        "charge",
        "force_x",  # constant applied force in the lab (SR) or local ZAMO frame (GR)
        "force_y",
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
        "turnaround_origin",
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
        self.force_x: float = float(o.get("force_x", 0.0))
        self.force_y: float = float(o.get("force_y", 0.0))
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
        self.turnaround_origin = tuple(o.get("turnaround_origin", (self.x, self.y)))
        self.turnaround_done: bool = bool(o.get("turnaround_done", False))
        self.cruise_beta: float = float(o.get("cruise_beta", 0.0))
        self.comoving_x: float = float(o.get("comoving_x", self.x))
        self.comoving_y: float = float(o.get("comoving_y", self.y))
        self.trail: list[tuple[float, float]] = [(self.x, self.y)] if not self.fixed else []
        self.max_trail: int = max(2, int(o.get("max_trail", 700)))
        self.alive: bool = bool(o.get("alive", True))
        self._zh_name: str | None = None
        self._en_name: str | None = None

    def speed(self) -> float:
        return math.hypot(self.vx, self.vy)

    def can_apply_force(self) -> bool:
        """Only live, freely moving massive probes accept external forces."""
        return (
            self.alive and not self.fixed and not self.captured and not self.decayed
            and self.role not in ("black_hole", "galaxy")
        )

    def applied_force_per_mass(self) -> tuple[float, float] | None:
        """Sum the explicit force and the legacy constant thrust per unit mass."""
        if not (self.force_x or self.force_y or self.proper_accel) or not self.can_apply_force():
            return None
        return (
            self.force_x / self.rest_mass + self.proper_accel * self.proper_accel_dir[0],
            self.force_y / self.rest_mass + self.proper_accel * self.proper_accel_dir[1],
        )

    @staticmethod
    def _sr_screen_velocity(ux: float, uy: float, gamma: float, c: float) -> tuple[float, float]:
        vx, vy = ux / gamma, uy / gamma
        # For γ ≳ 10⁸ the exact velocity may round to c. Keep only the
        # displayed velocity inside the light cone, preserving p/m and γ.
        if gamma > 1e7 and math.hypot(vx, vy) >= c:
            scale = (c - 2.0 * math.ulp(c)) / math.hypot(vx, vy)
            vx, vy = vx * scale, vy * scale
        return vx, vy

    def _sr_state(self, c: float) -> tuple[float, float, float]:
        """Return (p_x/m, p_y/m, γ), accepting edited velocities and old scene files."""
        if self.newtonian_only:
            return self.vx, self.vy, 1.0
        # Older files may contain GR quantities or stale u after an edit.
        # Use stored SR momentum only if it generates the current v and γ.
        g = math.hypot(1.0, self.ux / c, self.uy / c)
        if g == self.gamma and self._sr_screen_velocity(self.ux, self.uy, g, c) == (self.vx, self.vy):
            return self.ux, self.uy, g
        g = lorentz_gamma(self.vx, self.vy, c)
        return g * self.vx, g * self.vy, g

    def _set_sr_momentum_per_mass(self, ux: float, uy: float, c: float) -> None:
        self.ux, self.uy = ux, uy
        if self.newtonian_only:
            self.gamma = 1.0
            self.vx, self.vy = ux, uy
            return
        self.gamma = math.hypot(1.0, ux / c, uy / c)
        self.vx, self.vy = self._sr_screen_velocity(ux, uy, self.gamma, c)

    def relativistic_energy(self, c: float = 1.0) -> float:
        if self.newtonian_only:
            return self.rest_mass * c * c + 0.5 * self.rest_mass * (self.vx * self.vx + self.vy * self.vy)
        _, _, g = self._sr_state(c)
        return g * self.rest_mass * c * c

    def relativistic_momentum(self, c: float = 1.0) -> tuple[float, float]:
        ux, uy, _ = self._sr_state(c)
        return self.rest_mass * ux, self.rest_mass * uy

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
            "force_x": self.force_x,
            "force_y": self.force_y,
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
            "turnaround_origin": list(self.turnaround_origin),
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
        # A saved GR ray carries an affine tangent, not just a unit direction.
        km = 1.0 if "id" in o else math.hypot(kx, ky)
        if km == 0.0:
            kx, ky, km = 1.0, 0.0, 1.0
        self.kx: float = kx / km
        self.ky: float = ky / km
        # A scattered ray may carry far less energy than the editor's input minimum.
        energy = float(o.get("energy", 1.0))
        self.energy = energy if energy > 0.0 else 1e-4
        self.b_impact: float = float(o.get("b_impact", abs(self.x * self.ky - self.y * self.kx)))
        self.emit_r: float = float(o.get("emit_r", math.hypot(self.x, self.y)))
        self.wavelength_nm: float = float(o.get("wavelength_nm", 450.0))
        self.obs_wavelength_nm = float(o.get("obs_wavelength_nm", self.wavelength_nm))
        self.shapiro_delay_active: bool = bool(o.get("shapiro_delay_active", False))
        self.flat_reference: bool = bool(o.get("flat_reference", False))
        self.compton_scatter_deg: float = float(o.get("compton_scatter_deg", 0.0))
        self.compton_done: bool = bool(o.get("compton_done", False))
        self.color: str = str(o.get("color") or "#fde047")
        self.captured: bool = bool(o.get("captured", False))
        self.trail: list[tuple[float, float]] = [(self.x, self.y)]
        self.max_trail: int = max(2, int(o.get("max_trail", 900)))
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
        self._future_bodies: dict[int, RelativisticBody] = {}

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
        self.history_index = -1
        self.authored_snapshot: dict[str, Any] | None = None
        self.initial_energy: float = 0.0

    def clear(self) -> None:
        self.bodies.clear()
        self.photons.clear()
        self._body_map.clear()
        self._future_bodies.clear()
        self.history.clear()
        self.history_index = -1
        self.authored_snapshot = None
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
        # Saved scenes carry IDs and the full integrator state. A new object
        # instead supplies either screen velocity, proper velocity or Kerr E,L.
        if isinstance(opts, dict) and not opts.get("id"):
            mode = self.effective_physics_mode()
            if b.role == "galaxy" and self.scale_factor_a > 0.0:
                b.comoving_x = float(opts.get("comoving_x", b.x / self.scale_factor_a))
                b.comoving_y = float(opts.get("comoving_y", b.y / self.scale_factor_a))
            if mode in ("gr_schwarzschild", "gr_kerr"):
                bh = self.get_primary_black_hole()
                if bh and mode == "gr_kerr" and "kerr_r" in opts and b.kerr_r > bh.r_s * 0.5:
                    self._kerr_velocity(b, 0.5 * bh.r_s, 0.5 * bh.r_s * bh.spin_a)
                elif bh and mode == "gr_schwarzschild" and ("ux" in opts or "uy" in opts) and not b.newtonian_only:
                    self._schwarzschild_velocity(b, bh)
                else:
                    self.sync_gr_state_from_cartesian(b)
        return b

    def add_photon(self, opts: dict[str, Any] | RelativisticPhoton) -> RelativisticPhoton:
        ph = opts if isinstance(opts, RelativisticPhoton) else RelativisticPhoton(opts)
        self.photons.append(ph)
        if isinstance(opts, dict) and not opts.get("id") and "emit_r" not in opts:
            self.sync_gr_state_from_cartesian(ph)
        return ph

    def get_body_by_id(self, bid: int | None) -> RelativisticBody | None:
        if bid is None:
            return None
        return self._body_map.get(bid)

    def get_photon_by_id(self, pid: int | None) -> RelativisticPhoton | None:
        if pid is None:
            return None
        for ph in self.photons:
            if ph.id == pid:
                return ph
        return None

    def get_primary_black_hole(self) -> RelativisticBody | None:
        for b in self.bodies:
            if b.alive and b.role == "black_hole" and b.r_s > 0.0:
                return b
        return None

    def effective_physics_mode(self) -> str:
        """Resolve 'auto' unified sandbox mode dynamically from what the user built on canvas."""
        if self.physics_mode != "auto":
            return self.physics_mode
        if any(b.alive and b.role == "galaxy" for b in self.bodies):
            return "cosmology_flrw"
        dyn_bhs = [b for b in self.bodies if b.alive and b.role == "black_hole" and not b.fixed and b.r_s > 0.0]
        if len(dyn_bhs) >= 2 or (self.gw_merged and len(dyn_bhs) == 1):
            return "gr_binary_gw"
        bhs = [b for b in self.bodies if b.alive and b.role == "black_hole" and b.r_s > 0.0]
        if any(abs(bh.spin_a) > 1e-4 for bh in bhs):
            return "gr_kerr"
        if bhs:
            return "gr_schwarzschild"
        return "sr_kinematics"

    @staticmethod
    def _kerr_frame(r: float, M: float, a: float) -> tuple[float, float, float, float]:
        """Lapse, angular shift, sqrt(g_rr), sqrt(g_phi_phi) in the equatorial plane."""
        delta = max(1e-16, r * r - 2.0 * M * r + a * a)
        gpp = r * r + a * a + 2.0 * M * a * a / r
        return math.sqrt(delta / gpp), 2.0 * M * a / (r * gpp), r / math.sqrt(delta), math.sqrt(gpp)

    def circular_orbit_velocity(
        self, x: float, y: float, clockwise: bool = False
    ) -> tuple[float, float] | None:
        """Coordinate velocity of a timelike equatorial circular orbit, including unstable orbits."""
        mode = self.effective_physics_mode()
        bh = self.get_primary_black_hole()
        if bh is None or mode not in ("gr_schwarzschild", "gr_kerr"):
            return None
        dx, dy = x - bh.x, y - bh.y
        r = math.hypot(dx, dy)
        M = 0.5 * bh.r_s
        a = M * bh.spin_a if mode == "gr_kerr" else 0.0
        sign = -1.0 if clockwise else 1.0
        # A massive circular orbit must lie outside the corresponding light ring.
        if r <= M or (r - 3.0 * M) * math.sqrt(r) + 2.0 * sign * a * math.sqrt(M) <= 1e-12:
            return None
        omega = sign * self.c / (math.sqrt(r**3 / M) + sign * a)
        return -dy * omega, dx * omega

    def _project_gr_velocity(
        self, dx: float, dy: float, vx: float, vy: float, M: float, a: float
    ) -> tuple[float, float, float, float, float, float, float] | None:
        """Project screen velocity into the local light cone, returning velocity and geodesic data."""
        r = math.hypot(dx, dy)
        horizon = M + math.sqrt(max(0.0, M * M - a * a))
        if r <= horizon * 1.001:
            return None  # Captured on the first substep, never moved out to a synthetic radius.
        cp, sp = dx / r, dy / r
        # The editor and arrows use dx/dt, dy/dt. Transform into the
        # locally non-rotating frame before checking the light cone.
        lapse, omega, radial, azimuthal = self._kerr_frame(r, M, a)
        vr = (vx * cp + vy * sp) / self.c
        w = (vy * cp - vx * sp) / (r * self.c)
        vr_local = radial * vr / lapse
        vt_local = azimuthal * (w - omega) / lapse
        speed = math.hypot(vr_local, vt_local)
        if speed >= 1.0:
            scale = 0.999 / speed
            vr_local *= scale
            vt_local *= scale
            vr = vr_local * lapse / radial
            w = omega + vt_local * lapse / azimuthal
            vx = self.c * (vr * cp - r * w * sp)
            vy = self.c * (vr * sp + r * w * cp)
        gamma_local = 1.0 / math.sqrt(max(1e-15, 1.0 - vr_local**2 - vt_local**2))
        gamma = gamma_local / lapse
        ang_mom = gamma_local * vt_local * azimuthal
        energy = gamma_local * lapse + omega * ang_mom
        return vx, vy, gamma, energy, ang_mom, 1.0 / lapse - 1.0, vr * gamma

    def constrain_gr_velocity(self, x: float, y: float, vx: float, vy: float) -> tuple[float, float]:
        """Preview the launch velocity without mutating the world or allocating object IDs."""
        mode = self.effective_physics_mode()
        bh = self.get_primary_black_hole()
        if bh is None or mode not in ("gr_schwarzschild", "gr_kerr"):
            return vx, vy
        M = 0.5 * bh.r_s
        a = M * bh.spin_a if mode == "gr_kerr" else 0.0
        state = self._project_gr_velocity(x - bh.x, y - bh.y, vx, vy, M, a)
        return (vx, vy) if state is None else (state[0], state[1])

    def sync_gr_state_from_cartesian(
        self, obj: RelativisticBody | RelativisticPhoton | None = None
    ) -> None:
        """Rebuild geodesic data after editing. Moving the source changes every relative coordinate."""
        mode = self.effective_physics_mode()
        bh = self.get_primary_black_hole()
        if bh is None or mode not in ("gr_schwarzschild", "gr_kerr"):
            return
        M = 0.5 * bh.r_s
        a = M * bh.spin_a if mode == "gr_kerr" else 0.0
        all_objects = obj is None or isinstance(obj, RelativisticBody) and obj.role == "black_hole"
        for b in (*self.bodies, *self.photons) if all_objects else (obj,):
            if b.captured and all_objects:
                continue
            dx, dy = b.x - bh.x, b.y - bh.y
            r = math.hypot(dx, dy)
            if isinstance(b, RelativisticPhoton):
                b.emit_r = r
                b.b_impact = abs(dx * b.ky - dy * b.kx)
                b.obs_wavelength_nm = b.wavelength_nm
                b.captured = False
                continue
            if b.role == "black_hole" or not b.alive or b.newtonian_only:
                continue
            b.captured = False
            if b.fixed:
                self._static_clock(b, r, bh.r_s, 0.0)
                continue
            state = self._project_gr_velocity(dx, dy, b.vx, b.vy, M, a)
            if state is None:
                continue
            b.vx, b.vy, b.gamma, energy, ang_mom, b.redshift_z, b.kerr_ur = state
            b.ux, b.uy = b.vx * b.gamma, b.vy * b.gamma
            b.gr_ang_mom = b.rest_mass * ang_mom
            b.gr_energy = b.rest_mass * energy
            b.kerr_r, b.kerr_phi = r, math.atan2(dy, dx)

    def init_kerr_state_from_cartesian(self, b: RelativisticBody) -> None:
        self.sync_gr_state_from_cartesian(b)

    def sync_all_kerr_bodies_from_cartesian(self) -> None:
        self.sync_gr_state_from_cartesian()

    @staticmethod
    def _static_clock(b: RelativisticBody, r: float, r_s: float, h: float) -> None:
        # No static observer exists at or inside the equatorial static limit.
        if r <= r_s:
            return
        rate = math.sqrt(1.0 - r_s / r)
        b.proper_time += rate * h
        b.gamma = 1.0 / rate
        b.redshift_z = b.gamma - 1.0

    def _schwarzschild_velocity(self, b: RelativisticBody, bh: RelativisticBody) -> None:
        """Refresh screen velocity and readouts from the spatial four-velocity."""
        dx, dy = b.x - bh.x, b.y - bh.y
        r = math.hypot(dx, dy)
        if r <= bh.r_s * 1.001:
            return
        f = 1.0 - bh.r_s / r
        L = (dx * b.uy - dy * b.ux) / self.c
        ur = (dx * b.ux + dy * b.uy) / (r * self.c)
        energy = math.sqrt(ur**2 + f * (1.0 + (L / r)**2))
        b.gamma = energy / f
        b.redshift_z = 1.0 / math.sqrt(f) - 1.0
        b.vx, b.vy = b.ux / b.gamma, b.uy / b.gamma
        b.gr_energy, b.gr_ang_mom = b.rest_mass * energy, b.rest_mass * L

    def _kerr_velocity(self, b: RelativisticBody, M: float, a: float) -> None:
        lapse, omega, _, azimuthal = self._kerr_frame(b.kerr_r, M, a)
        b.gamma = (b.gr_energy - omega * b.gr_ang_mom) / (b.rest_mass * lapse**2)
        b.redshift_z = 1.0 / lapse - 1.0
        uphi = omega * b.gamma + b.gr_ang_mom / (b.rest_mass * azimuthal**2)
        cp, sp = math.cos(b.kerr_phi), math.sin(b.kerr_phi)
        b.ux = self.c * (b.kerr_ur * cp - b.kerr_r * uphi * sp)
        b.uy = self.c * (b.kerr_ur * sp + b.kerr_r * uphi * cp)
        b.vx, b.vy = b.ux / b.gamma, b.uy / b.gamma

    # ==================== STEP DISPATCH ====================

    def binary_pair(self) -> tuple[RelativisticBody, RelativisticBody] | None:
        bodies = [b for b in self.bodies if b.alive]
        if len(bodies) != 2 or self.photons or any(b.role != "black_hole" for b in bodies):
            return None
        return bodies[0], bodies[1]

    def circular_binary_speed(self) -> float | None:
        """Relative circular speed in the conservative part of the binary model."""
        pair = self.binary_pair()
        if not pair:
            return None
        a, b = pair
        r = math.hypot(b.x - a.x, b.y - a.y)
        gm = self.G * (a.rest_mass + b.rest_mass)
        if r <= max(1.08 * (a.r_s + b.r_s), 4.0 * gm / self.c**2):
            return None
        return math.sqrt(gm / (r - 3.0 * gm / self.c**2))

    def set_circular_binary(self) -> None:
        pair = self.binary_pair()
        speed = self.circular_binary_speed()
        if pair is None or speed is None:
            return
        a, b = pair
        dx, dy = b.x - a.x, b.y - a.y
        rate = speed / (math.hypot(dx, dy) * (a.rest_mass + b.rest_mass))
        for body, mass in ((a, -b.rest_mass), (b, a.rest_mass)):
            body.fixed = False
            body.vx, body.vy = -dy * rate * mass, dx * rate * mass
        if self.physics_mode != "auto":
            self.physics_mode = "gr_binary_gw"
        self.gw_merged = False
        self.gw_eccentricity = self.gw_strain_plus = 0.0
        self.gw_freq = speed / (math.pi * math.hypot(dx, dy))

    def scene_issue(self) -> str | None:
        """Report incomplete or incompatible setups without discarding the user's work."""
        mode = self.effective_physics_mode()
        bodies = [b for b in self.bodies if b.alive]
        holes = [b for b in bodies if b.role == "black_hole"]
        if mode == "cosmology_flrw":
            if self.photons or any(b.role != "galaxy" for b in bodies):
                return "galaxies_only"
            if self.cosmology_finished():
                return "cosmo_limit"
        elif any(b.role == "galaxy" for b in bodies):
            return "wrong_galaxy"
        elif mode == "gr_binary_gw":
            required = 1 if self.gw_merged else 2
            if self.photons or len(bodies) != required or len(holes) != required or any(b.fixed for b in holes):
                return "binary_only"
        elif mode in ("gr_schwarzschild", "gr_kerr"):
            if self.binary_pair():
                return "setup_binary"
            if len(holes) != 1 or not holes[0].fixed or holes[0].r_s <= 0:
                return "single_bh"
            bh = holes[0]
            for b in bodies:
                if b is bh:
                    continue
                if b.fixed and math.hypot(b.x - bh.x, b.y - bh.y) <= bh.r_s:
                    return "static_limit"
                if b.newtonian_only and mode == "gr_kerr":
                    return "kerr_newton"
                if not b.fixed and (b.spring_k or b.decay_tau0 or b.collision_mode != "none" or b.turnaround_dist):
                    return "sr_only"
        elif mode == "sr_kinematics" and holes:
            return "no_bh"
        if not bodies and not self.photons:
            return "empty"
        return None

    def step(self, dt_visual: float) -> None:
        dt = dt_visual * self.time_scale
        if dt <= 0.0:
            return
        # Continuing from the playhead creates a new branch. Discard future
        # split products as well as the samples that described them.
        if self.history_index + 1 < len(self.history):
            del self.history[self.history_index + 1:]
            self._future_bodies.clear()
        n_sub = max(4, self.substeps)
        mode = self.effective_physics_mode()
        if mode in ("gr_schwarzschild", "gr_kerr"):
            bh = self.get_primary_black_hole()
            if bh:
                n_sub = max(n_sub, math.ceil(self.c * dt / (0.08 * bh.r_s)))
        h = dt / n_sub

        if mode == "gr_schwarzschild":
            for _ in range(n_sub):
                self._substep_gr_schwarzschild(h)
        elif mode == "gr_kerr":
            for _ in range(n_sub):
                self._substep_gr_kerr(h)
        elif mode == "gr_binary_gw":
            for _ in range(n_sub):
                self._substep_gr_binary_gw(h)
        elif mode == "sr_kinematics":
            for _ in range(n_sub):
                self._substep_sr_kinematics(h)
        elif mode == "cosmology_flrw":
            for _ in range(n_sub):
                self._substep_cosmology_flrw(h)
            self._update_cosmology_outputs()

        self.time += dt

        cap = max(80, self.max_trail_length)
        for b in self.bodies:
            if not b.fixed and b.alive and not b.captured and not b.decayed and b.role != "galaxy":
                if not b.trail or math.hypot(b.x - b.trail[-1][0], b.y - b.trail[-1][1]) > 0.03:
                    b.trail.append((b.x, b.y))
                    limit = min(cap, max(2, b.max_trail))
                    if len(b.trail) > limit:
                        del b.trail[:-limit]
        for ph in self.photons:
            if not ph.captured:
                if not ph.trail or math.hypot(ph.x - ph.trail[-1][0], ph.y - ph.trail[-1][1]) > 0.04:
                    ph.trail.append((ph.x, ph.y))
                    if len(ph.trail) > ph.max_trail:
                        del ph.trail[: len(ph.trail) - ph.max_trail]

        self.record_history_frame()

    # ---------- 1. Exact Schwarzschild GR Geodesics + Shapiro Coordinate Delay ----------

    @staticmethod
    def _schwarzschild_kick(
        ux: float, uy: float, x: float, y: float, r: float, r_s: float,
        force_per_mass: tuple[float, float], dt: float,
    ) -> tuple[float, float]:
        """Apply a local momentum impulse to the spatial four-velocity."""
        ax, ay = force_per_mass
        if r_s == 0.0:  # Newtonian comparison particle
            return ux + ax * dt, uy + ay * dt
        # The static observer measures dt_local = lapse * dt. Only the
        # radial component needs a further lapse to convert to dr/dτ.
        lapse = math.sqrt(1.0 - r_s / r)
        radial_adjustment = (lapse - 1.0) * (x * ax + y * ay) / (r * r)
        ux += lapse * dt * (ax + x * radial_adjustment)
        uy += lapse * dt * (ay + y * radial_adjustment)
        return ux, uy

    def _substep_gr_schwarzschild(self, h: float) -> None:
        bh = self.get_primary_black_hole()
        if bh is None:
            self._substep_sr_kinematics(h)
            return
        r_s, c = bh.r_s, self.c
        for b in (*self.bodies, *self.photons):
            photon = isinstance(b, RelativisticPhoton)
            if b.captured:
                continue
            if photon:
                if b.flat_reference:
                    b.x += b.kx * c * h
                    b.y += b.ky * c * h
                    continue
            elif b.role == "black_hole" or not b.alive or b.decayed:
                continue
            x, y = b.x - bh.x, b.y - bh.y
            r = math.hypot(x, y)
            if not photon and b.fixed:
                self._static_clock(b, r, r_s, h)
                continue
            newton = not photon and b.newtonian_only
            if r <= r_s * 1.001 and not newton:
                b.captured = True
                if not photon:
                    b.vx = b.vy = b.ux = b.uy = 0.0
                continue
            if photon:
                ux, uy = b.kx, b.ky
            elif newton:
                ux, uy = b.vx, b.vy
            else:
                ux, uy = b.ux, b.uy

            # Symmetric local half-kicks around the free geodesic step.
            # With no applied force the original RK4 path is unchanged.
            drive = None if photon else b.applied_force_per_mass()
            half = 0.5 * h
            if drive:
                ux, uy = self._schwarzschild_kick(ux, uy, x, y, r, 0.0 if newton else r_s, drive, half)

            # L and E are constant between kicks. Integrate proper/affine time
            # as a fifth RK4 component: dτ/dt changes at every intermediate r.
            GM = 0.0 if photon else 0.5 * r_s * c * c
            if newton:
                correction = 0.0
            else:
                L = x * uy - y * ux
                ur = (x * ux + y * uy) / r
                norm = 0.0 if photon else c * c
                E = math.sqrt(ur * ur + (1.0 - r_s / r) * (norm + (L / r)**2))
                correction = 1.5 * r_s * L * L

            def rates(px: float, py: float, u: float, v: float) -> tuple[float, float, float, float, float]:
                rr = math.hypot(px, py)
                if rr <= r_s * (0.5 if newton else 1.0):
                    return 0.0, 0.0, 0.0, 0.0, 0.0
                scale = 1.0 if newton else c * (1.0 - r_s / rr) / max(E, 1e-15)
                acc = -(GM + correction / (rr * rr)) * scale / (rr * rr * rr)
                return scale * u, scale * v, acc * px, acc * py, scale

            k1 = rates(x, y, ux, uy)
            k2 = rates(x + half * k1[0], y + half * k1[1], ux + half * k1[2], uy + half * k1[3])
            k3 = rates(x + half * k2[0], y + half * k2[1], ux + half * k2[2], uy + half * k2[3])
            k4 = rates(x + h * k3[0], y + h * k3[1], ux + h * k3[2], uy + h * k3[3])

            b.x += (h / 6.0) * (k1[0] + 2.0 * k2[0] + 2.0 * k3[0] + k4[0])
            b.y += (h / 6.0) * (k1[1] + 2.0 * k2[1] + 2.0 * k3[1] + k4[1])
            ux += (h / 6.0) * (k1[2] + 2.0 * k2[2] + 2.0 * k3[2] + k4[2])
            uy += (h / 6.0) * (k1[3] + 2.0 * k2[3] + 2.0 * k3[3] + k4[3])
            r_new = math.hypot(b.x - bh.x, b.y - bh.y)
            b.captured = not newton and r_new <= r_s * 1.001
            if photon:
                b.kx, b.ky = ux, uy
                if not b.captured:
                    f_emit = 1.0 - r_s / max(b.emit_r, r_s * 1.001)
                    b.obs_wavelength_nm = b.wavelength_nm * math.sqrt((1.0 - r_s / r_new) / f_emit)
            else:
                b.proper_time += (h / 6.0) * (k1[4] + 2.0 * k2[4] + 2.0 * k3[4] + k4[4])
                if drive and not b.captured:
                    ux, uy = self._schwarzschild_kick(
                        ux, uy, b.x - bh.x, b.y - bh.y, r_new, 0.0 if newton else r_s, drive, half
                    )
                if newton:
                    b.vx, b.vy = ux, uy
                    b.gamma = 1.0
                elif b.captured:
                    b.vx = b.vy = b.ux = b.uy = 0.0
                else:
                    b.ux, b.uy = ux, uy
                    self._schwarzschild_velocity(b, bh)

    # ---------- 2. Exact Kerr Equatorial Spinning Black Hole Metric (Frame Dragging & Penrose Process) ----------

    def _kerr_kick(
        self, b: RelativisticBody, M: float, a: float,
        force_per_mass: tuple[float, float], dt: float,
    ) -> None:
        """Apply local thrust, then reconstruct E and L on the timelike mass shell."""
        lapse, omega, radial, azimuthal = self._kerr_frame(b.kerr_r, M, a)
        cp, sp = math.cos(b.kerr_phi), math.sin(b.kerr_phi)
        ax, ay = force_per_mass
        # Resolve canvas axes in the orthonormal ZAMO frame. Momenta below
        # are in units of m*c; the local clock advances by lapse * dt.
        scale = lapse * dt / self.c
        pr = radial * b.kerr_ur + scale * (cp * ax + sp * ay)
        pt = b.gr_ang_mom / (b.rest_mass * azimuthal) + scale * (cp * ay - sp * ax)
        b.kerr_ur = pr / radial
        b.gr_ang_mom = b.rest_mass * azimuthal * pt
        b.gr_energy = lapse * b.rest_mass * math.hypot(1.0, pr, pt) + omega * b.gr_ang_mom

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
            self._substep_sr_kinematics(h)
            return
        bx, by = bh.x, bh.y
        M = 0.5 * bh.r_s
        a = bh.spin_a * M
        r_plus = M + math.sqrt(max(0.0, M * M - a * a))
        cutoff = r_plus * 1.001
        dt = self.c * h
        new_fragments: list[RelativisticBody] = []

        for b in (*self.bodies, *self.photons):
            if b.captured:
                continue
            photon = isinstance(b, RelativisticPhoton)
            if photon:
                if b.flat_reference:
                    b.x += dt * b.kx
                    b.y += dt * b.ky
                    continue
            elif b.role == "black_hole" or not b.alive or b.decayed:
                continue
            dx, dy = b.x - bx, b.y - by
            r0 = math.hypot(dx, dy)
            if not photon and b.fixed:
                self._static_clock(b, r0, bh.r_s, h)
                continue
            if r0 <= cutoff:
                b.captured = True
                if not photon:
                    b.vx = b.vy = b.ux = b.uy = b.kerr_ur = 0.0
                continue

            drive = None if photon else b.applied_force_per_mass()
            if drive:
                self._kerr_kick(b, M, a, drive, 0.5 * h)

            if photon:
                # Spatial affine tangent relative to the azimuthal shift:
                # (dr/dλ, r(dφ/dλ - ω dt/dλ)). This stays regular at the
                # static limit and agrees with the Schwarzschild ray when a=0.
                lapse, omega, radial, azimuthal = self._kerr_frame(r0, M, a)
                ur0 = (dx * b.kx + dy * b.ky) / r0
                uphi = (dx * b.ky - dy * b.kx) / (r0 * r0)
                L = azimuthal**2 * uphi
                E = lapse * math.hypot(radial * ur0, azimuthal * uphi) + omega * L
                phi0 = math.atan2(dy, dx)
                norm = 0.0
            else:
                E = b.gr_energy / b.rest_mass
                L = b.gr_ang_mom / b.rest_mass
                phi0, ur0 = b.kerr_phi, b.kerr_ur
                norm = 1.0

            c2 = a * a * (E * E - norm) - L * L
            c3 = 3.0 * M * (L - a * E)**2

            def kerr_t_rhs(r_v: float, ur_v: float) -> tuple[float, float, float, float]:
                rr = max(cutoff, r_v)
                delta = rr * rr - 2.0 * M * rr + a * a
                dur = -(M * norm + (c2 + c3 / rr) / rr) / (rr * rr)
                dphi = ((1.0 - 2.0 * M / rr) * L + (2.0 * M * a / rr) * E) / delta
                inv_dt = delta / max(1e-15, (rr * rr + a * a + (2.0 * M * a * a) / rr) * E - (2.0 * M * a / rr) * L)
                return ur_v * inv_dt, dur * inv_dt, dphi * inv_dt, inv_dt

            k1 = kerr_t_rhs(r0, ur0)
            k2 = kerr_t_rhs(r0 + 0.5 * dt * k1[0], ur0 + 0.5 * dt * k1[1])
            k3 = kerr_t_rhs(r0 + 0.5 * dt * k2[0], ur0 + 0.5 * dt * k2[1])
            k4 = kerr_t_rhs(r0 + dt * k3[0], ur0 + dt * k3[1])
            r = r0 + (dt / 6.0) * (k1[0] + 2.0 * k2[0] + 2.0 * k3[0] + k4[0])
            ur = ur0 + (dt / 6.0) * (k1[1] + 2.0 * k2[1] + 2.0 * k3[1] + k4[1])
            phi = phi0 + (dt / 6.0) * (k1[2] + 2.0 * k2[2] + 2.0 * k3[2] + k4[2])

            cp, sp = math.cos(phi), math.sin(phi)
            b.x, b.y = bx + r * cp, by + r * sp
            b.captured = r <= cutoff
            if photon:
                if not b.captured:
                    lapse, omega, _, azimuthal = self._kerr_frame(r, M, a)
                    vt = r * L / azimuthal**2
                    b.kx, b.ky = ur * cp - vt * sp, ur * sp + vt * cp
                    # Redshift between locally non-rotating observers.
                    le, we, _, _ = self._kerr_frame(max(cutoff, b.emit_r), M, a)
                    b.obs_wavelength_nm = b.wavelength_nm * (E - we * L) * lapse / (le * max(1e-15, E - omega * L))
                continue

            b.kerr_r, b.kerr_phi, b.kerr_ur = r, phi, ur
            b.proper_time += (h / 6.0) * (k1[3] + 2.0 * k2[3] + 2.0 * k3[3] + k4[3])
            if b.captured:
                b.vx = b.vy = b.ux = b.uy = b.kerr_ur = 0.0
                continue
            if drive:
                self._kerr_kick(b, M, a, drive, 0.5 * h)
            self._kerr_velocity(b, M, a)

            # Penrose Ergosphere Split Trigger (r_+ < r < 2M = r_ergo):
            # Exact Wald (1974) / Chandrasekhar covariant decay in the local ZAMO orthonormal tetrad!
            # Conserves ALL 4-momentum components (E0 = EA + EB, L0 = LA + LB, pr0 = prA + prB)
            # AND exact mass-shell g^{mu nu} p_mu p_nu = -m^2 to machine precision!
            if (
                b.penrose_split_r > 0.0
                and not b.penrose_done
                and cutoff < b.kerr_r <= b.penrose_split_r < bh.r_s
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
                self._kerr_velocity(b, M, a)
                self._kerr_velocity(frag_a, M, a)
                new_fragments.append(frag_a)

        for nf in new_fragments:
            self.add_body(nf)

    # ---------- 3. Binary Black Hole 1PN + 2.5PN Peters-Mathews GW Inspiral ----------

    def _substep_gr_binary_gw(self, h: float) -> None:
        bhs = [b for b in self.bodies if b.alive and b.role == "black_hole" and not b.fixed and b.r_s > 0.0]
        if len(bhs) < 2 or self.gw_merged:
            self.gw_strain_plus *= math.exp(-h * 1.8)
            if self.gw_merged and len(bhs) == 1:
                remnant = bhs[0]
                remnant.x += remnant.vx * h
                remnant.y += remnant.vy * h
            return
        b1, b2 = bhs[0], bhs[1]
        m1, m2 = b1.rest_mass, b2.rest_mass
        M = m1 + m2
        mu = (m1 * m2) / M
        # Preserve user-authored center-of-mass position & drift!
        cmx = (m1 * b1.x + m2 * b2.x) / M
        cmy = (m1 * b1.y + m2 * b2.y) / M
        cmvx = (m1 * b1.vx + m2 * b2.vx) / M
        cmvy = (m1 * b1.vy + m2 * b2.vy) / M
        G = self.G
        c = self.c
        contact = (b1.r_s + b2.r_s) * 1.08

        def merge() -> None:
            # Illustrative 5% radiated mass, no recoil. Continue the original
            # center-of-mass drift and remove the pair's orbital readouts.
            self.gw_merged = True
            self.gw_freq = self.gw_eccentricity = 0.0
            b1.x = b2.x = cmx + cmvx * h
            b1.y = b2.y = cmy + cmvy * h
            b1.vx, b1.vy = cmvx, cmvy
            b2.vx = b2.vy = 0.0
            b1.rest_mass = M * 0.95
            b1.radius = b1.r_s = 2.0 * G * b1.rest_mass / (c * c)
            b2.alive = False

        if math.hypot(b1.x - b2.x, b1.y - b2.y) <= contact:
            merge()
            return
        # Resolve contact even at fast playback. A single large RK stage
        # through r=0 would evaluate the PN forces far outside their domain.
        max_dt = 0.04 * contact / c
        if h > max_dt:
            parts = int(h / max_dt) + 1
            for _ in range(parts):
                self._substep_gr_binary_gw(h / parts)
            return

        def rel_acc(rx: float, ry: float, vx: float, vy: float) -> tuple[float, float]:
            r = math.hypot(rx, ry)
            if r < 1e-4:
                return (0.0, 0.0)
            gm_r = (G * M) / r
            gm_r3 = gm_r / (r * r)
            L_rel = rx * vy - ry * vx
            gr_1pn = (3.0 * G * M * L_rel * L_rel) / (c * c * (r**5))
            # Leading 2.5PN radiation reaction, a weak-field approximation.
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

        r_sep = math.hypot(rx, ry)
        if r_sep <= contact:
            merge()
            return
        # The PN approximation can predict a superluminal component for
        # extreme close encounters. In that regime only, shorten the relative
        # velocity along its current direction, preserving the CM drift.
        for fraction in (m2 / M, -m1 / M):
            dx, dy = fraction * vx, fraction * vy
            speed2 = (cmvx + dx)**2 + (cmvy + dy)**2
            if speed2 >= c * c:
                u2 = dx * dx + dy * dy
                dot = cmvx * dx + cmvy * dy
                margin = max(0.0, c * c - cmvx * cmvx - cmvy * cmvy)
                scale = (math.sqrt(dot * dot + u2 * margin) - dot) / max(1e-20, u2)
                vx *= scale * 0.999
                vy *= scale * 0.999
        cmx += cmvx * h
        cmy += cmvy * h
        b1.x, b1.y = cmx + (m2 / M) * rx, cmy + (m2 / M) * ry
        b2.x, b2.y = cmx - (m1 / M) * rx, cmy - (m1 / M) * ry
        b1.vx, b1.vy = cmvx + (m2 / M) * vx, cmvy + (m2 / M) * vy
        b2.vx, b2.vy = cmvx - (m1 / M) * vx, cmvy - (m1 / M) * vy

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

    # ---------- 4. Special Relativity (Twin, Synchrotron, Collider, Rindler, Muons, Compton, SR Spring) ----------

    def _substep_sr_kinematics(self, h: float) -> None:
        c = self.c
        # Subdivide fast playback if two particles could pass completely through
        # one another between contact checks. The smallest allowed radius is 0.05.
        if c * h > 0.05:
            min_radius = min(
                (b.radius for b in self.bodies if b.alive and not b.decayed
                 and (b.collision_mode != "none" or (self.photons and b.role == "electron"))),
                default=math.inf,
            )
            if c * h > min_radius:
                parts = int(c * h / min_radius) + 1
                for _ in range(parts):
                    self._substep_sr_kinematics(h / parts)
                return

        for b in self.bodies:
            if not b.alive or b.decayed or b.captured:
                continue
            if b.fixed:
                b.proper_time += h
                b.gamma = 1.0
                continue
            if b.decay_tau0 <= 0.0:
                self._advance_sr_body(b, h)
                continue

            # All motion branches age in proper time, including accelerated
            # particles. Locate a decay within the step instead of overshooting.
            before = (b.x, b.y, b.vx, b.vy, b.ux, b.uy, b.gamma, b.proper_time, b.turnaround_done)
            self._advance_sr_body(b, h)
            if b.proper_time >= b.decay_tau0:
                lo, hi = 0.0, h
                for _ in range(36):
                    mid = (lo + hi) * 0.5
                    b.x, b.y, b.vx, b.vy, b.ux, b.uy, b.gamma, b.proper_time, b.turnaround_done = before
                    self._advance_sr_body(b, mid)
                    if b.proper_time < b.decay_tau0:
                        lo = mid
                    else:
                        hi = mid
                b.proper_time = b.decay_tau0
                b.decayed = True
                b._set_sr_momentum_per_mass(0.0, 0.0, c)
                b.color = "#64748b"

        # Propagate SR Photons (for Beaming & Exact Compton Photon-Electron Scattering!)
        for ph in self.photons:
            if ph.captured:
                continue
            ph.x += ph.kx * c * h
            ph.y += ph.ky * c * h
            if not ph.compton_done:
                for el in self.bodies:
                    if el.role != "electron" or not el.alive or el.fixed or el.decayed or el.captured:
                        continue
                    hit_r = el.radius
                    if math.hypot(ph.x - el.x, ph.y - el.y) <= hit_r:
                        # Zero requests a visual scattering angle based on the impact offset.
                        if abs(ph.compton_scatter_deg) < 1e-6:
                            rx_e, ry_e = ph.x - el.x, ph.y - el.y
                            b_signed = ry_e * ph.kx - rx_e * ph.ky
                            b_frac = max(-0.95, min(0.95, b_signed / max(1e-4, hit_r)))
                            th_deg = math.degrees(2.0 * math.acos(abs(b_frac)))
                            ph.compton_scatter_deg = max(25.0, min(165.0, th_deg)) * (1.0 if b_signed >= 0.0 else -1.0)
                        self._resolve_compton_scattering(ph, el)
                        break

        # Exact Relativistic 4-Momentum Body-Body Collisions
        n = len(self.bodies)
        for i in range(n):
            a = self.bodies[i]
            if not a.alive or a.fixed or a.decayed or a.captured or a.collision_mode == "none":
                continue
            for j in range(i + 1, n):
                b = self.bodies[j]
                if not b.alive or b.fixed or b.decayed or b.captured or b.collision_mode == "none":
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

    def _advance_sr_body(self, b: RelativisticBody, h: float) -> None:
        """Advance from the current velocity, including all applied forces."""
        c = self.c
        qm = b.charge / b.rest_mass
        ax, ay = b.applied_force_per_mass() or (0.0, 0.0)
        ax += qm * self.electric_x
        ay += qm * self.electric_y
        bz = qm * self.magnetic_bz
        ux, uy, g0 = b._sr_state(c)

        if bz != 0.0:
            # Centered Boris push in u = gamma*v. Evaluate forces at the
            # midpoint and use a stable rotation even for a strong magnetic field.
            k = b.spring_k / b.rest_mass
            steps = max(1, math.ceil(h * math.sqrt(k) / 0.2))
            half = 0.5 * h / steps
            for _ in range(steps):
                b.x += half * b.vx
                b.y += half * b.vy
                hx = half * (ax - k * (b.x - b.spring_ax))
                hy = half * (ay - k * (b.y - b.spring_ay))
                ux += hx
                uy += hy
                gm = 1.0 if b.newtonian_only else math.hypot(1.0, ux / c, uy / c)
                t = half * bz / gm
                s = 2.0 * t / (1.0 + t * t)
                ux, uy = ux + s * (uy - ux * t) + hx, uy - s * (ux + uy * t) + hy
                b._set_sr_momentum_per_mass(ux, uy, c)
                b.x += half * b.vx
                b.y += half * b.vy
                b.proper_time += 2.0 * half / gm
        elif b.spring_k > 0.0:
            self._advance_sr_spring(b, h, ax, ay, ux, uy)
        elif ax != 0.0 or ay != 0.0:
            # Uniform force: the component of u normal to the force is constant.
            # Integrate both x and tau analytically along the hyperbola.
            a = math.hypot(ax, ay)
            nx, ny = ax / a, ay / a
            u0 = ux * nx + uy * ny
            ut = -ux * ny + uy * nx
            u1 = u0 + a * h
            b._set_sr_momentum_per_mass(ux + ax * h, uy + ay * h, c)
            g1 = b.gamma
            if b.newtonian_only:
                dtau = h
            elif a * h > 0.95 * c * (g0 + g1):
                # Reversing a large momentum can round the atanh argument to one.
                transverse = math.hypot(c, ut)
                dtau = (c / a) * (math.asinh(u1 / transverse) - math.asinh(u0 / transverse))
            else:
                # tanh((rapidity_1 - rapidity_0)/2) = (u1-u0)/(c*(g1+g0)).
                dtau = (2.0 * c / a) * math.atanh(a * h / (c * (g0 + g1)))
            ds = h * (u0 + u1) / (g0 + g1)
            b.x += nx * ds - ny * ut * dtau
            b.y += ny * ds + nx * ut * dtau
            b.proper_time += dtau
        else:
            b.ux, b.uy, b.gamma = ux, uy, g0
            if b.turnaround_dist > 0.0 and b.speed() > 0.0:
                self._advance_twin_trip(b, h)
            else:
                b.x += b.vx * h
                b.y += b.vy * h
                b.proper_time += h / g0

    @staticmethod
    def _advance_twin_trip(b: RelativisticBody, h: float) -> None:
        """Split the interval at the destination and reunion, in any direction."""
        ox, oy = b.turnaround_origin
        speed = b.speed()
        distance = math.hypot(b.x - ox, b.y - oy)
        if not b.turnaround_done:
            outbound = max(0.0, (b.turnaround_dist - distance) / speed)
            dt = min(h, outbound)
            b.x += b.vx * dt
            b.y += b.vy * dt
            b.proper_time += dt / b.gamma
            if h < outbound:
                return
            h -= dt
            b.turnaround_done = True
            b.vx, b.vy = -b.vx, -b.vy
            b.ux, b.uy = -b.ux, -b.uy
            distance = math.hypot(b.x - ox, b.y - oy)
        inbound = distance / speed
        dt = min(h, inbound)
        b.proper_time += dt / b.gamma
        if h < inbound:
            b.x += b.vx * dt
            b.y += b.vy * dt
        else:
            b.x, b.y = ox, oy
            b.vx = b.vy = b.ux = b.uy = 0.0
            b.gamma = 1.0
            b.proper_time += h - dt

    def _advance_sr_spring(self, b: RelativisticBody, h: float, ax: float, ay: float, ux: float, uy: float) -> None:
        """Integrate (x, y, gamma*vx, gamma*vy, tau) together with RK4."""
        c = self.c
        k = b.spring_k / b.rest_mass
        # Avoid an unstable explicit step for stiff/light springs at fast playback.
        steps = max(1, math.ceil(h * math.sqrt(k) / 0.2))
        dt = h / steps

        def rhs(x: float, y: float, u: float, v: float) -> tuple[float, float, float, float, float]:
            inv_g = 1.0 if b.newtonian_only else 1.0 / math.hypot(1.0, u / c, v / c)
            vx, vy = u * inv_g, v * inv_g
            return vx, vy, ax - k * (x - b.spring_ax), ay - k * (y - b.spring_ay), inv_g

        for _ in range(steps):
            half = 0.5 * dt
            k1 = rhs(b.x, b.y, ux, uy)
            k2 = rhs(b.x + half * k1[0], b.y + half * k1[1], ux + half * k1[2], uy + half * k1[3])
            k3 = rhs(b.x + half * k2[0], b.y + half * k2[1], ux + half * k2[2], uy + half * k2[3])
            k4 = rhs(b.x + dt * k3[0], b.y + dt * k3[1], ux + dt * k3[2], uy + dt * k3[3])
            dx, dy, du, dv, dtau = (
                (dt / 6.0) * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]) for i in range(5)
            )
            b.x += dx
            b.y += dy
            ux += du
            uy += dv
            b.proper_time += dtau
        b._set_sr_momentum_per_mass(ux, uy, c)

    def _resolve_compton_scattering(self, ph: RelativisticPhoton, el: RelativisticBody) -> None:
        """Solve the electron mass shell for the specified lab scattering angle."""
        c = self.c
        c2 = c * c
        me = el.rest_mass
        Eg = ph.energy
        th = math.radians(ph.compton_scatter_deg)
        in_ang = math.atan2(ph.ky, ph.kx)
        out_ang = in_ang + th

        # Retain the incident electron momentum for moving or previously hit targets.
        Ee = el.relativistic_energy(c)
        px, py = el.relativistic_momentum(c)

        def energy_gap(kx: float, ky: float) -> float:
            # For an electron almost co-moving with the ray, E - c p_parallel
            # loses precision or vanishes. Rationalize using its mass shell.
            projection = c * (px * kx + py * ky)
            if projection > Ee * 0.5:
                transverse = c * (px * ky - py * kx)
                return ((me * c2)**2 + transverse**2) / (Ee + projection)
            return Ee - projection

        incoming = energy_gap(ph.kx, ph.ky)
        outgoing = energy_gap(math.cos(out_ang), math.sin(out_ang))
        Eg_p = Eg * incoming / (outgoing + 2 * Eg * math.sin(0.5 * th)**2)
        pg_x, pg_y = (Eg / c) * ph.kx, (Eg / c) * ph.ky
        ph.kx, ph.ky = math.cos(out_ang), math.sin(out_ang)
        pg_px, pg_py = (Eg_p / c) * ph.kx, (Eg_p / c) * ph.ky

        # Exact physical Compton wavelength shift: lambda' / lambda = E_g / E_g' (unclamped!)
        ph.obs_wavelength_nm = ph.wavelength_nm * (Eg / Eg_p)
        ph.energy = Eg_p
        ph.compton_done = True

        # Exact recoil electron 4-momentum
        pe_x = px + pg_x - pg_px
        pe_y = py + pg_y - pg_py
        el._set_sr_momentum_per_mass(pe_x / me, pe_y / me, c)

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
        a._set_sr_momentum_per_mass(pxt / M_rest, pyt / M_rest, c)
        a.x, a.y = (Ea * a.x + Eb * b.x) / Et, (Ea * a.y + Eb * b.y) / Et
        a.radius = max(a.radius, b.radius) * 1.28
        # Both applied forces remain attached to the merged body.
        a.force_x += b.force_x
        a.force_y += b.force_y
        a.color = "#f5a623"
        b.alive = False

    def _resolve_sr_elastic(self, a: RelativisticBody, b: RelativisticBody, nx: float, ny: float) -> None:
        c = self.c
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
        _, pax_f, pay_f = boost(Ea_cm, pax_n, pay_n, -bx_cm, -by_cm, g_cm)
        _, pbx_f, pby_f = boost(Eb_cm, -pax_n, -pay_n, -bx_cm, -by_cm, g_cm)
        a._set_sr_momentum_per_mass(pax_f / a.rest_mass, pay_f / a.rest_mass, c)
        b._set_sr_momentum_per_mass(pbx_f / b.rest_mass, pby_f / b.rest_mass, c)

    # ---------- 5. Exact 2nd-Order Curved FLRW Friedmann Cosmology (LambdaCDM / Big Crunch / de Sitter) ----------

    _MIN_SCALE = 0.08
    _MAX_SCALE = 1e9

    def cosmology_finished(self) -> bool:
        """Numerical cutoffs for collapse and for extreme expansion in the viewport."""
        return (self.scale_factor_a <= self._MIN_SCALE and self.a_dot == 0.0
                or self.scale_factor_a >= self._MAX_SCALE)

    @property
    def cosmology_c(self) -> float:
        if (self.length_unit, self.time_unit) == ("Gpc", "Gyr"):
            # Gpc/Gyr = pc/Julian year. Retain c = 1 for the other geometric unit systems.
            metres_per_parsec = 149_597_870_700 * 648_000 / math.pi
            return 299_792_458 * (365.25 * 86_400) / metres_per_parsec
        return self.c

    @staticmethod
    def cosmology_rate2(a: float, omega_m: float, omega_lambda: float) -> float:
        """Return (a_dot/H0)^2, negative when no real initial condition exists."""
        if a <= 0.0:
            return -math.inf
        return omega_m / a + (1.0 - omega_m - omega_lambda) + omega_lambda * a * a

    def sync_cosmology(self, *, contracting: bool | None = None) -> bool:
        """Apply the Friedmann constraint after editing a, H0 or the density parameters."""
        a = self.scale_factor_a
        if a <= 0.0 or self.hubble_h0 <= 0.0:
            return False
        rate2 = self.cosmology_rate2(a, self.omega_m, self.omega_lambda)
        if not math.isfinite(rate2) or rate2 < -1e-12:
            return False  # No real expansion rate for these initial conditions.
        if contracting is None:
            contracting = self.a_dot < 0.0
        self.omega_k = 1.0 - self.omega_m - self.omega_lambda
        self.a_dot = (-1.0 if contracting else 1.0) * self.hubble_h0 * math.sqrt(max(0.0, rate2))
        self._update_cosmology_outputs()
        return True

    def _update_cosmology_outputs(self) -> None:
        a = self.scale_factor_a
        self.hubble_h = self.a_dot / a
        if self.hubble_h != 0.0:
            ratio = self.hubble_h0 / self.hubble_h
            self.decel_q = ratio * ratio * (0.5 * self.omega_m / a / a / a - self.omega_lambda)
        else:
            # q is undefined at the turnaround or the numerical collapse cutoff.
            self.decel_q = 0.0
        hubble_over_c = self.hubble_h / self.cosmology_c
        for b in self.bodies:
            if b.role == "galaxy":
                b.x, b.y = a * b.comoving_x, a * b.comoving_y
                b.vx, b.vy = self.hubble_h * b.x, self.hubble_h * b.y
                # Legacy field used as the signed recession speed Hd/c for colour.
                b.redshift_z = hubble_over_c * math.hypot(b.x, b.y)

    def _substep_cosmology_flrw(self, h: float) -> None:
        """Exact 2nd-order Friedmann acceleration equation:
           a_ddot = H0^2 * (-0.5 * Omega_m / a^2 + Omega_Lambda * a)
           Supports BOTH expanding universes (LambdaCDM, de Sitter) AND Closed Big Crunch turnaround!
        """
        if self.cosmology_finished():
            return
        a0, ad0 = self.scale_factor_a, self.a_dot
        H0_2 = self.hubble_h0 * self.hubble_h0
        Om = self.omega_m
        Ol = self.omega_lambda

        def a_ddot(a_val: float) -> float:
            return H0_2 * (-0.5 * Om / (a_val * a_val) + Ol * a_val)

        # Resolve rapid expansion or collapse even at the highest playback rates.
        k1a, k1v = ad0, a_ddot(a0)
        if max(abs(k1a) * h, abs(k1v) * h * h) > 0.05 * a0:
            self._substep_cosmology_flrw(0.5 * h)
            self._substep_cosmology_flrw(0.5 * h)
            return

        k2a, k2v = ad0 + 0.5 * h * k1v, a_ddot(a0 + 0.5 * h * k1a)
        k3a, k3v = ad0 + 0.5 * h * k2v, a_ddot(a0 + 0.5 * h * k2a)
        k4a, k4v = ad0 + h * k3v, a_ddot(a0 + h * k3a)

        self.scale_factor_a = a0 + (h / 6.0) * (k1a + 2.0 * k2a + 2.0 * k3a + k4a)
        self.a_dot = ad0 + (h / 6.0) * (k1v + 2.0 * k2v + 2.0 * k3v + k4v)
        if self.scale_factor_a <= self._MIN_SCALE and self.a_dot < 0.0:
            # Stop at the numerical cutoff without restarting collapse on alternate steps.
            self.scale_factor_a, self.a_dot = self._MIN_SCALE, 0.0
        elif self.scale_factor_a >= self._MAX_SCALE:
            self.a_dot *= self._MAX_SCALE / self.scale_factor_a
            self.scale_factor_a = self._MAX_SCALE

    # ==================== TELEMETRY, HISTORY & SERIALIZATION ====================

    def compute_rel_telemetry(self, selected_body: RelativisticBody | None = None) -> dict[str, float]:
        c = self.c
        total_e = 0.0
        total_rest = 0.0
        total_px = 0.0
        total_py = 0.0
        max_beta = 0.0
        max_gamma = 1.0

        mode = self.effective_physics_mode()
        for b in self.bodies:
            if not b.alive or b.role == "galaxy" or (b.role == "black_hole" and b.fixed):
                continue
            if mode == "gr_kerr" and not b.fixed:
                total_e += b.gr_energy
                total_rest += b.rest_mass * c * c
            elif mode == "gr_schwarzschild" and not b.fixed and not b.newtonian_only:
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
            if b.newtonian_only:
                continue
            beta = b.speed() / c
            max_beta = max(max_beta, beta)
            max_gamma = max(max_gamma, b.gamma)

        for ph in self.photons:
            if not ph.captured and mode == "sr_kinematics":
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
        """Use the edited configuration as the next experiment's initial state."""
        if self.gw_merged and sum(b.alive and b.role == "black_hole" for b in self.bodies) != 1:
            self.gw_merged = False
        mode = self.effective_physics_mode()
        for b in self.bodies:
            b.trail = [] if b.fixed or b.role == "galaxy" else [(b.x, b.y)]
            if mode == "sr_kinematics":
                b.redshift_z = 0.0
                if not b.newtonian_only and b.speed() >= self.c:
                    scale = 0.999999 * self.c / b.speed()
                    b.vx *= scale
                    b.vy *= scale
                b.ux, b.uy, b.gamma = (0.0, 0.0, 1.0) if b.fixed else b._sr_state(self.c)
        for ph in self.photons:
            # In GR the ray stores an affine tangent. SR expects a unit vector.
            if mode == "sr_kinematics" or ph.flat_reference:
                norm = math.hypot(ph.kx, ph.ky)
                if norm and abs(norm - 1.0) > 1e-14:
                    ph.kx /= norm
                    ph.ky /= norm
                if not ph.compton_done:
                    ph.obs_wavelength_nm = ph.wavelength_nm
            ph.trail = [(ph.x, ph.y)]
        self.time = 0.0
        self.history.clear()
        self._future_bodies.clear()
        self._body_map = {b.id: b for b in self.bodies}
        tel = self.compute_rel_telemetry()
        self.initial_energy = tel["total_e"]
        self.authored_snapshot = self.serialize_scene()
        self.record_history_frame()

    def restore_authored_state(self) -> None:
        if self.authored_snapshot is not None:
            self.load_scene_data(self.authored_snapshot)

    def record_history_frame(self) -> None:
        frame = {
            "time": self.time,
            "scale_a": self.scale_factor_a,
            "a_dot": self.a_dot,
            "hubble_h": self.hubble_h,
            "decel_q": self.decel_q,
            "gw_strain": self.gw_strain_plus,
            "gw_freq": self.gw_freq,
            "gw_ecc": self.gw_eccentricity,
            "gw_merged": self.gw_merged,
            "bodies": [
                (
                    b.id, b.x, b.y, b.vx, b.vy, b.ux, b.uy,
                    b.proper_time, b.gamma, b.redshift_z,
                    b.captured, b.alive, b.rest_mass, b.r_s, b.radius,
                    b.turnaround_done, b.kerr_r, b.kerr_phi, b.kerr_ur,
                    b.gr_energy, b.gr_ang_mom, b.penrose_done, b.decayed, b.color,
                    b.force_x, b.force_y,
                    b.trail[-1] if b.trail else None,
                )
                for b in self.bodies
            ],
            "photons": [
                (ph.id, ph.x, ph.y, ph.kx, ph.ky, ph.obs_wavelength_nm, ph.captured,
                 ph.energy, ph.compton_done, ph.compton_scatter_deg, ph.trail[-1])
                for ph in self.photons
            ],
        }
        self.history.append(frame)
        if len(self.history) > self.max_history_frames:
            del self.history[: len(self.history) - self.max_history_frames]
        self.history_index = len(self.history) - 1

    def scrub_to_history_index(self, idx: int) -> None:
        if idx < 0 or idx >= len(self.history):
            return
        fr = self.history[idx]
        self.history_index = idx
        self.time = fr["time"]
        self.scale_factor_a = fr["scale_a"]
        self.a_dot = fr["a_dot"]
        self.hubble_h = fr["hubble_h"]
        self.decel_q = fr["decel_q"]
        self.gw_strain_plus = fr["gw_strain"]
        self.gw_freq = fr["gw_freq"]
        self.gw_eccentricity = fr["gw_ecc"]
        self.gw_merged = fr["gw_merged"]
        available = self._body_map | self._future_bodies
        self._body_map = {sn[0]: available.pop(sn[0]) for sn in fr["bodies"]}
        self._future_bodies = available
        self.bodies = list(self._body_map.values())
        for sn in fr["bodies"]:
            b = self._body_map[sn[0]]
            (
                _, b.x, b.y, b.vx, b.vy, b.ux, b.uy,
                b.proper_time, b.gamma, b.redshift_z,
                b.captured, b.alive, b.rest_mass, b.r_s, b.radius,
                b.turnaround_done, b.kerr_r, b.kerr_phi, b.kerr_ur,
                b.gr_energy, b.gr_ang_mom, b.penrose_done, b.decayed, b.color,
                b.force_x, b.force_y, _,
            ) = sn
        ph_map = {ph.id: ph for ph in self.photons}
        for sn in fr["photons"]:
            ph = ph_map[sn[0]]
            (_, ph.x, ph.y, ph.kx, ph.ky, ph.obs_wavelength_nm, ph.captured,
             ph.energy, ph.compton_done, ph.compton_scatter_deg, _) = sn

        # Store only the latest point per frame, never an entire growing path.
        # One reverse scan restores all trails without showing future positions.
        for key, objects in (("bodies", self.bodies), ("photons", self.photons)):
            pending = {}
            for obj in objects:
                obj.trail.clear()
                if isinstance(obj, RelativisticBody) and (obj.fixed or obj.role == "galaxy"):
                    continue
                limit = obj.max_trail
                if isinstance(obj, RelativisticBody):
                    limit = min(limit, max(80, self.max_trail_length))
                pending[obj.id] = (obj.trail, limit)
            for i in range(idx, -1, -1):
                if not pending:
                    break
                for sample in self.history[i][key]:
                    oid, point = sample[0], sample[-1]
                    if point is None or oid not in pending:
                        continue
                    trail, limit = pending[oid]
                    if not trail or trail[-1] != point:
                        trail.append(point)
                        if len(trail) >= limit:
                            del pending[oid]
            for obj in objects:
                obj.trail.reverse()

    def serialize_scene(self) -> dict[str, Any]:
        return {
            "app": "Physics Origin",
            "realm": "relativity",
            "version": 2,
            "time": self.time,
            "physics_mode": self.physics_mode,
            "c": self.c,
            "G": self.G,
            "length_unit": self.length_unit,
            "time_unit": self.time_unit,
            "electric_x": self.electric_x,
            "electric_y": self.electric_y,
            "magnetic_bz": self.magnetic_bz,
            "gw_strength": self.gw_strength,
            "gw_merged": self.gw_merged,
            "gw_freq": self.gw_freq,
            "gw_strain_plus": self.gw_strain_plus,
            "gw_eccentricity": self.gw_eccentricity,
            "scale_factor_a": self.scale_factor_a,
            "hubble_h": self.hubble_h,
            "decel_q": self.decel_q,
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
        self.time = float(data.get("time", 0.0))
        self.physics_mode = str(data.get("physics_mode", "gr_schwarzschild"))
        self.c = float(data.get("c", 1.0))
        self.G = float(data.get("G", 1.0))
        self.length_unit = str(data.get("length_unit", "r_s"))
        self.time_unit = str(data.get("time_unit", "r_s/c"))
        self.electric_x = float(data.get("electric_x", 0.0))
        self.electric_y = float(data.get("electric_y", 0.0))
        self.magnetic_bz = float(data.get("magnetic_bz", 0.0))
        self.gw_strength = float(data.get("gw_strength", 1.0))
        self.gw_merged = bool(data.get("gw_merged", False))
        self.gw_freq = float(data.get("gw_freq", 0.0))
        self.gw_strain_plus = float(data.get("gw_strain_plus", 0.0))
        self.gw_eccentricity = float(data.get("gw_eccentricity", 0.0))
        self.scale_factor_a = float(data.get("scale_factor_a", 0.30))
        self.hubble_h = float(data.get("hubble_h", 0.0))
        self.decel_q = float(data.get("decel_q", 0.0))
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
        if self.effective_physics_mode() == "sr_kinematics" and "time" not in data:
            for b in self.bodies:
                b.gamma = 1.0 if b.newtonian_only or b.fixed else lorentz_gamma(b.vx, b.vy, self.c)
        if self.effective_physics_mode() == "cosmology_flrw" and "hubble_h" not in data:
            self.sync_cosmology()
        tel = self.compute_rel_telemetry()
        self.initial_energy = tel["total_e"]
        self.authored_snapshot = copy.deepcopy(data.get("initial_scene") or self.serialize_scene())
        self.record_history_frame()
