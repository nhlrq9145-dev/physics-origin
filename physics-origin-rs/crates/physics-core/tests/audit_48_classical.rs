//! Exhaustive 48-Model Analytical Physics Formula Audit & Precision Benchmark for `physics-core`.

use physics_core::constraints::{Constraint, SpringJoint};
use physics_core::optics::{
    get_lens_spec, refractive_index_at_wavelength, trace_world_rays, WHITE_SPECTRUM_NM,
};
use physics_core::presets::{build_template, ALL_CLASSICAL_TEMPLATES};
use physics_core::{BodyType, PhysicsWorld, RigidBody, ShapeKind, Vec2};
use std::collections::HashSet;
use std::f64::consts::{PI, TAU};
use std::time::Instant;

fn step_s(w: &mut PhysicsWorld, sec: f64) {
    let dt = 1.0 / 60.0;
    let steps = (sec / dt).round().max(1.0) as usize;
    for _ in 0..steps {
        w.step(dt);
    }
}

#[test]
fn audit_all_48_classical_models_and_precision() {
    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut failures: Vec<String> = Vec::new();
    let mut tested_keys: HashSet<&'static str> = HashSet::new();

    let mut record = |key: &'static str, label: &str, ok: bool, detail: String| {
        tested_keys.insert(key);
        let tag = if ok { "PASS" } else { "FAIL" };
        let line = format!("[{tag}] {key:<26} | {label:<34} | {detail}");
        println!("{line}");
        if ok {
            passed += 1;
        } else {
            failed += 1;
            failures.push(line);
        }
    };

    // ==================== I. GEOMETRICAL OPTICS (3) ====================

    // 1. prism_dispersion
    {
        let mut w = PhysicsWorld::new();
        build_template("prism_dispersion", &mut w);
        let segs = trace_world_rays(&w.bodies, &w.ray_sources, 32.0);
        let prism = &w.bodies[0];
        let src = &w.ray_sources[0];
        let a_prism = PI / 3.0;
        let th1 = src.angle - (-PI / 6.0);
        let mut max_deg_err = 0.0_f64;
        let mut n_ok_cols = 0usize;
        for &lam in &WHITE_SPECTRUM_NM {
            let n_lam = refractive_index_at_wavelength(prism, lam);
            let th1_p = (th1.sin() / n_lam).asin();
            let th2 = a_prism - th1_p;
            let sin_th2_p = n_lam * th2.sin();
            if sin_th2_p >= 1.0 {
                max_deg_err = 999.0;
                continue;
            }
            let th2_p = sin_th2_p.asin();
            let ang_exp = PI / 6.0 - th2_p;
            if let Some(s) = segs
                .iter()
                .find(|s| (s.wavelength_nm - lam).abs() < 0.5 && s.x2 > 4.5 && s.intensity > 0.3)
            {
                let ang_sim = (s.y2 - s.y1).atan2(s.x2 - s.x1);
                max_deg_err = max_deg_err.max((ang_sim - ang_exp).to_degrees().abs());
                n_ok_cols += 1;
            } else {
                max_deg_err = 999.0;
            }
        }
        record(
            "prism_dispersion",
            "7λ Snell+Cauchy prism deviation",
            n_ok_cols == 7 && max_deg_err < 1e-4,
            format!("colors={n_ok_cols}/7, max_err={max_deg_err:.6}°"),
        );
    }

    // 2. lens_mirror_optics
    {
        let mut w = PhysicsWorld::new();
        build_template("lens_mirror_optics", &mut w);
        let convex = &w.bodies[0];
        let spec = get_lens_spec(convex);
        let d_center = (spec.cx_r + spec.r) - (spec.cx_l - spec.r);
        let n_g = convex.refractive_index;
        let r = spec.r;
        let inv_f = (n_g - 1.0) * (2.0 / r - ((n_g - 1.0) * d_center) / (n_g * r * r));
        let f_eff = 1.0 / inv_f;
        let x_right_vertex = convex.x + (spec.cx_r + r);
        let bfl = f_eff * (1.0 - (n_g - 1.0) * d_center / (n_g * r));
        let x_focus_exp = x_right_vertex + bfl;
        let segs = trace_world_rays(&w.bodies, &w.ray_sources, 32.0);
        let mut focus_xs = Vec::new();
        for s in &segs {
            if (s.wavelength_nm - 532.0).abs() < 0.5
                && s.x1 > convex.x + 0.05
                && s.x2 > convex.x + 2.0
                && (s.y1 - convex.y).abs() > 0.1
                && (s.y1 - convex.y).abs() < 0.45
                && s.intensity > 0.5
            {
                let dy = s.y2 - s.y1;
                let dx = s.x2 - s.x1;
                if dy.abs() > 1e-6 {
                    let t_axis = (convex.y - s.y1) / dy;
                    focus_xs.push(s.x1 + dx * t_axis);
                }
            }
        }
        let x_foc_sim = if focus_xs.is_empty() {
            0.0
        } else {
            focus_xs.iter().sum::<f64>() / focus_xs.len() as f64
        };
        let mirror_refl = segs
            .iter()
            .filter(|s| (s.wavelength_nm - 465.0).abs() < 0.5 && (s.x2 - s.x1) < -0.5)
            .count();
        record(
            "lens_mirror_optics",
            "Thick Lensmaker BFL & Mirror",
            !focus_xs.is_empty() && (x_foc_sim - x_focus_exp).abs() < 0.08 && mirror_refl >= 3,
            format!("x_focus={x_foc_sim:.4}m (exp {x_focus_exp:.4}m), mirror_refl={mirror_refl}"),
        );
    }

    // 3. total_internal_reflection
    {
        let mut w = PhysicsWorld::new();
        build_template("total_internal_reflection", &mut w);
        let segs = trace_world_rays(&w.bodies, &w.ray_sources, 32.0);
        let fiber_segs = segs.iter().filter(|s| (s.wavelength_nm - 650.0).abs() < 0.5).count();
        let fan_trans = segs
            .iter()
            .filter(|s| (s.wavelength_nm - 490.0).abs() < 0.5 && s.y1 > 1.95 && s.y2 > 2.5 && s.intensity > 0.25)
            .count();
        let fan_tir = segs
            .iter()
            .filter(|s| (s.wavelength_nm - 490.0).abs() < 0.5 && s.y1 > 1.95 && s.y2 < 1.5 && s.intensity > 0.75)
            .count();
        record(
            "total_internal_reflection",
            "Waveguide TIR & Slab θc Fan",
            fiber_segs >= 6 && fan_trans >= 2 && fan_tir >= 2,
            format!("fiber={fiber_segs}, trans={fan_trans}, tir={fan_tir}"),
        );
    }

    // ==================== II. THERMODYNAMICS (3) ====================

    // 4. adiabatic_piston_gas
    {
        let mut w = PhysicsWorld::new();
        build_template("adiabatic_piston_gas", &mut w);
        let e0 = w.compute_energies().total;
        let gas0 = w.compute_thermal_stats().mean_ek;
        let y0_p = w.bodies[3].y;
        step_s(&mut w, 0.8);
        let e1 = w.compute_energies().total;
        let gas1 = w.compute_thermal_stats().mean_ek;
        let yp = w.bodies[3].y;
        record(
            "adiabatic_piston_gas",
            "1st Law ΔE=0 & Adiabatic Heat",
            (e1 - e0).abs() < 0.25 && yp < y0_p - 0.5 && gas1 > gas0 * 1.15,
            format!("ΔE={:.5}J, Δy={:.2}m, <Ek> {gas0:.2}->{gas1:.2}J", (e1 - e0).abs(), yp - y0_p),
        );
    }

    // 5. brownian_equipartition
    {
        let mut w = PhysicsWorld::new();
        build_template("brownian_equipartition", &mut w);
        let e0 = w.compute_energies().total;
        let mean_eks = |world: &PhysicsWorld| -> (f64, f64) {
            let he: Vec<f64> = world.bodies.iter().filter(|b| b.body_type == BodyType::Dynamic && b.mass < 0.5).map(|b| b.kinetic_energy()).collect();
            let ar: Vec<f64> = world.bodies.iter().filter(|b| b.body_type == BodyType::Dynamic && b.mass > 1.0 && b.mass < 2.0).map(|b| b.kinetic_energy()).collect();
            (he.iter().sum::<f64>() / he.len() as f64, ar.iter().sum::<f64>() / ar.len() as f64)
        };
        let (he0, ar0) = mean_eks(&w);
        step_s(&mut w, 2.5);
        let e1 = w.compute_energies().total;
        let (he1, ar1) = mean_eks(&w);
        let p_disp = w.bodies[4].x.hypot(w.bodies[4].y - 2.4);
        record(
            "brownian_equipartition",
            "ΔE=0, Equipartition & Brownian",
            (e1 - e0).abs() < 0.02 && (ar1 - he1) < (ar0 - he0) * 0.75 && p_disp > 0.05,
            format!("ΔE={:.5}J, Δ<Ek> {:.2}->{:.2}J, pollen Δr={p_disp:.3}m", (e1 - e0).abs(), ar0 - he0, ar1 - he1),
        );
    }

    // 6. lennard_jones_crystal
    {
        let mut w = PhysicsWorld::new();
        build_template("lennard_jones_crystal", &mut w);
        let e0 = w.compute_energies().total;
        step_s(&mut w, 1.5);
        let e1 = w.compute_energies().total;
        record(
            "lennard_jones_crystal",
            "C1 Shifted-Force LJ ΔE=0",
            (e1 - e0).abs() < 0.01,
            format!("ΔE={:.3e}J (Yoshida={})", (e1 - e0).abs(), w.last_step_used_yoshida),
        );
    }

    // ==================== III. MECHANICAL WAVES (4) ====================

    // 7. string_standing_wave
    {
        let mut w = PhysicsWorld::new();
        build_template("string_standing_wave", &mut w);
        let k_perp = 45.0 * (0.6 - 0.1) / 0.6;
        let f3_exact = (1.0 / PI) * (k_perp / 0.3_f64).sqrt() * (3.0 * PI / 38.0).sin();
        let f_drv = w.bodies[0].forces[0].freq;
        let mut min_bot_y = 0.0_f64;
        let mut max_top_amp = 0.0_f64;
        let mut peak_top_ys = vec![0.0_f64; 18];
        for _ in 0..360 {
            w.step(1.0 / 60.0);
            for b in &w.bodies[18..] {
                min_bot_y = min_bot_y.min(b.y - 0.9);
            }
            let cur_amp = w.bodies[..18].iter().map(|b| (b.y - 3.6).abs()).fold(0.0_f64, f64::max);
            if cur_amp > max_top_amp {
                max_top_amp = cur_amp;
                peak_top_ys = w.bodies[..18].iter().map(|b| b.y - 3.6).collect();
            }
        }
        let mode3: Vec<f64> = (0..18).map(|i| (3.0 * PI * (i + 1) as f64 / 19.0).sin()).collect();
        let num: f64 = peak_top_ys.iter().zip(mode3.iter()).map(|(a, b)| a * b).sum();
        let den = (peak_top_ys.iter().map(|a| a * a).sum::<f64>() * mode3.iter().map(|b| b * b).sum::<f64>()).sqrt().max(1e-12);
        let corr3 = (num / den).abs();
        record(
            "string_standing_wave",
            "n=3 Eigenmode & π Pulse Flip",
            (f_drv - f3_exact).abs() < 0.002 && max_top_amp > 0.40 && corr3 > 0.97 && min_bot_y < -0.55,
            format!("f3={f3_exact:.4}Hz, amp={max_top_amp:.2}m, corr={corr3:.4}, flip={min_bot_y:.2}m"),
        );
    }

    // 8. wave_impedance_chain
    {
        let mut w = PhysicsWorld::new();
        build_template("wave_impedance_chain", &mut w);
        let e0 = w.compute_energies().total;
        let mut max_dense_y = 0.0_f64;
        let mut min_light_refl_y = 0.0_f64;
        for _ in 0..144 {
            w.step(1.0 / 60.0);
            if w.time > 0.8 {
                for b in &w.bodies[12..] {
                    max_dense_y = max_dense_y.max(b.y - 2.4);
                }
                for b in &w.bodies[2..10] {
                    min_light_refl_y = min_light_refl_y.min(b.y - 2.4);
                }
            }
        }
        let e1 = w.compute_energies().total;
        record(
            "wave_impedance_chain",
            "Z2>Z1 Reflection/Trans & ΔE=0",
            (e1 - e0).abs() < 0.01 && max_dense_y > 0.12 && min_light_refl_y < -0.08,
            format!("ΔE={:.3e}J, trans=+{max_dense_y:.3}m, refl={min_light_refl_y:.3}m", (e1 - e0).abs()),
        );
    }

    // 9. doppler_mach_cone
    {
        let mut w = PhysicsWorld::new();
        build_template("doppler_mach_cone", &mut w);
        step_s(&mut w, 1.5);
        let sub = &w.bodies[0];
        let jet = &w.bodies[1];
        let m_jet = jet.vx / jet.wave_speed;
        let mu_deg = (1.0 / m_jet).asin().to_degrees();
        let n_wf = sub.wave_fronts.len();
        let wf_a = sub.wave_fronts[n_wf - 2];
        let wf_b = sub.wave_fronts[n_wf - 1];
        let r_a = sub.wave_speed * (w.time - wf_a.2);
        let r_b = sub.wave_speed * (w.time - wf_b.2);
        let lam_f_sim = (wf_a.0 + r_a) - (wf_b.0 + r_b);
        let lam_b_sim = (wf_b.0 - r_b) - (wf_a.0 - r_a);
        let lam_f_exp = (sub.wave_speed - sub.vx) / sub.wave_freq;
        let lam_b_exp = (sub.wave_speed + sub.vx) / sub.wave_freq;
        record(
            "doppler_mach_cone",
            "Doppler λ± & Mach μ=38.68°",
            (lam_f_sim - lam_f_exp).abs() < 0.01
                && (lam_b_sim - lam_b_exp).abs() < 0.01
                && (mu_deg - 38.682).abs() < 0.05,
            format!("λ+={lam_f_sim:.4}({lam_f_exp:.4}), λ-={lam_b_sim:.4}({lam_b_exp:.4}), μ={mu_deg:.2}°"),
        );
    }

    // 10. double_slit_interference
    {
        let mut w = PhysicsWorld::new();
        build_template("double_slit_interference", &mut w);
        let (s1, s2) = (&w.bodies[0], &w.bodies[1]);
        let lam = s1.wave_speed / s1.wave_freq;
        let d_slit = (s1.y - s2.y).abs();
        let k_w = TAU / lam;
        let psi_amp = |x: f64, y: f64| -> f64 {
            let r1 = (x - s1.x).hypot(y - s1.y);
            let r2 = (x - s2.x).hypot(y - s2.y);
            (k_w * (r1 - r2) * 0.5).cos().abs()
        };
        let mid_max = psi_amp(2.0, 0.5 * (s1.y + s2.y));
        let min_node = (0..=300)
            .map(|i| psi_amp(2.0, 0.9 + 0.01 * i as f64))
            .fold(f64::INFINITY, f64::min);
        record(
            "double_slit_interference",
            "Coherent λ=c/f & Nodal Hyperbola",
            (lam - 2.8 / 2.2).abs() < 1e-12 && (d_slit - 3.0).abs() < 1e-12 && mid_max > 0.9999 && min_node < 0.01,
            format!("d={d_slit:.2}m, λ={lam:.4}m, max_mid={mid_max:.4}, min_node={min_node:.4}"),
        );
    }

    // ==================== IV. BOUNDED EM FIELDS & PLASMA (7) ====================

    // 11. velocity_selector
    {
        let mut w = PhysicsWorld::new();
        build_template("velocity_selector", &mut w);
        step_s(&mut w, 0.9);
        let sel_err = (w.bodies[2].y - 4.5).abs().max((w.bodies[3].y - 4.5).abs());
        step_s(&mut w, 3.6);
        let y1_exp = 4.5 - 2.0 * (0.8 * 5.0 / 2.5);
        let y2_exp = 4.5 - 2.0 * (1.5 * 5.0 / 2.5);
        let (y1, y2, sx) = (w.bodies[2].y, w.bodies[3].y, w.bodies[4].x);
        record(
            "velocity_selector",
            "v=E/B & R1=1.6m, R2=3.0m",
            sel_err < 1e-6 && (y1 - y1_exp).abs() < 0.12 && (y2 - y2_exp).abs() < 0.15 && sx < -0.5,
            format!("|Δy_sel|={sel_err:.2e}, y1={y1:.3}({y1_exp:.2}), y2={y2:.3}({y2_exp:.2})"),
        );
    }

    // 12. cyclotron_accel
    {
        let mut w = PhysicsWorld::new();
        build_template("cyclotron_accel", &mut w);
        let ek0 = w.bodies[0].kinetic_energy();
        let mut max_ek = ek0;
        for _ in 0..420 {
            w.step(1.0 / 60.0);
            max_ek = max_ek.max(w.bodies[0].kinetic_energy());
        }
        let f_rf = w.fields[2].freq;
        let f_exact = 3.0 / TAU;
        record(
            "cyclotron_accel",
            "fc=qB/2πm Resonant Acceleration",
            (f_rf - f_exact).abs() < 1e-4 && max_ek > ek0 * 8.0,
            format!("Ek {ek0:.2} -> {max_ek:.2}J ({:.1}x)", max_ek / ek0),
        );
    }

    // 13. capacitor_railgun
    {
        let mut w = PhysicsWorld::new();
        build_template("capacitor_railgun", &mut w);
        let e0 = w.compute_energies().total;
        step_s(&mut w, 2.0);
        let e1 = w.compute_energies().total;
        let vf_exp = (2.0 * 1.6 * 0.4 * 15.0) / (1.0 + (2.0 * 1.6_f64).powi(2) * 0.4);
        let uc_exp = 2.0 * 1.6 * vf_exp;
        let arm = &w.bodies[2];
        record(
            "capacitor_railgun",
            "vf=BLCU0/(m+B²L²C) & E+Q=E0",
            (arm.vx - vf_exp).abs() < 1e-3 && (arm.cap_u - uc_exp).abs() < 5e-3 && (e1 - e0).abs() < 1e-6,
            format!("vf={:.5}({vf_exp:.5}), Uc={:.4}({uc_exp:.4}), ΔE={:.2e}J", arm.vx, arm.cap_u, (e1 - e0).abs()),
        );
    }

    // 14. em_rail_single
    {
        let mut w = PhysicsWorld::new();
        build_template("em_rail_single", &mut w);
        let x0 = w.bodies[2].x;
        step_s(&mut w, 2.5);
        let vm_exp = (12.0 * 1.5) / (1.5 * 2.0_f64).powi(2);
        let rod = &w.bodies[2];
        let work_f = 12.0 * (rod.x - x0);
        let ek_q = rod.kinetic_energy() + w.thermal_loss;
        record(
            "em_rail_single",
            "vm=FR/B²L² & W_F = ΔEk + Q_J",
            (rod.vx - vm_exp).abs() < 0.01 && (work_f - ek_q).abs() < 1e-5,
            format!("v={:.5}({vm_exp:.4}), |W-(Ek+Q)|={:.3e}J", rod.vx, (work_f - ek_q).abs()),
        );
    }

    // 15. em_rail_double
    {
        let mut w = PhysicsWorld::new();
        build_template("em_rail_double", &mut w);
        let e0 = w.compute_energies().total;
        let p0 = w.compute_momentum().px;
        step_s(&mut w, 2.0);
        let e1 = w.compute_energies().total;
        let p1 = w.compute_momentum().px;
        let (v1, v2) = (w.bodies[2].vx, w.bodies[3].vx);
        record(
            "em_rail_double",
            "Ampere Coupling P & Ek+Q=E0",
            (v1 - 2.0).abs() < 0.01 && (v2 - 2.0).abs() < 0.01 && (p1 - p0).abs() < 1e-10 && (e1 - e0).abs() < 1e-9,
            format!("v=({v1:.4},{v2:.4}), ΔP={:.2e}, ΔE={:.2e}J", (p1 - p0).abs(), (e1 - e0).abs()),
        );
    }

    // 16. exb_trochoid_drift
    {
        let mut w = PhysicsWorld::new();
        build_template("exb_trochoid_drift", &mut w);
        let (x0_c, y0_c, x0_g) = (w.bodies[0].x, w.bodies[0].y, w.bodies[1].x);
        let ek_g0 = w.bodies[1].kinetic_energy();
        step_s(&mut w, 2.5);
        let t = w.time;
        let wc = 2.0;
        let vd = 3.6 / 2.0;
        let x_exp = x0_c + vd * (t - (wc * t).sin() / wc);
        let y_exp = y0_c + (vd / wc) * (1.0 - (wc * t).cos());
        let cyc_err = (w.bodies[0].x - x_exp).hypot(w.bodies[0].y - y_exp);
        let ek_g1 = w.bodies[1].kinetic_energy();
        let fz_low_x = w.fields[1].x;
        let fz_low_hw = w.fields[1].width * 0.5;
        let in_box = (w.bodies[1].x - fz_low_x).abs() < fz_low_hw;
        step_s(&mut w, 3.5);
        let in_box_6s = (w.bodies[1].x - fz_low_x).abs() < fz_low_hw;
        record(
            "exb_trochoid_drift",
            "Exact E×B Cycloid & ∇B Drift",
            cyc_err < 1e-6 && (ek_g1 - ek_g0).abs() < 1e-10 && in_box && in_box_6s && (w.bodies[1].x - x0_g).abs() > 1.0,
            format!("cyc_err={cyc_err:.2e}m, ∇B ΔEk={:.2e}J, Yoshida={}", (ek_g1 - ek_g0).abs(), w.last_step_used_yoshida),
        );
    }

    // 17. rutherford_cyclotron
    {
        let mut w = PhysicsWorld::new();
        build_template("rutherford_cyclotron", &mut w);
        let e0 = w.compute_energies().total;
        let b_vals = [0.28, 0.95, 1.85];
        step_s(&mut w, 2.5);
        let e1 = w.compute_energies().total;
        let k_c = 24.0 * 450.0 * 0.01;
        let mut max_lrl_err = 0.0_f64;
        for (idx, &b_imp) in b_vals.iter().enumerate() {
            let p = &w.bodies[idx + 1];
            let rx = p.x;
            let ry = p.y - 2.4;
            let r = rx.hypot(ry);
            let lz = rx * p.vy - ry * p.vx;
            let ex = (p.vy * lz) / k_c + rx / r;
            let ey = (-p.vx * lz) / k_c + ry / r;
            let th_lrl = 2.0 * (1.0 / ex.hypot(ey)).asin();
            let r0 = 6.5_f64.hypot(b_imp);
            let l0 = 7.0 * b_imp;
            let e_inf = 0.5 * 49.0 + k_c / r0;
            let v_inf = (2.0 * e_inf).sqrt();
            let th_exp = 2.0 * (k_c / (l0 * v_inf)).atan();
            max_lrl_err = max_lrl_err.max((th_lrl - th_exp).to_degrees().abs());
        }
        record(
            "rutherford_cyclotron",
            "Rutherford tan(θ/2)=kQq/(L·v∞)",
            (e1 - e0).abs() < 1e-10 && max_lrl_err < 0.25,
            format!("ΔE={:.2e}J, max_LRL_err={max_lrl_err:.6}° (Yoshida={})", (e1 - e0).abs(), w.last_step_used_yoshida),
        );
    }

    // ==================== V. CONVEYORS, FRICTION & FLUIDS (5) ====================

    // 18. conveyor_horiz
    {
        let mut w = PhysicsWorld::new();
        build_template("conveyor_horiz", &mut w);
        step_s(&mut w, 1.8);
        let ds_exp = 16.0 / (2.0 * 0.40 * 9.81);
        let (va, dsa, vb) = (w.bodies[2].vx, w.bodies[2].relative_slip_dist, w.bodies[3].vx);
        record(
            "conveyor_horiz",
            "Co-speed v_b, Δs & Reverse B",
            (va - 4.0).abs() < 0.02 && (dsa - ds_exp).abs() < 0.04 && vb > 3.0,
            format!("vA={va:.4}, Δs={dsa:.4}({ds_exp:.4}), vB={vb:.3}"),
        );
    }

    // 19. conveyor_incline
    {
        let mut w = PhysicsWorld::new();
        build_template("conveyor_incline", &mut w);
        let th = 24.0_f64.to_radians();
        let a_exp = 9.81 * (0.60 * th.cos() - th.sin());
        step_s(&mut w, 0.8);
        let a_sim = (w.bodies[1].vx * th.cos() + w.bodies[1].vy * th.sin()) / w.time;
        step_s(&mut w, 2.2);
        let v_co = w.bodies[1].vx * th.cos() + w.bodies[1].vy * th.sin();
        record(
            "conveyor_incline",
            "Uphill a & Co-Speed v=3.5m/s",
            (a_sim - a_exp).abs() < 0.04 && (v_co - 3.5).abs() < 0.05,
            format!("a={a_sim:.4}({a_exp:.4}), v_co={v_co:.4}"),
        );
    }

    // 20. plank_block
    {
        let mut w = PhysicsWorld::new();
        build_template("plank_block", &mut w);
        let e0 = w.compute_energies().total;
        let p0 = w.compute_momentum().px;
        step_s(&mut w, 1.8);
        let e1 = w.compute_energies().total;
        let p1 = w.compute_momentum().px;
        let (vp, vs) = (w.bodies[1].vx, w.bodies[2].vx);
        record(
            "plank_block",
            "V=mv0/(m+M), Q=24J, ΔP=0",
            (vs - 2.0).abs() < 0.02 && (vp - 2.0).abs() < 0.02 && (w.thermal_loss - 24.0).abs() < 0.12 && (p1 - p0).abs() < 0.01 && (e1 - e0).abs() < 0.12,
            format!("v=({vs:.4},{vp:.4}), Q={:.3}J, ΔP={:.4}", w.thermal_loss, (p1 - p0).abs()),
        );
    }

    // 21. magnus_aerodynamics
    {
        let mut w = PhysicsWorld::new();
        build_template("magnus_aerodynamics", &mut w);
        let e0 = w.compute_energies().total;
        let mut apex = [0.0_f64; 3];
        for _ in 0..54 {
            w.step(1.0 / 60.0);
            for k in 0..3 {
                apex[k] = apex[k].max(w.bodies[k + 1].y);
            }
        }
        let e1 = w.compute_energies().total;
        record(
            "magnus_aerodynamics",
            "Kutta-Joukowski W=0 & Lift Order",
            (e1 - e0).abs() < 1e-8 && apex[0] > apex[1] + 0.35 && apex[1] > apex[2] + 0.35,
            format!("ΔE={:.2e}J, apex=({:.2} > {:.2} > {:.2})", (e1 - e0).abs(), apex[0], apex[1], apex[2]),
        );
    }

    // 22. buoyancy_osc
    {
        let mut w = PhysicsWorld::new();
        build_template("buoyancy_osc", &mut w);
        let e0 = w.compute_energies().total;
        let t_exp = TAU * (11.0 / (15.0 * 1.4 * 9.81_f64)).sqrt();
        let mut t_peak = 0.0;
        for _ in 0..120 {
            let prev_vy = w.bodies[1].vy;
            w.step(1.0 / 60.0);
            let vy = w.bodies[1].vy;
            if w.time > 0.8 && prev_vy > 0.0 && vy <= 0.0 {
                let frac = prev_vy / (prev_vy - vy);
                t_peak = (w.time - 1.0 / 60.0) + frac / 60.0;
                break;
            }
        }
        let e1 = w.compute_energies().total;
        record(
            "buoyancy_osc",
            "Archimedes SHM Period & ΔE=0",
            (t_peak - t_exp).abs() < 0.02 && (e1 - e0).abs() < 1e-4,
            format!("T={t_peak:.5}s({t_exp:.5}s), ΔE={:.3e}J", (e1 - e0).abs()),
        );
    }

    // ==================== VI. MOMENTUM, PROPULSION & COLLISIONS (7) ====================

    // 23. workbench
    {
        let mut w = PhysicsWorld::new();
        build_template("workbench", &mut w);
        let e0 = w.compute_energies().total;
        step_s(&mut w, 2.0);
        let e1 = w.compute_energies().total;
        record(
            "workbench",
            "Ideal Lossless Workbench ΔE=0",
            (e1 - e0).abs() < 0.03 && w.thermal_loss < 1e-6,
            format!("ΔE={:.5}J, Q={:.2e}", (e1 - e0).abs(), w.thermal_loss),
        );
    }

    // 24. empty
    {
        let mut w = PhysicsWorld::new();
        build_template("empty", &mut w);
        let mut ball = RigidBody {
            shape: ShapeKind::Particle,
            x: 0.0,
            y: 4.0,
            radius: 0.2,
            custom_mass: true,
            mass: 2.0,
            ..Default::default()
        };
        ball.apply_material_preset("ideal");
        ball.custom_mass = true;
        ball.mass = 2.0;
        w.add_body(ball);
        w.capture_authored_state();
        let e0 = w.compute_energies().total;
        step_s(&mut w, 2.0);
        let e1 = w.compute_energies().total;
        record(
            "empty",
            "Lossless Ideal Bounce (e=1,μ=0)",
            (e1 - e0).abs() < 0.005 && w.thermal_loss < 1e-9,
            format!("ΔE={:.3e}J, Q={:.2e}", (e1 - e0).abs(), w.thermal_loss),
        );
    }

    // 25. elastic_momentum
    {
        let mut w = PhysicsWorld::new();
        build_template("elastic_momentum", &mut w);
        let e0 = w.compute_energies().total;
        let m0 = w.compute_momentum();
        step_s(&mut w, 1.4);
        let e1 = w.compute_energies().total;
        let m1 = w.compute_momentum();
        let (v1, v2) = (w.bodies[0].vx, w.bodies[1].vx);
        record(
            "elastic_momentum",
            "Equal-Mass Swap + ΔE/ΔP/ΔLz=0",
            v1.abs() < 1e-3 && (v2 - 5.0).abs() < 1e-3 && (e1 - e0).abs() < 0.01 && (m1.px - m0.px).abs() < 1e-9 && (m1.lz - m0.lz).abs() < 1e-6,
            format!("A=({v1:.4},{v2:.4}), ΔE={:.2e}, ΔP={:.2e}, ΔLz={:.2e}", (e1 - e0).abs(), (m1.px - m0.px).abs(), (m1.lz - m0.lz).abs()),
        );
    }

    // 26. newtons_cradle
    {
        let mut w = PhysicsWorld::new();
        build_template("newtons_cradle", &mut w);
        let e0 = w.compute_energies().total;
        let y1_init = w.bodies[0].y;
        let mut max_y5 = w.bodies[4].y;
        for _ in 0..132 {
            w.step(1.0 / 60.0);
            max_y5 = max_y5.max(w.bodies[4].y);
        }
        let e1 = w.compute_energies().total;
        record(
            "newtons_cradle",
            "Momentum Wave Transfer & ΔE=0",
            (max_y5 - y1_init).abs() < 0.015 && (e1 - e0).abs() < 0.02,
            format!("y1_0={y1_init:.4}m -> max_y5={max_y5:.4}m, ΔE={:.5}J", (e1 - e0).abs()),
        );
    }

    // 27. ballistic_pendulum
    {
        let mut w = PhysicsWorld::new();
        build_template("ballistic_pendulum", &mut w);
        let y0_b = w.bodies[0].y;
        let mut v_cap = None;
        let mut max_rise = 0.0_f64;
        for _ in 0..90 {
            w.step(1.0 / 60.0);
            if v_cap.is_none() && w.constraints.len() >= 3 {
                v_cap = Some(w.bodies[0].vx);
            }
            max_rise = max_rise.max(w.bodies[0].y - y0_b);
        }
        let h_exp = 2.6_f64.powi(2) / (2.0 * 9.81);
        record(
            "ballistic_pendulum",
            "mv0=(m+M)V & Δh=V²/2g",
            v_cap.map(|v| (v - 2.6).abs() < 0.06).unwrap_or(false) && (max_rise - h_exp).abs() < 0.02,
            format!("V={:.4}(2.600), Δh={max_rise:.4}m({h_exp:.4}m)", v_cap.unwrap_or(-1.0)),
        );
    }

    // 28. center_of_percussion
    {
        let mut w = PhysicsWorld::new();
        build_template("center_of_percussion", &mut w);
        let e0 = w.compute_energies().total;
        let m0 = w.compute_momentum();
        step_s(&mut w, 0.55);
        let e1 = w.compute_energies().total;
        let m1 = w.compute_momentum();
        let (vl, vr) = (w.bodies[1].vx, w.bodies[4].vx);
        record(
            "center_of_percussion",
            "2L/3 Zero Top Recoil & ΔE/ΔP/ΔLz",
            vl.abs() < 0.01 && vr < -1.0 && (e1 - e0).abs() < 0.01 && (m1.px - m0.px).abs() < 1e-8,
            format!("v_left={vl:.5}, v_right={vr:.3}, ΔE={:.2e}J", (e1 - e0).abs()),
        );
    }

    // 29. rocket_propulsion
    {
        let mut w = PhysicsWorld::new();
        build_template("rocket_propulsion", &mut w);
        let cm0 = w.compute_center_of_mass();
        step_s(&mut w, 2.8);
        let mom = w.compute_momentum();
        let cm1 = w.compute_center_of_mass();
        let vr_exp = (16.0 * 1.2 + 9.0 * 2.6) / 3.0;
        let vr = w.bodies[0].vx;
        record(
            "rocket_propulsion",
            "P=0, CoM fixed, v_r=ΣFΔt/M",
            (vr - vr_exp).abs() < 0.02 && mom.px.abs() < 1e-10 && (cm1.x - cm0.x).abs() < 1e-10,
            format!("v_r={vr:.4}({vr_exp:.4}), Px={:.2e}, Δx_cm={:.2e}", mom.px, (cm1.x - cm0.x).abs()),
        );
    }

    // ==================== VII. CURVED TRACKS, MECHANISMS & OSCILLATIONS (14) ====================

    // 30. loop_coaster
    {
        let mut w = PhysicsWorld::new();
        build_template("loop_coaster", &mut w);
        let e0 = w.compute_energies().total;
        let (y0_c, v0_c) = (w.bodies[2].y, w.bodies[2].vx);
        let mut max_y = 0.0_f64;
        let mut v_at_apex = 0.0_f64;
        for _ in 0..150 {
            w.step(1.0 / 60.0);
            if w.bodies[2].y > max_y {
                max_y = w.bodies[2].y;
                v_at_apex = w.bodies[2].vx.hypot(w.bodies[2].vy);
            }
        }
        let e1 = w.compute_energies().total;
        let v_apex_exp = (v0_c * v0_c - 2.0 * 9.81 * (max_y - y0_c)).max(0.0).sqrt();
        record(
            "loop_coaster",
            "Apex v=√(v0²-2gΔh) & ΔE≈0",
            max_y > 3.85 && (v_at_apex - v_apex_exp).abs() < 0.08 && (e1 - e0).abs() < 0.08,
            format!("max_y={max_y:.3}m, v_apex={v_at_apex:.4}({v_apex_exp:.4}), ΔE={:.5}J", (e1 - e0).abs()),
        );
    }

    // 31. rope_vs_rod
    {
        let mut w = PhysicsWorld::new();
        build_template("rope_vs_rod", &mut w);
        let e0 = w.compute_energies().total;
        let mut min_r_rope = 2.0_f64;
        let mut max_y_rod = 0.0_f64;
        let mut v_rod_apex = 0.0_f64;
        for _ in 0..90 {
            w.step(1.0 / 60.0);
            let r_rp = (w.bodies[0].x - (-3.0)).hypot(w.bodies[0].y - 2.6);
            min_r_rope = min_r_rope.min(r_rp);
            if w.bodies[1].y > max_y_rod {
                max_y_rod = w.bodies[1].y;
                v_rod_apex = w.bodies[1].vx.hypot(w.bodies[1].vy);
            }
        }
        let e1 = w.compute_energies().total;
        let v_top_exp = (9.25_f64.powi(2) - 4.0 * 9.81 * 2.0).sqrt();
        record(
            "rope_vs_rod",
            "Slack Rope (r<L) vs Rod Apex",
            min_r_rope < 1.65 && (max_y_rod - 4.6).abs() < 0.01 && (v_rod_apex - v_top_exp).abs() < 0.06 && (e1 - e0).abs() < 0.02,
            format!("rope_r={min_r_rope:.3}m, v_top={v_rod_apex:.4}({v_top_exp:.4}), ΔE={:.5}J", (e1 - e0).abs()),
        );
    }

    // 32. movable_bowl
    {
        let mut w = PhysicsWorld::new();
        build_template("movable_bowl", &mut w);
        let e0 = w.compute_energies().total;
        let y0_ball = w.bodies[1].y;
        let mut min_y_ball = y0_ball;
        let mut v_bot_ball = 0.0;
        let mut v_bot_bowl = 0.0;
        for _ in 0..90 {
            w.step(1.0 / 60.0);
            if w.bodies[1].y < min_y_ball {
                min_y_ball = w.bodies[1].y;
                v_bot_ball = w.bodies[1].vx;
                v_bot_bowl = w.bodies[0].vx;
            }
        }
        let e1 = w.compute_energies().total;
        let px1 = w.compute_momentum().px;
        let dh = y0_ball - min_y_ball;
        let v_ball_exp = (2.0 * 9.81 * dh * (6.0 / 8.0)).sqrt();
        record(
            "movable_bowl",
            "Px=0, ΔE=0 & Recoil Speed",
            px1.abs() < 0.01 && (e1 - e0).abs() < 0.06 && (v_bot_ball - v_ball_exp).abs() < 0.08 && (2.0 * v_bot_ball + 6.0 * v_bot_bowl).abs() < 0.02,
            format!("v_ball={v_bot_ball:.4}({v_ball_exp:.4}), Px={px1:.5}, ΔE={:.5}J", (e1 - e0).abs()),
        );
    }

    // 33. dome_detach
    {
        let mut w = PhysicsWorld::new();
        build_template("dome_detach", &mut w);
        let e0 = w.compute_energies().total;
        let r_eff = 3.2 + 0.1 + 0.15;
        let mut cos_det = None;
        for _ in 0..1800 {
            w.step(1.0 / 600.0);
            if w.time > 0.3 && w.bodies[2].contact_normal_mag < 1e-4 {
                cos_det = Some(w.bodies[2].y / r_eff);
                break;
            }
        }
        let e1 = w.compute_energies().total;
        let exp_cos = (2.0 / 3.0) * 0.04_f64.cos();
        record(
            "dome_detach",
            "Exact Detachment cosθ=2/3",
            cos_det.map(|c| (c - exp_cos).abs() < 0.012).unwrap_or(false) && (e1 - e0).abs() < 0.02,
            format!("cosθ={:.5} (exp {exp_cos:.5}), ΔE={:.5}J", cos_det.unwrap_or(-1.0), (e1 - e0).abs()),
        );
    }

    // 34. incline_wedge
    {
        let mut w = PhysicsWorld::new();
        build_template("incline_wedge", &mut w);
        let e0 = w.compute_energies().total;
        step_s(&mut w, 0.7);
        let e1 = w.compute_energies().total;
        let px1 = w.compute_momentum().px;
        let (vw, vs) = (w.bodies[1].vx, w.bodies[2].vx);
        record(
            "incline_wedge",
            "Movable Wedge Recoil Px=0 & ΔE=0",
            px1.abs() < 0.015 && (e1 - e0).abs() < 0.04 && vw < -0.2 && vs > 0.5,
            format!("vw={vw:.3}, vs={vs:.3}, Px={px1:.5}, ΔE={:.5}J", (e1 - e0).abs()),
        );
    }

    // 35. projectile
    {
        let mut w = PhysicsWorld::new();
        build_template("projectile", &mut w);
        let (x0_p, y0_p) = (w.bodies[2].x, w.bodies[2].y);
        let mut apex_sim = [0.0_f64; 3];
        let mut land_r: [Option<f64>; 3] = [None; 3];
        for _ in 0..150 {
            let prev_ys = [w.bodies[1].y, w.bodies[2].y, w.bodies[3].y];
            let prev_xs = [w.bodies[1].x, w.bodies[2].x, w.bodies[3].x];
            let prev_vys = [w.bodies[1].vy, w.bodies[2].vy, w.bodies[3].vy];
            w.step(1.0 / 60.0);
            for i in 0..3 {
                let pb = &w.bodies[i + 1];
                apex_sim[i] = apex_sim[i].max(pb.y - y0_p);
                if land_r[i].is_none()
                    && w.time > 0.35
                    && ((prev_vys[i] < 0.0 && pb.vy > 0.0) || (prev_ys[i] > y0_p && pb.y <= y0_p))
                {
                    land_r[i] = Some(0.5 * (prev_xs[i] + pb.x) - x0_p);
                }
            }
        }
        let r30_exp = (121.0 * 60.0_f64.to_radians().sin()) / 9.81;
        let r45_exp = 121.0 / 9.81;
        let h45_exp = (11.0 * 45.0_f64.to_radians().sin()).powi(2) / (2.0 * 9.81);
        record(
            "projectile",
            "R30=R60, R45=v0²/g, H45=v0²/4g",
            land_r.iter().all(|r| r.is_some())
                && (land_r[0].unwrap() - r30_exp).abs() < 0.25
                && (land_r[1].unwrap() - r45_exp).abs() < 0.25
                && (land_r[2].unwrap() - r30_exp).abs() < 0.25
                && (apex_sim[1] - h45_exp).abs() < 0.03,
            format!("R=({:.2},{:.2},{:.2}), H45={:.3}({h45_exp:.3})", land_r[0].unwrap_or(0.0), land_r[1].unwrap_or(0.0), land_r[2].unwrap_or(0.0), apex_sim[1]),
        );
    }

    // 36. coupled_modes
    {
        let mut w = PhysicsWorld::new();
        build_template("coupled_modes", &mut w);
        let e0 = w.compute_energies().total;
        let w1 = (36.0 / 3.0_f64).sqrt();
        let w2 = ((36.0 + 15.0) / 3.0_f64).sqrt();
        let t_beat = PI / (w2 - w1);
        step_s(&mut w, t_beat);
        let e1 = w.compute_energies().total;
        let m1 = &w.bodies[0];
        let m2 = &w.bodies[1];
        let e_m1 = m1.kinetic_energy() + 0.5 * 36.0 * (m1.x + 2.0).powi(2);
        let e_m2 = m2.kinetic_energy() + 0.5 * 36.0 * (m2.x - 2.0).powi(2);
        record(
            "coupled_modes",
            "Normal Mode Beat Transfer & ΔE=0",
            (e1 - e0).abs() < 1e-4 && e_m2 > e_m1 * 15.0,
            format!("E_m1={e_m1:.4}J vs E_m2={e_m2:.3}J, ΔE={:.2e}J", (e1 - e0).abs()),
        );
    }

    // 37. forced_resonance
    {
        let mut w = PhysicsWorld::new();
        build_template("forced_resonance", &mut w);
        let (mut max_res, mut max_off) = (0.0_f64, 0.0_f64);
        for _ in 0..300 {
            w.step(1.0 / 60.0);
            max_res = max_res.max(w.bodies[0].x.abs());
            max_off = max_off.max(w.bodies[1].x.abs());
        }
        let a_res_exp = (6.0 * 5.0) / (2.0 * 2.5 * 4.0);
        let a_off_bound = (2.0 * 6.0) / (2.5 * (16.0 - (TAU * 1.18).powi(2)).abs());
        record(
            "forced_resonance",
            "Resonant Growth vs Off-Res Bound",
            (max_res - a_res_exp).abs() < 0.15 && max_off <= a_off_bound + 0.05 && max_res > max_off * 5.0,
            format!("A_res={max_res:.3}m({a_res_exp:.2}), A_off={max_off:.3}m"),
        );
    }

    // 38. double_pendulum
    {
        let mut w = PhysicsWorld::new();
        build_template("double_pendulum", &mut w);
        let e0 = w.compute_energies().total;
        let t_exp = TAU * (w.bodies[2].inertia / 40.0).sqrt();
        let mut t_peak = 0.0;
        for _ in 0..120 {
            let prev_w = w.bodies[2].omega;
            w.step(1.0 / 60.0);
            let cur_w = w.bodies[2].omega;
            if w.time > 0.9 && prev_w > 0.0 && cur_w <= 0.0 {
                let frac = prev_w / (prev_w - cur_w);
                t_peak = (w.time - 1.0 / 60.0) + frac / 60.0;
                break;
            }
        }
        let e1 = w.compute_energies().total;
        record(
            "double_pendulum",
            "Double Pendulum ΔE & Torsion T",
            (t_peak - t_exp).abs() < 0.005 && (e1 - e0).abs() < 0.015,
            format!("T={t_peak:.5}s({t_exp:.5}s), ΔE={:.3e}J", (e1 - e0).abs()),
        );
    }

    // 39. slider_crank
    {
        let mut w = PhysicsWorld::new();
        build_template("slider_crank", &mut w);
        let e0 = w.compute_energies().total;
        step_s(&mut w, 1.2);
        let e1 = w.compute_energies().total;
        let ratio_sim = w.bodies[1].omega / w.bodies[0].omega;
        let ratio_exp = -0.7 / 1.2;
        let (len_err, pist_y) = {
            let rod = w.constraints.iter().find(|c| matches!(c, Constraint::Rod(_))).unwrap();
            let (pa, pb) = rod.world_anchors(&w.bodies, &w.body_index);
            let target_len = match rod {
                Constraint::Rod(d) => d.length,
                _ => 0.0,
            };
            (((pb.x - pa.x).hypot(pb.y - pa.y) - target_len).abs(), w.bodies[2].y)
        };
        record(
            "slider_crank",
            "Gear ω2/ω1=-R1/R2, Rod & ΔE=0",
            (ratio_sim - ratio_exp).abs() < 1e-6 && len_err < 1e-6 && (pist_y - 2.4).abs() < 1e-6 && (e1 - e0).abs() < 0.01,
            format!("ratio={ratio_sim:.5}({ratio_exp:.5}), rod_err={len_err:.2e}, ΔE={:.3e}J", (e1 - e0).abs()),
        );
    }

    // 40. atwood
    {
        let mut w = PhysicsWorld::new();
        build_template("atwood", &mut w);
        step_s(&mut w, 0.5);
        let a_sim = -w.bodies[1].vy / w.time;
        let a_exp = 0.25 * 9.81;
        let t_exp = 3.75 * 9.81;
        let tension = match w.constraints.iter().find(|c| matches!(c, Constraint::Pulley(_))).unwrap() {
            Constraint::Pulley(p) => p.tension,
            _ => 0.0,
        };
        record(
            "atwood",
            "a=¼g, T=36.79N & SHM Spring",
            (a_sim - a_exp).abs() < 5e-3 && (tension - t_exp).abs() < 0.03,
            format!("a={a_sim:.5}({a_exp:.5}), T={tension:.4}N({t_exp:.4}N)"),
        );
    }

    // 41. incline_pulley
    {
        let mut w = PhysicsWorld::new();
        build_template("incline_pulley", &mut w);
        step_s(&mut w, 0.45);
        let a_exp = (3.2 - 2.0) * 9.81 / 7.2;
        let t_exp = 3.2 * (9.81 - a_exp);
        let a_sim = -w.bodies[2].vy / w.time;
        let tension = match w.constraints.iter().find(|c| matches!(c, Constraint::Pulley(_))).unwrap() {
            Constraint::Pulley(p) => p.tension,
            _ => 0.0,
        };
        record(
            "incline_pulley",
            "a=(m2-m1sin30)g/M & T=m2(g-a)",
            (a_sim - a_exp).abs() < 0.02 && (tension - t_exp).abs() < 0.12,
            format!("a={a_sim:.5}({a_exp:.5}), T={tension:.3}N({t_exp:.3}N)"),
        );
    }

    // 42. linkage
    {
        let mut w = PhysicsWorld::new();
        build_template("linkage", &mut w);
        let e0 = w.compute_energies().total;
        step_s(&mut w, 1.5);
        let e1 = w.compute_energies().total;
        let mut max_gap = 0.0_f64;
        for c in &w.constraints {
            let (pa, pb) = c.world_anchors(&w.bodies, &w.body_index);
            max_gap = max_gap.max((pb.x - pa.x).hypot(pb.y - pa.y));
        }
        record(
            "linkage",
            "4-Bar Pin Closure & ΔE≈0",
            max_gap < 1e-6 && (e1 - e0).abs() < 0.02,
            format!("max_gap={max_gap:.2e}m, ΔE={:.3e}J", (e1 - e0).abs()),
        );
    }

    // 43. rolling_race
    {
        let mut w = PhysicsWorld::new();
        build_template("rolling_race", &mut w);
        let e0 = w.compute_energies().total;
        step_s(&mut w, 1.2);
        let e1 = w.compute_energies().total;
        let a0 = 9.81 * 18.0_f64.to_radians().sin();
        let (b1, b2, b3) = (&w.bodies[1], &w.bodies[3], &w.bodies[5]);
        let r1 = b1.vx.hypot(b1.vy) / (w.time * a0);
        let r2 = b2.vx.hypot(b2.vy) / (w.time * a0);
        let r3 = b3.vx.hypot(b3.vy) / (w.time * a0);
        let slip_cyl = (b2.vx.hypot(b2.vy) - b2.omega.abs() * b2.radius).abs();
        let slip_hp = (b3.vx.hypot(b3.vy) - b3.omega.abs() * b3.radius).abs();
        record(
            "rolling_race",
            "a=1:2/3:1/2, v=|ω|R & Q=0",
            (r1 - 1.0).abs() < 0.01 && (r2 - 2.0 / 3.0).abs() < 0.01 && (r3 - 0.5).abs() < 0.01
                && slip_cyl < 0.015 && slip_hp < 0.015 && w.thermal_loss < 0.01 && (e1 - e0).abs() < 0.02,
            format!("ratios=({r1:.4},{r2:.4},{r3:.4}), slip=({slip_cyl:.4},{slip_hp:.4}), Q={:.4}J", w.thermal_loss),
        );
    }

    // ==================== VIII. CELESTIAL & NON-INERTIAL (5) ====================

    // 44. kepler_orbit (4th-Order Yoshida!)
    {
        let mut w = PhysicsWorld::new();
        build_template("kepler_orbit", &mut w);
        let e0 = w.compute_energies().total;
        let m0 = w.compute_momentum();
        step_s(&mut w, 3.0);
        let e1 = w.compute_energies().total;
        let m1 = w.compute_momentum();
        record(
            "kepler_orbit",
            "1/r² Gravity ΔE=0, ΔLz=0, P=0",
            (e1 - e0).abs() < 1e-10 && (m1.lz - m0.lz).abs() < 1e-10 && m1.p_mag < 1e-10,
            format!("ΔE={:.2e}J, ΔLz={:.2e}, |P|={:.2e} (Yoshida={})", (e1 - e0).abs(), (m1.lz - m0.lz).abs(), m1.p_mag, w.last_step_used_yoshida),
        );
    }

    // 45. gravity_slingshot (4th-Order Yoshida!)
    {
        let mut w = PhysicsWorld::new();
        build_template("gravity_slingshot", &mut w);
        let (jup, probe) = (&w.bodies[0], &w.bodies[1]);
        let v0_pr = probe.vx.hypot(probe.vy);
        let v_rel0 = (probe.vx - jup.vx).hypot(probe.vy - jup.vy);
        let r0 = (probe.x - jup.x).hypot(probe.y - jup.y);
        let eps_rel = 0.5 * v_rel0 * v_rel0 - (w.g_const * (jup.mass + probe.mass)) / r0;
        let e0 = w.compute_energies().total;
        let m0 = w.compute_momentum();
        step_s(&mut w, 4.0);
        let vf_pr = w.bodies[1].vx.hypot(w.bodies[1].vy);
        let df = (w.bodies[1].x - w.bodies[0].x).hypot(w.bodies[1].y - w.bodies[0].y);
        let e1 = w.compute_energies().total;
        let m1 = w.compute_momentum();
        record(
            "gravity_slingshot",
            "Hyperbolic Gravity Assist (ε>0)",
            eps_rel > 0.0 && df > 14.0 && vf_pr > 7.2 && (e1 - e0).abs() < 1e-5 && (m1.px - m0.px).abs() < 1e-10,
            format!("v {v0_pr:.2}->{vf_pr:.2}, ΔE={:.2e}J (Yoshida={})", (e1 - e0).abs(), w.last_step_used_yoshida),
        );
    }

    // 46. lagrange_trojan (4th-Order Yoshida!)
    {
        let mut w = PhysicsWorld::new();
        build_template("lagrange_trojan", &mut w);
        let e0 = w.compute_energies().total;
        let lz0 = w.compute_momentum().lz;
        step_s(&mut w, 4.0);
        let e1 = w.compute_energies().total;
        let lz1 = w.compute_momentum().lz;
        let d13 = (w.bodies[2].x - w.bodies[0].x).hypot(w.bodies[2].y - w.bodies[0].y);
        let d23 = (w.bodies[2].x - w.bodies[1].x).hypot(w.bodies[2].y - w.bodies[1].y);
        record(
            "lagrange_trojan",
            "L4 Routh Stability & ΔE/ΔLz=0",
            (d13 - 4.2).abs() < 0.45 && (d23 - 4.2).abs() < 0.65 && (e1 - e0).abs() < 1e-10 && (lz1 - lz0).abs() < 1e-10,
            format!("d13={d13:.3}m, d23={d23:.3}m, ΔE={:.2e}J, ΔLz={:.2e}", (e1 - e0).abs(), (lz1 - lz0).abs()),
        );
    }

    // 47. three_body_fig8 (4th-Order Yoshida!)
    {
        let mut w = PhysicsWorld::new();
        build_template("three_body_fig8", &mut w);
        let p0_s1 = (w.bodies[0].x, w.bodies[0].y);
        let e0 = w.compute_energies().total;
        let t_period = 6.32591398 * (3.6_f64.powi(3) / (9.0 * 4.0)).sqrt();
        step_s(&mut w, t_period);
        let e1 = w.compute_energies().total;
        let ret_err = (w.bodies[0].x - p0_s1.0).hypot(w.bodies[0].y - p0_s1.1);
        record(
            "three_body_fig8",
            "Figure-8 Exact Period Return",
            ret_err < 0.05 && (e1 - e0).abs() < 1e-10,
            format!("T={t_period:.4}s, ret_err={ret_err:.5}m, ΔE={:.2e}J (Yoshida={})", (e1 - e0).abs(), w.last_step_used_yoshida),
        );
    }

    // 48. coriolis_frame (4th-Order Yoshida with exact symmetric Boris!)
    {
        let mut w = PhysicsWorld::new();
        build_template("coriolis_frame", &mut w);
        let om = w.frame_omega;
        let jacobi_foucault = |world: &PhysicsWorld| -> f64 {
            let f = &world.bodies[3];
            let d = f.x.hypot(f.y - 2.6);
            let es = 0.5 * 26.0 * (d - 0.05).powi(2);
            let ek = f.kinetic_energy();
            let uc = -0.5 * f.mass * om * om * (f.x * f.x + f.y * f.y);
            ek + es + uc
        };
        let j0 = jacobi_foucault(&w);
        step_s(&mut w, 1.0);
        let t = w.time;
        let xi = -om * 0.45 * t;
        let yi = 0.45 + 4.2 * t;
        let (st, ct) = (-om * t).sin_cos();
        let x_exp = xi * ct - yi * st;
        let y_exp = xi * st + yi * ct;
        let cor_err = (w.bodies[1].x - x_exp).hypot(w.bodies[1].y - y_exp);
        let j1 = jacobi_foucault(&w);
        record(
            "coriolis_frame",
            "Exact Rotating Trajectory & Jacobi",
            cor_err < 1e-8 && (j1 - j0).abs() < 1e-8,
            format!("cor_err={cor_err:.2e}m, ΔE_Jacobi={:.2e}J (Yoshida={})", (j1 - j0).abs(), w.last_step_used_yoshida),
        );
    }

    let all_keys: HashSet<&'static str> = ALL_CLASSICAL_TEMPLATES.iter().map(|m| m.key).collect();
    assert_eq!(all_keys.len(), 48, "Expected 48 classical templates");
    assert_eq!(tested_keys, all_keys, "Not all 48 models were audited");

    println!("\n=== RUST 48-MODEL AUDIT SUMMARY: {passed}/48 PASSED, {failed} FAILED ===");
    assert!(failures.is_empty(), "Failures:\n{}", failures.join("\n"));
}

#[test]
fn verify_shm_freefall_and_all_48_json_roundtrip_perf() {
    // Textbook Free-Fall & SHM ultra-precision checks
    let mut w = PhysicsWorld::new();
    let mut b = RigidBody {
        shape: ShapeKind::Particle,
        x: 0.0,
        y: 20.0,
        custom_mass: true,
        mass: 2.0,
        ..Default::default()
    };
    b.apply_material_preset("ideal");
    b.custom_mass = true;
    b.mass = 2.0;
    w.add_body(b);
    w.capture_authored_state();
    step_s(&mut w, 1.0);
    assert!((w.bodies[0].y - (20.0 - 0.5 * 9.81)).abs() < 1e-11);
    assert!((w.bodies[0].vy - (-9.81)).abs() < 1e-11);

    // SHM Period with 4th-order Yoshida
    let mut w2 = PhysicsWorld::new();
    w2.gravity_x = 0.0;
    w2.gravity_y = 0.0;
    let m_shm = 2.0_f64;
    let k_shm = 32.0_f64;
    let t_exp = TAU * (m_shm / k_shm).sqrt();
    let mut blk = RigidBody {
        shape: ShapeKind::Particle,
        x: 3.0,
        y: 0.0,
        custom_mass: true,
        mass: m_shm,
        ..Default::default()
    };
    blk.apply_material_preset("ideal");
    blk.custom_mass = true;
    blk.mass = m_shm;
    let bid = w2.add_body(blk);
    w2.add_constraint(Constraint::Spring(SpringJoint {
        body_a_id: None,
        local_a: Vec2::ZERO,
        body_b_id: Some(bid),
        local_b: Vec2::ZERO,
        rest_length: 2.0,
        stiffness: k_shm,
        damping: 0.0,
        ..Default::default()
    }));
    w2.capture_authored_state();
    let e0 = w2.compute_energies().total;
    let mut t_peak = 0.0;
    for _ in 0..((t_exp * 1.3 * 60.0) as usize) {
        let prev_vx = w2.bodies[0].vx;
        w2.step(1.0 / 60.0);
        let vx = w2.bodies[0].vx;
        if w2.time > t_exp * 0.6 && prev_vx > 0.0 && vx <= 0.0 {
            let frac = prev_vx / (prev_vx - vx);
            t_peak = (w2.time - 1.0 / 60.0) + frac / 60.0;
            break;
        }
    }
    let e1 = w2.compute_energies().total;
    println!("SHM T_err={:.3e}s, ΔE={:.3e}J (Yoshida={})", (t_peak - t_exp).abs(), (e1 - e0).abs(), w2.last_step_used_yoshida);
    assert!((t_peak - t_exp).abs() < 1e-4);
    assert!((e1 - e0).abs() < 1e-12);

    // Verify PulleyJoint goes cleanly slack (zero phantom tension) when L_a + r*L_b < total_length
    {
        let mut wp = PhysicsWorld::new();
        wp.gravity_x = 0.0;
        wp.gravity_y = -9.81;
        let a_id = wp.add_body(RigidBody {
            shape: ShapeKind::Box,
            x: -1.0,
            y: 3.0,
            width: 0.5,
            height: 0.5,
            custom_mass: true,
            mass: 2.0,
            ..Default::default()
        });
        let b_id = wp.add_body(RigidBody {
            shape: ShapeKind::Box,
            x: 1.0,
            y: 3.0,
            vy: 4.0, // rising upward while rope has 2m slack!
            width: 0.5,
            height: 0.5,
            custom_mass: true,
            mass: 2.0,
            ..Default::default()
        });
        wp.add_constraint(Constraint::Pulley(physics_core::constraints::PulleyJoint {
            body_a_id: Some(a_id),
            pulley_a: Vec2::new(-1.0, 5.0),
            body_b_id: Some(b_id),
            pulley_b: Vec2::new(1.0, 5.0),
            ratio: 1.0,
            total_length: 6.0, // current len_a + len_b = 4.0 < 6.0 (slack!)
            ..Default::default()
        }));
        wp.capture_authored_state();
        wp.step(1.0 / 60.0);
        let t_slack = match &wp.constraints[0] {
            Constraint::Pulley(p) => p.tension,
            _ => 999.0,
        };
        assert!(t_slack.abs() < 1e-12, "Slack pulley must have zero tension, got {t_slack}");
        // Free-falling body A must accelerate at exact -g while rope is slack
        assert!((wp.bodies[0].vy - (-9.81 / 60.0)).abs() < 1e-10);
    }

    // JSON round-trip + stability + timing across all 48 models
    let mut timings: Vec<(f64, &'static str)> = Vec::new();
    for meta in ALL_CLASSICAL_TEMPLATES {
        let mut world = PhysicsWorld::new();
        build_template(meta.key, &mut world);
        let json = world.to_json_string().expect("serialize .phso");
        world.from_json_str(&json, true).expect("deserialize .phso");

        let t0 = Instant::now();
        for _ in 0..20 {
            world.step(1.0 / 60.0);
        }
        if !world.ray_sources.is_empty() {
            let _ = trace_world_rays(&world.bodies, &world.ray_sources, 32.0);
        }
        let ms = t0.elapsed().as_secs_f64() * 1000.0 / 20.0;
        timings.push((ms, meta.key));

        for b in &world.bodies {
            assert!(
                b.x.is_finite() && b.y.is_finite() && b.vx.is_finite() && b.vy.is_finite() && b.angle.is_finite() && b.omega.is_finite(),
                "Non-finite body state in {}",
                meta.key
            );
        }
        assert!(world.compute_energies().total.is_finite(), "Non-finite energy in {}", meta.key);
    }
    timings.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("Top 6 heaviest models (Rust 240-substep 14,400 Hz, ms/frame):");
    for (ms, k) in timings.iter().take(6) {
        println!("  - {k:<28}: {ms:6.3} ms/frame");
    }
}

#[test]
fn verify_sandbox_yoshida_rotation_guard_and_authored_save() {
    // 1. Fast-spinning rigid bar near static floor under Yoshida must never miss collision contact
    let mut w = PhysicsWorld::new();
    w.gravity_y = 0.0;
    w.yoshida_enabled = true;
    w.add_body(RigidBody {
        name: "floor".into(),
        shape: ShapeKind::Box,
        body_type: BodyType::Static,
        x: 0.0,
        y: -0.5,
        width: 10.0,
        height: 1.0,
        restitution: 1.0,
        ..Default::default()
    });
    w.add_body(RigidBody {
        name: "spinner".into(),
        shape: ShapeKind::Box,
        body_type: BodyType::Dynamic,
        x: 0.0,
        y: 0.9,
        width: 2.4,
        height: 0.25,
        omega: 24.0,
        restitution: 1.0,
        ..Default::default()
    });
    w.capture_authored_state();
    let e0 = w.compute_energies().total;
    for _ in 0..30 {
        w.step(1.0 / 60.0);
    }
    let e1 = w.compute_energies().total;
    assert!(
        w.bodies[1].y > 0.0 && (e1 - e0).abs() < 1e-3,
        "Spinning bar collision under Yoshida guard failed: y={}, ΔE={}",
        w.bodies[1].y,
        (e1 - e0).abs()
    );

    // 2. Saving mid-simulation via to_authored_json_string must preserve clean t=0 authored state
    let mut w2 = PhysicsWorld::new();
    w2.gravity_y = -9.81;
    w2.add_body(RigidBody {
        name: "ball".into(),
        shape: ShapeKind::Circle,
        x: 1.25,
        y: 4.5,
        radius: 0.4,
        ..Default::default()
    });
    w2.capture_authored_state();
    for _ in 0..60 {
        w2.step(1.0 / 60.0);
    }
    assert!(w2.bodies[0].y < 1.0, "Ball should have fallen during playback");
    let authored_json = w2.to_authored_json_string().unwrap();
    let mut w3 = PhysicsWorld::new();
    w3.from_json_str(&authored_json, true).unwrap();
    assert!((w3.bodies[0].y - 4.5).abs() < 1e-12, "Saved model must restore exact t=0 authored y=4.5");
    assert!((w3.bodies[0].vy).abs() < 1e-12, "Saved model must restore exact t=0 authored vy=0");
}

#[test]
fn verify_new_fields_thermostat_emitter_photogate_absorber_and_probe() {
    use physics_core::{AbsorberSink, FieldProbe, FieldZone, ParticleEmitter, Photogate};

    // 1. Conservative central-force field (inv_sq & harmonic) preserves energy under 4th-order Yoshida
    for (law, strength) in [("inv_sq", -18.0_f64), ("harmonic", -4.0_f64)] {
        let mut w = PhysicsWorld::new();
        w.gravity_y = 0.0;
        w.yoshida_enabled = true;
        w.add_field(FieldZone {
            shape: "circle".into(),
            x: 0.0,
            y: 0.0,
            radius: 10.0,
            bz: 0.0,
            central_law: law.into(),
            central_strength: strength,
            ..Default::default()
        });
        w.add_body(RigidBody {
            shape: ShapeKind::Particle,
            x: 2.5,
            y: 0.0,
            vy: 2.1,
            mass: 1.5,
            custom_mass: true,
            ..Default::default()
        });
        w.capture_authored_state();
        let e0 = w.compute_energies().total;
        step_s(&mut w, 1.5);
        let e1 = w.compute_energies().total;
        assert!(w.last_step_used_yoshida, "{law} central field must use 4th-order Yoshida");
        assert!(
            (e1 - e0).abs() < 1e-8,
            "{law} central field energy drift too large: {:.2e}",
            (e1 - e0).abs()
        );
    }

    // 2. Wind field accelerates stationary body toward wind_vx
    {
        let mut w = PhysicsWorld::new();
        w.gravity_y = 0.0;
        w.add_field(FieldZone {
            x: 0.0,
            y: 0.0,
            width: 12.0,
            height: 8.0,
            bz: 0.0,
            wind_vx: 8.0,
            wind_drag: 0.8,
            ..Default::default()
        });
        w.add_body(RigidBody {
            shape: ShapeKind::Circle,
            x: -2.0,
            y: 0.0,
            radius: 0.3,
            mass: 1.0,
            custom_mass: true,
            ..Default::default()
        });
        w.capture_authored_state();
        step_s(&mut w, 0.5);
        assert!(w.bodies[0].vx > 2.5 && w.bodies[0].vx < 8.0, "Wind should accelerate body: vx={}", w.bodies[0].vx);
    }

    // 3. Thermostat wall thermalizes bouncing particle to exact target kT & tracks 1st Law Q
    {
        let mut w = PhysicsWorld::new();
        w.gravity_y = 0.0;
        w.add_body(RigidBody {
            shape: ShapeKind::Box,
            body_type: BodyType::Static,
            x: 0.0,
            y: -0.5,
            width: 8.0,
            height: 1.0,
            restitution: 1.0,
            thermostat_enabled: true,
            thermostat_temp: 9.0,
            ..Default::default()
        });
        w.add_body(RigidBody {
            shape: ShapeKind::Circle,
            x: 0.0,
            y: 0.45,
            vy: -1.0,
            radius: 0.3,
            mass: 2.0,
            custom_mass: true,
            restitution: 1.0,
            ..Default::default()
        });
        w.capture_authored_state();
        let e0 = w.compute_energies().total;
        step_s(&mut w, 0.35);
        let ek = w.bodies[1].kinetic_energy();
        let e1 = w.compute_energies().total;
        assert!((ek - 9.0).abs() < 1e-6, "Thermostat wall must set Ek=9.0 J, got {ek}");
        assert!((e1 - e0).abs() < 1e-6, "Thermostat 1st Law accounting drift: {}", (e1 - e0).abs());
    }

    // 4. Emitter -> Photogate (exact speed & crossing time) -> Absorber -> Probe + JSON round-trip
    {
        let mut w = PhysicsWorld::new();
        w.gravity_y = 0.0;
        w.add_emitter(ParticleEmitter {
            x: -4.0,
            y: 0.0,
            angle: 0.0,
            rate_hz: 4.0,
            speed: 5.0,
            radius: 0.15,
            mass: 1.0,
            max_spawned: 6,
            ..Default::default()
        });
        w.add_photogate(Photogate {
            x: 0.0,
            y: 0.0,
            length: 3.0,
            ..Default::default()
        });
        w.add_absorber(AbsorberSink {
            x: 3.0,
            y: 0.0,
            width: 0.6,
            height: 3.0,
            ..Default::default()
        });
        w.add_probe(FieldProbe { x: 0.0, y: 1.0, ..Default::default() });
        w.add_field(FieldZone { x: 0.0, y: 1.0, width: 4.0, height: 4.0, bz: 2.5, ex: 3.0, ..Default::default() });
        w.capture_authored_state();

        let json = w.to_authored_json_string().unwrap();
        w.from_json_str(&json, true).unwrap();
        assert_eq!(w.emitters.len(), 1);
        assert_eq!(w.photogates.len(), 1);
        assert_eq!(w.absorbers.len(), 1);
        assert_eq!(w.probes.len(), 1);

        let rd = w.sample_probe(0.0, 1.0);
        assert!((rd.bz - 2.5).abs() < 1e-12 && (rd.ex - 3.0).abs() < 1e-12);

        step_s(&mut w, 2.0);
        let pg = &w.photogates[0];
        assert!(pg.trigger_count >= 3, "Photogate should trigger >=3 times, got {}", pg.trigger_count);
        assert!((pg.last_speed - 5.0).abs() < 1e-2, "Photogate speed err: {}", pg.last_speed);
        assert!(w.absorbers[0].absorbed_count >= 2, "Absorber should absorb >=2 particles");
    }
}

#[test]
fn audit_exact_analytical_formulas_for_all_new_classical_features() {
    use physics_core::{AbsorberSink, FieldProbe, FieldZone, ParticleEmitter, Photogate};
    println!("\n=== EXACT ANALYTICAL AUDIT: NEW CLASSICAL FIELDS, WALLS & INSTRUMENTS ===");

    // 1. Exact Quadratic Wind Drag: v(t) = W - (W-v0)/(1 + (k/m)(W-v0)t)
    {
        let (w_spd, v0, kw, m, t_tot) = (10.0_f64, 2.0_f64, 0.75_f64, 1.5_f64, 1.2_f64);
        let mut w = PhysicsWorld::new();
        w.gravity_y = 0.0;
        w.add_field(FieldZone {
            x: 0.0, y: 0.0, width: 40.0, height: 10.0, bz: 0.0,
            wind_vx: w_spd, wind_drag: kw, ..Default::default()
        });
        w.add_body(RigidBody {
            shape: ShapeKind::Particle, x: -10.0, y: 0.0, vx: v0, mass: m, custom_mass: true, ..Default::default()
        });
        w.capture_authored_state();
        let e0 = w.compute_energies().total;
        step_s(&mut w, t_tot);
        let t = w.time;
        let u0 = w_spd - v0;
        let v_exp = w_spd - u0 / (1.0 + (kw / m) * u0 * t);
        let x_exp = -10.0 + w_spd * t - (m / kw) * (1.0 + (kw / m) * u0 * t).ln();
        let e1 = w.compute_energies().total;
        let v_err = (w.bodies[0].vx - v_exp).abs();
        let x_err = (w.bodies[0].x - x_exp).abs();
        let e_err = (e1 - e0).abs();
        println!("[1. Wind Quad Drag]  v_err={v_err:.2e} m/s, x_err={x_err:.2e} m, ΔE={e_err:.2e} J");
        assert!(v_err < 1e-12 && x_err < 1e-7 && e_err < 1e-12);
    }

    // 2. Exact Local Stokes Viscosity (translation + rotation): v(t)=W+(v0-W)e^(-bt), ω(t)=ω0 e^(-0.5bt)
    {
        let (w_spd, v0, om0, b_damp, t_tot) = (4.0_f64, -3.0_f64, 8.0_f64, 1.4_f64, 1.0_f64);
        let mut w = PhysicsWorld::new();
        w.gravity_y = 0.0;
        w.add_field(FieldZone {
            x: 0.0, y: 0.0, width: 40.0, height: 10.0, bz: 0.0,
            wind_vx: w_spd, local_damping: b_damp, ..Default::default()
        });
        w.add_body(RigidBody {
            shape: ShapeKind::Circle, x: 0.0, y: 0.0, vx: v0, omega: om0, radius: 0.5, mass: 2.0, custom_mass: true, ..Default::default()
        });
        w.capture_authored_state();
        let e0 = w.compute_energies().total;
        step_s(&mut w, t_tot);
        let t = w.time;
        let v_exp = w_spd + (v0 - w_spd) * (-b_damp * t).exp();
        let om_exp = om0 * (-0.5 * b_damp * t).exp();
        let x_exp = w_spd * t + ((v0 - w_spd) / b_damp) * (1.0 - (-b_damp * t).exp());
        let e1 = w.compute_energies().total;
        let v_err = (w.bodies[0].vx - v_exp).abs();
        let om_err = (w.bodies[0].omega - om_exp).abs();
        let x_err = (w.bodies[0].x - x_exp).abs();
        let e_err = (e1 - e0).abs();
        println!("[2. Local Stokes]    v_err={v_err:.2e} m/s, ω_err={om_err:.2e}, x_err={x_err:.2e} m, ΔE={e_err:.2e} J");
        assert!(v_err < 1e-11 && om_err < 1e-11 && x_err < 1e-7 && e_err < 1e-12);
    }

    // 3. Combined Bernoulli ODE (wind_drag + local_damping): u(t) = b*u0*e^(-bt) / (b + (k/m)*u0*(1-e^(-bt)))
    {
        let (w_spd, v0, kw, b_damp, m, t_tot) = (9.0_f64, 1.0_f64, 0.5_f64, 0.8_f64, 2.0_f64, 1.5_f64);
        let mut w = PhysicsWorld::new();
        w.gravity_y = 0.0;
        w.add_field(FieldZone {
            x: 0.0, y: 0.0, width: 60.0, height: 10.0, bz: 0.0,
            wind_vx: w_spd, wind_drag: kw, local_damping: b_damp, ..Default::default()
        });
        w.add_body(RigidBody {
            shape: ShapeKind::Particle, x: -20.0, y: 0.0, vx: v0, mass: m, custom_mass: true, ..Default::default()
        });
        w.capture_authored_state();
        let e0 = w.compute_energies().total;
        step_s(&mut w, t_tot);
        let t = w.time;
        let u0 = v0 - w_spd; // negative
        let e_bt = (-b_damp * t).exp();
        let u_mag = (b_damp * u0.abs() * e_bt) / (b_damp + (kw / m) * u0.abs() * (1.0 - e_bt));
        let v_exp = w_spd - u_mag;
        let e1 = w.compute_energies().total;
        let v_err = (w.bodies[0].vx - v_exp).abs();
        let e_err = (e1 - e0).abs();
        println!("[3. Bernoulli Mix]   v_err={v_err:.2e} m/s, ΔE={e_err:.2e} J");
        assert!(v_err < 1e-11 && e_err < 1e-12);
    }

    // 4. Inverse-Square Central Force Field: Exact Circular Orbit Speed, Period, ΔE & ΔLz
    {
        let (k, r0, eps, m) = (-25.0_f64, 3.0_f64, 0.25_f64, 1.2_f64);
        let vc = r0 * (k.abs() / (r0 * r0 + eps * eps).powf(1.5)).sqrt();
        let period = TAU * r0 / vc;
        let mut w = PhysicsWorld::new();
        w.gravity_y = 0.0;
        w.yoshida_enabled = true;
        w.add_field(FieldZone {
            shape: "circle".into(), x: 0.0, y: 0.0, radius: 10.0, bz: 0.0,
            central_law: "inv_sq".into(), central_strength: k, ..Default::default()
        });
        w.add_body(RigidBody {
            shape: ShapeKind::Particle, x: r0, y: 0.0, vx: 0.0, vy: vc, mass: m, custom_mass: true, ..Default::default()
        });
        w.capture_authored_state();
        let e0 = w.compute_energies().total;
        let lz0 = w.compute_momentum().lz;
        step_s(&mut w, period);
        let r1 = w.bodies[0].x.hypot(w.bodies[0].y);
        let theta_sim = w.bodies[0].y.atan2(w.bodies[0].x).rem_euclid(TAU);
        let theta_exp = (vc * w.time / r0).rem_euclid(TAU);
        let d_ang = (theta_sim - theta_exp + PI).rem_euclid(TAU) - PI;
        let e1 = w.compute_energies().total;
        let lz1 = w.compute_momentum().lz;
        println!("[4. Central 1/r²]    Δr={:.2e} m, Δθ={:.2e} rad, ΔE={:.2e} J, ΔLz={:.2e}", (r1 - r0).abs(), d_ang.abs(), (e1 - e0).abs(), (lz1 - lz0).abs());
        assert!((r1 - r0).abs() < 1e-11 && d_ang.abs() < 1e-10 && (e1 - e0).abs() < 1e-12 && (lz1 - lz0).abs() < 1e-12);
    }

    // 5. Isotropic Harmonic Central Field: Exact Analytical 2D Ellipse x=x0 cos(ωt), y=(vy0/ω) sin(ωt)
    {
        let (k, x0, vy0, m) = (-9.0_f64, 3.0_f64, 4.5_f64, 2.0_f64);
        let om = k.abs().sqrt(); // 3.0 rad/s
        let mut w = PhysicsWorld::new();
        w.gravity_y = 0.0;
        w.yoshida_enabled = true;
        w.add_field(FieldZone {
            shape: "circle".into(), x: 0.0, y: 0.0, radius: 10.0, bz: 0.0,
            central_law: "harmonic".into(), central_strength: k, ..Default::default()
        });
        w.add_body(RigidBody {
            shape: ShapeKind::Particle, x: x0, y: 0.0, vx: 0.0, vy: vy0, mass: m, custom_mass: true, ..Default::default()
        });
        w.capture_authored_state();
        let e0 = w.compute_energies().total;
        let lz0 = w.compute_momentum().lz;
        step_s(&mut w, 2.5);
        let t = w.time;
        let x_exp = x0 * (om * t).cos();
        let y_exp = (vy0 / om) * (om * t).sin();
        let pos_err = (w.bodies[0].x - x_exp).hypot(w.bodies[0].y - y_exp);
        let e1 = w.compute_energies().total;
        let lz1 = w.compute_momentum().lz;
        println!("[5. Central Hooke]   pos_err={pos_err:.2e} m, ΔE={:.2e} J, ΔLz={:.2e}", (e1 - e0).abs(), (lz1 - lz0).abs());
        assert!(pos_err < 1e-11 && (e1 - e0).abs() < 1e-12 && (lz1 - lz0).abs() < 1e-12);
    }

    // 6. Thermostat Wall (including inelastic e=0 wall): Exact Ek = kT, Outward Re-emission & 1st Law Δ(Ek+Q)=0
    {
        for &rest in &[1.0_f64, 0.0_f64] {
            let mut w = PhysicsWorld::new();
            w.gravity_y = 0.0;
            w.add_body(RigidBody {
                shape: ShapeKind::Box, body_type: BodyType::Static, x: 0.0, y: -0.5, width: 8.0, height: 1.0,
                restitution: rest, thermostat_enabled: true, thermostat_temp: 12.5, ..Default::default()
            });
            w.add_body(RigidBody {
                shape: ShapeKind::Circle, x: 0.0, y: 0.45, vx: 0.5, vy: -1.5, radius: 0.3, mass: 2.0,
                custom_mass: true, restitution: rest, ..Default::default()
            });
            w.capture_authored_state();
            let e0 = w.compute_energies().total;
            step_s(&mut w, 0.35);
            let ek = w.bodies[1].kinetic_energy();
            let e1 = w.compute_energies().total;
            println!("[6. Thermostat e={rest:.0}] Ek={ek:.6} J (target 12.5), vy={:+.3} m/s, ΔE_1stLaw={:.2e} J", w.bodies[1].vy, (e1 - e0).abs());
            assert!((ek - 12.5).abs() < 1e-9 && w.bodies[1].vy > 0.5 && (e1 - e0).abs() < 1e-9);
        }
    }

    // 7. Photogate Exact Free-Fall Formula: t = sqrt(2Δy/g) = 1.0000s, v = sqrt(2gΔy) = 9.8100 m/s
    {
        let mut w = PhysicsWorld::new();
        w.gravity_y = -9.81;
        w.add_body(RigidBody {
            shape: ShapeKind::Particle, x: 0.0, y: 5.0, vx: 0.0, vy: 0.0, mass: 1.0, custom_mass: true, ..Default::default()
        });
        // Horizontal laser beam (angle = PI/2) at y = 5.0 - 4.905 = 0.095 m => exact drop Δy = 4.905 m
        w.add_photogate(Photogate {
            x: 0.0, y: 0.095, angle: std::f64::consts::FRAC_PI_2, length: 4.0, ..Default::default()
        });
        w.capture_authored_state();
        step_s(&mut w, 1.2);
        let pg = &w.photogates[0];
        let t_err = (pg.last_time - 1.0).abs();
        let v_err = (pg.last_speed - 9.81).abs();
        println!("[7. Photogate g]     t={:.6}s (err {t_err:.2e}s), v={:.6}m/s (err {v_err:.2e}m/s)", pg.last_time, pg.last_speed);
        assert!(pg.trigger_count == 1 && t_err < 1e-5 && v_err < 1e-3);
    }

    // 8. Upright Equilateral Polygon Prism (sides=3, angle=PI): Exact Snell 60° Apex Deviation
    {
        let mut w = PhysicsWorld::new();
        w.add_body(RigidBody {
            shape: ShapeKind::Polygon, body_type: BodyType::Static, x: 0.0, y: 0.0, angle: PI,
            radius: 1.6, sides: 3, optical_mode: "glass".into(), refractive_index: 1.50, dispersion: 0.0,
            ..Default::default()
        });
        w.add_ray_source(physics_core::RaySource {
            x: -3.5, y: 0.0, angle: 0.0, mode: "single".into(), wavelength_nm: 589.0, ..Default::default()
        });
        let segs = trace_world_rays(&w.bodies, &w.ray_sources, 20.0);
        // Horizontal ray hitting left face of upright equilateral triangle (face normal at 150° -> θ1 = 30°)
        let th1 = PI / 6.0;
        let th1p = (th1.sin() / 1.50_f64).asin();
        let th2 = PI / 3.0 - th1p;
        let th2p = (1.50_f64 * th2.sin()).asin();
        let dev_exp = th1 + th2p - PI / 3.0; // exact total downward deviation angle
        let out_seg = segs.iter().find(|s| s.x2 > 3.0 && s.intensity > 0.5).expect("refracted exit ray");
        let dev_sim = -(out_seg.y2 - out_seg.y1).atan2(out_seg.x2 - out_seg.x1);
        let deg_err = (dev_sim - dev_exp).to_degrees().abs();
        println!("[8. Polygon Prism]   δ_sim={:.5}° (exact {:.5}°, err={deg_err:.2e}°)", dev_sim.to_degrees(), dev_exp.to_degrees());
        assert!(deg_err < 1e-4);
    }

    // 9. Emitter + Absorber + Probe exact flux, momentum & energy accounting
    {
        let mut w = PhysicsWorld::new();
        w.gravity_y = 0.0;
        w.add_emitter(ParticleEmitter {
            x: -3.0, y: 0.0, angle: 0.0, rate_hz: 5.0, speed: 6.0, mass: 2.0, radius: 0.15, max_spawned: 5, ..Default::default()
        });
        w.add_absorber(AbsorberSink { x: 2.0, y: 0.0, width: 0.6, height: 3.0, ..Default::default() });
        w.add_probe(FieldProbe { x: 0.0, y: 0.0, ..Default::default() });
        w.capture_authored_state();
        step_s(&mut w, 2.5);
        let ab = &w.absorbers[0];
        let p_exp = 5.0 * 2.0 * 6.0;
        let e_exp = 5.0 * 0.5 * 2.0 * 36.0;
        println!("[9. Emit+Absorb]     N={}, Px={:.3} (exp {p_exp:.3}), E_abs={:.3} (exp {e_exp:.3})", ab.absorbed_count, ab.absorbed_px, ab.absorbed_energy);
        assert_eq!(ab.absorbed_count, 5);
        assert!((ab.absorbed_px - p_exp).abs() < 1e-9 && (ab.absorbed_energy - e_exp).abs() < 1e-9);
    }
}
