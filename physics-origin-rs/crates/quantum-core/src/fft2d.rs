//! Pure-Rust f64 Radix-2 Cooley-Tukey 1D & 2D Fast Fourier Transform (Zero External Dependencies).
//! Used by the 2D Split-Operator Spectral Schrödinger Solver for exact machine-precision unitarity.

use std::f64::consts::TAU;

#[derive(Debug, Clone, Copy, Default)]
pub struct Complex64 {
    pub re: f64,
    pub im: f64,
}

impl Complex64 {
    pub const ZERO: Self = Self { re: 0.0, im: 0.0 };

    #[inline]
    pub const fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }

    #[inline]
    pub fn from_polar(r: f64, theta: f64) -> Self {
        let (s, c) = theta.sin_cos();
        Self { re: r * c, im: r * s }
    }

    #[inline]
    pub fn norm_sqr(self) -> f64 {
        self.re * self.re + self.im * self.im
    }

    #[inline]
    pub fn norm(self) -> f64 {
        self.re.hypot(self.im)
    }

    #[inline]
    pub fn arg(self) -> f64 {
        self.im.atan2(self.re)
    }

    #[inline]
    pub fn conj(self) -> Self {
        Self { re: self.re, im: -self.im }
    }

    #[inline]
    pub fn add(self, o: Self) -> Self {
        Self { re: self.re + o.re, im: self.im + o.im }
    }

    #[inline]
    pub fn sub(self, o: Self) -> Self {
        Self { re: self.re - o.re, im: self.im - o.im }
    }

    #[inline]
    pub fn mul(self, o: Self) -> Self {
        Self {
            re: self.re * o.re - self.im * o.im,
            im: self.re * o.im + self.im * o.re,
        }
    }

    #[inline]
    pub fn scale(self, s: f64) -> Self {
        Self { re: self.re * s, im: self.im * s }
    }
}

/// Precomputed radix-2 FFT plan for an `n × n` square grid (`n` must be a power of 2).
#[derive(Debug, Clone)]
pub struct Fft2dPlan {
    pub n: usize,
    bit_rev: Vec<usize>,
    twiddles_fwd: Vec<Complex64>,
    twiddles_inv: Vec<Complex64>,
    col_buf: Vec<Complex64>,
}

impl Fft2dPlan {
    pub fn new(n: usize) -> Self {
        assert!(n.is_power_of_two() && n >= 4, "FFT size must be power of two >= 4");
        let bits = n.trailing_zeros();
        let mut bit_rev = vec![0usize; n];
        for i in 0..n {
            bit_rev[i] = i.reverse_bits() >> (usize::BITS - bits);
        }
        // Store per-stage twiddles sequentially for cache-friendly inner loop
        let mut twiddles_fwd = Vec::with_capacity(n);
        let mut twiddles_inv = Vec::with_capacity(n);
        let mut len = 2usize;
        while len <= n {
            let half = len >> 1;
            let ang_step = TAU / len as f64;
            for j in 0..half {
                let a = ang_step * j as f64;
                let (s, c) = a.sin_cos();
                twiddles_fwd.push(Complex64::new(c, -s));
                twiddles_inv.push(Complex64::new(c, s));
            }
            len <<= 1;
        }
        Self {
            n,
            bit_rev,
            twiddles_fwd,
            twiddles_inv,
            col_buf: vec![Complex64::ZERO; n],
        }
    }

    #[inline]
    fn fft_1d_slice(&self, data: &mut [Complex64], inverse: bool) {
        let n = self.n;
        for i in 0..n {
            let j = self.bit_rev[i];
            if i < j {
                data.swap(i, j);
            }
        }
        let tw = if inverse { &self.twiddles_inv } else { &self.twiddles_fwd };
        let mut tw_off = 0usize;
        let mut len = 2usize;
        while len <= n {
            let half = len >> 1;
            let mut i = 0usize;
            while i < n {
                for j in 0..half {
                    let u = data[i + j];
                    let v = data[i + j + half].mul(tw[tw_off + j]);
                    data[i + j] = u.add(v);
                    data[i + j + half] = u.sub(v);
                }
                i += len;
            }
            tw_off += half;
            len <<= 1;
        }
        if inverse {
            let inv_n = 1.0 / n as f64;
            for c in data.iter_mut() {
                c.re *= inv_n;
                c.im *= inv_n;
            }
        }
    }

    /// In-place 1D FFT along every row (`x`-axis) of a row-major `n × n` grid.
    pub fn transform_rows(&self, grid: &mut [Complex64], inverse: bool) {
        let n = self.n;
        debug_assert_eq!(grid.len(), n * n);
        for y in 0..n {
            let row = &mut grid[y * n..(y + 1) * n];
            self.fft_1d_slice(row, inverse);
        }
    }

    /// In-place 1D FFT along every column (`y`-axis) of a row-major `n × n` grid.
    pub fn transform_cols(&mut self, grid: &mut [Complex64], inverse: bool) {
        let n = self.n;
        debug_assert_eq!(grid.len(), n * n);
        for x in 0..n {
            for y in 0..n {
                self.col_buf[y] = grid[y * n + x];
            }
            let mut col = std::mem::take(&mut self.col_buf);
            self.fft_1d_slice(&mut col, inverse);
            for y in 0..n {
                grid[y * n + x] = col[y];
            }
            self.col_buf = col;
        }
    }

    /// In-place 2D FFT on a row-major `n × n` grid (`idx = y * n + x`).
    pub fn transform_2d(&mut self, grid: &mut [Complex64], inverse: bool) {
        self.transform_rows(grid, inverse);
        self.transform_cols(grid, inverse);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fft2d_roundtrip_and_parseval_machine_precision() {
        let n = 64usize;
        let mut plan = Fft2dPlan::new(n);
        let mut orig = vec![Complex64::ZERO; n * n];
        for y in 0..n {
            for x in 0..n {
                let re = ((x as f64 * 0.27).sin() + (y as f64 * 0.19).cos()) * 0.7;
                let im = ((x as f64 * 0.13 + y as f64 * 0.31).sin()) * 0.5;
                orig[y * n + x] = Complex64::new(re, im);
            }
        }
        let norm_spatial: f64 = orig.iter().map(|c| c.norm_sqr()).sum();
        let mut buf = orig.clone();
        plan.transform_2d(&mut buf, false);
        let norm_k: f64 = buf.iter().map(|c| c.norm_sqr()).sum::<f64>() / ((n * n) as f64);
        assert!((norm_spatial - norm_k).abs() < 1e-11, "Parseval violation");

        plan.transform_2d(&mut buf, true);
        let max_err = orig
            .iter()
            .zip(buf.iter())
            .map(|(a, b)| a.sub(*b).norm())
            .fold(0.0_f64, f64::max);
        assert!(max_err < 1e-13, "IFFT(FFT(x)) max err = {max_err:.2e}");
    }
}
