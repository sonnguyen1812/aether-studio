# Lennard-Jones Molecular Dynamics (`molecular_dynamics`)

**Category:** Statistical · **Equation:** `U(r)=4*eps*((sigma/r)^12-(sigma/r)^6), F=24*eps*(2*(sigma/r)^12-(sigma/r)^6)/r^2*dr`

## 1. What You See on Screen

A square periodic simulation box centered in the canvas, filled with colored disks representing 2D Lennard-Jones particles (reduced units `ε = σ = m = k_B = 1`). Each particle's color encodes its speed relative to `√(2T)`: slow particles appear cool blue/white, fast particles shift toward bright red/orange. When `Show g(r)` is enabled (and `L > 2`), faint blue-gray lines connect close neighbors within `1.6σ` (capped at 600 bonds) and a small 128×84 inset at top-right plots the radial distribution function `g(r)` as an orange curve.

## 2. Physical & Mathematical Mechanism

Particles interact pairwise through the shifted 12–6 Lennard-Jones potential within cutoff `r_c = max(cutoff, 1.2)`:

- Minimum image convention: `dx, dy` are wrapped by `L` to the nearest image, with `L = max(√(N/ρ), 3)`.
- `r² < r_c²`, softened below `r² = 0.36` (`r = 0.6σ`) via `inv_r2 = 1/max(r², 0.36)`.
- `PE += 4(sr¹² − sr⁶) − u_cut` with `u_cut = 4(sr_c¹² − sr_c⁶)`.
- Pair force `f = 24(2·sr¹² − sr⁶)/r²` along `(dx, dy)`, capped at `F_max = 450`; the virial accumulates `f·dr`.

Dynamics use velocity Verlet: half velocity kick, periodic position drift (`rem_euclid(L)`), force recomputation, second half kick (speed capped at 200 if `v² > 4·10⁴`), then thermostatting. Instantaneous temperature is `T_inst = KE / N` (2D ideal-gas relation with `k_B = 1`). Three thermostats are available:

- **Berendsen:** velocity scale `λ = clamp(sqrt(max(1 + (h/0.18)(T/T_inst − 1), 0.05)), 0.7, 1.3)`.
- **Langevin:** Ornstein-Uhlenbeck update `v ← c₁v + c₂ξ`, `c₁ = e^{−2.5h}`, `c₂ = √((1 − c₁²)T)` with Gaussian `ξ`.
- **None:** pure NVE energy conservation.

Each frame accumulates `dt × time_scale` and executes fixed internal substeps `h = dt` (up to 12 per frame). Pressure uses the 2D virial theorem `P = (2·KE + virial) / (2L²)`. The radial distribution `g(r)` is accumulated every step over 48 bins up to `rmax = min(max(cutoff, 1.5), L/2)`, normalized against the ideal 2D gas shell occupancy and drawn scaled to its peak.

## 3. Controls & Presets

| Key | Label | Range (step) | Default | Meaning |
|---|---|---|---|---|
| `particle_count` | Particles | `16..400` (1) | `140` | Number of LJ particles `N` (changing it resets) |
| `temperature` | Temperature | `0.02..4.0` (0.02) `T` | `0.9` | Target thermostat temperature |
| `density` | Density | `0.03..1.2` (0.01) | `0.72` | Number density `ρ = N/L²` (changing it resets) |
| `thermostat` | Thermostat | `berendsen` / `langevin` / `none` | `berendsen` | Velocity regulation method |
| `cutoff` | Cutoff | `1.8..4.0` (0.1) `sigma` | `2.5` | Interaction cutoff `r_c` in units of `σ` |
| `dt` | Timestep | `0.001..0.015` (0.0005) | `0.004` | Internal Verlet step size `h` |
| `time_scale` | Time Scale | `0.1..4.0` (0.1) | `1.5` | Multiplier on per-frame elapsed time |
| `show_gr` | Show g(r) | toggle | `true` | Draws neighbor bonds and `g(r)` inset |
| `seed` | Seed | `1..9999` (1) | `1337` | RNG seed for initialization (changing it resets) |

**Pointer:** left-drag a particle within `2.2σ` of the cursor to move it (velocity toward pointer × 12, capped at 14). Right-click or click away from particles applies a repulsive radial impulse to all particles within `4σ`: `v += dr·5(1 − d/4)/d`.

**Presets** (all select the Berendsen thermostat):

| ID | Name | Setup |
|---|---|---|
| `gas` | Gas | `ρ = 0.08`, `T = 1.8`, random jittered grid |
| `liquid` | Liquid | `ρ = 0.72`, `T = 0.9`, random jittered grid |
| `crystal` | Crystal | `ρ = 0.85`, `T = 0.15`, triangular lattice |
| `coexistence` | Coexistence | `ρ = 0.45`, `T = 0.75`, half dense grid on left, half random on right |
| `cluster_collapse` | Cluster Collapse | `ρ = 0.12`, `T = 0.25`, particles on a golden-angle spiral disk near center |

## 4. Metrics

- **Temperature:** instantaneous kinetic temperature `KE / N`; tracks the target when a thermostat is active.
- **Potential Energy:** total shifted LJ pair energy `PE`; drops as particles settle into wells (`r ≈ 2^{1/6}σ ≈ 1.12σ`).
- **Kinetic Energy:** total `Σ ½|v_i|²`.
- **Total Energy:** `PE + KE`; conserved in `none` mode (subject to Verlet drift).
- **Pressure:** 2D virial pressure `(2·KE + virial)/(2L²)`; can go negative under tension.
- **Steps:** cumulative velocity Verlet steps; primary metric is Temperature.

## 5. Guided Experiments

1. **Gas, liquid, crystal ordering (`gas`, `liquid`, `crystal`):** Load each preset and watch the `g(r)` inset. `gas` gives a nearly flat `g(r)` at large `r`; `liquid` shows a sharp first peak near `r ≈ 1.12σ` followed by damped shells; `crystal` shows persistent sharp peaks at lattice distances. Question: how does the decay of `g(r)` peaks distinguish short-range liquid order from long-range crystal order?
2. **Thermostat comparison (`liquid`):** Load `liquid`, set `thermostat = none`, and watch `Total Energy` stay roughly constant while `Temperature` fluctuates. Switch to `berendsen` at `T = 0.5` and `langevin` at `T = 0.5`; compare how quickly `Temperature` converges and how noisy it stays. Question: why does Langevin produce larger instantaneous temperature fluctuations than Berendsen?
3. **Cluster formation and melting (`cluster_collapse` / `crystal`):** Load `cluster_collapse` (`T = 0.25`, `ρ = 0.12`) and watch the spiral disk contract under attractive LJ forces into a dense droplet as `Potential Energy` drops and `g(r)` develops peaks. Then raise `temperature` to `2.0` to evaporate it, or load `crystal` and raise `temperature` stepwise (`0.15 → 0.4 → 1.0`) to observe melting. Question: at what temperature does the crystal lose its sharp `g(r)` peaks?

## 6. Model Limitations

The simulation is strictly 2D monatomic Lennard-Jones with reduced units; its phase behavior and melting point differ from 3D real fluids. Pair forces use O(N²) all-pairs evaluation, softening at `r < 0.6σ`, a hard force cap `F_max = 450`, and a cutoff-shifted (not force-switched) potential with no long-range tail correction, so energy conservation at `none` thermostat is only approximate near the cutoff. Berendsen damping suppresses canonical fluctuations, `g(r)` is sampled only up to `L/2`, and bond lines are limited to 600 pairs.
