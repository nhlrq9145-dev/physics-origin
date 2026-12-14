"""All 48 Canonical Classical Physics Model Templates across 8 Disciplines."""

from __future__ import annotations

import math
from typing import Any, Callable

from ..core.constraints import (
    DistanceJoint,
    GearJoint,
    PinJoint,
    PrismaticJoint,
    PulleyJoint,
    SpringJoint,
)
from ..core.world import PhysicsWorld

# Exact 8-category × 48-model hierarchy for the studio selector
TEMPLATE_CATEGORIES: list[tuple[int, list[str]]] = [
    (
        0,
        [
            "prism_dispersion",
            "lens_mirror_optics",
            "total_internal_reflection",
        ],
    ),
    (
        1,
        [
            "adiabatic_piston_gas",
            "brownian_equipartition",
            "lennard_jones_crystal",
        ],
    ),
    (
        2,
        [
            "string_standing_wave",
            "wave_impedance_chain",
            "doppler_mach_cone",
            "double_slit_interference",
        ],
    ),
    (
        3,
        [
            "velocity_selector",
            "cyclotron_accel",
            "capacitor_railgun",
            "em_rail_single",
            "em_rail_double",
            "exb_trochoid_drift",
            "rutherford_cyclotron",
        ],
    ),
    (
        4,
        [
            "conveyor_horiz",
            "conveyor_incline",
            "plank_block",
            "magnus_aerodynamics",
            "buoyancy_osc",
        ],
    ),
    (
        5,
        [
            "workbench",
            "empty",
            "elastic_momentum",
            "newtons_cradle",
            "ballistic_pendulum",
            "center_of_percussion",
            "rocket_propulsion",
        ],
    ),
    (
        6,
        [
            "loop_coaster",
            "rope_vs_rod",
            "movable_bowl",
            "dome_detach",
            "incline_wedge",
            "projectile",
            "coupled_modes",
            "forced_resonance",
            "double_pendulum",
            "slider_crank",
            "atwood",
            "incline_pulley",
            "linkage",
            "rolling_race",
        ],
    ),
    (
        7,
        [
            "kepler_orbit",
            "gravity_slingshot",
            "lagrange_trojan",
            "three_body_fig8",
            "coriolis_frame",
        ],
    ),
]


def project_initial_manifold(world: PhysicsWorld) -> None:
    """Project initial velocities onto the holonomic velocity constraint manifold."""
    joints = [c for c in world.constraints if c.kind != "spring"]
    for c in joints:
        if hasattr(c, "pre_step"):
            c.pre_step(world, 1.0 / 3600.0)
    for _ in range(50):
        for c in joints:
            if hasattr(c, "solve_velocity"):
                c.solve_velocity()


# ==================== GROUP I: CONVEYOR BELT & BLOCK-ON-PLANK MODELS ====================


def conveyor_horiz(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, -9.81

    world.add_body(
        {
            "name": "水平恒速传送带 (v=+4.0 m/s)",
            "shape": "conveyor",
            "type": "static",
            "x": -0.6,
            "y": 1.4,
            "width": 11.2,
            "height": 0.72,
            "beltSpeed": 4.0,
            "muStatic": 0.50,
            "muDynamic": 0.40,
            "restitution": 0.0,
        }
    )

    world.add_body(
        {
            "name": "右侧光滑接收台 (μ=0)",
            "shape": "box",
            "type": "static",
            "x": 6.9,
            "y": 1.56,
            "width": 3.6,
            "height": 0.4,
            "material": "ideal",
        }
    )

    blk1 = world.add_body(
        {
            "name": "无初速工件 A (m=2kg, 加速至共速)",
            "shape": "box",
            "type": "dynamic",
            "x": -5.2,
            "y": 2.08,
            "width": 0.85,
            "height": 0.64,
            "vx": 0.0,
            "vy": 0.0,
            "material": "wood",
            "color": "#38d9f5",
            "customMass": True,
            "mass": 2.0,
            "muStatic": 0.50,
            "muDynamic": 0.40,
            "restitution": 0.0,
        }
    )

    world.add_body(
        {
            "name": "反向滑入物块 B (vx=-3.2m/s 折返)",
            "shape": "box",
            "type": "dynamic",
            "x": 3.8,
            "y": 2.08,
            "width": 0.8,
            "height": 0.64,
            "vx": -3.2,
            "vy": 0.0,
            "material": "ideal_brass",
            "customMass": True,
            "mass": 2.0,
            "muStatic": 0.50,
            "muDynamic": 0.40,
            "restitution": 0.0,
        }
    )

    world.capture_authored_state()
    return blk1.id


def conveyor_incline(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, -9.81

    deg = 24.0
    th = math.radians(deg)
    ux = math.cos(th)
    uy = math.sin(th)
    nx = -math.sin(th)
    ny = math.cos(th)

    conv = world.add_body(
        {
            "name": "24° 倾斜上行传送带 (v=+3.5 m/s)",
            "shape": "conveyor",
            "type": "static",
            "x": 0.0,
            "y": 2.3,
            "angle": th,
            "width": 11.5,
            "height": 0.72,
            "beltSpeed": 3.5,
            "muStatic": 0.70,
            "muDynamic": 0.60,
            "restitution": 0.0,
        }
    )

    s_pos = -4.2
    surf = 0.36 + 0.32
    cargo = world.add_body(
        {
            "name": "底端无初速货箱 (μk>tanθ 加速上送)",
            "shape": "box",
            "type": "dynamic",
            "x": conv.x + ux * s_pos + nx * surf,
            "y": conv.y + uy * s_pos + ny * surf,
            "angle": th,
            "width": 0.9,
            "height": 0.64,
            "color": "#34d399",
            "customMass": True,
            "mass": 3.0,
            "muStatic": 0.70,
            "muDynamic": 0.60,
            "restitution": 0.0,
        }
    )

    world.capture_authored_state()
    return cargo.id


def plank_block(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, -9.81

    world.add_body(
        {
            "name": "理想光滑地面 (μ₁=0, 系统动量守恒)",
            "shape": "box",
            "type": "static",
            "x": 0.0,
            "y": -0.4,
            "width": 24.0,
            "height": 0.8,
            "material": "ideal",
        }
    )

    world.add_body(
        {
            "name": "长木板 M (4.0 kg, 初静止)",
            "shape": "box",
            "type": "dynamic",
            "x": -1.5,
            "y": 0.25,
            "width": 7.6,
            "height": 0.5,
            "color": "#c98b5b",
            "customMass": True,
            "mass": 4.0,
            "muStatic": 0.45,
            "muDynamic": 0.35,
            "restitution": 0.0,
        }
    )

    slider = world.add_body(
        {
            "name": "滑块 m (2.0 kg, v₀=6.0 m/s)",
            "shape": "box",
            "type": "dynamic",
            "x": -4.6,
            "y": 0.8,
            "width": 0.8,
            "height": 0.6,
            "vx": 6.0,
            "color": "#38d9f5",
            "customMass": True,
            "mass": 2.0,
            "muStatic": 0.45,
            "muDynamic": 0.35,
            "restitution": 0.0,
        }
    )

    world.capture_authored_state()
    return slider.id


# ==================== GROUP II: BOUNDED EM FIELDS & RAIL INDUCTION ====================


def velocity_selector(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0

    beam_y = 4.5
    world.add_field(
        {
            "name": "速度选择器 (v=E/B=5m/s)",
            "shape": "rect",
            "x": -3.4,
            "y": beam_y,
            "width": 4.4,
            "height": 3.0,
            "bz": 1.5,
            "ex": 0.0,
            "ey": 7.5,
        }
    )

    world.add_body(
        {
            "name": "准直狭缝上挡板",
            "shape": "box",
            "type": "static",
            "x": -0.7,
            "y": beam_y + 1.45,
            "width": 0.3,
            "height": 2.4,
            "material": "ideal",
            "restitution": 0.0,
        }
    )
    world.add_body(
        {
            "name": "狭缝下挡板 + 感光底片 (e=0 离子落点记录)",
            "shape": "box",
            "type": "static",
            "x": -0.7,
            "y": 0.95,
            "width": 0.3,
            "height": 6.6,
            "color": "#a78bfa",
            "material": "ideal",
            "restitution": 0.0,
            "muStatic": 0.8,
            "muDynamic": 0.7,
        }
    )

    world.add_field(
        {
            "name": "质谱偏转磁场室",
            "shape": "rect",
            "x": 1.6,
            "y": 1.5,
            "width": 4.0,
            "height": 7.4,
            "bz": 2.5,
            "ex": 0.0,
            "ey": 0.0,
        }
    )

    ion1 = world.add_body(
        {
            "name": "轻同位素离子 m₁=0.8kg (v=5.0)",
            "shape": "particle",
            "type": "dynamic",
            "x": -5.8,
            "y": beam_y,
            "vx": 5.0,
            "vy": 0.0,
            "charge": 1.0,
            "color": "#38d9f5",
            "customMass": True,
            "mass": 0.8,
            "muStatic": 0.8,
            "muDynamic": 0.7,
        }
    )

    world.add_body(
        {
            "name": "重同位素离子 m₂=1.5kg (v=5.0)",
            "shape": "particle",
            "type": "dynamic",
            "x": -6.3,
            "y": beam_y,
            "vx": 5.0,
            "vy": 0.0,
            "charge": 1.0,
            "color": "#f5ae52",
            "customMass": True,
            "mass": 1.5,
            "muStatic": 0.8,
            "muDynamic": 0.7,
        }
    )

    world.add_body(
        {
            "name": "超速杂散粒子 (v=7.6 > E/B 被滤除)",
            "shape": "particle",
            "type": "dynamic",
            "x": -5.3,
            "y": beam_y,
            "vx": 7.6,
            "vy": 0.0,
            "charge": 1.0,
            "color": "#fb7185",
            "customMass": True,
            "mass": 1.0,
            "restitution": 0.0,
            "muStatic": 0.8,
            "muDynamic": 0.7,
        }
    )

    world.capture_authored_state()
    return ion1.id


def cyclotron_accel(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0

    B = 3.0
    fc = B / (math.pi * 2.0)
    gap = 0.4
    dee_w = 4.0
    dee_h = 8.0
    cy = 2.4

    world.add_field(
        {
            "name": "左 D 形盒磁场",
            "shape": "rect",
            "x": -(gap / 2.0 + dee_w / 2.0),
            "y": cy,
            "width": dee_w,
            "height": dee_h,
            "bz": B,
        }
    )

    world.add_field(
        {
            "name": "右 D 形盒磁场",
            "shape": "rect",
            "x": gap / 2.0 + dee_w / 2.0,
            "y": cy,
            "width": dee_w,
            "height": dee_h,
            "bz": B,
        }
    )

    world.add_field(
        {
            "name": "高频交变加速缝",
            "shape": "rect",
            "x": 0.0,
            "y": cy,
            "width": gap - 0.02,
            "height": dee_h,
            "ex": 16.0,
            "ey": 0.0,
            "bz": 0.0,
            "waveform": "sine",
            "freq": round(fc, 5),
            "phaseDeg": -40.0,
        }
    )

    proton = world.add_body(
        {
            "name": "回旋加速质子 (+1C, 螺旋扩轨加速)",
            "shape": "particle",
            "type": "dynamic",
            "x": -gap / 2.0 + 0.02,
            "y": 3.5,
            "vx": 2.5,
            "vy": 0.0,
            "charge": 1.0,
            "color": "#f5ae52",
            "customMass": True,
            "mass": 1.0,
        }
    )

    world.capture_authored_state()
    return proton.id


def em_rail_single(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0

    world.add_field(
        {
            "name": "导轨匀强磁场区",
            "shape": "rect",
            "x": 0.5,
            "y": 2.4,
            "width": 13.0,
            "height": 3.4,
            "bz": 1.5,
        }
    )

    world.add_body(
        {
            "name": "上平行金属导轨",
            "shape": "box",
            "type": "static",
            "x": 0.0,
            "y": 3.8,
            "width": 14.0,
            "height": 0.16,
            "material": "ideal",
        }
    )
    world.add_body(
        {
            "name": "下平行金属导轨",
            "shape": "box",
            "type": "static",
            "x": 0.0,
            "y": 1.0,
            "width": 14.0,
            "height": 0.16,
            "material": "ideal",
        }
    )

    rod = world.add_body(
        {
            "name": "切割磁感线导体棒 (vm=FR/B²L²=2m/s)",
            "shape": "box",
            "type": "dynamic",
            "x": -4.8,
            "y": 2.4,
            "width": 0.28,
            "height": 2.55,
            "material": "ideal_brass",
            "customMass": True,
            "mass": 2.0,
            "isConductor": True,
            "conductorLength": 2.0,
            "resistance": 1.5,
            "circuitGroup": 0,
        }
    )

    world.add_constraint(
        PrismaticJoint(
            {
                "name": "无摩擦导轨约束",
                "bodyAId": None,
                "localA": {"x": 0.0, "y": 2.4},
                "localAxisA": {"x": 1.0, "y": 0.0},
                "bodyBId": rod.id,
                "localB": {"x": 0.0, "y": 0.0},
                "guideLength": 13.5,
            }
        )
    )

    rod.add_force(
        {
            "name": "恒定外拉牵引力 F",
            "fx": 12.0,
            "fy": 0.0,
            "space": "world",
        }
    )

    world.capture_authored_state()
    return rod.id


def em_rail_double(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0

    world.add_field(
        {
            "name": "双杆共用匀强磁场",
            "shape": "rect",
            "x": 0.0,
            "y": 2.4,
            "width": 14.5,
            "height": 3.4,
            "bz": 1.8,
        }
    )

    world.add_body(
        {
            "name": "光滑上导轨",
            "shape": "box",
            "type": "static",
            "x": 0.0,
            "y": 3.8,
            "width": 15.0,
            "height": 0.16,
            "material": "ideal",
        }
    )
    world.add_body(
        {
            "name": "光滑下导轨",
            "shape": "box",
            "type": "static",
            "x": 0.0,
            "y": 1.0,
            "width": 15.0,
            "height": 0.16,
            "material": "ideal",
        }
    )

    rod1 = world.add_body(
        {
            "name": "入射导体棒 1 (m₁=2kg, v₀=6m/s)",
            "shape": "box",
            "type": "dynamic",
            "x": -5.2,
            "y": 2.4,
            "vx": 6.0,
            "width": 0.28,
            "height": 2.55,
            "material": "ideal_brass",
            "customMass": True,
            "mass": 2.0,
            "isConductor": True,
            "conductorLength": 2.0,
            "resistance": 1.5,
            "circuitGroup": 1,
        }
    )

    rod2 = world.add_body(
        {
            "name": "受感导体棒 2 (m₂=4kg, 初静止)",
            "shape": "box",
            "type": "dynamic",
            "x": -1.4,
            "y": 2.4,
            "vx": 0.0,
            "width": 0.32,
            "height": 2.55,
            "material": "ideal",
            "color": "#38d9f5",
            "customMass": True,
            "mass": 4.0,
            "isConductor": True,
            "conductorLength": 2.0,
            "resistance": 1.5,
            "circuitGroup": 1,
        }
    )

    for r in (rod1, rod2):
        world.add_constraint(
            PrismaticJoint(
                {
                    "name": "平行导轨",
                    "bodyAId": None,
                    "localA": {"x": 0.0, "y": 2.4},
                    "localAxisA": {"x": 1.0, "y": 0.0},
                    "bodyBId": r.id,
                    "localB": {"x": 0.0, "y": 0.0},
                    "guideLength": 14.5,
                }
            )
        )

    world.capture_authored_state()
    return rod1.id


def rutherford_cyclotron(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0
    world.coulomb_enabled = True
    world.k_coulomb = 24.0

    world.add_body(
        {
            "name": "固定金原子核 +Q (+450 C)",
            "shape": "circle",
            "type": "static",
            "x": 0.0,
            "y": 2.4,
            "radius": 0.34,
            "charge": 450.0,
            "material": "ideal_brass",
        }
    )

    impacts = [
        (0.28, "#fb7185", "小瞄准距 α粒子 b₁ (大角背散射)"),
        (0.95, "#f5ae52", "中瞄准距 α粒子 b₂"),
        (1.85, "#38d9f5", "大瞄准距 α粒子 b₃ (微偏转)"),
    ]

    sel_id: int | None = None
    for b_imp, col, label in impacts:
        p = world.add_body(
            {
                "name": label,
                "shape": "particle",
                "type": "dynamic",
                "x": -6.5,
                "y": 2.4 + b_imp,
                "vx": 7.0,
                "vy": 0.0,
                "radius": 0.16,
                "charge": 0.01,
                "color": col,
                "customMass": True,
                "mass": 1.0,
                "collisionGroup": -1,
            }
        )
        if b_imp == 0.28:
            sel_id = p.id

    world.capture_authored_state()
    return sel_id


# ==================== GROUP III: CONSERVATION, CRADLE & BALLISTIC PENDULUM ====================


def workbench(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, -9.81

    world.add_body(
        {
            "name": "理想光滑弹性地面",
            "shape": "box",
            "type": "static",
            "x": 0.0,
            "y": -0.4,
            "width": 18.0,
            "height": 0.8,
            "material": "ideal",
        }
    )
    world.add_body(
        {
            "name": "左侧理想发射台",
            "shape": "box",
            "type": "static",
            "x": -6.4,
            "y": 0.9,
            "width": 2.0,
            "height": 1.8,
            "material": "ideal",
        }
    )
    world.add_body(
        {
            "name": "右侧弹性挡墙",
            "shape": "box",
            "type": "static",
            "x": 8.8,
            "y": 2.0,
            "width": 0.4,
            "height": 4.8,
            "material": "ideal",
        }
    )

    proj = world.add_body(
        {
            "name": "理想弹性发射球 m₁",
            "shape": "circle",
            "type": "dynamic",
            "x": -6.4,
            "y": 2.25,
            "radius": 0.36,
            "vx": 5.6,
            "vy": 4.8,
            "material": "ideal_brass",
            "customMass": True,
            "mass": 4.0,
        }
    )

    world.add_body(
        {
            "name": "理想光滑滑块 m₂",
            "shape": "box",
            "type": "dynamic",
            "x": -1.4,
            "y": 0.45,
            "width": 1.0,
            "height": 0.9,
            "material": "ideal",
            "color": "#34d399",
            "customMass": True,
            "mass": 4.0,
        }
    )

    ramp_angle = math.radians(24.0)
    ramp = world.add_body(
        {
            "name": "24° 理想光滑斜面",
            "shape": "box",
            "type": "static",
            "x": 4.2,
            "y": 1.75,
            "angle": ramp_angle,
            "width": 6.4,
            "height": 0.44,
            "material": "ideal",
        }
    )

    ux = math.cos(ramp_angle)
    uy = math.sin(ramp_angle)
    nx = -math.sin(ramp_angle)
    ny = math.cos(ramp_angle)
    surf_offset = 0.22 + 0.32

    stopper = world.add_body(
        {
            "name": "斜面底端固定座",
            "shape": "box",
            "type": "static",
            "x": ramp.x - ux * 2.75 + nx * surf_offset,
            "y": ramp.y - uy * 2.75 + ny * surf_offset,
            "angle": ramp_angle,
            "width": 0.36,
            "height": 0.64,
            "material": "ideal",
        }
    )

    slider = world.add_body(
        {
            "name": "斜面无阻尼弹簧振子 m₃",
            "shape": "box",
            "type": "dynamic",
            "x": ramp.x + ux * 1.65 + nx * surf_offset,
            "y": ramp.y + uy * 1.65 + ny * surf_offset,
            "angle": ramp_angle,
            "width": 0.95,
            "height": 0.64,
            "material": "ideal",
            "customMass": True,
            "mass": 3.5,
        }
    )

    world.add_constraint(
        SpringJoint(
            {
                "name": "理想无损弹簧 (c=0)",
                "bodyAId": stopper.id,
                "localA": {"x": 0.18, "y": 0.0},
                "bodyBId": slider.id,
                "localB": {"x": -0.475, "y": 0.0},
                "restLength": 2.3,
                "stiffness": 48.0,
                "damping": 0.0,
            }
        )
    )

    world.capture_authored_state()
    return proj.id


def empty(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, -9.81
    world.add_body(
        {
            "name": "理想光滑弹性地面 (e=1, μ=0)",
            "shape": "box",
            "type": "static",
            "x": 0.0,
            "y": -0.4,
            "width": 20.0,
            "height": 0.8,
            "material": "ideal",
        }
    )
    world.capture_authored_state()
    return None


def elastic_momentum(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0

    a1 = world.add_body(
        {
            "name": "正碰入射球 A₁ (4kg, vx=5)",
            "shape": "circle",
            "type": "dynamic",
            "x": -4.5,
            "y": 3.8,
            "radius": 0.42,
            "vx": 5.0,
            "vy": 0.0,
            "material": "ideal_brass",
            "customMass": True,
            "mass": 4.0,
        }
    )

    world.add_body(
        {
            "name": "正碰静止球 A₂ (4kg, v=0)",
            "shape": "circle",
            "type": "dynamic",
            "x": -0.5,
            "y": 3.8,
            "radius": 0.42,
            "material": "ideal",
            "customMass": True,
            "mass": 4.0,
        }
    )

    world.add_body(
        {
            "name": "二维偏心入射球 B₁ (3kg)",
            "shape": "circle",
            "type": "dynamic",
            "x": -4.5,
            "y": 1.35,
            "radius": 0.4,
            "vx": 5.5,
            "vy": -0.4,
            "material": "ideal_brass",
            "color": "#fb7185",
            "customMass": True,
            "mass": 3.0,
        }
    )

    world.add_body(
        {
            "name": "自由刚性长梁 B₂ (6kg)",
            "shape": "box",
            "type": "dynamic",
            "x": 0.2,
            "y": 0.6,
            "width": 0.7,
            "height": 2.4,
            "vx": -1.2,
            "vy": 0.2,
            "material": "ideal",
            "color": "#34d399",
            "customMass": True,
            "mass": 6.0,
        }
    )

    world.capture_authored_state()
    return a1.id


def newtons_cradle(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, -9.81

    count = 5
    r = 0.42
    gap = 0.002
    L = 3.6
    top_y = 5.4
    first_id: int | None = None

    for i in range(count):
        ax = (i - (count - 1) * 0.5) * (2.0 * r + gap)
        bx = ax
        by = top_y - L
        if i == 0:
            th = -0.68
            bx = ax + L * math.sin(th)
            by = top_y - L * math.cos(th)

        b = world.add_body(
            {
                "name": f"摆球 #{i + 1}",
                "shape": "particle",
                "type": "dynamic",
                "x": bx,
                "y": by,
                "radius": r,
                "material": "ideal_brass" if (i == 0 or i == count - 1) else "ideal",
                "color": "#e6b85c" if i == 0 else ("#38d9f5" if i == count - 1 else "#8ab4f8"),
                "customMass": True,
                "mass": 2.0,
            }
        )
        if i == 0:
            first_id = b.id

        world.add_constraint(
            DistanceJoint(
                {
                    "name": f"悬线 #{i + 1}",
                    "bodyAId": None,
                    "localA": {"x": ax, "y": top_y},
                    "bodyBId": b.id,
                    "localB": {"x": 0.0, "y": 0.0},
                    "length": L,
                }
            )
        )

    world.capture_authored_state()
    return first_id


def ballistic_pendulum(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, -9.81

    block = world.add_body(
        {
            "name": "冲击摆沙箱木块 M (4.5 kg)",
            "shape": "box",
            "type": "dynamic",
            "x": 0.0,
            "y": 1.6,
            "width": 1.2,
            "height": 0.9,
            "color": "#c98b5b",
            "customMass": True,
            "mass": 4.5,
        }
    )

    world.add_constraint(
        DistanceJoint(
            {
                "name": "左悬绳 L=3.6m",
                "bodyAId": None,
                "localA": {"x": -0.45, "y": 5.2},
                "bodyBId": block.id,
                "localB": {"x": -0.45, "y": 0.45},
                "length": 3.15,
            }
        )
    )
    world.add_constraint(
        DistanceJoint(
            {
                "name": "右悬绳 L=3.6m",
                "bodyAId": None,
                "localA": {"x": 0.45, "y": 5.2},
                "bodyBId": block.id,
                "localB": {"x": 0.45, "y": 0.45},
                "length": 3.15,
            }
        )
    )

    bullet = world.add_body(
        {
            "name": "高速弹丸 m=0.5kg (嵌入木块!)",
            "shape": "particle",
            "type": "dynamic",
            "x": -5.5,
            "y": 1.6,
            "vx": 26.0,
            "vy": 0.95,
            "radius": 0.14,
            "color": "#f5ae52",
            "customMass": True,
            "mass": 0.5,
            "stickOnHit": True,
        }
    )

    world.capture_authored_state()
    return bullet.id


# ==================== GROUP IV: CURVED TRACKS & VERTICAL CIRCLE CRITICALITY ====================


def loop_coaster(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, -9.81

    R = 2.1
    hw = 0.1
    world.add_body(
        {
            "name": "助跑水平光滑轨道",
            "shape": "box",
            "type": "static",
            "x": -3.2,
            "y": -0.1,
            "width": 9.6,
            "height": 0.4,
            "material": "ideal",
        }
    )

    world.add_body(
        {
            "name": "竖直圆环轨道 (R=2.1m)",
            "shape": "arc",
            "type": "static",
            "x": 1.6,
            "y": R,
            "radius": R,
            "wallThickness": hw * 2.0,
            "arcStart": -math.pi * 0.5,
            "arcSweep": math.pi * 1.68,
            "material": "ideal",
        }
    )

    car = world.add_body(
        {
            "name": "过山车质点 (v₀=10.2 > √5gR)",
            "shape": "particle",
            "type": "dynamic",
            "x": -5.5,
            "y": 0.26,
            "radius": 0.16,
            "vx": 10.2,
            "vy": 0.0,
            "customMass": True,
            "mass": 2.0,
            "color": "#f5ae52",
        }
    )

    world.capture_authored_state()
    return car.id


def rope_vs_rod(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, -9.81

    L = 2.0
    cy = 2.6
    v0 = 9.25

    ball_rope = world.add_body(
        {
            "name": "左：轻绳小球 (v₀<√5gL 高处松弛脱轨!)",
            "shape": "particle",
            "type": "dynamic",
            "x": -3.0,
            "y": cy - L,
            "vx": v0,
            "radius": 0.2,
            "color": "#fb7185",
            "customMass": True,
            "mass": 2.0,
        }
    )
    world.add_constraint(
        DistanceJoint(
            {
                "name": "单向柔索轻绳 (松弛不承压)",
                "bodyAId": None,
                "localA": {"x": -3.0, "y": cy},
                "bodyBId": ball_rope.id,
                "localB": {"x": 0.0, "y": 0.0},
                "length": L,
                "ropeOnly": True,
            }
        )
    )

    ball_rod = world.add_body(
        {
            "name": "右：轻杆小球 (v₀>√4gL 杆支撑整周圆周!)",
            "shape": "particle",
            "type": "dynamic",
            "x": 3.0,
            "y": cy - L,
            "vx": v0,
            "radius": 0.2,
            "color": "#34d399",
            "customMass": True,
            "mass": 2.0,
        }
    )
    world.add_constraint(
        DistanceJoint(
            {
                "name": "双向刚性轻杆 (最高点可提供支持力)",
                "bodyAId": None,
                "localA": {"x": 3.0, "y": cy},
                "bodyBId": ball_rod.id,
                "localB": {"x": 0.0, "y": 0.0},
                "length": L,
                "ropeOnly": False,
            }
        )
    )

    world.capture_authored_state()
    return ball_rod.id


def movable_bowl(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, -9.81

    bowl = world.add_body(
        {
            "name": "自由可动光滑半圆槽 (M=6kg)",
            "shape": "arc",
            "type": "dynamic",
            "x": 0.0,
            "y": 2.6,
            "radius": 2.3,
            "wallThickness": 0.22,
            "arcStart": math.pi,
            "arcSweep": math.pi,
            "material": "ideal",
            "customMass": True,
            "mass": 6.0,
        }
    )

    world.add_constraint(
        PrismaticJoint(
            {
                "name": "光滑水平桌面导轨",
                "bodyAId": None,
                "localA": {"x": 0.0, "y": bowl.y},
                "localAxisA": {"x": 1.0, "y": 0.0},
                "bodyBId": bowl.id,
                "localB": {"x": 0.0, "y": 0.0},
                "lockRotation": True,
                "guideLength": 12.0,
            }
        )
    )

    wcx, wcy = bowl.get_world_arc_center()
    r_ball = 0.18
    r_eff = bowl.radius - bowl.wall_thickness * 0.5 - r_ball
    phi0 = math.pi + 0.22
    ball = world.add_body(
        {
            "name": "槽内滑落小球 (m=2kg)",
            "shape": "particle",
            "type": "dynamic",
            "x": wcx + r_eff * math.cos(phi0),
            "y": wcy + r_eff * math.sin(phi0),
            "radius": r_ball,
            "color": "#e6b85c",
            "customMass": True,
            "mass": 2.0,
        }
    )

    world.capture_authored_state()
    return ball.id


def dome_detach(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, -9.81

    world.add_body(
        {
            "name": "水平接收地面",
            "shape": "box",
            "type": "static",
            "x": 0.0,
            "y": -0.4,
            "width": 20.0,
            "height": 0.8,
            "material": "ideal",
        }
    )

    R = 3.2
    world.add_body(
        {
            "name": "光滑固定凸半球面 (R=3.2m)",
            "shape": "arc",
            "type": "static",
            "x": 0.0,
            "y": 0.0,
            "radius": R,
            "wallThickness": 0.2,
            "arcStart": 0.0,
            "arcSweep": math.pi,
            "material": "ideal",
        }
    )

    r_ball = 0.15
    r_eff = R + 0.1 + r_ball
    th0 = 0.04
    p = world.add_body(
        {
            "name": "顶端静止释放质点 (在 cosθ=⅔ 处精确脱离!)",
            "shape": "particle",
            "type": "dynamic",
            "x": r_eff * math.sin(th0),
            "y": r_eff * math.cos(th0),
            "radius": r_ball,
            "vx": 0.0,
            "color": "#fb7185",
            "customMass": True,
            "mass": 1.5,
        }
    )

    world.capture_authored_state()
    return p.id


def incline_wedge(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, -9.81

    world.add_body(
        {
            "name": "理想光滑水平导轨",
            "shape": "box",
            "type": "static",
            "x": 0.0,
            "y": -0.4,
            "width": 24.0,
            "height": 0.8,
            "material": "ideal",
        }
    )

    wedge = world.add_body(
        {
            "name": "自由可动光滑劈块 (M=8kg)",
            "shape": "wedge",
            "type": "dynamic",
            "x": 0.4,
            "y": 1.0,
            "width": 4.6,
            "height": 2.8,
            "material": "ideal",
            "customMass": True,
            "mass": 8.0,
        }
    )
    wedge.y = -wedge.local_verts[0][1]
    wedge.update_world_transform()

    top_v = wedge.world_verts[2]
    bot_v = wedge.world_verts[1]
    mx = top_v[0] * 0.76 + bot_v[0] * 0.24
    my = top_v[1] * 0.76 + bot_v[1] * 0.24
    n_hyp = wedge.world_normals[1]

    world.add_body(
        {
            "name": "下滑理想刚球 (m=2.5kg)",
            "shape": "circle",
            "type": "dynamic",
            "x": mx + n_hyp[0] * 0.36,
            "y": my + n_hyp[1] * 0.36,
            "radius": 0.36,
            "material": "ideal_brass",
            "customMass": True,
            "mass": 2.5,
        }
    )

    world.capture_authored_state()
    return wedge.id


def projectile(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, -9.81

    world.add_body(
        {
            "name": "理想光滑弹性地面",
            "shape": "box",
            "type": "static",
            "x": 1.0,
            "y": -0.4,
            "width": 24.0,
            "height": 0.8,
            "material": "ideal",
        }
    )

    v0 = 11.0
    configs = [
        (30, "#38d9f5", "30° 理想发射质点"),
        (45, "#f5ae52", "45° 理想发射质点 (最大射程)"),
        (60, "#fb7185", "60° 理想发射质点"),
    ]

    middle_id: int | None = None
    for deg, col, label in configs:
        rad = math.radians(deg)
        b = world.add_body(
            {
                "name": label,
                "shape": "particle",
                "type": "dynamic",
                "x": -6.0,
                "y": 0.2,
                "radius": 0.18,
                "vx": v0 * math.cos(rad),
                "vy": v0 * math.sin(rad),
                "color": col,
                "customMass": True,
                "mass": 2.0,
                "collisionGroup": -1,
            }
        )
        if deg == 45:
            middle_id = b.id

    world.capture_authored_state()
    return middle_id


# ==================== GROUP V: OSCILLATIONS, NORMAL MODES & RESONANCE ====================


def coupled_modes(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, -9.81

    y_rail = 2.4
    m1 = world.add_body(
        {
            "name": "左振子 m₁ (初始激发)",
            "shape": "box",
            "type": "dynamic",
            "x": -2.0 + 1.15,
            "y": y_rail,
            "width": 0.9,
            "height": 0.75,
            "material": "ideal_brass",
            "customMass": True,
            "mass": 3.0,
        }
    )

    m2 = world.add_body(
        {
            "name": "右振子 m₂ (拍频共振接收)",
            "shape": "box",
            "type": "dynamic",
            "x": 2.0,
            "y": y_rail,
            "width": 0.9,
            "height": 0.75,
            "material": "ideal",
            "customMass": True,
            "mass": 3.0,
        }
    )

    for b in (m1, m2):
        world.add_constraint(
            PrismaticJoint(
                {
                    "name": "水平无损导轨",
                    "bodyAId": None,
                    "localA": {"x": 0.0, "y": y_rail},
                    "localAxisA": {"x": 1.0, "y": 0.0},
                    "bodyBId": b.id,
                    "localB": {"x": 0.0, "y": 0.0},
                    "guideLength": 12.0,
                }
            )
        )

    world.add_constraint(
        SpringJoint(
            {
                "name": "左端主弹簧 k=36",
                "bodyAId": None,
                "localA": {"x": -5.8, "y": y_rail},
                "bodyBId": m1.id,
                "localB": {"x": -0.45, "y": 0.0},
                "restLength": 3.35,
                "stiffness": 36.0,
                "damping": 0.0,
            }
        )
    )
    world.add_constraint(
        SpringJoint(
            {
                "name": "弱耦合弹簧 kc=7.5",
                "bodyAId": m1.id,
                "localA": {"x": 0.45, "y": 0.0},
                "bodyBId": m2.id,
                "localB": {"x": -0.45, "y": 0.0},
                "restLength": 3.1,
                "stiffness": 7.5,
                "damping": 0.0,
            }
        )
    )
    world.add_constraint(
        SpringJoint(
            {
                "name": "右端主弹簧 k=36",
                "bodyAId": m2.id,
                "localA": {"x": 0.45, "y": 0.0},
                "bodyBId": None,
                "localB": {"x": 5.8, "y": y_rail},
                "restLength": 3.35,
                "stiffness": 36.0,
                "damping": 0.0,
            }
        )
    )

    world.capture_authored_state()
    return m1.id


def forced_resonance(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, -9.81

    f_nat = 4.0 / (math.pi * 2.0)

    def make_driven(y: float, freq: float, label: str, col: str) -> Any:
        blk = world.add_body(
            {
                "name": label,
                "shape": "box",
                "type": "dynamic",
                "x": 0.0,
                "y": y,
                "width": 0.9,
                "height": 0.7,
                "material": "ideal",
                "color": col,
                "customMass": True,
                "mass": 2.5,
            }
        )
        world.add_constraint(
            PrismaticJoint(
                {
                    "name": "水平导轨",
                    "bodyAId": None,
                    "localA": {"x": 0.0, "y": y},
                    "localAxisA": {"x": 1.0, "y": 0.0},
                    "bodyBId": blk.id,
                    "localB": {"x": 0.0, "y": 0.0},
                    "guideLength": 12.0,
                }
            )
        )
        world.add_constraint(
            SpringJoint(
                {
                    "name": "固有弹簧 (k=40, m=2.5)",
                    "bodyAId": None,
                    "localA": {"x": -4.8, "y": y},
                    "bodyBId": blk.id,
                    "localB": {"x": -0.45, "y": 0.0},
                    "restLength": 4.35,
                    "stiffness": 40.0,
                    "damping": 0.0,
                }
            )
        )
        blk.add_force(
            {
                "name": "简谐激励力",
                "fx": 6.0,
                "fy": 0.0,
                "waveform": "sine",
                "freq": round(freq, 3),
                "space": "world",
            }
        )
        return blk

    res = make_driven(3.6, f_nat, "共振振子 (f = f₀ = 0.637Hz)", "#f5ae52")
    make_driven(1.3, 1.18, "非共振对照振子 (f = 1.180Hz)", "#56b4f5")

    world.capture_authored_state()
    return res.id


def double_pendulum(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, -9.81

    p0 = (-2.6, 4.4)
    b1 = world.add_body(
        {
            "name": "上摆锤 m₁",
            "shape": "particle",
            "type": "dynamic",
            "x": p0[0] + 1.8,
            "y": p0[1] + 0.3,
            "radius": 0.22,
            "color": "#38d9f5",
            "customMass": True,
            "mass": 2.5,
        }
    )
    b2 = world.add_body(
        {
            "name": "下摆锤 m₂",
            "shape": "particle",
            "type": "dynamic",
            "x": p0[0] + 3.4,
            "y": p0[1] + 0.8,
            "radius": 0.22,
            "color": "#f5ae52",
            "customMass": True,
            "mass": 2.0,
        }
    )

    world.add_constraint(
        DistanceJoint(
            {
                "name": "第一刚杆 L₁",
                "bodyAId": None,
                "localA": {"x": p0[0], "y": p0[1]},
                "bodyBId": b1.id,
                "localB": {"x": 0.0, "y": 0.0},
                "length": math.hypot(b1.x - p0[0], b1.y - p0[1]),
            }
        )
    )
    world.add_constraint(
        DistanceJoint(
            {
                "name": "第二刚杆 L₂",
                "bodyAId": b1.id,
                "localA": {"x": 0.0, "y": 0.0},
                "bodyBId": b2.id,
                "localB": {"x": 0.0, "y": 0.0},
                "length": math.hypot(b2.x - b1.x, b2.y - b1.y),
            }
        )
    )

    beam = world.add_body(
        {
            "name": "扭转弹簧谐振梁 (kθ=40)",
            "shape": "box",
            "type": "dynamic",
            "x": 3.4,
            "y": 2.6,
            "angle": 0.55,
            "width": 3.0,
            "height": 0.32,
            "material": "ideal_brass",
            "customMass": True,
            "mass": 3.0,
        }
    )
    world.add_constraint(
        PinJoint(
            {
                "name": "中心扭簧轴承",
                "bodyAId": None,
                "localA": {"x": 3.4, "y": 2.6},
                "bodyBId": beam.id,
                "localB": {"x": 0.0, "y": 0.0},
                "torsionStiffness": 40.0,
                "torsionDamping": 0.0,
                "restAngle": 0.0,
            }
        )
    )

    world.capture_authored_state()
    return b2.id


# ==================== GROUP VI: MECHANISMS, PULLEYS & BUOYANCY ====================


def slider_crank(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0

    gear_small = world.add_body(
        {
            "name": "主动小齿轮 R₁=0.7m",
            "shape": "circle",
            "type": "dynamic",
            "x": -4.2,
            "y": 2.4,
            "radius": 0.7,
            "omega": 4.5,
            "material": "ideal_brass",
            "customMass": True,
            "mass": 2.5,
        }
    )

    gear_large = world.add_body(
        {
            "name": "从动大齿轮 R₂=1.2m",
            "shape": "circle",
            "type": "dynamic",
            "x": -2.25,
            "y": 2.4,
            "radius": 1.2,
            "material": "ideal",
            "customMass": True,
            "mass": 4.5,
        }
    )

    world.add_constraint(
        PinJoint(
            {
                "name": "小齿轮轴",
                "bodyAId": None,
                "localA": {"x": -4.2, "y": 2.4},
                "bodyBId": gear_small.id,
                "localB": {"x": 0.0, "y": 0.0},
            }
        )
    )
    world.add_constraint(
        PinJoint(
            {
                "name": "大齿轮轴",
                "bodyAId": None,
                "localA": {"x": -2.25, "y": 2.4},
                "bodyBId": gear_large.id,
                "localB": {"x": 0.0, "y": 0.0},
            }
        )
    )
    world.add_constraint(
        GearJoint(
            {
                "name": "啮合齿轮副",
                "bodyAId": gear_small.id,
                "bodyBId": gear_large.id,
                "ratio": 1.2 / 0.7,
            }
        )
    )

    piston = world.add_body(
        {
            "name": "往复活塞滑块",
            "shape": "box",
            "type": "dynamic",
            "x": 2.6,
            "y": 2.4,
            "width": 1.2,
            "height": 0.75,
            "material": "ideal",
            "color": "#34d399",
            "customMass": True,
            "mass": 3.0,
        }
    )

    world.add_constraint(
        PrismaticJoint(
            {
                "name": "气缸直线导轨副",
                "bodyAId": None,
                "localA": {"x": 2.6, "y": 2.4},
                "localAxisA": {"x": 1.0, "y": 0.0},
                "bodyBId": piston.id,
                "localB": {"x": 0.0, "y": 0.0},
                "guideLength": 6.5,
            }
        )
    )

    crank_wx, crank_wy = gear_large.local_to_world(0.0, 0.92)
    world.add_constraint(
        DistanceJoint(
            {
                "name": "活塞连杆",
                "bodyAId": gear_large.id,
                "localA": {"x": 0.0, "y": 0.92},
                "bodyBId": piston.id,
                "localB": {"x": -0.4, "y": 0.0},
                "length": math.hypot(piston.x - 0.4 - crank_wx, piston.y - crank_wy),
                "collideConnected": False,
            }
        )
    )

    project_initial_manifold(world)
    world.capture_authored_state()
    return piston.id


def atwood(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, -9.81

    world.add_body(
        {
            "name": "理想弹性地面",
            "shape": "box",
            "type": "static",
            "x": 0.0,
            "y": -0.4,
            "width": 18.0,
            "height": 0.8,
            "material": "ideal",
        }
    )

    m_heavy = world.add_body(
        {
            "name": "重配重块 m₁ (5.0 kg, a=¼g)",
            "shape": "box",
            "type": "dynamic",
            "x": -2.8,
            "y": 3.9,
            "width": 0.9,
            "height": 0.9,
            "material": "ideal_brass",
            "customMass": True,
            "mass": 5.0,
        }
    )

    m_light = world.add_body(
        {
            "name": "轻配重块 m₂ (3.0 kg, T=36.79N)",
            "shape": "box",
            "type": "dynamic",
            "x": -0.4,
            "y": 1.8,
            "width": 0.8,
            "height": 0.8,
            "material": "ideal",
            "customMass": True,
            "mass": 3.0,
        }
    )

    world.add_constraint(
        PulleyJoint(
            {
                "name": "理想阿特伍德定滑轮组 (a=(m₁-m₂)g/(m₁+m₂))",
                "bodyAId": m_heavy.id,
                "localA": {"x": 0.0, "y": 0.45},
                "pulleyA": {"x": -2.8, "y": 5.8},
                "bodyBId": m_light.id,
                "localB": {"x": 0.0, "y": 0.4},
                "pulleyB": {"x": -0.4, "y": 5.8},
                "ratio": 1.0,
                "totalLength": 5.05,
            }
        )
    )

    osc_mass = world.add_body(
        {
            "name": "独立无损弹簧振子 (3.0 kg)",
            "shape": "circle",
            "type": "dynamic",
            "x": 3.8,
            "y": 2.1,
            "radius": 0.45,
            "material": "ideal",
            "color": "#fb7185",
            "customMass": True,
            "mass": 3.0,
        }
    )

    world.add_constraint(
        SpringJoint(
            {
                "name": "理想胡克弹簧 (k=45, c=0)",
                "bodyAId": None,
                "localA": {"x": 3.8, "y": 5.8},
                "bodyBId": osc_mass.id,
                "localB": {"x": 0.0, "y": 0.45},
                "restLength": 2.2,
                "stiffness": 45.0,
                "damping": 0.0,
            }
        )
    )

    world.capture_authored_state()
    return m_heavy.id


def incline_pulley(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, -9.81

    deg = 30.0
    th = math.radians(deg)
    ux = math.cos(th)
    uy = math.sin(th)
    nx = -math.sin(th)
    ny = math.cos(th)

    ramp = world.add_body(
        {
            "name": "30° 光滑固定斜面",
            "shape": "box",
            "type": "static",
            "x": -1.6,
            "y": 1.8,
            "angle": th,
            "width": 7.4,
            "height": 0.45,
            "material": "ideal",
        }
    )

    m1 = world.add_body(
        {
            "name": "斜面滑块 m₁ (4.0kg, m₁sin30°=2kg)",
            "shape": "box",
            "type": "dynamic",
            "x": ramp.x - ux * 1.4 + nx * (0.225 + 0.35),
            "y": ramp.y - uy * 1.4 + ny * (0.225 + 0.35),
            "angle": th,
            "width": 0.9,
            "height": 0.7,
            "material": "ideal",
            "customMass": True,
            "mass": 4.0,
        }
    )

    m2 = world.add_body(
        {
            "name": "竖直悬挂重物 m₂ (3.2kg > m₁sin30°)",
            "shape": "box",
            "type": "dynamic",
            "x": 2.5,
            "y": 2.6,
            "width": 0.8,
            "height": 0.8,
            "material": "ideal_brass",
            "customMass": True,
            "mass": 3.2,
        }
    )

    pa_x, pa_y = m1.local_to_world(0.45, 0.0)
    pulley_sx = ramp.x + ux * 3.85 + nx * 0.58
    pulley_sy = ramp.y + uy * 3.85 + ny * 0.58
    pulley_rx, pulley_ry = 2.5, pulley_sy
    tot = math.hypot(pa_x - pulley_sx, pa_y - pulley_sy) + math.hypot(
        m2.x - pulley_rx, m2.y + 0.4 - pulley_ry
    )

    world.add_constraint(
        PulleyJoint(
            {
                "name": "斜面顶端定滑轮绳组",
                "bodyAId": m1.id,
                "localA": {"x": 0.45, "y": 0.0},
                "pulleyA": {"x": pulley_sx, "y": pulley_sy},
                "bodyBId": m2.id,
                "localB": {"x": 0.0, "y": 0.4},
                "pulleyB": {"x": pulley_rx, "y": pulley_ry},
                "totalLength": tot,
            }
        )
    )

    world.capture_authored_state()
    return m1.id


def linkage(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, -9.81

    crank = world.add_body(
        {
            "name": "曲柄杆 L₁",
            "shape": "box",
            "type": "dynamic",
            "x": -1.8,
            "y": 2.2,
            "width": 1.6,
            "height": 0.28,
            "omega": 5.5,
            "material": "ideal_brass",
            "customMass": True,
            "mass": 2.0,
        }
    )

    r_ax, r_ay = 2.2, 2.2
    r_tip_x, r_tip_y = 1.6, 4.8
    r_ang = math.atan2(r_tip_y - r_ay, r_tip_x - r_ax)
    r_len = math.hypot(r_tip_x - r_ax, r_tip_y - r_ay)
    rocker = world.add_body(
        {
            "name": "摇杆 L₃",
            "shape": "box",
            "type": "dynamic",
            "x": (r_ax + r_tip_x) * 0.5,
            "y": (r_ay + r_tip_y) * 0.5,
            "angle": r_ang,
            "width": r_len + 0.3,
            "height": 0.28,
            "material": "ideal",
            "customMass": True,
            "mass": 2.5,
        }
    )

    c_start_x, c_start_y = -1.1, 2.2
    c_ang = math.atan2(r_tip_y - c_start_y, r_tip_x - c_start_x)
    c_len = math.hypot(r_tip_x - c_start_x, r_tip_y - c_start_y)
    coupler = world.add_body(
        {
            "name": "连杆 L₂",
            "shape": "box",
            "type": "dynamic",
            "x": (c_start_x + r_tip_x) * 0.5,
            "y": (c_start_y + r_tip_y) * 0.5,
            "angle": c_ang,
            "width": c_len + 0.3,
            "height": 0.26,
            "material": "ideal",
            "color": "#fb7185",
            "customMass": True,
            "mass": 2.0,
        }
    )

    lc_pivot = crank.world_to_local(-2.5, 2.2)
    lr_pivot = rocker.world_to_local(r_ax, r_ay)
    lc_c = crank.world_to_local(c_start_x, c_start_y)
    lco_c = coupler.world_to_local(c_start_x, c_start_y)
    lco_r = coupler.world_to_local(r_tip_x, r_tip_y)
    lr_r = rocker.world_to_local(r_tip_x, r_tip_y)

    world.add_constraint(
        PinJoint(
            {
                "name": "曲柄支座",
                "bodyAId": None,
                "localA": {"x": -2.5, "y": 2.2},
                "bodyBId": crank.id,
                "localB": {"x": lc_pivot[0], "y": lc_pivot[1]},
            }
        )
    )
    world.add_constraint(
        PinJoint(
            {
                "name": "摇杆支座",
                "bodyAId": None,
                "localA": {"x": r_ax, "y": r_ay},
                "bodyBId": rocker.id,
                "localB": {"x": lr_pivot[0], "y": lr_pivot[1]},
            }
        )
    )
    world.add_constraint(
        PinJoint(
            {
                "name": "曲柄-连杆铰链",
                "bodyAId": crank.id,
                "localA": {"x": lc_c[0], "y": lc_c[1]},
                "bodyBId": coupler.id,
                "localB": {"x": lco_c[0], "y": lco_c[1]},
            }
        )
    )
    world.add_constraint(
        PinJoint(
            {
                "name": "连杆-摇杆铰链",
                "bodyAId": coupler.id,
                "localA": {"x": lco_r[0], "y": lco_r[1]},
                "bodyBId": rocker.id,
                "localB": {"x": lr_r[0], "y": lr_r[1]},
            }
        )
    )

    project_initial_manifold(world)
    world.capture_authored_state()
    return coupler.id


def rolling_race(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, -9.81

    deg = 18.0
    th = math.radians(-deg)
    ux = math.cos(th)
    uy = math.sin(th)
    nx = -math.sin(th)
    ny = math.cos(th)

    def make_track(y_base: float, label: str, mu_s: float) -> tuple[float, float]:
        r = world.add_body(
            {
                "name": f"{label}导轨 (18°)",
                "shape": "box",
                "type": "static",
                "x": 0.0,
                "y": y_base,
                "angle": th,
                "width": 13.5,
                "height": 0.32,
                "material": "ideal",
                "muStatic": mu_s,
                "muDynamic": mu_s,
                "restitution": 1.0,
            }
        )
        s_dist = -5.2
        return (r.x + ux * s_dist, r.y + uy * s_dist)

    sx1, sy1 = make_track(4.6, "光滑无摩擦", 0.0)
    b_ideal = world.add_body(
        {
            "name": "光滑滑块 (μ=0, a=g·sinθ)",
            "shape": "box",
            "type": "dynamic",
            "x": sx1 + nx * 0.48,
            "y": sy1 + ny * 0.48,
            "angle": th,
            "width": 0.72,
            "height": 0.64,
            "material": "ideal",
            "customMass": True,
            "mass": 4.0,
        }
    )

    sx2, sy2 = make_track(2.5, "纯滚动实心柱", 0.75)
    world.add_body(
        {
            "name": "实心圆柱 (I=½mR², a=⅔g·sinθ)",
            "shape": "circle",
            "type": "dynamic",
            "x": sx2 + nx * 0.54,
            "y": sy2 + ny * 0.54,
            "radius": 0.38,
            "hollow": False,
            "material": "ideal",
            "color": "#34d399",
            "customMass": True,
            "mass": 4.0,
            "muStatic": 0.75,
            "muDynamic": 0.65,
        }
    )

    sx3, sy3 = make_track(0.4, "纯滚动空心环", 0.75)
    world.add_body(
        {
            "name": "空心薄环 (I=mR², a=½g·sinθ)",
            "shape": "circle",
            "type": "dynamic",
            "x": sx3 + nx * 0.54,
            "y": sy3 + ny * 0.54,
            "radius": 0.38,
            "hollow": True,
            "material": "ideal_brass",
            "customMass": True,
            "mass": 4.0,
            "muStatic": 0.75,
            "muDynamic": 0.65,
        }
    )

    world.capture_authored_state()
    return b_ideal.id


def buoyancy_osc(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, -9.81
    world.buoyancy_enabled = True
    world.fluid_level_y = 2.4
    world.fluid_density = 15.0
    world.fluid_drag = 0.0

    world.add_body(
        {
            "name": "水池底部基座",
            "shape": "box",
            "type": "static",
            "x": 0.0,
            "y": -0.4,
            "width": 18.0,
            "height": 0.8,
            "material": "ideal",
        }
    )

    float_a = world.add_body(
        {
            "name": "轻质浮块 A (无损简谐沉浮)",
            "shape": "box",
            "type": "dynamic",
            "x": -2.4,
            "y": 2.9,
            "width": 1.4,
            "height": 1.2,
            "lockRotation": True,
            "material": "ideal",
            "color": "#38d9f5",
            "customMass": True,
            "mass": 11.0,
        }
    )

    world.add_body(
        {
            "name": "宽体浮船 B (演示浮心稳心恢复力矩扶正!)",
            "shape": "box",
            "type": "dynamic",
            "x": 2.4,
            "y": 2.35,
            "angle": 0.28,
            "width": 2.0,
            "height": 0.95,
            "lockRotation": False,
            "material": "ideal_brass",
            "customMass": True,
            "mass": 15.0,
        }
    )

    world.capture_authored_state()
    return float_a.id


# ==================== GROUP VII: CELESTIAL CHOREOGRAPHY & NON-INERTIAL FRAMES ====================


def kepler_orbit(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0
    world.n_body_gravity = True
    world.G = 2.5

    sun = world.add_body(
        {
            "name": "中心恒星 M (80 kg)",
            "shape": "circle",
            "type": "dynamic",
            "x": 0.0,
            "y": 2.2,
            "radius": 0.55,
            "material": "ideal_brass",
            "customMass": True,
            "mass": 80.0,
        }
    )

    p1 = world.add_body(
        {
            "name": "椭圆轨道内行星 m₁",
            "shape": "particle",
            "type": "dynamic",
            "x": 2.6,
            "y": 2.2,
            "radius": 0.18,
            "vx": 0.0,
            "vy": 9.8,
            "color": "#38d9f5",
            "customMass": True,
            "mass": 1.5,
        }
    )

    world.add_body(
        {
            "name": "近圆轨道外行星 m₂",
            "shape": "particle",
            "type": "dynamic",
            "x": -4.8,
            "y": 2.2,
            "radius": 0.2,
            "vx": 0.0,
            "vy": -6.45,
            "color": "#fb7185",
            "customMass": True,
            "mass": 1.5,
        }
    )

    sun.vy = -(p1.mass * p1.vy + 1.5 * -6.45) / sun.mass
    world.capture_authored_state()
    return p1.id


def three_body_fig8(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0
    world.n_body_gravity = True

    S = 3.6
    m = 4.0
    world.G = 9.0
    v_scale = math.sqrt((world.G * m) / S)
    cy = 2.4

    x1 = 0.97000436 * S
    y1 = -0.24308753 * S
    vx3 = -0.93240737 * v_scale
    vy3 = -0.86473146 * v_scale

    s1 = world.add_body(
        {
            "name": "三体恒星 A",
            "shape": "particle",
            "type": "dynamic",
            "x": x1,
            "y": cy + y1,
            "vx": -0.5 * vx3,
            "vy": -0.5 * vy3,
            "radius": 0.24,
            "color": "#f5ae52",
            "customMass": True,
            "mass": m,
        }
    )
    world.add_body(
        {
            "name": "三体恒星 B",
            "shape": "particle",
            "type": "dynamic",
            "x": -x1,
            "y": cy - y1,
            "vx": -0.5 * vx3,
            "vy": -0.5 * vy3,
            "radius": 0.24,
            "color": "#38d9f5",
            "customMass": True,
            "mass": m,
        }
    )
    world.add_body(
        {
            "name": "三体恒星 C",
            "shape": "particle",
            "type": "dynamic",
            "x": 0.0,
            "y": cy,
            "vx": vx3,
            "vy": vy3,
            "radius": 0.24,
            "color": "#fb7185",
            "customMass": True,
            "mass": m,
        }
    )

    world.capture_authored_state()
    return s1.id


def coriolis_frame(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0
    world.frame_omega = 1.15

    world.add_body(
        {
            "name": "旋转参考系原点盘",
            "shape": "circle",
            "type": "static",
            "x": 0.0,
            "y": 0.0,
            "radius": 0.25,
            "material": "ideal",
        }
    )

    world.add_body(
        {
            "name": "径向发射质点 A (向右科里奥利偏转)",
            "shape": "particle",
            "type": "dynamic",
            "x": 0.0,
            "y": 0.45,
            "vx": 0.0,
            "vy": 4.2,
            "radius": 0.17,
            "color": "#38d9f5",
            "customMass": True,
            "mass": 2.0,
        }
    )

    world.add_body(
        {
            "name": "反向径向质点 B",
            "shape": "particle",
            "type": "dynamic",
            "x": 0.0,
            "y": -0.45,
            "vx": 0.0,
            "vy": -4.2,
            "radius": 0.17,
            "color": "#f5ae52",
            "customMass": True,
            "mass": 2.0,
        }
    )

    foucault = world.add_body(
        {
            "name": "傅科摆进动振子 (花瓣玫瑰轨)",
            "shape": "particle",
            "type": "dynamic",
            "x": 3.2,
            "y": 2.6,
            "radius": 0.2,
            "color": "#fb7185",
            "customMass": True,
            "mass": 2.0,
        }
    )
    world.add_constraint(
        SpringJoint(
            {
                "name": "中心各向同性恢复力弹簧",
                "bodyAId": None,
                "localA": {"x": 0.0, "y": 2.6},
                "bodyBId": foucault.id,
                "localB": {"x": 0.0, "y": 0.0},
                "restLength": 0.05,
                "stiffness": 26.0,
                "damping": 0.0,
            }
        )
    )

    world.capture_authored_state()
    return foucault.id


# ==================== GROUP VIII: GEOMETRICAL OPTICS & DISPERSION ====================


def prism_dispersion(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0

    prism = world.add_body(
        {
            "name": "重火石玻璃等边三棱镜 (n₀=1.62, 强色散)",
            "shape": "polygon",
            "sides": 3,
            "type": "static",
            "x": -1.35,
            "y": 2.35,
            "radius": 2.45,
            "angle": math.pi,
            "opticalMode": "glass",
            "refractiveIndex": 1.62,
            "dispersion": 0.095,
            "material": "ideal",
        }
    )

    world.add_body(
        {
            "name": "光谱观测接收屏 (红680nm → 紫410nm)",
            "shape": "box",
            "type": "static",
            "x": 5.75,
            "y": 0.75,
            "width": 0.24,
            "height": 6.8,
            "angle": 0.12,
            "opticalMode": "absorber",
            "color": "#334155",
            "material": "ideal",
        }
    )

    world.add_body(
        {
            "name": "辅助镀银平面反射镜",
            "shape": "box",
            "type": "static",
            "x": -2.4,
            "y": 5.15,
            "width": 2.2,
            "height": 0.16,
            "angle": -0.22,
            "opticalMode": "mirror",
            "material": "ideal",
        }
    )

    world.add_ray_source(
        {
            "name": "准直太阳白光束 (7波长复合光)",
            "x": -6.0,
            "y": 0.45,
            "angle": 0.58,
            "mode": "white",
            "maxBounces": 14,
        }
    )

    world.capture_authored_state()
    return prism.id


def lens_mirror_optics(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0

    convex_lens = world.add_body(
        {
            "name": "上光路：双凸球面会聚透镜 (n=1.56, R=2.8m)",
            "shape": "box",
            "type": "static",
            "x": -1.8,
            "y": 3.9,
            "width": 0.68,
            "height": 2.5,
            "opticalMode": "glass",
            "refractiveIndex": 1.56,
            "dispersion": 0.0,
            "lensType": "biconvex",
            "lensRadius": 2.8,
            "material": "ideal",
        }
    )

    world.add_body(
        {
            "name": "上光路焦后成像屏",
            "shape": "box",
            "type": "static",
            "x": 5.8,
            "y": 3.9,
            "width": 0.2,
            "height": 2.8,
            "opticalMode": "absorber",
            "material": "ideal",
        }
    )

    world.add_ray_source(
        {
            "name": "532nm 绿光平行准直光束",
            "x": -6.0,
            "y": 3.9,
            "angle": 0.0,
            "mode": "parallel",
            "rayCount": 7,
            "spread": 1.9,
            "wavelengthNm": 532,
        }
    )

    world.add_body(
        {
            "name": "下光路：双凹发散球面透镜 (n=1.56)",
            "shape": "box",
            "type": "static",
            "x": -2.4,
            "y": 0.9,
            "width": 0.5,
            "height": 2.1,
            "opticalMode": "glass",
            "refractiveIndex": 1.56,
            "dispersion": 0.0,
            "lensType": "biconcave",
            "lensRadius": 2.6,
            "material": "ideal",
        }
    )

    world.add_body(
        {
            "name": "右侧凹面球面反射镜 (R=4.2m)",
            "shape": "arc",
            "type": "static",
            "x": 1.6,
            "y": 0.9,
            "radius": 4.2,
            "wallThickness": 0.18,
            "arcStart": -0.36,
            "arcSweep": 0.72,
            "opticalMode": "mirror",
            "material": "ideal",
        }
    )

    world.add_ray_source(
        {
            "name": "465nm 蓝光平行准直光束",
            "x": -6.0,
            "y": 0.9,
            "angle": 0.0,
            "mode": "parallel",
            "rayCount": 5,
            "spread": 1.1,
            "wavelengthNm": 465,
        }
    )

    world.capture_authored_state()
    return convex_lens.id


def total_internal_reflection(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0

    guide = world.add_body(
        {
            "name": "高折射率光导波导芯层 (n=1.68, 全反射传光)",
            "shape": "box",
            "type": "static",
            "x": 0.2,
            "y": 4.15,
            "width": 9.2,
            "height": 0.95,
            "angle": -0.05,
            "opticalMode": "glass",
            "refractiveIndex": 1.68,
            "dispersion": 0.0,
            "material": "ideal",
        }
    )

    world.add_ray_source(
        {
            "name": "光纤耦合红光激光器 (650nm)",
            "x": -5.8,
            "y": 4.72,
            "angle": -0.36,
            "mode": "single",
            "wavelengthNm": 650,
            "maxBounces": 24,
        }
    )

    world.add_body(
        {
            "name": "半厚玻璃砖 (n=1.60, 临界角 θc=38.7°)",
            "shape": "box",
            "type": "static",
            "x": 0.0,
            "y": 1.15,
            "width": 7.4,
            "height": 1.8,
            "opticalMode": "glass",
            "refractiveIndex": 1.6,
            "dispersion": 0.0,
            "material": "ideal",
        }
    )

    world.add_ray_source(
        {
            "name": "扇形激光束 (展示折射→掠射临界→全反射)",
            "x": -2.2,
            "y": 0.55,
            "angle": 0.90,
            "mode": "fan",
            "rayCount": 9,
            "spread": 0.96,
            "wavelengthNm": 490,
            "maxBounces": 12,
        }
    )

    world.capture_authored_state()
    return guide.id


# ==================== GROUP IX: THERMODYNAMICS & KINETIC THEORY ====================


def adiabatic_piston_gas(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, -9.81

    world.add_body(
        {
            "name": "绝热气缸底壁",
            "shape": "box",
            "type": "static",
            "x": 0.0,
            "y": -0.25,
            "width": 5.6,
            "height": 0.5,
            "material": "ideal",
        }
    )
    world.add_body(
        {
            "name": "绝热气缸左壁",
            "shape": "box",
            "type": "static",
            "x": -2.55,
            "y": 3.1,
            "width": 0.5,
            "height": 6.8,
            "material": "ideal",
        }
    )
    world.add_body(
        {
            "name": "绝热气缸右壁",
            "shape": "box",
            "type": "static",
            "x": 2.55,
            "y": 3.1,
            "width": 0.5,
            "height": 6.8,
            "material": "ideal",
        }
    )

    piston = world.add_body(
        {
            "name": "绝热重活塞 (M=11kg, 重力压缩气体升温)",
            "shape": "box",
            "type": "dynamic",
            "x": 0.0,
            "y": 5.1,
            "width": 4.56,
            "height": 0.46,
            "color": "#f5ae52",
            "material": "ideal",
            "customMass": True,
            "mass": 11.0,
        }
    )

    world.add_constraint(
        PrismaticJoint(
            {
                "name": "无摩擦竖直气缸导轨",
                "bodyAId": None,
                "localA": {"x": 0.0, "y": 3.0},
                "localAxisA": {"x": 0.0, "y": 1.0},
                "bodyBId": piston.id,
                "localB": {"x": 0.0, "y": 0.0},
                "lockRotation": True,
                "guideLength": 6.4,
            }
        )
    )

    cols, rows = 6, 6
    for r in range(rows):
        for c in range(cols):
            idx = r * cols + c
            ang = idx * 2.39996 + 0.4
            spd = 4.4 + (idx % 3) * 0.5
            mol = world.add_body(
                {
                    "name": f"气体分子_{idx + 1}",
                    "shape": "particle",
                    "type": "dynamic",
                    "x": -1.85 + c * 0.74 + (r % 2) * 0.12,
                    "y": 0.55 + r * 0.72,
                    "vx": math.cos(ang) * spd,
                    "vy": math.sin(ang) * spd,
                    "radius": 0.11,
                    "color": "#38d9f5" if idx % 2 == 0 else "#60a5fa",
                    "customMass": True,
                    "mass": 0.35,
                }
            )
            mol.max_trail = 0

    world.capture_authored_state()
    return piston.id


def brownian_equipartition(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0

    cx, cy = 0.0, 2.4
    W, H = 10.4, 6.4
    world.add_body(
        {
            "name": "绝热容器下壁",
            "shape": "box",
            "type": "static",
            "x": cx,
            "y": cy - H * 0.5 - 0.2,
            "width": W + 0.8,
            "height": 0.4,
            "material": "ideal",
        }
    )
    world.add_body(
        {
            "name": "绝热容器上壁",
            "shape": "box",
            "type": "static",
            "x": cx,
            "y": cy + H * 0.5 + 0.2,
            "width": W + 0.8,
            "height": 0.4,
            "material": "ideal",
        }
    )
    world.add_body(
        {
            "name": "绝热容器左壁",
            "shape": "box",
            "type": "static",
            "x": cx - W * 0.5 - 0.2,
            "y": cy,
            "width": 0.4,
            "height": H,
            "material": "ideal",
        }
    )
    world.add_body(
        {
            "name": "绝热容器右壁",
            "shape": "box",
            "type": "static",
            "x": cx + W * 0.5 + 0.2,
            "y": cy,
            "width": 0.4,
            "height": H,
            "material": "ideal",
        }
    )

    pollen = world.add_body(
        {
            "name": "悬浮布朗花粉微粒 (M=7.5kg, 初静止→随机游走)",
            "shape": "circle",
            "type": "dynamic",
            "x": 0.0,
            "y": cy,
            "radius": 0.52,
            "vx": 0.0,
            "vy": 0.0,
            "color": "#f5ae52",
            "material": "ideal",
            "customMass": True,
            "mass": 7.5,
        }
    )
    pollen.max_trail = 900

    idx = 0
    for r in range(5):
        for c in range(8):
            px = -4.3 + c * 1.23
            py = cy - 2.3 + r * 1.15
            if math.hypot(px, py - cy) < 1.05:
                continue
            idx += 1
            is_heavy = idx % 2 == 0
            ang = idx * 2.39996
            spd = 3.8 if is_heavy else 2.2
            m = world.add_body(
                {
                    "name": f"重气体分子 Ar_{idx} (1.5kg)" if is_heavy else f"轻气体分子 He_{idx} (0.3kg)",
                    "shape": "particle",
                    "type": "dynamic",
                    "x": px,
                    "y": py,
                    "vx": math.cos(ang) * spd,
                    "vy": math.sin(ang) * spd,
                    "radius": 0.14 if is_heavy else 0.1,
                    "color": "#fb7185" if is_heavy else "#38d9f5",
                    "customMass": True,
                    "mass": 1.5 if is_heavy else 0.3,
                }
            )
            m.max_trail = 0

    world.capture_authored_state()
    return pollen.id


def lennard_jones_crystal(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0
    world.lj_enabled = True
    world.lj_epsilon = 2.4
    world.lj_sigma = 0.46

    cy = 2.4
    world.add_body({"name": "腔体下壁", "shape": "box", "type": "static", "x": 0.0, "y": cy - 3.4, "width": 12.4, "height": 0.4, "material": "ideal"})
    world.add_body({"name": "腔体上壁", "shape": "box", "type": "static", "x": 0.0, "y": cy + 3.4, "width": 12.4, "height": 0.4, "material": "ideal"})
    world.add_body({"name": "腔体左壁", "shape": "box", "type": "static", "x": -6.0, "y": cy, "width": 0.4, "height": 6.4, "material": "ideal"})
    world.add_body({"name": "腔体右壁", "shape": "box", "type": "static", "x": 6.0, "y": cy, "width": 0.4, "height": 6.4, "material": "ideal"})

    a = (2.0 ** (1.0 / 6.0)) * world.lj_sigma
    dy_row = (a * math.sqrt(3.0)) / 2.0
    center_atom = None
    count = 0

    for q in range(-2, 3):
        for p in range(-2, 3):
            if abs(p + q) > 2:
                continue
            count += 1
            x = 1.2 + (p + q * 0.5) * a
            y = cy + q * dy_row
            atom = world.add_body(
                {
                    "name": f"晶格原子_{count}",
                    "shape": "particle",
                    "type": "dynamic",
                    "x": x,
                    "y": y,
                    "vx": 0.0,
                    "vy": 0.0,
                    "radius": 0.14,
                    "color": "#38d9f5",
                    "customMass": True,
                    "mass": 1.0,
                }
            )
            atom.max_trail = 45
            if p == 0 and q == 0:
                center_atom = atom

    imp_coords = [
        (0.0, 0.0),
        (-a * 0.866, a * 0.5),
        (-a * 0.866, -a * 0.5),
    ]
    for k, (dx, dy) in enumerate(imp_coords):
        imp = world.add_body(
            {
                "name": f"高能撞击团簇_{k + 1}",
                "shape": "particle",
                "type": "dynamic",
                "x": -3.6 + dx,
                "y": cy + 0.08 + dy,
                "vx": 3.6,
                "vy": 0.0,
                "radius": 0.15,
                "color": "#f5ae52",
                "customMass": True,
                "mass": 1.0,
            }
        )
        imp.max_trail = 80

    world.capture_authored_state()
    return center_atom.id if center_atom is not None else None


# ==================== GROUP X: MECHANICAL WAVES, ACOUSTICS & INTERFERENCE ====================


def string_standing_wave(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0

    N = 18
    x_start = -5.4
    dx = 0.6
    y_top = 3.6
    top_beads = []

    for i in range(N):
        b = world.add_body(
            {
                "name": f"驻波弦质点_{i + 1}",
                "shape": "particle",
                "type": "dynamic",
                "x": x_start + i * dx,
                "y": y_top,
                "radius": 0.12,
                "color": "#38d9f5" if i % 2 == 0 else "#60a5fa",
                "customMass": True,
                "mass": 0.3,
                "forces": (
                    [
                        {
                            "name": "n=3 驻波本征谐振激励",
                            "fx": 0.0,
                            "fy": 4.5,
                            "waveform": "sine",
                            "freq": 0.8736,
                            "phaseDeg": 0.0,
                        }
                    ]
                    if i == 0
                    else []
                ),
            }
        )
        b.max_trail = 0
        world.add_constraint(
            PrismaticJoint(
                {
                    "name": f"横波导引_{i + 1}",
                    "bodyAId": None,
                    "localA": {"x": b.x, "y": y_top},
                    "localAxisA": {"x": 0.0, "y": 1.0},
                    "bodyBId": b.id,
                    "localB": {"x": 0.0, "y": 0.0},
                    "lockRotation": True,
                    "guideLength": 3.0,
                }
            )
        )
        top_beads.append(b)

    k_str = 45.0
    r_len = 0.1
    for i in range(N - 1):
        world.add_constraint(
            SpringJoint(
                {
                    "name": f"弦张力段_{i + 1}",
                    "bodyAId": top_beads[i].id,
                    "bodyBId": top_beads[i + 1].id,
                    "restLength": r_len,
                    "stiffness": k_str,
                    "damping": 0.0,
                }
            )
        )
    world.add_constraint(
        SpringJoint(
            {
                "name": "右固定端锚点",
                "bodyAId": top_beads[N - 1].id,
                "bodyBId": None,
                "localB": {"x": x_start + N * dx, "y": y_top},
                "restLength": r_len,
                "stiffness": k_str,
                "damping": 0.0,
            }
        )
    )
    world.add_constraint(
        SpringJoint(
            {
                "name": "左边界弹性端",
                "bodyAId": None,
                "localA": {"x": x_start - dx, "y": y_top},
                "bodyBId": top_beads[0].id,
                "restLength": r_len,
                "stiffness": k_str,
                "damping": 0.0,
            }
        )
    )

    y_bot = 0.9
    bot_beads = []
    for i in range(N):
        u = (i - 3.5) / 1.8
        y_pulse = 1.05 * math.exp(-u * u)
        b = world.add_body(
            {
                "name": f"脉冲弦质点_{i + 1}",
                "shape": "particle",
                "type": "dynamic",
                "x": x_start + i * dx,
                "y": y_bot + y_pulse,
                "radius": 0.12,
                "color": "#f5ae52",
                "customMass": True,
                "mass": 0.3,
            }
        )
        b.max_trail = 0
        world.add_constraint(
            PrismaticJoint(
                {
                    "name": f"脉冲横波导引_{i + 1}",
                    "bodyAId": None,
                    "localA": {"x": b.x, "y": y_bot},
                    "localAxisA": {"x": 0.0, "y": 1.0},
                    "bodyBId": b.id,
                    "localB": {"x": 0.0, "y": 0.0},
                    "lockRotation": True,
                    "guideLength": 3.0,
                }
            )
        )
        bot_beads.append(b)

    world.add_constraint(
        SpringJoint(
            {
                "name": "脉冲左固定端",
                "bodyAId": None,
                "localA": {"x": x_start - dx, "y": y_bot},
                "bodyBId": bot_beads[0].id,
                "restLength": r_len,
                "stiffness": k_str,
                "damping": 0.0,
            }
        )
    )
    for i in range(N - 1):
        world.add_constraint(
            SpringJoint(
                {
                    "name": f"脉冲张力段_{i + 1}",
                    "bodyAId": bot_beads[i].id,
                    "bodyBId": bot_beads[i + 1].id,
                    "restLength": r_len,
                    "stiffness": k_str,
                    "damping": 0.0,
                }
            )
        )
    world.add_constraint(
        SpringJoint(
            {
                "name": "脉冲右固定端",
                "bodyAId": bot_beads[N - 1].id,
                "bodyBId": None,
                "localB": {"x": x_start + N * dx, "y": y_bot},
                "restLength": r_len,
                "stiffness": k_str,
                "damping": 0.0,
            }
        )
    )

    world.capture_authored_state()
    return top_beads[4].id


def wave_impedance_chain(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0

    N = 22
    x_start = -5.75
    dx = 0.55
    cy = 2.4
    k_str = 55.0
    r_len = 0.08
    beads = []

    for i in range(N):
        is_dense = i >= 11
        u = (i - 2.5) / 1.5
        vy_init = 4.8 * math.exp(-u * u) if i <= 6 else 0.0
        b = world.add_body(
            {
                "name": f"重介质质点_{i + 1} (m₂=1.32kg)" if is_dense else f"轻介质质点_{i + 1} (m₁=0.22kg)",
                "shape": "particle",
                "type": "dynamic",
                "x": x_start + i * dx,
                "y": cy,
                "vy": vy_init,
                "radius": 0.17 if is_dense else 0.11,
                "color": "#f5ae52" if is_dense else "#38d9f5",
                "customMass": True,
                "mass": 1.32 if is_dense else 0.22,
            }
        )
        b.max_trail = 0
        world.add_constraint(
            PrismaticJoint(
                {
                    "name": f"介质横波导引_{i + 1}",
                    "bodyAId": None,
                    "localA": {"x": b.x, "y": cy},
                    "localAxisA": {"x": 0.0, "y": 1.0},
                    "bodyBId": b.id,
                    "localB": {"x": 0.0, "y": 0.0},
                    "lockRotation": True,
                    "guideLength": 4.0,
                }
            )
        )
        beads.append(b)

    world.add_constraint(
        SpringJoint(
            {
                "name": "左端锚点",
                "bodyAId": None,
                "localA": {"x": x_start - dx, "y": cy},
                "bodyBId": beads[0].id,
                "restLength": r_len,
                "stiffness": k_str,
                "damping": 0.0,
            }
        )
    )
    for i in range(N - 1):
        world.add_constraint(
            SpringJoint(
                {
                    "name": f"耦合张力_{i + 1}",
                    "bodyAId": beads[i].id,
                    "bodyBId": beads[i + 1].id,
                    "restLength": r_len,
                    "stiffness": k_str,
                    "damping": 0.0,
                }
            )
        )
    world.add_constraint(
        SpringJoint(
            {
                "name": "右端锚点",
                "bodyAId": beads[N - 1].id,
                "bodyBId": None,
                "localB": {"x": x_start + N * dx, "y": cy},
                "restLength": r_len,
                "stiffness": k_str,
                "damping": 0.0,
            }
        )
    )

    world.capture_authored_state()
    return beads[10].id


def doppler_mach_cone(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0

    world.add_body(
        {
            "name": "亚音速多普勒波源 (M=0.56, 前密后疏)",
            "shape": "particle",
            "type": "dynamic",
            "x": -4.8,
            "y": 4.1,
            "vx": 1.45,
            "vy": 0.0,
            "radius": 0.18,
            "color": "#38d9f5",
            "waveEmitter": True,
            "waveSpeed": 2.6,
            "waveFreq": 3.0,
            "customMass": True,
            "mass": 1.0,
        }
    )

    jet = world.add_body(
        {
            "name": "超音速飞行波源 (Mach 1.60, 马赫锥 μ=38.7°)",
            "shape": "particle",
            "type": "dynamic",
            "x": -6.0,
            "y": 1.15,
            "vx": 4.16,
            "vy": 0.0,
            "radius": 0.2,
            "color": "#fb7185",
            "waveEmitter": True,
            "waveSpeed": 2.6,
            "waveFreq": 4.2,
            "customMass": True,
            "mass": 1.0,
        }
    )

    world.capture_authored_state()
    return jet.id


def double_slit_interference(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0

    s1 = world.add_body(
        {
            "name": "相干波源 S₁ (f=2.2Hz, φ=0°)",
            "shape": "particle",
            "type": "static",
            "x": -2.8,
            "y": 3.9,
            "radius": 0.18,
            "color": "#38d9f5",
            "waveEmitter": True,
            "waveSpeed": 2.8,
            "waveFreq": 2.2,
            "wavePhaseDeg": 0.0,
        }
    )

    world.add_body(
        {
            "name": "相干波源 S₂ (f=2.2Hz, φ=0°)",
            "shape": "particle",
            "type": "static",
            "x": -2.8,
            "y": 0.9,
            "radius": 0.18,
            "color": "#38d9f5",
            "waveEmitter": True,
            "waveSpeed": 2.8,
            "waveFreq": 2.2,
            "wavePhaseDeg": 0.0,
        }
    )

    world.capture_authored_state()
    return s1.id


# ==================== GROUP XI: CAPACITOR RAILGUN, PLASMA DRIFT, MAGNUS, PERCUSSION, ROCKET & ASTRO ====================


def capacitor_railgun(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0

    world.add_field(
        {
            "name": "电磁炮导轨匀强磁场室",
            "shape": "rect",
            "x": 0.6,
            "y": 2.4,
            "width": 11.4,
            "height": 3.2,
            "bz": 2.0,
            "ex": 0.0,
            "ey": 0.0,
        }
    )

    world.add_body({"name": "电磁炮上导电轨", "shape": "box", "type": "static", "x": 0.4, "y": 3.4, "width": 12.2, "height": 0.16, "material": "ideal"})
    world.add_body({"name": "电磁炮下导电轨", "shape": "box", "type": "static", "x": 0.4, "y": 1.4, "width": 12.2, "height": 0.16, "material": "ideal"})

    armature = world.add_body(
        {
            "name": "电枢弹丸 (C=0.4F, U₀=15V → vf=3.77m/s)",
            "shape": "box",
            "type": "dynamic",
            "x": -4.2,
            "y": 2.4,
            "width": 0.34,
            "height": 1.9,
            "color": "#38d9f5",
            "customMass": True,
            "mass": 1.0,
            "isConductor": True,
            "conductorLength": 1.6,
            "resistance": 0.4,
            "circuitGroup": 0,
            "capacitorC": 0.4,
            "capacitorVoltage": 15.0,
        }
    )

    world.add_constraint(
        PrismaticJoint(
            {
                "name": "无摩擦发射导轨约束",
                "bodyAId": None,
                "localA": {"x": 0.0, "y": 2.4},
                "localAxisA": {"x": 1.0, "y": 0.0},
                "bodyBId": armature.id,
                "localB": {"x": 0.0, "y": 0.0},
                "lockRotation": True,
                "guideLength": 12.0,
            }
        )
    )

    world.capture_authored_state()
    return armature.id


def exb_trochoid_drift(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0

    world.add_field(
        {
            "name": "上室：正交电磁场 E×B 摆线漂移区",
            "shape": "rect",
            "x": 0.0,
            "y": 4.1,
            "width": 11.8,
            "height": 2.6,
            "bz": 2.0,
            "ex": 0.0,
            "ey": 3.6,
        }
    )

    ion_cycloid = world.add_body(
        {
            "name": "初静止正离子 (标准旋轮线/摆线漂移 vd=E/B)",
            "shape": "particle",
            "type": "dynamic",
            "x": -5.0,
            "y": 3.3,
            "vx": 0.0,
            "vy": 0.0,
            "charge": 1.0,
            "color": "#38d9f5",
            "customMass": True,
            "mass": 1.0,
        }
    )
    ion_cycloid.max_trail = 600

    world.add_field(
        {
            "name": "下室：非均匀磁场 ∇B 导心梯度漂移区 (∂Bz/∂y=+0.9)",
            "shape": "rect",
            "x": 0.0,
            "y": 1.0,
            "width": 11.8,
            "height": 2.6,
            "bz": 2.1,
            "gradBx": 0.0,
            "gradBy": 0.95,
            "ex": 0.0,
            "ey": 0.0,
        }
    )

    ion_grad_b = world.add_body(
        {
            "name": "回旋正离子 (强场曲率小·弱场曲率大 → ∇B漂移)",
            "shape": "particle",
            "type": "dynamic",
            "x": 3.2,
            "y": 1.0,
            "vx": 0.0,
            "vy": 2.4,
            "charge": 1.0,
            "color": "#f5ae52",
            "customMass": True,
            "mass": 1.0,
        }
    )
    ion_grad_b.max_trail = 600

    world.capture_authored_state()
    return ion_cycloid.id


def magnus_aerodynamics(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, -9.81

    world.add_body(
        {
            "name": "绿茵球场地面",
            "shape": "box",
            "type": "static",
            "x": 0.5,
            "y": -0.35,
            "width": 22.0,
            "height": 0.7,
            "material": "ideal",
        }
    )

    configs = [
        ("下旋飘升球 (ω=+14 rad/s, 向上马格努斯升力)", 14.0, "#38d9f5"),
        ("无旋标准抛体球 (ω=0, 伽利略抛物线基准)", 0.0, "#94a3b8"),
        ("上旋急坠弧线球 (ω=-14 rad/s, 向下伯努利压降)", -14.0, "#fb7185"),
    ]

    balls = []
    for label, omega, col in configs:
        b = world.add_body(
            {
                "name": label,
                "shape": "circle",
                "type": "dynamic",
                "x": -5.8,
                "y": 1.8,
                "radius": 0.24,
                "vx": 8.8,
                "vy": 4.4,
                "omega": omega,
                "magnusCoeff": 0.13,
                "quadDrag": 0.0,
                "color": col,
                "material": "ideal",
                "customMass": True,
                "mass": 1.0,
                "collisionGroup": -1,
            }
        )
        balls.append(b)

    world.capture_authored_state()
    return balls[0].id


def center_of_percussion(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0

    L = 3.6
    w_rod = 0.28
    d_cp = (L * L / 3.0 + (w_rod * w_rod) / 12.0) / (L * 0.5)

    rod_left = world.add_body(
        {
            "name": "左自由刚杆：正中打击中心 (顶端瞬心零反冲!)",
            "shape": "box",
            "type": "dynamic",
            "x": -2.5,
            "y": 2.4,
            "width": w_rod,
            "height": L,
            "color": "#34d399",
            "material": "ideal",
            "customMass": True,
            "mass": 3.0,
        }
    )

    world.add_body(
        {
            "name": "左顶端瞬心见证球 (纹丝不动 v=0!)",
            "shape": "particle",
            "type": "dynamic",
            "x": -2.5 - w_rod * 0.5 - 0.165,
            "y": 2.4 + L * 0.5 - 0.05,
            "radius": 0.16,
            "color": "#34d399",
            "customMass": True,
            "mass": 0.5,
        }
    )

    world.add_body(
        {
            "name": "左撞击球 (精确击中打击中心 d≈2L/3)",
            "shape": "circle",
            "type": "dynamic",
            "x": -4.2,
            "y": 2.4 + L * 0.5 - d_cp,
            "radius": 0.22,
            "vx": 5.5,
            "vy": 0.0,
            "color": "#38d9f5",
            "material": "ideal",
            "customMass": True,
            "mass": 1.0,
        }
    )

    world.add_body(
        {
            "name": "右自由刚杆：偏离打击中心 (顶端剧烈后坐反冲!)",
            "shape": "box",
            "type": "dynamic",
            "x": 2.7,
            "y": 2.4,
            "width": w_rod,
            "height": L,
            "color": "#f5ae52",
            "material": "ideal",
            "customMass": True,
            "mass": 3.0,
        }
    )

    world.add_body(
        {
            "name": "右顶端反冲见证球 (被剧烈弹飞!)",
            "shape": "particle",
            "type": "dynamic",
            "x": 2.7 - w_rod * 0.5 - 0.165,
            "y": 2.4 + L * 0.5 - 0.05,
            "radius": 0.16,
            "color": "#fb7185",
            "customMass": True,
            "mass": 0.5,
        }
    )

    world.add_body(
        {
            "name": "右撞击球 (偏离打击中心击中底端)",
            "shape": "circle",
            "type": "dynamic",
            "x": 1.0,
            "y": 0.85,
            "radius": 0.22,
            "vx": 5.5,
            "vy": 0.0,
            "color": "#fb7185",
            "material": "ideal",
            "customMass": True,
            "mass": 1.0,
        }
    )

    world.capture_authored_state()
    return rod_left.id


def rocket_propulsion(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0

    rocket = world.add_body(
        {
            "name": "主箭体载荷舱 (M=3.0kg, 反冲加速)",
            "shape": "box",
            "type": "dynamic",
            "x": 0.8,
            "y": 2.4,
            "width": 1.8,
            "height": 0.85,
            "color": "#38d9f5",
            "material": "ideal",
            "customMass": True,
            "mass": 3.0,
            "lockRotation": True,
        }
    )

    stage1 = world.add_body(
        {
            "name": "一级推进工质质量块 (m₁=1.5kg)",
            "shape": "box",
            "type": "dynamic",
            "x": -0.5,
            "y": 2.4,
            "width": 0.65,
            "height": 0.72,
            "vx": 0.0,
            "color": "#f5ae52",
            "material": "ideal",
            "customMass": True,
            "mass": 1.5,
            "lockRotation": True,
        }
    )

    stage2 = world.add_body(
        {
            "name": "二级高速喷射工质 (m₂=1.0kg)",
            "shape": "box",
            "type": "dynamic",
            "x": -1.25,
            "y": 2.4,
            "width": 0.55,
            "height": 0.62,
            "vx": 0.0,
            "color": "#fb7185",
            "material": "ideal",
            "customMass": True,
            "mass": 1.0,
            "lockRotation": True,
        }
    )

    rocket.add_force(
        {
            "id": 901,
            "name": "一级发动机推力 (+F)",
            "fx": 16.0,
            "fy": 0.0,
            "localAnchor": {"x": -0.9, "y": 0.0},
            "space": "world",
            "waveform": "constant",
            "freq": 1.0,
            "phaseDeg": 0.0,
            "enabled": True,
            "duration": 1.2,
        }
    )
    stage1.add_force(
        {
            "id": 902,
            "name": "一级尾喷口反作用力 (-F)",
            "fx": -16.0,
            "fy": 0.0,
            "localAnchor": {"x": 0.3, "y": 0.0},
            "space": "world",
            "waveform": "constant",
            "freq": 1.0,
            "phaseDeg": 0.0,
            "enabled": True,
            "duration": 1.2,
        }
    )
    rocket.add_force(
        {
            "id": 903,
            "name": "二级离子推力 (+F₂)",
            "fx": 9.0,
            "fy": 0.0,
            "localAnchor": {"x": -0.9, "y": 0.0},
            "space": "world",
            "waveform": "constant",
            "freq": 1.0,
            "phaseDeg": 0.0,
            "enabled": True,
            "duration": 2.6,
        }
    )
    stage2.add_force(
        {
            "id": 904,
            "name": "二级高速羽流反冲 (-F₂)",
            "fx": -9.0,
            "fy": 0.0,
            "localAnchor": {"x": 0.25, "y": 0.0},
            "space": "world",
            "waveform": "constant",
            "freq": 1.0,
            "phaseDeg": 0.0,
            "enabled": True,
            "duration": 2.6,
        }
    )

    world.capture_authored_state()
    return rocket.id


def gravity_slingshot(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0
    world.n_body_gravity = True
    world.G = 2.0

    world.add_body(
        {
            "name": "巨行星木星 (M=45kg, 轨道速度 V=+3.8m/s)",
            "shape": "circle",
            "type": "dynamic",
            "x": -3.2,
            "y": 2.4,
            "vx": 3.8,
            "vy": 0.0,
            "radius": 0.26,
            "color": "#f5ae52",
            "material": "ideal",
            "customMass": True,
            "mass": 45.0,
        }
    )

    probe = world.add_body(
        {
            "name": "旅行者号探测器 (v₀=3.28 → 弹弓加速至 vf≈7.5 m/s!)",
            "shape": "particle",
            "type": "dynamic",
            "x": 2.6,
            "y": 0.3,
            "vx": -2.0,
            "vy": 2.6,
            "radius": 0.12,
            "color": "#38d9f5",
            "customMass": True,
            "mass": 0.05,
        }
    )
    probe.max_trail = 700

    world.capture_authored_state()
    return probe.id


def lagrange_trojan(world: PhysicsWorld) -> int | None:
    world.clear()
    world.gravity_x, world.gravity_y = 0.0, 0.0
    world.n_body_gravity = True
    world.G = 8.0

    R = 4.2
    m1 = 97.0
    m2 = 2.8
    m3 = 0.2
    M = m1 + m2 + m3
    omega = math.sqrt((world.G * M) / (R * R * R))

    p1 = (0.0, 0.0)
    p2 = (R, 0.0)
    p3 = (0.5 * R, (math.sqrt(3.0) * 0.5) * R)

    cm_x = (m1 * p1[0] + m2 * p2[0] + m3 * p3[0]) / M
    cm_y = (m1 * p1[1] + m2 * p2[1] + m3 * p3[1]) / M
    off_y = 2.4

    def make_body(name: str, p: tuple[float, float], m: float, r: float, col: str, dv: float = 0.0) -> Any:
        rx = p[0] - cm_x
        ry = p[1] - cm_y
        b = world.add_body(
            {
                "name": name,
                "shape": "circle" if r > 0.25 else "particle",
                "type": "dynamic",
                "x": rx,
                "y": ry + off_y,
                "vx": -omega * ry + dv,
                "vy": omega * rx,
                "radius": r,
                "color": col,
                "material": "ideal",
                "customMass": True,
                "mass": m,
            }
        )
        b.max_trail = 800
        return b

    make_body("中心恒星 (m₁=97kg)", p1, m1, 0.52, "#f5ae52")
    make_body("主行星木星 (m₂=2.8kg, μ<0.0385)", p2, m2, 0.26, "#60a5fa")
    trojan = make_body("L4 特洛伊小行星 (等边三角稳定点伴行)", p3, m3, 0.15, "#34d399", 0.04)

    mom = world.compute_momentum()
    world.bodies[0].vx -= mom["px"] / m1
    world.bodies[0].vy -= mom["py"] / m1

    world.capture_authored_state()
    return trojan.id


TEMPLATES: dict[str, Callable[[PhysicsWorld], int | None]] = {
    "conveyor_horiz": conveyor_horiz,
    "conveyor_incline": conveyor_incline,
    "plank_block": plank_block,
    "velocity_selector": velocity_selector,
    "cyclotron_accel": cyclotron_accel,
    "em_rail_single": em_rail_single,
    "em_rail_double": em_rail_double,
    "rutherford_cyclotron": rutherford_cyclotron,
    "workbench": workbench,
    "empty": empty,
    "elastic_momentum": elastic_momentum,
    "newtons_cradle": newtons_cradle,
    "ballistic_pendulum": ballistic_pendulum,
    "loop_coaster": loop_coaster,
    "rope_vs_rod": rope_vs_rod,
    "movable_bowl": movable_bowl,
    "dome_detach": dome_detach,
    "incline_wedge": incline_wedge,
    "projectile": projectile,
    "coupled_modes": coupled_modes,
    "forced_resonance": forced_resonance,
    "double_pendulum": double_pendulum,
    "slider_crank": slider_crank,
    "atwood": atwood,
    "incline_pulley": incline_pulley,
    "linkage": linkage,
    "rolling_race": rolling_race,
    "buoyancy_osc": buoyancy_osc,
    "kepler_orbit": kepler_orbit,
    "three_body_fig8": three_body_fig8,
    "coriolis_frame": coriolis_frame,
    "prism_dispersion": prism_dispersion,
    "lens_mirror_optics": lens_mirror_optics,
    "total_internal_reflection": total_internal_reflection,
    "adiabatic_piston_gas": adiabatic_piston_gas,
    "brownian_equipartition": brownian_equipartition,
    "lennard_jones_crystal": lennard_jones_crystal,
    "string_standing_wave": string_standing_wave,
    "wave_impedance_chain": wave_impedance_chain,
    "doppler_mach_cone": doppler_mach_cone,
    "double_slit_interference": double_slit_interference,
    "capacitor_railgun": capacitor_railgun,
    "exb_trochoid_drift": exb_trochoid_drift,
    "magnus_aerodynamics": magnus_aerodynamics,
    "center_of_percussion": center_of_percussion,
    "rocket_propulsion": rocket_propulsion,
    "gravity_slingshot": gravity_slingshot,
    "lagrange_trojan": lagrange_trojan,
}


def build_template(key: str, world: PhysicsWorld) -> int | None:
    fn = TEMPLATES.get(key)
    if fn is None:
        raise KeyError(f"Unknown template key: {key}")
    return fn(world)
