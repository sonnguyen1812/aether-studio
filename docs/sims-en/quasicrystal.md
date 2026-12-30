# Quasicrystal & Diffraction (`quasicrystal`)

**Category:** Patterns · **Equation:** `psi(r) = sum_i cos(k_i . r + phi_i), k_i at 2 pi i / n; I(q) = log(1 + |FFT(psi)|^2)`

## 1. What You See on Screen

A square 2D field rendered with the `copper` colormap at either 64×64 or 128×128 resolution (nearest-neighbor scaled to fill the canvas). In **Real Space** mode you see an n-fold quasiperiodic interference pattern made of intersecting sinusoidal bands that slowly rotates about the center. In **Diffraction (FFT)** mode you see the corresponding momentum-space diffraction pattern: a bright central peak surrounded by sharp Bragg spots arranged with the same n-fold rotational symmetry.

## 2. Physical & Mathematical Mechanism

The simulation builds a quasiperiodic superposition of `n = fold` plane waves on normalized coordinates `u = (x − n/2)/(n/2) − cx`, `v = (y − n/2)/(n/2) − cy`:

- Wave number `k = wave_number · π` and `folds = max(fold, 3)`.
- Global rotation angle `rot = t·0.25 + seed·φ`, where `φ = 0.6180339887…` is the golden ratio.
- For each wave `i = 0..folds−1`, direction `θ_i = 2π i / folds + rot`, phase `φ_i = phason·(1 + φ·i)`, contribution `cos(k(cos θ_i·u + sin θ_i·v) + φ_i)`.
- Amplitude envelope `env = 1 + 0.35·amplitude_mod·cos(2π·0.7·φ·(u − v) + phason)`.
- Real-space field `ψ(r) = (Σ_i cos(…)) · env / folds`.

In `diffraction` mode the code computes `FFT(ψ)`, maps magnitude to `ln(1 + |FFT(ψ)|²)`, normalizes by the maximum, and applies an `(N/2, N/2)` shift so the zero-order peak sits at the center. This demonstrates the hallmark of quasicrystals: sharp diffraction peaks with rotational order (5-fold, 7-fold, 8-fold, 10-fold, etc.) that is impossible for a periodic lattice in 2D.

When `time_scale > 0`, each frame advances `t += dt·time_scale`, smoothly rotating the wavevectors (and thus the pattern and its diffraction peaks). Setting `time_scale = 0` freezes the frame.

## 3. Controls & Presets

| Key | Label | Range (step) | Default | Meaning |
|---|---|---|---|---|
| `fold` | Fold (n) | `3..14` (1) | `5` | Number of plane waves / rotational symmetry order |
| `wave_number` | Wave Number | `1.0..24.0` (0.25) | `6.0` | Spatial frequency parameter; actual `k = wave_number·π` |
| `amplitude_mod` | Amplitude Mod | `0.0..1.0` (0.01) | `0.0` | Strength of the quasiperiodic amplitude envelope |
| `phason` | Phason Shift | `0.0..6.2832` (0.01) | `0.0` | Global phason phase offset added to wave phases and envelope |
| `mode` | Mode | `real` / `diffraction` | `real` | Real-space pattern or FFT log-diffraction intensity |
| `resolution` | Resolution | `64` / `128` | `64` | Grid resolution `N × N` |
| `time_scale` | Time Scale | `0.0..4.0` (0.1) | `1.0` | Rotation speed (`0` freezes time) |
| `seed` | Seed | `1..9999` (1) | `42` | Offsets initial rotation phase by `seed·φ` |

**Pointer:** press or drag shifts the pattern center `cx, cy = clamp((n_xy − 0.5)·1.4, ±0.7)` and increments `phason` by `0.05` (mod `2π`) per event, visibly morphing the real-space pattern and shifting diffraction peaks.

**Presets** (reset `cx, cy, t, steps`; do not change `resolution`, `time_scale`, or `seed`):

| ID | Name | Parameters |
|---|---|---|
| `five_fold` | Five-Fold | `fold = 5, mode = real, wave_number = 6.0, amplitude_mod = 0, phason = 0` |
| `seven_fold` | Seven-Fold | `fold = 7, mode = real, wave_number = 7.0, amplitude_mod = 0.15, phason = 0.4` |
| `eight_fold` | Eight-Fold | `fold = 8, mode = real, wave_number = 6.0, amplitude_mod = 0, phason = 0` |
| `ten_fold` | Ten-Fold | `fold = 10, mode = real, wave_number = 8.0, amplitude_mod = 0.25, phason = 0.7` |
| `diffraction` | Diffraction Peaks | `fold = 5, mode = diffraction, wave_number = 6.0, amplitude_mod = 0, phason = 0` |

## 4. Metrics

- **Rotational Order:** reports the symmetry order `n-fold` from `fold`; primary metric.
- **Peak Count:** local maxima (interior `2..N−2`, ≥ all 4 neighbors) above a threshold (`0.55` in real mode, `0.35` in normalized diffraction mode). In diffraction mode this counts sharp Bragg spots.
- **Contrast:** `std(field) / |mean(field)|`; higher contrast indicates stronger modulation from bright to dark.
- **Entropy:** Shannon entropy of a 32-bin histogram of field values divided by `ln(32)`, in `[0, 1]`; measures how broadly values are spread.
- **Steps:** count of simulated time steps while `time_scale > 0`.

## 5. Guided Experiments

1. **From pattern to Bragg peaks (`five_fold` → `diffraction`):** Load `five_fold`, note the 5-fold star/rose-like real-space interference pattern, then switch `mode` to `diffraction`. Observe the 10 sharp spots (5 pairs) around a bright central peak and the change in `Peak Count` and `Contrast`. Question: why does a 5-fold real-space pattern yield 10-fold symmetric Bragg spots in intensity?
2. **Symmetry orders (`seven_fold`, `eight_fold`, `ten_fold`):** Cycle through the presets with `mode = diffraction` (or switch mode after loading) and compare the angular arrangement of Bragg peaks for `fold = 5, 7, 8, 10`. Change `fold` manually to `6` and `4` as periodic controls. Question: how do the diffraction spots differ between periodic (4-, 6-fold) and quasiperiodic (5-, 7-fold) cases?
3. **Phason and envelope tuning (`ten_fold`):** Load `ten_fold` (`amplitude_mod = 0.25`, `phason = 0.7`) and slowly drag the `phason` slider or sweep the pointer across the pattern. Watch the amplitude envelope modulate the real-space intensity and shift the diffraction peak intensities. Then set `time_scale = 0` to freeze the rotation and compare static frames. Question: how does a phason shift change peak intensities without changing peak positions?

## 6. Model Limitations

The pattern is a direct analytic sum of `n` plane waves with an optional cosine envelope, not an atomistic quasicrystal tiling, molecular simulation, or self-consistent phason elastic field. The FFT assumes periodic wrap on a 64×64 or 128×128 grid, so high `fold` or `wave_number` values can alias; `seed` only offsets the initial rotation angle; and the time evolution is a uniform rigid rotation (`t·0.25`) rather than physical dynamics.
