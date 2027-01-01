// Real-time GPU Relativistic Spacetime Metric, Kerr Ergosphere, 2.5PN GW Quadrupole & FLRW Hubble Field Shader.
// Supports all 12 themes including warped Hexagonal Honeycomb (T4), CRT Reticle (T1), Polar Compass (T5), and Aurora (T6)!

struct SpacetimeUniforms {
    viewport: vec4<f32>,      // left_px, top_px, width_px, height_px
    camera: vec4<f32>,        // cam_x, cam_y, scale_px_per_world, time
    bg_color: vec4<f32>,      // rgb = sRGB canvas color, a = 1.0 if target_is_srgb
    grid_color: vec4<f32>,    // rgb = major grid color, a = effective major grid opacity
    accent_color: vec4<f32>,
    style_params: vec4<f32>,  // x = style_id, yzw = axis_tint rgb
    bh1: vec4<f32>,           // x, y, r_s, spin_a
    bh2: vec4<f32>,           // x, y, r_s, active
    gw_params: vec4<f32>,     // gw_freq, gw_strain, gw_phi, gw_merged
    cosmo_params: vec4<f32>,  // scale_a, hubble_h, decel_q, cosmology_c
    mode_flags: vec4<f32>,    // mode_id (0=Schw,1=Kerr,2=GW,3=SR,4=FLRW), show_grid, em_bz, em_mag
};

@group(0) @binding(0)
var<uniform> u: SpacetimeUniforms;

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

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let vp_min = u.viewport.xy;
    let vp_size = max(u.viewport.zw, vec2<f32>(1.0, 1.0));
    let local_px = in.pos.xy - vp_min;
    let center_px = vp_size * 0.5;
    let uv = (local_px / vp_size) * 2.0 - 1.0;
    let scale = max(u.camera.z, 1e-4);

    let wx = u.camera.x + (local_px.x - center_px.x) / scale;
    let wy = u.camera.y - (local_px.y - center_px.y) / scale;
    let w = vec2<f32>(wx, wy);

    let mode = i32(u.mode_flags.x + 0.5);
    let show_grid = u.mode_flags.y > 0.5;
    let px_world = 1.0 / scale;
    let is_light = (u.bg_color.r + u.bg_color.g + u.bg_color.b) > 1.5;
    let style = i32(u.style_params.x + 0.5);

    var col = u.bg_color.rgb;

    // 0. Theme-Specific Backdrop Shading
    if (style == 1) {
        let glow = clamp(1.0 - 0.35 * dot(uv, uv), 0.52, 1.0);
        col = mix(vec3<f32>(0.012, 0.032, 0.020), vec3<f32>(0.038, 0.115, 0.075), glow * 0.65);
    } else if (style == 2) {
        let cell = fract(local_px / 11.0) - 0.5;
        let dot_m = 1.0 - smoothstep(0.11, 0.17, length(cell));
        col = mix(col, vec3<f32>(0.08, 0.08, 0.08), dot_m * 0.055);
    } else if (style == 4) {
        let warm = clamp(1.0 - 0.38 * dot(uv, uv), 0.48, 1.0);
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
    } else if (!is_light) {
        let vig = clamp(1.0 - 0.08 * dot(uv, uv), 0.90, 1.0);
        col = col * vig;
    }

    // Spacious adaptive major grid spacing (~96px)
    let target_world = 96.0 * px_world;
    let p10 = pow(10.0, floor(log(max(target_world, 1e-5)) / log(10.0)));
    var grid_step = p10;
    if (target_world / p10 > 5.0) {
        grid_step = 5.0 * p10;
    } else if (target_world / p10 > 2.0) {
        grid_step = 2.0 * p10;
    }

    var sample_coord = w;

    // ==================== 1. SCHWARZSCHILD / KERR METRIC EMBEDDING & FRAME DRAGGING ====================
    if (mode == 0 || mode == 1) {
        let bh_pos = u.bh1.xy;
        let r_s = u.bh1.z;
        let spin_a = u.bh1.w;
        if (r_s > 0.001) {
            let d = w - bh_pos;
            let r = max(length(d), 1e-4);
            let M = 0.5 * r_s;
            let a = spin_a * M;
            let r_plus = M + sqrt(max(0.0, M * M - a * a));

            let pull = (1.15 * r_s) / (r + 0.55 * r_s);
            var warped = d * (1.0 - pull * 0.42);

            var omega_z = 0.0;
            if (mode == 1 && abs(a) > 1e-4) {
                let delta = max(0.05, r * r - 2.0 * M * r + a * a);
                let big_a = (r * r + a * a) * (r * r + a * a) - a * a * delta;
                omega_z = (2.0 * M * a * r) / max(big_a, 1e-4);
                let twist = omega_z * 3.0;
                let ct = cos(twist);
                let st = sin(twist);
                warped = vec2<f32>(
                    warped.x * ct - warped.y * st,
                    warped.x * st + warped.y * ct
                );
            }
            sample_coord = bh_pos + warped;

            let well = clamp(r_s / max(r, r_plus * 1.02), 0.0, 1.0);
            if (is_light) {
                col = mix(col, vec3<f32>(0.85, 0.72, 0.46), 0.16 * well * well);
            } else {
                col += u.accent_color.rgb * (0.14 * well * well * well);
            }

            if (mode == 1 && abs(spin_a) > 1e-4) {
                if (r > r_plus && r < r_s) {
                    let ergo_fill = smoothstep(r_s, r_plus, r);
                    let ang = atan2(d.y, d.x);
                    let swirl = 0.5 + 0.5 * sin(6.0 * (ang - omega_z * u.camera.w) + 4.0 * sign(spin_a) * (r_s / max(r, 0.5)));
                    let ergo_col = select(vec3<f32>(0.68, 0.60, 0.90), vec3<f32>(0.58, 0.48, 0.84), is_light);
                    col = mix(col, ergo_col, (0.14 + 0.10 * swirl) * (0.4 + 0.6 * ergo_fill));
                }
                let ergo_ring = 1.0 - smoothstep(0.5 * px_world, 2.2 * px_world, abs(r - r_s));
                col = mix(col, vec3<f32>(0.76, 0.66, 0.96), 0.64 * ergo_ring);
            }

            let abs_a = clamp(abs(spin_a), 0.0, 0.998);
            let r_ph_pro = 2.0 * M * (1.0 + cos((2.0 / 3.0) * acos(-abs_a)));
            let ph_ring_pro = 1.0 - smoothstep(0.5 * px_world, 2.2 * px_world, abs(r - r_ph_pro));
            col = mix(col, vec3<f32>(0.92, 0.80, 0.54), 0.56 * ph_ring_pro);
            if (mode == 1 && abs_a > 1e-4) {
                let r_ph_ret = 2.0 * M * (1.0 + cos((2.0 / 3.0) * acos(abs_a)));
                let ph_ring_ret = 1.0 - smoothstep(0.5 * px_world, 1.9 * px_world, abs(r - r_ph_ret));
                col = mix(col, vec3<f32>(0.90, 0.56, 0.62), 0.40 * ph_ring_ret);
            }

            let z1 = 1.0 + pow(max(1.0 - abs_a * abs_a, 0.0), 1.0 / 3.0)
                * (pow(1.0 + abs_a, 1.0 / 3.0) + pow(max(1.0 - abs_a, 0.0), 1.0 / 3.0));
            let z2 = sqrt(3.0 * abs_a * abs_a + z1 * z1);
            let r_isco = M * (3.0 + z2 - sqrt(max((3.0 - z1) * (3.0 + z1 + 2.0 * z2), 0.0)));
            let ang_i = atan2(d.y, d.x);
            let dash_i = step(0.0, sin(ang_i * 24.0));
            let isco_ring = (1.0 - smoothstep(0.4 * px_world, 1.9 * px_world, abs(r - r_isco))) * dash_i;
            col = mix(col, select(vec3<f32>(0.53, 0.75, 0.82), vec3<f32>(0.24, 0.56, 0.74), is_light), 0.48 * isco_ring);

            if (r < r_plus) {
                col = vec3<f32>(0.02, 0.024, 0.04);
            }
            let hor_rim = 1.0 - smoothstep(0.6 * px_world, 2.5 * px_world, abs(r - r_plus));
            col = mix(col, u.accent_color.rgb * 1.15, 0.88 * hor_rim);
        }
    }

    // ==================== 2. BINARY BH 2.5PN QUADRUPOLE GRAVITATIONAL-WAVE STRAIN FIELD ====================
    if (mode == 2) {
        let m_sum = max(u.bh1.z + u.bh2.z, 1e-4);
        let cm = select(u.bh1.xy, (u.bh1.z * u.bh1.xy + u.bh2.z * u.bh2.xy) / m_sum, u.bh2.w > 0.5);
        let d = w - cm;
        let r = max(length(d), 0.25);
        let theta = atan2(d.y, d.x);
        let gw_f = max(u.gw_params.x, 0.005);
        let gw_amp = clamp(abs(u.gw_params.y) * 0.65 + 0.28, 0.0, 1.0);
        let gw_phi = u.gw_params.z;
        let merged = u.gw_params.w > 0.5;

        let k_gw = 6.2831853 * gw_f;
        let phase = 2.0 * (theta - gw_phi) + k_gw * r;
        let atten = 1.0 / sqrt(max(r * 0.22, 0.85));
        let fade = select(1.0, 0.28, merged);
        let h_plus = cos(phase) * atten * gw_amp * fade;

        let warp_r = 0.42 * h_plus;
        sample_coord = w + (d / r) * warp_r;

        let pos_wave = max(h_plus, 0.0);
        let neg_wave = max(-h_plus, 0.0);
        if (is_light) {
            col = mix(col, vec3<f32>(0.88, 0.64, 0.30), pos_wave * 0.28);
            col = mix(col, vec3<f32>(0.54, 0.48, 0.84), neg_wave * 0.28);
        } else {
            col += vec3<f32>(0.92, 0.79, 0.54) * (pos_wave * 0.30);
            col += vec3<f32>(0.53, 0.70, 0.85) * (neg_wave * 0.30);
        }
    }

    // ==================== 3. FLRW EXPANDING / COLLAPSING COSMOLOGY ====================
    if (mode == 4) {
        let scale_a = max(u.cosmo_params.x, 0.05);
        let hubble_h = u.cosmo_params.y;
        let cosmo_c = max(u.cosmo_params.w, 0.01);
        sample_coord = w / scale_a;

        let r = length(w);
        if (abs(hubble_h) > 1e-4) {
            let r_h = cosmo_c / abs(hubble_h);
            let h_ring = 1.0 - smoothstep(0.6 * px_world, 2.6 * px_world, abs(r - r_h));
            let ring_col = select(vec3<f32>(0.34, 0.72, 0.96), vec3<f32>(0.94, 0.46, 0.52), hubble_h > 0.0);
            col = mix(col, ring_col, 0.62 * h_ring);
            let halo = exp(-abs(r - r_h) / max(r_h * 0.18, 0.4));
            col += ring_col * (0.07 * halo);
        }
    }

    // ==================== 4. SPECIAL RELATIVITY EM FIELD TINT ====================
    if (mode == 3) {
        let bz = u.mode_flags.z;
        let emag = u.mode_flags.w;
        if (!is_light) {
            if (abs(bz) > 1e-4) {
                col += vec3<f32>(0.08, 0.18, 0.32) * clamp(abs(bz) * 0.32, 0.0, 0.18);
            }
            if (emag > 1e-4) {
                col += vec3<f32>(0.20, 0.14, 0.06) * clamp(emag * 0.08, 0.0, 0.14);
            }
        }
    }

    // ==================== RENDER WARPED THEME-SPECIFIC SPACETIME LATTICE ====================
    if (show_grid) {
        var mask = 1.0;
        if ((mode == 0 || mode == 1) && u.bh1.z > 0.001) {
            let M = 0.5 * u.bh1.z;
            let a = u.bh1.w * M;
            let r_plus = M + sqrt(max(0.0, M * M - a * a));
            mask = smoothstep(r_plus * 0.98, r_plus * 1.03, length(w - u.bh1.xy));
        }

        if (style == 3) {
            // Warped Hexagonal Honeycomb Spacetime!
            let cov_hex = hex_grid_edge_cov(sample_coord, grid_step * 0.75, 1.05 * px_world);
            let cov_axis = max(
                1.0 - smoothstep(0.50 * px_world, 1.30 * px_world, abs(sample_coord.y)),
                1.0 - smoothstep(0.50 * px_world, 1.30 * px_world, abs(sample_coord.x))
            );
            col = mix(col, u.grid_color.rgb, clamp(cov_hex * u.grid_color.a * 1.35 * mask, 0.0, 0.70));
            col = mix(col, u.style_params.yzw, cov_axis * 0.35 * mask);
        } else if (style == 4) {
            // Warped Nixie Polar Compass Spacetime!
            let r_s = length(sample_coord);
            let ring_d = abs(fract(r_s / grid_step + 0.5) - 0.5) * grid_step;
            let cov_ring = 1.0 - smoothstep(0.35 * px_world, 1.05 * px_world, ring_d);
            let ang = atan2(sample_coord.y, sample_coord.x);
            let spoke_step = 0.5235988;
            let ang_d = abs(fract(ang / spoke_step + 0.5) - 0.5) * spoke_step * max(r_s, 0.01);
            let cov_spoke = (1.0 - smoothstep(0.30 * px_world, 0.95 * px_world, ang_d)) * smoothstep(grid_step * 0.35, grid_step * 0.55, r_s);
            let a = max(cov_ring, cov_spoke * 0.65) * u.grid_color.a * 1.3 * mask;
            col = mix(col, u.grid_color.rgb, clamp(a, 0.0, 0.68));
        } else {
            let half_step = grid_step * 0.5;
            let cov_mid = grid_line_cov(sample_coord, half_step, 0.20 * px_world, 0.75 * px_world);
            let cov_major = grid_line_cov(sample_coord, grid_step, 0.36 * px_world, 0.80 * px_world);
            let cov_axis = max(
                1.0 - smoothstep(0.55 * px_world, 1.35 * px_world, abs(sample_coord.y)),
                1.0 - smoothstep(0.55 * px_world, 1.35 * px_world, abs(sample_coord.x))
            );
            let a_grid = max(cov_mid * 0.24, cov_major) * min(u.grid_color.a * 1.45, 0.44);
            col = mix(col, u.grid_color.rgb, clamp(a_grid * mask, 0.0, 0.65));
            if (cov_axis > 0.001) {
                col = mix(col, u.style_params.yzw, cov_axis * 0.45 * mask);
            }
        }
    }

    if (style == 1) {
        let scan = select(1.0, 0.92, (i32(in.pos.y) % 3) == 0);
        col = col * scan;
    } else if (style == 6) {
        let edge = min(min(local_px.x, vp_size.x - local_px.x), min(local_px.y, vp_size.y - local_px.y));
        let b1 = 1.0 - smoothstep(0.6, 1.6, abs(edge - 8.0));
        let b2 = 1.0 - smoothstep(0.5, 1.3, abs(edge - 13.0));
        col = mix(col, vec3<f32>(0.78, 0.92, 1.0), max(b1 * 0.42, b2 * 0.22));
    }

    if (u.bg_color.a > 0.5) {
        col = srgb_to_linear(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)));
    }
    return vec4<f32>(col, 1.0);
}
