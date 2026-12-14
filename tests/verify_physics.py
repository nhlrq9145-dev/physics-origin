"""Comprehensive Automated Verification Suite for Native Physics Origin Engine.

Verifies:
1. 24 Classical Physics Analytical Textbook Formula Proofs
2. All 48 Canonical Models: stability, finiteness, .phso JSON round-trip, and frame timing
3. 100% English i18n coverage (0 leftover CJK characters across all 48 models)
"""

from __future__ import annotations

import json
import math
import re
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

from physics_origin.core.constraints import PulleyJoint, SpringJoint
from physics_origin.core.optics import trace_world_rays
from physics_origin.core.world import PhysicsWorld
from physics_origin.presets.templates import TEMPLATE_CATEGORIES, TEMPLATES, build_template
from physics_origin.ui.i18n import SettingsAndI18n

CJK_RE = re.compile(r"[\u4e00-\u9fff]")


def step_seconds(world: PhysicsWorld, seconds: float, dt: float = 1.0 / 60.0) -> None:
    steps = max(1, round(seconds / dt))
    for _ in range(steps):
        world.step(dt)


def run_formula_tests() -> tuple[int, int, list[str]]:
    passed = 0
    failed = 0
    errors: list[str] = []

    def check(name: str, condition: bool, detail: str) -> None:
        nonlocal passed, failed
        if condition:
            passed += 1
            print(f"  [PASS] {name:<44} | {detail}")
        else:
            failed += 1
            msg = f"  [FAIL] {name:<44} | {detail}"
            print(msg)
            errors.append(msg)

    # 1. Free-fall kinematics: y = y0 - 0.5*g*t^2, vy = -g*t
    w = PhysicsWorld()
    b = w.add_body({"shape": "particle", "x": 0, "y": 20.0, "mass": 2.0, "customMass": True})
    w.capture_authored_state()
    step_seconds(w, 1.0)
    y_exp = 20.0 - 0.5 * 9.81 * 1.0**2
    vy_exp = -9.81 * 1.0
    check(
        "1. Free-Fall Kinematics (y, vy)",
        abs(b.y - y_exp) < 1e-4 and abs(b.vy - vy_exp) < 1e-4,
        f"y={b.y:.5f} (exp {y_exp:.5f}), vy={b.vy:.5f} (exp {vy_exp:.5f})",
    )

    # 2. 45° Ideal Projectile Range: R = v0^2 / g
    w = PhysicsWorld()
    build_template("projectile", w)
    p45 = [b for b in w.bodies if "45°" in b.name][0]
    x0, y0, v0 = p45.x, p45.y, 11.0
    t_flight = 2.0 * v0 * math.sin(math.radians(45.0)) / 9.81
    step_seconds(w, t_flight)
    r_sim = p45.x - x0
    r_exp = v0 * v0 / 9.81
    check(
        "2. 45° Projectile Range R = v₀²/g",
        abs(r_sim - r_exp) < 0.08,
        f"R={r_sim:.4f} m (exp {r_exp:.4f} m), err={abs(r_sim - r_exp):.4f} m",
    )

    # 3. Hookean SHM Period: T = 2*pi*sqrt(m/k)
    w = PhysicsWorld()
    w.gravity_x, w.gravity_y = 0.0, 0.0
    m_shm, k_shm = 2.0, 32.0
    t_exp = 2.0 * math.pi * math.sqrt(m_shm / k_shm)
    blk = w.add_body({"shape": "particle", "x": 3.0, "y": 0.0, "customMass": True, "mass": m_shm})
    w.add_constraint(
        SpringJoint(
            {
                "bodyAId": None,
                "localA": {"x": 0.0, "y": 0.0},
                "bodyBId": blk.id,
                "localB": {"x": 0.0, "y": 0.0},
                "restLength": 2.0,
                "stiffness": k_shm,
                "damping": 0.0,
            }
        )
    )
    w.capture_authored_state()
    e0 = w.compute_energies()["total"]
    prev_vx = 0.0
    t_peak = 0.0
    for _ in range(round((t_exp * 1.3) * 60)):
        prev_vx = blk.vx
        w.step(1.0 / 60.0)
        if w.time > t_exp * 0.6 and prev_vx > 0.0 and blk.vx <= 0.0:
            # Linear interpolation of exact turning point
            frac = prev_vx / (prev_vx - blk.vx)
            t_peak = (w.time - 1.0 / 60.0) + frac * (1.0 / 60.0)
            break
    e1 = w.compute_energies()["total"]
    check(
        "3. Hookean SHM Period T = 2π√(m/k)",
        abs(t_peak - t_exp) < 1e-3 and abs(e1 - e0) < 1e-4,
        f"T={t_peak:.5f} s (exp {t_exp:.5f} s), ΔE={abs(e1 - e0):.2e} J",
    )

    # 4. Atwood Machine: a = (m1-m2)g/(m1+m2), T = 2*m1*m2*g/(m1+m2)
    w = PhysicsWorld()
    build_template("atwood", w)
    step_seconds(w, 0.5)
    m_heavy = w.bodies[1]
    pulley = [c for c in w.constraints if c.kind == "pulley"][0]
    a_exp = (5.0 - 3.0) * 9.81 / (5.0 + 3.0)
    t_exp_n = 2.0 * 5.0 * 3.0 * 9.81 / (5.0 + 3.0)
    a_sim = -m_heavy.vy / w.time
    check(
        "4. Atwood Acceleration & Tension T",
        abs(a_sim - a_exp) < 0.02 and abs(pulley.tension - t_exp_n) < 0.1,
        f"a={a_sim:.4f} (exp {a_exp:.4f}), T={pulley.tension:.3f} N (exp {t_exp_n:.3f} N)",
    )

    # 5. Incline-Pulley System: a = (m2 - m1*sin30)*g/(m1+m2)
    w = PhysicsWorld()
    build_template("incline_pulley", w)
    step_seconds(w, 0.45)
    m2 = w.bodies[2]
    a_exp = (3.2 - 4.0 * 0.5) * 9.81 / (4.0 + 3.2)
    a_sim = -m2.vy / w.time
    check(
        "5. Incline-Pulley Acceleration",
        abs(a_sim - a_exp) < 0.05,
        f"a={a_sim:.4f} m/s² (exp {a_exp:.4f} m/s²)",
    )

    # 6. Block-on-Plank: co-speed V = m*v0/(m+M), heat Q = 0.5*m*M/(m+M)*v0^2
    w = PhysicsWorld()
    build_template("plank_block", w)
    e0 = w.compute_energies()["total"]
    p0 = w.compute_momentum()["px"]
    step_seconds(w, 1.8)
    plank, slider = w.bodies[1], w.bodies[2]
    v_exp = 2.0 * 6.0 / (2.0 + 4.0)
    q_exp = 0.5 * (2.0 * 4.0 / 6.0) * 36.0
    e1 = w.compute_energies()["total"]
    p1 = w.compute_momentum()["px"]
    check(
        "6. Block-on-Plank Co-Speed & Heat Q",
        abs(slider.vx - v_exp) < 0.03
        and abs(plank.vx - v_exp) < 0.03
        and abs(w.thermal_loss - q_exp) < 0.2
        and abs(p1 - p0) < 0.05
        and abs(e1 - e0) < 0.2,
        f"v=({slider.vx:.3f},{plank.vx:.3f}) exp {v_exp:.3f}, Q={w.thermal_loss:.2f}J (exp {q_exp:.2f}J), ΔE={abs(e1-e0):.4f}J",
    )

    # 7. Horizontal Conveyor: co-speed v = 4.0 m/s, scratch Δs = v_b^2/(2*mu_k*g)
    w = PhysicsWorld()
    build_template("conveyor_horiz", w)
    step_seconds(w, 1.5)
    blk_a = w.bodies[2]
    ds_exp = (4.0 * 4.0) / (2.0 * 0.40 * 9.81)
    check(
        "7. Horizontal Conveyor Co-Speed & Δs",
        abs(blk_a.vx - 4.0) < 0.03 and abs(blk_a.relative_slip_dist - ds_exp) < 0.06,
        f"vx={blk_a.vx:.3f} m/s (exp 4.000), Δs={blk_a.relative_slip_dist:.3f} m (exp {ds_exp:.3f} m)",
    )

    # 8. Inclined Conveyor: a = g*(mu_k*cosθ - sinθ)
    w = PhysicsWorld()
    build_template("conveyor_incline", w)
    step_seconds(w, 0.8)
    cargo = w.bodies[1]
    th = math.radians(24.0)
    a_exp = 9.81 * (0.60 * math.cos(th) - math.sin(th))
    v_along = cargo.vx * math.cos(th) + cargo.vy * math.sin(th)
    a_sim = v_along / w.time
    check(
        "8. Inclined Conveyor Uphill Accel",
        abs(a_sim - a_exp) < 0.06,
        f"a={a_sim:.4f} m/s² (exp {a_exp:.4f} m/s²)",
    )

    # 9. Rolling Race: a_block : a_cyl : a_hoop = 1 : 2/3 : 1/2, static rolling Q = 0
    w = PhysicsWorld()
    build_template("rolling_race", w)
    e0 = w.compute_energies()["total"]
    step_seconds(w, 1.2)
    b_blk, b_cyl, b_hoop = w.bodies[1], w.bodies[3], w.bodies[5]
    th = math.radians(18.0)
    a_base = 9.81 * math.sin(th)
    v_blk = math.hypot(b_blk.vx, b_blk.vy) / w.time
    v_cyl = math.hypot(b_cyl.vx, b_cyl.vy) / w.time
    v_hoop = math.hypot(b_hoop.vx, b_hoop.vy) / w.time
    e1 = w.compute_energies()["total"]
    check(
        "9. Rolling Race (1 : 2/3 : 1/2 & Q=0)",
        abs(v_blk - a_base) < 0.05
        and abs(v_cyl - a_base * (2.0 / 3.0)) < 0.05
        and abs(v_hoop - a_base * 0.5) < 0.05
        and w.thermal_loss < 0.05
        and abs(e1 - e0) < 0.05,
        f"ratios=({v_blk/a_base:.3f}, {v_cyl/a_base:.3f}, {v_hoop/a_base:.3f}), Q={w.thermal_loss:.4f} J",
    )

    # 10. Hemisphere Detachment: cosθ = 2/3 * cos(θ0)
    w = PhysicsWorld()
    build_template("dome_detach", w)
    p = w.bodies[2]
    r_eff = 3.2 + 0.1 + 0.15
    cos_detach = None
    for _ in range(1800):
        w.step(1.0 / 600.0)
        if w.time > 0.3 and p.contact_normal_mag < 1e-4:
            cos_detach = p.y / r_eff
            break
    check(
        "10. Hemisphere Detachment cosθ = 2/3",
        cos_detach is not None and abs(cos_detach - 2.0 / 3.0) < 0.015,
        f"cosθ={cos_detach:.4f} (exp 0.6667)" if cos_detach is not None else "no detachment",
    )

    # 11. Vertical Loop Coaster: completes apex & conserves energy
    w = PhysicsWorld()
    build_template("loop_coaster", w)
    car = w.bodies[2]
    e0 = w.compute_energies()["total"]
    max_y = 0.0
    for _ in range(180):
        w.step(1.0 / 60.0)
        if car.y > max_y:
            max_y = car.y
    e1 = w.compute_energies()["total"]
    check(
        "11. Vertical Loop Coaster Apex & ΔE",
        max_y > 3.85 and abs(e1 - e0) < 0.35,
        f"max_y={max_y:.3f} m (>3.85), ΔE={abs(e1 - e0):.4f} J",
    )

    # 12. Ballistic Pendulum: inelastic capture m*v0 = (m+M)*V
    w = PhysicsWorld()
    build_template("ballistic_pendulum", w)
    block, bullet = w.bodies[0], w.bodies[1]
    v_after_exp = (0.5 * 26.0) / (0.5 + 4.5)
    v_cap = None
    max_rise = 0.0
    y0_blk = block.y
    for _ in range(120):
        w.step(1.0 / 60.0)
        if v_cap is None and len(w.constraints) >= 3:
            v_cap = block.vx
        if block.y - y0_blk > max_rise:
            max_rise = block.y - y0_blk
    h_exp = v_after_exp**2 / (2.0 * 9.81)
    check(
        "12. Ballistic Pendulum Capture & Rise",
        v_cap is not None and abs(v_cap - v_after_exp) < 0.15 and abs(max_rise - h_exp) < 0.08,
        f"V={v_cap:.3f} (exp {v_after_exp:.3f}), Δh={max_rise:.3f} m (exp {h_exp:.3f} m)" if v_cap else "no capture",
    )

    # 13. Center of Percussion: left witness stays at v=0, right witness kicks left!
    w = PhysicsWorld()
    build_template("center_of_percussion", w)
    step_seconds(w, 0.55)
    wit_left = w.bodies[1]
    wit_right = w.bodies[4]
    check(
        "13. Center of Percussion (2L/3 Zero Recoil)",
        abs(wit_left.vx) < 0.03 and wit_right.vx < -0.4,
        f"v_left={wit_left.vx:.4f} m/s (~0), v_right={wit_right.vx:.3f} m/s (< -0.4)",
    )

    # 14. Rocket Propulsion: exact momentum P = 0 & CoM stationary
    w = PhysicsWorld()
    build_template("rocket_propulsion", w)
    cm0 = w.compute_center_of_mass()
    step_seconds(w, 2.0)
    mom = w.compute_momentum()
    cm1 = w.compute_center_of_mass()
    rocket = w.bodies[0]
    check(
        "14. Tsiolkovsky Rocket (P=0, CoM fixed)",
        rocket.vx > 9.0 and abs(mom["px"]) < 1e-4 and abs(cm1["x"] - cm0["x"]) < 1e-4,
        f"v_rocket={rocket.vx:.2f} m/s, Px={mom['px']:.2e}, Δx_cm={abs(cm1['x']-cm0['x']):.2e}",
    )

    # 15. Kepler Orbit: Energy & Angular Momentum Lz conservation
    w = PhysicsWorld()
    build_template("kepler_orbit", w)
    e0 = w.compute_energies()["total"]
    lz0 = w.compute_momentum()["lz"]
    step_seconds(w, 3.0)
    e1 = w.compute_energies()["total"]
    lz1 = w.compute_momentum()["lz"]
    check(
        "15. Kepler Central Gravity (ΔE & ΔLz)",
        abs(e1 - e0) < 1e-2 and abs(lz1 - lz0) < 1e-4,
        f"ΔE={abs(e1 - e0):.2e} J, ΔLz={abs(lz1 - lz0):.2e}",
    )

    # 16. Figure-8 Three-Body Choreography: symplectic energy & P conservation
    w = PhysicsWorld()
    build_template("three_body_fig8", w)
    e0 = w.compute_energies()["total"]
    step_seconds(w, 2.5)
    e1 = w.compute_energies()["total"]
    p1 = w.compute_momentum()["pMag"]
    check(
        "16. Figure-8 3-Body Symplectic Energy",
        abs(e1 - e0) < 1e-2 and p1 < 1e-4,
        f"ΔE={abs(e1 - e0):.2e} J, |P|={p1:.2e}",
    )

    # 17. Coriolis Deflection in Rotating Frame (Ω > 0 => rightward deflection for +y launch)
    w = PhysicsWorld()
    build_template("coriolis_frame", w)
    part_a = w.bodies[1]
    step_seconds(w, 0.5)
    # Exact analytic Coriolis deflection for free particle launched radially: x(t) > 0 for Ω > 0, vy0 > 0
    check(
        "17. Rotating Frame Coriolis Deflection",
        part_a.x > 0.45 and part_a.y > 0.5,
        f"pos=({part_a.x:.3f}, {part_a.y:.3f}) m",
    )

    # 18. Velocity Selector & Mass Spectrometer: straight line at v=E/B, R = mv/(qB)
    w = PhysicsWorld()
    build_template("velocity_selector", w)
    ion1, ion2 = w.bodies[2], w.bodies[3]
    beam_y = 4.5
    step_seconds(w, 0.9)  # ions pass straight through selector at y = 4.5
    y_sel_err = max(abs(ion1.y - beam_y), abs(ion2.y - beam_y))
    # Continue until ion1 completes semicircle back to x = -0.55 plate (y = 4.5 - 2*R1 = 1.30)
    step_seconds(w, 2.5)
    r1_exp = 0.8 * 5.0 / (1.0 * 2.5)  # 1.60 m -> y_hit = 4.5 - 3.2 = 1.30 m
    y1_exp = beam_y - 2.0 * r1_exp
    check(
        "18. Velocity Selector & Mass Spectrometer",
        y_sel_err < 0.02 and abs(ion1.y - y1_exp) < 0.12,
        f"selector |Δy|={y_sel_err:.4f} m, ion1 land y={ion1.y:.3f} m (exp {y1_exp:.3f} m)",
    )

    # 19. Single Conducting Rod: v_terminal = F*R / (B^2 * L^2) = 2.00 m/s
    w = PhysicsWorld()
    build_template("em_rail_single", w)
    rod = w.bodies[2]
    step_seconds(w, 3.0)
    v_exp = 12.0 * 1.5 / (1.5**2 * 2.0**2)
    check(
        "19. Single EM Rod Terminal v_m = FR/B²L²",
        abs(rod.vx - v_exp) < 0.015,
        f"vx={rod.vx:.4f} m/s (exp {v_exp:.4f} m/s)",
    )

    # 20. Double Conducting Rods: momentum conservation & Joule heat Ek + Q_J = E0
    w = PhysicsWorld()
    build_template("em_rail_double", w)
    rod1, rod2 = w.bodies[2], w.bodies[3]
    e0 = w.compute_energies()["total"]
    p0 = w.compute_momentum()["px"]
    step_seconds(w, 2.0)
    e1 = w.compute_energies()["total"]
    p1 = w.compute_momentum()["px"]
    v_exp = 2.0 * 6.0 / (2.0 + 4.0)
    q_exp = 0.5 * (2.0 * 4.0 / 6.0) * 36.0
    check(
        "20. Double EM Rods Momentum & Joule Heat",
        abs(rod1.vx - v_exp) < 0.02
        and abs(rod2.vx - v_exp) < 0.02
        and abs(p1 - p0) < 1e-4
        and abs(w.thermal_loss - q_exp) < 0.15
        and abs(e1 - e0) < 0.05,
        f"v=({rod1.vx:.3f},{rod2.vx:.3f}), Q_J={w.thermal_loss:.2f} J (exp {q_exp:.2f} J), ΔE={abs(e1-e0):.4f} J",
    )

    # 21. Capacitor Railgun: vf = B*L*C*U0/(m + B²*L²*C), Ek + E_cap + Q_J = E0
    w = PhysicsWorld()
    build_template("capacitor_railgun", w)
    arm = w.bodies[2]
    e0 = w.compute_energies()["total"]
    step_seconds(w, 1.5)
    e1 = w.compute_energies()["total"]
    B, L, C, U0, m = 2.0, 1.6, 0.4, 15.0, 1.0
    vf_exp = (B * L * C * U0) / (m + B * B * L * L * C)
    check(
        "21. Capacitor Railgun vf & Energy Balance",
        abs(arm.vx - vf_exp) < 0.02 and abs(e1 - e0) < 0.05,
        f"vf={arm.vx:.4f} (exp {vf_exp:.4f}), E_tot={e1:.3f} (E0={e0:.3f} J)",
    )

    # 22. Archimedes Buoyancy & Metacentric Righting Torque
    w = PhysicsWorld()
    build_template("buoyancy_osc", w)
    barge = w.bodies[2]
    e0 = w.compute_energies()["total"]
    ang0 = barge.angle
    step_seconds(w, 0.6)
    e1 = w.compute_energies()["total"]
    check(
        "22. Archimedes Buoyancy & Metacentric",
        barge.angle < ang0 and abs(e1 - e0) < 0.1,
        f"angle {ang0:.3f} -> {barge.angle:.3f} rad, ΔE={abs(e1 - e0):.4f} J",
    )

    # 23. Lennard-Jones 12-6 Crystal Energy Conservation
    w = PhysicsWorld()
    build_template("lennard_jones_crystal", w)
    e0 = w.compute_energies()["total"]
    step_seconds(w, 1.5)
    e1 = w.compute_energies()["total"]
    check(
        "23. Lennard-Jones 12-6 Crystal ΔE",
        abs(e1 - e0) < 0.15,
        f"E0={e0:.3f} J, E1={e1:.3f} J, ΔE={abs(e1 - e0):.4f} J",
    )

    # 24. Geometrical Optics: Prism Cauchy Dispersion Separation & TIR Waveguide
    w = PhysicsWorld()
    build_template("prism_dispersion", w)
    segs = trace_world_rays(w)
    # Find hitting y-coordinates on the absorber screen (x ≈ 5.75) for red (680nm) vs violet (410nm)
    red_y = [s["y2"] for s in segs if s["wavelength_nm"] == 680 and s["x2"] > 4.5]
    vio_y = [s["y2"] for s in segs if s["wavelength_nm"] == 410 and s["x2"] > 4.5]
    w2 = PhysicsWorld()
    build_template("total_internal_reflection", w2)
    tir_segs = trace_world_rays(w2)
    fiber_bounces = sum(1 for s in tir_segs if s["wavelength_nm"] == 650)
    check(
        "24. Optics: Cauchy Prism & Fiber TIR",
        bool(red_y) and bool(vio_y) and (red_y[0] - vio_y[0] > 0.35) and fiber_bounces >= 5,
        f"y_red={red_y[0]:.3f} m > y_vio={vio_y[0]:.3f} m (Δy={red_y[0]-vio_y[0]:.3f} m), TIR segs={fiber_bounces}",
    )

    return passed, failed, errors


def run_48_model_and_i18n_tests() -> tuple[int, int, list[str]]:
    print("\n--- Testing All 48 Canonical Models (Stability, Round-Trip JSON, Frame Perf, EN i18n) ---")
    all_keys = [k for _, keys in TEMPLATE_CATEGORIES for k in keys]
    assert len(all_keys) == 48, f"Expected 48 templates, found {len(all_keys)}"
    assert set(all_keys) == set(TEMPLATES.keys()), "Category list and TEMPLATES dict mismatch!"

    i18n = SettingsAndI18n(settings_path=ROOT / "tests" / "_tmp_verify_settings.json")
    i18n.settings["lang"] = "en-US"

    passed = 0
    failed = 0
    errors: list[str] = []
    timings: list[tuple[float, str]] = []

    for key in all_keys:
        w = PhysicsWorld()
        try:
            build_template(key, w)

            # English translation audit
            i18n.translate_world_entities(w)
            leftover_cjk: list[str] = []
            for b in w.bodies:
                if CJK_RE.search(b.name):
                    leftover_cjk.append(f"body:{b.name}")
                for f in b.forces:
                    if CJK_RE.search(f.name):
                        leftover_cjk.append(f"force:{f.name}")
            for fz in w.fields:
                if CJK_RE.search(fz.name):
                    leftover_cjk.append(f"field:{fz.name}")
            for rs in w.ray_sources:
                if CJK_RE.search(rs.name):
                    leftover_cjk.append(f"ray:{rs.name}")
            for c in w.constraints:
                if CJK_RE.search(c.name):
                    leftover_cjk.append(f"constraint:{c.name}")

            # JSON round-trip test
            raw = json.dumps(w.serialize_scene())
            w.load_scene_data(json.loads(raw))

            # Step 20 frames and time per frame
            t0 = time.perf_counter()
            for _ in range(20):
                w.step(1.0 / 60.0)
            if w.ray_sources:
                trace_world_rays(w)
            ms_per_frame = ((time.perf_counter() - t0) / 20.0) * 1000.0
            timings.append((ms_per_frame, key))

            # Check finiteness
            bad_val = False
            for b in w.bodies:
                if not all(math.isfinite(v) for v in (b.x, b.y, b.vx, b.vy, b.angle, b.omega)):
                    bad_val = True
                    break
            e_tot = w.compute_energies()["total"]
            if not math.isfinite(e_tot):
                bad_val = True

            if bad_val or leftover_cjk:
                failed += 1
                msg = f"  [FAIL] {key:<28} | bad_val={bad_val}, leftover_cjk={leftover_cjk[:3]}"
                print(msg)
                errors.append(msg)
            else:
                passed += 1
        except Exception as exc:
            failed += 1
            msg = f"  [FAIL] {key:<28} | exception: {exc!r}"
            print(msg)
            errors.append(msg)

    # Cleanup temp settings file if created
    tmp_p = ROOT / "tests" / "_tmp_verify_settings.json"
    if tmp_p.exists():
        tmp_p.unlink()

    timings.sort(reverse=True)
    print(f"  48-Model Suite: {passed}/48 passed, {failed} failed.")
    print("  Top 8 heaviest models (ms per 1/60s physics frame at 60 substeps):")
    for ms, k in timings[:8]:
        print(f"    - {k:<28}: {ms:6.2f} ms/frame")
    return passed, failed, errors


def main() -> int:
    print("=== Physics Origin Native Engine Verification ===")
    print("\n--- 24 Analytical Classical Physics Textbook Proofs ---")
    p1, f1, e1 = run_formula_tests()
    p2, f2, e2 = run_48_model_and_i18n_tests()

    print("\n=== SUMMARY ===")
    print(f"Formula Proofs : {p1}/24 passed")
    print(f"48 Models+i18n : {p2}/48 passed")
    if f1 or f2:
        print("FAILURES DETECTED:")
        for e in e1 + e2:
            print(e)
        return 1
    print("ALL CHECKS PASSED 100%!")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
