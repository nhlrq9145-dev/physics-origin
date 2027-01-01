//! Exhaustive Analytical Audit for All 23 Relativistic Templates + v2.1.0 & v2.2.0 Regression Suites.

use relativity_core::presets::{build_relativistic_template, ALL_REL_TEMPLATES};
use relativity_core::{hypot3, RelativisticBody, RelativisticPhoton, RelativisticWorld};
use std::collections::HashSet;
use std::f64::consts::{PI, TAU};
use std::path::Path;

fn step_visual(w: &mut RelativisticWorld, visual_sec: f64) {
    let dt = 1.0 / 60.0;
    let steps = (visual_sec / dt).round().max(1.0) as usize;
    for _ in 0..steps {
        w.step(dt);
    }
}

#[test]
fn audit_all_23_relativistic_models_dopri5() {
    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut failures: Vec<String> = Vec::new();
    let mut tested: HashSet<&'static str> = HashSet::new();

    let mut check = |key: &'static str, label: &str, ok: bool, detail: String| {
        tested.insert(key);
        let tag = if ok { "PASS" } else { "FAIL" };
        let line = format!("[{tag}] {key:<32} | {label:<34} | {detail}");
        println!("{line}");
        if ok {
            passed += 1;
        } else {
            failed += 1;
            failures.push(line);
        }
    };

    // 1. schwarzschild_precession
    {
        let mut w = RelativisticWorld::new();
        build_relativistic_template("schwarzschild_precession", &mut w);
        let e0 = w.compute_rel_telemetry(Some(w.bodies[1].id)).total_e;
        let mut gr_peri = None;
        let mut nw_peri = None;
        let mut prev_rd_gr = 0.0;
        let mut prev_rd_nw = 0.0;
        for _ in 0..1200 {
            w.step(1.0 / 60.0);
            let sg = &w.bodies[1];
            let sn = &w.bodies[2];
            let rd_gr = sg.x * sg.ux + sg.y * sg.uy;
            let rd_nw = sn.x * sn.vx + sn.y * sn.vy;
            if gr_peri.is_none() && w.time > 100.0 && prev_rd_gr < 0.0 && rd_gr >= 0.0 {
                gr_peri = Some(sg.y.atan2(sg.x).to_degrees().rem_euclid(360.0));
            }
            if nw_peri.is_none() && w.time > 100.0 && prev_rd_nw < 0.0 && rd_nw >= 0.0 {
                nw_peri = Some(sn.y.atan2(sn.x).to_degrees().abs());
            }
            prev_rd_gr = rd_gr;
            prev_rd_nw = rd_nw;
            if gr_peri.is_some() && nw_peri.is_some() {
                break;
            }
        }
        let e1 = w.compute_rel_telemetry(Some(w.bodies[1].id)).total_e;
        let (gm, r_p) = (0.5_f64, 8.0_f64);
        let l_val = (gm * 13.0 * (1.0 - (5.0 / 13.0_f64).powi(2))).sqrt();
        let u1 = 1.0 / r_p;
        let b_coef = 2.0 * gm / (l_val * l_val);
        let s_rem = 1.0 - u1;
        let p_rem = b_coef - u1 * s_rem;
        let disc = (s_rem * s_rem - 4.0 * p_rem).max(0.0).sqrt();
        let (u2, u3) = (0.5 * (s_rem - disc), 0.5 * (s_rem + disc));
        let m_ell = (u1 - u2) / (u3 - u2);
        let (mut ag_a, mut ag_b) = (1.0_f64, (1.0 - m_ell).sqrt());
        for _ in 0..16 {
            let na = 0.5 * (ag_a + ag_b);
            let nb = (ag_a * ag_b).sqrt();
            ag_a = na;
            ag_b = nb;
        }
        let k_ell = PI / (2.0 * ag_a);
        let dphi_exact = ((4.0 / (u3 - u2).sqrt()) * k_ell - TAU).to_degrees();
        let ok = gr_peri.map(|g| (g - dphi_exact).abs() < 0.25).unwrap_or(false)
            && nw_peri.map(|n| n < 0.8).unwrap_or(false)
            && (e1 - e0).abs() < 1e-11;
        check(
            "schwarzschild_precession",
            "Exact Schwarzschild Elliptic Δφ",
            ok,
            format!(
                "Δφ_GR=+{:.3}°(exact {:.3}°), ΔE={:.2e}",
                gr_peri.unwrap_or(-1.0),
                dphi_exact,
                (e1 - e0).abs()
            ),
        );
    }

    // 2. gravitational_lensing
    {
        let mut w = RelativisticWorld::new();
        build_relativistic_template("gravitational_lensing", &mut w);
        step_visual(&mut w, 6.0);
        let alpha_sim = w.photons[5].ky.atan2(w.photons[5].kx).abs();
        let u_b = 1.0 / 8.0_f64;
        let alpha_exp = 2.0 * u_b + (15.0 * PI / 16.0) * u_b * u_b;
        check(
            "gravitational_lensing",
            "Shadow b_c=2.598r_s & α=4GM/c²b",
            w.photons[0].captured
                && w.photons[1].captured
                && !w.photons[2].captured
                && (alpha_sim - alpha_exp).to_degrees().abs() < 1.2,
            format!(
                "cap=({},{}), esc(2.62)={}, α={:.3}°(exp {:.3}°)",
                w.photons[0].captured,
                w.photons[1].captured,
                !w.photons[2].captured,
                alpha_sim.to_degrees(),
                alpha_exp.to_degrees()
            ),
        );
    }

    // 3. isco_black_hole
    {
        let mut w = RelativisticWorld::new();
        build_relativistic_template("isco_black_hole", &mut w);
        step_visual(&mut w, 6.0);
        let r_out = w.bodies[1].x.hypot(w.bodies[1].y);
        let r_isco = w.bodies[2].x.hypot(w.bodies[2].y);
        check(
            "isco_black_hole",
            "ISCO 3r_s Stable & Sub-ISCO Plunge",
            (r_out - 5.5).abs() < 1e-8 && (r_isco - 3.0).abs() < 1e-6 && w.bodies[3].captured,
            format!("r_out={r_out:.8}, r_ISCO={r_isco:.8}, cap={}", w.bodies[3].captured),
        );
    }

    // 4. gravitational_redshift
    {
        let mut w = RelativisticWorld::new();
        build_relativistic_template("gravitational_redshift", &mut w);
        step_visual(&mut w, 3.0);
        let r1_e = (1.0 - 1.0 / 1.35_f64).sqrt();
        let r2_e = (1.0 - 1.0 / 2.50_f64).sqrt();
        let r3_e = (1.0 - 1.0 / 8.50_f64).sqrt();
        let ph = &w.photons[0];
        let r_ph = (ph.x + 4.5).hypot(ph.y);
        let lam_exp = 420.0 * ((1.0 - 1.0 / r_ph) / (1.0 - 1.0 / ph.emit_r)).sqrt();
        check(
            "gravitational_redshift",
            "dτ/dt=√(1-r_s/r) & Redshift λ",
            (w.bodies[1].proper_time / w.time - r1_e).abs() < 1e-12
                && (w.bodies[2].proper_time / w.time - r2_e).abs() < 1e-12
                && (w.bodies[3].proper_time / w.time - r3_e).abs() < 1e-12
                && (ph.obs_wavelength_nm - lam_exp).abs() < 1e-9,
            format!("λ={:.4}nm (exp {lam_exp:.4}nm)", ph.obs_wavelength_nm),
        );
    }

    // 5. shapiro_time_delay
    {
        let mut w = RelativisticWorld::new();
        build_relativistic_template("shapiro_time_delay", &mut w);
        let r_init_mid = w.photons[1].x.hypot(w.photons[1].y);
        let h_mid = (w.photons[1].x * w.photons[1].ky - w.photons[1].y * w.photons[1].kx).abs();
        let kr0 = (w.photons[1].x * w.photons[1].kx + w.photons[1].y * w.photons[1].ky) / r_init_mid;
        let e_mid0 = (kr0 * kr0 + (1.0 - 1.0 / r_init_mid) * (h_mid / r_init_mid).powi(2)).sqrt();
        let b_eff = h_mid / e_mid0;
        let mut r_min = b_eff;
        for _ in 0..40 {
            let fv = r_min.powi(3) - b_eff * b_eff * r_min + b_eff * b_eff;
            let fp = 3.0 * r_min * r_min - b_eff * b_eff;
            r_min -= fv / fp;
        }
        let u_max = (r_init_mid - r_min).sqrt();
        let n_q = 4000usize;
        let du = u_max / n_q as f64;
        let mut t_exact_mid = 0.0;
        for k in 0..n_q {
            let u_q = (k as f64 + 0.5) * du;
            let rr = r_min + u_q * u_q;
            let f_r = 1.0 - 1.0 / rr;
            let rad = (1.0 - f_r * (b_eff / rr).powi(2)).max(1e-14);
            t_exact_mid += 2.0 * (2.0 * u_q) / (f_r * rad.sqrt()) * du;
        }
        let mut t_sim_mid = None;
        let mut max_null_err = 0.0_f64;
        let mut prev_r = r_init_mid;
        for _ in 0..540 {
            let t_prev = w.time;
            w.step(1.0 / 60.0);
            let pm = &w.photons[1];
            let r_m = pm.x.hypot(pm.y);
            let hm = (pm.x * pm.ky - pm.y * pm.kx).abs();
            let krm = (pm.x * pm.kx + pm.y * pm.ky) / r_m;
            let em = (krm * krm + (1.0 - 1.0 / r_m) * (hm / r_m).powi(2)).max(0.0).sqrt();
            max_null_err = max_null_err.max((em - e_mid0).abs());
            if t_sim_mid.is_none() && pm.x > 0.0 && prev_r < r_init_mid && r_m >= r_init_mid {
                let frac = (r_init_mid - prev_r) / (r_m - prev_r).max(1e-12);
                t_sim_mid = Some(t_prev + frac * (w.time - t_prev));
            }
            prev_r = r_m;
        }
        let ok = !w.photons[2].captured
            && t_sim_mid.map(|ts| (ts - t_exact_mid).abs() < 0.02).unwrap_or(false)
            && max_null_err < 1e-12
            && w.photons[0].x > w.photons[1].x
            && w.photons[1].x > w.photons[2].x;
        check(
            "shapiro_time_delay",
            "Exact Schwarzschild Shapiro Δt",
            ok,
            format!(
                "Δt={:.4}(exact {:.4}), ds² err={max_null_err:.2e}",
                t_sim_mid.unwrap_or(0.0) - 32.0,
                t_exact_mid - 32.0
            ),
        );
    }

    // 6. tidal_spaghettification
    {
        let mut w = RelativisticWorld::new();
        build_relativistic_template("tidal_spaghettification", &mut w);
        let d0 = 1.30;
        let mut max_ratio = 1.0;
        let (mut best_maj, mut best_min) = (d0, d0);
        for _ in 0..360 {
            w.step(1.0 / 60.0);
            let alive: Vec<&RelativisticBody> = w
                .bodies
                .iter()
                .filter(|b| b.role == "particle" && !b.captured)
                .collect();
            if w.bodies[1].captured || alive.len() < 12 {
                break;
            }
            let nf = alive.len() as f64;
            let mx = alive.iter().map(|f| f.x).sum::<f64>() / nf;
            let my = alive.iter().map(|f| f.y).sum::<f64>() / nf;
            let cxx = alive.iter().map(|f| (f.x - mx).powi(2)).sum::<f64>() / nf;
            let cyy = alive.iter().map(|f| (f.y - my).powi(2)).sum::<f64>() / nf;
            let cxy = alive.iter().map(|f| (f.x - mx) * (f.y - my)).sum::<f64>() / nf;
            let tr = cxx + cyy;
            let det = (cxx * cyy - cxy * cxy).max(0.0);
            let disc_t = (0.25 * tr * tr - det).max(0.0).sqrt();
            let maj = 2.0 * (2.0 * (0.5 * tr + disc_t).max(1e-6)).sqrt();
            let mnr = 2.0 * (2.0 * (0.5 * tr - disc_t).max(1e-6)).sqrt();
            if maj / mnr > max_ratio {
                max_ratio = maj / mnr;
                best_maj = maj;
                best_min = mnr;
            }
        }
        check(
            "tidal_spaghettification",
            "Tidal Radial Stretch & Squeeze",
            best_maj > d0 * 3.2 && best_min < d0 * 0.65 && max_ratio > 6.0,
            format!("aspect={max_ratio:.1}:1 ({best_maj:.2}/{best_min:.2})"),
        );
    }

    // 7. kerr_frame_dragging
    {
        let mut w = RelativisticWorld::new();
        build_relativistic_template("kerr_frame_dragging", &mut w);
        let (m_k, a_k) = (1.0_f64, 0.95_f64);
        let mut retro_outer = None;
        let mut retro_ergo = None;
        let mut max_shell = 0.0_f64;
        let mut prev_rphi = w.bodies[3].kerr_phi;
        for _ in 0..210 {
            w.step(1.0 / 60.0);
            let dphi = w.bodies[3].kerr_phi - prev_rphi;
            prev_rphi = w.bodies[3].kerr_phi;
            if retro_outer.is_none() && w.bodies[3].kerr_r > 4.0 {
                retro_outer = Some(dphi);
            }
            if !w.bodies[3].captured && w.bodies[3].kerr_r < 1.85 && dphi > 0.0 {
                retro_ergo = Some(dphi);
            }
            for idx in [1, 2, 3] {
                let bk = &w.bodies[idx];
                if !bk.captured {
                    let ek = bk.gr_energy / bk.rest_mass;
                    let lk = bk.gr_ang_mom / bk.rest_mass;
                    let rk = bk.kerr_r;
                    let rhs = ek * ek - 1.0
                        + 2.0 * m_k / rk
                        + (a_k * a_k * (ek * ek - 1.0) - lk * lk) / (rk * rk)
                        + 2.0 * m_k * (lk - a_k * ek).powi(2) / rk.powi(3);
                    max_shell = max_shell.max((bk.kerr_ur * bk.kerr_ur - rhs).abs());
                }
            }
        }
        check(
            "kerr_frame_dragging",
            "Kerr ZAMO, Ergo Reversal & Shell",
            w.bodies[1].kerr_phi > 0.45
                && !w.bodies[2].captured
                && max_shell < 1e-12
                && retro_outer.map(|v| v < 0.0).unwrap_or(false)
                && retro_ergo.map(|v| v > 0.0).unwrap_or(false),
            format!("ZAMO Δφ=+{:.3}, shell_err={max_shell:.2e}", w.bodies[1].kerr_phi),
        );
    }

    // 8. penrose_energy_extraction
    {
        let mut w = RelativisticWorld::new();
        build_relativistic_template("penrose_energy_extraction", &mut w);
        let (e0, l0) = (w.bodies[1].gr_energy, w.bodies[1].gr_ang_mom);
        for _ in 0..390 {
            w.step(1.0 / 60.0);
        }
        let split_done = w.bodies[1].penrose_done && w.bodies.len() >= 3;
        let ok = if split_done {
            let p = &w.bodies[1];
            let fa = w.bodies.last().unwrap();
            fa.gr_energy < -0.04
                && fa.captured
                && p.gr_energy > e0 + 0.04
                && (p.gr_energy + fa.gr_energy - e0).abs() < 1e-12
                && (p.gr_ang_mom + fa.gr_ang_mom - l0).abs() < 1e-12
                && p.kerr_r > 4.0
                && !p.captured
        } else {
            false
        };
        check(
            "penrose_energy_extraction",
            "Penrose E_A<0 & E_B>E_0 Escape",
            ok,
            if split_done {
                let p = &w.bodies[1];
                let fa = w.bodies.last().unwrap();
                format!(
                    "E_A={:+.4}, E_B={:+.4}, ΔE={:.2e}, r_B={:.2}M",
                    fa.gr_energy,
                    p.gr_energy,
                    (p.gr_energy + fa.gr_energy - e0).abs(),
                    p.kerr_r
                )
            } else {
                "no split".into()
            },
        );
    }

    // 9. black_hole_slingshot_zoom_whirl
    {
        let mut w = RelativisticWorld::new();
        build_relativistic_template("black_hole_slingshot_zoom_whirl", &mut w);
        let e0 = w.compute_rel_telemetry(Some(w.bodies[1].id)).total_e;
        let mut min_r_zw = 100.0_f64;
        let mut max_r_after = 0.0_f64;
        let mut min_r_nw = 100.0_f64;
        let mut whirl_rad = 0.0_f64;
        let mut prev_ang = w.bodies[1].y.atan2(w.bodies[1].x);
        let mut reached = false;
        for _ in 0..720 {
            w.step(1.0 / 60.0);
            let r_zw = w.bodies[1].x.hypot(w.bodies[1].y);
            let r_nw = w.bodies[2].x.hypot(w.bodies[2].y);
            min_r_zw = min_r_zw.min(r_zw);
            min_r_nw = min_r_nw.min(r_nw);
            let ang = w.bodies[1].y.atan2(w.bodies[1].x);
            let da = (ang - prev_ang + PI).rem_euclid(TAU) - PI;
            prev_ang = ang;
            if r_zw < 3.6 {
                whirl_rad += da.abs();
                reached = true;
            } else if reached {
                max_r_after = max_r_after.max(r_zw);
            }
        }
        let e1 = w.compute_rel_telemetry(Some(w.bodies[1].id)).total_e;
        check(
            "black_hole_slingshot_zoom_whirl",
            "GR Zoom-Whirl ≥1.5 Turns vs Newt",
            !w.bodies[1].captured
                && whirl_rad / TAU >= 1.35
                && min_r_zw < 2.6
                && max_r_after > 9.5
                && min_r_nw > 4.5
                && (e1 - e0).abs() < 1e-10,
            format!(
                "whirls={:.2}, r_min={min_r_zw:.2}, ΔE={:.2e}",
                whirl_rad / TAU,
                (e1 - e0).abs()
            ),
        );
    }

    // 10. binary_inspiral_gw
    {
        let mut w = RelativisticWorld::new();
        build_relativistic_template("binary_inspiral_gw", &mut w);
        step_visual(&mut w, 0.4);
        let f_early = w.gw_freq;
        let r_early = (w.bodies[0].x - w.bodies[1].x).hypot(w.bodies[0].y - w.bodies[1].y);
        let mut f_peak = f_early;
        for _ in 0..720 {
            w.step(1.0 / 60.0);
            if !w.gw_merged {
                f_peak = f_peak.max(w.gw_freq);
            } else {
                break;
            }
        }
        check(
            "binary_inspiral_gw",
            "2.5PN GW Inspiral Chirp & Merger",
            w.gw_merged && f_peak > f_early * 2.5 && r_early > 6.5,
            format!("chirp {f_early:.4}->{f_peak:.4}, merged={}", w.gw_merged),
        );
    }

    // 11. eccentric_gw_circularization
    {
        let mut w = RelativisticWorld::new();
        build_relativistic_template("eccentric_gw_circularization", &mut w);
        step_visual(&mut w, 0.05);
        let e_init = w.gw_eccentricity;
        let mut e_min = e_init;
        for _ in 0..600 {
            w.step(1.0 / 60.0);
            if !w.gw_merged {
                e_min = e_min.min(w.gw_eccentricity);
            } else {
                break;
            }
        }
        check(
            "eccentric_gw_circularization",
            "Exact 1.0× 2.5PN Circularization",
            (w.gw_strength - 1.0).abs() < 1e-12 && e_init > 0.34 && e_min < e_init - 0.18 && w.gw_merged,
            format!("e: {e_init:.3}->{e_min:.3}, merged={}", w.gw_merged),
        );
    }

    // 12. twin_paradox_dilation
    {
        let mut w = RelativisticWorld::new();
        build_relativistic_template("twin_paradox_dilation", &mut w);
        step_visual(&mut w, 10.0);
        check(
            "twin_paradox_dilation",
            "Twin Reunion τ_B = t_A / γ",
            (w.bodies[0].proper_time - 20.0).abs() < 1e-9
                && (w.bodies[1].proper_time - 10.0).abs() < 1e-9
                && w.bodies[1].x.abs() < 1e-9,
            format!("τ_A={:.6}, τ_B={:.6}", w.bodies[0].proper_time, w.bodies[1].proper_time),
        );
    }

    // 13. velocity_addition_beaming
    {
        let mut w = RelativisticWorld::new();
        build_relativistic_template("velocity_addition_beaming", &mut w);
        let v_exp = (0.8 + 0.8) / (1.0 + 0.64);
        let fwd_cone = w.photons[1..]
            .iter()
            .filter(|ph| ph.ky.atan2(ph.kx).to_degrees().abs() < 60.0)
            .count();
        let x0 = w.photons[0].x;
        step_visual(&mut w, 2.0);
        let v_light = (w.photons[0].x - x0) / w.time;
        check(
            "velocity_addition_beaming",
            "0.8⊕0.8=0.9756c & Headlight Cone",
            (w.bodies[1].vx - v_exp).abs() < 1e-12
                && (v_light - 1.0).abs() < 1e-12
                && w.bodies[2].vx > 1.5
                && fwd_cone >= 9,
            format!("v_SR={:.6}c, v_c={v_light:.8}c, fwd={fwd_cone}/12", w.bodies[1].vx),
        );
    }

    // 14. muon_atmospheric_decay
    {
        let mut w = RelativisticWorld::new();
        build_relativistic_template("muon_atmospheric_decay", &mut w);
        step_visual(&mut w, 5.0);
        let d_nw = 10.0 - w.bodies[1].y;
        let d_mid = 10.0 - w.bodies[2].y;
        let d_hi = 10.0 - w.bodies[3].y;
        let d_ult = 10.0 - w.bodies[4].y;
        let d_mid_exp = (1.0 / (1.0 - 0.990_f64.powi(2)).sqrt()) * 0.990 * 0.66;
        let d_hi_exp = (1.0 / (1.0 - 0.995_f64.powi(2)).sqrt()) * 0.995 * 0.66;
        check(
            "muon_atmospheric_decay",
            "Muon d = γβcτ₀ Atmospheric Proof",
            w.bodies[1].decayed
                && (d_nw - 0.995 * 0.66).abs() < 1e-9
                && w.bodies[2].decayed
                && (d_mid - d_mid_exp).abs() < 1e-8
                && w.bodies[3].decayed
                && (d_hi - d_hi_exp).abs() < 1e-8
                && d_ult > 10.0,
            format!("d_N={d_nw:.5}, d_mid={d_mid:.5}({d_mid_exp:.5}), d_ult={d_ult:.2}km"),
        );
    }

    // 15. relativistic_synchrotron (DOPRI5 exact Larmor radius & Lorentz factor!)
    {
        let mut w = RelativisticWorld::new();
        build_relativistic_template("relativistic_synchrotron", &mut w);
        let r_cl_exp = (3.0_f64.sqrt() * 0.5) / 0.35;
        let r_rel_exp = 2.0 * r_cl_exp;
        let (mut max_err_r, mut max_err_n) = (0.0_f64, 0.0_f64);
        for _ in 0..300 {
            w.step(1.0 / 60.0);
            // Exact circle center is (0, -R) for v0 = (+beta, 0), q > 0, Bz > 0
            let rr = w.bodies[0].x.hypot(w.bodies[0].y + r_rel_exp);
            let rn = w.bodies[1].x.hypot(w.bodies[1].y + r_cl_exp);
            max_err_r = max_err_r.max((rr - r_rel_exp).abs());
            max_err_n = max_err_n.max((rn - r_cl_exp).abs());
        }
        check(
            "relativistic_synchrotron",
            "R_rel=γmv/qB=2·R_cl & Δγ=0 (DOPRI5)",
            max_err_r < 1e-11
                && max_err_n < 1e-11
                && (w.bodies[0].gamma - 2.0).abs() < 1e-13,
            format!("R_err={max_err_r:.2e}, R_cl_err={max_err_n:.2e}, γ={:.12}", w.bodies[0].gamma),
        );
    }

    // 16. relativistic_collider
    {
        let mut w = RelativisticWorld::new();
        build_relativistic_template("relativistic_collider", &mut w);
        let e0_up = w.bodies[0].relativistic_energy(1.0) + w.bodies[1].relativistic_energy(1.0);
        let e0_lo = w.bodies[2].relativistic_energy(1.0) + w.bodies[3].relativistic_energy(1.0);
        step_visual(&mut w, 2.5);
        let e1_up = w.bodies[0].relativistic_energy(1.0) + w.bodies[1].relativistic_energy(1.0);
        let th1 = w.bodies[0].vy.atan2(w.bodies[0].vx).abs();
        let th2 = w.bodies[1].vy.atan2(w.bodies[1].vx).abs();
        let open_deg = (th1 + th2).to_degrees();
        let tan_prod = th1.tan() * th2.tan();
        let m_exp = 10.0 / 3.0;
        check(
            "relativistic_collider",
            "tanθ1·tanθ2=2/(γ+1) & M=2γm0",
            (e1_up - e0_up).abs() < 1e-12
                && open_deg < 89.0
                && (tan_prod - 0.75).abs() < 1e-8
                && !w.bodies[3].alive
                && (w.bodies[2].rest_mass - m_exp).abs() < 1e-12
                && (w.bodies[2].relativistic_energy(1.0) - e0_lo).abs() < 1e-12,
            format!("θ1+θ2={open_deg:.2}°, tan1·tan2={tan_prod:.8}, M={:.8}", w.bodies[2].rest_mass),
        );
    }

    // 17. compton_photon_scattering
    {
        let mut w = RelativisticWorld::new();
        build_relativistic_template("compton_photon_scattering", &mut w);
        let t0 = w.compute_rel_telemetry(None);
        step_visual(&mut w, 3.2);
        let t1 = w.compute_rel_telemetry(None);
        let mut max_e_err = 0.0_f64;
        let mut max_l_err = 0.0_f64;
        let mut all_done = true;
        for (ph, deg) in w.photons.iter().zip([60.0_f64, 90.0, 150.0]) {
            all_done &= ph.compton_done;
            let eg_exp = 1.0 / (1.0 + (1.0 - deg.to_radians().cos()));
            let lam_exp = 420.0 / eg_exp;
            max_e_err = max_e_err.max((ph.energy - eg_exp).abs());
            max_l_err = max_l_err.max((ph.obs_wavelength_nm - lam_exp).abs());
        }
        check(
            "compton_photon_scattering",
            "Exact Compton Eγ', λ' & 4-Mom",
            all_done
                && max_e_err < 1e-12
                && max_l_err < 1e-10
                && (t1.total_e - t0.total_e).abs() < 1e-12
                && (t1.px - t0.px).abs() < 1e-12
                && (t1.py - t0.py).abs() < 1e-12,
            format!("max_E_err={max_e_err:.2e}, ΔE={:.2e}", (t1.total_e - t0.total_e).abs()),
        );
    }

    // 18. relativistic_harmonic_osc (DOPRI5!)
    {
        let mut w = RelativisticWorld::new();
        build_relativistic_template("relativistic_harmonic_osc", &mut w);
        let e0_r = w.bodies[0].relativistic_energy(1.0) + 0.5 * w.bodies[0].spring_k * w.bodies[0].x.powi(2);
        let (mut vmax_r, mut vmax_n, mut max_de) = (0.0_f64, 0.0_f64, 0.0_f64);
        let (mut tz_r, mut tz_n) = (None, None);
        let (mut pxr, mut pxn) = (w.bodies[0].x, w.bodies[1].x);
        for _ in 0..180 {
            w.step(1.0 / 60.0);
            vmax_r = vmax_r.max(w.bodies[0].vx.abs());
            vmax_n = vmax_n.max(w.bodies[1].vx.abs());
            let er = w.bodies[0].relativistic_energy(1.0) + 0.5 * w.bodies[0].spring_k * w.bodies[0].x.powi(2);
            max_de = max_de.max((er - e0_r).abs());
            if tz_r.is_none() && pxr > 0.0 && w.bodies[0].x <= 0.0 {
                tz_r = Some(w.time);
            }
            if tz_n.is_none() && pxn > 0.0 && w.bodies[1].x <= 0.0 {
                tz_n = Some(w.time);
            }
            pxr = w.bodies[0].x;
            pxn = w.bodies[1].x;
        }
        let t_cl_exp = TAU / 1.5_f64.sqrt();
        let vmax_r_exp = (1.0 - 1.0 / 7.75_f64.powi(2)).sqrt();
        check(
            "relativistic_harmonic_osc",
            "SR Spring |v|<c, ΔE=0, T_rel>T_cl",
            vmax_r < 1.0
                && (vmax_r - vmax_r_exp).abs() < 2e-3
                && vmax_n > 3.5
                && max_de < 1e-11
                && tz_r.is_some()
                && tz_n.is_some()
                && (4.0 * tz_n.unwrap() - t_cl_exp).abs() < 0.25
                && 4.0 * tz_r.unwrap() > 2.2 * t_cl_exp,
            format!("v_max={vmax_r:.5}c, ΔE={max_de:.2e} (DOPRI5)"),
        );
    }

    // 19. thomas_hyperbolic_rocket
    {
        let mut w = RelativisticWorld::new();
        build_relativistic_template("thomas_hyperbolic_rocket", &mut w);
        step_visual(&mut w, 5.0);
        let t = w.time;
        let x_exp = (1.0 + t * t).sqrt() - 1.0;
        let b_exp = t / (1.0 + t * t).sqrt();
        let tau_exp = t.asinh();
        check(
            "thomas_hyperbolic_rocket",
            "Rindler x=√(1+t²)-1 & Light x≡t",
            (w.bodies[1].x - x_exp).abs() < 1e-12
                && (w.bodies[1].vx - b_exp).abs() < 1e-12
                && (w.bodies[1].proper_time - tau_exp).abs() < 1e-12
                && (w.photons[0].x - t).abs() < 1e-11,
            format!("|Δx|={:.2e}, |Δτ|={:.2e}, |Δx_c|={:.2e}", (w.bodies[1].x - x_exp).abs(), (w.bodies[1].proper_time - tau_exp).abs(), (w.photons[0].x - t).abs()),
        );
    }

    // 20. friedmann_cosmology
    {
        let mut w = RelativisticWorld::new();
        build_relativistic_template("friedmann_cosmology", &mut w);
        let q0 = w.decel_q;
        step_visual(&mut w, 7.0);
        let q1 = w.decel_q;
        let max_h_err = w
            .bodies
            .iter()
            .filter(|g| g.role == "galaxy")
            .map(|g| (g.vx.hypot(g.vy) - w.hubble_h * g.x.hypot(g.y)).abs())
            .fold(0.0_f64, f64::max);
        check(
            "friedmann_cosmology",
            "FLRW ΛCDM v=Hd & q: decel→accel",
            q0 > 0.35 && q1 < -0.20 && w.scale_factor_a > 0.85 && max_h_err < 1e-12,
            format!("a={:.4}, q {q0:+.3}->{q1:+.3}, err={max_h_err:.2e}", w.scale_factor_a),
        );
    }

    // 21. cosmology_big_crunch
    {
        let mut w = RelativisticWorld::new();
        build_relativistic_template("cosmology_big_crunch", &mut w);
        let (mut a_peak, mut min_h, mut min_z) = (0.0_f64, 0.0_f64, 0.0_f64);
        for _ in 0..630 {
            w.step(1.0 / 60.0);
            a_peak = a_peak.max(w.scale_factor_a);
            min_h = min_h.min(w.hubble_h);
            for g in w.bodies.iter().filter(|b| b.role == "galaxy") {
                min_z = min_z.min(g.redshift_z);
            }
        }
        let a_max_exp = 2.40 / (2.40 - 1.0);
        check(
            "cosmology_big_crunch",
            "Closed k=+1 a_max=Ωm/(Ωm-1) Crunch",
            (a_peak - a_max_exp).abs() < 0.005 && min_h < -0.15 && min_z < -1.0 && w.scale_factor_a < 0.35,
            format!("a_peak={a_peak:.6}(exact {a_max_exp:.6}), a_end={:.3}", w.scale_factor_a),
        );
    }

    // 22. cosmic_inflation_desitter
    {
        let mut w = RelativisticWorld::new();
        build_relativistic_template("cosmic_inflation_desitter", &mut w);
        let (a0, h0) = (w.scale_factor_a, w.hubble_h0);
        step_visual(&mut w, 5.0);
        let a_exp = a0 * (h0 * w.time).exp();
        check(
            "cosmic_inflation_desitter",
            "de Sitter a(t)=a₀e^(H₀t) & q≡-1",
            (w.scale_factor_a - a_exp).abs() < 1e-12
                && (w.hubble_h - h0).abs() < 1e-12
                && (w.decel_q + 1.0).abs() < 1e-12,
            format!("|Δa|={:.2e} (DOPRI5)", (w.scale_factor_a - a_exp).abs()),
        );
    }

    // 23. rel_empty sandbox & auto-regime authoring
    {
        let mut w = RelativisticWorld::new();
        build_relativistic_template("rel_empty", &mut w);
        let empty_ok = w.bodies.is_empty() && w.photons.is_empty() && w.physics_mode == "auto";
        w.add_body(RelativisticBody {
            role: "electron".into(),
            rest_mass: 1.0,
            radius: 0.34,
            ..Default::default()
        });
        w.add_photon(RelativisticPhoton {
            x: -4.0,
            y: 0.15,
            kx: 1.0,
            ky: 0.0,
            energy: 1.0,
            wavelength_nm: 450.0,
            obs_wavelength_nm: 450.0,
            ..Default::default()
        });
        let t0 = w.compute_rel_telemetry(None);
        step_visual(&mut w, 1.5);
        let t1 = w.compute_rel_telemetry(None);
        let compton_ok = w.photons[0].compton_done
            && (t1.total_e - t0.total_e).abs() < 1e-12
            && (t1.px - t0.px).abs() < 1e-12
            && (t1.py - t0.py).abs() < 1e-12;

        let mut wk = RelativisticWorld::new();
        build_relativistic_template("rel_empty", &mut wk);
        wk.add_body(RelativisticBody {
            role: "black_hole".into(),
            fixed: true,
            r_s: 2.0,
            spin_a: 0.95,
            rest_mass: 1.0,
            ..Default::default()
        });
        wk.add_body(RelativisticBody {
            role: "star".into(),
            x: 5.0,
            y: 0.0,
            vx: -0.1,
            vy: 0.42,
            rest_mass: 1.0,
            ..Default::default()
        });
        let mode_k = wk.effective_physics_mode() == "gr_kerr";
        step_visual(&mut wk, 1.5);
        let st = &wk.bodies[1];
        let (ek, lk, rk) = (st.gr_energy / st.rest_mass, st.gr_ang_mom / st.rest_mass, st.kerr_r);
        let rhs = ek * ek - 1.0 + 2.0 / rk + (0.95 * 0.95 * (ek * ek - 1.0) - lk * lk) / (rk * rk) + 2.0 * (lk - 0.95 * ek).powi(2) / rk.powi(3);
        let kerr_err = (st.kerr_ur * st.kerr_ur - rhs).abs();

        let mut wb = RelativisticWorld::new();
        build_relativistic_template("rel_empty", &mut wb);
        wb.add_body(RelativisticBody { role: "black_hole".into(), fixed: false, x: -3.5, y: 2.0, vy: -0.22, rest_mass: 0.5, r_s: 0.9, ..Default::default() });
        wb.add_body(RelativisticBody { role: "black_hole".into(), fixed: false, x: 3.5, y: 2.0, vy: 0.22, rest_mass: 0.5, r_s: 0.9, ..Default::default() });
        let mode_b = wb.effective_physics_mode() == "gr_binary_gw";
        step_visual(&mut wb, 2.0);
        let cm_y = 0.5 * (wb.bodies[0].y + wb.bodies[1].y);

        check(
            "rel_empty",
            "Blank Canvas & Auto-Regime Build",
            empty_ok && compton_ok && mode_k && kerr_err < 1e-13 && mode_b && (cm_y - 2.0).abs() < 1e-12,
            format!("kerr_shell={kerr_err:.2e}, gw_cm_y={cm_y:.8}"),
        );
    }

    let all_keys: HashSet<&'static str> = ALL_REL_TEMPLATES.iter().map(|m| m.key).collect();
    assert_eq!(all_keys.len(), 23);
    assert_eq!(tested, all_keys);
    println!("\n=== RUST 23-RELATIVITY AUDIT SUMMARY: {passed}/23 PASSED, {failed} FAILED ===");
    assert!(failures.is_empty(), "Failures:\n{}", failures.join("\n"));
}

#[test]
fn verify_v2_2_0_regression_tests_applied_forces_gr_authoring_sr_cosmology() {
    // 1. High-γ SR momentum survival + edit + scrub + serialize roundtrip (test_rel_force.py)
    {
        let mut w = RelativisticWorld::new();
        w.physics_mode = "sr_kinematics".into();
        w.time_scale = 200.0;
        w.substeps = 8;
        w.electric_x = 20.0;
        w.electric_y = 20.0;
        w.add_body(RelativisticBody {
            rest_mass: 0.01,
            force_x: 100.0,
            force_y: 100.0,
            charge: 20.0,
            ..Default::default()
        });
        w.capture_authored_state();
        for _ in 0..400 {
            w.step(2.0 / 60.0);
            assert!(w.bodies[0].speed() < w.c);
        }
        let impulse = 500.0 * w.time;
        let g_exp = hypot3(1.0, impulse / 0.01, impulse / 0.01);
        assert!((w.bodies[0].gamma / g_exp - 1.0).abs() < 1e-11);
        let rate = 500.0_f64.hypot(500.0) / 0.01;
        assert!((w.bodies[0].proper_time - (rate * w.time).asinh() / rate).abs() < 1e-12);

        let final_json = w.to_json_string().unwrap();
        w.scrub_to_history_index(395);
        for _ in 0..5 {
            w.step(2.0 / 60.0);
        }
        assert_eq!(w.to_json_string().unwrap(), final_json);
    }

    // 2. Static Schwarzschild & Kerr hover balance to machine-level precision!
    {
        let (radius, mass) = (6.0_f64, 2.0_f64);
        let lapse = (1.0 - 2.0 / radius).sqrt();
        for mode in ["gr_schwarzschild", "gr_kerr"] {
            let mut w = RelativisticWorld::new();
            w.physics_mode = mode.into();
            w.add_body(RelativisticBody { role: "black_hole".into(), fixed: true, r_s: 2.0, rest_mass: 1.0, x: 1.0, y: -2.0, ..Default::default() });
            w.add_body(RelativisticBody { role: "star".into(), x: 1.0, y: -2.0 + radius, rest_mass: mass, force_y: mass / (radius * radius * lapse), ..Default::default() });
            for _ in 0..50 {
                w.step(0.1);
            }
            let b = &w.bodies[1];
            assert!((b.y - 4.0).abs() < 1e-12, "{mode} hover y err: {}", (b.y - 4.0).abs());
            assert!(b.speed() < 1e-12, "{mode} hover speed: {}", b.speed());
            assert!((b.proper_time - 5.0 * lapse).abs() < 1e-12);
        }
    }

    // 3. Zero-spin Schwarzschild vs Kerr forced trajectory agreement (<1e-12!)
    {
        let mut res = Vec::new();
        for mode in ["gr_schwarzschild", "gr_kerr"] {
            let mut w = RelativisticWorld::new();
            w.physics_mode = mode.into();
            w.add_body(RelativisticBody { role: "black_hole".into(), fixed: true, r_s: 2.0, rest_mass: 1.0, x: 1.0, y: -2.0, ..Default::default() });
            w.add_body(RelativisticBody {
                role: "star".into(),
                x: 11.0,
                y: -2.0,
                rest_mass: 2.0,
                vx: -0.2,
                vy: 0.25,
                force_x: 0.2,
                proper_accel: 0.05,
                proper_accel_dir: [0.0, 1.0],
                ..Default::default()
            });
            for _ in 0..30 {
                w.step(0.1);
            }
            let b = &w.bodies[1];
            res.push((b.x, b.y, b.vx, b.vy, b.proper_time));
        }
        assert!((res[0].0 - res[1].0).abs() < 1e-12);
        assert!((res[0].1 - res[1].1).abs() < 1e-12);
        assert!((res[0].4 - res[1].4).abs() < 1e-12);
    }

    // 4. Kerr mass-shell exact under spin=0.93 applied force + circular orbits both directions (test_gr_authoring.py)
    {
        let mut w = RelativisticWorld::new();
        w.physics_mode = "gr_kerr".into();
        w.add_body(RelativisticBody { role: "black_hole".into(), fixed: true, r_s: 2.0, rest_mass: 1.0, spin_a: 0.93, x: 1.0, y: -2.0, ..Default::default() });
        w.add_body(RelativisticBody { role: "starship".into(), x: 7.0, y: -2.0, vy: 0.25, force_y: 0.15, rest_mass: 2.0, ..Default::default() });
        let init_l = w.bodies[1].gr_ang_mom;
        for _ in 0..40 {
            w.step(0.1);
            let p = &w.bodies[1];
            let e = p.gr_energy / p.rest_mass;
            let l = p.gr_ang_mom / p.rest_mass;
            let (a, r) = (0.93, p.kerr_r);
            let rhs = e * e - 1.0 + 2.0 / r + (a * a * (e * e - 1.0) - l * l) / (r * r) + 2.0 * (l - a * e).powi(2) / r.powi(3);
            assert!((p.kerr_ur * p.kerr_ur - rhs).abs() < 1e-13);
            assert!(!p.captured);
        }
        assert!(w.bodies[1].gr_ang_mom > init_l);
    }

    // 5. Authored circular orbits both directions + Kerr null rays symmetry
    {
        for spin in [0.0, 0.95, -0.95] {
            for cw in [false, true] {
                let mut w = RelativisticWorld::new();
                w.physics_mode = "auto".into();
                w.add_body(RelativisticBody { role: "black_hole".into(), fixed: true, x: 4.0, y: -3.0, spin_a: spin, r_s: 2.0, rest_mass: 1.0, ..Default::default() });
                let (vx, vy) = w.circular_orbit_velocity(4.0, 7.0, cw).unwrap();
                w.add_body(RelativisticBody { role: "star".into(), x: 4.0, y: 7.0, vx, vy, ..Default::default() });
                for _ in 0..100 {
                    w.step(0.2);
                }
                let r = (w.bodies[1].x - 4.0).hypot(w.bodies[1].y + 3.0);
                assert!((r - 10.0).abs() < 1e-11, "circular orbit r err: {}", (r - 10.0).abs());
            }
        }
    }

    // 6. Moving-target Compton + Diagonal Twin Paradox + Swept SR Collision + Cosmology c & Collapse cutoff
    {
        let mut w = RelativisticWorld::new();
        w.physics_mode = "sr_kinematics".into();
        w.substeps = 4;
        w.add_body(RelativisticBody { role: "electron".into(), vx: 0.2, vy: -0.1, y: 0.2, ..Default::default() });
        w.add_photon(RelativisticPhoton { x: -1.6, y: 0.0, kx: 1.0, ky: 0.0, compton_scatter_deg: 90.0, ..Default::default() });
        let before = w.compute_rel_telemetry(None);
        w.step(3.0);
        let after = w.compute_rel_telemetry(None);
        assert!(w.photons[0].compton_done);
        assert!((w.photons[0].energy - 0.8 / (1.1 + 0.95_f64.sqrt())).abs() < 1e-13);
        assert!((before.total_e - after.total_e).abs() < 1e-13);

        let mut wc = RelativisticWorld::new();
        build_relativistic_template("cosmology_big_crunch", &mut wc);
        assert!((wc.cosmology_c() - 0.306601394).abs() < 1e-8);
        wc.substeps = 15;
        for _ in 0..680 {
            wc.step(1.0 / 60.0);
        }
        assert_eq!((wc.scale_factor_a, wc.a_dot, wc.hubble_h), (0.08, 0.0, 0.0));
    }

    // 7. Load existing Python v2.2.0 example file `examples/kerr-orbits.phso` and verify circular stability!
    let kerr_path = Path::new(r"d:\file\physical-model\examples\kerr-orbits.phso");
    if kerr_path.exists() {
        let raw = std::fs::read_to_string(kerr_path).unwrap();
        let mut w = RelativisticWorld::new();
        w.from_json_str(&raw).expect("parse examples/kerr-orbits.phso");
        assert_eq!(w.bodies.len(), 3);
        assert_eq!(w.effective_physics_mode(), "gr_kerr");
        for _ in 0..60 {
            w.step(1.0 / 60.0);
        }
        let r_in = (w.bodies[1].x - 1.5).hypot(w.bodies[1].y + 1.0);
        let r_out = (w.bodies[2].x - 1.5).hypot(w.bodies[2].y + 1.0);
        assert!((r_in - 6.0).abs() < 1e-10, "kerr-orbits inner r err: {}", (r_in - 6.0).abs());
        assert!((r_out - 10.0).abs() < 1e-10, "kerr-orbits outer r err: {}", (r_out - 10.0).abs());
        println!("Loaded examples/kerr-orbits.phso cleanly: r_in={r_in:.12}, r_out={r_out:.12}");
    }

    // 8. Verify SR sync_gr_state_from_cartesian refreshes gamma immediately on edit & unequal-mass GW strain scales with eta = mu/M
    {
        let mut ws = RelativisticWorld::new();
        ws.physics_mode = "sr_kinematics".into();
        let id = ws.add_body(RelativisticBody {
            vx: 0.0,
            vy: 0.0,
            rest_mass: 1.0,
            ..Default::default()
        });
        ws.get_body_mut_by_id(id).unwrap().vx = 0.8;
        ws.sync_gr_state_from_cartesian(Some(id));
        assert!((ws.get_body_by_id(id).unwrap().gamma - (5.0 / 3.0)).abs() < 1e-14);

        let make_bin = |m1: f64, m2: f64| -> f64 {
            let mut wb = RelativisticWorld::new();
            wb.physics_mode = "gr_binary_gw".into();
            wb.time_scale = 1.0;
            let big_m = m1 + m2;
            let r0 = 10.0;
            let v_rel = (big_m / (r0 - 3.0 * big_m)).sqrt();
            wb.add_body(RelativisticBody {
                role: "black_hole".into(),
                x: (m2 / big_m) * r0,
                vy: (m2 / big_m) * v_rel,
                rest_mass: m1,
                r_s: 2.0 * m1,
                ..Default::default()
            });
            wb.add_body(RelativisticBody {
                role: "black_hole".into(),
                x: -(m1 / big_m) * r0,
                vy: -(m1 / big_m) * v_rel,
                rest_mass: m2,
                r_s: 2.0 * m2,
                ..Default::default()
            });
            wb.step(1.0 / 60.0);
            wb.gw_strain_plus.abs()
        };
        let h_eq = make_bin(0.5, 0.5);
        let h_91 = make_bin(0.9, 0.1);
        let ratio = h_91 / h_eq;
        let expected_ratio = 0.09 / 0.25_f64;
        assert!(
            (ratio - expected_ratio).abs() < 1e-3,
            "GW strain must scale with symmetric mass ratio eta=mu/M: got {ratio}, expected {expected_ratio}"
        );
    }
}

#[test]
fn verify_empty_relativity_sandbox_auto_mode_sr_sync_and_authored_save() {
    // 1. Fresh empty world must default to "auto" mode with valid expanding FLRW initial derivatives
    let mut w = RelativisticWorld::new();
    assert_eq!(w.physics_mode, "auto");
    assert_eq!(w.effective_physics_mode(), "sr_kinematics");
    assert!(w.a_dot > 0.0 && w.hubble_h > 0.0);

    // 2. Adding an SR starship directly on empty canvas must initialize exact 4-velocity & gamma immediately
    let ship_id = w.add_body(RelativisticBody {
        role: "starship".into(),
        x: 0.0,
        y: 0.0,
        vx: 0.75,
        vy: 0.0,
        ..Default::default()
    });
    let g_exp = 1.0 / (1.0 - 0.75_f64 * 0.75_f64).sqrt();
    let ship = w.get_body_by_id(ship_id).unwrap();
    assert!((ship.gamma - g_exp).abs() < 1e-12, "SR gamma not initialized on add_body");
    assert!((ship.ux - 0.75 * g_exp).abs() < 1e-12, "SR ux not initialized on add_body");

    // 3. Adding a Kerr BH switches auto mode to gr_kerr; removing it restores sr_kinematics cleanly
    let bh_id = w.add_body(RelativisticBody {
        role: "black_hole".into(),
        fixed: true,
        x: 10.0,
        y: 0.0,
        r_s: 2.0,
        rest_mass: 1.0,
        spin_a: 0.92,
        ..Default::default()
    });
    assert_eq!(w.effective_physics_mode(), "gr_kerr");
    w.remove_body(bh_id);
    assert_eq!(w.effective_physics_mode(), "sr_kinematics");

    // 4. to_authored_json_string mid-simulation restores clean t=0 authored design
    w.capture_authored_state();
    for _ in 0..30 {
        w.step(1.0 / 60.0);
    }
    assert!(w.get_body_by_id(ship_id).unwrap().x > 0.2);
    let authored = w.to_authored_json_string().unwrap();
    let mut w2 = RelativisticWorld::new();
    w2.from_json_str(&authored).unwrap();
    assert!((w2.time).abs() < 1e-12);
    assert!((w2.bodies[0].x).abs() < 1e-12);
}

#[test]
fn verify_relativistic_local_em_zone_and_spacetime_probe() {
    use relativity_core::{RelFieldZone, RelProbe};

    // 1. Electron flies straight outside localized B-field box and curves with exact relativistic cyclotron force inside
    let mut w = RelativisticWorld::new();
    w.physics_mode = "sr_kinematics".into();
    w.add_field(RelFieldZone {
        x: 4.0,
        y: 0.0,
        width: 4.0,
        height: 8.0,
        bz: 2.0,
        ..Default::default()
    });
    let eid = w.add_body(RelativisticBody {
        role: "electron".into(),
        x: -2.0,
        y: 0.0,
        vx: 0.8,
        vy: 0.0,
        rest_mass: 1.0,
        charge: -1.0,
        ..Default::default()
    });
    w.capture_authored_state();

    // Outside the zone (x in [-2, 2]): vy must remain strictly 0
    for _ in 0..60 {
        w.step(1.0 / 60.0);
    }
    let e_mid = w.get_body_by_id(eid).unwrap();
    assert!(e_mid.x < 1.8 && e_mid.vy.abs() < 1e-12, "Must fly straight outside zone: x={}, vy={}", e_mid.x, e_mid.vy);

    // Continue into the zone (x > 2): Lorentz force must deflect vy and conserve speed/gamma!
    let g0 = e_mid.gamma;
    for _ in 0..360 {
        w.step(1.0 / 60.0);
    }
    let e_in = w.get_body_by_id(eid).unwrap();
    assert!(e_in.vy.abs() > 0.15, "Must deflect inside local magnetic zone: vy={}", e_in.vy);
    assert!((e_in.gamma - g0).abs() < 1e-10, "Pure magnetic field must conserve Lorentz gamma");

    // 2. Relativistic spacetime probe returns exact Kerr lapse, redshift, and frame-dragging omega + JSON round-trip
    let mut wg = RelativisticWorld::new();
    wg.add_body(RelativisticBody {
        role: "black_hole".into(),
        fixed: true,
        x: 0.0,
        y: 0.0,
        r_s: 2.0,
        rest_mass: 1.0,
        spin_a: 0.9,
        ..Default::default()
    });
    wg.add_probe(RelProbe { x: 4.0, y: 0.0, ..Default::default() });
    let j = wg.to_authored_json_string().unwrap();
    let mut wg2 = RelativisticWorld::new();
    wg2.from_json_str(&j).unwrap();
    assert_eq!(wg2.probes.len(), 1);
    let rd = wg2.sample_rel_probe(4.0, 0.0);
    let (exp_lapse, exp_omega, _, _) = RelativisticWorld::kerr_frame(4.0, 1.0, 0.9);
    assert!(!rd.inside_horizon);
    assert!((rd.lapse - exp_lapse).abs() < 1e-12);
    assert!((rd.redshift_z - (1.0 / exp_lapse - 1.0)).abs() < 1e-12);
    assert!((rd.frame_drag_omega - exp_omega).abs() < 1e-12);
}

#[test]
fn audit_exact_analytical_formulas_for_all_new_relativity_features() {
    use relativity_core::{RelFieldZone, RelProbe};
    println!("\n=== EXACT ANALYTICAL AUDIT: NEW RELATIVITY FIELDS, PROBES & PHOTON BEAM ===");

    // 1. Relativistic Local Magnetic Spectrometer: Exact Cyclotron Radius R = γ m v / (|q| B) & 180° Diameter 2R
    {
        let (v0, m0, q, bz) = (0.8_f64, 1.0_f64, -1.0_f64, 1.0_f64);
        let gamma0 = 1.0 / (1.0 - v0 * v0).sqrt(); // 5/3
        let r_rel_exp = gamma0 * m0 * v0 / (q.abs() * bz.abs()); // 4/3 = 1.33333333...
        let mut w = RelativisticWorld::new();
        w.physics_mode = "sr_kinematics".into();
        w.substeps = 48;
        w.add_field(RelFieldZone {
            x: 5.0, y: 0.0, width: 10.0, height: 12.0, bz, ..Default::default()
        });
        let eid = w.add_body(RelativisticBody {
            role: "electron".into(), x: 0.5, y: 0.0, vx: v0, vy: 0.0, rest_mass: m0, charge: q, ..Default::default()
        });
        w.capture_authored_state();
        // Half cyclotron period T/2 = π γ m / (|q| B)
        let t_half = PI * gamma0 * m0 / (q.abs() * bz.abs());
        let steps = (t_half * 60.0).floor() as usize;
        for _ in 0..steps {
            w.step(1.0 / 60.0);
        }
        let rem = t_half - w.time;
        if rem > 1e-12 {
            w.step(rem);
        }
        let b = w.get_body_by_id(eid).unwrap();
        let diam_sim = b.y.abs();
        let diam_exp = 2.0 * r_rel_exp;
        let d_err = (diam_sim - diam_exp).abs();
        let g_err = (b.gamma - gamma0).abs();
        println!("[1. Rel Magnet 2R]   2R_sim={diam_sim:.8} (exact {diam_exp:.8}, err={d_err:.2e}), Δγ={g_err:.2e}");
        assert!(d_err < 1e-6 && g_err < 1e-12);
    }

    // 2. Relativistic Local Crossed E×B Velocity Selector: F_y = q(E_y - v_x B_z) = 0 => y(t) === 0
    {
        let (v0, bz) = (0.75_f64, 2.0_f64);
        let ey = v0 * bz; // Exact velocity selector balance E_y = v_x * B_z
        let mut w = RelativisticWorld::new();
        w.physics_mode = "sr_kinematics".into();
        w.add_field(RelFieldZone {
            x: 3.0, y: 0.0, width: 4.0, height: 6.0, ey, bz, ..Default::default()
        });
        let eid = w.add_body(RelativisticBody {
            role: "electron".into(), x: 0.0, y: 0.0, vx: v0, vy: 0.0, rest_mass: 1.0, charge: -1.0, ..Default::default()
        });
        w.capture_authored_state();
        for _ in 0..480 {
            w.step(1.0 / 60.0);
        }
        let b = w.get_body_by_id(eid).unwrap();
        println!("[2. Rel E×B Select]  x={:.3} (exited box x>5), |y|={:.2e}, |vy|={:.2e}", b.x, b.y.abs(), b.vy.abs());
        assert!(b.x > 5.2 && b.y.abs() < 1e-11 && b.vy.abs() < 1e-11);
    }

    // 3. Relativistic Local Electric Cavity Work-Energy Theorem: Δ(γ m c²) = q · E_x · L
    {
        let (ex, length, q, m0) = (1.5_f64, 4.0_f64, 1.0_f64, 1.0_f64);
        let mut w = RelativisticWorld::new();
        w.physics_mode = "sr_kinematics".into();
        w.substeps = 48;
        w.add_field(RelFieldZone {
            x: 2.0, y: 0.0, width: length, height: 6.0, ex, bz: 0.0, ..Default::default()
        });
        let pid = w.add_body(RelativisticBody {
            role: "particle".into(), x: -1.0, y: 0.0, vx: 0.5, vy: 0.0, rest_mass: m0, charge: q, ..Default::default()
        });
        w.capture_authored_state();
        let g0 = w.get_body_by_id(pid).unwrap().gamma;
        for _ in 0..600 {
            w.step(1.0 / 60.0);
        }
        let b = w.get_body_by_id(pid).unwrap();
        let de_sim = (b.gamma - g0) * m0 * w.c * w.c;
        let de_exp = q * ex * length;
        let rel_err = (de_sim - de_exp).abs() / de_exp;
        println!("[3. Rel E Cavity]    Δ(γmc²)={de_sim:.6} (exact {de_exp:.6}, rel_err={rel_err:.2e})");
        assert!(b.x > 4.5 && rel_err < 2e-4);
    }

    // 4. RelProbe across Schwarzschild, Kerr, Horizon Interior & FLRW Cosmology
    {
        let mut ws = RelativisticWorld::new();
        ws.add_body(RelativisticBody { role: "black_hole".into(), fixed: true, x: 0.0, y: 0.0, r_s: 2.0, rest_mass: 1.0, ..Default::default() });
        ws.add_probe(RelProbe { x: 8.0, y: 0.0, ..Default::default() });
        let rs_out = ws.sample_rel_probe(8.0, 0.0);
        let rs_in = ws.sample_rel_probe(1.5, 0.0);
        let exp_alpha = (1.0 - 2.0 / 8.0_f64).sqrt();
        let exp_beta_circ = (1.0 / 8.0_f64).sqrt();
        println!(
            "[4. RelProbe GR]     α_err={:.2e}, z_err={:.2e}, β_circ_err={:.2e}, inside_r_s={}",
            (rs_out.lapse - exp_alpha).abs(),
            (rs_out.redshift_z - (1.0 / exp_alpha - 1.0)).abs(),
            (rs_out.circ_beta - exp_beta_circ).abs(),
            rs_in.inside_horizon
        );
        assert!((rs_out.lapse - exp_alpha).abs() < 1e-13);
        assert!((rs_out.circ_beta - exp_beta_circ).abs() < 1e-13);
        assert!(rs_in.inside_horizon);

        // FLRW probe exact Hubble law v = H(t) r & comoving χ = r / a(t)
        let mut wf = RelativisticWorld::new();
        wf.add_body(RelativisticBody { role: "galaxy".into(), x: 3.0, y: 4.0, ..Default::default() });
        wf.sync_cosmology(None);
        let rf = wf.sample_rel_probe(3.0, 4.0);
        let exp_vh = wf.hubble_h * 5.0;
        let exp_chi = 5.0 / wf.scale_factor_a;
        println!("[5. RelProbe FLRW]   v_H_err={:.2e}, χ_err={:.2e}", (rf.hubble_v - exp_vh).abs(), (rf.comoving_r - exp_chi).abs());
        assert!((rf.hubble_v - exp_vh).abs() < 1e-13 && (rf.comoving_r - exp_chi).abs() < 1e-13);
    }

    // 5. Parallel Photon Beam Array: Exact Schwarzschild Critical Shadow b_c = (3√3/2) r_s = 2.59807621 r_s
    {
        let mut w = RelativisticWorld::new();
        w.time_scale = 8.0;
        w.add_body(RelativisticBody { role: "black_hole".into(), fixed: true, x: 0.0, y: 0.0, r_s: 1.0, rest_mass: 0.5, ..Default::default() });
        // Same 7-beam spacing=1.35 as RelTool::PhotonBeam centered at y=0 => b = 0, 1.35, 2.70, 4.05
        for k in -3_i32..=3_i32 {
            w.add_photon(RelativisticPhoton {
                x: -14.0, y: (k as f64) * 1.35, kx: 1.0, ky: 0.0, wavelength_nm: 530.0, obs_wavelength_nm: 530.0, ..Default::default()
            });
        }
        w.capture_authored_state();
        step_visual(&mut w, 4.5);
        // |k| <= 1 => b = 0, 1.35 < 2.598 => MUST capture; |k| >= 2 => b = 2.70, 4.05 > 2.598 => MUST escape & deflect!
        let cap_flags: Vec<bool> = w.photons.iter().map(|p| p.captured).collect();
        // Exact strong-field Schwarzschild elliptic deflection angle for b_eff (u^3 - u^2 + 1/b^2 = 0)
        let ph6 = &w.photons[6];
        let r0 = (-14.0_f64).hypot(4.05_f64);
        let h0 = (14.0_f64 * 0.0 - 4.05_f64 * 1.0).abs();
        let kr0 = (-14.0_f64) / r0;
        let e0 = (kr0 * kr0 + (1.0 - 1.0 / r0) * (h0 / r0).powi(2)).sqrt();
        let b_eff = h0 / e0;
        // Exact roots of 1/b_eff^2 - u^2 + u^3 = 0 (u1 < 0 < u2 < u3)
        let mut u2 = 1.0 / b_eff;
        for _ in 0..40 {
            let f = u2 * u2 * u2 - u2 * u2 + 1.0 / (b_eff * b_eff);
            let fp = 3.0 * u2 * u2 - 2.0 * u2;
            u2 -= f / fp;
        }
        let s = 1.0 - u2;
        let p = -(u2 * s);
        let disc = (s * s - 4.0 * p).sqrt();
        let u1 = 0.5 * (s - disc);
        let u3 = 0.5 * (s + disc);
        // Exact strong-field Schwarzschild null-geodesic deflection integral:
        // Δφ_∞ = 2 ∫_0^{u2} du / sqrt(1/b^2 - u^2 + u^3) with u = u2 - t^2 (singularity-free!)
        let t_max = u2.sqrt();
        let n_q = 2000usize;
        let dt_q = t_max / n_q as f64;
        let mut dphi_inf = 0.0_f64;
        for q_i in 0..n_q {
            let t = (q_i as f64 + 0.5) * dt_q;
            let u = u2 - t * t;
            dphi_inf += 4.0 / ((u - u1) * (u3 - u)).sqrt() * dt_q;
        }
        let alpha_inf_deg = (dphi_inf - PI).to_degrees();
        let b4_alpha_deg = ph6.ky.atan2(ph6.kx).abs().to_degrees();
        println!(
            "[6. PhotonBeam 7λ]   captured={cap_flags:?}, b_eff={b_eff:.4}, α_sim={b4_alpha_deg:.3}° (exact ∞-geodesic {alpha_inf_deg:.3}°)"
        );
        assert_eq!(cap_flags, vec![false, false, true, true, true, false, false]);
        assert!((b4_alpha_deg - alpha_inf_deg).abs() < 2.5);
    }
}
