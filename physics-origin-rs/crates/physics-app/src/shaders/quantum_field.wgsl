// Real-Time WebGPU 2D Quantum Wavefunction Shader (2D Split-Operator FFT TDSE)
// Renders complex ψ(x,y) via Domain Coloring (Phase + Amplitude), Probability Density |ψ|²,
// Signed Real Wavefront Re(ψ), and Analytical Potential Barriers / Wells V(x,y) across all 12 themes.

struct QuantumUniforms {
    viewport: vec4<f32>,       // left_px, top_px, width_px, height_px
    camera: vec4<f32>,         // cam_x, cam_y, scale_px_per_world, time
    bg_color: vec4<f32>,       // rgb = sRGB canvas color, a = 1.0 if target_is_srgb
    grid_color: vec4<f32>,     // rgb = major grid color, a = effective major grid opacity
    accent_color: vec4<f32>,   // rgb = theme accent color, a = unused
    style_params: vec4<f32>,   // x = style_id (0..7), yzw = axis_tint rgb
    domain_params: vec4<f32>,  // x = half_extent, y = grid_n, z = max_density, w = viz_mode (0=Phase, 1=Prob, 2=Real)
    extra_params: vec4<f32>,   // x = show_grid, y = show_potential, z = v_scale, w = has_state
};

@group(0) @binding(0)
var<uniform> u: QuantumUniforms;

@group(0) @binding(1)
var<storage, read> qfield: array<vec4<f32>>;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) idx: u32) -> VsOut {
    var p = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    var out: VsOut;
    out.pos = vec4<f32>(p[idx], 0.0, 1.0);
    return out;
}

fn grid_line_cov(coord: vec2<f32>, step_w: f32, half_w: f32, aa: f32) -> f32 {
    let g = abs(fract(coord / step_w + 0.5) - 0.5) * step_w;
    let d = min(g.x, g.y);
    return 1.0 - smoothstep(half_w, half_w + aa, d);
}

fn hex_grid_edge_cov(coord: vec2<f32>, hex_scale: f32, thickness: f32) -> f32 {
    let p = coord / max(hex_scale, 1e-4);
    let r = vec2<f32>(1.0, 1.7320508);
    let h = r * 0.5;
    let a = p - r * floor(p / r + 0.5);
    let b = (p - h) - r * floor((p - h) / r + 0.5);
    let gv = select(b, a, dot(a, a) < dot(b, b));
    let ap = abs(gv);
    let d_hex = max(dot(ap, normalize(r)), ap.x);
    let edge_d = abs(0.5 - d_hex) * hex_scale;
    return 1.0 - smoothstep(thickness * 0.4, thickness * 1.35, edge_d);
}

fn hash21(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2<f32>(123.34, 456.21));
    let d = dot(q, q + 45.32);
    return fract((q.x + q.y) * d);
}

fn srgb_to_linear(c: vec3<f32>) -> vec3<f32> {
    let lo = c / 12.92;
    let hi = pow(max((c + vec3<f32>(0.055)) / 1.055, vec3<f32>(0.0)), vec3<f32>(2.4));
    return select(hi, lo, c <= vec3<f32>(0.04045));
}

/// Smooth cyclic phase wheel RGB for complex arg(ψ) ∈ [-π, π].
fn phase_to_rgb(phase: f32, is_light: bool) -> vec3<f32> {
    let h = phase * 0.15915494 + 0.5; // [0, 1]
    // Perceptually balanced cyclic spectrum (cyan -> blue -> magenta -> amber -> emerald)
    let raw = 0.54 + 0.46 * cos(6.2831853 * (h + vec3<f32>(0.0, 0.3333, 0.6667)));
    if (is_light) {
        return clamp(raw * 0.78 + vec3<f32>(0.04), vec3<f32>(0.0), vec3<f32>(1.0));
    }
    return clamp(pow(raw, vec3<f32>(0.88)) * 1.06, vec3<f32>(0.0), vec3<f32>(1.0));
}

/// Scientific probability density ramp |ψ|² ∈ [0, 1].
fn density_ramp(t: f32, is_light: bool, style: i32) -> vec3<f32> {
    let x = clamp(t, 0.0, 1.0);
    if (style == 1) {
        // T1 Tektronix phosphor green-gold ramp
        return mix(vec3<f32>(0.03, 0.34, 0.20), vec3<f32>(0.78, 1.00, 0.84), pow(x, 0.75));
    }
    if (style == 3) {
        // T4 NERV tactical amber-crimson ramp
        let c1 = vec3<f32>(0.68, 0.12, 0.08);
        let c2 = vec3<f32>(1.00, 0.54, 0.06);
        let c3 = vec3<f32>(1.00, 0.94, 0.72);
        return select(mix(c2, c3, (x - 0.55) / 0.45), mix(c1, c2, x / 0.55), x < 0.55);
    }
    if (is_light) {
        let c1 = vec3<f32>(0.22, 0.52, 0.90);
        let c2 = vec3<f32>(0.48, 0.22, 0.78);
        let c3 = vec3<f32>(0.86, 0.16, 0.36);
        return select(mix(c2, c3, (x - 0.55) / 0.45), mix(c1, c2, x / 0.55), x < 0.55);
    }
    let c0 = vec3<f32>(0.10, 0.22, 0.58);
    let c1 = vec3<f32>(0.14, 0.74, 0.92);
    let c2 = vec3<f32>(0.98, 0.82, 0.32);
    let c3 = vec3<f32>(1.00, 0.98, 0.94);
    if (x < 0.42) {
        return mix(c0, c1, x / 0.42);
    } else if (x < 0.78) {
        return mix(c1, c2, (x - 0.42) / 0.36);
    }
    return mix(c2, c3, (x - 0.78) / 0.22);
}

fn sample_qfield_bilinear(wx: f32, wy: f32, half_ext: f32, n_u: u32) -> vec4<f32> {
    let n_f = f32(n_u);
    let dx = (2.0 * half_ext) / max(n_f, 1.0);
    let fx = clamp((wx + half_ext) / dx - 0.5, 0.0, n_f - 1.0001);
    let fy = clamp((wy + half_ext) / dx - 0.5, 0.0, n_f - 1.0001);
    let x0 = u32(floor(fx));
    let y0 = u32(floor(fy));
    let x1 = min(x0 + 1u, n_u - 1u);
    let y1 = min(y0 + 1u, n_u - 1u);
    let tx = fx - f32(x0);
    let ty = fy - f32(y0);

    let q00 = qfield[y0 * n_u + x0];
    let q10 = qfield[y0 * n_u + x1];
    let q01 = qfield[y1 * n_u + x0];
    let q11 = qfield[y1 * n_u + x1];
    let top = mix(q00, q10, tx);
    let bot = mix(q01, q11, tx);
    return mix(top, bot, ty);
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let vp_min = u.viewport.xy;
    let vp_size = max(u.viewport.zw, vec2<f32>(1.0, 1.0));
    let local_px = in.pos.xy - vp_min;
    let center_px = vp_size * 0.5;
    let uv01 = local_px / vp_size;
    let uv = uv01 * 2.0 - 1.0;
    let scale = max(u.camera.z, 1e-4);
    let px_world = 1.0 / scale;

    let wx = u.camera.x + (local_px.x - center_px.x) / scale;
    let wy = u.camera.y - (local_px.y - center_px.y) / scale;
    let w = vec2<f32>(wx, wy);
    let is_light = (u.bg_color.r + u.bg_color.g + u.bg_color.b) > 1.5;
    let style = i32(u.style_params.x + 0.5);

    var col = u.bg_color.rgb;

    // 0. Theme-Specific Procedural Canvas Backdrop
    if (style == 1) {
        let r2 = dot(uv, uv);
        let glow = clamp(1.0 - 0.35 * r2, 0.52, 1.0);
        col = mix(vec3<f32>(0.012, 0.032, 0.020), vec3<f32>(0.038, 0.115, 0.075), glow * 0.65);
    } else if (style == 2) {
        let cell = fract(local_px / 11.0) - 0.5;
        let dot_m = 1.0 - smoothstep(0.11, 0.17, length(cell));
        col = mix(col, vec3<f32>(0.08, 0.08, 0.08), dot_m * 0.055);
    } else if (style == 4) {
        let r2 = dot(uv, uv);
        let warm = clamp(1.0 - 0.38 * r2, 0.48, 1.0);
        col = mix(vec3<f32>(0.045, 0.027, 0.016), vec3<f32>(0.135, 0.092, 0.062), warm * 0.72);
    } else if (style == 5) {
        let g1 = exp(-dot(uv - vec2<f32>(-0.55, -0.50), uv - vec2<f32>(-0.55, -0.50)) * 1.15);
        let g2 = exp(-dot(uv - vec2<f32>(0.65, 0.45), uv - vec2<f32>(0.65, 0.45)) * 1.40);
        col = vec3<f32>(0.035, 0.052, 0.098);
        col += vec3<f32>(0.085, 0.195, 0.340) * g1;
        col += vec3<f32>(0.055, 0.155, 0.240) * g2;
    } else if (style == 7) {
        let n = hash21(floor(local_px * 0.5));
        col += vec3<f32>((n - 0.5) * 0.018);
    }

    // 1. Adaptive Theme-Specific Grid (underneath wavefunction so ψ glows cleanly over grid)
    if (u.extra_params.x > 0.5) {
        let target_world = 96.0 * px_world;
        let p10 = pow(10.0, floor(log(max(target_world, 1e-5)) / log(10.0)));
        var grid_step = p10;
        if (target_world / p10 > 5.0) {
            grid_step = 5.0 * p10;
        } else if (target_world / p10 > 2.0) {
            grid_step = 2.0 * p10;
        }

        if (style == 1) {
            let cov_major = grid_line_cov(w, grid_step, 0.35 * px_world, 0.80 * px_world);
            let cov_axis = max(
                1.0 - smoothstep(0.55 * px_world, 1.35 * px_world, abs(w.y)),
                1.0 - smoothstep(0.55 * px_world, 1.35 * px_world, abs(w.x))
            );
            let a = max(cov_major * u.grid_color.a, cov_axis * 0.46);
            col = mix(col, u.grid_color.rgb, clamp(a, 0.0, 0.72));
        } else if (style == 3) {
            let cov_hex = hex_grid_edge_cov(w, grid_step * 0.75, 1.05 * px_world);
            let cov_axis = max(
                1.0 - smoothstep(0.50 * px_world, 1.30 * px_world, abs(w.y)),
                1.0 - smoothstep(0.50 * px_world, 1.30 * px_world, abs(w.x))
            );
            col = mix(col, u.grid_color.rgb, cov_hex * u.grid_color.a);
            col = mix(col, u.style_params.yzw, cov_axis * 0.36);
        } else if (style == 4) {
            let r = length(w);
            let ring_d = abs(fract(r / grid_step + 0.5) - 0.5) * grid_step;
            let cov_ring = 1.0 - smoothstep(0.35 * px_world, 1.05 * px_world, ring_d);
            let ang = atan2(w.y, w.x);
            let spoke_step = 0.5235988;
            let ang_d = abs(fract(ang / spoke_step + 0.5) - 0.5) * spoke_step * max(r, 0.01);
            let cov_spoke = (1.0 - smoothstep(0.30 * px_world, 0.95 * px_world, ang_d)) * smoothstep(grid_step * 0.35, grid_step * 0.55, r);
            let cov_axis = max(
                1.0 - smoothstep(0.50 * px_world, 1.30 * px_world, abs(w.y)),
                1.0 - smoothstep(0.50 * px_world, 1.30 * px_world, abs(w.x))
            );
            let a = max(max(cov_ring, cov_spoke * 0.65) * u.grid_color.a, cov_axis * 0.30);
            col = mix(col, u.grid_color.rgb, clamp(a, 0.0, 0.65));
        } else {
            let half_step = grid_step * 0.5;
            let cov_mid = grid_line_cov(w, half_step, 0.20 * px_world, 0.75 * px_world);
            let cov_major = grid_line_cov(w, grid_step, 0.35 * px_world, 0.80 * px_world);
            let cov_axis = max(
                1.0 - smoothstep(0.55 * px_world, 1.35 * px_world, abs(w.y)),
                1.0 - smoothstep(0.55 * px_world, 1.35 * px_world, abs(w.x))
            );
            let a_grid = max(cov_mid * 0.24, cov_major) * u.grid_color.a;
            col = mix(col, u.grid_color.rgb, clamp(a_grid, 0.0, 0.62));
            if (cov_axis > 0.001) {
                col = mix(col, u.style_params.yzw, cov_axis * min(u.grid_color.a * 2.1, 0.52));
            }
        }
    }

    // 2. Quantum Simulation Box [-half_extent, +half_extent]²
    let half_ext = max(u.domain_params.x, 1.0);
    let n_u = u32(clamp(u.domain_params.y + 0.5, 16.0, 256.0));
    let max_d = max(u.domain_params.z, 1e-4);
    let viz_mode = i32(u.domain_params.w + 0.5);
    let show_pot = u.extra_params.y > 0.5;
    let v_scale = max(u.extra_params.z, 1.0);
    let has_state = u.extra_params.w > 0.5;

    let box_d = max(abs(wx), abs(wy)) - half_ext;
    if (box_d <= 0.0) {
        let q = sample_qfield_bilinear(wx, wy, half_ext, n_u);
        let re = q.x;
        let im = q.y;
        let hard_mask = clamp(q.z, 0.0, 1.0);
        let rho = max(re * re + im * im, 0.0);
        let v_val = q.w;

        // 2a. Potential Energy Landscape V(x,y)
        if (show_pot && abs(v_val) > 1e-3) {
            if (hard_mask > 0.15) {
                // Crisp architectural hatched slab strictly for solid barriers & slit walls!
                let vn = clamp(abs(v_val) / v_scale, 0.25, 1.0);
                let slab_col = select(
                    vec3<f32>(0.58, 0.66, 0.78),
                    vec3<f32>(0.24, 0.30, 0.42),
                    is_light
                );
                let hatch = smoothstep(0.35, 0.65, sin((local_px.x + local_px.y) * 0.52) * 0.5 + 0.5);
                let fill_a = hard_mask * (vn * select(0.34, 0.28, is_light) + hatch * 0.12);
                col = mix(col, slab_col, clamp(fill_a, 0.0, 0.56));
            } else if (v_val > 0.0) {
                // Smooth positive potential bowls (2D Harmonic Well, Linear Slope, Lattice):
                // Delicate equipotential contour lines + very subtle depth tint (never muddy!)
                let vn = clamp(v_val / (v_scale * 2.2), 0.0, 1.0);
                let bowl_col = select(vec3<f32>(0.36, 0.52, 0.74), vec3<f32>(0.24, 0.38, 0.62), is_light);
                col = mix(col, bowl_col, vn * select(0.13, 0.08, is_light));

                let v_step = max(v_scale * 0.18, 0.8);
                let contour_d = abs(fract(v_val / v_step + 0.5) - 0.5);
                let contour_cov = (1.0 - smoothstep(0.0, 0.055, contour_d)) * smoothstep(0.01, 0.08, vn);
                let contour_col = select(vec3<f32>(0.54, 0.76, 0.98), vec3<f32>(0.22, 0.44, 0.72), is_light);
                col = mix(col, contour_col, contour_cov * select(0.28, 0.24, is_light));
            } else {
                // Attractive well V < 0 (Coulomb atom / quantum dot circular well)
                let vn = clamp((-v_val) / v_scale, 0.0, 1.0);
                let well_col = select(vec3<f32>(0.18, 0.44, 0.68), vec3<f32>(0.24, 0.48, 0.78), is_light);
                col = mix(col, well_col, vn * select(0.28, 0.18, is_light));
                let v_step = max(v_scale * 0.18, 0.5);
                let contour_d = abs(fract((-v_val) / v_step + 0.5) - 0.5);
                let contour_cov = (1.0 - smoothstep(0.0, 0.06, contour_d)) * smoothstep(0.03, 0.15, vn);
                col = mix(col, vec3<f32>(0.38, 0.82, 0.96), contour_cov * 0.28);
            }
        }

        // 2b. Complex Wavefunction ψ(x,y) Visualization (5 Scientific Modes)
        if (has_state) {
            if (viz_mode == 4) {
                // Mode 4: Pauli Spin-1/2 Polarization Sz (q.x = |ψ_↑|², q.y = |ψ_↓|²)
                let rho_up = max(q.x, 0.0);
                let rho_dn = max(q.y, 0.0);
                let rho_tot = rho_up + rho_dn;
                let rho_norm = clamp(rho_tot / max_d, 0.0, 1.0);
                let amp_vis = pow(rho_norm, 0.40);
                let mask = smoothstep(0.004, 0.045, amp_vis);
                if (mask > 0.001) {
                    let pz = (rho_up - rho_dn) / max(rho_tot, 1e-8); // [-1, +1]
                    let c_up = select(vec3<f32>(0.14, 0.84, 0.98), vec3<f32>(0.05, 0.48, 0.88), is_light);
                    let c_mid = select(vec3<f32>(0.96, 0.90, 0.72), vec3<f32>(0.42, 0.36, 0.52), is_light);
                    let c_dn = select(vec3<f32>(0.98, 0.30, 0.60), vec3<f32>(0.84, 0.16, 0.42), is_light);
                    let sp_col = select(
                        mix(c_mid, c_dn, clamp(-pz, 0.0, 1.0)),
                        mix(c_mid, c_up, clamp(pz, 0.0, 1.0)),
                        pz >= 0.0
                    );
                    let peak_glow = pow(rho_norm, 1.6);
                    let final_c = select(
                        mix(sp_col * (0.58 + 0.52 * amp_vis), vec3<f32>(1.0, 0.99, 0.98), peak_glow * 0.35),
                        sp_col,
                        is_light
                    );
                    col = mix(col, final_c, clamp(amp_vis * select(0.95, 0.88, is_light), 0.0, 0.95) * mask);
                }
            } else {
                let rho_norm = clamp(rho / max_d, 0.0, 1.0);
                // Perceptual power curve reveals tunneling tails, diffraction lobes & k-space Bragg peaks!
                let gamma_exp = select(0.40, 0.34, viz_mode == 3);
                let amp_vis = pow(rho_norm, gamma_exp);
                let mask = smoothstep(0.004, 0.045, amp_vis);

                if (mask > 0.001) {
                    if (viz_mode == 0) {
                        // Mode 0: Exact Complex Phase Domain Coloring (arg ψ -> Hue, |ψ| -> Luminance)
                        let ph = atan2(im, re);
                        let ph_rgb = phase_to_rgb(ph, is_light);
                        let peak_glow = pow(rho_norm, 1.6);
                        if (is_light) {
                            let ink = mix(ph_rgb, vec3<f32>(0.08, 0.10, 0.22), peak_glow * 0.22);
                            col = mix(col, ink, clamp(amp_vis * 0.88, 0.0, 0.90) * mask);
                        } else {
                            let lit = mix(ph_rgb * (0.55 + 0.55 * amp_vis), vec3<f32>(1.0, 0.99, 0.98), peak_glow * 0.42);
                            col = mix(col, lit, clamp(amp_vis * 0.94, 0.0, 0.96) * mask);
                        }
                    } else if (viz_mode == 1 || viz_mode == 3) {
                        // Mode 1: Probability Density |ψ(x,y)|²  |  Mode 3: Momentum-Space |φ(kx,ky)|²
                        let ramp = density_ramp(amp_vis, is_light, style);
                        let alpha = clamp(amp_vis * select(0.95, 0.86, is_light), 0.0, 0.95) * mask;
                        col = mix(col, ramp, alpha);
                    } else {
                        // Mode 2: Signed Real Wavefront Re(ψ) (Crests vs Troughs + Crisp Nodal Lines!)
                        let max_amp = sqrt(max_d);
                        let re_n = clamp(re / max(max_amp, 1e-4), -1.0, 1.0);
                        let pos_v = pow(max(re_n, 0.0), 0.65);
                        let neg_v = pow(max(-re_n, 0.0), 0.65);
                        let c_pos = select(vec3<f32>(0.20, 0.82, 0.98), vec3<f32>(0.10, 0.46, 0.88), is_light);
                        let c_neg = select(vec3<f32>(0.98, 0.40, 0.58), vec3<f32>(0.84, 0.20, 0.36), is_light);
                        col = mix(col, c_pos, pos_v * 0.86);
                        col = mix(col, c_neg, neg_v * 0.86);
                    }
                }
            }
        }
    } else {
        // Subtle exterior dim outside the finite FFT quantum box so users see the exact domain extent
        let dim_col = select(vec3<f32>(0.0, 0.0, 0.0), vec3<f32>(0.86, 0.88, 0.91), is_light);
        col = mix(col, dim_col, select(0.28, 0.24, is_light));
    }

    // Crisp domain boundary frame
    let border_cov = 1.0 - smoothstep(0.6 * px_world, 1.8 * px_world, abs(box_d));
    let border_col = mix(u.grid_color.rgb, u.accent_color.rgb, 0.45);
    col = mix(col, border_col, border_cov * 0.62);

    // 3. Post-Grid Theme Framing Accents (CRT Scanlines / Blueprint Double Border)
    if (style == 1) {
        let scan = select(1.0, 0.92, (i32(in.pos.y) % 3) == 0);
        col = col * scan;
    } else if (style == 6) {
        let edge_x = min(local_px.x, vp_size.x - local_px.x);
        let edge_y = min(local_px.y, vp_size.y - local_px.y);
        let edge = min(edge_x, edge_y);
        let b1 = 1.0 - smoothstep(0.6, 1.6, abs(edge - 8.0));
        let b2 = 1.0 - smoothstep(0.5, 1.3, abs(edge - 13.0));
        col = mix(col, vec3<f32>(0.78, 0.92, 1.0), max(b1 * 0.42, b2 * 0.22));
    }

    if (u.bg_color.a > 0.5) {
        col = srgb_to_linear(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)));
    }
    return vec4<f32>(col, 1.0);
}
