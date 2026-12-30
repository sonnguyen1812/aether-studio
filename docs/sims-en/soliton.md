# KdV Solitons

## 1. What You See on Screen

A scrolling **space-time kymograph** of a 1D wave field `u(x, t)`. Horizontal position `x` spans the periodic domain `L = 64` across 256 grid points; time flows downward as new snapshots push older rows upward (192-row history). The copper colormap maps `u` from `−0.35·peak` (dark) through zero to `1.05·peak` (bright). Solitary waves appear as bright diagonal ridges whose slope gives their speed; elastic collisions show ridges crossing and emerging intact. Clicking or dragging horizontally injects a localized Gaussian bump into `u(x)`.

## 2. Physical and Mathematical Mechanism

The simulation integrates the 1D Korteweg–de Vries (KdV) equation with adjustable dispersion and nonlinearity:

```
∂u/∂t + 6·nl·u ∂u/∂x + disp·∂³u/∂x³ = 0
u = (2κ² / nl) · sech²(κ(x − 2·disp·nl·A·t))
```

A single soliton of amplitude `A` has inverse width `κ = √(nl·A / 2)` and travels in `+x` at speed `c = 2·disp·nl·A`. Taller solitons are narrower and faster, so they overtake shorter ones in collisions and pass through with conserved shape and amplitude.

**Numerical method:** Split-step Fourier scheme on a periodic 256-point grid (`Δx = 0.25`). Each sub-step `hs` applies:
1. Half linear dispersion step in Fourier space: `û(k) ← exp(+i · disp · k³ · hs/2) · û(k)`.
2. Full nonlinear step `u_t = −3·nl·∂(u²)/∂x` by 4th-order Runge–Kutta using centered flux differences `c(u_{i+1}² − u_{i−1}²)` with `c = −3·nl/(2Δx)`.
3. Second half linear step, then optional exponential damping `u ← u · exp(−damping·hs)`.

Adaptive micro-substepping keeps `hs ≤ 2.4·Δx / (6π·nl·max|u|)` (up to 16 sub-steps). Per frame, `round(dt·60·time_scale)` (clamped 1–16) sub-steps of size `dt` are executed.

## 3. Controls and Presets

| Key | Label | Range (step) | Default | Effect |
|---|---|---|---|---|
| `amplitude1` | Soliton 1 Amp | 0.1–2.5 (0.05) | 1.4 | Primary soliton/bump amplitude (resets) |
| `amplitude2` | Soliton 2 Amp | 0.0–2.5 (0.05) | 0.7 | Secondary soliton/bump amplitude (resets) |
| `dispersion` | Dispersion | 0.2–2.0 (0.05) | 1.0 | Coefficient of `∂³u/∂x³` |
| `nonlinearity` | Nonlinearity | 0.1–2.0 (0.05) | 1.0 | Coefficient `nl` of `6·u·u_x` |
| `damping` | Damping | 0.0–0.2 (0.005) | 0.0 | Exponential decay rate `exp(−damping·t)` |
| `dt` | Time Step | 0.002–0.03 (0.001) | 0.02 | Physical sub-step `dt` per frame increment |
| `time_scale` | Time Scale | 0.1–3.0 (0.1) | 1.0 | Scales sub-steps per frame (`dt·60·time_scale`) |
| `seed` | Seed | 1–9999 (1) | 42 | RNG seed for `kdv_turbulence` (resets) |

Selecting a preset restores base parameters (`disp=1, nl=1, damping=0, dt=0.02`) and sets:
- `two_soliton` (**Two-Soliton Collision**): `amp1 = 1.4` at `0.22L`, `amp2 = 0.7` at `0.46L`; fast tall soliton overtakes slow one.
- `single_soliton` (**Single Soliton**): `amp1 = 1.2` at `0.30L`; clean constant-speed ridge.
- `soliton_train` (**Soliton Train**): Five `sech²` pulses of decreasing amplitude `[1.1, 0.90, 0.75, 0.61, 0.46]` spaced across `x/L = 0.12…0.88`.
- `kdv_turbulence` (**KdV Turbulence**): `amp1 = 1.0`; seeded sum of Fourier modes `m = 1…10` with weights `∝ 1/√m` and random phases.
- `wave_breaking` (**Wave Breaking**): `amp1 = 1.6, amp2 = 0.8`; downward `tanh` shelf at `0.42L` plus a `sech²` bump at `0.62L`.

**Pointer:** Clicking/dragging adds a Gaussian `exp(−0.5·(d/2.2)²)` centered at pointer `x`, scaled by `0.9·amplitude1` on click and `0.4·amplitude1` on drag.

## 4. Metrics and How to Read Them

- **Max Amplitude** (primary): Peak value `max(u)`; constant for a pure soliton, returns near its initial value after an elastic collision.
- **L2 Norm** (`√(∫ u² dx)`): Wave energy-like invariant of KdV; nearly constant when `damping = 0`.
- **Mass** (`∫ u dx`): Conserved integral; constant without damping or external bumps.
- **Peaks**: Number of local maxima above `0.15·max(u)`; tracks separate solitons emerging from collisions or turbulence.
- **Steps**: Number of `step()` calls executed.

## 5. Guided Experiments

1. **Elastic collision:** Run `two_soliton` with `damping = 0`, `time_scale = 1.0`. Watch the steeper ridge overtake the slower one; verify that **Peaks** returns to `2` and **Max Amplitude** recovers after crossing.
2. **Speed vs. amplitude:** Run `single_soliton` at `amplitude1 = 0.6` then `2.0`. Compare the slope of the bright ridge in the kymograph against `c = 2·disp·nl·A`.
3. **Damping of solitons:** Set `soliton_train` with `damping = 0.0` vs. `0.05`. Observe how **Max Amplitude** and **L2 Norm** decay and ask whether damping merely lowers height or also broadens and slows each pulse.

## 6. Model Limitations

- Only the positive `+x` traveling branch of KdV solitons is initialized; rarefaction and negative-polarity waves are not modeled as analytical solitons.
- The split-step splitting error is `O(hs)` per micro-step (Strang-like linear–nonlinear–linear), so large `dt` or strong nonlinearity introduces small phase drift.
- Initial profiles are superpositions of exact solitons, which radiate small dispersive tails when overlapped before relaxation.
- 1D periodic domain only: no transverse instability, viscosity beyond uniform linear damping, or physical boundary reflection.
