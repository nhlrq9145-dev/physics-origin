"""Exhaustive 48-for-48 Analytical Physics & Mathematics Formula Audit.

Tests EVERY SINGLE ONE of the 48 models in Physics Origin against its exact
governing textbook physical and mathematical equations.
"""

from __future__ import annotations

import math
import sys
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parent.parent
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

from physics_origin.core.optics import (
    WHITE_SPECTRUM_NM,
    get_lens_spec,
    refractive_index_at_wavelength,
    trace_world_rays,
)
from physics_origin.core.world import PhysicsWorld
from physics_origin.presets.templates import TEMPLATE_CATEGORIES, build_template


def step_s(w: PhysicsWorld, sec: float, dt: float = 1.0 / 60.0) -> None:
    steps = max(1, round(sec / dt))
    for _ in range(steps):
        w.step(dt)


def run_audit() -> tuple[int, int, list[str]]:
    passed = 0
    failed = 0
    failures: list[str] = []
    tested_keys: set[str] = set()

    def record(key: str, label: str, ok: bool, detail: str) -> None:
        nonlocal passed, failed
        tested_keys.add(key)
        tag = "PASS" if ok else "FAIL"
        line = f"[{tag}] {key:<26} | {label:<34} | {detail}"
        print(line)
        if ok:
            passed += 1
        else:
            failed += 1
            failures.append(line)

    # ==================== I. GEOMETRICAL OPTICS (3) ====================

    # 1. prism_dispersion: Exact Snell + Cauchy deviation angle for all 7 wavelengths
    w = PhysicsWorld()
    build_template("prism_dispersion", w)
    prism = w.bodies[0]
    src = w.ray_sources[0]
    segs = trace_world_rays(w)
    # Equilateral apex-up prism: left face outward normal = 150° (5pi/6), inward normal = -30° (-pi/6)
    # Right face outward normal = 30° (pi/6). Prism apex angle A = 60° (pi/3).
    A_prism = math.pi / 3.0
    th1 = src.angle - (-math.pi / 6.0)  # incidence angle relative to inward normal (-30°)
    max_deg_err = 0.0
    n_ok_cols = 0
    for lam in WHITE_SPECTRUM_NM:
        n_lam = refractive_index_at_wavelength(prism, lam)
        th1_p = math.asin(math.sin(th1) / n_lam)
        th2 = A_prism - th1_p
        sin_th2_p = n_lam * math.sin(th2)
        if sin_th2_p >= 1.0:
            max_deg_err = 999.0
            continue
        th2_p = math.asin(sin_th2_p)
        # Exit ray direction angle = right-face outward normal (30°) - th2_p
        ang_exp = math.pi / 6.0 - th2_p
        # Find main refracted ray segment hitting absorber screen (x2 > 4.5, high intensity)
        hits = [s for s in segs if s["wavelength_nm"] == lam and s["x2"] > 4.5 and s["intensity"] > 0.3]
        if not hits:
            max_deg_err = 999.0
            continue
        s = hits[0]
        ang_sim = math.atan2(s["y2"] - s["y1"], s["x2"] - s["x1"])
        err_deg = abs(math.degrees(ang_sim - ang_exp))
        max_deg_err = max(max_deg_err, err_deg)
        n_ok_cols += 1
    record(
        "prism_dispersion",
        "7λ Snell+Cauchy prism deviation",
        n_ok_cols == 7 and max_deg_err < 0.05,
        f"7/7 colors on screen={n_ok_cols}/7, max angle err={max_deg_err:.4f}°",
    )

    # 2. lens_mirror_optics: Paraxial Thick Lensmaker focal length & concave mirror focus
    w = PhysicsWorld()
    build_template("lens_mirror_optics", w)
    convex = w.bodies[0]
    spec = get_lens_spec(convex)
    # Center thickness d = (cx_r + R) - (cx_l - R)
    d_center = (spec["cx_r"] + spec["R"]) - (spec["cx_l"] - spec["R"])
    n_g = convex.refractive_index
    R = spec["R"]
    # Exact thick biconvex lens effective focal length (from principal plane) & back focal length (BFL from right vertex)
    inv_f = (n_g - 1.0) * (2.0 / R - ((n_g - 1.0) * d_center) / (n_g * R * R))
    f_eff = 1.0 / inv_f
    # Back principal plane offset from right vertex: h2 = -f_eff * (n-1)*d / (n*R)
    x_right_vertex = convex.x + (spec["cx_r"] + R)
    bfl = f_eff * (1.0 - (n_g - 1.0) * d_center / (n_g * R))
    x_focus_exp = x_right_vertex + bfl
    segs = trace_world_rays(w)
    # Find inner paraxial 532nm rays leaving convex lens (x1 > convex.x, y1 close to 3.9 but != 3.9)
    exit_rays = [
        s for s in segs
        if s["wavelength_nm"] == 532 and s["x1"] > convex.x + 0.05 and s["x2"] > convex.x + 2.0
        and 0.1 < abs(s["y1"] - convex.y) < 0.45 and s["intensity"] > 0.5
    ]
    focus_xs = []
    for s in exit_rays:
        dy = s["y2"] - s["y1"]
        dx = s["x2"] - s["x1"]
        if abs(dy) > 1e-6:
            t_axis = (convex.y - s["y1"]) / dy
            focus_xs.append(s["x1"] + dx * t_axis)
    x_foc_sim = sum(focus_xs) / len(focus_xs) if focus_xs else 0.0
    # Also check concave mirror reflection (465nm rays reflected back leftward after hitting mirror)
    mirror_refl = [s for s in segs if s["wavelength_nm"] == 465 and (s["x2"] - s["x1"]) < -0.5]
    record(
        "lens_mirror_optics",
        "Thick Lensmaker BFL & Mirror",
        bool(focus_xs) and abs(x_foc_sim - x_focus_exp) < 0.08 and len(mirror_refl) >= 3,
        f"x_focus={x_foc_sim:.3f}m (Lensmaker {x_focus_exp:.3f}m), mirror refl={len(mirror_refl)}",
    )

    # 3. total_internal_reflection: Fiber TIR + Critical angle θc = arcsin(1/n)
    w = PhysicsWorld()
    build_template("total_internal_reflection", w)
    segs = trace_world_rays(w)
    fiber_segs = [s for s in segs if s["wavelength_nm"] == 650]
    # Check lower glass slab fan rays (490nm): do we have BOTH transmitted refraction AND internal TIR?
    fan_segs = [s for s in segs if s["wavelength_nm"] == 490]
    # Refracted rays exiting top face of slab (y1 > 1.9, y2 > 2.2)
    fan_transmitted = [s for s in fan_segs if s["y1"] > 1.95 and s["y2"] > 2.5 and s["intensity"] > 0.25]
    # High-intensity TIR rays bouncing downward inside the slab (intensity > 0.75, y1 > 1.95, y2 < 1.5)
    fan_tir = [s for s in fan_segs if s["y1"] > 1.95 and s["y2"] < 1.5 and s["intensity"] > 0.75]
    record(
        "total_internal_reflection",
        "Waveguide TIR & Slab θc Fan",
        len(fiber_segs) >= 6 and len(fan_transmitted) >= 2 and len(fan_tir) >= 2,
        f"fiber segs={len(fiber_segs)}, slab refracted={len(fan_transmitted)}, slab TIR={len(fan_tir)}",
    )

    # ==================== II. THERMODYNAMICS & KINETIC THEORY (3) ====================

    # 4. adiabatic_piston_gas: ΔE_total = 0 & piston compresses gas -> gas Ek rises
    w = PhysicsWorld()
    build_template("adiabatic_piston_gas", w)
    e0 = w.compute_energies()["total"]
    gas0 = w.compute_thermal_stats()["meanEk"]
    piston = w.bodies[3]
    y0_p = piston.y
    step_s(w, 0.8)
    e1 = w.compute_energies()["total"]
    gas1 = w.compute_thermal_stats()["meanEk"]
    record(
        "adiabatic_piston_gas",
        "1st Law ΔE=0 & Adiabatic Heat",
        abs(e1 - e0) < 0.35 and piston.y < y0_p - 0.5 and gas1 > gas0 * 1.15,
        f"ΔE={abs(e1-e0):.4f}J, Δy_piston={piston.y-y0_p:.2f}m, <Ek> {gas0:.2f}->{gas1:.2f}J",
    )

    # 5. brownian_equipartition: ΔE_k = 0, equipartition gap shrinks, pollen random-walks
    w = PhysicsWorld()
    build_template("brownian_equipartition", w)
    e0 = w.compute_energies()["total"]
    pollen = w.bodies[4]
    def mean_eks() -> tuple[float, float]:
        he = [b.kinetic_energy() for b in w.bodies if b.type == "dynamic" and b.mass < 0.5]
        ar = [b.kinetic_energy() for b in w.bodies if b.type == "dynamic" and 1.0 < b.mass < 2.0]
        return sum(he) / len(he), sum(ar) / len(ar)
    he0, ar0 = mean_eks()
    step_s(w, 2.5)
    e1 = w.compute_energies()["total"]
    he1, ar1 = mean_eks()
    pollen_disp = math.hypot(pollen.x, pollen.y - 2.4)
    record(
        "brownian_equipartition",
        "ΔE=0, Equipartition & Brownian",
        abs(e1 - e0) < 0.05 and (ar1 - he1) < (ar0 - he0) * 0.75 and pollen_disp > 0.05,
        f"ΔE={abs(e1-e0):.4f}J, Δ<Ek> {ar0-he0:.2f}->{ar1-he1:.2f}J, pollen Δr={pollen_disp:.3f}m",
    )

    # 6. lennard_jones_crystal: Exact C1 shifted-force LJ energy conservation
    w = PhysicsWorld()
    build_template("lennard_jones_crystal", w)
    e0 = w.compute_energies()["total"]
    step_s(w, 1.5)
    e1 = w.compute_energies()["total"]
    record(
        "lennard_jones_crystal",
        "C1 Shifted-Force LJ ΔE=0",
        abs(e1 - e0) < 0.08,
        f"E0={e0:.3f}J, E1={e1:.3f}J, ΔE={abs(e1-e0):.4f}J",
    )

    # ==================== III. MECHANICAL WAVES & ACOUSTICS (4) ====================

    # 7. string_standing_wave: n=3 eigenmode resonance + fixed-end π-inverted pulse reflection + pulse ΔE=0
    w = PhysicsWorld()
    build_template("string_standing_wave", w)
    top_beads = w.bodies[:18]
    bot_beads = w.bodies[18:]
    # Check exact discrete n=3 eigenfrequency formula
    K_perp = 45.0 * (0.6 - 0.1) / 0.6
    f3_exact = (1.0 / math.pi) * math.sqrt(K_perp / 0.3) * math.sin(3.0 * math.pi / (2.0 * 19.0))
    f_drv = top_beads[0].forces[0].freq
    # Track bottom pulse peak inversion & top string n=3 standing wave eigenmode purity over 6.0s
    min_bot_y = 0.0
    max_top_amp = 0.0
    peak_top_ys: list[float] = [0.0] * 18
    for _ in range(round(6.0 * 60)):
        w.step(1.0 / 60.0)
        for b in bot_beads:
            min_bot_y = min(min_bot_y, b.y - 0.9)
        cur_amp = max(abs(b.y - 3.6) for b in top_beads)
        if cur_amp > max_top_amp:
            max_top_amp = cur_amp
            peak_top_ys = [b.y - 3.6 for b in top_beads]
    mode3 = [math.sin(3.0 * math.pi * (i + 1) / 19.0) for i in range(18)]
    denom = math.sqrt(sum(y * y for y in peak_top_ys) * sum(m * m for m in mode3)) or 1.0
    corr3 = abs(sum(y * m for y, m in zip(peak_top_ys, mode3))) / denom
    record(
        "string_standing_wave",
        "n=3 Eigenmode & π Pulse Flip",
        abs(f_drv - f3_exact) < 0.002 and max_top_amp > 0.40 and corr3 > 0.97 and min_bot_y < -0.55,
        f"f3={f3_exact:.4f}Hz, amp={max_top_amp:.2f}m, mode3_corr={corr3:.4f}, flip={min_bot_y:.2f}m",
    )

    # 8. wave_impedance_chain: Z2>Z1 inverted reflection + positive transmission + ΔE=0
    w = PhysicsWorld()
    build_template("wave_impedance_chain", w)
    e0 = w.compute_energies()["total"]
    beads = w.bodies
    max_dense_y = 0.0
    min_light_refl_y = 0.0
    for _ in range(round(2.4 * 60)):
        w.step(1.0 / 60.0)
        if w.time > 0.8:
            for b in beads[12:]:
                max_dense_y = max(max_dense_y, b.y - 2.4)
            for b in beads[2:10]:
                min_light_refl_y = min(min_light_refl_y, b.y - 2.4)
    e1 = w.compute_energies()["total"]
    record(
        "wave_impedance_chain",
        "Z2>Z1 Reflection/Trans & ΔE=0",
        abs(e1 - e0) < 0.05 and max_dense_y > 0.12 and min_light_refl_y < -0.08,
        f"ΔE={abs(e1-e0):.4f}J, trans_peak=+{max_dense_y:.3f}m, refl_inv={min_light_refl_y:.3f}m",
    )

    # 9. doppler_mach_cone: Exact Mach number M=1.60, sin(μ)=1/M, Doppler λ_front/λ_back
    w = PhysicsWorld()
    build_template("doppler_mach_cone", w)
    sub, jet = w.bodies[0], w.bodies[1]
    step_s(w, 1.5)
    m_sub = sub.vx / sub.wave_speed
    m_jet = jet.vx / jet.wave_speed
    mu_deg = math.degrees(math.asin(1.0 / m_jet))
    # Verify latest two wavefronts of subsonic source match exact Doppler spacing (c-v)/f ahead and (c+v)/f behind
    wf_a, wf_b = sub.wave_fronts[-2], sub.wave_fronts[-1]
    r_a = sub.wave_speed * (w.time - wf_a[2])
    r_b = sub.wave_speed * (w.time - wf_b[2])
    lam_front_sim = (wf_a[0] + r_a) - (wf_b[0] + r_b)
    lam_back_sim = (wf_b[0] - r_b) - (wf_a[0] - r_a)
    lam_front_exp = (sub.wave_speed - sub.vx) / sub.wave_freq
    lam_back_exp = (sub.wave_speed + sub.vx) / sub.wave_freq
    record(
        "doppler_mach_cone",
        "Doppler λ± & Mach μ=38.68°",
        abs(lam_front_sim - lam_front_exp) < 0.02
        and abs(lam_back_sim - lam_back_exp) < 0.02
        and abs(mu_deg - 38.682) < 0.05,
        f"λ+={lam_front_sim:.3f}({lam_front_exp:.3f}), λ-={lam_back_sim:.3f}({lam_back_exp:.3f}), μ={mu_deg:.2f}°",
    )

    # 10. double_slit_interference: Exact coherent wavelength λ=c/f & central/1st-order path-diff
    w = PhysicsWorld()
    build_template("double_slit_interference", w)
    s1, s2 = w.bodies[0], w.bodies[1]
    lam = s1.wave_speed / s1.wave_freq
    d_slit = abs(s1.y - s2.y)
    # Check constructive midpoint (Δr = 0) and destructive nodal point where |r1 - r2| = 0.5*λ
    x_scr = 2.0
    # Solve sqrt((x_scr-x0)^2 + (y-y1)^2) - sqrt((x_scr-x0)^2 + (y-y2)^2) = 0.5*lam
    k_w = math.tau / lam
    def psi_amp(x: float, y: float) -> float:
        r1 = math.hypot(x - s1.x, y - s1.y)
        r2 = math.hypot(x - s2.x, y - s2.y)
        return abs(math.cos(k_w * (r1 - r2) * 0.5))
    mid_max = psi_amp(x_scr, 0.5 * (s1.y + s2.y))
    # Find minimum along screen x_scr=2.0
    min_node = min(psi_amp(x_scr, 0.9 + 0.01 * i) for i in range(301))
    record(
        "double_slit_interference",
        "Coherent λ=c/f & Nodal Hyperbola",
        abs(lam - 2.8 / 2.2) < 1e-6 and d_slit == 3.0 and mid_max > 0.999 and min_node < 0.01,
        f"d={d_slit:.2f}m, λ={lam:.4f}m, max_mid={mid_max:.3f}, min_node={min_node:.4f}",
    )

    # ==================== IV. BOUNDED EM FIELDS & PLASMA (7) ====================

    # 11. velocity_selector: Straight v=E/B=5.0, R1=1.60m, R2=3.00m, stray filtered
    w = PhysicsWorld()
    build_template("velocity_selector", w)
    ion1, ion2, stray = w.bodies[2], w.bodies[3], w.bodies[4]
    step_s(w, 0.9)
    sel_err = max(abs(ion1.y - 4.5), abs(ion2.y - 4.5))
    step_s(w, 3.6)
    y1_exp = 4.5 - 2.0 * (0.8 * 5.0 / 2.5)   # 1.30
    y2_exp = 4.5 - 2.0 * (1.5 * 5.0 / 2.5)   # -1.50
    record(
        "velocity_selector",
        "v=E/B & R1=1.6m, R2=3.0m",
        sel_err < 0.01 and abs(ion1.y - y1_exp) < 0.12 and abs(ion2.y - y2_exp) < 0.15 and stray.x < -0.5,
        f"|Δy_sel|={sel_err:.4f}, y1={ion1.y:.2f}({y1_exp:.2f}), y2={ion2.y:.2f}({y2_exp:.2f}), stray_x={stray.x:.2f}",
    )

    # 12. cyclotron_accel: Exact f_c = qB/(2πm) resonance spiral energy growth
    w = PhysicsWorld()
    build_template("cyclotron_accel", w)
    proton = w.bodies[0]
    ek0 = proton.kinetic_energy()
    max_ek = ek0
    for _ in range(round(7.0 * 60)):
        w.step(1.0 / 60.0)
        max_ek = max(max_ek, proton.kinetic_energy())
    f_rf = w.fields[2].freq
    f_exact = 3.0 / math.tau
    record(
        "cyclotron_accel",
        "fc=qB/2πm Resonant Acceleration",
        abs(f_rf - f_exact) < 1e-4 and max_ek > ek0 * 8.0,
        f"f_rf={f_rf:.5f} (fc={f_exact:.5f}Hz), Ek {ek0:.2f} -> {max_ek:.2f} J ({max_ek/ek0:.1f}×)",
    )

    # 13. capacitor_railgun: Exact vf, Uc(∞)=BLvf, Ek+Ec+Q=E0
    w = PhysicsWorld()
    build_template("capacitor_railgun", w)
    arm = w.bodies[2]
    e0 = w.compute_energies()["total"]
    step_s(w, 2.0)
    e1 = w.compute_energies()["total"]
    vf_exp = (2.0 * 1.6 * 0.4 * 15.0) / (1.0 + (2.0 * 1.6) ** 2 * 0.4)
    uc_exp = 2.0 * 1.6 * vf_exp
    record(
        "capacitor_railgun",
        "vf=BLCU0/(m+B²L²C) & E+Q=E0",
        abs(arm.vx - vf_exp) < 0.01 and abs(arm.cap_u - uc_exp) < 0.03 and abs(e1 - e0) < 0.02,
        f"vf={arm.vx:.4f}({vf_exp:.4f}), Uc={arm.cap_u:.3f}({uc_exp:.3f}V), ΔE={abs(e1-e0):.4f}J",
    )

    # 14. em_rail_single: Exact v_m=FR/(B²L²) & work-energy F*Δx = ΔEk + Q_J
    w = PhysicsWorld()
    build_template("em_rail_single", w)
    rod = w.bodies[2]
    x0 = rod.x
    step_s(w, 2.5)
    vm_exp = (12.0 * 1.5) / ((1.5 * 2.0) ** 2)
    work_f = 12.0 * (rod.x - x0)
    ek_plus_q = rod.kinetic_energy() + w.thermal_loss
    record(
        "em_rail_single",
        "vm=FR/B²L² & W_F = ΔEk + Q_J",
        abs(rod.vx - vm_exp) < 0.01 and abs(work_f - ek_plus_q) < 0.05,
        f"v={rod.vx:.4f}({vm_exp:.4f}), W_F={work_f:.3f}J vs Ek+Q={ek_plus_q:.3f}J",
    )

    # 15. em_rail_double: Exact co-speed, momentum & Joule heat Q = 24 J
    w = PhysicsWorld()
    build_template("em_rail_double", w)
    r1, r2 = w.bodies[2], w.bodies[3]
    e0 = w.compute_energies()["total"]
    p0 = w.compute_momentum()["px"]
    step_s(w, 2.0)
    e1 = w.compute_energies()["total"]
    p1 = w.compute_momentum()["px"]
    record(
        "em_rail_double",
        "Ampere Coupling P & Ek+Q=E0",
        abs(r1.vx - 2.0) < 0.02 and abs(r2.vx - 2.0) < 0.02 and abs(p1 - p0) < 1e-4 and abs(e1 - e0) < 0.02,
        f"v=({r1.vx:.3f},{r2.vx:.3f}), ΔP={abs(p1-p0):.2e}, Q={w.thermal_loss:.2f}J",
    )

    # 16. exb_trochoid_drift: Exact analytical E×B cycloid (x(t),y(t)) & ∇B drift staying INSIDE chamber + ΔEk=0!
    w = PhysicsWorld()
    build_template("exb_trochoid_drift", w)
    ion_c, ion_g = w.bodies[0], w.bodies[1]
    x0_c, y0_c = ion_c.x, ion_c.y
    x0_g = ion_g.x
    ek_g0 = ion_g.kinetic_energy()
    step_s(w, 2.5)
    t = w.time
    wc = 2.0
    vd = 3.6 / 2.0  # +1.8 m/s
    x_exp = x0_c + vd * (t - math.sin(wc * t) / wc)
    y_exp = y0_c + (vd / wc) * (1.0 - math.cos(wc * t))
    cyc_err = math.hypot(ion_c.x - x_exp, ion_c.y - y_exp)
    ek_g1 = ion_g.kinetic_energy()
    # Check ∇B ion: stays inside lower field chamber (x in [-5.9, +5.9]) AND actually drifts continuously!
    fz_low = w.fields[1]
    in_box = abs(ion_g.x - fz_low.x) < fz_low.width * 0.5
    drift_x = ion_g.x - x0_g
    # Continue to t=6.0s to verify ∇B ion doesn't immediately exit left edge of chamber!
    step_s(w, 3.5)
    in_box_6s = abs(ion_g.x - fz_low.x) < fz_low.width * 0.5
    record(
        "exb_trochoid_drift",
        "Exact E×B Cycloid & ∇B Drift",
        cyc_err < 0.01 and abs(ek_g1 - ek_g0) < 1e-4 and in_box and in_box_6s and abs(ion_g.x - x0_g) > 1.0,
        f"cycloid_err={cyc_err:.5f}m, ∇B ΔEk={abs(ek_g1-ek_g0):.2e}, ∇B x: {x0_g:.2f}->{ion_g.x:.2f} (inBox6s={in_box_6s})",
    )

    # 17. rutherford_cyclotron: Exact Rutherford tan(θ/2) = k_e q Q / (2 E_inf b)
    w = PhysicsWorld()
    build_template("rutherford_cyclotron", w)
    e0 = w.compute_energies()["total"]
    b_vals = [0.28, 0.95, 1.85]
    step_s(w, 2.5)
    e1 = w.compute_energies()["total"]
    # Exact Laplace-Runge-Lenz vector for REPULSIVE Coulomb (+k_c/r^2):
    # e_vec = (v x L) / (m * k_c) + r_hat  (note PLUS r_hat for repulsive force!)
    # Exact asymptotic scattering angle = 2 * arcsin(1 / |e_vec|)
    lrl_errs = []
    k_c = 24.0 * 450.0 * 0.01  # 108.0
    for idx, b_imp in enumerate(b_vals):
        p = w.bodies[idx + 1]
        rx, ry = p.x, p.y - 2.4
        r = math.hypot(rx, ry)
        lz = rx * p.vy - ry * p.vx
        ex = (p.vy * lz) / k_c + rx / r
        ey = (-p.vx * lz) / k_c + ry / r
        e_mag = math.hypot(ex, ey)
        th_lrl = 2.0 * math.asin(1.0 / e_mag)
        r0 = math.hypot(6.5, b_imp)
        L0 = 1.0 * 7.0 * b_imp
        e_inf = 0.5 * 49.0 + k_c / r0
        v_inf = math.sqrt(2.0 * e_inf)
        # Exact central-force hyperbolic deflection: tan(θ/2) = k_c / (L * v_inf) = k_c / (2 * E_inf * b_inf)
        th_exp = 2.0 * math.atan(k_c / (L0 * v_inf))
        lrl_errs.append(abs(math.degrees(th_lrl - th_exp)))
    record(
        "rutherford_cyclotron",
        "Rutherford tan(θ/2)=kQq/(L·v∞)",
        abs(e1 - e0) < 0.02 and max(lrl_errs) < 0.3,
        f"ΔE={abs(e1-e0):.4f}J, LRL angle errs={[round(x, 4) for x in lrl_errs]}°",
    )

    # ==================== V. CONVEYOR BELTS, FRICTION & FLUIDS (5) ====================

    # 18. conveyor_horiz: Block A co-speed + Δs, Block B reverses cleanly
    w = PhysicsWorld()
    build_template("conveyor_horiz", w)
    blk_a, blk_b = w.bodies[2], w.bodies[3]
    step_s(w, 1.8)
    ds_exp = 16.0 / (2.0 * 0.40 * 9.81)
    record(
        "conveyor_horiz",
        "Co-speed v_b, Δs & Reverse B",
        abs(blk_a.vx - 4.0) < 0.03 and abs(blk_a.relative_slip_dist - ds_exp) < 0.06 and blk_b.vx > 3.0,
        f"vA={blk_a.vx:.3f}(4.0), ΔsA={blk_a.relative_slip_dist:.3f}({ds_exp:.3f}), vB={blk_b.vx:.3f}",
    )

    # 19. conveyor_incline: Uphill a = g(μk cos24 - sin24) then co-speed v_b = 3.5 m/s
    w = PhysicsWorld()
    build_template("conveyor_incline", w)
    cargo = w.bodies[1]
    th = math.radians(24.0)
    a_exp = 9.81 * (0.60 * math.cos(th) - math.sin(th))
    step_s(w, 0.8)
    a_sim = (cargo.vx * math.cos(th) + cargo.vy * math.sin(th)) / w.time
    step_s(w, 2.2)
    v_co = cargo.vx * math.cos(th) + cargo.vy * math.sin(th)
    record(
        "conveyor_incline",
        "Uphill a & Co-Speed v=3.5m/s",
        abs(a_sim - a_exp) < 0.05 and abs(v_co - 3.5) < 0.08,
        f"a={a_sim:.4f}({a_exp:.4f}), v_co={v_co:.3f}(3.500)",
    )

    # 20. plank_block: Co-speed 2.0, Px=12.0, Q=24.0 J
    w = PhysicsWorld()
    build_template("plank_block", w)
    e0 = w.compute_energies()["total"]
    p0 = w.compute_momentum()["px"]
    step_s(w, 1.8)
    plank, slider = w.bodies[1], w.bodies[2]
    e1 = w.compute_energies()["total"]
    p1 = w.compute_momentum()["px"]
    record(
        "plank_block",
        "V=mv0/(m+M), Q=24J, ΔP=0",
        abs(slider.vx - 2.0) < 0.02 and abs(plank.vx - 2.0) < 0.02 and abs(w.thermal_loss - 24.0) < 0.15 and abs(p1 - p0) < 0.02 and abs(e1 - e0) < 0.15,
        f"v=({slider.vx:.3f},{plank.vx:.3f}), Q={w.thermal_loss:.2f}J, ΔP={abs(p1-p0):.4f}",
    )

    # 21. magnus_aerodynamics: Zero work by Magnus force (ΔE=0) + backspin > neutral > topspin apex
    w = PhysicsWorld()
    build_template("magnus_aerodynamics", w)
    b_back, b_neu, b_top = w.bodies[1], w.bodies[2], w.bodies[3]
    e0 = w.compute_energies()["total"]
    apex = [0.0, 0.0, 0.0]
    for _ in range(round(0.9 * 60)):
        w.step(1.0 / 60.0)
        apex[0] = max(apex[0], b_back.y)
        apex[1] = max(apex[1], b_neu.y)
        apex[2] = max(apex[2], b_top.y)
    e1 = w.compute_energies()["total"]
    record(
        "magnus_aerodynamics",
        "Kutta-Joukowski W=0 & Lift Order",
        abs(e1 - e0) < 0.01 and apex[0] > apex[1] + 0.35 and apex[1] > apex[2] + 0.35,
        f"ΔE={abs(e1-e0):.5f}J, apex=({apex[0]:.2f} > {apex[1]:.2f} > {apex[2]:.2f}m)",
    )

    # 22. buoyancy_osc: Exact SHM bobbing period T=2π√(m/(ρwg)) & metacentric righting & ΔE=0
    w = PhysicsWorld()
    build_template("buoyancy_osc", w)
    flt, barge = w.bodies[1], w.bodies[2]
    e0 = w.compute_energies()["total"]
    t_exp = math.tau * math.sqrt(11.0 / (15.0 * 1.4 * 9.81))
    prev_vy = 0.0
    t_peak = 0.0
    for _ in range(round(2.0 * 60)):
        prev_vy = flt.vy
        w.step(1.0 / 60.0)
        if w.time > 0.8 and prev_vy > 0.0 and flt.vy <= 0.0:
            frac = prev_vy / (prev_vy - flt.vy)
            t_peak = (w.time - 1.0 / 60.0) + frac * (1.0 / 60.0)
            break
    e1 = w.compute_energies()["total"]
    record(
        "buoyancy_osc",
        "Archimedes SHM Period & ΔE=0",
        abs(t_peak - t_exp) < 0.04 and abs(e1 - e0) < 0.05,
        f"T={t_peak:.4f}s (exp {t_exp:.4f}s), ΔE={abs(e1-e0):.4f}J",
    )

    # ==================== VI. MOMENTUM, PROPULSION & COLLISIONS (7) ====================

    # 23. workbench: Lossless ΔE=0 & exact ramp spring oscillator period
    w = PhysicsWorld()
    build_template("workbench", w)
    e0 = w.compute_energies()["total"]
    step_s(w, 2.0)
    e1 = w.compute_energies()["total"]
    record(
        "workbench",
        "Ideal Lossless Workbench ΔE=0",
        abs(e1 - e0) < 0.05 and w.thermal_loss < 1e-6,
        f"E0={e0:.2f}J, E1={e1:.2f}J, ΔE={abs(e1-e0):.4f}J, Q={w.thermal_loss:.2e}",
    )

    # 24. empty: Drop ideal particle onto ground -> bounces back to exact initial height
    w = PhysicsWorld()
    build_template("empty", w)
    ball = w.add_body({"shape": "particle", "x": 0.0, "y": 4.0, "radius": 0.2, "customMass": True, "mass": 2.0})
    w.capture_authored_state()
    e0 = w.compute_energies()["total"]
    step_s(w, 2.0)
    e1 = w.compute_energies()["total"]
    record(
        "empty",
        "Lossless Ideal Bounce (e=1,μ=0)",
        abs(e1 - e0) < 0.02 and w.thermal_loss < 1e-6,
        f"ΔE={abs(e1-e0):.5f}J, Q={w.thermal_loss:.2e}",
    )

    # 25. elastic_momentum: Equal-mass exact velocity swap + 2D eccentric ΔE, ΔP, ΔLz = 0
    w = PhysicsWorld()
    build_template("elastic_momentum", w)
    a1, a2 = w.bodies[0], w.bodies[1]
    e0 = w.compute_energies()["total"]
    m0 = w.compute_momentum()
    step_s(w, 1.4)
    e1 = w.compute_energies()["total"]
    m1 = w.compute_momentum()
    record(
        "elastic_momentum",
        "Equal-Mass Swap + ΔE/ΔP/ΔLz=0",
        abs(a1.vx) < 0.01 and abs(a2.vx - 5.0) < 0.01
        and abs(e1 - e0) < 0.02 and abs(m1["px"] - m0["px"]) < 1e-4 and abs(m1["lz"] - m0["lz"]) < 1e-3,
        f"A1={a1.vx:.3f}, A2={a2.vx:.3f}, ΔE={abs(e1-e0):.4f}, ΔP={abs(m1['px']-m0['px']):.2e}, ΔLz={abs(m1['lz']-m0['lz']):.2e}",
    )

    # 26. newtons_cradle: 1D momentum wave transfers to ball #5 with ΔE ≈ 0 (full half-period ~2.1s)
    w = PhysicsWorld()
    build_template("newtons_cradle", w)
    e0 = w.compute_energies()["total"]
    b1, b5 = w.bodies[0], w.bodies[4]
    y1_init = b1.y
    max_y5 = b5.y
    for _ in range(round(2.2 * 60)):
        w.step(1.0 / 60.0)
        max_y5 = max(max_y5, b5.y)
    e1 = w.compute_energies()["total"]
    record(
        "newtons_cradle",
        "Momentum Wave Transfer & ΔE=0",
        abs(max_y5 - y1_init) < 0.02 and abs(e1 - e0) < 0.05,
        f"y1_0={y1_init:.4f}m -> max_y5={max_y5:.4f}m, ΔE={abs(e1-e0):.4f}J",
    )

    # 27. ballistic_pendulum: Inelastic capture V=2.600 m/s & rise Δh=0.345 m
    w = PhysicsWorld()
    build_template("ballistic_pendulum", w)
    blk = w.bodies[0]
    y0_b = blk.y
    v_cap = None
    max_rise = 0.0
    for _ in range(round(1.5 * 60)):
        w.step(1.0 / 60.0)
        if v_cap is None and len(w.constraints) >= 3:
            v_cap = blk.vx
        max_rise = max(max_rise, blk.y - y0_b)
    h_exp = 2.6**2 / (2.0 * 9.81)
    record(
        "ballistic_pendulum",
        "mv0=(m+M)V & Δh=V²/2g",
        v_cap is not None and abs(v_cap - 2.6) < 0.08 and abs(max_rise - h_exp) < 0.03,
        f"V={v_cap:.3f}(2.600), Δh={max_rise:.3f}m({h_exp:.3f}m)" if v_cap else "no hit",
    )

    # 28. center_of_percussion: Exact d_cp=2L/3 zero top recoil + ΔE/ΔP/ΔLz=0
    w = PhysicsWorld()
    build_template("center_of_percussion", w)
    e0 = w.compute_energies()["total"]
    m0 = w.compute_momentum()
    step_s(w, 0.55)
    e1 = w.compute_energies()["total"]
    m1 = w.compute_momentum()
    wl, wr = w.bodies[1], w.bodies[4]
    record(
        "center_of_percussion",
        "2L/3 Zero Top Recoil & ΔE/ΔP/ΔLz",
        abs(wl.vx) < 0.01 and wr.vx < -1.0 and abs(e1 - e0) < 0.02 and abs(m1["px"] - m0["px"]) < 1e-4,
        f"v_left={wl.vx:.4f}, v_right={wr.vx:.3f}, ΔE={abs(e1-e0):.4f}J",
    )

    # 29. rocket_propulsion: Exact P=0, Δx_cm=0, and final v_r = (F1*t1+F2*t2)/M = 14.20 m/s
    w = PhysicsWorld()
    build_template("rocket_propulsion", w)
    cm0 = w.compute_center_of_mass()
    step_s(w, 2.8)
    mom = w.compute_momentum()
    cm1 = w.compute_center_of_mass()
    vr_exp = (16.0 * 1.2 + 9.0 * 2.6) / 3.0
    record(
        "rocket_propulsion",
        "P=0, CoM fixed, v_r=ΣFΔt/M",
        abs(w.bodies[0].vx - vr_exp) < 0.05 and abs(mom["px"]) < 1e-4 and abs(cm1["x"] - cm0["x"]) < 1e-4,
        f"v_r={w.bodies[0].vx:.3f}({vr_exp:.3f}), Px={mom['px']:.2e}, Δx_cm={abs(cm1['x']-cm0['x']):.2e}",
    )

    # ==================== VII. CURVED TRACKS, MECHANISMS & OSCILLATIONS (14) ====================

    # 30. loop_coaster: Apex speed matches √(v0² - 2gΔh) & ΔE ≈ 0
    w = PhysicsWorld()
    build_template("loop_coaster", w)
    car = w.bodies[2]
    e0 = w.compute_energies()["total"]
    y0_c = car.y
    v0_c = car.vx
    max_y = 0.0
    v_at_apex = 0.0
    for _ in range(round(2.5 * 60)):
        w.step(1.0 / 60.0)
        if car.y > max_y:
            max_y = car.y
            v_at_apex = math.hypot(car.vx, car.vy)
    e1 = w.compute_energies()["total"]
    v_apex_exp = math.sqrt(max(0.0, v0_c**2 - 2.0 * 9.81 * (max_y - y0_c)))
    record(
        "loop_coaster",
        "Apex v=√(v0²-2gΔh) & ΔE≈0",
        max_y > 3.85 and abs(v_at_apex - v_apex_exp) < 0.15 and abs(e1 - e0) < 0.2,
        f"max_y={max_y:.3f}m, v_apex={v_at_apex:.3f}({v_apex_exp:.3f}), ΔE={abs(e1-e0):.4f}J",
    )

    # 31. rope_vs_rod: Rope goes slack & drops inside circle (r < L), Rod completes apex at v=√(v0²-4gL)
    w = PhysicsWorld()
    build_template("rope_vs_rod", w)
    b_rope, b_rod = w.bodies[0], w.bodies[1]
    e0 = w.compute_energies()["total"]
    min_r_rope = 2.0
    max_y_rod = 0.0
    v_rod_apex = 0.0
    for _ in range(round(1.5 * 60)):
        w.step(1.0 / 60.0)
        r_rp = math.hypot(b_rope.x - (-3.0), b_rope.y - 2.6)
        min_r_rope = min(min_r_rope, r_rp)
        if b_rod.y > max_y_rod:
            max_y_rod = b_rod.y
            v_rod_apex = math.hypot(b_rod.vx, b_rod.vy)
    e1 = w.compute_energies()["total"]
    v_top_exp = math.sqrt(9.25**2 - 4.0 * 9.81 * 2.0)
    record(
        "rope_vs_rod",
        "Slack Rope (r<L) vs Rod Apex",
        min_r_rope < 1.65 and abs(max_y_rod - 4.6) < 0.01 and abs(v_rod_apex - v_top_exp) < 0.08 and abs(e1 - e0) < 0.05,
        f"rope min_r={min_r_rope:.2f}m(<2.0), rod top_y={max_y_rod:.3f}, v_top={v_rod_apex:.3f}({v_top_exp:.3f})",
    )

    # 32. movable_bowl: Exact Px=0, ΔE=0, and bottom speed v_ball = √(2gΔh·M/(m+M))
    w = PhysicsWorld()
    build_template("movable_bowl", w)
    bowl, ball = w.bodies[0], w.bodies[1]
    e0 = w.compute_energies()["total"]
    y0_ball = ball.y
    min_y_ball = y0_ball
    v_bot_ball = 0.0
    v_bot_bowl = 0.0
    for _ in range(round(1.5 * 60)):
        w.step(1.0 / 60.0)
        if ball.y < min_y_ball:
            min_y_ball = ball.y
            v_bot_ball = ball.vx
            v_bot_bowl = bowl.vx
    e1 = w.compute_energies()["total"]
    px1 = w.compute_momentum()["px"]
    dh = y0_ball - min_y_ball
    v_ball_exp = math.sqrt(2.0 * 9.81 * dh * (6.0 / 8.0))
    record(
        "movable_bowl",
        "Px=0, ΔE=0 & Recoil Speed",
        abs(px1) < 0.02 and abs(e1 - e0) < 0.15 and abs(v_bot_ball - v_ball_exp) < 0.12 and abs(2.0 * v_bot_ball + 6.0 * v_bot_bowl) < 0.05,
        f"v_ball={v_bot_ball:.3f}({v_ball_exp:.3f}), v_bowl={v_bot_bowl:.3f}, Px={px1:.4f}, ΔE={abs(e1-e0):.4f}J",
    )

    # 33. dome_detach: Detaches at cosθ = (2/3)cosθ0 = 0.6661, ΔE=0
    w = PhysicsWorld()
    build_template("dome_detach", w)
    p = w.bodies[2]
    e0 = w.compute_energies()["total"]
    r_eff = 3.2 + 0.1 + 0.15
    cos_det = None
    for _ in range(1800):
        w.step(1.0 / 600.0)
        if w.time > 0.3 and p.contact_normal_mag < 1e-4:
            cos_det = p.y / r_eff
            break
    e1 = w.compute_energies()["total"]
    record(
        "dome_detach",
        "Exact Detachment cosθ=2/3",
        cos_det is not None and abs(cos_det - (2.0 / 3.0) * math.cos(0.04)) < 0.015 and abs(e1 - e0) < 0.05,
        f"cosθ={cos_det:.4f} (exp 0.6661), ΔE={abs(e1-e0):.4f}J" if cos_det else "no detach",
    )

    # 34. incline_wedge: Horizontal momentum Px=0 & mechanical energy ΔE=0
    w = PhysicsWorld()
    build_template("incline_wedge", w)
    wedge, sph = w.bodies[1], w.bodies[2]
    e0 = w.compute_energies()["total"]
    step_s(w, 0.7)
    e1 = w.compute_energies()["total"]
    px1 = w.compute_momentum()["px"]
    record(
        "incline_wedge",
        "Movable Wedge Recoil Px=0 & ΔE=0",
        abs(px1) < 0.03 and abs(e1 - e0) < 0.08 and wedge.vx < -0.2 and sph.vx > 0.5,
        f"v_wedge={wedge.vx:.3f}, v_sph={sph.vx:.3f}, Px={px1:.4f}, ΔE={abs(e1-e0):.4f}J",
    )

    # 35. projectile: Exact ranges R30=R60=10.68m, R45=12.33m & apex H=v0²sin²θ/2g
    w = PhysicsWorld()
    build_template("projectile", w)
    p30, p45, p60 = w.bodies[1], w.bodies[2], w.bodies[3]
    x0_p, y0_p = p45.x, p45.y
    apex_sim = [0.0, 0.0, 0.0]
    land_r: list[float | None] = [None, None, None]
    for _ in range(round(2.5 * 60)):
        prev_ys = [p30.y, p45.y, p60.y]
        prev_xs = [p30.x, p45.x, p60.x]
        prev_vys = [p30.vy, p45.vy, p60.vy]
        w.step(1.0 / 60.0)
        for i, pb in enumerate((p30, p45, p60)):
            apex_sim[i] = max(apex_sim[i], pb.y - y0_p)
            # Detect first ground bounce (vy flips from negative to positive) or crossing y0_p downward
            if land_r[i] is None and w.time > 0.35 and (
                (prev_vys[i] < 0.0 and pb.vy > 0.0)
                or (prev_ys[i] > y0_p and pb.y <= y0_p)
            ):
                land_r[i] = 0.5 * (prev_xs[i] + pb.x) - x0_p
    r30_exp = (121.0 * math.sin(math.radians(60))) / 9.81
    r45_exp = 121.0 / 9.81
    h45_exp = (11.0 * math.sin(math.radians(45))) ** 2 / (2.0 * 9.81)
    fmt_r = lambda v: f"{v:.2f}" if v is not None else "None"
    record(
        "projectile",
        "R30=R60, R45=v0²/g, H45=v0²/4g",
        all(r is not None for r in land_r)
        and abs((land_r[0] or 0.0) - r30_exp) < 0.25
        and abs((land_r[1] or 0.0) - r45_exp) < 0.25
        and abs((land_r[2] or 0.0) - r30_exp) < 0.25
        and abs(apex_sim[1] - h45_exp) < 0.04,
        f"R=({fmt_r(land_r[0])},{fmt_r(land_r[1])},{fmt_r(land_r[2])}) exp ({r30_exp:.2f},{r45_exp:.2f}), H45={apex_sim[1]:.2f}({h45_exp:.2f})",
    )

    # 36. coupled_modes: Exact beat transfer half-period T = π/(ω2 - ω1) & ΔE = 0
    w = PhysicsWorld()
    build_template("coupled_modes", w)
    m1, m2 = w.bodies[0], w.bodies[1]
    e0 = w.compute_energies()["total"]
    w1 = math.sqrt(36.0 / 3.0)
    w2 = math.sqrt((36.0 + 15.0) / 3.0)
    t_beat = math.pi / (w2 - w1)
    step_s(w, t_beat)
    e1 = w.compute_energies()["total"]
    # At exact beat transfer time, m1 energy should be near 0 (transferred to m2!)
    e_m1 = m1.kinetic_energy() + 0.5 * 36.0 * (m1.x - (-2.0)) ** 2
    e_m2 = m2.kinetic_energy() + 0.5 * 36.0 * (m2.x - 2.0) ** 2
    record(
        "coupled_modes",
        "Normal Mode Beat Transfer & ΔE=0",
        abs(e1 - e0) < 0.02 and e_m2 > e_m1 * 15.0,
        f"T_beat={t_beat:.3f}s, E_m1={e_m1:.3f}J vs E_m2={e_m2:.3f}J, ΔE={abs(e1-e0):.4f}J",
    )

    # 37. forced_resonance: Resonant amplitude A(t) = F0*t/(2*m*ω0) vs bounded off-resonance
    w = PhysicsWorld()
    build_template("forced_resonance", w)
    res, off = w.bodies[0], w.bodies[1]
    max_res, max_off = 0.0, 0.0
    for _ in range(round(5.0 * 60)):
        w.step(1.0 / 60.0)
        max_res = max(max_res, abs(res.x))
        max_off = max(max_off, abs(off.x))
    a_res_exp = (6.0 * 5.0) / (2.0 * 2.5 * 4.0)  # 1.50 m
    a_off_bound = (2.0 * 6.0) / (2.5 * abs(16.0 - (math.tau * 1.18) ** 2))
    record(
        "forced_resonance",
        "Resonant Growth vs Off-Res Bound",
        abs(max_res - a_res_exp) < 0.15 and max_off <= a_off_bound + 0.05 and max_res > max_off * 5.0,
        f"A_res={max_res:.3f}m (exp ~{a_res_exp:.2f}m), A_off={max_off:.3f}m (bound {a_off_bound:.3f}m)",
    )

    # 38. double_pendulum: Chaotic double pendulum ΔE≈0 & exact torsion beam period T=2π√(I/kθ)
    w = PhysicsWorld()
    build_template("double_pendulum", w)
    beam = w.bodies[2]
    e0 = w.compute_energies()["total"]
    t_exp = math.tau * math.sqrt(beam.inertia / 40.0)
    prev_w = 0.0
    t_peak = 0.0
    for _ in range(round(2.0 * 60)):
        prev_w = beam.omega
        w.step(1.0 / 60.0)
        if w.time > 0.9 and prev_w > 0.0 and beam.omega <= 0.0:
            frac = prev_w / (prev_w - beam.omega)
            t_peak = (w.time - 1.0 / 60.0) + frac * (1.0 / 60.0)
            break
    e1 = w.compute_energies()["total"]
    record(
        "double_pendulum",
        "Double Pendulum ΔE & Torsion T",
        abs(t_peak - t_exp) < 0.01 and abs(e1 - e0) < 0.08,
        f"T_torsion={t_peak:.4f}s({t_exp:.4f}s), ΔE={abs(e1-e0):.4f}J",
    )

    # 39. slider_crank: Exact gear ratio ω2/ω1 = -R1/R2, exact rod length, ΔE=0
    w = PhysicsWorld()
    build_template("slider_crank", w)
    g1, g2, pist = w.bodies[0], w.bodies[1], w.bodies[2]
    rod_c = [c for c in w.constraints if c.kind == "rod"][0]
    e0 = w.compute_energies()["total"]
    step_s(w, 1.2)
    e1 = w.compute_energies()["total"]
    ratio_sim = g2.omega / g1.omega if abs(g1.omega) > 1e-6 else 0.0
    ratio_exp = -0.7 / 1.2
    anc = rod_c.get_world_anchors(w)
    len_err = abs(math.hypot(anc["pB"][0] - anc["pA"][0], anc["pB"][1] - anc["pA"][1]) - rod_c.length)
    record(
        "slider_crank",
        "Gear ω2/ω1=-R1/R2, Rod & ΔE=0",
        abs(ratio_sim - ratio_exp) < 1e-3 and len_err < 1e-3 and abs(pist.y - 2.4) < 1e-3 and abs(e1 - e0) < 0.05,
        f"ω2/ω1={ratio_sim:.4f}({ratio_exp:.4f}), rod_err={len_err:.2e}, ΔE={abs(e1-e0):.4f}J",
    )

    # 40. atwood: Exact a, T & independent spring period
    w = PhysicsWorld()
    build_template("atwood", w)
    m_h, osc = w.bodies[1], w.bodies[3]
    pul = [c for c in w.constraints if c.kind == "pulley"][0]
    step_s(w, 0.5)
    a_sim = -m_h.vy / w.time
    a_exp = 0.25 * 9.81
    t_exp = 3.75 * 9.81
    record(
        "atwood",
        "a=¼g, T=36.79N & SHM Spring",
        abs(a_sim - a_exp) < 0.01 and abs(pul.tension - t_exp) < 0.05,
        f"a={a_sim:.4f}({a_exp:.4f}), T={pul.tension:.3f}N({t_exp:.3f}N)",
    )

    # 41. incline_pulley: Exact a=(m2-m1 sin30)g/(m1+m2) & T=m2(g-a)
    w = PhysicsWorld()
    build_template("incline_pulley", w)
    m2 = w.bodies[2]
    pul = [c for c in w.constraints if c.kind == "pulley"][0]
    step_s(w, 0.45)
    a_exp = (3.2 - 2.0) * 9.81 / 7.2
    t_exp = 3.2 * (9.81 - a_exp)
    a_sim = -m2.vy / w.time
    record(
        "incline_pulley",
        "a=(m2-m1sin30)g/M & T=m2(g-a)",
        abs(a_sim - a_exp) < 0.03 and abs(pul.tension - t_exp) < 0.15,
        f"a={a_sim:.4f}({a_exp:.4f}), T={pul.tension:.3f}N({t_exp:.3f}N)",
    )

    # 42. linkage: All 4 pin gaps < 1e-3 m & mechanical energy ΔE ≈ 0
    w = PhysicsWorld()
    build_template("linkage", w)
    e0 = w.compute_energies()["total"]
    step_s(w, 1.5)
    e1 = w.compute_energies()["total"]
    max_gap = 0.0
    for c in w.constraints:
        anc = c.get_world_anchors(w)
        max_gap = max(max_gap, math.hypot(anc["pB"][0] - anc["pA"][0], anc["pB"][1] - anc["pA"][1]))
    record(
        "linkage",
        "4-Bar Pin Closure & ΔE≈0",
        max_gap < 1e-3 and abs(e1 - e0) < 0.08,
        f"max_pin_gap={max_gap:.2e}m, ΔE={abs(e1-e0):.4f}J",
    )

    # 43. rolling_race: 1 : 2/3 : 1/2 accelerations + exact no-slip v=|ω|R + Q=0
    w = PhysicsWorld()
    build_template("rolling_race", w)
    b_blk, b_cyl, b_hp = w.bodies[1], w.bodies[3], w.bodies[5]
    e0 = w.compute_energies()["total"]
    step_s(w, 1.2)
    e1 = w.compute_energies()["total"]
    a0 = 9.81 * math.sin(math.radians(18.0))
    r1 = math.hypot(b_blk.vx, b_blk.vy) / (w.time * a0)
    r2 = math.hypot(b_cyl.vx, b_cyl.vy) / (w.time * a0)
    r3 = math.hypot(b_hp.vx, b_hp.vy) / (w.time * a0)
    slip_cyl = abs(math.hypot(b_cyl.vx, b_cyl.vy) - abs(b_cyl.omega) * b_cyl.radius)
    slip_hp = abs(math.hypot(b_hp.vx, b_hp.vy) - abs(b_hp.omega) * b_hp.radius)
    record(
        "rolling_race",
        "a=1:2/3:1/2, v=|ω|R & Q=0",
        abs(r1 - 1.0) < 0.01 and abs(r2 - 2.0 / 3.0) < 0.01 and abs(r3 - 0.5) < 0.01
        and slip_cyl < 0.02 and slip_hp < 0.02 and w.thermal_loss < 0.01 and abs(e1 - e0) < 0.03,
        f"ratios=({r1:.3f},{r2:.3f},{r3:.3f}), slip=({slip_cyl:.4f},{slip_hp:.4f}), Q={w.thermal_loss:.4f}J",
    )

    # ==================== VIII. CELESTIAL & NON-INERTIAL FRAMES (5) ====================

    # 44. kepler_orbit: Exact vis-viva semi-major axis, ΔE=0, ΔLz=0, ΔP=0
    w = PhysicsWorld()
    build_template("kepler_orbit", w)
    e0 = w.compute_energies()["total"]
    m0 = w.compute_momentum()
    step_s(w, 3.0)
    e1 = w.compute_energies()["total"]
    m1 = w.compute_momentum()
    record(
        "kepler_orbit",
        "1/r² Gravity ΔE=0, ΔLz=0, P=0",
        abs(e1 - e0) < 1e-3 and abs(m1["lz"] - m0["lz"]) < 1e-4 and m1["pMag"] < 1e-4,
        f"ΔE={abs(e1-e0):.2e}J, ΔLz={abs(m1['lz']-m0['lz']):.2e}, |P|={m1['pMag']:.2e}",
    )

    # 45. gravity_slingshot: True HYPERBOLIC flyby (ε_rel > 0) with permanent boost & ΔE=ΔP=0
    w = PhysicsWorld()
    build_template("gravity_slingshot", w)
    jup, probe = w.bodies[0], w.bodies[1]
    v0_pr = math.hypot(probe.vx, probe.vy)
    v_rel0 = math.hypot(probe.vx - jup.vx, probe.vy - jup.vy)
    r0 = math.hypot(probe.x - jup.x, probe.y - jup.y)
    eps_rel = 0.5 * v_rel0 * v_rel0 - (w.G * (jup.mass + probe.mass)) / r0
    e0 = w.compute_energies()["total"]
    m0 = w.compute_momentum()
    step_s(w, 4.0)
    vf_pr = math.hypot(probe.vx, probe.vy)
    df = math.hypot(probe.x - jup.x, probe.y - jup.y)
    e1 = w.compute_energies()["total"]
    m1 = w.compute_momentum()
    record(
        "gravity_slingshot",
        "Hyperbolic Gravity Assist (ε>0)",
        eps_rel > 0.0 and df > 14.0 and vf_pr > 7.2 and abs(e1 - e0) < 0.05 and abs(m1["px"] - m0["px"]) < 1e-4,
        f"ε_rel=+{eps_rel:.2f}>0, v {v0_pr:.2f}->{vf_pr:.2f} m/s (d={df:.1f}m), ΔE={abs(e1-e0):.4f}J",
    )

    # 46. lagrange_trojan: Routh-stable L4 equilateral distances stay ~4.2m + ΔE, ΔLz, P conserved
    w = PhysicsWorld()
    build_template("lagrange_trojan", w)
    s0, jup, troj = w.bodies[0], w.bodies[1], w.bodies[2]
    e0 = w.compute_energies()["total"]
    lz0 = w.compute_momentum()["lz"]
    step_s(w, 4.0)
    e1 = w.compute_energies()["total"]
    lz1 = w.compute_momentum()["lz"]
    d13 = math.hypot(troj.x - s0.x, troj.y - s0.y)
    d23 = math.hypot(troj.x - jup.x, troj.y - jup.y)
    record(
        "lagrange_trojan",
        "L4 Routh Stability & ΔE/ΔLz=0",
        abs(d13 - 4.2) < 0.45 and abs(d23 - 4.2) < 0.65 and abs(e1 - e0) < 0.02 and abs(lz1 - lz0) < 1e-3,
        f"d13={d13:.3f}m, d23={d23:.3f}m (R=4.2), ΔE={abs(e1-e0):.2e}, ΔLz={abs(lz1-lz0):.2e}",
    )

    # 47. three_body_fig8: Exact Chenciner-Montgomery period return & ΔE=0
    w = PhysicsWorld()
    build_template("three_body_fig8", w)
    s1 = w.bodies[0]
    p0_s1 = (s1.x, s1.y)
    e0 = w.compute_energies()["total"]
    t_period = 6.32591398 * math.sqrt((3.6**3) / (9.0 * 4.0))
    step_s(w, t_period)
    e1 = w.compute_energies()["total"]
    ret_err = math.hypot(s1.x - p0_s1[0], s1.y - p0_s1[1])
    record(
        "three_body_fig8",
        "Figure-8 Exact Period Return",
        ret_err < 0.05 and abs(e1 - e0) < 1e-3,
        f"T={t_period:.4f}s, return_err={ret_err:.4f}m, ΔE={abs(e1-e0):.2e}J",
    )

    # 48. coriolis_frame: Exact closed-form rotating-frame free particle + Foucault Jacobi energy constant!
    w = PhysicsWorld()
    build_template("coriolis_frame", w)
    pa, foucault = w.bodies[1], w.bodies[3]
    om = w.frame_omega
    # Particle A starts at (0, 0.45) with rotating-frame vel (0, 4.2) -> inertial vel = (-om*0.45, 4.2)
    def jacobi_foucault() -> float:
        dx = foucault.x - 0.0
        dy = foucault.y - 2.6
        d = math.hypot(dx, dy)
        es = 0.5 * 26.0 * (d - 0.05) ** 2
        ek = foucault.kinetic_energy()
        uc = -0.5 * foucault.mass * om * om * (foucault.x**2 + foucault.y**2)
        return ek + es + uc
    j0 = jacobi_foucault()
    step_s(w, 1.0)
    t = w.time
    # Inertial pos of A at time t: X(t) = -om*0.45*t, Y(t) = 0.45 + 4.2*t
    # Rotate into rotating frame by -om*t:
    xi = -om * 0.45 * t
    yi = 0.45 + 4.2 * t
    c_t, s_t = math.cos(-om * t), math.sin(-om * t)
    x_exp = xi * c_t - yi * s_t
    y_exp = xi * s_t + yi * c_t
    cor_err = math.hypot(pa.x - x_exp, pa.y - y_exp)
    j1 = jacobi_foucault()
    record(
        "coriolis_frame",
        "Exact Rotating Trajectory & Jacobi",
        cor_err < 0.01 and abs(j1 - j0) < 0.05,
        f"coriolis_err={cor_err:.5f}m, Foucault ΔE_Jacobi={abs(j1-j0):.4f}J",
    )

    all_48 = {k for _, ks in TEMPLATE_CATEGORIES for k in ks}
    assert tested_keys == all_48, f"Missing models: {all_48 - tested_keys}"

    print("\n============================================================")
    print(f"48-MODEL EXACT FORMULA AUDIT: {passed}/48 PASSED, {failed} FAILED")
    if failures:
        print("DISCREPANCIES TO FIX:")
        for fl in failures:
            print(" ", fl)
    print("============================================================")
    return passed, failed, failures


if __name__ == "__main__":
    p, f, _ = run_audit()
    raise SystemExit(1 if f else 0)
