# Strange Attractors (`lorenz`)

Four classical 3D strange attractors integrated in real time with fixed-step fourth-order Runge-Kutta (RK4). Drag to orbit the 3D projection, scroll to zoom, and watch trajectories stretch and fold across the attractor's geometry.

## What You See on Screen

- **Dark stage with 3D reference axes:** faint crosshair axes mark orientation—sage for X, cyanotype blue for Y, copper for Z.
- **Illuminated trajectory trail:** up to 6,000 segments colored by age, fading from deep blue-teal at the oldest tail through copper at mid-trail to warm cream at the head. Recent, closer segments gain subtle perspective-width strokes and brighter alpha.
- **Glowing head marker:** a bright parchment dot with layered copper halo circles tracking the instantaneous particle position.
- **Auto-rotation:** the camera slowly yaws by `0.0035` rad per frame when **Auto Rotate** is enabled and the pointer is not dragging.

## Physical & Mathematical Mechanism

The active state $p = (x, y, z)$ evolves under a smooth vector field $\dot{p} = f(p)$ using classical RK4 with step size `dt`. Each frame advances `STEPS_PER_FRAME = 4` substeps (ignoring wall-clock frame time). On `reset()`, the state starts near the attractor's origin offset by seeded random jitter, and up to `min(trail_length, 600)` warmup steps are integrated into the trail.

**Lorenz** (default; META equation):
$$\frac{dx}{dt} = \sigma(y - x), \qquad \frac{dy}{dt} = x(\rho - z) - y, \qquad \frac{dz}{dt} = xy - \beta z$$

**Rössler** (`a = σ`, `c = ρ`, `b = β`):
$$\frac{dx}{dt} = -y - z, \qquad \frac{dy}{dt} = x + a y, \qquad \frac{dz}{dt} = b + z(x - c)$$

**Aizawa** (`a = σ`, `d = ρ`, `b = β`; fixed `c = 0.6`, `e = 0.25`, `f = 0.1`, with $r^2 = x^2 + y^2$):
$$\frac{dx}{dt} = (z - b)x - d y, \qquad \frac{dy}{dt} = d x + (z - b)y, \qquad \frac{dz}{dt} = c + a z - \frac{z^3}{3} - r^2(1 + e z) + f z x^3$$

**Thomas** (`b = β`; `σ` and `ρ` are unused):
$$\frac{dx}{dt} = \sin(y) - b x, \qquad \frac{dy}{dt} = \sin(z) - b y, \qquad \frac{dz}{dt} = \sin(x) - b z$$

Alongside $p$, the integrator evolves a tangent vector $v$ through the Jacobian-vector product $J(p)v$ with RK4, renormalizing $v$ after every step and accumulating $\ln \|v\|$ and elapsed time to estimate the largest Lyapunov exponent $\lambda$. If any coordinate becomes non-finite or $\|p\|^2 > 10^8$, the simulation automatically resets.

## Controls & Presets

| Control | Key | Range / Options | Default | Effect |
|---|---|---|---|---|
| Attractor | `attractor` | `lorenz`, `rossler`, `aizawa`, `thomas` | `lorenz` | Selects vector field; switching resets parameters to that attractor's defaults and restarts the trajectory |
| σ / a | `sigma` | `0.05`–`30.0` (step `0.05`) | `10.0` | Lorenz σ, Rössler a, or Aizawa a |
| ρ / c / d | `rho` | `0.1`–`80.0` (step `0.1`) | `28.0` | Lorenz ρ, Rössler c, or Aizawa d |
| β / b | `beta` | `0.05`–`8.0` (step `0.05`) | `8/3 ≈ 2.6667` | Lorenz β, Rössler b, Aizawa b, or Thomas b |
| Time Step | `dt` | `0.0005`–`0.02` (step `0.0005`) | `0.004` | RK4 step size per substep |
| Trail Length | `trail_length` | `100`–`6000` (step `100`) | `2200` | Maximum stored trail points (trims oldest when reduced) |
| Zoom | `zoom` | `0.3`–`4.0` (step `0.05`) | `1.0` | Projection scale multiplier |
| Auto Rotate | `auto_rotate` | `true` / `false` | `true` | Slow camera yaw when not dragging |

Pointer interaction: left-drag orbits yaw/pitch (`pitch` clamped to ±1.45 rad); scroll wheel multiplies `zoom` by `1.1` (in) or `0.9` (out).

**Presets:**

| Preset ID | Name | Configuration |
|---|---|---|
| `lorenz_classic` | Lorenz Butterfly | Lorenz, σ=10, ρ=28, β=8/3, dt=0.004, trail=2200, zoom=1.0 |
| `rossler_spiral` | Rössler Spiral | Rössler, a=0.2, c=5.7, b=0.2, dt=0.008, trail=3000, zoom=1.0 |
| `aizawa_bubble` | Aizawa Bubble | Aizawa, a=0.95, d=3.5, b=0.7, dt=0.006, trail=2600, zoom=1.0 |
| `thomas_cyclone` | Thomas Cyclone | Thomas, b=0.208186 (defaults σ=10, ρ=28 unused), dt=0.012, trail=2600, zoom=1.0 |
| `lorenz_wide` | Lorenz Wide Wing | Lorenz, σ=16, ρ=45.92, β=4.0, dt=0.004, trail=2400, zoom=0.85 |

## Metrics & How to Read Them

- **Attractor:** active vector field label.
- **Position:** current coordinates `(x, y, z)` rounded to one decimal.
- **Speed `|v|`:** instantaneous speed $\|f(p)\|$; spikes occur near the center switching between wings.
- **Divergence:** instantaneous phase-space volume divergence $\nabla \cdot f$ (negative on Lorenz: $-\sigma - 1 - \beta$, i.e. $-13.67$ for the classic parameters; on Rössler $a + x - c$; on Thomas $-3b$), confirming dissipative contraction toward a fractal attractor.
- **Lyapunov λ (primary):** running Benettin estimate of the largest Lyapunov exponent $\frac{1}{T}\int \ln\|v\|/dt$. Positive values indicate sensitive dependence on initial conditions (chaos); values near zero or negative indicate periodic/quasiperiodic or fixed-point behavior.
- **Time:** cumulative simulation time since `reset()`.

## Guided Experiments

1. **Wing widening (`lorenz_classic` vs. `lorenz_wide`):** Load `lorenz_classic`, note the trail shape and positive Lyapunov λ (typically ~0.9). Switch to `lorenz_wide` (σ=16, ρ=45.92, β=4.0) and observe the wider butterfly wings, faster switching, and higher λ. *Question:* How does increasing ρ and σ change both the geometric scale of the attractor and the rate of orbital divergence?
2. **Bifurcation sweep in ρ:** Start at `lorenz_classic` and step `rho` down through 24, 20, 15, and 5 while watching the trail and Lyapunov λ. *Question:* At what approximate ρ does the two-lobed chaotic attractor collapse toward a fixed point or limit cycle, and what does λ do across the transition?
3. **Numerical step-size sensitivity:** On `lorenz_classic`, change `dt` from `0.004` to `0.02` and back to `0.0005` after letting the trail evolve. *Question:* How does the coarse step distort the orbit (or trigger auto-reset) compared with the fine step, and why does a chaotic system amplify small truncation errors?

## Model Limitations

- Fixed-step RK4 ignores frame duration (`step(_dt)` always runs 4 substeps of `self.dt`), so playback speed depends on frame rate rather than real time, and large `dt` (`0.02`) degrades accuracy.
- Only the largest Lyapunov exponent is estimated via a single linearized tangent vector; finite-time averages start fresh at `reset()` and remain noisy during short runs.
- Aizawa's parameters `c`, `e`, `f` are hardcoded (`0.6`, `0.25`, `0.1`); Thomas uses only `beta` and ignores `sigma` and `rho`.
- Projection uses per-attractor fixed normalization with a simple perspective factor rather than full depth-sorted 3D rendering; the blow-up guard silently resets trajectories when $\|p\|^2 > 10^8$ or coordinates become non-finite.
