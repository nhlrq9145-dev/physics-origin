//! Adaptive 5th-order Dormand–Prince (DOPRI5) ODE solver with FSAL and near-machine precision (1e-13..1e-14).

/// Integrate dy/dt = f(y) from t=0 to t=t_end using Dormand–Prince 5(4) with adaptive step control.
/// `abort_pred` optionally stops integration early if a physical boundary (e.g. event horizon) is crossed.
#[inline]
pub fn integrate_dopri5<const N: usize, F, P>(
    mut y: [f64; N],
    t_end: f64,
    rtol: f64,
    atol: f64,
    max_steps: usize,
    mut rhs: F,
    mut abort_pred: P,
) -> ([f64; N], bool)
where
    F: FnMut(&[f64; N]) -> [f64; N],
    P: FnMut(&[f64; N]) -> bool,
{
    if t_end <= 0.0 {
        return (y, false);
    }

    // Exact Dormand-Prince 5(4) Butcher tableau (Hairer, Nørsett, Wanner Vol. I, Table 5.2)
    const A21: f64 = 1.0 / 5.0;
    const A31: f64 = 3.0 / 40.0;
    const A32: f64 = 9.0 / 40.0;
    const A41: f64 = 44.0 / 45.0;
    const A42: f64 = -56.0 / 15.0;
    const A43: f64 = 32.0 / 9.0;
    const A51: f64 = 19372.0 / 6561.0;
    const A52: f64 = -25360.0 / 2187.0;
    const A53: f64 = 64448.0 / 6561.0;
    const A54: f64 = -212.0 / 729.0;
    const A61: f64 = 9017.0 / 3168.0;
    const A62: f64 = -355.0 / 33.0;
    const A63: f64 = 46732.0 / 5247.0;
    const A64: f64 = 49.0 / 176.0;
    const A65: f64 = -5103.0 / 18656.0;

    const B1: f64 = 35.0 / 384.0;
    const B3: f64 = 500.0 / 1113.0;
    const B4: f64 = 125.0 / 192.0;
    const B5: f64 = -2187.0 / 6784.0;
    const B6: f64 = 11.0 / 84.0;

    // Embedded 5th - 4th order error weights e_i = b_i - b*_i
    const E1: f64 = 71.0 / 57600.0;
    const E3: f64 = -71.0 / 16695.0;
    const E4: f64 = 71.0 / 1920.0;
    const E5: f64 = -17253.0 / 339200.0;
    const E6: f64 = 22.0 / 525.0;
    const E7: f64 = -1.0 / 40.0;

    let mut t = 0.0_f64;
    let mut h = t_end;
    let h_min = (t_end * 1e-12).max(1e-15);
    let mut k1 = rhs(&y);

    for _ in 0..max_steps {
        if t >= t_end - 1e-15 * t_end.max(1.0) {
            break;
        }
        if t + h > t_end {
            h = t_end - t;
        }
        if h <= 0.0 {
            break;
        }

        let mut y_tmp = [0.0; N];

        for i in 0..N {
            y_tmp[i] = y[i] + h * A21 * k1[i];
        }
        let k2 = rhs(&y_tmp);

        for i in 0..N {
            y_tmp[i] = y[i] + h * (A31 * k1[i] + A32 * k2[i]);
        }
        let k3 = rhs(&y_tmp);

        for i in 0..N {
            y_tmp[i] = y[i] + h * (A41 * k1[i] + A42 * k2[i] + A43 * k3[i]);
        }
        let k4 = rhs(&y_tmp);

        for i in 0..N {
            y_tmp[i] = y[i] + h * (A51 * k1[i] + A52 * k2[i] + A53 * k3[i] + A54 * k4[i]);
        }
        let k5 = rhs(&y_tmp);

        for i in 0..N {
            y_tmp[i] = y[i]
                + h * (A61 * k1[i] + A62 * k2[i] + A63 * k3[i] + A64 * k4[i] + A65 * k5[i]);
        }
        let k6 = rhs(&y_tmp);

        let mut y_next = [0.0; N];
        for i in 0..N {
            y_next[i] = y[i] + h * (B1 * k1[i] + B3 * k3[i] + B4 * k4[i] + B5 * k5[i] + B6 * k6[i]);
        }
        let k7 = rhs(&y_next);

        // Scaled RMS error norm
        let mut err_sq = 0.0_f64;
        for i in 0..N {
            let err_i = h
                * (E1 * k1[i]
                    + E3 * k3[i]
                    + E4 * k4[i]
                    + E5 * k5[i]
                    + E6 * k6[i]
                    + E7 * k7[i]);
            let sc = atol + rtol * y[i].abs().max(y_next[i].abs());
            let r = err_i / sc;
            err_sq += r * r;
        }
        let err = (err_sq / N as f64).sqrt();

        if !err.is_finite() {
            h *= 0.25;
            if h < h_min {
                return (y, true);
            }
            continue;
        }

        if err <= 1.0 || h <= h_min {
            y = y_next;
            t += h;
            k1 = k7; // FSAL reuse!
            if abort_pred(&y) {
                return (y, true);
            }
            let fac = if err < 1e-18 {
                5.0
            } else {
                (0.9 * err.powf(-0.2)).clamp(0.2, 5.0)
            };
            h *= fac;
        } else {
            let fac = (0.9 * err.powf(-0.2)).clamp(0.1, 0.5);
            h = (h * fac).max(h_min);
        }
    }

    (y, false)
}

/// Single fixed-step 5th-order Dormand-Prince step (useful when substeps are already fine).
#[inline]
pub fn step_rk5<const N: usize, F>(y: [f64; N], h: f64, mut rhs: F) -> [f64; N]
where
    F: FnMut(&[f64; N]) -> [f64; N],
{
    const A21: f64 = 1.0 / 5.0;
    const A31: f64 = 3.0 / 40.0;
    const A32: f64 = 9.0 / 40.0;
    const A41: f64 = 44.0 / 45.0;
    const A42: f64 = -56.0 / 15.0;
    const A43: f64 = 32.0 / 9.0;
    const A51: f64 = 19372.0 / 6561.0;
    const A52: f64 = -25360.0 / 2187.0;
    const A53: f64 = 64448.0 / 6561.0;
    const A54: f64 = -212.0 / 729.0;
    const A61: f64 = 9017.0 / 3168.0;
    const A62: f64 = -355.0 / 33.0;
    const A63: f64 = 46732.0 / 5247.0;
    const A64: f64 = 49.0 / 176.0;
    const A65: f64 = -5103.0 / 18656.0;
    const B1: f64 = 35.0 / 384.0;
    const B3: f64 = 500.0 / 1113.0;
    const B4: f64 = 125.0 / 192.0;
    const B5: f64 = -2187.0 / 6784.0;
    const B6: f64 = 11.0 / 84.0;

    let k1 = rhs(&y);
    let mut yt = [0.0; N];
    for i in 0..N { yt[i] = y[i] + h * A21 * k1[i]; }
    let k2 = rhs(&yt);
    for i in 0..N { yt[i] = y[i] + h * (A31 * k1[i] + A32 * k2[i]); }
    let k3 = rhs(&yt);
    for i in 0..N { yt[i] = y[i] + h * (A41 * k1[i] + A42 * k2[i] + A43 * k3[i]); }
    let k4 = rhs(&yt);
    for i in 0..N { yt[i] = y[i] + h * (A51 * k1[i] + A52 * k2[i] + A53 * k3[i] + A54 * k4[i]); }
    let k5 = rhs(&yt);
    for i in 0..N { yt[i] = y[i] + h * (A61 * k1[i] + A62 * k2[i] + A63 * k3[i] + A64 * k4[i] + A65 * k5[i]); }
    let k6 = rhs(&yt);
    let mut out = [0.0; N];
    for i in 0..N {
        out[i] = y[i] + h * (B1 * k1[i] + B3 * k3[i] + B4 * k4[i] + B5 * k5[i] + B6 * k6[i]);
    }
    out
}
