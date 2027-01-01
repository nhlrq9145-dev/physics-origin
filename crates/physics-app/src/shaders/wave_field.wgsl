// Real-time GPU 2D Coherent Wave Interference (Young's Double Slit / Doppler Mach Field),
// Exact Archimedes Hydrostatic Fluid & Multi-Theme Procedural Backdrop/Grid Shader (0 CPU overhead!).

struct WaveUniforms {
    viewport: vec4<f32>,           // left_px, top_px, width_px, height_px
    camera: vec4<f32>,             // cam_x, cam_y, scale_px_per_world, time
    bg_color: vec4<f32>,           // rgb = sRGB canvas color, a = 1.0 if target_is_srgb
    grid_color: vec4<f32>,         // rgb = major grid color, a = effective major grid opacity
    style_params: vec4<f32>,       // x = style_id (0=Cart,1=CRT,2=Comic,3=NervHex,4=NixiePolar,5=Liquid,6=Blueprint,7=Paper), yzw = axis_rgb
    fluid_params: vec4<f32>,       // buoyancy_enabled, fluid_level_y, show_grid, emitter_count
    emitters_pos: array<vec4<f32>, 8>,
    emitters_vel: array<vec4<f32>, 8>,
};

@group(0) @binding(0)
var<uniform> u: WaveUniforms;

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

/// Exact analytical distance to nearest hexagonal honeycomb edge (O(1) per pixel!).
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
    let uv01 = local_px / vp_size;
    let uv = uv01 * 2.0 - 1.0;
    let scale = max(u.camera.z, 1e-4);
    let px_world = 1.0 / scale;

    let wx = u.camera.x + (local_px.x - center_px.x) / scale;
    let wy = u.camera.y - (local_px.y - center_px.y) / scale;
    let w = vec2<f32>(wx, wy);
    let t = u.camera.w;
    let is_light = (u.bg_color.r + u.bg_color.g + u.bg_color.b) > 1.5;
    let style = i32(u.style_params.x + 0.5);

    var col = u.bg_color.rgb;

    // 0. Theme-Specific Procedural Canvas Backdrop (zero CPU overhead!)
    if (style == 1) {
        // T1 Tektronix CRT: subtle radial phosphor luminance + gentle edge vignette
        let r2 = dot(uv, uv);
        let glow = clamp(1.0 - 0.35 * r2, 0.52, 1.0);
        col = mix(vec3<f32>(0.012, 0.032, 0.020), vec3<f32>(0.038, 0.115, 0.075), glow * 0.65);
    } else if (style == 2) {
        // T3 Comic Cel: subtle Ben-Day halftone dot screen on warm cream comic paper
        let cell = fract(local_px / 11.0) - 0.5;
        let dot_m = 1.0 - smoothstep(0.11, 0.17, length(cell));
        col = mix(col, vec3<f32>(0.08, 0.08, 0.08), dot_m * 0.055);
    } else if (style == 4) {
        // T5 Nixie Brass: warm radial walnut-espresso glow
        let r2 = dot(uv, uv);
        let warm = clamp(1.0 - 0.38 * r2, 0.48, 1.0);
        col = mix(vec3<f32>(0.045, 0.027, 0.016), vec3<f32>(0.135, 0.092, 0.062), warm * 0.72);
    } else if (style == 5) {
        // T6 Liquid Glass: Apple visionOS luminous twilight-aurora spatial gradient
        let g1 = exp(-dot(uv - vec2<f32>(-0.55, -0.50), uv - vec2<f32>(-0.55, -0.50)) * 1.15);
        let g2 = exp(-dot(uv - vec2<f32>(0.65, 0.45), uv - vec2<f32>(0.65, 0.45)) * 1.40);
        col = vec3<f32>(0.035, 0.052, 0.098);
        col += vec3<f32>(0.085, 0.195, 0.340) * g1;
        col += vec3<f32>(0.055, 0.155, 0.240) * g2;
    } else if (style == 7) {
        // M Apple Paper: subtle archival fiber grain
        let n = hash21(floor(local_px * 0.5));
        col += vec3<f32>((n - 0.5) * 0.018);
    }

    // 1. Exact Analytical 2D Wave Superposition / Retarded Doppler Field
    let n_emit = i32(u.fluid_params.w + 0.5);
    if (n_emit > 0) {
        var psi = 0.0;
        for (var i = 0; i < 8; i = i + 1) {
            if (i >= n_emit) {
                break;
            }
            let ep = u.emitters_pos[i];
            let ev = u.emitters_vel[i];
            if (ev.w < 0.5) {
                continue;
            }
            let pos0 = ep.xy;
            let c_w = max(ep.z, 0.2);
            let freq = max(ep.w, 0.1);
            let omega = 6.2831853 * freq;
            let k = omega / c_w;
            let vel = ev.xy;
            let spd = length(vel);

            if (spd < 0.05) {
                let r = length(w - pos0);
                let front = select(1.0, smoothstep(c_w * t + 0.35, c_w * t - 0.15, r), t > 0.01);
                let amp = front / sqrt(max(r, 0.32));
                psi += amp * cos(k * r - omega * t + ev.z);
            } else {
                let d = w - pos0;
                let a_q = c_w * c_w - spd * spd;
                let b_q = -2.0 * dot(d, vel);
                let c_q = -dot(d, d);
                let disc = b_q * b_q - 4.0 * a_q * c_q;
                if (disc >= 0.0) {
                    let sd = sqrt(disc);
                    if (abs(a_q) > 1e-4) {
                        let tau1 = (-b_q + sd) / (2.0 * a_q);
                        let tau2 = (-b_q - sd) / (2.0 * a_q);
                        if (tau1 > 0.0 && (t <= 0.01 || tau1 <= t)) {
                            let phase = omega * (tau1 - t) + ev.z;
                            let amp = 0.65 / sqrt(max(c_w * tau1, 0.35));
                            psi += amp * cos(phase);
                        }
                        if (a_q < 0.0 && tau2 > 0.0 && (t <= 0.01 || tau2 <= t)) {
                            let phase = omega * (tau2 - t) + ev.z;
                            let amp = 0.65 / sqrt(max(c_w * tau2, 0.35));
                            psi += amp * cos(phase);
                        }
                    } else if (b_q > 1e-5) {
                        let tau1 = -c_q / b_q;
                        if (tau1 > 0.0 && (t <= 0.01 || tau1 <= t)) {
                            let phase = omega * (tau1 - t) + ev.z;
                            let amp = 0.65 / sqrt(max(c_w * tau1, 0.35));
                            psi += amp * cos(phase);
                        }
                    }
                }
            }
        }
        let norm_psi = clamp(psi * 0.65, -1.0, 1.0);
        let crest = max(norm_psi, 0.0);
        let trough = max(-norm_psi, 0.0);
        if (style == 1) {
            col += vec3<f32>(0.20, 0.96, 0.64) * (crest * 0.56);
            col += vec3<f32>(0.08, 0.42, 0.30) * (trough * 0.36);
        } else if (style == 3) {
            col += vec3<f32>(1.0, 0.42, 0.0) * (crest * 0.54);
            col += vec3<f32>(0.90, 0.12, 0.22) * (trough * 0.38);
        } else if (is_light) {
            col = mix(col, vec3<f32>(0.14, 0.46, 0.88), crest * 0.46);
            col = mix(col, vec3<f32>(0.52, 0.32, 0.82), trough * 0.34);
        } else {
            col += vec3<f32>(0.22, 0.68, 0.96) * (crest * 0.54);
            col += vec3<f32>(0.42, 0.32, 0.86) * (trough * 0.40);
            col += vec3<f32>(0.86, 0.95, 1.0) * (pow(crest, 4.0) * 0.22);
        }
    }

    // 2. Exact Archimedes Hydrostatic Fluid Half-Space below y = fluid_level_y
    if (u.fluid_params.x > 0.5) {
        let level_y = u.fluid_params.y;
        if (wy < level_y) {
            let depth = clamp((level_y - wy) * 0.22, 0.0, 1.0);
            let water_col = select(
                mix(vec3<f32>(0.10, 0.44, 0.68), vec3<f32>(0.05, 0.18, 0.34), depth),
                mix(vec3<f32>(0.58, 0.82, 0.96), vec3<f32>(0.36, 0.64, 0.86), depth),
                is_light
            );
            col = mix(col, water_col, select(0.45, 0.42, is_light));
        }
        let surf_glow = 1.0 - smoothstep(0.5 * px_world, 2.2 * px_world, abs(wy - level_y));
        let surf_col = select(vec3<f32>(0.44, 0.84, 0.98), vec3<f32>(0.16, 0.56, 0.84), is_light);
        col = mix(col, surf_col, 0.78 * surf_glow);
    }

    // 3. Adaptive Theme-Specific Grid Geometry
    if (u.fluid_params.z > 0.5) {
        let target_world = 96.0 * px_world;
        let p10 = pow(10.0, floor(log(max(target_world, 1e-5)) / log(10.0)));
        var grid_step = p10;
        if (target_world / p10 > 5.0) {
            grid_step = 5.0 * p10;
        } else if (target_world / p10 > 2.0) {
            grid_step = 2.0 * p10;
        }

        if (style == 1) {
            // T1 Tektronix Oscilloscope: clean major graticule + center crosshair 1/5 subdivision ticks!
            let cov_major = grid_line_cov(w, grid_step, 0.35 * px_world, 0.80 * px_world);
            let cov_axis = max(
                1.0 - smoothstep(0.55 * px_world, 1.35 * px_world, abs(w.y)),
                1.0 - smoothstep(0.55 * px_world, 1.35 * px_world, abs(w.x))
            );
            let tick_step = grid_step * 0.2;
            let tick_x = (1.0 - smoothstep(0.35 * px_world, 0.95 * px_world, abs(fract(w.x / tick_step + 0.5) - 0.5) * tick_step))
                * (1.0 - smoothstep(4.5 * px_world, 6.0 * px_world, abs(w.y)));
            let tick_y = (1.0 - smoothstep(0.35 * px_world, 0.95 * px_world, abs(fract(w.y / tick_step + 0.5) - 0.5) * tick_step))
                * (1.0 - smoothstep(4.5 * px_world, 6.0 * px_world, abs(w.x)));
            let a = max(cov_major * u.grid_color.a, max(cov_axis, max(tick_x, tick_y)) * 0.46);
            col = mix(col, u.grid_color.rgb, clamp(a, 0.0, 0.72));
        } else if (style == 3) {
            // T4 NERV Tactical Hexagonal Honeycomb Lattice!
            let cov_hex = hex_grid_edge_cov(w, grid_step * 0.75, 1.05 * px_world);
            let cov_axis = max(
                1.0 - smoothstep(0.50 * px_world, 1.30 * px_world, abs(w.y)),
                1.0 - smoothstep(0.50 * px_world, 1.30 * px_world, abs(w.x))
            );
            col = mix(col, u.grid_color.rgb, cov_hex * u.grid_color.a);
            col = mix(col, u.style_params.yzw, cov_axis * 0.36);
        } else if (style == 4) {
            // T5 Nixie Brass Concentric Polar Compass Rings + 30° Radial Spokes!
            let r = length(w);
            let ring_d = abs(fract(r / grid_step + 0.5) - 0.5) * grid_step;
            let cov_ring = 1.0 - smoothstep(0.35 * px_world, 1.05 * px_world, ring_d);
            let ang = atan2(w.y, w.x);
            let spoke_step = 0.5235988; // 30 degrees (pi/6)
            let ang_d = abs(fract(ang / spoke_step + 0.5) - 0.5) * spoke_step * max(r, 0.01);
            let cov_spoke = (1.0 - smoothstep(0.30 * px_world, 0.95 * px_world, ang_d)) * smoothstep(grid_step * 0.35, grid_step * 0.55, r);
            let cov_axis = max(
                1.0 - smoothstep(0.50 * px_world, 1.30 * px_world, abs(w.y)),
                1.0 - smoothstep(0.50 * px_world, 1.30 * px_world, abs(w.x))
            );
            let a = max(max(cov_ring, cov_spoke * 0.65) * u.grid_color.a, cov_axis * 0.30);
            col = mix(col, u.grid_color.rgb, clamp(a, 0.0, 0.65));
        } else {
            // Clean Spacious Cartesian Grid (A, F, G, I, K, M, T2, T3, T6)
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

    // 4. Post-Grid Framing Accents (CRT Scanlines / Blueprint Double Engineering Border)
    if (style == 1) {
        // Subtle 3-pixel CRT scanlines (~7% modulation — crisp vibe, zero visual obstruction!)
        let scan = select(1.0, 0.92, (i32(in.pos.y) % 3) == 0);
        col = col * scan;
    } else if (style == 6) {
        // K Aerospace Blueprint double outer engineering drafting frame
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
