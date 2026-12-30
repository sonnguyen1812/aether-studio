pub fn rk4_step<F>(f: &F, y: &[f64], dt: f64, out: &mut [f64])
where
    F: Fn(&[f64], &mut [f64]),
{
    let n = y.len();
    let mut k1 = vec![0.0; n];
    let mut k2 = vec![0.0; n];
    let mut k3 = vec![0.0; n];
    let mut k4 = vec![0.0; n];
    let mut tmp = vec![0.0; n];

    f(y, &mut k1);
    for i in 0..n {
        tmp[i] = y[i] + 0.5 * dt * k1[i];
    }
    f(&tmp, &mut k2);
    for i in 0..n {
        tmp[i] = y[i] + 0.5 * dt * k2[i];
    }
    f(&tmp, &mut k3);
    for i in 0..n {
        tmp[i] = y[i] + dt * k3[i];
    }
    f(&tmp, &mut k4);
    for i in 0..n {
        out[i] = y[i] + (dt / 6.0) * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]);
    }
}

/// Velocity Verlet for separable Hamiltonian H = T(p) + V(q)
pub fn velocity_verlet_step<F>(q: &mut [f64], v: &mut [f64], accel: &F, dt: f64)
where
    F: Fn(&[f64], &mut [f64]),
{
    let n = q.len();
    let mut a0 = vec![0.0; n];
    let mut a1 = vec![0.0; n];
    accel(q, &mut a0);
    for i in 0..n {
        q[i] += v[i] * dt + 0.5 * a0[i] * dt * dt;
    }
    accel(q, &mut a1);
    for i in 0..n {
        v[i] += 0.5 * (a0[i] + a1[i]) * dt;
    }
}
