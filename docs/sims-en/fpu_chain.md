# FPU Nonlinear Chain (`fpu_chain`)

## Overview

`fpu_chain` (FPU Nonlinear Chain) simulates a one-dimensional lattice of **128 unit-mass particles** connected by quadratic ($\alpha$) and quartic ($\beta$) nonlinear springs, with fixed ends at $i = 0$ and $i = 127$. It models the classic **Fermi–Pasta–Ulam–Tsingou (FPU, 1955)** chain for studying how energy spreads among vibrational modes in a nonlinear system: instead of thermalizing immediately, a weakly nonlinear chain can nearly **return** to its initial state (Fermi recurrence).

The equation of motion for each interior particle $i = 1,\dots,N-2$ is:

$$\ddot{q}_i = (q_{i+1} - 2q_i + q_{i-1}) + \alpha\left[(q_{i+1}-q_i)^2 - (q_i-q_{i-1})^2\right] + \beta\left[(q_{i+1}-q_i)^3 - (q_i-q_{i-1})^3\right]$$

with fixed boundary conditions $q_0 = q_{N-1} = 0$ and $v_0 = v_{N-1} = 0$. The potential energy stored in each bond with stretch $dr = q_{i+1} - q_i$ is $V(dr) = \frac{1}{2}dr^2 + \frac{\alpha}{3}dr^3 + \frac{\beta}{4}dr^4$. Studio category: **Mechanics**.

## Physics

- **Quadratic spring ($\alpha > 0$)**: breaks the $q \mapsto -q$ symmetry (asymmetric compression/extension), generates even harmonics, and enables strong nonlinear wave propagation.
- **Quartic spring ($\beta > 0$)**: symmetric under $q \mapsto -q$, generates odd harmonics, and favors self-localized wavepackets/solitons at larger amplitudes.
- **Recurrence vs. thermalization**: for small $\alpha, \beta$, the chain stays close to a harmonic system; energy injected into one mode (typically the fundamental mode $\sin(\pi i / (N-1))$) flows into other modes and then focuses back near the initial state. With stronger nonlinearity or broadband initial conditions, energy spreads more evenly (equipartition/thermalization).
- **Numerical integrator**: symplectic velocity Verlet with automatic substepping so $h \le 0.015$, giving good energy conservation when `damping = 0`.

## Controls

| Key | Label | Type | Range / step | Default | Effect |
|---|---|---|---|---|---|
| `alpha` | Quadratic Nonlinearity | Range | $0.0$ – $1.0$, step $0.01$ | `0.25` | Quadratic nonlinear coefficient $\alpha$ |
| `beta` | Quartic Nonlinearity | Range | $0.0$ – $1.0$, step $0.01$ | `0.0` | Quartic nonlinear coefficient $\beta$ |
| `damping` | Damping | Range | $0.0$ – $0.05$, step $0.001$ | `0.0` | Velocity damping factor (multiplies $(1 - \text{damping}\cdot h)$ per substep) |
| `time_scale` | Time Scale | Range | $0.1$ – $3.0$, step $0.1$ | `1.0` | Multiplier on time step per frame |
| `view_mode` | View Mode | Select | `displacement`, `velocity`, `energy` | `displacement` | Coloring mode of the chain |
| `seed` | Seed | Range | $1$ – $9999$, step $1$ | `1337` | Random seed (changing it resets the simulation) |

`view_mode` options:
- **Displacement** (`displacement`): colors each site by its displacement $q_i$ normalized to the drawing amplitude (cool blue to warm orange/yellow).
- **Velocity** (`velocity`): colors each site by velocity $v_i$ mapped through $(1.2 v_i + 0.5)$ clamped to $[0, 1]$.
- **Energy Density** (`energy`): colors each site by the local energy proxy $2.2\,dr^2 + 0.6\,v_i^2$ clamped to $[0, 1]$.

## Presets

Each preset resets $q, v$ (and sets $\alpha, \beta$ to the preset values) and recomputes the initial energy $E_0$; `damping`, `time_scale`, `view_mode`, and `seed` are preserved.

| Preset | Name | $\alpha$ | $\beta$ | Initial state ($i = 1 \dots 126$) |
|---|---|---|---|---|
| `alpha_chain` | Alpha FPU | `0.25` | `0.0` | Fundamental mode $q_i = 0.8\sin\left(\frac{\pi i}{127}\right)$, $v_i = 0$ |
| `beta_chain` | Beta FPU | `0.0` | `0.3` | Fundamental mode $q_i = 0.6\sin\left(\frac{\pi i}{127}\right)$, $v_i = 0$ |
| `localized_packet` | Localized Wavepacket | `0.25` | `0.05` | Gaussian packet around $c = 64$: $g_i = e^{-(i-c)^2/40}$, $q_i = 0.35 g_i$, $v_i = 0.6 g_i$ |
| `thermal` | Thermalized Bath | `0.25` | `0.1` | Seeded uniform random noise in $[-0.5, 0.5]$ for both $q_i$ and $v_i$ |
| `recurrence` | Fermi Recurrence | `0.25` | `0.15` | Fundamental mode $q_i = 0.8\sin\left(\frac{\pi i}{127}\right)$, $v_i = 0$ |

## Metrics and How to Read Them

| Metric | Formula / meaning | Interpretation |
|---|---|---|
| **Total Energy** | $E = K + U$ | Current total energy; nearly conserved when `damping = 0`. |
| **Kinetic Energy** | $K = \sum_i \frac{1}{2} v_i^2$ | Total kinetic energy of the chain. |
| **Potential Energy** | $U = \sum_{i=0}^{N-2} V(q_{i+1}-q_i)$ | Total potential energy across all 127 springs. |
| **Energy Drift** | $(E - E_0)/E_0 \times 100\%$ | Relative energy deviation from the post-reset baseline; checks integrator conservation. |
| **Recurrence** *(primary)* | $\dfrac{\langle q, q_0\rangle}{\|q\|\,\|q_0\|}$ | Cosine similarity between current and initial displacement vectors: starts at $1.0$, drops near $0$ (or negative) during dispersion, and climbs back toward $1.0$ on recurrence. |
| **Max Displacement** | $\max_i |q_i|$ | Peak displacement magnitude; also sets vertical auto-scaling (floor $0.4$). |
| **Steps** | Count of `step()` calls | Number of simulation frames elapsed. |

**Visual rendering**: the chain is drawn around a baseline at $0.56$ of the canvas height; even-indexed nodes are drawn as circles whose radius scales with bond strain $|dr|$, joined by line segments. A bottom energy bar ($0.9$ height) shows **orange** = kinetic energy fraction and **blue** = potential energy fraction.

## Pointer Interaction

Pointer input acts only on **press down** (`PointerKind::Down`; drag/move is ignored):
- Horizontal position $x \in [0, \text{width}]$ maps to site $i = \operatorname{round}\!\left(\frac{x}{\text{width}}(N-2)\right) + 1$, clamped to $[1, N-2]$.
- Vertical position determines a signed velocity kick: $\text{kick} = \operatorname{clamp}(0.5 - y/\text{height}, -0.5, 0.5)\times 2 \in [-1, 1]$ (positive in the upper half, negative in the lower half, zero at mid-height).
- The impulse is added to velocities of 5 consecutive sites starting at $i$ and extending rightward (`idx = min(i + j, N - 2)` for $j = 0 \dots 4$) with linearly decaying weights $\text{kick}\cdot(1 - 0.15j)$ (from $1.0$ down to $0.40$).

## Suggested Experiments

1. **Linear limit check**: select `alpha_chain` and set `alpha = 0`, `beta = 0`. The fundamental mode oscillates harmonically forever; `Recurrence` oscillates periodically near 1 and energy never spreads to other modes.
2. **Fermi recurrence sweep**: start from `recurrence` and watch `Recurrence` dip deeply before returning near $1.0$. Vary `alpha` and `beta` (e.g., `alpha = 0.1, 0.25, 0.5`) to see how the recurrence period shifts.
3. **Parity of $\alpha$ vs. $\beta$ springs**: compare `alpha_chain` ($\beta = 0$) and `beta_chain` ($\alpha = 0$) in `Displacement` view. Note that `beta_chain` preserves $q \mapsto -q$ symmetry while `alpha_chain` develops strong compression/extension asymmetry.
4. **Soliton and localized wavepacket**: choose `localized_packet` and switch to `view_mode = energy`. Watch the right-moving energy pulse split into localized packets that pass through each other without dissipating when `damping = 0`.
5. **Thermalization and damping**: select `thermal`, change `seed` a few times, and inspect `view_mode = energy`. Then raise `damping` to `0.005`–`0.02`: total energy decays (the bottom kinetic/potential bar shrinks) and the chain settles to equilibrium; compare `Energy Drift` at `damping = 0` across different `time_scale` settings.
