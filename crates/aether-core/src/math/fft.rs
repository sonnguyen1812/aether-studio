/// In-place radix-2 Cooley-Tukey FFT on complex slices (re, im).
pub fn fft1d(re: &mut [f64], im: &mut [f64], inverse: bool) {
    let n = re.len();
    assert_eq!(n, im.len(), "FFT arrays must have equal length");
    assert!(n.is_power_of_two(), "FFT length must be a power of 2");

    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }

    let mut len = 2usize;
    while len <= n {
        let ang = (std::f64::consts::TAU / len as f64) * if inverse { 1.0 } else { -1.0 };
        let (wlen_im, wlen_re) = ang.sin_cos();
        let half = len >> 1;
        let mut i = 0;
        while i < n {
            let mut w_re = 1.0;
            let mut w_im = 0.0;
            for k in 0..half {
                let u_re = re[i + k];
                let u_im = im[i + k];
                let v_re = re[i + k + half] * w_re - im[i + k + half] * w_im;
                let v_im = re[i + k + half] * w_im + im[i + k + half] * w_re;
                re[i + k] = u_re + v_re;
                im[i + k] = u_im + v_im;
                re[i + k + half] = u_re - v_re;
                im[i + k + half] = u_im - v_im;
                let next_w_re = w_re * wlen_re - w_im * wlen_im;
                let next_w_im = w_re * wlen_im + w_im * wlen_re;
                w_re = next_w_re;
                w_im = next_w_im;
            }
            i += len;
        }
        len <<= 1;
    }

    if inverse {
        let inv = 1.0 / n as f64;
        for i in 0..n {
            re[i] *= inv;
            im[i] *= inv;
        }
    }
}

pub fn fft2d(re: &mut [f64], im: &mut [f64], width: usize, height: usize, inverse: bool) {
    let mut row_re = vec![0.0; width];
    let mut row_im = vec![0.0; width];
    for y in 0..height {
        let off = y * width;
        row_re.copy_from_slice(&re[off..off + width]);
        row_im.copy_from_slice(&im[off..off + width]);
        fft1d(&mut row_re, &mut row_im, inverse);
        re[off..off + width].copy_from_slice(&row_re);
        im[off..off + width].copy_from_slice(&row_im);
    }
    let mut col_re = vec![0.0; height];
    let mut col_im = vec![0.0; height];
    for x in 0..width {
        for y in 0..height {
            col_re[y] = re[y * width + x];
            col_im[y] = im[y * width + x];
        }
        fft1d(&mut col_re, &mut col_im, inverse);
        for y in 0..height {
            re[y * width + x] = col_re[y];
            im[y * width + x] = col_im[y];
        }
    }
}
