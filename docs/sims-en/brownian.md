# Brownian Motion & Langevin

## 1. What You See on Screen

An ensemble of 2D Brownian particles (default 120) initialized near the canvas center, each drawn as a bright core dot with a fading trajectory trail. Particles and trails are **copper** when passive (`active_speed = 0`) and switch to **cyan** when self-propulsion is enabled. An optical trap, when active, appears as a faint blue guide ring around the center.

In the upper-right corner (when space permits), a small `MSD(t)` inset plots measured mean-squared displacement (copper curve) against the theoretical free-diffusion line `4Dt` (cyan). Clicking and dragging attracts and swirls particles toward the pointer.

## 2. Physical and Mathematical Mechanism

Each particle follows an overdamped 2D Langevin equation integrated by Euler–Maruyama with step `dt`:

```
dx = (v_drift − (k/γ)(x − x_c) + v_active) dt + √(2kT/γ) dW
MSD(t) = 4Dt,   D = kT/γ
```

- **Thermal diffusion:** Each axis receives independent Gaussian noise of standard deviation `√(2·T/γ·dt)`, giving diffusivity `D = T/γ`.
- **Drift:** Constant velocity `(drift_x, drift_y)` shifts the cloud linearly (`v_drift·t`).
- **Optical trap:** Harmonic restoring velocity `−(k/γ)(x − x_c)` toward canvas center with stiffness `k = trap_strength`; confines particles to an equilibrium radius scaling as `√(T/k)`.
- **Active self-propulsion:** When `active_speed = v₀ > 0`, each particle carries heading `θ` undergoing rotational diffusion `θ += √(2(0.4 + 0.015·v₀)·dt)·N(0,1)` and adds propulsion `v₀(cos θ, sin θ)`, producing persistent active trajectories.
- **Pointer force:** While pressed, adds a linear attraction plus tangential swirl `2.2·Δp + 1.1·(−Δp_y, Δp_x)`.

Particles are clamped to `[4, w−4] × [4, h−4]`. Every 12 steps, `(t, MSD)` is appended to a 240-point history buffer.

## 3. Controls and Presets

| Key | Label | Range (step) | Default | Effect |
|---|---|---|---|---|
| `particle_count` | Particles | 10–300 (1) | 120 | Live count; new particles spawn near center |
| `temperature` | Temperature T | 0–20 (0.1) | 6.0 | Thermal noise amplitude (`kT` with `k_B = 1`) |
| `drag` | Drag γ | 0.1–4.0 (0.05) | 0.6 | Friction coefficient; `D = T/γ` |
| `drift_x` | Drift X | −80–80 (1) | 0.0 | Horizontal drift velocity (px/s) |
| `drift_y` | Drift Y | −80–80 (1) | 0.0 | Vertical drift velocity (px/s) |
| `trap_strength` | Optical trap k | 0–6 (0.05) | 0.0 | Harmonic trap stiffness about canvas center |
| `active_speed` | Active speed | 0–120 (1) | 0.0 | Self-propulsion speed `v₀` (0 = passive) |
| `trail_length` | Trail length | 0–80 (1) | 40 | Stored trail points per particle (0 hides trails) |
| `dt` | Time step | 0.002–0.05 (0.001) | 0.016 | Integration step per frame |
| `seed` | Seed | 1–99999 (1) | 1337 | PRNG seed (resets ensemble) |

**Presets:**
- `free_diffusion` (**Free Diffusion**): Defaults (`T=6, γ=0.6, trap=0, active=0`); linear MSD growth with `D = 10`.
- `optical_trap` (**Optical Trap**): `trap=3.5, T=4.0, γ=0.8, pc=100`; particles equilibrate around the center ring.
- `drift_flow` (**Drift Flow**): `drift_x=30, T=4.0, γ=0.7`; diffusing cloud drifts rightward.
- `active_matter` (**Active Matter**): `active=55, T=3.0, γ=0.8, pc=160`; persistent cyan swimmers.
- `colloid_mix` (**Colloid Mix**): `T=5.0, γ=0.9, active=14, trap=0.35, pc=200, trail=50`; mixed passive/active trapped cloud.

## 4. Metrics and How to Read Them

- **MSD** (primary): Mean `|r(t) − r(0)|²` from spawn positions in px²; grows linearly as `4Dt` in free diffusion, saturates in a trap, curves super-diffusively at short times in active matter.
- **Diffusion D**: Theoretical `T / γ` in px²/s (used for the cyan `4Dt` reference line).
- **Mean speed**: Exponentially smoothed `mean(|Δr|/dt)` in px/s.
- **Trap energy**: `0.5·k·⟨r²⟩` around canvas center; fluctuates around equipartition `~T` per axis when trapped.
- **Steps**: Cumulative simulation steps.

## 5. Guided Experiments

1. **Verify `MSD = 4Dt`:** Run `free_diffusion` (`T = 6, γ = 0.6`), let it run, and compare the copper MSD curve to the cyan `4Dt` line in the inset. Ask why the curve bends slightly downward as particles hit canvas walls.
2. **Temperature vs. drag scaling:** Double `temperature` to `12` and then double `drag` to `1.2`. Confirm that `Diffusion D` (and the inset slope) returns to its original value.
3. **Active vs. passive persistence:** Switch from `free_diffusion` to `active_matter` (`active_speed = 55`). Watch trails become curved and persistent; ask why short-time MSD grows faster than linear (`∝ t²`) before crossing over to diffusive behavior.

## 6. Model Limitations

- Overdamped limit only (inertia / velocity autocorrelation omitted); Euler–Maruyama has weak order 1 and is only accurate for small `dt`.
- Hard rectangular clamping at the canvas edge reflects particles non-physically, biasing long-time MSD downward.
- Particles do not collide or interact hydrodynamically; `colloid_mix` simply combines parameters rather than distinct species.
- The trap guide ring radius (`18·√(T/k)`) and trap energy are visual/unit-scaled quantities, not tied to an explicit pixel-to-meter conversion.
