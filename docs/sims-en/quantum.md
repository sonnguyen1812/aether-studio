# Quantum Wave Packet

A 2D time-dependent Schrödinger equation solver using split-step Fourier propagation. Gaussian wave packets (or vortex pairs) evolve on a fixed periodic grid through free space, harmonic traps, slits, and potential barriers.

## What You See on Screen

A 128×128 field rendered over the domain $[-8, 8]^2$ (default `cyanotype` colormap). The view depends on `Field View` (`color_mode`):

- **Probability |ψ|²** (`magnitude`, default): normalized intensity from $0$ to the instantaneous peak, showing where the particle is likely to be found.
- **Phase arg ψ** (`phase`): phase angle mapped to $[-\pi, \pi]$, exposing wavefront tilt, interference fringes, and vortex winding (no interpolation, nearest-neighbor).
- **Real Part Re ψ** (`real`): signed real amplitude mapped symmetrically around zero, showing wave crests and troughs.

## Physical and Mathematical Mechanism

The simulation integrates the 2D Schrödinger equation (`META.equation`):

$$i\hbar \frac{\partial \psi}{\partial t} = \left[-\frac{\hbar^2}{2m}\nabla^2 + V(x,y)\right]\psi$$

Each step advances by $\Delta t_{\text{eff}} = \text{dt} \times \text{time\_scale}$ using **Strang-split Fourier propagation**:

1. **Half potential step** in position space: $\psi \leftarrow e^{-i V \Delta t_{\text{eff}} / 2\hbar}\psi$.
2. **Full kinetic step** in momentum space: 2D FFT, multiply by $e^{-i (\hbar^2 k^2 / 2m)\Delta t_{\text{eff}} / \hbar}$ where $k_x, k_y$ are FFT frequencies ($\Delta x = 16/128 = 0.125$), then inverse 2D FFT.
3. **Second half potential step**: identical to step 1.

Initial packets are normalized to unit norm ($\int |\psi|^2 dx\,dy = 1$) and multiplied by a global phase derived from the simulation seed. If `phase_kick` $\Delta k \ne 0$, the reset state is multiplied by $e^{i \Delta k x}$, adding momentum $\hbar \Delta k$ along $x$. Vortex presets use $\psi \propto (dx + i\,q\,dy)e^{-r^2/2\sigma^2}$ with topological charge $q = \pm 1$. Clicking or dragging the canvas injects a local Gaussian packet ($\sigma = 0.45$, $k_x = 2.0$; amplitude $0.45$ on press, $0.08$ on drag).

## Controls

| Key | Meaning | Range | Default |
|---|---|---|---|
| `hbar` | Reduced Planck constant ħ | 0.1–2.0 (step 0.05) | 0.5 |
| `mass` | Particle mass m | 0.2–4.0 (step 0.1) | 1.0 |
| `potential_strength` | Overall potential multiplier (rebuilds V) | 0.0–5.0 (step 0.05) | 1.0 |
| `barrier_height` | Barrier height $V_0$ (multiplied by potential scale) | 0.0–12.0 (step 0.25) | 4.0 |
| `barrier_width` | Total barrier thickness | 0.1–0.8 (step 0.05) | 0.5 |
| `phase_kick` | Initial phase gradient $\Delta k$ along x (triggers reset) | −2.0–2.0 (step 0.1) | 0.0 |
| `packet_width` | Initial Gaussian width σ (triggers reset) | 0.3–1.5 (step 0.05) | 0.7 |
| `dt` | Base time step per frame | 0.005–0.1 (step 0.005) | 0.02 |
| `time_scale` | Simulation speed multiplier (effective dt = dt × time_scale) | 0.1–4.0 (step 0.1) | 1.0 |
| `color_mode` | Field view: `magnitude`, `phase`, `real` | select | `magnitude` |

## Presets

| ID | Name | Potential and Initial State |
|---|---|---|
| `free_packet` | Free Packet | $V=0$; packet at $(-3, 0)$ with $\sigma=0.7$, $k=(3.0, 0.6)$. |
| `harmonic` | Harmonic Trap | $V=\tfrac{1}{2}\cdot\text{scale}\cdot(x^2+y^2)$; packet at $(2.2, 0.8)$, $k=(0,0)$. |
| `double_slit` | Double Slit | Barrier at $|x|<\text{width}/2$, $V_0=8$, slits open for $|y\mp 1.0|<0.45$; packet at $(-3.2,0)$, $\sigma=0.77$, $k=(5,0)$. |
| `barrier` | Barrier Tunneling | Barrier at $|x|<\text{width}/2$, $V_0=3$, width $0.5$; packet at $(-3.2,0)$, $k=(3.2,0)$. |
| `resonant_double_barrier` | Resonant Double Barrier | Two barriers at $|x|=0.7$ ($||x|-0.7|<\text{width}/2$), $V_0=6$; packet at $(-3.2,0)$, $k=(3.2,0)$. |
| `triple_slit` | Triple Slit | Barrier at $|x|<\text{width}/2$, $V_0=8$, three openings at $y=0,\pm 1.2$ (half-width $0.35$); packet at $(-3.2,0)$, $\sigma=0.77$, $k=(5,0)$. |
| `vortex_pair` | Vortex Pair | $V=0$, `color_mode="phase"`; two vortices at $(-1.8,0)$ ($q=+1$) and $(1.8,0)$ ($q=-1$), $\sigma=0.84$. |

## Metrics and How to Read Them

- **Norm ⟨ψ|ψ⟩**: Integrated probability $\int |\psi|^2 dx\,dy$; should stay near $1.0$ (unitary conservation).
- **Energy ⟨H⟩**: Total expectation $\langle T\rangle + \langle V\rangle$; conserved for time-independent potentials.
- **Kinetic E / Potential E**: Spectral expectation $\frac{\hbar^2}{2m}\int k^2|\hat\psi|^2 dk$ and spatial $\int V|\psi|^2 dx\,dy$.
- **Centroid**: Probability-weighted mean position $(\langle x\rangle, \langle y\rangle)$; tracks group velocity and trapping.
- **Width σ** (primary metric): RMS spread $\sqrt{\langle (x-\langle x\rangle)^2+(y-\langle y\rangle)^2\rangle}$; grows under free dispersion and oscillates in a trap.
- **Transmitted**: Fraction of norm with $x > x_0$, where $x_0 = \text{barrier\_width}/2 + 0.1$ (or $0.8 + \text{barrier\_width}/2$ for `resonant_double_barrier`); measures tunneling or slit passage.

## Guided Experiments

1. **Free dispersion vs. ħ and m** — Run `free_packet`, record Width σ and Centroid at start, then lower `hbar` to 0.1 and raise `mass` to 4.0 and reset. **Question:** Why does the packet spread more slowly, and how does the group velocity $\hbar k/m$ shift the centroid?
2. **Tunneling through a thick barrier** — Load `barrier` (`V₀=3`, width 0.5), let the packet hit the wall, then raise `barrier_width` to 0.8 or `barrier_height` to 8 and reset. **Question:** How do Transmitted and Norm behave, and why does the packet split into reflected and transmitted lobes?
3. **Resonant double barrier & vortex phase** — Run `resonant_double_barrier` and watch Transmission as the packet traverses the well between the two walls at $x=\pm 0.7$; compare with `barrier`. Then load `vortex_pair` in `phase` view. **Question:** How do quasi-bound resonances enhance transmission, and how do the $+1/-1$ vortex charges show opposite phase winding?

## Model Limitations

- Single-particle 2D effective model: no spin, Pauli exclusion, multi-particle entanglement, or measurement collapse.
- Fixed 128×128 grid on $[-8,8]^2$ with **periodic boundaries** from the FFT; packets wrap around edges and can re-interfere.
- Split-step Strang splitting introduces $O(\Delta t_{\text{eff}}^3)$ local error when $V$ and $T$ do not commute; coarse $\Delta x=0.125$ limits high-momentum fidelity.
- Pointer painting adds amplitude without renormalization, so Norm can exceed 1; `phase_kick` and `packet_width` edits reset the simulation.
