# 3D Ising Model

**Simulation ID:** `ising_3d` · **Category:** Statistical · **Default Colormap:** `copper`

## 1. What You See on Screen

A rotating 10 × 10 × 10 cubic lattice of 1000 spins rendered as depth-sorted 3D spheres with perspective projection and fixed tilt. Up spins (`s_i = +1`) are warm copper/orange; down spins (`s_i = −1`) are cool cyan/blue. At low temperature, ordered blocks or a sharp domain wall dominate; near the critical point (`T ≈ 4.5 J`), fluctuating fractal clusters span all scales; at high temperature, red and blue spins mix randomly.

## 2. Physical and Mathematical Mechanism

The simulation runs Metropolis Monte Carlo on the 3D cubic Ising Hamiltonian (with `k_B = 1`):

$$H = -J \sum_{\langle ij \rangle} s_i s_j - h \sum_i s_i, \qquad \Delta E = 2 s_i \left(J \sum_{j \in \mathrm{nn}(i)} s_j + h\right), \qquad P(\text{accept}) = \min\left(1, e^{-\Delta E / T}\right)$$

- **Lattice:** `L = 10` (`N = 1000` sites), periodic in all three directions, six nearest neighbors per site. Critical temperature for the 3D cubic lattice at `J = 1, h = 0` is `T_c ≈ 4.51 J`.
- **Update schedule:** each frame performs `sweeps` sweeps (`1–10`, default `4`); each sweep selects `N = 1000` random sites and attempts a spin flip using a precomputed `exp(−βΔE)` table over `s_i ∈ {−1, +1}` and neighbor sum `hnn ∈ [−6, 6]` (`β = 1 / max(T, 0.05)`).
- **Thermal quench:** in the `quench` preset, temperature follows a smoothstep ramp over `240` frames (`quench_t += dt · 60 · time_scale`, `T = 7.0 − 5.5 · f²(3 − 2f)`), cooling from `7.0` to `1.5`.
- **Pointer interaction:** clicking flips a full vertical `3 × 3 × 10` column of spins through the cube depth and recomputes statistics.

## 3. Controls and Presets

| Key | Label | Meaning | Range (Step) | Default |
|---|---|---|---|---|
| `temperature` | Temperature | Thermal energy `T` (`k_B = 1`); lower means more order | 0.5–8.0 (0.05) | 4.5 (preset `ferromagnetic` sets 2.0) |
| `coupling` | Coupling J | Ferromagnetic exchange constant `J` | 0.2–3.0 (0.05) | 1.0 |
| `field` | External Field | Uniform magnetic field `h` favoring `+1` spins | −2.0–2.0 (0.05) | 0.0 |
| `sweeps` | Sweeps / Frame | Monte Carlo sweeps executed per simulation tick | 1–10 (1) | 4 |
| `time_scale` | Time Scale | Global speed multiplier (and quench ramp rate) | 0.1–3.0 (0.1) | 1.0 |
| `seed` | Seed | RNG seed for random flips (changing resets) | 1–9999 (1) | 1337 |

**Presets:**
- `ferromagnetic` (**Ferromagnetic Order**): all spins `+1`, `T = 2.0`.
- `critical` (**Near Critical Point**): random ±1 spins, `T = 4.5`, near `T_c ≈ 4.51 J`.
- `paramagnetic` (**Paramagnetic**): random ±1 spins, `T = 7.0`, disordered.
- `domain_wall` (**Domain Wall**): `s = +1` for `x < 5`, `s = −1` for `x ≥ 5`, `T = 2.5`; wall roughens and shifts over time.
- `quench` (**Thermal Quench**): random ±1 spins starting at `T = 7.0`, cooling smoothly to `1.5` over 240 frames to nucleate domains.

## 4. Metrics

- **Magnetization:** mean spin `m = (1/N) Σ s_i` (primary metric), in `[−1, +1]`; `±1` is fully ordered, `≈ 0` disordered or balanced domains.
- **Energy per Spin:** `e = (1/N)[−J Σ_{<ij>} s_i s_j − h Σ_i s_i]`; negative when aligned with `J > 0`.
- **Susceptibility:** cumulative fluctuation estimator `χ = Var(m) · N / T` over all samples since reset; peaks near the critical point.
- **Heat Capacity:** cumulative energy-fluctuation estimator `C_v = Var(e) · N / T²`; peaks at the phase transition.
- **Steps:** total single-spin flip attempts performed (`sweeps × 1000` per frame).

## 5. Guided Experiments

1. **Critical fluctuations:** Load `critical` (`T = 4.5`, `J = 1`, `h = 0`) and watch Magnetization flicker while Susceptibility and Heat Capacity grow. *Question:* How does `|m|` behave at `T = 4.5` compared with `T = 2.0` (`ferromagnetic`)?
2. **Domain wall vs. field:** Load `domain_wall` (`T = 2.5`) and slowly raise `field` from `0.0` to `+0.4`, then `+1.0`. Observe the wall drift and vanish as the `+1` phase wins. *Question:* At what field does the wall disappear, and what does Energy per Spin do during the sweep?
3. **Quench coarsening:** Load `quench` and watch Magnetization and domains evolve as `T` cools from `7.0` to `1.5`. Then click inside the cube to flip a vertical `3 × 3` column. *Question:* Does a local defect heal or expand at `T = 1.5` with `h = 0`?

## 6. Model Limitations

- Small `10³` lattice (`1000` spins) has strong finite-size effects; `χ` and `C_v` are cumulative since reset without thermalization discard or blocking/windowed variance, so transient early frames bias them.
- Single-spin Metropolis updates slow down critically near `T_c` (no Wolff/Swendsen–Wang cluster moves) and use `sweeps` as an approximate time unit.
- Presets reset spins and temperature but preserve current `coupling` and `field` values.
- Rendering uses hardcoded orange/cyan 3D spheres with a fixed tilt rather than the configured colormap; pointer interaction flips an entire depth column rather than a single surface spin.
