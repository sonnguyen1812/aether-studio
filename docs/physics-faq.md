# Aether Physics FAQ

Conceptual answers to common "why does this happen?" questions across the Aether studio. Each entry pairs a short physical explanation with the exact simulation and preset where you can watch it unfold.

---

## 1. Why is chaos deterministic yet unpredictable?

The equations are completely deterministic and conserve energy, but trajectories near hyperbolic points separate exponentially as \(e^{\lambda t}\) with \(\lambda > 0\). Tiny differences of \(10^{-4}\) grow macroscopic within seconds, so prediction fails without infinitely precise initial conditions.

- **See it:** `pendulum` → *Coupled Pair / Sensitivity* (`sensitivity`) — watch `Max Divergence` and `Lyapunov λ`; also `lorenz` → *Lorenz Butterfly* (`lorenz_classic`) for `Lyapunov λ > 0` while `Divergence < 0`.

## 2. Why do waves create bright and dark fringes?

Interference is linear superposition, not particles colliding: where path differences are an integer number of wavelengths crests add constructively, and where they differ by half a wavelength they cancel.

- **See it:** `wave` → *Double Slit* (`double_slit`) — sweep `frequency` with the mouse wheel and watch `Wavelength` shrink as fringes tighten; `maxwell_2d` → *Double Slit Interference* (`double_slit`) shows the same in Maxwell fields.

## 3. Why does a free quantum wave packet spread even with no forces?

A localized packet is a superposition of momentum modes, so Heisenberg uncertainty \(\Delta x \Delta p \ge \hbar/2\) forces spatial width to grow over time as a wave packet disperses—even in vacuum.

- **See it:** `quantum` → *Free Packet* (`free_packet`) — `Centroid` drifts at constant group velocity while `Width σ` widens; lowering `packet_width` or `mass` accelerates the spread.

## 4. Why can a quantum particle tunnel through a barrier taller than its energy?

Because probability amplitude obeys a wave equation, it does not drop to zero inside a classically forbidden barrier; it decays exponentially and emerges with finite transmission on the far side.

- **See it:** `quantum` → *Barrier Tunneling* (`barrier`) — compare `Energy ⟨H⟩` against `barrier_height` (`V₀`) and raise `V₀` toward 8–12 to watch transmission shrink without vanishing.

## 5. Why does a quantum walk spread ballistically instead of diffusively?

A classical random walk adds probabilities incoherently and spreads as \(\sqrt{t}\). A quantum walk keeps complex amplitudes that interfere constructively at the outer wavefronts, spreading linearly with time (\(\sigma \propto t\)).

- **See it:** `quantum_walk` → *Hadamard Ballistic* (`hadamard_ballistic`) — watch `Spread (σ)` grow linearly with sharp edge peaks; switch to *Dephased / Classical-like* (`decoherent`) or raise `decoherence` to recover \(\sqrt{t}\) diffusion.

## 6. Why do solitons survive collisions without breaking apart?

In the KdV equation, nonlinear steepening balances cubic dispersion. When two localized waves collide, they interact nonlinearly and exchange phase, then re-emerge with their exact original shapes, amplitudes, and speeds.

- **See it:** `soliton` → *Two-Soliton Collision* (`two_soliton`) — the taller soliton overtakes the shorter one and both exit intact while `Mass` and `L2 Norm` stay conserved; `Peaks` returns to 2.

## 7. Why does energy in the FPU chain return instead of thermalizing?

Fermi expected nonlinear springs to spread energy evenly across all normal modes. With weak nonlinearity, the lattice stays near-integrable: energy leaks into nearby modes and then coherently refocuses back into the initial mode.

- **See it:** `fpu_chain` → *Fermi Recurrence* (`recurrence`) or *Alpha FPU* (`alpha_chain`) — `Recurrence` drops toward zero and climbs back near 1.0 while `Energy Drift` stays near 0%.

## 8. Why does the Ising model have a sharp phase transition?

Ordering lowers energy (neighboring spins align), while thermal fluctuations favor disorder (many more random configurations). At \(T_c = 2J / \ln(1 + \sqrt{2}) \approx 2.269\) for \(J=1, H=0\), these effects balance and fluctuations span all length scales.

- **See it:** `ising` → *Ferromagnetic* (`ferromagnetic`), *Critical (Tc=2.269)* (`critical`), and *Paramagnetic* (`paramagnetic`) — track `|Magnetization|` collapse from ~1 to ~0 while `Domain walls` proliferate.

## 9. Why do convection cells form in a fluid heated from below?

Below a critical Rayleigh number, heat crosses only by conduction. Once buoyancy overcomes viscous drag and thermal diffusion, any tiny perturbation grows into circulating rolls that transport heat much faster.

- **See it:** `rayleigh_benard` → *Conduction* (`conduction`) vs *Convection Rolls* (`rolls`) — `Nusselt Number` stays near 1 with `Kinetic Energy` ≈ 0 in conduction, then jumps above 1 as rolls spin up.

## 10. Why do heavier fluid over lighter fluid erupt into rising bubbles and falling spikes?

A heavy-over-light interface is unstable: any small ripple shifts weight sideways, creating a buoyancy torque that amplifies the perturbation into rising light bubbles and plunging heavy spikes.

- **See it:** `rayleigh_taylor` → *Single-Mode Mushroom* (`single_mode`) — raise `atwood` to speed up `Mixing Fraction` growth and switch `view_mode` to `vorticity` to see counter-rotating roll-up at the mushroom cap.

## 11. Why does slime mold find the shortest path without a brain?

Physarum uses a physical feedback rule (Tero–Nakagaki): veins carrying more flow thicken while idle veins shrink. As it explores a maze, short low-resistance routes carry more flux and reinforce themselves until only efficient paths survive.

- **See it:** `slime_mold` → *Maze Shortest Path* (`maze`) or *Foraging Network* (`foraging_network`) — watch `Active Veins` prune away, `Path Length` approach the shortest route, and `Mean Flow` rise.

## 12. Why does smooth flow past a cylinder suddenly shed alternating vortices?

As flow speed increases relative to viscosity, the Reynolds number rises. Above a threshold the wake loses stability and rolls up into a staggered von Kármán vortex street.

- **See it:** `fluid` → *Karman Vortex Street* (`karman`) — raise `omega` (lowering `Viscosity ν`) to push `Reynolds Re` higher and sharpen shedding; lower `omega` toward 0.6 to damp it into steady flow.

## 13. Why does uniform chemistry grow spots, mazes, and corals?

Gray-Scott reaction-diffusion couples a diffusing substrate with an autocatalytic species. Shifting the feed rate `F` and kill rate `k` changes how fronts stabilize, selecting spots, labyrinthine stripes, or branching coral tips.

- **See it:** `reaction` → *Spots* (`spots`), *Maze* (`maze`), and *Coral* (`coral`) — nudge `Feed F` or `Kill k` live and watch `Coverage` and `B mass` reorganize.

## 14. Why does a spinning box periodically flip over around its middle axis?

Rotation about the intermediate inertia axis is unstable in torque-free Euler equations: any tiny wobble grows and transfers spin between axes, flipping the body while rotational energy and angular momentum stay strictly conserved.

- **See it:** `rigid_body` → *Dzhanibekov Flip* (`dzhanibekov`) — watch the spin axis flip periodically while `Rotational energy` and `Angular momentum L` stay flat.

## 15. Why do charges drift sideways in crossed electric and magnetic fields?

The magnetic Lorentz force bends motion into cyclotron arcs while the electric force accelerates along \(\mathbf{E}\); the two combine so every particle drifts at \(\mathbf{E} \times \mathbf{B} / B^2\), independent of mass or charge sign.

- **See it:** `plasma` → *ExB Drift* (`exb`) — compare `Cyclotron r_c` and `Avg Speed`; flip `charge` to `-1.0` to reverse gyration while the sideways drift stays the same.

## 16. Why do flocks move in unison without a leader—and why do they split?

Each individual only matches the velocity and spacing of nearby neighbors. Local alignment amplifies coherent heading globally (`Order φ → 1`), while low cohesion or short `vision_radius` isolates groups into opposing streams.

- **See it:** `boids` → *Murmuration* (`murmuration`) and *Split Flock* (`split`) — set `alignment = 0` to watch `Order φ` collapse; vary `vision_radius` to see coherence break and re-lock.

## 17. Why does a sandpile produce avalanches of every size?

Slow grain addition drives the pile into self-organized criticality: every site sits near the toppling threshold, so one grain can trigger a tiny slide or a system-spanning cascade with power-law size statistics.

- **See it:** `sandpile` → *Random Rain* (`random_rain`) — compare `Last Avalanche` against `Mean Avalanche`: most grains topple a few cells, with occasional rare spikes spanning the grid.

## 18. Why do orbital resonances carve gaps in an asteroid belt?

When an asteroid's orbital period is a simple integer ratio (2:1, 3:1, 3:2) of a planet's period, repeated conjunctions deliver kicks at the same orbital phase. Those resonant tugs add up and clear narrow gaps.

- **See it:** `orbital_resonance` → *Kirkwood Gaps* (`kirkwood`) — raise `planet_mass` to widen cleared gaps in `Mean Radius`; compare with *Trojan Clouds* (`trojan`) where asteroids stay trapped near L4/L5.

---

*Tip: in any entry above, change one parameter at a time and watch the primary metric in the right rail to isolate cause and effect.*
