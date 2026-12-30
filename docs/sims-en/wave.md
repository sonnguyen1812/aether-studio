# Wave Interference

**Simulation ID:** `wave` · **Category:** Waves · **Default colormap:** `cyanotype`

## 1. What You See on Screen

A 2D scalar wavefield $u(x, y, t)$ rendered symmetrically around zero (resting state, crests, and troughs map to opposite ends of the `cyanotype` colormap around the zero midpoint). Waves propagate across the grid, diffract through slit apertures, interfere constructively and destructively, and either attenuate into sponge borders or reflect off the domain edges. Solid obstacles hold $u = 0$ and appear as resting gaps. You can click or drag directly on the canvas to inject Gaussian wave pulses.

## 2. Physical and Mathematical Mechanism

The simulation solves the 2D damped wave equation with a source term:

$$\frac{\partial^2 u}{\partial t^2} + 2\gamma \frac{\partial u}{\partial t} = c^2 \nabla^2 u + S(x, y, t)$$

- **Discretization:** Explicit finite-difference leapfrog on a uniform grid with the 5-point Laplacian $\nabla^2 u \approx u_{x-1}+u_{x+1}+u_{y-1}+u_{y+1}-4u$. Damping is integrated semi-implicitly per substep:
  $$u^{n+1} = \frac{2u^n - (1 - \gamma\Delta t)u^{n-1} + c^2 \Delta t^2 \nabla^2 u^n}{1 + \gamma\Delta t}$$
- **Time stepping & stability:** Frame time is scaled by `time_scale` (clamped to $0.05\,\text{s}$ before scaling) and split into $n_{\text{sub}} = \operatorname{clamp}(\lceil c\,\Delta t / 0.45 \rceil, 1, 64)$ substeps so the Courant number stays $\le 0.45$.
- **Boundaries:** `absorbing` adds a 1-cell Dirichlet frame ($u=0$) plus a sponge margin of $\operatorname{clamp}(\min(w,h)/28, 10, 28)$ cells that multiplies `next` by $0.94$ per substep. `reflective` omits the sponge and mirrors the adjacent interior row/column onto the outer frame (Neumann).
- **Slit barrier:** When enabled, a solid wall sits at $x \approx 0.32w$ with half-thickness $\max(\operatorname{round}(\min(w,h)/180), 2)$ cells spanning $y \in [0.10h, 0.90h]$. Slit half-height is $\max(\operatorname{round}(0.045h), 4)$ cells: two slits at $y = 0.5h \pm 0.17h$ when `source_mode = double` or `preset = double_slit`, otherwise one central slit at $y = 0.5h$.
- **Harmonic sources:** Each substep adds `drive = source_amp * 1.9 * sub_dt * sin(2π f t)` to `next` when `source_mode ≠ none`. `double` drives two parabolic-falloff disks (radius $\max(0.045h, 4)$) at $x=0.16w$, $y=0.36h$ and $0.64h$; `single` drives one disk at $x=0.18w$, $y=0.5h$; `plane` drives a vertical band at $x=0.10w$ (half-width $\max(0.012h, 2)$) over $y \in [0.08h, 0.92h]$ with `drive * 0.55`.
- **Pointer injection:** Pointer down injects a Gaussian (radius $\max(0.025h, 6)$, amplitude $1.8 \times \text{source\_amp}$); dragging lays Gaussians along the path (radius $\max(0.022\min(w,h), 5)$, amplitude $1.2 \times \text{source\_amp}$); mouse wheel steps `frequency` by $\pm 0.15\,\text{Hz}$.

## 3. Controls and Presets

| Key | Label | Type / Range (step) | Default | Meaning |
|---|---|---|---|---|
| `preset` | Scenario | select | `double_slit` | Loads one of the 5 presets below and resets the field |
| `wave_speed` | Wave Speed c | 50.0–260.0 (5.0) cell/s | 150.0 | Phase speed $c$; wavelength $\lambda = c/f$ |
| `damping` | Damping γ | 0.0–1.2 (0.02) 1/s | 0.22 | Viscous attenuation coefficient $\gamma$ |
| `frequency` | Source Freq f | 0.4–4.0 (0.05) Hz | 1.4 | Harmonic drive frequency of active sources |
| `source_amp` | Source Amp | 0.1–2.5 (0.05) | 1.0 | Drive strength for sources and pointer pulses |
| `source_mode` | Sources | select | `double` | `double` (Double Coherent), `single` (Single Point), `plane` (Plane Front), `none` (Manual Only) |
| `barrier` | Slit Barrier | toggle | `true` | Enables the internal slit wall at $x \approx 0.32w$ |
| `boundary` | Boundaries | select | `absorbing` | `absorbing` (Open Sea) or `reflective` (Reflective Walls) |
| `time_scale` | Time Scale | 0.1–3.0 (0.05) | 1.0 | Multiplier on simulation speed per frame |

| Preset ID | Name | c | γ | f | Amp | Sources | Barrier | Boundary | Reset state |
|---|---|---|---|---|---|---|---|---|---|
| `double_slit` | Double Slit | 150 | 0.22 | 1.4 | 1.0 | `double` | on | absorbing | Zero field; driven by two coherent sources before double slit |
| `ripple_tank` | Ripple Tank | 135 | 0.08 | 1.6 | 1.1 | `single` | off | reflective | Initial Gaussian at $(0.18w+\delta, 0.5h)$, $r=14$, amp $1.6A$ |
| `standing_modes` | Standing Modes | 175 | 0.02 | 1.8 | 0.6 | `none` | off | reflective | 25 Gaussians along $y=0.5h$ with $\sin^2(\pi t)$ envelope ($x \in [0.08w, 0.92w]$) |
| `corner_reflection` | Corner Reflection | 160 | 0.04 | 1.2 | 1.0 | `none` | off | reflective | Off-center Gaussian at $(0.22w+\delta, 0.28h)$, $r=12$, amp $2.0A$ |
| `sonic_boom` | Sonic Boom | 230 | 0.14 | 2.2 | 1.4 | `plane` | off | absorbing | Initial pulse at $(0.14w, 0.5h)$, $r=10$, amp $2.0A$ plus fast plane source |

*(Here $\delta = ((seed \bmod 17)/17 - 0.5)\times 0.04$ and $A = \text{source\_amp}$.)*

## 4. Metrics

- **Frequency** (`Hz`): current source frequency $f$.
- **Wavelength** (`cell`): computed as $c / \max(f, 0.01)$; gives the spatial period to compare against slit spacing and grid size.
- **Peak |u|**: maximum absolute displacement across the grid; tracks instantaneous amplitude and transient spikes.
- **Wave Energy**: $\frac{1}{2}\langle u^2 \rangle$ averaged over all cells (primary metric); rises while sources pump energy and decays under damping or absorbing boundaries.
- **Obstacle Cells**: count of `WALL_SOLID` cells in the mask (includes the solid outer frame in `absorbing` mode plus any barrier cells).
- **Steps**: cumulative substeps executed.

## 5. Guided Experiments

1. **Double-slit fringe spacing vs. wavelength:** Load `double_slit` ($c=150$, $f=1.4$, $\lambda \approx 107$ cells, slit spacing $d \approx 0.34h$). Observe the constructive lobes downstream. Now reduce `frequency` to `0.7 Hz` (doubling $\lambda$ to $\approx 214$ cells) with `damping = 0.15`. Notice how the angular separation between interference maxima widens. *Question:* if $f$ doubles at fixed $c$, what happens to fringe spacing?
2. **Cavity eigenmodes vs. open sea:** Load `standing_modes` (`reflective`, $\gamma=0.02$, `source_mode = none`). Watch the initial half-sine ridge break into persistent standing modes. Then switch `boundary` to `absorbing` and reset: compare how quickly `Wave Energy` and `Peak |u|` drop. *Question:* why do reflective walls trap normal modes while sponge margins absorb them?
3. **Corner reflection and single-slit diffraction:** Load `corner_reflection` ($\gamma=0.04$, `reflective`). Track the upper-left Gaussian pulse as it bounces off walls and reconstructs mirror-image paths. Then enable `barrier = true` and set `source_mode = plane` to drive the single central slit under reflective boundaries. *Question:* where do the reflected corner wavefronts appear to originate geometrically?

## 6. Model Limitations

- Strictly linear, nondispersive scalar wave equation: no nonlinear shock steepening, no refractive medium variation, and no moving emitter (the `sonic_boom` preset is a fast stationary plane source plus an initial pulse, not a true supersonic Mach cone).
- Uniform 5-point finite-difference stencil exhibits numerical dispersion when $\lambda$ approaches a few cells; substepping is capped at 64 substeps per frame.
- The absorbing layer is a simple constant-factor sponge ($\times 0.94$ per substep) behind a 1-cell $u=0$ frame, so grazing waves can partially reflect.
- Barrier geometry and source positions are fixed in normalized grid coordinates and reset on resize/preset change; solid obstacles are ideal Dirichlet ($u=0$) walls.
