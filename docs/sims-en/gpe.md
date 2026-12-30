# Bose-Einstein Condensate

**Category:** Quantum · **ID:** `gpe` · **Default colormap:** `copper`

## 1. What You See on Screen

A `64 × 64` periodic box spanning `x, y ∈ [−8, 8]` displays the 2D condensate wavefunction `ψ(x, y)`. In the default **Density `|ψ|²`** view, a copper-colored cloud glows brightest where the condensate is dense; dark pinpoint holes inside the cloud mark quantized vortices, and dark stripes mark solitons. Switching to **Phase `arg(ψ)`** view shows the phase angle from `−π` to `π` around the trap, with `2π` phase windings visible around vortex cores. Left-dragging paints a repulsive Gaussian barrier that pushes the fluid aside; right-clicking imprints a vortex–antivortex dipole.

## 2. Physical and Mathematical Mechanism

The simulation solves the 2D Gross–Pitaevskii equation in dimensionless units (`ħ = m = 1`) using a split-step Fourier method:

```
i ∂ψ/∂t = [−½ ∇² + g|ψ|² + V(r)] ψ
```

- **Trap potential:** a radial harmonic trap `V(r) = ½ · harmonic_trap · (r / trap_radius)²`, plus a temporary Gaussian barrier `6·exp(−r_b²/(2·0.7²))` while the pointer is held down.
- **Split-step Fourier update:** each step uses `dt_total = dt · time_scale` and applies (1) a half kinetic step in Fourier space multiplying `ψ̂(k)` by `exp(−i·½k²·dt_total/2)`, (2) a full real-space step multiplying `ψ` by `exp(−i(V + g|ψ|²)dt_total)·exp(−γ·dt_total)`, and (3) a second half kinetic step. Periodic boundary conditions make the FFT exact.
- **Normalization and initial state:** `∫|ψ|² dx dy = 1` is enforced at reset and after vortex imprinting. The base state is a Gaussian of width `w = max(0.42·trap_radius, 1.2)`.
- **Vortex imprinting:** a charge-`q` vortex at `(vx, vy)` multiplies `ψ` by `tanh(r/ξ)·exp(i·q·atan2(y−vy, x−vx))` with healing length `ξ = 0.55`. Vortex counting evaluates the wrapped phase winding around each `2×2` plaquette and counts plaquettes with `|winding| > π`.
- **Energy diagnostics:** `E = ∫ [½|∇ψ|² + V|ψ|² + ½g|ψ|⁴] dx dy`, with `∇` by centered differences and `dx = 0.25`.

## 3. Controls and Presets

| Key | Label | Range / Step | Default | Effect |
|---|---|---|---|---|
| `nonlinearity` | Nonlinearity g | 0–200 / 1 | 80 | Contact interaction strength (positive = repulsive) |
| `harmonic_trap` | Trap Strength | 0–2.0 / 0.05 | 1.0 | Curvature of harmonic confinement |
| `trap_radius` | Trap Radius | 1.0–7.5 / 0.1 | 5.0 | Length scale of harmonic trap and initial cloud |
| `vortex_count` | Vortices | 0–16 / 1 | 4 | Number of vortices imprinted by `vortex_lattice` reset |
| `dissipation` | Dissipation γ | 0–0.5 / 0.01 | 0.0 | Exponential amplitude decay per unit time |
| `dt` | Time Step dt | 0.005–0.08 / 0.005 | 0.02 | Base time step per frame |
| `time_scale` | Time Scale | 0.1–3.0 / 0.05 | 1.0 | Multiplier on `dt_total = dt · time_scale` |
| `view_mode` | View Mode | `density`, `phase` | `density` | Plots `|ψ|²` or masked `arg(ψ) ∈ [−π, π]` |
| `seed` | Seed | 1–9999 / 1 | 1337 | RNG seed for turbulence initialization |

**Presets:**
- `vortex_lattice` — **Vortex Lattice:** `g = 80, trap_strength = 1.0, trap_radius = 5.0, vortices = 4`; imprints four same-sign vortices on a square grid centered at the origin.
- `dark_soliton` — **Dark Soliton:** `g = 60, trap_strength = 1.0, trap_radius = 5.0`; multiplies the Gaussian by `tanh(x/0.85)`, carving a planar density notch at `x = 0`.
- `breathing_condensate` — **Breathing Condensate:** `g = 40, trap_strength = 1.4, trap_radius = 5.0`; applies a quadrupole modulation `1 + 0.18(x²−y²)/r²` that oscillates in time.
- `dipole_oscillation` — **Dipole Oscillation:** `g = 35, trap_strength = 1.2, trap_radius = 5.0`; offsets the initial Gaussian by `0.35·trap_radius` along `x`, launching center-of-mass sloshing.
- `quantum_turbulence` — **Quantum Turbulence:** `g = 120, trap_strength = 1.2, trap_radius = 5.5, vortices = 12`; randomizes phase/amplitude and imprints six random vortex–antivortex pairs.

## 4. Metrics and How to Read Them

- **Norm (particles):** `∫|ψ|² dx dy`, initialized to `1.0000`. Constant to high precision when `dissipation = 0`; decays exponentially as `exp(−2γt)` when dissipation is on.
- **Energy:** total kinetic + trap + interaction energy. Watch it stay nearly flat for stationary states and oscillate for breathing/dipole modes; dissipation lowers it.
- **Peak Density:** maximum `|ψ|²`; increases with `g` or tighter traps, and drops when vortices or solitons carve holes in the cloud.
- **Vortices:** count of phase-winding defects (`|winding| > π`), counting both signs. Vortex–antivortex pairs annihilate and reduce this number.
- **Time / Steps:** accumulated simulation time and frame count.

## 5. Guided Experiments

1. **Repulsive vs. non-interacting.** Load `vortex_lattice` and note `Vortices = 4` and `Energy`. Set `nonlinearity g = 0`, then `g = 150` (reloading `vortex_lattice` or re-seeding each time). *Question: how does the Thomas–Fermi broadening of the cloud change the density profile and the vortex count?*
2. **Dark soliton and phase slips.** Load `dark_soliton`, switch `view_mode` to `phase`, and observe the notch at `x = 0` while stepping. *Question: what phase jump across the dark stripe do you see, and why is a dark soliton a phase-slip structure?*
3. **Turbulence decay.** Load `quantum_turbulence`, record `Vortices`, then set `dissipation = 0.05` and let it evolve. *Question: how fast do the `Vortices` count fall, and what does the `Norm` metric do over the same interval?*

## 6. Model Limitations

The box is `64 × 64` with periodic boundaries and a fixed `dx = 0.25`; there is no grid refinement, thermal cloud, or quantum noise. The trap is purely 2D and harmonic, vortices are imprinted analytically (not nucleated by rotating the trap), and the vortex counter only counts plaquettes with `|winding| > π` (it does not distinguish vortex charge sign). There is no explicit reset control in the parameter list — resets occur via presets or vortex injection. The density view uses an adaptive `display_max` tracker, so brightness is relative rather than absolute.
