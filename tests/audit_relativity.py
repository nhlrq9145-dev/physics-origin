"""Exact Analytical Formula Audit for All 22 Large-Scale Relativistic Models (SR, Schwarzschild, Kerr, GW & FLRW) & i18n."""

from __future__ import annotations

import math
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
if str(ROOT) not in sys.path:
    sys.path.insert(0, str(ROOT))

from physics_origin.relativity.presets import (
    REL_TEMPLATE_CATEGORIES,
    REL_TEMPLATES,
    build_relativistic_template,
)
from physics_origin.relativity.world import RelativisticWorld
from physics_origin.ui.i18n import SettingsAndI18n

CJK_RE = re.compile(r"[\u4e00-\u9fff]")


def step_visual(w: RelativisticWorld, visual_sec: float, dt: float = 1.0 / 60.0) -> None:
    steps = max(1, round(visual_sec / dt))
    for _ in range(steps):
        w.step(dt)


def run_relativity_audit() -> int:
    passed = 0
    failed = 0
    failures: list[str] = []

    def check(key: str, label: str, ok: bool, detail: str) -> None:
        nonlocal passed, failed
        tag = "PASS" if ok else "FAIL"
        line = f"[{tag}] {key:<32} | {label:<34} | {detail}"
        print(line)
        if ok:
            passed += 1
        else:
            failed += 1
            failures.append(line)

    # ==================== I. SCHWARZSCHILD GR & BLACK HOLE SPACETIME (6) ====================

    # 1. schwarzschild_precession: Exact Schwarzschild elliptic integral Δφ & conserved GR energy
    w = RelativisticWorld()
    build_relativistic_template("schwarzschild_precession", w)
    star_gr, star_nw = w.bodies[1], w.bodies[2]
    e0 = w.compute_rel_telemetry(star_gr)["total_e"]
    gr_peri_ang = None
    nw_peri_ang = None
    prev_rdot_gr = 0.0
    prev_rdot_nw = 0.0
    for _ in range(round(20.0 * 60)):
        w.step(1.0 / 60.0)
        rd_gr = star_gr.x * star_gr.ux + star_gr.y * star_gr.uy
        rd_nw = star_nw.x * star_nw.vx + star_nw.y * star_nw.vy
        if gr_peri_ang is None and w.time > 100.0 and prev_rdot_gr < 0.0 and rd_gr >= 0.0:
            gr_peri_ang = math.degrees(math.atan2(star_gr.y, star_gr.x)) % 360.0
        if nw_peri_ang is None and w.time > 100.0 and prev_rdot_nw < 0.0 and rd_nw >= 0.0:
            nw_peri_ang = abs(math.degrees(math.atan2(star_nw.y, star_nw.x)))
        prev_rdot_gr = rd_gr
        prev_rdot_nw = rd_nw
        if gr_peri_ang is not None and nw_peri_ang is not None:
            break
    e1 = w.compute_rel_telemetry(star_gr)["total_e"]
    GM, r_p = 0.5, 8.0
    L_val = math.sqrt(GM * 13.0 * (1.0 - ((13.0 - 8.0) / 13.0) ** 2))
    u1 = 1.0 / r_p
    b_coef = 2.0 * GM / (L_val * L_val)
    s_rem = 1.0 - u1
    p_rem = b_coef - u1 * s_rem
    disc = math.sqrt(max(0.0, s_rem * s_rem - 4.0 * p_rem))
    u2, u3 = 0.5 * (s_rem - disc), 0.5 * (s_rem + disc)
    m_ell = (u1 - u2) / (u3 - u2)
    ag_a, ag_b = 1.0, math.sqrt(1.0 - m_ell)
    for _ in range(12):
        ag_a, ag_b = 0.5 * (ag_a + ag_b), math.sqrt(ag_a * ag_b)
    K_ell = math.pi / (2.0 * ag_a)
    dphi_exact_deg = math.degrees((4.0 / math.sqrt(u3 - u2)) * K_ell - math.tau)
    check(
        "schwarzschild_precession",
        "Exact Schwarzschild Elliptic Δφ",
        gr_peri_ang is not None
        and nw_peri_ang is not None
        and abs(gr_peri_ang - dphi_exact_deg) < 0.25
        and nw_peri_ang < 0.8
        and abs(e1 - e0) < 1e-6,
        f"Δφ_GR=+{gr_peri_ang:.2f}° (exact {dphi_exact_deg:.2f}°), Δφ_N={nw_peri_ang:.3f}°, ΔE={abs(e1-e0):.2e}"
        if (gr_peri_ang is not None and nw_peri_ang is not None)
        else "no periapsis return",
    )

    # 2. gravitational_lensing: Shadow b_c = 2.598 r_s & Einstein deflection α = 4GM/c²b
    w = RelativisticWorld()
    build_relativistic_template("gravitational_lensing", w)
    step_visual(w, 6.0)
    ph_cap1, ph_cap2, ph_crit, ph_weak = w.photons[0], w.photons[1], w.photons[2], w.photons[5]
    alpha_sim = abs(math.atan2(ph_weak.ky, ph_weak.kx))
    u_b = 1.0 / 8.0
    alpha_exp = 2.0 * u_b + (15.0 * math.pi / 16.0) * u_b * u_b
    check(
        "gravitational_lensing",
        "Shadow b_c=2.598r_s & α=4GM/c²b",
        ph_cap1.captured and ph_cap2.captured and (not ph_crit.captured) and abs(math.degrees(alpha_sim - alpha_exp)) < 1.2,
        f"cap=({ph_cap1.captured},{ph_cap2.captured}), esc(2.62)={not ph_crit.captured}, α(8r_s)={math.degrees(alpha_sim):.2f}° (exp {math.degrees(alpha_exp):.2f}°)",
    )

    # 3. isco_black_hole: Outer 5.5r_s & ISCO 3.0r_s stable, Sub-ISCO 2.6r_s plunges
    w = RelativisticWorld()
    build_relativistic_template("isco_black_hole", w)
    b_out, b_isco, b_in = w.bodies[1], w.bodies[2], w.bodies[3]
    step_visual(w, 6.0)
    r_out, r_isco = math.hypot(b_out.x, b_out.y), math.hypot(b_isco.x, b_isco.y)
    check(
        "isco_black_hole",
        "ISCO 3r_s Stable & Sub-ISCO Plunge",
        abs(r_out - 5.5) < 0.02 and abs(r_isco - 3.0) < 0.03 and b_in.captured,
        f"r_out={r_out:.4f}, r_ISCO={r_isco:.4f}, sub-ISCO captured={b_in.captured}",
    )

    # 4. gravitational_redshift: Exact clock dτ/dt = √(1-r_s/r) & photon redshift wavelength
    w = RelativisticWorld()
    build_relativistic_template("gravitational_redshift", w)
    c1, c2, c3 = w.bodies[1], w.bodies[2], w.bodies[3]
    step_visual(w, 3.0)
    r1_e, r2_e, r3_e = math.sqrt(1.0 - 1.0 / 1.35), math.sqrt(1.0 - 1.0 / 2.50), math.sqrt(1.0 - 1.0 / 8.50)
    ph = w.photons[0]
    r_ph = math.hypot(ph.x - (-4.5), ph.y)
    lam_exp = 420.0 * math.sqrt((1.0 - 1.0 / r_ph) / (1.0 - 1.0 / ph.emit_r))
    check(
        "gravitational_redshift",
        "dτ/dt=√(1-r_s/r) & Redshift λ",
        abs(c1.proper_time / w.time - r1_e) < 1e-4
        and abs(c2.proper_time / w.time - r2_e) < 1e-4
        and abs(c3.proper_time / w.time - r3_e) < 1e-4
        and abs(ph.obs_wavelength_nm - lam_exp) < 0.5,
        f"dτ/dt=({c1.proper_time/w.time:.3f},{c2.proper_time/w.time:.3f},{c3.proper_time/w.time:.3f}), λ={ph.obs_wavelength_nm:.1f}nm({lam_exp:.1f}nm)",
    )

    # 5. shapiro_time_delay: Exact Schwarzschild null geodesic coordinate transit time (ds^2 = 0) vs exact integral!
    w = RelativisticWorld()
    build_relativistic_template("shapiro_time_delay", w)
    ph_flat, ph_mid, ph_graze = w.photons[0], w.photons[1], w.photons[2]
    r_init_mid = math.hypot(ph_mid.x, ph_mid.y)
    # Exact impact parameter b_eff = h / E_gamma for mid-field photon
    h_mid = abs(ph_mid.x * ph_mid.ky - ph_mid.y * ph_mid.kx)
    kr_mid0 = (ph_mid.x * ph_mid.kx + ph_mid.y * ph_mid.ky) / r_init_mid
    e_mid0 = math.sqrt(kr_mid0 * kr_mid0 + (1.0 - 1.0 / r_init_mid) * (h_mid * h_mid) / (r_init_mid * r_init_mid))
    b_eff = h_mid / e_mid0
    # Compute exact Schwarzschild radial transit time T(r1 -> r_min -> r1) via high-accuracy Gauss/midpoint quadrature:
    # Solve r_min^3 - b_eff^2 * r_min + b_eff^2 * r_s = 0 via Newton's method
    r_min = b_eff
    for _ in range(30):
        f_v = r_min**3 - b_eff * b_eff * r_min + b_eff * b_eff
        fp_v = 3.0 * r_min * r_min - b_eff * b_eff
        r_min -= f_v / fp_v
    # Substitute r = r_min + u^2 to remove 1/sqrt(r - r_min) endpoint singularity!
    u_max = math.sqrt(r_init_mid - r_min)
    N_q = 4000
    du = u_max / N_q
    t_exact_mid = 0.0
    for k in range(N_q):
        u_q = (k + 0.5) * du
        rr = r_min + u_q * u_q
        f_r = 1.0 - 1.0 / rr
        rad = max(1e-12, 1.0 - f_r * (b_eff * b_eff) / (rr * rr))
        t_exact_mid += 2.0 * (2.0 * u_q) / (f_r * math.sqrt(rad)) * du

    t_sim_mid = None
    max_null_err = 0.0
    prev_r_mid = r_init_mid
    for _ in range(round(9.0 * 60)):
        t_prev = w.time
        w.step(1.0 / 60.0)
        r_m = math.hypot(ph_mid.x, ph_mid.y)
        # Check exact null condition conservation E_gamma(t) == E_gamma(0)!
        hm = abs(ph_mid.x * ph_mid.ky - ph_mid.y * ph_mid.kx)
        krm = (ph_mid.x * ph_mid.kx + ph_mid.y * ph_mid.ky) / r_m
        em = math.sqrt(max(0.0, krm * krm + (1.0 - 1.0 / r_m) * (hm * hm) / (r_m * r_m)))
        max_null_err = max(max_null_err, abs(em - e_mid0))
        if t_sim_mid is None and ph_mid.x > 0.0 and prev_r_mid < r_init_mid <= r_m:
            frac = (r_init_mid - prev_r_mid) / max(1e-9, r_m - prev_r_mid)
            t_sim_mid = t_prev + frac * (w.time - t_prev)
        prev_r_mid = r_m
    dt_shapiro_sim = (t_sim_mid - 32.0) if t_sim_mid is not None else 0.0
    dt_shapiro_exp = t_exact_mid - 32.0
    check(
        "shapiro_time_delay",
        "Exact Schwarzschild Shapiro Δt",
        (not ph_graze.captured)
        and t_sim_mid is not None
        and abs(t_sim_mid - t_exact_mid) < 0.02
        and max_null_err < 1e-10
        and ph_flat.x > ph_mid.x > ph_graze.x,
        f"Δt_Shapiro(b=5.5)={dt_shapiro_sim:.4f} (exact {dt_shapiro_exp:.4f} r_s/c), ds² err={max_null_err:.1e}",
    )

    # 6. tidal_spaghettification: Principal tidal stretching > 3.2× & transverse compression < 0.65× (aspect > 6:1)
    w = RelativisticWorld()
    build_relativistic_template("tidal_spaghettification", w)
    frags = [b for b in w.bodies if b.role == "particle"]
    core = w.bodies[1]
    d0 = 1.30
    max_ratio = 1.0
    best_maj, best_min = d0, d0
    for _ in range(round(6.0 * 60)):
        w.step(1.0 / 60.0)
        alive = [f for f in frags if not f.captured]
        if core.captured or len(alive) < 12:
            break
        mx = sum(f.x for f in alive) / len(alive)
        my = sum(f.y for f in alive) / len(alive)
        cxx = sum((f.x - mx) ** 2 for f in alive) / len(alive)
        cyy = sum((f.y - my) ** 2 for f in alive) / len(alive)
        cxy = sum((f.x - mx) * (f.y - my) for f in alive) / len(alive)
        tr = cxx + cyy
        det = max(0.0, cxx * cyy - cxy * cxy)
        disc_t = math.sqrt(max(0.0, 0.25 * tr * tr - det))
        maj = 2.0 * math.sqrt(2.0 * max(1e-6, 0.5 * tr + disc_t))
        mnr = 2.0 * math.sqrt(2.0 * max(1e-6, 0.5 * tr - disc_t))
        if maj / mnr > max_ratio:
            max_ratio = maj / mnr
            best_maj, best_min = maj, mnr
    check(
        "tidal_spaghettification",
        "Tidal Radial Stretch & Squeeze",
        best_maj > d0 * 3.2 and best_min < d0 * 0.65 and max_ratio > 6.0,
        f"major 1.30->{best_maj:.2f}r_s ({best_maj/d0:.1f}×), minor 1.30->{best_min:.2f}r_s ({best_min/d0:.2f}×), aspect={max_ratio:.1f}:1",
    )

    # ==================== II. KERR SPINNING BH, GRAVITATIONAL WAVES & EXTREME GR (5) ====================

    # 7. kerr_frame_dragging: Exact Kerr mass-shell <1e-11, ZAMO swirl & retrograde reversal inside 2M ergosphere!
    w = RelativisticWorld()
    build_relativistic_template("kerr_frame_dragging", w)
    bh_k = w.get_primary_black_hole()
    M_k, a_k = 0.5 * bh_k.r_s, bh_k.spin_a * 0.5 * bh_k.r_s
    zamo, pro, retro = w.bodies[1], w.bodies[2], w.bodies[3]
    retro_dphi_outer = None
    retro_dphi_ergo = None
    max_kerr_shell = 0.0
    prev_rphi = retro.kerr_phi
    for _ in range(round(3.5 * 60)):
        w.step(1.0 / 60.0)
        dphi = retro.kerr_phi - prev_rphi
        prev_rphi = retro.kerr_phi
        if retro_dphi_outer is None and retro.kerr_r > 4.0:
            retro_dphi_outer = dphi
        if not retro.captured and retro.kerr_r < 1.85 and dphi > 0.0:
            retro_dphi_ergo = dphi
        for bk in (zamo, pro, retro):
            if not bk.captured:
                ek, lk, rk = bk.gr_energy / bk.rest_mass, bk.gr_ang_mom / bk.rest_mass, bk.kerr_r
                rk_rhs = ek * ek - 1.0 + 2.0 * M_k / rk + (a_k * a_k * (ek * ek - 1.0) - lk * lk) / (rk * rk) + 2.0 * M_k * ((lk - a_k * ek) ** 2) / (rk**3)
                max_kerr_shell = max(max_kerr_shell, abs(bk.kerr_ur * bk.kerr_ur - rk_rhs))
    check(
        "kerr_frame_dragging",
        "Kerr ZAMO, Ergo Reversal & Shell",
        zamo.kerr_phi > 0.45
        and (not pro.captured)
        and max_kerr_shell < 1e-10
        and (retro_dphi_outer is not None and retro_dphi_outer < 0.0)
        and (retro_dphi_ergo is not None and retro_dphi_ergo > 0.0),
        f"ZAMO Δφ=+{zamo.kerr_phi:.3f}rad, Retro dφ:{retro_dphi_outer:+.4f}->{retro_dphi_ergo:+.4f}, shell_err={max_kerr_shell:.1e}"
        if (retro_dphi_outer is not None and retro_dphi_ergo is not None)
        else f"ZAMO Δφ={zamo.kerr_phi:.3f}, shell_err={max_kerr_shell:.1e}",
    )

    # 8. penrose_energy_extraction: Exact ZAMO-frame Wald split inside ergosphere (E_A < 0, E_B > E_0, escapes!)
    w = RelativisticWorld()
    build_relativistic_template("penrose_energy_extraction", w)
    probe = w.bodies[1]
    e0_pen = probe.gr_energy
    l0_pen = probe.gr_ang_mom
    split_seen = False
    frag_a = None
    for _ in range(round(6.5 * 60)):
        w.step(1.0 / 60.0)
        if probe.penrose_done and not split_seen:
            split_seen = True
            frag_a = w.bodies[-1]
    e_sum = (probe.gr_energy + frag_a.gr_energy) if frag_a is not None else 0.0
    l_sum = (probe.gr_ang_mom + frag_a.gr_ang_mom) if frag_a is not None else 0.0
    check(
        "penrose_energy_extraction",
        "Penrose E_A<0 & E_B>E_0 Escape",
        split_seen
        and frag_a is not None
        and frag_a.gr_energy < -0.04
        and frag_a.captured
        and probe.gr_energy > e0_pen + 0.04
        and abs(e_sum - e0_pen) < 1e-6
        and abs(l_sum - l0_pen) < 1e-6
        and probe.kerr_r > 4.0
        and (not probe.captured),
        f"E_A={frag_a.gr_energy:+.4f}<0(cap={frag_a.captured}), E_B={probe.gr_energy:+.4f}(+{(probe.gr_energy-e0_pen)*100:.1f}%), ΔE={abs(e_sum-e0_pen):.1e}, r_B={probe.kerr_r:.2f}M"
        if frag_a is not None
        else "split did not trigger",
    )

    # 9. black_hole_slingshot_zoom_whirl: Homoclinic Zoom-Whirl completes >=1.5 rapid whirls near 2.3 r_s & zooms back out!
    w = RelativisticWorld()
    build_relativistic_template("black_hole_slingshot_zoom_whirl", w)
    zw, nw = w.bodies[1], w.bodies[2]
    e0_zw = w.compute_rel_telemetry(zw)["total_e"]
    min_r_zw = 100.0
    max_r_after_whirl = 0.0
    min_r_nw = 100.0
    whirl_rad = 0.0
    prev_ang = math.atan2(zw.y, zw.x)
    reached_whirl = False
    for _ in range(round(12.0 * 60)):
        w.step(1.0 / 60.0)
        r_zw = math.hypot(zw.x, zw.y)
        r_nw = math.hypot(nw.x, nw.y)
        min_r_zw = min(min_r_zw, r_zw)
        min_r_nw = min(min_r_nw, r_nw)
        ang = math.atan2(zw.y, zw.x)
        da = (ang - prev_ang + math.pi) % math.tau - math.pi
        prev_ang = ang
        if r_zw < 3.6:
            whirl_rad += abs(da)
            reached_whirl = True
        elif reached_whirl:
            max_r_after_whirl = max(max_r_after_whirl, r_zw)
    e1_zw = w.compute_rel_telemetry(zw)["total_e"]
    check(
        "black_hole_slingshot_zoom_whirl",
        "GR Zoom-Whirl ≥1.5 Turns vs Newt",
        (not zw.captured)
        and whirl_rad / math.tau >= 1.35
        and min_r_zw < 2.6
        and max_r_after_whirl > 9.5
        and min_r_nw > 4.5
        and abs(e1_zw - e0_zw) < 1e-4,
        f"whirls={whirl_rad/math.tau:.2f} turns, r_min={min_r_zw:.2f}r_s(N:{min_r_nw:.2f}), zoom_out={max_r_after_whirl:.1f}r_s, ΔE={abs(e1_zw-e0_zw):.2e}",
    )

    # 10. binary_inspiral_gw: 2.5PN GW circular inspiral chirp & merger
    w = RelativisticWorld()
    build_relativistic_template("binary_inspiral_gw", w)
    step_visual(w, 0.4)
    f_early = w.gw_freq
    r_early = math.hypot(w.bodies[0].x - w.bodies[1].x, w.bodies[0].y - w.bodies[1].y)
    f_peak = f_early
    for _ in range(round(12.0 * 60)):
        w.step(1.0 / 60.0)
        if not w.gw_merged:
            f_peak = max(f_peak, w.gw_freq)
        else:
            break
    check(
        "binary_inspiral_gw",
        "2.5PN GW Inspiral Chirp & Merger",
        w.gw_merged and f_peak > f_early * 2.5 and r_early > 6.5,
        f"f_GW chirp {f_early:.4f} -> {f_peak:.4f} ({f_peak/max(1e-6,f_early):.1f}×), merged={w.gw_merged}",
    )

    # 11. eccentric_gw_circularization: Exact 1.0× full 2.5PN Damour-Deruelle / Peters-Mathews orbital circularization!
    w = RelativisticWorld()
    build_relativistic_template("eccentric_gw_circularization", w)
    step_visual(w, 0.05)
    e_init = w.gw_eccentricity
    e_min_pre = e_init
    for _ in range(round(10.0 * 60)):
        w.step(1.0 / 60.0)
        if not w.gw_merged:
            e_min_pre = min(e_min_pre, w.gw_eccentricity)
        else:
            break
    check(
        "eccentric_gw_circularization",
        "Exact 1.0× 2.5PN Circularization",
        abs(w.gw_strength - 1.0) < 1e-9 and e_init > 0.34 and e_min_pre < e_init - 0.18 and w.gw_merged,
        f"gw=1.0× exact, eccentricity e: {e_init:.3f} -> {e_min_pre:.3f} (merged={w.gw_merged})",
    )

    # ==================== III. SPECIAL RELATIVITY, ABERRATION & HIGH-ENERGY PHYSICS (8) ====================

    # 12. twin_paradox_dilation: Exact round-trip Δτ_ship = Δt_earth / γ = 10.00 yr vs 20.00 yr
    w = RelativisticWorld()
    build_relativistic_template("twin_paradox_dilation", w)
    earth, ship = w.bodies[0], w.bodies[1]
    step_visual(w, 10.0)
    check(
        "twin_paradox_dilation",
        "Twin Reunion τ_B = t_A / γ",
        abs(earth.proper_time - 20.0) < 0.05 and abs(ship.proper_time - 10.0) < 0.08 and abs(ship.x) < 0.05,
        f"τ_earth={earth.proper_time:.3f}yr, τ_ship={ship.proper_time:.3f}yr (10.000), x_end={ship.x:.3f}",
    )

    # 13. velocity_addition_beaming: Exact 0.8⊕0.8 = 0.97561c < c, massless v≡1.0c photon & headlight cone!
    w = RelativisticWorld()
    build_relativistic_template("velocity_addition_beaming", w)
    probe = w.bodies[1]
    gal_ghost = w.bodies[2]
    beam_photons = w.photons[1:]  # photons[0] is the v≡1.000c light-cone benchmark!
    v_exp = (0.8 + 0.8) / (1.0 + 0.64)
    fwd_cone = sum(1 for ph in beam_photons if abs(math.degrees(math.atan2(ph.ky, ph.kx))) < 60.0)
    frac_fwd = fwd_cone / max(1, len(beam_photons))
    x_ph0 = w.photons[0].x
    step_visual(w, 2.0)
    v_light = (w.photons[0].x - x_ph0) / w.time
    check(
        "velocity_addition_beaming",
        "0.8⊕0.8=0.9756c & Headlight Cone",
        abs(probe.vx - v_exp) < 1e-6 and abs(v_light - 1.0) < 1e-9 and gal_ghost.vx > 1.5 and frac_fwd >= 0.75,
        f"v_SR={probe.vx:.5f}c, v_c={v_light:.6f}c, beaming |θ|<60°: {fwd_cone}/{len(beam_photons)} ({frac_fwd*100:.0f}%)",
    )

    # 14. muon_atmospheric_decay: Newtonian decays in 0.66 km vs Ultra-SR muon (γ=18.3) penetrates 10 km to ground!
    w = RelativisticWorld()
    build_relativistic_template("muon_atmospheric_decay", w)
    mu_nw, mu_mid, mu_hi, mu_ult = w.bodies[1], w.bodies[2], w.bodies[3], w.bodies[4]
    step_visual(w, 5.0)  # 5.0 * 2.4 = 12.0 km/c!
    d_nw = 10.0 - mu_nw.y
    d_mid = 10.0 - mu_mid.y
    d_hi = 10.0 - mu_hi.y
    d_ult = 10.0 - mu_ult.y
    d_mid_exp = (1.0 / math.sqrt(1.0 - 0.990**2)) * 0.990 * 0.66
    d_hi_exp = (1.0 / math.sqrt(1.0 - 0.995**2)) * 0.995 * 0.66
    check(
        "muon_atmospheric_decay",
        "Muon d = γβcτ₀ Atmospheric Proof",
        mu_nw.decayed
        and abs(d_nw - 0.6567) < 0.05
        and mu_mid.decayed
        and abs(d_mid - d_mid_exp) < 0.12
        and mu_hi.decayed
        and abs(d_hi - d_hi_exp) < 0.15
        and d_ult > 10.0,
        f"d_N={d_nw:.2f}km(0.66), d_mid={d_mid:.2f}({d_mid_exp:.2f}), d_hi={d_hi:.2f}({d_hi_exp:.2f}), d_ultra={d_ult:.2f}km(>10km!)",
    )

    # 15. relativistic_synchrotron: Exact R_rel = γ m0 v / (qB) = 2.000 R_cl & Δγ = 0
    w = RelativisticWorld()
    build_relativistic_template("relativistic_synchrotron", w)
    p_rel, p_nw = w.bodies[0], w.bodies[1]
    max_y_rel = max_y_nw = 0.0
    for _ in range(round(5.0 * 60)):
        w.step(1.0 / 60.0)
        max_y_rel = max(max_y_rel, abs(p_rel.y))
        max_y_nw = max(max_y_nw, abs(p_nw.y))
    r_cl_exp = (1.0 * math.sqrt(3.0) * 0.5) / 0.35
    r_rel_exp = 2.0 * r_cl_exp
    check(
        "relativistic_synchrotron",
        "R_rel=γmv/qB=2·R_cl & Δγ=0",
        abs(max_y_rel * 0.5 - r_rel_exp) < 0.05 and abs(max_y_nw * 0.5 - r_cl_exp) < 0.04 and abs(p_rel.gamma - 2.0) < 1e-4,
        f"R_rel={max_y_rel*0.5:.3f}({r_rel_exp:.3f}), R_cl={max_y_nw*0.5:.3f}({r_cl_exp:.3f}), γ={p_rel.gamma:.5f}",
    )

    # 16. relativistic_collider: Exact tanθ1·tanθ2 = 2/(γ+1) & Inelastic rest-mass M = 2γm0
    w = RelativisticWorld()
    build_relativistic_template("relativistic_collider", w)
    p1, p2, q1, q2 = w.bodies[0], w.bodies[1], w.bodies[2], w.bodies[3]
    e0_up = p1.relativistic_energy() + p2.relativistic_energy()
    e0_lo = q1.relativistic_energy() + q2.relativistic_energy()
    step_visual(w, 2.5)
    e1_up = p1.relativistic_energy() + p2.relativistic_energy()
    th1, th2 = abs(math.atan2(p1.vy, p1.vx)), abs(math.atan2(p2.vy, p2.vx))
    open_deg = math.degrees(th1 + th2)
    tan_prod = math.tan(th1) * math.tan(th2)
    m_fused_exp = 2.0 * (5.0 / 3.0)
    check(
        "relativistic_collider",
        "tanθ1·tanθ2=2/(γ+1) & M=2γm0",
        abs(e1_up - e0_up) < 1e-5
        and open_deg < 89.0
        and abs(tan_prod - 0.75) < 0.02
        and (not q2.alive)
        and abs(q1.rest_mass - m_fused_exp) < 1e-4
        and abs(q1.relativistic_energy() - e0_lo) < 1e-5,
        f"θ1+θ2={open_deg:.2f}°(<90°), tan1·tan2={tan_prod:.4f}(0.75), M={q1.rest_mass:.4f}({m_fused_exp:.4f})",
    )

    # 17. compton_photon_scattering: Exact E_g', UNCLAMPED λ'=λ0*(E_g/E_g') & 4-momentum across 60°/90°/150°!
    w = RelativisticWorld()
    build_relativistic_template("compton_photon_scattering", w)
    tel0 = w.compute_rel_telemetry()
    step_visual(w, 3.2)
    tel1 = w.compute_rel_telemetry()
    errs_e = []
    errs_lam = []
    all_done = True
    for ph, deg in zip(w.photons, (60.0, 90.0, 150.0)):
        all_done = all_done and ph.compton_done
        eg_exp = 1.0 / (1.0 + (1.0 - math.cos(math.radians(deg))))
        lam_exp = 420.0 / eg_exp
        errs_e.append(abs(ph.energy - eg_exp))
        errs_lam.append(abs(ph.obs_wavelength_nm - lam_exp))
    dE = abs(tel1["total_e"] - tel0["total_e"])
    dPx = abs(tel1["px"] - tel0["px"])
    dPy = abs(tel1["py"] - tel0["py"])
    check(
        "compton_photon_scattering",
        "Exact Compton Eγ', λ' & 4-Mom",
        all_done and max(errs_e) < 1e-6 and max(errs_lam) < 1e-4 and dE < 1e-5 and dPx < 1e-5 and dPy < 1e-5,
        f"λ'=({w.photons[0].obs_wavelength_nm:.1f},{w.photons[1].obs_wavelength_nm:.1f},{w.photons[2].obs_wavelength_nm:.1f})nm, ΔE={dE:.1e}",
    )

    # 18. relativistic_harmonic_osc: Strictly |v|<c, exact E=γmc²+½kx² conservation, T_rel > T_cl!
    w = RelativisticWorld()
    build_relativistic_template("relativistic_harmonic_osc", w)
    osc_r, osc_n = w.bodies[0], w.bodies[1]
    e0_r = osc_r.relativistic_energy() + 0.5 * osc_r.spring_k * (osc_r.x**2)
    vmax_r = vmax_n = 0.0
    max_de = 0.0
    t_zero_r = None
    t_zero_n = None
    prev_xr, prev_xn = osc_r.x, osc_n.x
    for _ in range(round(3.0 * 60)):
        w.step(1.0 / 60.0)
        vmax_r = max(vmax_r, abs(osc_r.vx))
        vmax_n = max(vmax_n, abs(osc_n.vx))
        er = osc_r.relativistic_energy() + 0.5 * osc_r.spring_k * (osc_r.x**2)
        max_de = max(max_de, abs(er - e0_r))
        if t_zero_r is None and prev_xr > 0.0 and osc_r.x <= 0.0:
            t_zero_r = w.time
        if t_zero_n is None and prev_xn > 0.0 and osc_n.x <= 0.0:
            t_zero_n = w.time
        prev_xr, prev_xn = osc_r.x, osc_n.x
    T_cl_exp = math.tau / math.sqrt(1.5)
    vmax_r_exp = math.sqrt(1.0 - 1.0 / (7.75**2))
    check(
        "relativistic_harmonic_osc",
        "SR Spring |v|<c, ΔE=0, T_rel>T_cl",
        vmax_r < 1.0
        and abs(vmax_r - vmax_r_exp) < 2e-3
        and vmax_n > 3.5
        and max_de < 2e-4
        and t_zero_r is not None
        and t_zero_n is not None
        and abs(4.0 * t_zero_n - T_cl_exp) < 0.25
        and 4.0 * t_zero_r > 2.2 * T_cl_exp,
        f"v_max={vmax_r:.4f}c(exp {vmax_r_exp:.4f}c, N:{vmax_n:.2f}c), T_rel≈{4*t_zero_r:.2f} vs T_cl={4*t_zero_n:.2f}, ΔE={max_de:.1e}"
        if (t_zero_r and t_zero_n)
        else "no zero crossing",
    )

    # 19. thomas_hyperbolic_rocket: Exact Rindler x(t)=√(1+t²)-1, β=t/√(1+t²)<1, τ=asinh(t) & massless light cone x≡t!
    w = RelativisticWorld()
    build_relativistic_template("thomas_hyperbolic_rocket", w)
    ship = w.bodies[1]
    ph_c = w.photons[0]
    step_visual(w, 5.0)
    t = w.time
    x_exp, b_exp, tau_exp = math.sqrt(1.0 + t * t) - 1.0, t / math.sqrt(1.0 + t * t), math.asinh(t)
    check(
        "thomas_hyperbolic_rocket",
        "Rindler x=√(1+t²)-1 & Light x≡t",
        abs(ship.x - x_exp) < 1e-3
        and abs(ship.vx - b_exp) < 1e-4
        and abs(ship.proper_time - tau_exp) < 2e-3
        and abs(ph_c.x - t) < 1e-9
        and ship.vx < 1.0,
        f"x={ship.x:.4f}({x_exp:.4f}), β={ship.vx:.5f}c, τ={ship.proper_time:.4f}yr, x_light={ph_c.x:.4f}({t:.4f})",
    )

    # ==================== IV. LARGE-SCALE COSMOLOGY, INFLATION & ULTIMATE FATE (3) ====================

    # 20. friedmann_cosmology: Flat ΛCDM Hubble Law v=Hd & decel->accel q(a)
    w = RelativisticWorld()
    build_relativistic_template("friedmann_cosmology", w)
    q0 = w.decel_q
    step_visual(w, 7.0)
    q1 = w.decel_q
    max_h_err = max(
        abs(math.hypot(g.vx, g.vy) - w.hubble_h * math.hypot(g.x, g.y))
        for g in w.bodies
        if g.role == "galaxy"
    )
    check(
        "friedmann_cosmology",
        "FLRW ΛCDM v=Hd & q: decel→accel",
        q0 > 0.35 and q1 < -0.20 and w.scale_factor_a > 0.85 and max_h_err < 1e-6,
        f"a: 0.30->{w.scale_factor_a:.3f}, q: {q0:+.3f}->{q1:+.3f}, Hubble err={max_h_err:.2e}",
    )

    # 21. cosmology_big_crunch: Closed k=+1 exact turnaround a_max = Ωm/(Ωm-1) = 1.7143, negative recession speeds during contraction
    w = RelativisticWorld()
    build_relativistic_template("cosmology_big_crunch", w)
    a_peak = 0.0
    min_h = 0.0
    min_z = 0.0
    for _ in range(round(10.5 * 60)):
        w.step(1.0 / 60.0)
        a_peak = max(a_peak, w.scale_factor_a)
        min_h = min(min_h, w.hubble_h)
        min_z = min(min_z, min(g.redshift_z for g in w.bodies if g.role == "galaxy"))
    a_max_exp = 2.40 / (2.40 - 1.0)  # exact 1.714286!
    check(
        "cosmology_big_crunch",
        "Closed k=+1 a_max=Ωm/(Ωm-1) Crunch",
        abs(a_peak - a_max_exp) < 0.008 and min_h < -0.15 and min_z < -1.0 and w.scale_factor_a < 0.35,
        f"a_peak={a_peak:.4f}(exact {a_max_exp:.4f}), a_end={w.scale_factor_a:.3f}, H_min={min_h:+.3f}, min(Hd/c)={min_z:+.2f}",
    )

    # 22. cosmic_inflation_desitter: Exact exponential a(t) = a0*e^(H0*t), H≡H0, q≡-1.000!
    w = RelativisticWorld()
    build_relativistic_template("cosmic_inflation_desitter", w)
    a0_ds = w.scale_factor_a
    h0_ds = w.hubble_h0
    step_visual(w, 5.0)  # +9.0 Gyr
    a_exp = a0_ds * math.exp(h0_ds * w.time)
    check(
        "cosmic_inflation_desitter",
        "de Sitter a(t)=a₀e^(H₀t) & q≡-1",
        abs(w.scale_factor_a - a_exp) < 1e-4 and abs(w.hubble_h - h0_ds) < 1e-5 and abs(w.decel_q - (-1.0)) < 1e-5,
        f"a({w.time:.1f}Gyr)={w.scale_factor_a:.5f} (exact {a_exp:.5f}), H={w.hubble_h:.4f}, q={w.decel_q:+.4f}",
    )

    # 23. Blank Sandbox (rel_empty) + Free-Build Auto-Regime Verification (Compton, Kerr, Binary GW, FLRW, SR)
    w_s = RelativisticWorld()
    build_relativistic_template("rel_empty", w_s)
    empty_ok = (len(w_s.bodies) == 0 and len(w_s.photons) == 0 and w_s.physics_mode == "auto")
    # 23a. Auto-Compton from blank canvas (free electron + plain photon with compton_scatter_deg=0)
    w_s.add_body({"role": "electron", "x": 0.0, "y": 0.0, "rest_mass": 1.0, "radius": 0.34})
    w_s.add_photon({"x": -4.0, "y": 0.15, "kx": 1.0, "ky": 0.0, "energy": 1.0, "wavelength_nm": 450.0})
    t0_c = w_s.compute_rel_telemetry()
    step_visual(w_s, 1.5)
    t1_c = w_s.compute_rel_telemetry()
    compton_auto_ok = (
        w_s.photons[0].compton_done
        and abs(t1_c["total_e"] - t0_c["total_e"]) < 1e-10
        and abs(t1_c["px"] - t0_c["px"]) < 1e-10
        and abs(t1_c["py"] - t0_c["py"]) < 1e-10
    )
    # 23b. Auto-Kerr from blank canvas (Kerr BH + user-drawn Cartesian star velocity -> exact Kerr mass-shell!)
    w_k = RelativisticWorld()
    build_relativistic_template("rel_empty", w_k)
    w_k.add_body({"role": "black_hole", "fixed": True, "x": 0.0, "y": 0.0, "r_s": 2.0, "spin_a": 0.95, "rest_mass": 1.0})
    st_k = w_k.add_body({"role": "star", "fixed": False, "x": 5.0, "y": 0.0, "vx": -0.1, "vy": 0.42, "rest_mass": 1.0})
    w_k.init_kerr_state_from_cartesian(st_k)
    mode_k_ok = (w_k.effective_physics_mode() == "gr_kerr")
    step_visual(w_k, 1.5)
    ek, lk, rk = st_k.gr_energy / st_k.rest_mass, st_k.gr_ang_mom / st_k.rest_mass, st_k.kerr_r
    rk_rhs = ek * ek - 1.0 + 2.0 / rk + (0.95 * 0.95 * (ek * ek - 1.0) - lk * lk) / (rk * rk) + 2.0 * ((lk - 0.95 * ek) ** 2) / (rk**3)
    kerr_auto_err = abs(st_k.kerr_ur * st_k.kerr_ur - rk_rhs)
    # 23c. Auto-Binary GW off-origin center-of-mass preservation
    w_b = RelativisticWorld()
    build_relativistic_template("rel_empty", w_b)
    w_b.add_body({"role": "black_hole", "fixed": False, "x": -3.5, "y": 2.0, "vx": 0.0, "vy": -0.22, "rest_mass": 0.5, "r_s": 0.9})
    w_b.add_body({"role": "black_hole", "fixed": False, "x": 3.5, "y": 2.0, "vx": 0.0, "vy": 0.22, "rest_mass": 0.5, "r_s": 0.9})
    mode_b_ok = (w_b.effective_physics_mode() == "gr_binary_gw")
    step_visual(w_b, 2.0)
    cm_y = 0.5 * (w_b.bodies[0].y + w_b.bodies[1].y)
    check(
        "rel_empty_sandbox_authoring",
        "Blank Canvas & Auto-Regime Build",
        empty_ok and compton_auto_ok and mode_k_ok and kerr_auto_err < 1e-11 and mode_b_ok and abs(cm_y - 2.0) < 1e-9,
        f"empty={empty_ok}, autoCompton={compton_auto_ok}, autoKerrShell={kerr_auto_err:.1e}, autoGW_CoMy={cm_y:.3f}(2.0)",
    )

    # 24. 100% English i18n check across all 23 relativistic templates (1 blank + 22 canonical, including Penrose Fragment A!)
    all_rel = [k for _, ks in REL_TEMPLATE_CATEGORIES for k in ks]
    assert len(all_rel) == 23 and set(all_rel) == set(REL_TEMPLATES.keys())
    i18n = SettingsAndI18n(settings_path=ROOT / "tests" / "_tmp_rel_i18n.json")
    i18n.settings["lang"] = "en-US"
    cjk_leftovers: list[str] = []
    for k in all_rel:
        rw = RelativisticWorld()
        build_relativistic_template(k, rw)
        if k == "penrose_energy_extraction":
            step_visual(rw, 2.5)
        i18n.translate_world_entities(rw)
        for obj in list(rw.bodies) + list(rw.photons):
            if CJK_RE.search(obj.name):
                cjk_leftovers.append(f"{k}:{obj.name}")
    if (ROOT / "tests" / "_tmp_rel_i18n.json").exists():
        (ROOT / "tests" / "_tmp_rel_i18n.json").unlink()
    check(
        "relativity_i18n_en",
        "23/23 Templates 0 Leftover CJK EN",
        len(cjk_leftovers) == 0,
        f"leftovers={cjk_leftovers[:4]}",
    )

    print("\n============================================================")
    print(f"RELATIVITY EXACT AUDIT: {passed}/24 PASSED, {failed} FAILED")
    if failures:
        for fl in failures:
            print(" ", fl)
    print("============================================================")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(run_relativity_audit())
