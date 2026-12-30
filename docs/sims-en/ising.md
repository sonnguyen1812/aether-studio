# Ising Model

The 2D Ising Model studio simulates ferromagnetic and disordered spin systems on a periodic square lattice using four Monte Carlo update rules: Metropolis, checkerboard, Kawasaki exchange, and Wolff cluster flips.

## What You See on Screen

- A 96 × 96 periodic (toroidal) lattice of binary spins rendered on the selected colormap (default `copper`), with spin `+1` mapped to the upper end (`1.0`) and spin `-1` to the lower end (`0.0`).
- With **Domain Walls** enabled, teal lines highlight every nearest-neighbor boundary where adjacent spins differ, tracing domain contours and thermal excitations in real time.
- The canvas resolution can be larger than the 96 × 96 physics grid; pixels are nearest-neighbor sampled and pointer coordinates are mapped proportionally onto the lattice.

## Physical and Mathematical Mechanism

The Hamiltonian and transition probability shown in the simulation metadata are:

```text
E = -sum J_ij s_i s_j - H sum s_i,    P = min(1, exp(-dE / T))
```

- **Lattice and disorder:** `s_i ∈ {-1, +1}` on a 96 × 96 toroidal grid (`N = 9216`). Each bond takes `J_ij = J (1 + g)` with `g ~ Uniform(-sigma, +sigma)` when `sigma > 0`, or `J_ij = J` when `sigma = 0`.
- **Observables:** Magnetization per spin is `M = (1/N) sum s_i`; energy per spin is `E/N = (-sum J s_i s_j - H sum s_i) / N`, counting each periodic right and down bond once; domain-wall fraction is the fraction of the `2N` right/down bonds joining opposite spins.
- **Single-spin flip ΔE (Metropolis / Checkerboard):** For spin `s_i` with four-neighbor sum `nbr`, the code computes `dE = 2 s_i (j_avg · nbr + H)` with `j_avg = 0.25 (J_i + J_left + J_up + J_down)` and temperature floor `T >= 0.05`. For clean ferromagnets (`J = 1`, `H = 0`), the critical temperature is `Tc ≈ 2.269 J/kB`.
- **Dynamics modes:**
  - **Checkerboard (default):** Updates even-parity and odd-parity sublattices sequentially, attempting every spin once per sweep while keeping simultaneous updates independent.
  - **Metropolis:** Attempts `N` uniformly random single-spin flips per sweep.
  - **Kawasaki:** Attempts `N` random exchanges of opposite-spin pairs per sweep, conserving total magnetization by swapping spins rather than flipping them (`dE = 2 (s_1 - s_2)(J_1 h_1 - J_2 h_2)`; external field is omitted).
  - **Wolff Cluster:** Flips one connected cluster of aligned spins per sweep, adding each same-spin neighbor with probability `p_add = clamp(1 - exp(-2 J / T), 0, 1)` using uniform `J = coupling` (ignores bond disorder and external field).

## Controls and Presets

| Control key | Meaning | Range / Options | Default |
|---|---|---|---|
| `temperature` | Thermal energy `T` (`J/kB`) | `0.2` – `5.0` (step `0.01`) | `2.269` |
| `field` | External magnetic field `H` (`h`) | `-1.0` – `1.0` (step `0.01`) | `0.0` |
| `coupling` | Exchange coupling `J` (`J`) | `0.2` – `2.0` (step `0.05`) | `1.0` |
| `disorder` | Relative bond disorder amplitude `sigma` | `0.0` – `1.0` (step `0.02`) | `0.0` |
| `sweep_speed` | Simulation sweeps executed per frame | `1.0` – `24.0` (step `1.0`) | `6.0` |
| `seed` | RNG seed for spins and disorder | `1` – `9999` (step `1`) | `1337` |
| `dynamics_mode` | Monte Carlo update rule | `metropolis`, `checkerboard`, `kawasaki`, `wolff` | `checkerboard` |
| `show_domain_walls` | Overlay domain-wall boundaries | toggle (`true` / `false`) | `true` |

- **Pointer:** Clicking or dragging with the primary mouse button flips spins inside a radius-2 circular brush (each spin flips at most once per stroke). Scrolling the mouse wheel shifts `temperature` by `±0.1`.

| Preset id | Name | Key settings |
|---|---|---|
| `ferromagnetic` | Ferromagnetic | T=1.2, H=0.05, speed=6, checkerboard, ordered (+1) init, σ=0 |
| `critical` | Critical Point (Tc=2.269) | T=2.269, H=0, speed=4, checkerboard, random init, σ=0 |
| `quench` | First-Order Quench | T=0.5, H=0, speed=8, Metropolis, random init, σ=0 |
| `domain_wall` | Domain Wall | T=1.5, H=0, speed=4, checkerboard, left +1 / right -1 init |
| `wolff_critical` | Wolff Critical | T=2.269, H=0, speed=4, Wolff, random init, σ=0 |
| `spin_glass` | Spin Glass (Random J) | T=1.2, H=0, speed=4, Metropolis, random init, σ=0.7 |
| `paramagnetic` | Paramagnet | T=4.5, H=0, speed=6, Metropolis, random init, walls off |
| `nucleation` | Nucleation | T=2.0, H=0.35, speed=8, Metropolis, central +1 disk (r=16) in -1 sea |

All presets set `coupling = 1.0` and trigger a reset.

## Metrics and How to Read Them

- **Magnetization / |Magnetization|:** Signed and unsigned mean spin per site in `[-1, 1]`. Near `±1` indicates long-range order; near `0` indicates a symmetric disordered phase (or, in Kawasaki, balanced domain coexistence).
- **Energy / spin:** Average energy density `E/N` (negative when aligned ferromagnetically). Lower (more negative) values indicate stronger spin alignment.
- **Domain walls:** Percentage of periodic nearest-neighbor bonds connecting opposite spins (`0%` perfect order, `50%` uncorrelated spins).
- **Temperature / Field:** Current `T` in `J/kB` and `H` in `h`.
- **Specific Heat Cv:** `Var(E) · N / T²`, peaking near the order–disorder transition.
- **Susceptibility chi:** `Var(M) · N / T`, measuring magnetization fluctuations and peaking near criticality.
- **Binder U4:** `1 - <M⁴> / (3 <M²>²)`. Approaches `0` in the symmetric paramagnetic phase and `2/3 ≈ 0.667` in the ordered phase; curves at different settings shift smoothly across `Tc`.
- **Acceptance:** Cumulative accepted-move ratio since reset (for Wolff, flipped cluster spins count as both attempts and accepts, reporting `100%`).

Cumulative thermodynamic accumulators (`Cv`, `chi`, `U4`, `Acceptance`) persist across sweeps until Reset or a preset is applied.

## Guided Experiments

1. **Critical Slowing Down vs. Wolff Clustering (`critical` vs. `wolff_critical`):** Run `critical` (T=2.269, checkerboard) and watch `Domain walls` fluctuate and `|Magnetization|` switch slowly between domains. Then switch to `wolff_critical` at the same temperature: observe large clusters flipping coherently and compare how quickly `Binder U4`, `Cv`, and `chi` settle. *Question:* Why does local single-spin dynamics equilibrate slowly near `Tc`, while Wolff cluster flips overcome critical slowing down?
2. **Quench Coarsening and Conserved Kawasaki Dynamics (`quench` and `kawasaki`):** Apply `quench` (T=0.5 from a random start) and watch `Domain walls` drop as domains coarsen and `Energy / spin` falls toward `-2`. Next, load `critical` and switch `dynamics_mode` to `kawasaki`: observe domains coarsen at fixed `Magnetization` with striped or bicontinuous patterns. *Question:* How do domain-wall kinetics differ when total spin is conserved?
3. **Disorder Pinning and Field-Driven Nucleation (`spin_glass` and `nucleation`):** Run `spin_glass` (σ=0.7, T=1.2) and notice ragged domain walls pinned around random-bond bottlenecks; then run `nucleation` (T=2.0, H=0.35) and watch the central `+1` droplet compete with thermal noise. Turn `field` down to `0.0` or flip spins with the brush to test metastability. *Question:* Why does bond disorder eliminate sharp domain-wall motion while a positive field biases droplet growth?

## Model Limitations

- Lattice size is fixed at 96 × 96 (`9216` spins); no finite-size scaling or lattice dimension control is exposed.
- Kawasaki dynamics omits the external field in `dE`, and Wolff cluster updates ignore both `field` and random bond disorder (`disorder`), always using uniform `coupling`.
- Under non-zero `disorder`, single-spin flip `dE` approximates neighbor couplings with the local four-bond average `j_avg`, whereas energy reporting uses individual `bonds[idx]` values.
- `Cv`, `chi`, and `U4` are raw cumulative sweep averages without autocorrelation binning; changing `temperature` mid-run mixes samples collected at different temperatures into accumulators normalized by the current `T`.
