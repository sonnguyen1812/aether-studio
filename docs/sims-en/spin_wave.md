# Spin Waves & Magnons (`spin_wave`)

**Category:** Magnetism · **Equation:** `ds_i/dt = -s_i × H_eff - α s_i × (s_i × H_eff)`, `H_eff = J(s_{i-1}+s_{i+1}) + B ẑ + K(s_i·e)e + h_drive`

## 1. What You See on Screen

A 1D chain of 56 classical unit spins drawn as arrows anchored along a horizontal baseline in the lower half of the canvas. Each arrow's screen displacement is `(s.x, -s.z)` scaled by `0.22 × height`, so an arrow pointing straight up is aligned with `+ẑ`. Arrow color maps `s.z` from red/orange (`-1`) to copper/blue (`+1`), with a small `s.y` phase modulation in the green channel. A small horizontal bar at top-left shows the mean magnetization `Mz` from a white center tick: cyan to the right for `+Mz`, orange to the left for `-Mz`.

## 2. Physical & Mathematical Mechanism

Each site `i` carries a unit vector `s_i = (x, y, z)` on the unit sphere. The effective field in the code is:

`H_eff,i = J_bond[i-1]·s_{i-1} + J_bond[i]·s_{i+1} + (B + K·s_i.z)·ẑ + h·sin(ω t)·x̂`

with open boundaries (no neighbor at the ends). The evolution is the Landau-Lifshitz-Gilbert (LLG) equation:

- Precession term `-s_i × H_eff` rotates each spin around `H_eff` (Larmor precession; for uniform `H_eff = B ẑ`, angular frequency `ω = B`).
- Damping term `-α s_i × (s_i × H_eff)` relaxes spins toward alignment with `H_eff` at rate proportional to `α`.
- Exchange `J > 0` favors parallel neighbors (ferromagnet); `J < 0` favors antiparallel neighbors (antiferromagnet).
- Easy-axis anisotropy `K` favors `±ẑ` (since `H_eff,z` gains `K·s_i.z`).
- Oscillatory drive `h·sin(ω t)` along `x̂` excites uniform precession when `ω` matches the resonance condition.

Integration uses explicit Euler with per-site renormalization (`s ← normalize(s + h·ds)`), sub-stepped so each substep has `h ≤ 0.008` (1–16 substeps per frame, `total_dt = dt × time_scale`). The spin length is not a state variable; renormalization enforces `|s_i| = 1` after every substep.

## 3. Controls & Presets

| Key | Label | Range (step) | Default | Meaning |
|---|---|---|---|---|
| `exchange_j` | Exchange J | `0.0..2.0` (0.02) | `1.0` | Neighbor exchange coupling `J` (negative = antiferromagnetic) |
| `field_b` | Field B | `0.0..2.0` (0.02) | `0.5` | Uniform Zeeman field along `+ẑ` |
| `anisotropy` | Anisotropy K | `0.0..1.5` (0.02) | `0.2` | Easy-axis anisotropy strength along `ẑ` |
| `damping` | Damping α | `0.0..0.3` (0.005) | `0.02` | Gilbert damping coefficient |
| `twist_angle` | Twist Angle | `-3.14..3.14` (0.05) | `0.0` | Rotation angle applied by pointer drag in the `y–z` plane |
| `drive_freq` | Drive Freq | `0.0..4.0` (0.02) | `0.8` | Drive angular frequency `ω` |
| `drive_amp` | Drive Amp | `0.0..2.0` (0.02) | `0.0` | Drive field amplitude `h` along `x̂` |
| `time_scale` | Time Scale | `0.05..4.0` (0.05) | `1.0` | Multiplier on simulation time step |
| `seed` | Seed | `1..9999` (1) | `1337` | RNG seed for spin-glass bonds and initial spins |

**Pointer:** press/drag rotates spins near the cursor `x` within ±6 sites by `twist_angle · exp(-d²/10)`; releasing applies a local π flip (`exp(-d²/10)` envelope) in the `y–z` plane. Mouse wheel changes `field_b` by `∓0.1` (clamped `0..2`).

**Presets:**

| ID | Name | Initial state and parameters |
|---|---|---|
| `packet` | Spin Wave Packet | Gaussian envelope (width `0.12` of chain) times `cos(6πu)`, `J=1.0, B=0.5, K=0.2, α=0.02, h=0` |
| `domain_wall` | Domain Wall | `θ(u) = 2 atan(12(u−0.5))` (kink from `-z` to `+z`), `J=1.0, B=0.05, K=0.35, α=0.03, h=0` |
| `ferromagnetic_resonance` | Ferromagnetic Resonance | Uniform tilt `(0.15, 0, 0.9887)`, `J=0.4, B=1.0, K=0.1, α=0.01, h=0.35, ω=1.0` |
| `antiferromagnetic` | Antiferromagnetic Chain | Alternating `±ẑ`, `J=−1.0, B=0.3, K=0.0, α=0.02, h=0` |
| `spin_glass` | Spin Glass | Random unit spins, random bond signs `±1 × (0.7..1.3)·J`, `J=1.0, B=0.4, K=0.15, α=0.04, h=0` |

## 4. Metrics

- **Mz magnetization:** mean `s_i.z` over all 56 sites (`-1` to `+1`).
- **Total energy:** `Σ_i −0.5 s_i·H_eff,i` (includes exchange, Zeeman, anisotropy, and any drive field).
- **Precession amplitude:** mean `|s_i × H_eff,i|`; nonzero when spins are misaligned with their local field.
- **Domain wall width:** if any adjacent angle exceeds `0.05 rad`, `(count of tilted bonds) / (sum of those angles)`, clamped to ≥ 1; `0` for a uniform chain. Larger values indicate smoother, wider walls.
- **|s| norm error:** max `||s_i| − 1|`, typically near machine precision (`~1e-16` to `1e-7`).
- **Steps:** cumulative substeps taken.

## 5. Guided Experiments

1. **Dispersion and damping (`packet`):** Start from `packet`. Observe the localized twist split into left- and right-moving wave trains; higher-`J` spreads faster. Set `damping = 0` and check energy stays roughly constant; then set `damping = 0.2` and watch the packet flatten into uniform `+ẑ`. Question: what sets the propagation speed versus the decay envelope?
2. **Resonance tuning (`ferromagnetic_resonance`):** Keep `B = 1.0`, `J = 0.4`, `K = 0.1`, and sweep `drive_freq` around `0.8–1.2` with `drive_amp = 0.35`. Precession amplitude peaks when the drive matches the uniform Kittel frequency `ω₀ = (B + 2J + 2K)` (here `≈ 2.0` at full alignment, lower at finite tilt). Question: why does the peak shift when you change `field_b` or `anisotropy`?
3. **Frustration and flipping (`spin_glass` / `domain_wall`):** Load `spin_glass`, set `damping = 0.0`, and observe metastable domains; then drag or click-release on a spin to trigger a local π flip and watch avalanches with `damping = 0.05`. Alternatively load `domain_wall`, lower `anisotropy` to `0.0`, and watch the wall widen. Question: how do bond disorder and anisotropy compete to pin or broaden domain walls?

## 6. Model Limitations

This is a 1D classical LLG chain without quantum magnon statistics, demagnetizing fields, dipole-dipole interactions, or thermal noise (finite-temperature Langevin terms are absent). The anisotropy in the code is a local `K·s_z·ẑ` field (an effective uniaxial coupling) rather than a full anisotropic tensor, and the first-order Euler update with renormalization is not symplectic, so long zero-damping runs slowly drift in energy. `time_scale` above `1` can hit the 16-substep cap and under-resolve fast precession when `B` is large.
