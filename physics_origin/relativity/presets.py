"""22 Canonical Large-Scale Special Relativity, General Relativity, Kerr Spin & Cosmology Models."""

from __future__ import annotations

import math
from typing import Callable

from .world import RelativisticWorld

REL_TEMPLATE_CATEGORIES: list[tuple[int, list[str]]] = [
    (
        0,
        [
            "schwarzschild_precession",
            "gravitational_lensing",
            "isco_black_hole",
            "gravitational_redshift",
            "shapiro_time_delay",
            "tidal_spaghettification",
        ],
    ),
    (
        1,
        [
            "kerr_frame_dragging",
            "penrose_energy_extraction",
            "black_hole_slingshot_zoom_whirl",
            "binary_inspiral_gw",
            "eccentric_gw_circularization",
        ],
    ),
    (
        2,
        [
            "twin_paradox_dilation",
            "velocity_addition_beaming",
            "muon_atmospheric_decay",
            "relativistic_synchrotron",
            "relativistic_collider",
            "compton_photon_scattering",
            "relativistic_harmonic_osc",
            "thomas_hyperbolic_rocket",
        ],
    ),
    (
        3,
        [
            "friedmann_cosmology",
            "cosmology_big_crunch",
            "cosmic_inflation_desitter",
        ],
    ),
]


# ==================== I. SCHWARZSCHILD GR & BLACK HOLE SPACETIME (6) ====================


def schwarzschild_precession(world: RelativisticWorld) -> int | None:
    """Exact GR Schwarzschild perihelion precession rosette vs Newtonian closed ellipse."""
    world.clear()
    world.physics_mode = "gr_schwarzschild"
    world.c = 1.0
    world.G = 1.0
    world.length_unit = "r_s"
    world.time_unit = "r_s/c"
    world.time_scale = 38.0
    world.substeps = 40

    r_s = 1.0
    GM = 0.5 * r_s
    world.add_body(
        {
            "name": "史瓦西黑洞 (r_s = 2GM/c² = 1.0)",
            "role": "black_hole",
            "fixed": True,
            "x": 0.0,
            "y": 0.0,
            "r_s": r_s,
            "radius": r_s,
            "rest_mass": 0.5,
            "color": "#f5a623",
        }
    )

    r_p = 8.0
    a_orb = 13.0
    e_orb = (a_orb - r_p) / a_orb
    p_slr = a_orb * (1.0 - e_orb * e_orb)
    L_orb = math.sqrt(GM * p_slr)
    u_phi0 = L_orb / r_p

    star_gr = world.add_body(
        {
            "name": "相对论进动恒星 S2 (Δφ = 6πGM / [c²a(1-e²)])",
            "role": "star",
            "fixed": False,
            "x": r_p,
            "y": 0.0,
            "vx": 0.0,
            "vy": u_phi0,
            "ux": 0.0,
            "uy": u_phi0,
            "rest_mass": 1.0,
            "radius": 0.42,
            "color": "#f5a623",
            "max_trail": 1200,
        }
    )

    world.add_body(
        {
            "name": "牛顿闭合椭圆参照星 (Δφ = 0°)",
            "role": "newton_ref",
            "fixed": False,
            "newtonian_only": True,
            "x": r_p,
            "y": 0.0,
            "vx": 0.0,
            "vy": u_phi0,
            "rest_mass": 1.0,
            "radius": 0.30,
            "color": "#38d9f5",
            "max_trail": 1200,
        }
    )

    world.capture_authored_state()
    return star_gr.id


def gravitational_lensing(world: RelativisticWorld) -> int | None:
    """Exact Schwarzschild Null Geodesics: Einstein 4GM/(c²b) deflection, Photon Sphere 1.5r_s & Shadow b_c=2.598r_s."""
    world.clear()
    world.physics_mode = "gr_schwarzschild"
    world.c = 1.0
    world.G = 1.0
    world.length_unit = "r_s"
    world.time_unit = "r_s/c"
    world.time_scale = 8.0
    world.substeps = 36

    r_s = 1.0
    bh = world.add_body(
        {
            "name": "引力透镜黑洞 (视界 r_s=1, 光子球 1.5r_s, 阴影 b_c=2.598r_s)",
            "role": "black_hole",
            "fixed": True,
            "x": 0.0,
            "y": 0.0,
            "r_s": r_s,
            "radius": r_s,
            "rest_mass": 0.5,
            "color": "#f5a623",
        }
    )

    impacts = [
        (1.6, "#fb7185", "被视界俘获光子 (b=1.6 < 2.60 r_s)"),
        (2.45, "#fb7185", "亚临界坠落光子 (b=2.45 < 2.60 r_s)"),
        (2.62, "#fde047", "光子球掠射光子 (b=2.62 ≈ b_c)"),
        (3.4, "#f5a623", "强场引力偏折光子 (b=3.4 r_s)"),
        (5.0, "#38d9f5", "爱因斯坦透镜光子 (b=5.0 r_s)"),
        (8.0, "#60a5fa", "弱场爱因斯坦偏折 (b=8.0 r_s, α≈2r_s/b)"),
        (-2.62, "#fde047", "对称下侧光子球掠射 (b=-2.62 r_s)"),
        (-3.4, "#f5a623", "对称下侧强场偏折 (b=-3.4 r_s)"),
        (-5.0, "#38d9f5", "对称下侧引力透镜 (b=-5.0 r_s)"),
        (-8.0, "#60a5fa", "对称下侧弱场偏折 (b=-8.0 r_s)"),
    ]

    for b_val, col, label in impacts:
        world.add_photon(
            {
                "name": label,
                "x": -18.0,
                "y": b_val,
                "kx": 1.0,
                "ky": 0.0,
                "b_impact": abs(b_val),
                "wavelength_nm": 530.0,
                "color": col,
                "max_trail": 1200,
            }
        )

    world.capture_authored_state()
    return bh.id


def isco_black_hole(world: RelativisticWorld) -> int | None:
    """Schwarzschild Event Horizon r_s, Innermost Stable Circular Orbit ISCO (3 r_s) & Plunging Orbit."""
    world.clear()
    world.physics_mode = "gr_schwarzschild"
    world.c = 1.0
    world.G = 1.0
    world.length_unit = "r_s"
    world.time_unit = "r_s/c"
    world.time_scale = 14.0
    world.substeps = 40

    r_s = 1.0
    GM = 0.5 * r_s
    world.add_body(
        {
            "name": "超大质量黑洞 (r_s=1, r_ph=1.5, ISCO=3.0 r_s)",
            "role": "black_hole",
            "fixed": True,
            "x": 0.0,
            "y": 0.0,
            "r_s": r_s,
            "radius": r_s,
            "rest_mass": 0.5,
            "color": "#f5a623",
        }
    )

    def u_circ(r: float) -> float:
        return math.sqrt(GM / (r - 1.5 * r_s))

    r_out = 5.5
    world.add_body(
        {
            "name": "外侧稳定圆轨探测器 (r=5.5 r_s > ISCO)",
            "role": "star",
            "x": r_out,
            "y": 0.0,
            "ux": 0.0,
            "uy": u_circ(r_out),
            "vx": 0.0,
            "vy": u_circ(r_out),
            "rest_mass": 1.0,
            "radius": 0.24,
            "color": "#34d399",
            "max_trail": 900,
        }
    )

    r_isco = 3.0
    isco_probe = world.add_body(
        {
            "name": "ISCO 最内稳定圆轨 (r = 3 r_s = 6M)",
            "role": "star",
            "x": 0.0,
            "y": r_isco,
            "ux": -u_circ(r_isco),
            "uy": 0.0,
            "vx": -u_circ(r_isco),
            "vy": 0.0,
            "rest_mass": 1.0,
            "radius": 0.24,
            "color": "#f5a623",
            "max_trail": 900,
        }
    )

    r_in = 2.6
    u_in = u_circ(r_in) * 0.96
    world.add_body(
        {
            "name": "亚 ISCO 坠落吸积体 (r=2.6 r_s < 3r_s → 坠入视界!)",
            "role": "particle",
            "x": -r_in,
            "y": 0.0,
            "ux": 0.0,
            "uy": -u_in,
            "vx": 0.0,
            "vy": -u_in,
            "rest_mass": 1.0,
            "radius": 0.22,
            "color": "#fb7185",
            "max_trail": 900,
        }
    )

    world.capture_authored_state()
    return isco_probe.id


def gravitational_redshift(world: RelativisticWorld) -> int | None:
    """Gravitational Time Dilation dτ/dt = √(1 - r_s/r) & Gravitational Redshift 1+z = (1 - r_s/r)^(-1/2)."""
    world.clear()
    world.physics_mode = "gr_schwarzschild"
    world.c = 1.0
    world.G = 1.0
    world.length_unit = "r_s"
    world.time_unit = "r_s/c"
    world.time_scale = 2.2
    world.substeps = 24

    r_s = 1.0
    world.add_body(
        {
            "name": "致密相对论星体 / 黑洞 (r_s = 1.0)",
            "role": "black_hole",
            "fixed": True,
            "x": -4.5,
            "y": 0.0,
            "r_s": r_s,
            "radius": r_s,
            "rest_mass": 0.5,
            "color": "#f5a623",
        }
    )

    clk1 = world.add_body(
        {
            "name": "近视界原子钟 A (r=1.35 r_s, dτ/dt=0.509)",
            "role": "clock",
            "fixed": True,
            "x": -4.5 + 1.35,
            "y": 0.0,
            "radius": 0.28,
            "color": "#fb7185",
        }
    )
    world.add_body(
        {
            "name": "中场原子钟 B (r=2.50 r_s, dτ/dt=0.775)",
            "role": "clock",
            "fixed": True,
            "x": -4.5 + 2.50,
            "y": 0.0,
            "radius": 0.28,
            "color": "#f5a623",
        }
    )
    world.add_body(
        {
            "name": "远场基准原子钟 C (r=8.50 r_s, dτ/dt=0.939)",
            "role": "clock",
            "fixed": True,
            "x": -4.5 + 8.50,
            "y": 0.0,
            "radius": 0.28,
            "color": "#38d9f5",
        }
    )

    for dy, label in (
        (0.5, "引力红移光子束 1 (420nm → 红移至 680nm+)"),
        (-0.5, "引力红移光子束 2 (420nm → 红移)"),
    ):
        r_e = math.hypot(1.35, dy)
        world.add_photon(
            {
                "name": label,
                "x": -4.5 + 1.35,
                "y": dy,
                "kx": 1.0,
                "ky": 0.0,
                "emit_r": r_e,
                "wavelength_nm": 420.0,
                "color": "#60a5fa",
                "max_trail": 900,
            }
        )

    world.capture_authored_state()
    return clk1.id


def shapiro_time_delay(world: RelativisticWorld) -> int | None:
    """Shapiro Fourth Test of GR: Coordinate Light Slowdown v_coord = c(1 - r_s/r) & Radar Echo Lag."""
    world.clear()
    world.physics_mode = "gr_schwarzschild"
    world.c = 1.0
    world.G = 1.0
    world.length_unit = "r_s"
    world.time_unit = "r_s/c"
    world.time_scale = 5.0
    world.substeps = 36

    r_s = 1.0
    bh = world.add_body(
        {
            "name": "致密太阳/黑洞引力阱 (夏皮罗延迟 r_s=1.0)",
            "role": "black_hole",
            "fixed": True,
            "x": 0.0,
            "y": 0.0,
            "r_s": r_s,
            "radius": r_s,
            "rest_mass": 0.5,
            "color": "#f5a623",
        }
    )

    world.add_body(
        {
            "name": "地球雷达发射站 (x = -16 r_s)",
            "role": "clock",
            "fixed": True,
            "x": -16.0,
            "y": 0.0,
            "radius": 0.42,
            "color": "#38d9f5",
        }
    )
    world.add_body(
        {
            "name": "金星/深空雷达接收站 (x = +16 r_s)",
            "role": "star",
            "fixed": True,
            "x": 16.0,
            "y": 0.0,
            "radius": 0.42,
            "color": "#a855f7",
        }
    )

    # 1. Flat-spacetime reference pulse (strictly v = c, zero Shapiro delay)
    world.add_photon(
        {
            "name": "平直时空基准光脉冲 (v ≡ c, 无夏皮罗延迟)",
            "x": -16.0,
            "y": 7.8,
            "kx": 1.0,
            "ky": 0.0,
            "flat_reference": True,
            "wavelength_nm": 470.0,
            "color": "#38d9f5",
            "max_trail": 1000,
        }
    )
    # 2. Mid-field radar pulse (b = 5.5 r_s, exact Schwarzschild null coordinate time dt/dλ = E/(1-r_s/r))
    world.add_photon(
        {
            "name": "中场引力延迟雷达波 (b = 5.5 r_s)",
            "x": -16.0,
            "y": 5.5,
            "kx": 1.0,
            "ky": 0.0,
            "shapiro_delay_active": True,
            "b_impact": 5.5,
            "wavelength_nm": 530.0,
            "color": "#a855f7",
            "max_trail": 1000,
        }
    )
    # 3. Strong grazing radar pulse (b = 3.2 r_s, pronounced Shapiro lag + lensing deflection!)
    world.add_photon(
        {
            "name": "强场掠射夏皮罗延迟波 (b = 3.2 r_s, 显著滞后!)",
            "x": -16.0,
            "y": 3.2,
            "kx": 1.0,
            "ky": 0.0,
            "shapiro_delay_active": True,
            "b_impact": 3.2,
            "wavelength_nm": 585.0,
            "color": "#f5a623",
            "max_trail": 1000,
        }
    )

    world.capture_authored_state()
    return bh.id


def tidal_spaghettification(world: RelativisticWorld) -> int | None:
    """Black Hole Tidal Disruption & Spaghettification: Radial Stretching (+2GM/r³) & Transverse Squeeze."""
    world.clear()
    world.physics_mode = "gr_schwarzschild"
    world.c = 1.0
    world.G = 1.0
    world.length_unit = "r_s"
    world.time_unit = "r_s/c"
    world.time_scale = 12.0
    world.substeps = 44

    r_s = 1.0
    world.add_body(
        {
            "name": "潮汐撕裂黑洞 (r_s = 1.0, 洛希潮汐张量 ~ 2GM/r³)",
            "role": "black_hole",
            "fixed": True,
            "x": 0.0,
            "y": 0.0,
            "r_s": r_s,
            "radius": r_s,
            "rest_mass": 0.5,
            "color": "#f5a623",
        }
    )

    # Circular star cluster (1 core + 16 perimeter fragments, R_star = 0.65 r_s) on a close TDE grazing trajectory:
    # Stretches >3.8× along major axis and compresses <0.5× transversely into a luminous 7.8:1 tidal stream!
    cx, cy = 9.0, 0.0
    r_star = 0.65
    u_x0, u_y0 = -0.12, 0.24

    core = world.add_body(
        {
            "name": "恒星核心质元 (径向拉伸 · 横向挤压面条化)",
            "role": "star",
            "fixed": False,
            "x": cx,
            "y": cy,
            "vx": u_x0,
            "vy": u_y0,
            "ux": u_x0,
            "uy": u_y0,
            "rest_mass": 1.0,
            "radius": 0.16,
            "color": "#fde047",
            "max_trail": 600,
        }
    )

    n_ring = 16
    for k in range(n_ring):
        ang = (k * math.tau) / n_ring
        fx = cx + r_star * math.cos(ang)
        fy = cy + r_star * math.sin(ang)
        # Color inner (near-BH) side coral-pink and outer side cyan so radial tidal stretch stands out!
        col = "#fb7185" if math.cos(ang) < -0.2 else ("#38d9f5" if math.cos(ang) > 0.2 else "#f5a623")
        world.add_body(
            {
                "name": f"潮汐星体碎片_{k + 1}",
                "role": "particle",
                "fixed": False,
                "x": fx,
                "y": fy,
                "vx": u_x0,
                "vy": u_y0,
                "ux": u_x0,
                "uy": u_y0,
                "rest_mass": 0.1,
                "radius": 0.13,
                "color": col,
                "max_trail": 450,
            }
        )

    world.capture_authored_state()
    return core.id


# ==================== II. KERR SPINNING BH, GRAVITATIONAL WAVES & EXTREME GR (5) ====================


def _kerr_ur_mag(r: float, M: float, a: float, e_spec: float, l_spec: float) -> float:
    val = (
        e_spec * e_spec
        - 1.0
        + 2.0 * M / r
        + (a * a * (e_spec * e_spec - 1.0) - l_spec * l_spec) / (r * r)
        + 2.0 * M * ((l_spec - a * e_spec) ** 2) / (r**3)
    )
    return math.sqrt(max(0.0, val))


def kerr_frame_dragging(world: RelativisticWorld) -> int | None:
    """Exact Kerr Spinning Black Hole (a* = 0.95): Ergosphere (2M), ZAMO Lense-Thirring Swirl & Prograde/Retrograde."""
    world.clear()
    world.physics_mode = "gr_kerr"
    world.c = 1.0
    world.G = 1.0
    world.length_unit = "M"
    world.time_unit = "M/c"
    world.time_scale = 8.5
    world.substeps = 40

    M = 1.0
    spin_a = 0.95
    a = spin_a * M  # r_+ = 1.3122 M, r_ergo = 2.000 M

    world.add_body(
        {
            "name": "克尔高速旋转黑洞 (a*=0.95, 视界 r₊=1.31M, 能层 2M)",
            "role": "black_hole",
            "fixed": True,
            "x": 0.0,
            "y": 0.0,
            "r_s": 2.0 * M,
            "spin_a": spin_a,
            "radius": 2.0 * M,
            "rest_mass": M,
            "color": "#a855f7",
        }
    )

    # 1. ZAMO (Zero Angular Momentum L=0) dropped from r=4.6 M:
    # Despite L=0, Lense-Thirring frame dragging twists it strongly prograde (dphi/dtau = 2MaE/(r*Delta) > 0)!
    r_z = 4.6
    e_z = 0.98
    ur_z = -_kerr_ur_mag(r_z, M, a, e_z, 0.0)
    zamo = world.add_body(
        {
            "name": "零角动量 ZAMO 探测器 (L≡0 仍被参考系拖拽正向旋涡!)",
            "role": "star",
            "fixed": False,
            "x": r_z,
            "y": 0.0,
            "rest_mass": 1.0,
            "gr_energy": e_z,
            "gr_ang_mom": 0.0,
            "kerr_r": r_z,
            "kerr_phi": 0.0,
            "kerr_ur": ur_z,
            "radius": 0.24,
            "color": "#38d9f5",
            "max_trail": 900,
        }
    )

    # 2. Stable Close Prograde Orbit (L = +2.85, E = 0.940, r0 = 5.2 M -> strictly on-shell R(5.2)>0!)
    r_pro = 5.2
    e_pro, l_pro = 0.940, 2.85
    ur_pro = -_kerr_ur_mag(r_pro, M, a, e_pro, l_pro)
    world.add_body(
        {
            "name": "顺行近视界稳定轨 (L=+2.85, 自旋大幅缩小 ISCO!)",
            "role": "star",
            "fixed": False,
            "x": 0.0,
            "y": r_pro,
            "rest_mass": 1.0,
            "gr_energy": e_pro,
            "gr_ang_mom": l_pro,
            "kerr_r": r_pro,
            "kerr_phi": 0.5 * math.pi,
            "kerr_ur": ur_pro,
            "radius": 0.24,
            "color": "#34d399",
            "max_trail": 1100,
        }
    )

    # 3. Retrograde probe (L = -1.60, E = 1.00) dropped from r = 5.2 M:
    # Starts orbiting clockwise (dphi/dtau < 0), then inside ergosphere (r < 2M) frame dragging FORCES it prograde!
    r_ret = 5.2
    e_ret, l_ret = 1.00, -1.60
    ur_ret = -_kerr_ur_mag(r_ret, M, a, e_ret, l_ret)
    world.add_body(
        {
            "name": "逆行入能层探测器 (L=-1.60 → 进入 2M 能层被迫反转顺行!)",
            "role": "particle",
            "fixed": False,
            "x": -r_ret,
            "y": 0.0,
            "rest_mass": 1.0,
            "gr_energy": e_ret,
            "gr_ang_mom": l_ret,
            "kerr_r": r_ret,
            "kerr_phi": math.pi,
            "kerr_ur": ur_ret,
            "radius": 0.22,
            "color": "#fb7185",
            "max_trail": 900,
        }
    )

    world.capture_authored_state()
    return zamo.id


def penrose_energy_extraction(world: RelativisticWorld) -> int | None:
    """Exact Wald/Penrose Ergosphere Energy Extraction (a*=0.99): Negative-Energy Plunge E_A<0 & Escape E_B>E_0."""
    world.clear()
    world.physics_mode = "gr_kerr"
    world.c = 1.0
    world.G = 1.0
    world.length_unit = "M"
    world.time_unit = "M/c"
    world.time_scale = 12.5
    world.substeps = 48

    M = 1.0
    spin_a = 0.99
    a = spin_a * M  # r_+ = 1.1411 M, r_ergo = 2.000 M

    world.add_body(
        {
            "name": "近极端克尔旋转黑洞 (a*=0.99, 视界 1.14M, 能层 2M)",
            "role": "black_hole",
            "fixed": True,
            "x": 0.0,
            "y": 0.0,
            "r_s": 2.0 * M,
            "spin_a": spin_a,
            "radius": 2.0 * M,
            "rest_mass": M,
            "color": "#a855f7",
        }
    )

    # Incoming mother probe (m0=1.0, E0=1.0, L0=2.185 < L_IBCO=2.20) plunges smoothly deep inside ergosphere (r < 2M)!
    # At r <= 1.30 M, exact Wald ZAMO-tetrad split produces Fragment A (E_A = -0.049 < 0 plunging into BH)
    # and Fragment B (E_B = E_0 - E_A = +1.049 > E_0 escaping to infinity — pure rotational energy extraction!).
    r0 = 6.0
    phi0 = -0.45
    e0 = 1.0
    l0 = 2.185
    ur0 = -_kerr_ur_mag(r0, M, a, e0, l0)

    probe = world.add_body(
        {
            "name": "彭罗斯能层母探测器 (E₀=1.0 → 裂变逃逸获能 E_B > E₀!)",
            "role": "starship",
            "fixed": False,
            "x": r0 * math.cos(phi0),
            "y": r0 * math.sin(phi0),
            "rest_mass": 1.0,
            "gr_energy": e0,
            "gr_ang_mom": l0,
            "kerr_r": r0,
            "kerr_phi": phi0,
            "kerr_ur": ur0,
            "penrose_split_r": 1.30,
            "radius": 0.28,
            "color": "#f5a623",
            "max_trail": 1000,
        }
    )

    world.capture_authored_state()
    return probe.id


def black_hole_slingshot_zoom_whirl(world: RelativisticWorld) -> int | None:
    """Extreme Strong-Field Schwarzschild Homoclinic Zoom-Whirl Orbit vs Mild Newtonian Ellipse."""
    world.clear()
    world.physics_mode = "gr_schwarzschild"
    world.c = 1.0
    world.G = 1.0
    world.length_unit = "r_s"
    world.time_unit = "r_s/c"
    world.time_scale = 34.0
    world.substeps = 48

    r_s = 1.0
    GM = 0.5 * r_s
    world.add_body(
        {
            "name": "强场史瓦西黑洞 (r_s=1.0, 近视界 Zoom-Whirl 涡旋区)",
            "role": "black_hole",
            "fixed": True,
            "x": 0.0,
            "y": 0.0,
            "r_s": r_s,
            "radius": r_s,
            "rest_mass": 0.5,
            "color": "#f5a623",
        }
    )

    # Exact homoclinic Schwarzschild zoom-whirl calculation (apoapsis r_a = 11.5 r_s):
    # Double unstable root u_u = (1 - 1/11.5)/2 = 10.5/23 => r_u = 2.19048 r_s
    # L_hom = sqrt(0.5 * r_u^2 / (r_u - 1.5)) = 1.864011; nudge L = 1.0018 * L_hom = 1.86737
    # => zooms in from 11.5 r_s, whirls ~2 full turns near r ≈ 2.27 r_s, then zooms back out!
    r_a = 11.5
    r_u = 2.0 / (1.0 - 1.0 / r_a)
    L_hom = math.sqrt((GM * r_u * r_u) / (r_u - 1.5 * r_s))
    L_zw = L_hom * 1.0018
    u_phi0 = L_zw / r_a

    zw_star = world.add_body(
        {
            "name": "强场 Zoom-Whirl 涡旋恒星 (急坠→多圈狂旋→弹出!)",
            "role": "star",
            "fixed": False,
            "x": r_a,
            "y": 0.0,
            "vx": 0.0,
            "vy": u_phi0,
            "ux": 0.0,
            "uy": u_phi0,
            "rest_mass": 1.0,
            "radius": 0.34,
            "color": "#f5a623",
            "max_trail": 1600,
        }
    )

    # Identical initial conditions in Newtonian gravity only make a mild ellipse (r_p = 5.0 r_s)!
    world.add_body(
        {
            "name": "同初态牛顿对照星 (仅平淡闭合椭圆 r_p=5.0 r_s)",
            "role": "newton_ref",
            "fixed": False,
            "newtonian_only": True,
            "x": r_a,
            "y": 0.0,
            "vx": 0.0,
            "vy": u_phi0,
            "rest_mass": 1.0,
            "radius": 0.24,
            "color": "#38d9f5",
            "max_trail": 1200,
        }
    )

    world.capture_authored_state()
    return zw_star.id


def binary_inspiral_gw(world: RelativisticWorld) -> int | None:
    """Binary Black Hole 1PN + 2.5PN Peters-Mathews Gravitational Wave Inspiral & Chirp Merger."""
    world.clear()
    world.physics_mode = "gr_binary_gw"
    world.c = 1.0
    world.G = 1.0
    world.gw_strength = 1.0
    world.length_unit = "r_s"
    world.time_unit = "r_s/c"
    world.time_scale = 26.0
    world.substeps = 36

    m1, m2 = 0.5, 0.5
    M = m1 + m2
    r0 = 7.0
    v_rel = math.sqrt((world.G * M) / (r0 - 3.0 * world.G * M / (world.c * world.c)))

    bh1 = world.add_body(
        {
            "name": "旋进主黑洞 M₁ (GW 2.5PN 辐射衰减)",
            "role": "black_hole",
            "fixed": False,
            "x": 0.5 * r0,
            "y": 0.0,
            "vx": 0.0,
            "vy": 0.5 * v_rel,
            "rest_mass": m1,
            "r_s": 0.9,
            "radius": 0.9,
            "color": "#f5a623",
            "max_trail": 900,
        }
    )

    world.add_body(
        {
            "name": "旋进伴黑洞 M₂ (引力波啁啾并合)",
            "role": "black_hole",
            "fixed": False,
            "x": -0.5 * r0,
            "y": 0.0,
            "vx": 0.0,
            "vy": -0.5 * v_rel,
            "rest_mass": m2,
            "r_s": 0.9,
            "radius": 0.9,
            "color": "#a855f7",
            "max_trail": 900,
        }
    )

    world.capture_authored_state()
    return bh1.id


def eccentric_gw_circularization(world: RelativisticWorld) -> int | None:
    """Eccentric Binary BH Exact 1.0× 2.5PN Damour-Deruelle / Peters-Mathews Orbital Circularization."""
    world.clear()
    world.physics_mode = "gr_binary_gw"
    world.c = 1.0
    world.G = 1.0
    world.gw_strength = 1.0  # Exact 1.0× physical 2.5PN Peters-Mathews (ZERO fudge factor!)
    world.length_unit = "r_s"
    world.time_unit = "r_s/c"
    world.time_scale = 110.0
    world.substeps = 64

    # Launch at apoapsis r_a = 26.0 with v_rel = 0.77 * sqrt(GM/r_a) -> exact 1.0× 2.5PN circularizes e: 0.37 -> 0 -> merger!
    m1, m2 = 0.5, 0.5
    M = m1 + m2
    r_a = 26.0
    v_rel = 0.77 * math.sqrt((world.G * M) / r_a)

    bh1 = world.add_body(
        {
            "name": "高偏心双黑洞 M₁ (e₀≈0.37 → 引力波圆化旋进)",
            "role": "black_hole",
            "fixed": False,
            "x": 0.5 * r_a,
            "y": 0.0,
            "vx": 0.0,
            "vy": 0.5 * v_rel,
            "rest_mass": m1,
            "r_s": 0.85,
            "radius": 0.85,
            "color": "#f5a623",
            "max_trail": 1400,
        }
    )

    world.add_body(
        {
            "name": "高偏心双黑洞 M₂ (近心点引力波脉冲辐射)",
            "role": "black_hole",
            "fixed": False,
            "x": -0.5 * r_a,
            "y": 0.0,
            "vx": 0.0,
            "vy": -0.5 * v_rel,
            "rest_mass": m2,
            "r_s": 0.85,
            "radius": 0.85,
            "color": "#38d9f5",
            "max_trail": 1400,
        }
    )

    L0 = r_a * v_rel
    e_orb0 = 0.5 * v_rel * v_rel - (world.G * M) / r_a - (world.G * M * L0 * L0) / (r_a**3)
    world.gw_eccentricity = math.sqrt(max(0.0, 1.0 + (2.0 * e_orb0 * L0 * L0) / ((world.G * M) ** 2)))
    world.capture_authored_state()
    return bh1.id


# ==================== III. SPECIAL RELATIVITY, ABERRATION & HIGH-ENERGY PHYSICS (8) ====================


def twin_paradox_dilation(world: RelativisticWorld) -> int | None:
    """Twin Paradox: Earth Twin vs Relativistic Starship at β = 0.866c (γ = 2.000, L = 0.5 L0, Δτ = Δt / 2)."""
    world.clear()
    world.physics_mode = "sr_kinematics"
    world.c = 1.0
    world.length_unit = "ly"
    world.time_unit = "yr"
    world.time_scale = 2.0
    world.substeps = 24

    beta = math.sqrt(3.0) * 0.5
    dist_star = 8.660254

    world.add_body(
        {
            "name": "地球留守双生子 A (v = 0, τ_A = t)",
            "role": "clock",
            "fixed": True,
            "x": 0.0,
            "y": 1.6,
            "radius": 0.42,
            "color": "#38d9f5",
        }
    )

    ship = world.add_body(
        {
            "name": "星际飞船双生子 B (β=0.866c, γ=2.0, 尺缩 50%)",
            "role": "starship",
            "fixed": False,
            "x": 0.0,
            "y": -0.6,
            "vx": beta,
            "vy": 0.0,
            "rest_mass": 1.0,
            "radius": 0.55,
            "turnaround_dist": dist_star,
            "cruise_beta": beta,
            "color": "#f5a623",
            "max_trail": 800,
        }
    )

    world.add_body(
        {
            "name": "目标恒星系 (距地球 D = 8.66 光年)",
            "role": "star",
            "fixed": True,
            "x": dist_star,
            "y": -0.6,
            "radius": 0.45,
            "color": "#a855f7",
        }
    )

    world.capture_authored_state()
    return ship.id


def velocity_addition_beaming(world: RelativisticWorld) -> int | None:
    """Einstein Velocity Addition (0.8c ⊕ 0.8c = 0.9756c < c) & Relativistic Headlight Aberration Cone."""
    world.clear()
    world.physics_mode = "sr_kinematics"
    world.c = 1.0
    world.length_unit = "ly"
    world.time_unit = "yr"
    world.time_scale = 2.0
    world.substeps = 24

    u_ship = 0.80
    v_rel_prime = 0.80
    v_einstein = (u_ship + v_rel_prime) / (1.0 + u_ship * v_rel_prime)  # exact 0.97560976 c!

    # Upper track: Relativistic cruiser (0.80c) + forward probe (0.9756c) + Light pulse (1.000c) + Galilean ghost (1.60c)
    world.add_body(
        {
            "name": "相对论母舰 (u = 0.80c)",
            "role": "starship",
            "fixed": False,
            "x": -8.0,
            "y": 3.8,
            "vx": u_ship,
            "vy": 0.0,
            "rest_mass": 2.0,
            "radius": 0.48,
            "color": "#38d9f5",
            "max_trail": 600,
        }
    )

    probe = world.add_body(
        {
            "name": "前射相对论探测艇 (0.8c ⊕ 0.8c = 0.9756c < c!)",
            "role": "starship",
            "fixed": False,
            "x": -8.0,
            "y": 2.4,
            "vx": v_einstein,
            "vy": 0.0,
            "rest_mass": 0.5,
            "radius": 0.42,
            "color": "#f5a623",
            "max_trail": 600,
        }
    )

    # Exact massless photon benchmark pulse (strictly v ≡ 1.000000c, zero mass!)
    world.add_photon(
        {
            "name": "光速不可逾越基准脉冲 (v ≡ 1.000c)",
            "x": -8.0,
            "y": 1.1,
            "kx": 1.0,
            "ky": 0.0,
            "wavelength_nm": 575.0,
            "color": "#fde047",
            "max_trail": 600,
        }
    )

    world.add_body(
        {
            "name": "伽利略叠加错误幽灵 (0.8+0.8 = 1.60c 违法超光速!)",
            "role": "newton_ref",
            "newtonian_only": True,
            "fixed": False,
            "x": -8.0,
            "y": -0.2,
            "vx": u_ship + v_rel_prime,
            "vy": 0.0,
            "rest_mass": 0.5,
            "radius": 0.26,
            "color": "#fb7185",
            "max_trail": 600,
        }
    )

    # Lower track: Relativistic Headlight Beaming (β = 0.85c) — 12 isotropic ship-frame photons aberrated forward!
    beta_b = 0.85
    gamma_b = 1.0 / math.sqrt(1.0 - beta_b * beta_b)
    world.add_body(
        {
            "name": "相对论探照灯发射舰 (β=0.85c, 各向同性光束前向聚束!)",
            "role": "starship",
            "fixed": False,
            "x": -7.5,
            "y": -3.8,
            "vx": beta_b,
            "vy": 0.0,
            "rest_mass": 1.0,
            "radius": 0.44,
            "color": "#a855f7",
            "max_trail": 600,
        }
    )

    n_rays = 12
    for k in range(n_rays):
        th_p = (k * math.tau) / n_rays
        cp = math.cos(th_p)
        sp = math.sin(th_p)
        denom = 1.0 + beta_b * cp
        # Exact relativistic aberration + relativistic Doppler shift!
        cos_th = (cp + beta_b) / denom
        sin_th = sp / (gamma_b * denom)
        doppler = gamma_b * denom  # freq_lab / freq_ship = gamma*(1 + beta*cos(th'))
        wl = max(390.0, min(700.0, 540.0 / doppler))
        col = "#60a5fa" if doppler > 1.25 else ("#fde047" if doppler > 0.85 else "#fb7185")
        world.add_photon(
            {
                "name": f"光行差聚束光子_{k + 1}",
                "x": -7.5,
                "y": -3.8,
                "kx": cos_th,
                "ky": sin_th,
                "wavelength_nm": wl,
                "color": col,
                "max_trail": 700,
            }
        )

    world.capture_authored_state()
    return probe.id


def muon_atmospheric_decay(world: RelativisticWorld) -> int | None:
    """Cosmic-Ray Muon Atmospheric Survival: Proper Lifetime τ₀ = 0.66 km/c Extended by γ = 7–18×."""
    world.clear()
    world.physics_mode = "sr_kinematics"
    world.c = 1.0
    world.length_unit = "km"
    world.time_unit = "km/c"
    world.time_scale = 2.4
    world.substeps = 30

    tau0 = 0.66  # exact muon mean lifetime c*tau0 = 2.197 us * c = 0.659 km!

    # Ground sea-level detector marker (y = 0 km) and upper-atmosphere creation marker (y = 10 km)
    world.add_body(
        {
            "name": "海平面 μ子探测器基准桩 (海拔 y = 0 km)",
            "role": "clock",
            "fixed": True,
            "x": 0.0,
            "y": 0.0,
            "radius": 0.30,
            "color": "#34d399",
        }
    )

    # 1. Newtonian non-dilated muon (decays after only 0.657 km at y = 9.34 km — NEVER reaches sea level!)
    world.add_body(
        {
            "name": "牛顿无钟慢 μ子 (v=0.995c, γ≡1 → 仅飞 0.66km 衰变!)",
            "role": "newton_ref",
            "newtonian_only": True,
            "fixed": False,
            "x": -4.5,
            "y": 10.0,
            "vx": 0.0,
            "vy": -0.995,
            "rest_mass": 0.1057,
            "decay_tau0": tau0,
            "radius": 0.24,
            "color": "#fb7185",
            "max_trail": 600,
        }
    )

    # 2. Mid-energy relativistic muon (β = 0.990c, γ = 7.09 -> survives 4.63 km)
    world.add_body(
        {
            "name": "中能相对论 μ子 (β=0.990c, γ=7.1 → 存活 4.63km)",
            "role": "particle",
            "fixed": False,
            "x": -1.5,
            "y": 10.0,
            "vx": 0.0,
            "vy": -0.990,
            "rest_mass": 0.1057,
            "decay_tau0": tau0,
            "radius": 0.26,
            "color": "#f5a623",
            "max_trail": 600,
        }
    )

    # 3. High-energy relativistic muon (β = 0.995c, γ = 10.01 -> survives 6.57 km)
    world.add_body(
        {
            "name": "高能相对论 μ子 (β=0.995c, γ=10.0 → 存活 6.57km)",
            "role": "particle",
            "fixed": False,
            "x": 1.5,
            "y": 10.0,
            "vx": 0.0,
            "vy": -0.995,
            "rest_mass": 0.1057,
            "decay_tau0": tau0,
            "radius": 0.28,
            "color": "#38d9f5",
            "max_trail": 600,
        }
    )

    # 4. Ultra-relativistic cosmic muon (β = 0.9985c, γ = 18.26 -> survives 12.0 km, penetrates 10 km atmosphere!)
    ultra = world.add_body(
        {
            "name": "超高能宇宙线 μ子 (β=0.9985c, γ=18.3 → 穿透 10km 抵海面!)",
            "role": "particle",
            "fixed": False,
            "x": 4.5,
            "y": 10.0,
            "vx": 0.0,
            "vy": -0.9985,
            "rest_mass": 0.1057,
            "decay_tau0": tau0,
            "radius": 0.30,
            "color": "#34d399",
            "max_trail": 600,
        }
    )

    world.capture_authored_state()
    return ultra.id


def relativistic_synchrotron(world: RelativisticWorld) -> int | None:
    """Relativistic Synchrotron: R_rel = γ m0 v / (qB) = 2.0 R_classical at β = 0.866c (γ = 2.0)."""
    world.clear()
    world.physics_mode = "sr_kinematics"
    world.c = 1.0
    world.magnetic_bz = 0.35
    world.length_unit = "km"
    world.time_unit = "km/c"
    world.time_scale = 8.0
    world.substeps = 36

    beta = math.sqrt(3.0) * 0.5
    p_rel = world.add_body(
        {
            "name": "相对论质子 (β=0.866c, γ=2.0 → R_rel = 2·R_cl)",
            "role": "particle",
            "x": 0.0,
            "y": 0.0,
            "vx": beta,
            "vy": 0.0,
            "charge": 1.0,
            "rest_mass": 1.0,
            "radius": 0.28,
            "color": "#f5a623",
            "max_trail": 1000,
        }
    )

    world.add_body(
        {
            "name": "经典牛顿参照质子 (γ≡1 → R_cl = mv/qB)",
            "role": "newton_ref",
            "newtonian_only": True,
            "x": 0.0,
            "y": 0.0,
            "vx": beta,
            "vy": 0.0,
            "charge": 1.0,
            "rest_mass": 1.0,
            "radius": 0.22,
            "color": "#38d9f5",
            "max_trail": 1000,
        }
    )

    world.capture_authored_state()
    return p_rel.id


def relativistic_collider(world: RelativisticWorld) -> int | None:
    """Relativistic 4-Momentum Collider: Elastic opening angle < 90° & Inelastic Rest-Mass Creation M = 2γm0."""
    world.clear()
    world.physics_mode = "sr_kinematics"
    world.c = 1.0
    world.length_unit = "km"
    world.time_unit = "km/c"
    world.time_scale = 4.0
    world.substeps = 40

    p_inc = world.add_body(
        {
            "name": "上束：相对论入射质子 (β=0.80c, γ=5/3)",
            "role": "particle",
            "x": -5.5,
            "y": 2.95,
            "vx": 0.80,
            "vy": 0.0,
            "rest_mass": 1.0,
            "radius": 0.40,
            "collision_mode": "elastic",
            "color": "#f5a623",
        }
    )
    world.add_body(
        {
            "name": "上束：静止等质量靶质子 (弹碰张角 θ₁+θ₂ < 90°!)",
            "role": "particle",
            "x": 0.0,
            "y": 2.55,
            "vx": 0.0,
            "vy": 0.0,
            "rest_mass": 1.0,
            "radius": 0.40,
            "collision_mode": "elastic",
            "color": "#38d9f5",
        }
    )

    world.add_body(
        {
            "name": "下束：左对撞粒子 (β=+0.80c, m₀=1)",
            "role": "particle",
            "x": -5.5,
            "y": -2.2,
            "vx": 0.80,
            "vy": 0.0,
            "rest_mass": 1.0,
            "radius": 0.40,
            "collision_mode": "inelastic",
            "color": "#fb7185",
        }
    )
    world.add_body(
        {
            "name": "下束：右对撞粒子 (β=-0.80c → 融合静质量 M=3.333)",
            "role": "particle",
            "x": 5.5,
            "y": -2.2,
            "vx": -0.80,
            "vy": 0.0,
            "rest_mass": 1.0,
            "radius": 0.40,
            "collision_mode": "inelastic",
            "color": "#a855f7",
        }
    )

    world.capture_authored_state()
    return p_inc.id


def compton_photon_scattering(world: RelativisticWorld) -> int | None:
    """Exact Compton Photon-Electron Scattering (θ = 60° / 90° / 150°): Δλ = λ_C(1 - cosθ) & 4-Momentum Conservation."""
    world.clear()
    world.physics_mode = "sr_kinematics"
    world.c = 1.0
    world.length_unit = "pm"
    world.time_unit = "pm/c"
    world.time_scale = 2.6
    world.substeps = 40

    lanes = [
        (3.8, 60.0, "#38d9f5", "上束：康普顿 60° 散射电子 (Eγ'=0.667mₑc²)", "上束：γ光子 (Eγ=1.0mₑc², θ=60°)"),
        (0.0, 90.0, "#f5a623", "中束：康普顿 90° 散射电子 (Eγ'=0.500mₑc²)", "中束：γ光子 (Eγ=1.0mₑc², θ=90°)"),
        (-3.8, 150.0, "#fb7185", "下束：康普顿 150° 背散射电子 (Eγ'=0.349mₑc²)", "下束：γ光子 (Eγ=1.0mₑc², θ=150°)"),
    ]

    mid_el_id: int | None = None
    for y_lane, deg, col, el_name, ph_name in lanes:
        el = world.add_body(
            {
                "name": el_name,
                "role": "electron",
                "fixed": False,
                "x": 0.0,
                "y": y_lane,
                "vx": 0.0,
                "vy": 0.0,
                "rest_mass": 1.0,
                "radius": 0.32,
                "color": col,
                "max_trail": 700,
            }
        )
        if deg == 90.0:
            mid_el_id = el.id

        world.add_photon(
            {
                "name": ph_name,
                "x": -6.0,
                "y": y_lane,
                "kx": 1.0,
                "ky": 0.0,
                "energy": 1.0,  # E_gamma = 1.0 * m_e c^2 (511 keV gamma ray!)
                "wavelength_nm": 420.0,
                "compton_scatter_deg": deg,
                "color": "#60a5fa",
                "max_trail": 800,
            }
        )

    world.capture_authored_state()
    return mid_el_id


def relativistic_harmonic_osc(world: RelativisticWorld) -> int | None:
    """Relativistic Hookean Spring Oscillator (d(γmv)/dt = -kx): |v| < c Sawtooth Velocity & Longer Period T_rel > T_cl."""
    world.clear()
    world.physics_mode = "sr_kinematics"
    world.c = 1.0
    world.length_unit = "km"
    world.time_unit = "km/c"
    world.time_scale = 2.6
    world.substeps = 44

    k_sp = 1.5
    x0 = 3.0

    # Upper track: Exact Relativistic Spring Oscillator (E = γm0c² + ½kx² = 7.75 -> v_max = 0.9916c < c!)
    rel_osc = world.add_body(
        {
            "name": "相对论胡克弹簧振子 (k=1.5, v_max=0.992c < c, T_rel > T_cl!)",
            "role": "particle",
            "fixed": False,
            "x": x0,
            "y": 2.2,
            "vx": 0.0,
            "vy": 0.0,
            "rest_mass": 1.0,
            "spring_k": k_sp,
            "spring_ax": 0.0,
            "spring_ay": 2.2,
            "radius": 0.36,
            "color": "#f5a623",
            "max_trail": 700,
        }
    )

    # Lower track: Newtonian Spring Reference (v_max = sqrt(k/m)*x0 = 3.67c > c — violates speed of light!)
    world.add_body(
        {
            "name": "经典牛顿弹簧参照振子 (v_max=3.67c 违法超光速, T_cl=5.13)",
            "role": "newton_ref",
            "newtonian_only": True,
            "fixed": False,
            "x": x0,
            "y": -2.2,
            "vx": 0.0,
            "vy": 0.0,
            "rest_mass": 1.0,
            "spring_k": k_sp,
            "spring_ax": 0.0,
            "spring_ay": -2.2,
            "radius": 0.30,
            "color": "#38d9f5",
            "max_trail": 700,
        }
    )

    world.capture_authored_state()
    return rel_osc.id


def thomas_hyperbolic_rocket(world: RelativisticWorld) -> int | None:
    """Constant 1g Proper-Acceleration Relativistic Starship (Exact Rindler Hyperbolic Worldline)."""
    world.clear()
    world.physics_mode = "sr_kinematics"
    world.c = 1.0
    world.length_unit = "ly"
    world.time_unit = "yr"
    world.time_scale = 1.6
    world.substeps = 36

    alpha = 1.0

    world.add_body(
        {
            "name": "林德勒事件视界参考桩 (x = -c²/α = -1.0 ly)",
            "role": "clock",
            "fixed": True,
            "x": -1.0,
            "y": 0.0,
            "radius": 0.25,
            "color": "#64748b",
        }
    )

    rocket = world.add_body(
        {
            "name": "1g 恒固有加速光子星舰 (α=1.0 ly/yr², v→c 永不超光速)",
            "role": "starship",
            "fixed": False,
            "x": 0.0,
            "y": 0.8,
            "vx": 0.0,
            "vy": 0.0,
            "proper_accel": alpha,
            "proper_accel_dir": (1.0, 0.0),
            "rest_mass": 1.0,
            "radius": 0.55,
            "color": "#f5a623",
            "max_trail": 800,
        }
    )

    # True massless light-cone benchmark photon (strictly v ≡ 1.000000c!)
    world.add_photon(
        {
            "name": "基准光锥脉冲 (v ≡ 1.000c)",
            "x": 0.0,
            "y": -1.1,
            "kx": 1.0,
            "ky": 0.0,
            "wavelength_nm": 575.0,
            "color": "#fde047",
            "max_trail": 800,
        }
    )

    world.capture_authored_state()
    return rocket.id


# ==================== IV. LARGE-SCALE COSMOLOGY, INFLATION & ULTIMATE FATE (3) ====================


def _populate_flrw_galaxies(world: RelativisticWorld) -> int:
    a0 = world.scale_factor_a
    mw = world.add_body(
        {
            "name": "观测者银河系 (共动原点, z=0)",
            "role": "galaxy",
            "fixed": False,
            "x": 0.0,
            "y": 0.0,
            "comoving_x": 0.0,
            "comoving_y": 0.0,
            "radius": 0.34,
            "color": "#38d9f5",
        }
    )

    rings = [
        (5.0, 6, "#60a5fa", "近邻星系团"),
        (11.0, 10, "#f5a623", "中距星系"),
        (18.0, 14, "#fb7185", "深空高红移星系"),
    ]
    idx = 0
    for r_com, count, col, prefix in rings:
        for k in range(count):
            idx += 1
            ang = (k * math.tau) / count + r_com * 0.17
            cx = r_com * math.cos(ang)
            cy = r_com * math.sin(ang)
            x = a0 * cx
            y = a0 * cy
            world.add_body(
                {
                    "name": f"{prefix}_{idx}",
                    "role": "galaxy",
                    "fixed": False,
                    "x": x,
                    "y": y,
                    "vx": world.hubble_h * x,
                    "vy": world.hubble_h * y,
                    "comoving_x": cx,
                    "comoving_y": cy,
                    "redshift_z": world.hubble_h * math.hypot(x, y) / world.c,
                    "radius": 0.24,
                    "color": col,
                }
            )
    return mw.id


def friedmann_cosmology(world: RelativisticWorld) -> int | None:
    """Exact Flat ΛCDM FLRW Expanding Universe (Ω_m=0.30, Ω_Λ=0.70, Ω_k=0)."""
    world.clear()
    world.physics_mode = "cosmology_flrw"
    world.c = 1.0
    world.length_unit = "Gpc"
    world.time_unit = "Gyr"
    world.scale_factor_a = 0.30
    world.hubble_h0 = 0.070
    world.omega_m = 0.30
    world.omega_lambda = 0.70
    world.omega_k = 0.0
    world.time_scale = 2.0
    world.substeps = 20

    a0 = world.scale_factor_a
    world.hubble_h = world.hubble_h0 * math.sqrt(world.omega_m / (a0**3) + world.omega_lambda)
    world.a_dot = world.hubble_h * a0
    om_t = world.omega_m / (a0**3)
    world.decel_q = (0.5 * om_t - world.omega_lambda) / (om_t + world.omega_lambda)

    mw_id = _populate_flrw_galaxies(world)
    world.capture_authored_state()
    return mw_id


def cosmology_big_crunch(world: RelativisticWorld) -> int | None:
    """Closed High-Density Matter Universe (k=+1, Ω_m=2.40, Ω_Λ=0): Exact Turnaround a_max=1.714 & Big Crunch Blueshift."""
    world.clear()
    world.physics_mode = "cosmology_flrw"
    world.c = 1.0
    world.length_unit = "Gpc"
    world.time_unit = "Gyr"
    world.scale_factor_a = 0.45
    world.hubble_h0 = 0.140
    world.omega_m = 2.40
    world.omega_lambda = 0.0
    world.omega_k = 1.0 - world.omega_m - world.omega_lambda  # -1.40 (closed k=+1!)
    world.time_scale = 3.0
    world.substeps = 24

    a0 = world.scale_factor_a
    e2 = world.omega_m / (a0**3) + world.omega_lambda + world.omega_k / (a0**2)
    world.hubble_h = world.hubble_h0 * math.sqrt(max(1e-6, e2))
    world.a_dot = world.hubble_h * a0
    world.decel_q = (0.5 * world.omega_m / (a0**3)) / max(1e-6, e2)

    mw_id = _populate_flrw_galaxies(world)
    world.capture_authored_state()
    return mw_id


def cosmic_inflation_desitter(world: RelativisticWorld) -> int | None:
    """Pure Vacuum de Sitter Exponential Inflation (Ω_m=0, Ω_Λ=1, q≡-1): a(t) = a₀·e^(H₀t) & Static Event Horizon."""
    world.clear()
    world.physics_mode = "cosmology_flrw"
    world.c = 1.0
    world.length_unit = "Gpc"
    world.time_unit = "Gyr"
    world.scale_factor_a = 0.18
    world.hubble_h0 = 0.160
    world.omega_m = 0.0
    world.omega_lambda = 1.0
    world.omega_k = 0.0
    world.time_scale = 1.8
    world.substeps = 24

    a0 = world.scale_factor_a
    world.hubble_h = world.hubble_h0
    world.a_dot = world.hubble_h * a0
    world.decel_q = -1.0

    mw_id = _populate_flrw_galaxies(world)
    world.capture_authored_state()
    return mw_id


REL_TEMPLATES: dict[str, Callable[[RelativisticWorld], int | None]] = {
    "schwarzschild_precession": schwarzschild_precession,
    "gravitational_lensing": gravitational_lensing,
    "isco_black_hole": isco_black_hole,
    "gravitational_redshift": gravitational_redshift,
    "shapiro_time_delay": shapiro_time_delay,
    "tidal_spaghettification": tidal_spaghettification,
    "kerr_frame_dragging": kerr_frame_dragging,
    "penrose_energy_extraction": penrose_energy_extraction,
    "black_hole_slingshot_zoom_whirl": black_hole_slingshot_zoom_whirl,
    "binary_inspiral_gw": binary_inspiral_gw,
    "eccentric_gw_circularization": eccentric_gw_circularization,
    "twin_paradox_dilation": twin_paradox_dilation,
    "velocity_addition_beaming": velocity_addition_beaming,
    "muon_atmospheric_decay": muon_atmospheric_decay,
    "relativistic_synchrotron": relativistic_synchrotron,
    "relativistic_collider": relativistic_collider,
    "compton_photon_scattering": compton_photon_scattering,
    "relativistic_harmonic_osc": relativistic_harmonic_osc,
    "thomas_hyperbolic_rocket": thomas_hyperbolic_rocket,
    "friedmann_cosmology": friedmann_cosmology,
    "cosmology_big_crunch": cosmology_big_crunch,
    "cosmic_inflation_desitter": cosmic_inflation_desitter,
}


def build_relativistic_template(key: str, world: RelativisticWorld) -> int | None:
    fn = REL_TEMPLATES.get(key)
    if fn is None:
        raise KeyError(f"Unknown relativistic template: {key}")
    return fn(world)
