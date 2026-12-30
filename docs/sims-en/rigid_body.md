# Rigid Body Dynamics

**Category:** Mechanics · **ID:** `rigid_body` · **Default colormap:** `copper`

## 1. What You See on Screen

A 3D perspective view shows a wireframe rectangular box (half-extents `0.9 × 0.55 × 0.38`) in copper, rendered with a simple pinhole projection and slowly auto-rotating camera. From the body's center, three cyan rods with circular tips mark the body-frame principal axes (`x, y, z`), and a white vector marks the instantaneous angular velocity `ω`. Dragging left rotates the camera, right-dragging injects angular velocity impulses into `ω₁` and `ω₂`, and the scroll wheel zooms. As the box tumbles, its cyan axes and white `ω` vector reveal precession, nutation, and the sudden half-turn flips characteristic of the Dzhanibekov effect.

## 2. Physical and Mathematical Mechanism

The simulation integrates the torque-free (or gravity-torqued) 3D Euler equations for a rigid body with principal moments of inertia `I₁, I₂, I₃` and body-frame angular velocity `ω = (ω₁, ω₂, ω₃)`:

```
I₁ω̇₁ = (I₂ − I₃)ω₂ω₃ + τ₁,    q̇ = ½ q ⊗ (0, ω)
```

with cyclic permutations for `ω̇₂` and `ω̇₃`. Orientation is stored as a unit quaternion `q = (w, x, y, z)` and rotated via `q · v · q*`.

- **Gravity torque:** when `gravity_torque ≠ 0`, a downward unit vector in body coordinates is computed as `down = q* · (0, −1, 0)`, and the torque is `τ = grav · (ẑ × down)`. This models an asymmetric top whose center of mass is offset along the body `z`-axis, producing precession.
- **Damping:** each Euler component gets a linear term `−damping·ωᵢ` divided by `Iᵢ`.
- **Integrator:** classical 4th-order Runge–Kutta (RK4) with 4 fixed substeps per frame over `min(dt, 0.05)·time_scale`, followed by quaternion renormalization each substep to prevent drift.
- **Stability physics:** spinning near the intermediate-inertia axis is unstable — small perturbations grow exponentially and the body flips ~180° about that axis, reversing the sign of the intermediate `ω` component while conserving `|L|` and rotational energy `T`.

## 3. Controls and Presets

| Key | Label | Range / Step | Default | Effect |
|---|---|---|---|---|
| `inertia1` | Inertia I1 | 0.2–6.0 / 0.05 | 1.0 | Principal moment about body x-axis |
| `inertia2` | Inertia I2 | 0.2–6.0 / 0.05 | 2.5 | Principal moment about body y-axis |
| `inertia3` | Inertia I3 | 0.2–6.0 / 0.05 | 3.5 | Principal moment about body z-axis |
| `spin1` | Spin ω1 | −8.0–8.0 / 0.05 | 0.25 | Initial/current angular velocity about x |
| `spin2` | Spin ω2 | −8.0–8.0 / 0.05 | 3.0 | Initial/current angular velocity about y |
| `spin3` | Spin ω3 | −8.0–8.0 / 0.05 | 0.05 | Initial/current angular velocity about z |
| `damping` | Damping | 0–0.5 / 0.005 | 0.0 | Linear angular-velocity damping coefficient |
| `gravity_torque` | Gravity Torque | 0–5.0 / 0.05 | 0.0 | Strength of gravity-induced torque about body x/y |
| `time_scale` | Time Scale | 0.1–3.0 / 0.05 | 1.0 | Multiplier on simulated elapsed time |
| `auto_rotate` | Auto Rotate | Toggle | `true` | Slowly orbits camera when not dragging |
| `seed` | Seed | 1–9999 / 1 | 1337 | Stored seed (no effect on deterministic dynamics) |

**Presets** (each resets damping, gravity torque, time scale, and auto-rotate before applying):
- `dzhanibekov` — **Dzhanibekov Flip:** `I = [1.0, 2.5, 3.5]`, `ω = (0.25, 3.0, 0.05)`; spin near the intermediate axis `I₂` triggers periodic flips.
- `stable_spin` — **Stable Spin:** `I = [1.0, 2.0, 3.0]`, `ω = (0, 0, 4.0)`; pure spin about the maximum-inertia axis stays steady.
- `tumbling_box` — **Tumbling Box:** `I = [1.2, 2.4, 3.8]`, `ω = (1.5, 2.0, 0.8)`, `damping = 0.02`; general torque-free tumble decaying slowly.
- `asymmetric_top` — **Asymmetric Top:** `I = [1.5, 3.0, 2.2]`, `ω = (0.4, 1.2, 3.5)`, `damping = 0.01`; spin about `I₃`, which is intermediate between `I₁` and `I₂`.
- `precessing_gyro` — **Precessing Gyro:** `I = [1.0, 2.0, 1.2]`, `ω = (0, 0, 5.0)`, `gravity_torque = 1.5`; gravity torque drives steady precession/nutation.

## 4. Metrics and How to Read Them

- **|ω|:** magnitude of the body-frame angular velocity vector; rises and falls as energy exchanges between axes during tumbling or flips.
- **Rotational energy:** `T = ½(I₁ω₁² + I₂ω₂² + I₃ω₃²)`. Constant for torque-free, undamped motion; decays exponentially when `damping > 0`.
- **Angular momentum L:** `|L| = √((I₁ω₁)² + (I₂ω₂)² + (I₃ω₃)²)`. Conserved for torque-free motion; with `gravity_torque > 0` it varies because the torque acts in the body frame.
- **Quat norm error:** `|‖q‖ − 1|`, kept near `1e-16` by per-substep renormalization; large values would signal integration blow-up.
- **Steps:** frames stepped since reset.

## 5. Guided Experiments

1. **Dzhanibekov flip.** Load `dzhanibekov`, set `time_scale = 0.5`, and watch the white `ω` vector relative to the cyan `I₂` axis. *Question: what happens to the sign of `ω₂` when the box flips, and do `Rotational energy` and `L` stay constant throughout?*
2. **Axis stability hierarchy.** Compare `stable_spin` (`ω` along `I₃`, the largest) against a manual run with `spin1 = 4.0, spin2 = 0, spin3 = 0` (spin about the smallest `I₁`) and the default `spin2 = 3.0` (`I₂`, intermediate). *Question: which two axes give bounded wobble, and which one destabilizes?*
3. **Gyroscopic precession.** Load `precessing_gyro`, then raise `gravity_torque` from `1.5` to `4.0` and try `damping = 0.05`. *Question: how does the gravity torque change the angle between `ω` and the cyan `z`-axis, and what does damping do to the precession rate?*

## 6. Model Limitations

The body is an idealized rectangular wireframe with no translational motion, contact, collisions, or aerodynamic drag; `Iᵢ` can be set arbitrarily without geometric consistency. `gravity_torque` uses a simplified fixed-axis offset torque rather than full Euler–Poisson equations with explicit Euler angles, and the `seed` control does not affect dynamics. Camera projection is a simple weak-perspective approximation.
