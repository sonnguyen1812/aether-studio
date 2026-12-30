# Turing Patterns (Morphogenesis)

**Simulation ID:** `turing` · **Category:** Biology · **Default Colormap:** `viridis`

## 1. What You See on Screen

A 128 × 128 periodic (toroidal) field showing diffusion-driven symmetry breaking from an almost uniform state. Initially faint noise organizes within seconds into high-contrast biological-looking motifs: polka-dot spots, parallel stripes, interconnected labyrinthine worms, inverted dark holes in a bright background, or branching self-replicating islands. The **Both Fields** view blends activator (85%) and inhibitor (15%); switching to **Activator a** or **Inhibitor h** isolates each morphogen.

## 2. Physical and Mathematical Mechanism

The simulation integrates a Gierer–Meinhardt activator–inhibitor reaction–diffusion model with optional saturation:

$$\frac{\partial a}{\partial t} = D_a \nabla^2 a + \frac{\rho\, a^2 / h}{1 + \sigma a^2} - \mu_a a, \qquad \frac{\partial h}{\partial t} = D_h \nabla^2 h + \rho\, a^2 - \mu_h h$$

- `a` is the short-range self-enhancing activator; `h` is the long-range inhibitor that suppresses `a`. Pattern formation requires `D_h > D_a` (default `0.8` vs. `0.08`, a 10:1 ratio).
- **Rate scaling:** `ρ = 30 · feed_rate`, `μ_a = 30 · decay_rate`, `μ_h = 36 · decay_rate` (`1.2 ×`). Saturation `σ = saturation` caps the autocatalytic term `a²/h`.
- **Initialization:** near-uniform background around the homogeneous state `a* = μ_h/μ_a = 1.2` and `h* = 1.2 · feed_rate / decay_rate` (clamped `[0.2, 20]`) with ±3% noise.
- **Numerical method:** 5-point periodic Laplacian, explicit Euler with adaptive substeps (`dt_target = min(dt · time_scale · 18, 2.0)`, `substeps = ceil(dt_target / max_h).clamp(1, 32)`), fields clamped to `a ∈ [0, 20]`, `h ∈ [0.05, 40]`.
- **Pointer interaction:** click/drag writes a disk of radius 4 (`w = 1 − r²/18`). Left click adds `+3w` to activator `a`; right click adds `+4w` to inhibitor `h`.

## 3. Controls and Presets

| Key | Label | Meaning | Range (Step) | Default |
|---|---|---|---|---|
| `feed_rate` | Production rate | Scales production rate `ρ = 30 · feed_rate` | 0.01–0.20 (0.005) | 0.08 |
| `decay_rate` | Decay rate | Sets decay `μ_a = 30 · decay_rate`, `μ_h = 36 · decay_rate` | 0.005–0.10 (0.005) | 0.03 |
| `diff_a` | Activator diffusion | Short-range activator diffusivity `D_a` | 0.02–0.50 (0.01) | 0.08 |
| `diff_h` | Inhibitor diffusion | Long-range inhibitor diffusivity `D_h` | 0.20–2.00 (0.05) | 0.80 |
| `saturation` | Saturation | Caps activator production via `1/(1 + σ a²)` | 0.0–0.2 (0.01) | 0.05 |
| `time_scale` | Time Scale | Global simulation speed multiplier | 0.1–3.0 (0.1) | 1.0 |
| `view_mode` | View Mode | `both` (`0.85a + 0.15h`), `a` (activator), or `h` (inhibitor) | select | `both` |
| `seed` | Seed | RNG seed for initial noise (changing resets) | 1–9999 (1) | 1337 |

**Presets:**
- `spots` (**Spots**): `feed = 0.08`, `decay = 0.03`, `D_a = 0.08`, `D_h = 0.8`, `sat = 0.05`; isotropic noisy start forming spot arrays.
- `stripes` (**Stripes**): `feed = 0.05`, `decay = 0.025`, `D_a = 0.05`, `D_h = 0.85`, `sat = 0.0`; vertical sinusoidal bias seeds parallel horizontal bands.
- `labyrinth` (**Labyrinth**): `feed = 0.07`, `decay = 0.03`, `D_a = 0.06`, `D_h = 0.9`, `sat = 0.02`; noisy start producing meandering stripes.
- `holes` (**Inverted Holes**): `feed = 0.1`, `decay = 0.04`, `D_a = 0.07`, `D_h = 1.0`, `sat = 0.04`; elevated activator background with sparse inhibitor spikes (`+2.8`).
- `self_rep` (**Self-Replication**): `feed = 0.14`, `decay = 0.035`, `D_a = 0.12`, `D_h = 1.2`, `sat = 0.08`; reduced background with sparse activator seeds (`+2.0`) driving branching/splitting.

## 4. Metrics

- **Pattern Contrast:** normalized range `(max(a) − min(a)) / (max(a) + min(a) + 1e-6)` (primary metric). Rises from near zero during symmetry breaking and plateaus at steady patterns.
- **Activator Mass:** spatial mean of `a`; tracks overall activator level and feedback from clicks.
- **Dominant Wavelength:** `N / crossings`, where `crossings` is the average count per grid row/column of sign changes in `a − mean(a)` across periodic edges. Reports `0.00` on a uniform field; larger values indicate wider spacing between spots or stripes.
- **Steps:** number of completed simulation ticks.

## 5. Guided Experiments

1. **Diffusion ratio test:** Start `spots`, then lower `diff_h` from `0.8` toward `0.2` and raise `diff_a` toward `0.2`. Observe whether patterns still form or fade to uniform. *Question:* Why must the inhibitor diffuse faster than the activator for Turing instability?
2. **Wavelength vs. decay rate:** On `labyrinth`, vary `decay_rate` between `0.02` and `0.05` and watch Dominant Wavelength. *Question:* How does increasing decay rate shift the spacing of labyrinth bands?
3. **Seeding a defect:** On `spots`, right-click inside a dark gap between spots to inject inhibitor (`+4w`), or left-click to inject activator (`+3w`). *Question:* Can a local inhibitor patch split or erase an adjacent spot, and what happens if you drag along a stripe?

## 6. Model Limitations

- Two-variable Gierer–Meinhardt system on a fixed 128 × 128 periodic grid; omits tissue growth, anisotropy beyond initial perturbation, and multi-species morphogen cascades.
- Explicit Euler integration with a 32-substep cap and hard clamps (`a ≤ 20`, `h ∈ [0.05, 40]`) can distort extreme parameter regimes.
- Dominant Wavelength relies on a simple 1D nearest-neighbor zero-crossing count around the mean and reports `0.00` when no crossings exist.
- Rendering auto-scales each frame to the current maximum value, so brightness is relative rather than tied to an absolute concentration scale.
