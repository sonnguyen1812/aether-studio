# Discrete Quantum Walk (`quantum_walk`)

- **Simulation ID:** `quantum_walk` — **Name:** Discrete Quantum Walk
- **Category:** Quantum — **Default colormap:** `viridis`
- **Main equation:** `|ψ(t+1)⟩ = S · (I ⊗ C(θ)) |ψ(t)⟩`, with `C(θ)=[[cosθ, sinθ],[sinθ, −cosθ]]`, `S|x,L⟩=|x−1,L⟩`, `S|x,R⟩=|x+1,R⟩`

## 1. Overview and What You See on Screen

This simulation implements a one-dimensional discrete-time quantum walk (DTQW) on a lattice of `N = 256` sites. A walker carries a two-level internal coin state `L` (left) and `R` (right), represented by complex amplitudes at each position `x`.

The viewport renders `256` vertical bars from a baseline near the bottom (`0.86·H`), with height proportional to `sqrt(p(x) / p_max)` (a square-root scale so the tails stay visible), centered at `x = 128`:

- **`probability` mode:** bars are colored by relative probability `p(x)/p_max` (light blue to red/orange at the peak); peaks with `p > 0.35·p_max` get a dot marker.
- **`phase` mode:** bar color encodes the sign and magnitude of the total imaginary part `Im(L_x + R_x)` (blue for positive, red/orange for negative), revealing the interference pattern between the two propagating fronts.
- **Thin white line:** expectation position `<x>` (`Mean Position`).

Unlike a classical random walk (a Gaussian packet spreading diffusively with `σ ∝ √t`), quantum interference between paths produces two **ballistic fronts moving outward at nearly constant speed**, so `σ ∝ t`, with internal interference fringes and sharp outer peaks. Turning on dephasing destroys the interference and restores classical-like diffusive spreading.

## 2. Physical and Mathematical Mechanism

At each step the state is a pair of complex amplitudes `(L_x, R_x) ∈ ℂ²` for `x = 0..255`. Each discrete step has three phases:

1. **Generalized coin `C(θ)`:** applied independently at every site `x`:
   `L'_x = cosθ · L_x + sinθ · R_x`, `R'_x = sinθ · L_x − cosθ · R_x`.
   At `θ = π/4 ≈ 0.785`, `C(π/4) = 1/√2 [[1, 1],[1, −1]]` — the **Hadamard** matrix `H`. `C(θ)` is unitary (`C² = I`), preserving the norm.
2. **Shift `S`:** `L'` moves to `x − 1`, `R'` moves to `x + 1`. At the open boundaries `x = 0` and `x = 255` there is no target site, so amplitude leaving the lattice is dropped.
3. **Optional dephasing:** if `decoherence > 0`, at each site `x` a random phase `φ = (r − 0.5)·2π·d·4` is drawn (`r ∈ [0,1)` from the seeded xorshift RNG `seed`) and applied as `e^{iφ}` to both `L_x` and `R_x` at that site. The same phase acts on both coin components at a site, breaking phase coherence across sites over time.

**Initial state (`reset`):** center `center = 128` (movable by pointer), width `σ = initial_width`. If `σ > 0.05`: Gaussian envelope `g(x) = exp(−(x − c)² / (4σ²))`; if `σ = 0`: a delta at `x = c`. The initial coin state is `(|L⟩ + i|R⟩)/√2` (`L_x = g/√2`, `R_x = i·g/√2`), normalized so `Σ g² = 1`.

**Step pacing (`step`):** each frame runs `n = clamp(round(dt·60·time_scale), 1, 8)` discrete steps, then recomputes the metrics.

## 3. Controls and Presets

### Controls

| Key | Label | Meaning | Range (step) | Default |
|---|---|---|---|---|
| `coin_angle` | Coin Angle | Coin angle `θ` in `C(θ)`; `π/4 ≈ 0.785` is the Hadamard coin | `0.0` – `1.57` (`0.01`) | `0.785` |
| `decoherence` | Decoherence | Strength of per-site random phase each step (angle `4d` radians); `0` = fully unitary | `0.0` – `0.3` (`0.005`) | `0.0` |
| `initial_width` | Initial Width | Gaussian width `σ` of the initial packet; `0` = delta at center (changing resets) | `0.0` – `20.0` (`0.5`) | `0.0` |
| `time_scale` | Time Scale | Multiplier on discrete steps per frame | `0.25` – `4.0` (`0.25`) | `1.0` |
| `view_mode` | View Mode | Display mode: `Probability` or `Phase` | `probability`, `phase` | `probability` |
| `seed` | Seed | RNG seed for dephasing phases (changing resets) | `1` – `9999` (`1`) | `1337` |

### Presets

Each preset sets `(coin_angle, decoherence, initial_width)` and calls `reset()` (leaving `seed`, `time_scale`, `view_mode`, and `center` unchanged):

| ID | Name | `(coin_angle, decoherence, initial_width)` | Physics regime |
|---|---|---|---|
| `hadamard_ballistic` | Hadamard Ballistic | `(π/4, 0.0, 0.0)` | Canonical Hadamard coin; two symmetric ballistic peaks with central interference fringes |
| `grover_coin` | Grover Coin | `(0.98·π/2, 0.0, 0.0)` | `θ ≈ 1.539` near `π/2` (2-state Grover limit); fast spread skewed to one side |
| `localized` | Localized (Zeno-like) | `(0.001, 0.0, 0.0)` | Nearly identity coin (`C ≈ σ_z`); walker stays almost pinned, spreading very slowly |
| `decoherent` | Dephased / Classical-like | `(π/4, 0.12, 0.0)` | Hadamard coin with strong random phase; interference washed out into diffusive Gaussian |
| `wide_packet` | Wide Gaussian Packet | `(π/4, 0.0, 8.0)` | Wide initial packet `σ = 8`; splits into two sharp fronts as it propagates |

## 4. Metrics and How to Read Them

| Metric | Formula in code | How to read it |
|---|---|---|
| `Spread (σ)` (primary) | `sqrt(Σ p_x (x − <x>)²)` with normalized `p_x = |L_x|² + |R_x|²` | Spatial standard deviation; grows nearly linearly with `steps` (`σ ∝ t`) when `decoherence = 0`, slows toward `√t` under strong dephasing |
| `Mean Position` | `Σ p_x x / Σ p_x` | Center of mass; starts at `128.0`; drifts toward one side depending on the coin or boundary loss |
| `Norm` | `Σ_x (|L_x|² + |R_x|²)` | Stays near `1.0000` until fronts reach an edge; decreases as amplitude exits the open lattice at `x = 0` or `255` |
| `Peak Probability` | `max_x p_x` | Single-site peak probability; drops as the packet spreads, stays high for `localized` |
| `Inverse IPR` | `1 / Σ p_x²` (normalized `p_x`) | Effective number of occupied sites; `≈ 1` when localized on one site, grows with packet width |
| `Entropy` | `−Σ_{p_x>10⁻¹²} p_x ln p_x` | Shannon entropy of the position distribution (nats); rises with spreading and flatness |
| `Steps` | Count of discrete steps applied | Total applications of `S·C(θ)` since the last `reset()` |

## 5. Pointer Interaction

A left-button press (`PointerKind::Down`) at horizontal canvas coordinate `x` maps to `nx = round((x/width)·256)`, sets the origin `center = clamp(nx, 4, 251)`, and calls `reset()` — relocating the point source / packet to where you clicked. Drag/`Move` events are ignored; adjust the coin or dephasing with the sliders.

## 6. Guided Experiments

1. **Ballistic vs. diffusive:** load `hadamard_ballistic` and record `Spread (σ)` against `Steps` at `steps ≈ 10, 20, 40`. Then switch to `decoherent` (or raise `decoherence` to `0.15`) and repeat. *Question: in the unitary regime does `σ` scale linearly with `steps`, and how closely does the dephased walk approach `√steps`?*
2. **Sweep `coin_angle`:** start from `localized` (`θ = 0.001`) and increase `coin_angle` through `0.4`, `0.785` (Hadamard), `1.2`, `1.57`. Watch `Spread (σ)`, `Mean Position`, and the two-front shape. *Question: why do both `θ ≈ 0` and `θ ≈ π/2` keep the walker nearly pinned (one step every two steps), while `θ = π/4` gives the widest, most symmetric spread?*
3. **Interference in `phase` mode:** run `hadamard_ballistic` and switch `view_mode` to `phase`. Observe alternating blue/red fringes between the two fronts. *Question: where does destructive interference suppress amplitude, and how does the phase pattern differ between `hadamard_ballistic` and `grover_coin`?*
4. **Dephasing sweep:** fix `coin_angle = 0.785` and step `decoherence` through `0.0, 0.02, 0.06, 0.12, 0.25`; record `Spread (σ)`, `Peak Probability`, `Inverse IPR`, and `Entropy`. *Question: at what strength do the interference fringes disappear and `σ` switch to diffusive scaling?*
5. **Wide packet and pointer origin:** load `wide_packet` (`initial_width = 8`), then click near the left edge at `x ≈ 0.2·width` to move the center. *Question: how does the broad packet split into two fronts, and why does placing the origin near an edge make `Norm` drop quickly as amplitude exits the lattice?*

## 7. Model Limitations

- Fixed lattice `N = 256` with open boundaries (amplitude exiting `x < 0` or `x > 255` is discarded, lowering `Norm`); no periodic wrap or reflection.
- Real 2-state coin `C(θ)` only; no general complex coins (e.g., 3×3 Grover or Fourier coins) or higher-dimensional lattices.
- Dephasing is a site-local random phase (same angle on `L` and `R`), not a full thermal bath or projective measurement channel.
- Rendering uses a square-root height scale `sqrt(p/p_max)`, so bar heights are not linear in true probability.
