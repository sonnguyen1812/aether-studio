# Sine-Gordon Solitons

**Category:** Waves · **Default colormap:** copper

## What You See on Screen
The viewport is split horizontally. The lower three-quarters show a scrolling **kymograph** (space across the horizontal axis, time advancing upward over the last 192 recorded rows) of the scalar field `u(x, t)`. The upper quarter shows a **live 1D waveform** plotting the current profile `u(x)` at the present instant. The copper colormap is symmetric around zero, scaled to `[-1.2 × peak, 1.2 × peak]` across the visible history.

Topological kinks appear as steady sloped bands whose shift between `0` and `2π` creates sharp colour transitions in the kymograph; kink–antikink pairs annihilate and re-emerge or radiate phonons; breathers appear as localized oscillating columns; phonon wave packets travel as dispersive diagonal wavefronts.

## Physical and Mathematical Mechanism
The simulator integrates the damped 1D sine-Gordon equation on a periodic ring of length `L = 64` discretized into `N = 256` grid points (`Δx = 0.25`):

```
∂²u/∂t² = c² ∂²u/∂x² − m·sin(u) − γ ∂u/∂t
```

- `c` (`wave_speed`): characteristic wave speed; `c²` multiplies the periodic central-difference Laplacian `(u_{i-1} + u_{i+1} − 2u_i)/Δx²`.
- `m` (`mass_term`): sine potential coefficient. The natural soliton width is `w = 1/√m`, and small-amplitude phonons have dispersion `ω² = m + c²k²`.
- `γ` (`damping`): linear velocity damping `−γ·u_t`.

Time stepping uses a **velocity-Verlet leapfrog** integrator. Each rendered frame advances `n_sub = clamp(round(dt_frame × 60 × time_scale), 1, 16)` outer steps of size `dt`; each outer step is further sub-stepped so that `h ≤ 0.4·Δx/c` (up to 32 substeps) to maintain numerical stability. Initial conditions use analytic Lorentz-boosted kink profiles `u = sign·4·arctan(exp(γ_L·(x−x₀)/w))` with `γ_L = 1/√(1 − (v/c)²)` clamped to `|v/c| ≤ 0.95`.

Clicking or dragging on the viewport injects a local kink-like pulse `4·arctan(exp((i−c_x)/w))` at the pointer's horizontal position (full amplitude on press, `0.35×` while dragging).

## Controls
| Key | Label | Range / Step | Default | Effect |
|---|---|---|---|---|
| `wave_speed` | Wave Speed (`c`) | 0.2 – 2.5, step 0.05 | 1.0 | Linear wave speed; resets simulation |
| `mass_term` | Mass Term (`m`) | 0.1 – 3.0, step 0.05 | 1.0 | Sine potential strength; narrows kinks (`w=1/√m`); resets |
| `damping` | Damping (`γ`) | 0.0 – 0.3, step 0.005 | 0.0 | Linear dissipation `−γ u_t`; applies live |
| `initial_velocity` | Initial Velocity | −0.9 – 0.9, step 0.05 | 0.4 | Soliton speed parameter in analytic seeds; resets |
| `dt` | Time Step | 0.002 – 0.03, step 0.001 | 0.02 | Outer integration step; applies live |
| `time_scale` | Time Scale | 0.1 – 3.0, step 0.1 | 1.0 | Substep multiplier per frame; applies live |
| `seed` | Seed | 1 – 9999, step 1 | 42 | Random carrier phase for `phonon_packet`; resets |

### Presets
- **`kink_antikink` — Kink-Antikink Collision** (`initial_velocity = 0.4`): a kink at `0.25L` and an antikink at `0.75L` moving toward each other on the periodic ring.
- **`breather` — Breather Oscillation** (`initial_velocity = 0.0`): stationary localized bound state seeded with `u = 0`, `v = 4η / cosh(η(x − L/2))`, where `η = 0.5√m`.
- **`kink_collision` — Kink-Kink Collision** (`initial_velocity = 0.45`): two same-sign kinks approaching at `±0.45` with winding offset `−2π x/L`; they repel, pass with a phase shift, or radiate depending on speed.
- **`phonon_packet` — Phonon Wave Packet** (`initial_velocity = 0.3`): Gaussian-enveloped carrier (`σ = 2.8`, `k₀ = 4·2π/L`, amplitude `0.6 + 0.3|v|`, seeded random phase) launching a dispersive linear wave packet.
- **`sine_gordon_chain` — Sine-Gordon Chain** (`initial_velocity = 0.35`): four alternating kinks and antikinks spaced by `L/4` at `0.125L, 0.375L, 0.625L, 0.875L`.

## Metrics and How to Read Them
- **Max Amplitude:** maximum `|u_i|` over the grid; kinks plateau near `π ≈ 3.1416` (or multiples in multi-kink states).
- **Soliton Energy (primary):** `E = Δx Σ [½v_i² + ½c²((u_{i+1}−u_{i−1})/2Δx)² + m(1 − cos u_i)]`. With `γ = 0` it should stay nearly constant; collisions may briefly exchange energy with radiation.
- **Kink Count:** number of grid cells where `cos(u_i) < −0.8` while the previous cell has `cos ≥ −0.8` (crossings near `u ≈ π`). Useful for tracking annihilation or creation events.
- **Speed:** RMS field velocity `√(mean(v_i²))`, a global activity indicator that decays under damping.
- **Steps:** total outer integration steps executed.

## Guided Experiments
1. **Breather decay under damping.** Load `breather`, set `damping = 0.0`. Watch the localized oscillation in the waveform and kymograph while `Soliton Energy` stays flat. Then raise `damping` to `0.05` and compare the oscillation decay rate with `0.15`. *Question: how does the frequency of the breather compare to the phonon gap `√m`?*
2. **Kink–antikink collision vs. mass term.** Load `kink_antikink` with `initial_velocity = 0.4`, `damping = 0.0`. Observe the collision on the ring: at low relative speed they may form a breather, while higher speed (`0.7`) produces a kink–antikink pair plus radiation. Then change `mass_term` from `1.0` to `2.5`. *Question: why do the kink bands become thinner in the kymograph as `m` increases?*
3. **Linear phonon dispersion.** Load `phonon_packet`, set `wave_speed = 1.5`, `mass_term = 0.2`, `damping = 0.0`, and vary `seed`. Observe the Gaussian packet broadening and rippling in the kymograph. *Question: why does a small-amplitude packet disperse instead of holding a soliton shape, and how does changing `mass_term` alter group speed?*

## Model Limitations
- Strictly 1D periodic domain (`N = 256`, `L = 64`); no transverse dimensions, boundaries, or external forcing.
- Single scalar field; no thermal noise, quantum effects, or relativistic kinematics beyond the Lorentz-contracted seed shapes.
- `Kink Count` is a threshold counter (`cos u < −0.8` upward crossing), so it can miss tightly overlapping kinks, antikinks, or multi-winding kinks (`2π` plateaus).
- `damping`, `dt`, and `time_scale` do not reset the state, so abrupt changes alter energy without re-seeding.
