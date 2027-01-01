//! Exhaustive Quantitative Analytical Audits for `quantum-core` (2D Split-Operator FFT TDSE).

use quantum_core::{
    BoundaryKind, QuantumDetector, QuantumPotential, QuantumProbe, QuantumWorld, WavePacketSource,
};
use std::f64::consts::PI;

#[test]
fn audit_all_7_exact_quantum_mechanics_formulas() {
    println!("\n=== EXACT ANALYTICAL QUANTUM MECHANICS AUDIT (2D SPLIT-OPERATOR FFT TDSE) ===");

    // 1. Unitarity & Exact Norm Conservation in Periodic & HardWall modes
    for boundary in [BoundaryKind::Periodic, BoundaryKind::HardWall] {
        let mut w = QuantumWorld::with_grid(128, 12.0);
        w.boundary = boundary;
        w.add_packet(WavePacketSource {
            x: -2.0,
            y: 1.0,
            kx: 2.5,
            ky: -1.5,
            sigma_x: 1.4,
            sigma_y: 1.4,
            ..Default::default()
        });
        w.add_potential(QuantumPotential {
            kind: "barrier".into(),
            x: 1.5,
            y: 0.0,
            width: 0.8,
            height: 8.0,
            strength: 12.0,
            ..Default::default()
        });
        w.capture_authored_state();
        for _ in 0..80 {
            w.step(1.0 / 60.0);
        }
        let norm_err = (w.telemetry.norm - 1.0).abs();
        println!("[1. Unitarity {boundary:?}] ||ψ||² err = {norm_err:.2e}");
        assert!(norm_err < 1e-12, "Unitarity violated in {boundary:?}: {norm_err:.2e}");
    }

    // 2. Exact Free Gaussian Wavepacket Spreading, Group Velocity & Heisenberg Uncertainty
    {
        let (x0, sig0, kx0, m, hbar) = (-3.0_f64, 1.2_f64, 3.0_f64, 1.0_f64, 1.0_f64);
        let mut w = QuantumWorld::with_grid(128, 14.0);
        w.boundary = BoundaryKind::Periodic;
        w.hbar = hbar;
        w.mass = m;
        w.add_packet(WavePacketSource {
            x: x0,
            y: 0.0,
            kx: kx0,
            ky: 0.0,
            sigma_x: sig0,
            sigma_y: sig0,
            ..Default::default()
        });
        w.capture_authored_state();
        let h0 = w.telemetry.heisenberg_x;
        let e0 = w.telemetry.total_e;
        assert!(
            (h0 - 0.5 * hbar).abs() < 1e-6,
            "Minimum uncertainty packet must satisfy Δx·Δp = ħ/2 = 0.5, got {h0}"
        );
        for _ in 0..90 {
            w.step(1.0 / 60.0);
        }
        let t = w.time;
        let x_exp = x0 + (hbar * kx0 / m) * t;
        let sig_exp = sig0 * (1.0 + (hbar * t / (2.0 * m * sig0 * sig0)).powi(2)).sqrt();
        let x_err = (w.telemetry.mean_x - x_exp).abs();
        let s_err = (w.telemetry.sigma_x - sig_exp).abs();
        let e_err = (w.telemetry.total_e - e0).abs();
        println!(
            "[2. Free Gaussian]   <x> err={x_err:.2e}, σ(t) err={s_err:.2e}, Δx·Δp={:.4} (>=0.5), ΔE={e_err:.2e}",
            w.telemetry.heisenberg_x
        );
        assert!(x_err < 1e-6 && s_err < 1e-6 && e_err < 1e-11 && w.telemetry.heisenberg_x >= 0.5 * hbar - 1e-6);
    }

    // 3. 2D Harmonic Oscillator: Exact Coherent State (Ehrenfest + Constant Width) & Imaginary-Time Ground State
    {
        let (om, x0, m, hbar) = (1.2_f64, 2.4_f64, 1.0_f64, 1.0_f64);
        let sig_coh = (hbar / (2.0 * m * om)).sqrt();
        let mut w = QuantumWorld::with_grid(128, 10.0);
        w.boundary = BoundaryKind::Periodic;
        w.hbar = hbar;
        w.mass = m;
        w.substeps = 8;
        w.add_potential(QuantumPotential {
            kind: "harmonic_well".into(),
            x: 0.0,
            y: 0.0,
            strength: om,
            strength_y: om,
            ..Default::default()
        });
        w.add_packet(WavePacketSource {
            x: x0,
            y: 0.0,
            kx: 0.0,
            ky: 0.0,
            sigma_x: sig_coh,
            sigma_y: sig_coh,
            ..Default::default()
        });
        w.capture_authored_state();
        let e_exp = hbar * om + 0.5 * m * om * om * x0 * x0;
        for _ in 0..120 {
            w.step(1.0 / 60.0);
        }
        let t = w.time;
        let x_exp = x0 * (om * t).cos();
        let p_exp = -m * om * x0 * (om * t).sin();
        let x_err = (w.telemetry.mean_x - x_exp).abs();
        let p_err = (w.telemetry.mean_px - p_exp).abs();
        let w_err = (w.telemetry.sigma_x - sig_coh).abs();
        let e_err = (w.telemetry.total_e - e_exp).abs();
        println!("[3a. Coherent QHO]   <x> err={x_err:.2e}, <p> err={p_err:.2e}, σ err={w_err:.2e}, <H> err={e_err:.2e}");
        assert!(x_err < 1e-4 && p_err < 1e-4 && w_err < 1e-4 && e_err < 1e-4);

        // 3b. Imaginary-time exact ground state for anisotropic 2D QHO (ωx=1.0, ωy=1.6 => E0 = 1.300000)
        let mut wg = QuantumWorld::with_grid(128, 10.0);
        wg.boundary = BoundaryKind::Periodic;
        wg.add_potential(QuantumPotential {
            kind: "harmonic_well".into(),
            strength: 1.0,
            strength_y: 1.6,
            ..Default::default()
        });
        let e0_sim = wg.solve_ground_state(240, 0.04);
        let e0_exp = 0.5 * (1.0 + 1.6);
        let gs_err = (e0_sim - e0_exp).abs();
        println!("[3b. Imag-Time E0]   E0_sim={e0_sim:.8} (exact {e0_exp:.8}, err={gs_err:.2e})");
        assert!(gs_err < 1e-6);
    }

    // 4. Exact Ehrenfest Theorem in Uniform Force Field V = -Fx * x
    {
        let (fx, x0, kx0, m) = (2.5_f64, -4.0_f64, 1.5_f64, 1.0_f64);
        let mut w = QuantumWorld::with_grid(128, 14.0);
        w.boundary = BoundaryKind::Absorbing;
        w.add_potential(QuantumPotential {
            kind: "linear_slope".into(),
            strength: fx,
            strength_y: 0.0,
            ..Default::default()
        });
        w.add_packet(WavePacketSource {
            x: x0,
            y: 0.0,
            kx: kx0,
            ky: 0.0,
            sigma_x: 1.3,
            sigma_y: 1.3,
            ..Default::default()
        });
        w.capture_authored_state();
        for _ in 0..75 {
            w.step(1.0 / 60.0);
        }
        let t = w.time;
        let p_exp = kx0 + fx * t;
        let x_exp = x0 + (kx0 / m) * t + 0.5 * (fx / m) * t * t;
        let p_err = (w.telemetry.mean_px - p_exp).abs();
        let x_err = (w.telemetry.mean_x - x_exp).abs();
        println!("[4. Ehrenfest F]     <p> err={p_err:.2e}, <x> err={x_err:.2e}");
        assert!(p_err < 1e-3 && x_err < 1e-3);
    }

    // 5. Quantum Tunneling Through Classically Forbidden Barrier (E < V0) vs Exact Transfer-Matrix Integral
    {
        let (k0, sig0, v0, a_bar) = (3.4_f64, 1.25_f64, 7.5_f64, 0.75_f64);
        let e_mean = 0.5 * k0 * k0; // 5.78 < V0 = 7.5 (classically forbidden!)
        assert!(e_mean < v0);
        let mut w = QuantumWorld::with_grid(128, 12.0);
        w.boundary = BoundaryKind::Periodic;
        w.substeps = 8;
        w.add_potential(QuantumPotential {
            kind: "barrier".into(),
            x: 0.0,
            y: 0.0,
            width: a_bar,
            height: 24.0,
            strength: v0,
            ..Default::default()
        });
        w.add_packet(WavePacketSource {
            x: -4.8,
            y: 0.0,
            kx: k0,
            ky: 0.0,
            sigma_x: sig0,
            sigma_y: 2.0,
            ..Default::default()
        });
        w.capture_authored_state();
        for _ in 0..145 {
            w.step(1.0 / 60.0);
        }
        let t_sim = w.telemetry.prob_right;

        // Exact 1D momentum-averaged transfer-matrix transmission integral:
        // |φ̃(k)|² = (2σ²/π)^(1/2) * exp(-2σ² (k - k0)²)
        let n_q = 4000usize;
        let k_lo = (k0 - 5.0 / sig0).max(0.01);
        let k_hi = k0 + 5.0 / sig0;
        let dk = (k_hi - k_lo) / n_q as f64;
        let mut t_exact = 0.0;
        let mut w_tot = 0.0;
        for i in 0..n_q {
            let k = k_lo + (i as f64 + 0.5) * dk;
            let wt = (-2.0 * sig0 * sig0 * (k - k0) * (k - k0)).exp();
            let ek = 0.5 * k * k;
            let tk = if (ek - v0).abs() < 1e-9 {
                1.0 / (1.0 + 0.5 * v0 * a_bar * a_bar)
            } else if ek < v0 {
                let kappa = (2.0 * (v0 - ek)).sqrt();
                let sh = (kappa * a_bar).sinh();
                1.0 / (1.0 + (v0 * v0 * sh * sh) / (4.0 * ek * (v0 - ek)))
            } else {
                let q = (2.0 * (ek - v0)).sqrt();
                let sn = (q * a_bar).sin();
                1.0 / (1.0 + (v0 * v0 * sn * sn) / (4.0 * ek * (ek - v0)))
            };
            t_exact += wt * tk;
            w_tot += wt;
        }
        t_exact /= w_tot;
        println!(
            "[5. Tunneling E<V0]  T_sim={t_sim:.4} (exact transfer-matrix {t_exact:.4}, diff={:.4}), norm={:.6}",
            (t_sim - t_exact).abs(),
            w.telemetry.norm
        );
        assert!(t_sim > 0.05 && (t_sim - t_exact).abs() < 0.06);
    }

    // 6. Young's Double-Slit Quantum Interference Fringes on Detector Screen
    {
        let mut w = QuantumWorld::with_grid(128, 12.0);
        w.boundary = BoundaryKind::Absorbing;
        w.substeps = 8;
        w.add_potential(QuantumPotential {
            kind: "slit_wall".into(),
            x: -0.5,
            y: 0.0,
            width: 0.6,
            height: 22.0,
            strength: 80.0,
            slit_count: 2,
            slit_width: 0.9,
            slit_sep: 2.6,
            ..Default::default()
        });
        w.add_packet(WavePacketSource {
            x: -4.5,
            y: 0.0,
            kx: 4.8,
            ky: 0.0,
            sigma_x: 1.2,
            sigma_y: 2.4,
            ..Default::default()
        });
        w.add_detector(QuantumDetector {
            x: 5.0,
            y: 0.0,
            length: 14.0,
            bins: 64,
            ..Default::default()
        });
        w.capture_authored_state();
        for _ in 0..170 {
            w.step(1.0 / 60.0);
        }
        let prof = &w.detectors[0].profile;
        let center = 0.5 * (prof[31] + prof[32]);
        // Find minimum in the destructive zone between center and side lobe, plus side lobe max
        let side_slice = &prof[33..54];
        let mut first_min = f64::INFINITY;
        let mut min_idx = 0usize;
        for (i, &val) in side_slice.iter().enumerate() {
            if val < first_min {
                first_min = val;
                min_idx = i;
            }
            if i > 1 && val > first_min * 1.15 {
                break;
            }
        }
        let side_max = side_slice[min_idx..].iter().copied().fold(0.0_f64, f64::max);
        let sym_err = (prof[36] - prof[27]).abs() / center.max(1e-12);
        println!(
            "[6. Double-Slit]     center={center:.4}, 1st_min={first_min:.4}, 1st_side_max={side_max:.4}, sym_err={sym_err:.2e}"
        );
        assert!(center > 0.005 && side_max > first_min * 1.35 && sym_err < 1e-3);
    }

    // 7. Probability Current J = (ħ/m) Im(ψ* ∇ψ), Born Collapse & .phso JSON Round-Trip
    {
        let mut w = QuantumWorld::with_grid(128, 12.0);
        w.boundary = BoundaryKind::Periodic;
        w.add_packet(WavePacketSource {
            x: 0.0,
            y: 0.0,
            kx: 3.5,
            ky: -1.2,
            sigma_x: 1.5,
            sigma_y: 1.5,
            ..Default::default()
        });
        let pid = w.add_probe(QuantumProbe { x: 0.0, y: 0.0, radius: 1.5, ..Default::default() });
        w.capture_authored_state();

        let pr = w.probes.iter().find(|p| p.id == pid).unwrap().clone();
        let rd = w.sample_probe(&pr);
        let vx_curr = rd.jx / rd.density_center;
        let vy_curr = rd.jy / rd.density_center;
        // Exact theoretical group velocity J/ρ = (ħ/m) k = (3.5, -1.2), approximated to O(dx⁴) by 4th-order FD!
        let err_vx = (vx_curr - 3.5).abs() / 3.5;
        let err_vy = (vy_curr - (-1.2)).abs() / 1.2;
        println!(
            "[7. Current+Born]    Jx/ρ={vx_curr:.4} (exact 3.5000, rel={err_vx:.2e}), Jy/ρ={vy_curr:.4} (exact -1.2000, rel={err_vy:.2e}), P_Ω={:.4}",
            rd.prob_in_region
        );
        assert!(err_vx < 0.01 && err_vy < 0.01 && rd.prob_in_region > 0.35);

        let hit = w.measure_collapse(42, 0.5).expect("Born measurement");
        assert!((w.telemetry.norm - 1.0).abs() < 1e-10);
        assert!((w.telemetry.mean_x - hit.0).abs() < 0.25 && (w.telemetry.mean_y - hit.1).abs() < 0.25);

        let json = w.to_authored_json_string().unwrap();
        let mut w2 = QuantumWorld::new();
        w2.from_json_str(&json, true).unwrap();
        assert_eq!(w2.packets.len(), 1);
        assert_eq!(w2.probes.len(), 1);
        assert!((w2.telemetry.norm - 1.0).abs() < 1e-12);
    }

    // 8. Uniform Magnetic Field B_z: Quantum Cyclotron Ehrenfest Orbit + Lowest Landau Level E0 = ħωc/2
    {
        let mut w = QuantumWorld::with_grid(128, 12.0);
        w.boundary = BoundaryKind::Periodic;
        w.charge = 1.0;
        w.magnetic_bz = 1.5;
        w.substeps = 12;
        // Start at (0, +2.0) with mechanical velocity vx = +3.0 -> F = q v x B = (0, -4.5) inward toward (0,0)!
        // Clockwise cyclotron circle R_c = v/ω_c = 2.0: x = +Rc sin(ωt), y = +Rc cos(ωt)
        // Symmetric gauge: A_x(y0) = -1/2 B_z y0 = -1.5 -> canonical kx = (Π_x + q A_x)/ħ = 3.0 - 1.5 = 1.5
        w.add_packet(WavePacketSource {
            x: 0.0,
            y: 2.0,
            kx: 1.5,
            ky: 0.0,
            sigma_x: 0.9,
            sigma_y: 0.9,
            ..Default::default()
        });
        w.capture_authored_state();
        let e0 = w.telemetry.total_e;
        let t_tot = 1.6;
        let n_frames = 96;
        for _ in 0..n_frames {
            w.step(t_tot / n_frames as f64);
        }
        let wc = 1.5;
        let rc = 2.0;
        let exp_x = rc * (wc * w.time).sin();
        let exp_y = rc * (wc * w.time).cos();
        let exp_px = 3.0 * (wc * w.time).cos();
        let exp_py = -3.0 * (wc * w.time).sin();
        let pos_err = (w.telemetry.mean_x - exp_x).hypot(w.telemetry.mean_y - exp_y);
        let mom_err = (w.telemetry.mean_px - exp_px).hypot(w.telemetry.mean_py - exp_py);
        let norm_err = (w.telemetry.norm - 1.0).abs();
        let de = (w.telemetry.total_e - e0).abs();
        println!(
            "[8a. Cyclotron Bz]   pos_err={pos_err:.2e}, Π_err={mom_err:.2e}, norm_err={norm_err:.2e}, ΔE={de:.2e}"
        );
        assert!(pos_err < 2e-3 && mom_err < 3e-3 && norm_err < 1e-12 && de < 2e-3);

        // 8b. Exact Lowest Landau Level (LLL) via Imaginary-Time Evolution: E0 = ħ |q Bz| / (2m) = 1.0000
        let mut w_lll = QuantumWorld::with_grid(128, 12.0);
        w_lll.boundary = BoundaryKind::Periodic;
        w_lll.charge = 1.0;
        w_lll.magnetic_bz = 2.0;
        let e_lll = w_lll.solve_ground_state(140, 0.04);
        let lll_err = (e_lll - 1.0).abs();
        println!("[8b. Landau LLL E0]  E0_sim={e_lll:.8} (exact 1.00000000, err={lll_err:.2e})");
        assert!(lll_err < 5e-4);
    }

    // 9. Exact Aharonov-Bohm Double-Slit Topological Phase Shift (B=0 outside core!)
    {
        let run_ab = |flux_quanta: f64| -> f64 {
            let mut w = QuantumWorld::with_grid(128, 12.0);
            w.boundary = BoundaryKind::Absorbing;
            w.substeps = 8;
            w.add_potential(QuantumPotential {
                kind: "slit_wall".to_string(),
                x: -0.6,
                y: 0.0,
                width: 0.6,
                height: 22.0,
                strength: 85.0,
                slit_count: 2,
                slit_width: 0.9,
                slit_sep: 2.8,
                ..Default::default()
            });
            w.add_potential(QuantumPotential {
                kind: "ab_solenoid".to_string(),
                x: 0.45,
                y: 0.0,
                radius: 0.45,
                strength: flux_quanta, // Φ / Φ_0
                ..Default::default()
            });
            w.add_packet(WavePacketSource {
                x: -4.5,
                y: 0.0,
                kx: 4.8,
                ky: 0.0,
                sigma_x: 1.2,
                sigma_y: 2.4,
                ..Default::default()
            });
            w.add_detector(QuantumDetector {
                x: 5.0,
                y: 0.0,
                length: 14.0,
                bins: 64,
                ..Default::default()
            });
            w.capture_authored_state();
            for _ in 0..170 {
                w.step(1.0 / 60.0);
            }
            let p = &w.detectors[0].profile;
            0.5 * (p[31] + p[32])
        };
        let i_0 = run_ab(0.0);
        let i_half = run_ab(0.5);
        let i_one = run_ab(1.0);
        let ratio_half = i_half / i_0.max(1e-12);
        let rel_one = (i_one - i_0).abs() / i_0.max(1e-12);
        println!(
            "[9. Aharonov-Bohm]   I(0)={i_0:.5}, I(0.5Φ₀)={i_half:.5} (ratio={ratio_half:.3}), I(1.0Φ₀)={i_one:.5} (period_err={rel_one:.2e})"
        );
        assert!(i_0 > 0.005 && ratio_half < 0.05 && rel_one < 0.06);
    }

    // 10. Exact Pauli Spin-1/2 SU(2) Larmor Precession & Stern-Gerlach Beam Splitting
    {
        // 10a. Exact Larmor Precession in B_z = 2.0 (ω_L = 2 μ_B B_z / ħ = 4.0)
        let mut w = QuantumWorld::with_grid(64, 10.0);
        w.boundary = BoundaryKind::Periodic;
        w.spin_enabled = true;
        w.mu_b = 1.0;
        w.zeeman_bz = 2.0;
        w.add_packet(WavePacketSource {
            x: 0.0,
            y: 0.0,
            kx: 0.0,
            ky: 0.0,
            sigma_x: 1.5,
            sigma_y: 1.5,
            spin_theta_deg: 90.0,
            spin_phi_deg: 0.0,
            ..Default::default()
        });
        w.capture_authored_state();
        for _ in 0..60 {
            w.step(1.0 / 60.0); // t = 1.0
        }
        let wl = 4.0;
        let exp_sx = 0.5 * (wl * w.time).cos();
        let exp_sy = -0.5 * (wl * w.time).sin();
        let larmor_err = (w.telemetry.spin_sx - exp_sx)
            .abs()
            .max((w.telemetry.spin_sy - exp_sy).abs())
            .max(w.telemetry.spin_sz.abs());
        let norm_err = (w.telemetry.norm - 1.0).abs();
        println!(
            "[10a. Larmor SU(2)]  Sx={:+.6} (exp {:+.6}), Sy={:+.6} (exp {:+.6}), err={larmor_err:.2e}, norm_err={norm_err:.2e}",
            w.telemetry.spin_sx, exp_sx, w.telemetry.spin_sy, exp_sy
        );
        assert!(larmor_err < 1e-12 && norm_err < 1e-13);

        // 10b. Stern-Gerlach Inhomogeneous Magnet Beam Splitting: F_y = ± μ_B G_y
        let mut sg = QuantumWorld::with_grid(128, 12.0);
        sg.boundary = BoundaryKind::Absorbing;
        sg.spin_enabled = true;
        sg.mu_b = 1.0;
        sg.add_potential(QuantumPotential {
            kind: "stern_gerlach".to_string(),
            x: 0.0,
            y: 0.0,
            width: 14.0,
            height: 20.0,
            strength: 2.5, // G_y = 2.5
            strength_y: 0.0,
            ..Default::default()
        });
        sg.add_packet(WavePacketSource {
            x: -3.5,
            y: 0.0,
            kx: 3.5,
            ky: 0.0,
            sigma_x: 1.0,
            sigma_y: 1.0,
            spin_theta_deg: 90.0, // equal |↑⟩ + |↓⟩
            spin_phi_deg: 0.0,
            ..Default::default()
        });
        sg.capture_authored_state();
        for _ in 0..90 {
            sg.step(1.0 / 60.0); // t = 1.5
        }
        let yu = sg.telemetry.mean_y_up;
        let yd = sg.telemetry.mean_y_down;
        let sym = (yu + yd).abs();
        println!(
            "[10b. Stern-Gerlach] <y_↑>={yu:+.4}, <y_↓>={yd:+.4}, sym_err={sym:.2e}, P_↑={:.4}, P_↓={:.4}",
            sg.telemetry.prob_up, sg.telemetry.prob_down
        );
        assert!(yu > 1.5 && yd < -1.5 && sym < 1e-9 && (sg.telemetry.prob_up - 0.5).abs() < 1e-6);
    }

    // 11. Gram-Schmidt Multi-Eigenstate Solver (2D QHO E0..E3) & Double-Well Tunneling Doublet
    {
        let mut w = QuantumWorld::with_grid(128, 10.0);
        w.boundary = BoundaryKind::Periodic;
        w.add_potential(QuantumPotential {
            kind: "harmonic_well".to_string(),
            strength: 0.8,
            strength_y: 1.1,
            ..Default::default()
        });
        let es = w.solve_eigenstate(3, 140, 0.05);
        let exact = [0.95, 1.75, 2.05, 2.55];
        let max_err = es
            .iter()
            .zip(exact.iter())
            .map(|(a, b)| (a - b).abs())
            .fold(0.0_f64, f64::max);
        println!(
            "[11a. Eigenstates]   E_sim=[{:.5}, {:.5}, {:.5}, {:.5}] vs exact [0.95, 1.75, 2.05, 2.55] (max_err={max_err:.2e})",
            es[0], es[1], es[2], es[3]
        );
        assert!(max_err < 2e-4);

        let mut dw = QuantumWorld::with_grid(128, 10.0);
        dw.boundary = BoundaryKind::HardWall;
        dw.add_potential(QuantumPotential {
            kind: "double_well".to_string(),
            strength: 4.5,
            strength_y: 1.2,
            slit_sep: 3.4, // wells at x = ±1.7
            ..Default::default()
        });
        let d_es = dw.solve_eigenstate(1, 140, 0.04);
        let split = d_es[1] - d_es[0];
        println!(
            "[11b. Double-Well]   E0={:.5}, E1={:.5}, tunnel_splitting ΔE={split:.5}",
            d_es[0], d_es[1]
        );
        assert!(split > 0.005 && d_es[0] > 0.5 && d_es[1] < 4.5);
    }

    // 12. Gross-Pitaevskii BEC Nonlinear Conservation + AC Driven Ehrenfest Impulse
    {
        let mut bec = QuantumWorld::with_grid(128, 10.0);
        bec.boundary = BoundaryKind::Periodic;
        bec.g_nonlinear = 8.0;
        bec.substeps = 10;
        bec.add_potential(QuantumPotential {
            kind: "harmonic_well".to_string(),
            strength: 0.9,
            strength_y: 0.9,
            ..Default::default()
        });
        bec.add_packet(WavePacketSource {
            x: 1.2,
            y: 0.0,
            kx: 0.0,
            ky: 0.0,
            sigma_x: 1.0,
            sigma_y: 1.0,
            ..Default::default()
        });
        bec.capture_authored_state();
        let e0 = bec.telemetry.total_e;
        for _ in 0..120 {
            bec.step(1.0 / 60.0);
        }
        let norm_err = (bec.telemetry.norm - 1.0).abs();
        let de = (bec.telemetry.total_e - e0).abs();
        println!(
            "[12a. BEC GPE]       E_GP0={e0:.6}, ΔE_GP={de:.2e}, norm_err={norm_err:.2e}, E_nl={:.4}",
            bec.telemetry.nonlinear_e
        );
        assert!(norm_err < 5e-13 && de < 2e-3 && bec.telemetry.nonlinear_e > 0.1);

        let mut ac = QuantumWorld::with_grid(128, 12.0);
        ac.boundary = BoundaryKind::Periodic;
        ac.ac_drive_fx = 3.0;
        ac.ac_drive_omega = 2.5;
        ac.substeps = 10;
        ac.add_packet(WavePacketSource {
            x: 0.0,
            y: 0.0,
            kx: 0.0,
            ky: 0.0,
            sigma_x: 1.2,
            sigma_y: 1.2,
            ..Default::default()
        });
        ac.capture_authored_state();
        for _ in 0..60 {
            ac.step(1.0 / 60.0); // t = 1.0
        }
        // Exact analytical Ehrenfest impulse: <px(t)> = ∫_0^t F0 cos(ω s) ds = (F0/ω) sin(ω t)
        let exp_px = (3.0 / 2.5) * (2.5 * ac.time).sin();
        let px_err = (ac.telemetry.mean_px - exp_px).abs();
        println!(
            "[12b. AC Driving]    <px>={:.6} (exact {exp_px:.6}, err={px_err:.2e})",
            ac.telemetry.mean_px
        );
        assert!(px_err < 5e-4);
    }

    // 13. Precomputed Propagator Speed Benchmark + Keyframe Scrubbing + 1D Slice + J-Field API
    {
        use std::time::Instant;
        let mut w = QuantumWorld::with_grid(128, 12.0);
        w.add_potential(QuantumPotential {
            kind: "barrier".to_string(),
            x: 0.0,
            y: 0.0,
            width: 0.8,
            height: 20.0,
            strength: 12.0,
            ..Default::default()
        });
        w.add_packet(WavePacketSource {
            x: -4.0,
            y: 0.0,
            kx: 4.0,
            ky: 0.0,
            sigma_x: 1.2,
            sigma_y: 1.2,
            ..Default::default()
        });
        w.capture_authored_state();

        // Warmup 1 frame to build precomputed propagator tables
        w.step(1.0 / 60.0);
        let t0 = Instant::now();
        let n_bench = 30;
        for _ in 0..n_bench {
            w.step(1.0 / 60.0);
        }
        let ms_128 = t0.elapsed().as_secs_f64() * 1000.0 / n_bench as f64;

        // Verify keyframes, 1D cross-section slice & probability current vector field
        assert!(w.keyframes.len() >= 10);
        let slice = w.sample_slice_x(0.0, 96);
        let v_mid = slice[48].2;
        assert!((v_mid - 12.0).abs() < 1e-6, "1D slice must sample exact barrier V0=12.0");
        let jgrid = w.sample_current_grid(12);
        assert!(!jgrid.is_empty());
        let avg_jx: f64 = jgrid.iter().map(|v| v.2).sum::<f64>() / jgrid.len() as f64;
        assert!(avg_jx > 0.0, "Incident packet probability current must flow +x");

        let t_late = w.time;
        w.scrub_to_keyframe(0);
        assert!(w.time < 1e-9 && (w.telemetry.norm - 1.0).abs() < 1e-5);
        w.scrub_to_keyframe(w.keyframes.len() - 1);
        assert!(w.time > 0.5 * t_late);

        // Benchmark 256×256 real-time frame latency
        let mut w256 = QuantumWorld::with_grid(256, 12.0);
        w256.add_packet(WavePacketSource::default());
        w256.capture_authored_state();
        w256.step(1.0 / 60.0);
        let t1 = Instant::now();
        for _ in 0..10 {
            w256.step(1.0 / 60.0);
        }
        let ms_256 = t1.elapsed().as_secs_f64() * 1000.0 / 10.0;
        println!(
            "[13. Perf & APIs]    128²={ms_128:.2} ms/frame ({:.0} FPS), 256²={ms_256:.2} ms/frame ({:.0} FPS), keyframes={}, J_pts={}",
            1000.0 / ms_128.max(0.01),
            1000.0 / ms_256.max(0.01),
            w.keyframes.len(),
            jgrid.len()
        );
    }

    let _ = PI;
}
