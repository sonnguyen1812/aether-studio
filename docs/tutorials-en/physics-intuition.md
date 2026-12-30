# Physics Intuition in Aether — 22 "Aha" Moments

Aether turns textbook equations into live toys. Each entry below pairs an everyday observation with one real simulation, a preset, and a metric to watch. Load the preset, change one control, and let the number confirm what your eyes already see.

---

## Chaos & Determinism

### 1. Why weather forecasts go stale after about a week
Tiny uncertainties do not stay tiny: they grow exponentially until two nearly identical histories look nothing alike.
- **Sim / preset**: `pendulum` → **Coupled Pair / Sensitivity** (`sensitivity`) — ghosts start only `1e-4` apart; watch `Max Divergence` separate and `Lyapunov λ` turn positive.

### 2. Order and unpredictability can coexist
A chaotic system can be fully deterministic, contract phase-space volume, and still never repeat itself — the trajectory is stretched and folded in 3D.
- **Sim / preset**: `lorenz` → **Lorenz Butterfly** (`lorenz_classic`) — `Lyapunov λ` stays positive while `Divergence` stays negative.

### 3. One dial turns a steady rhythm into chaos
Many simple systems reach chaos by doubling their period again and again — a period-doubling cascade.
- **Sim / preset**: `rossler_attractor` → **Period Doubling** (`period_doubling`, `c = 4.0`) vs **Classic Rössler** (`classic`, `c = 5.7`) — sweep `c` and watch `z` go from evenly spaced spikes to irregular bursts.

### 4. Three bodies can share one orbit forever
The three-body problem is famously chaotic, yet it hides exact periodic solutions where each mass follows the same figure-eight path.
- **Sim / preset**: `nbody` → **Figure-8 Three-Body** (`figure_eight`) — `Energy Drift` stays tiny; raise `dt` to `0.02` or drop `softening` to `0.01` and the dance unwinds.

## Waves & Quantum

### 5. Two wavefronts make bright and dark stripes
Interference is pure phase arithmetic: crests add, crest meets trough and cancels — no particles collide.
- **Sim / preset**: `wave` → **Double Slit** (`double_slit`) — sweep `frequency` with the mouse wheel; `Wavelength` (`c / f`) shrinks and the fringes tighten.

### 6. A room echoes because walls are mirrors for sound
With little absorption, wave energy is not lost; it reflects, overlaps itself, and builds standing patterns.
- **Sim / preset**: `wave` → **Standing Modes** (`standing_modes`) — reflective walls with low `damping` keep `Wave Energy` oscillating high instead of decaying.

### 7. Glass focuses light because it slows it down
A dielectric has higher permittivity, so waves move slower (`v = c / √ε`) and bend at the boundary like a lens.
- **Sim / preset**: `maxwell_2d` → **Dielectric Lens** (`lens`) — right-drag a convex lens with `epsilon_obs = 6`, then watch `Field Energy` concentrate behind it.

### 8. A particle can pass through a wall it cannot climb
Quantum tunneling has no classical analogue: a wave packet hitting a barrier taller than its energy still leaks through with nonzero probability.
- **Sim / preset**: `quantum` → **Barrier Tunneling** (`barrier`) — raise `Barrier Height V₀` and compare it with `Energy ⟨H⟩`; transmission shrinks but never hits zero.

### 9. A quantum walk spreads faster than a random walk
A drunkard diffuses like `√t`; a coherent quantum walk interferes with itself and spreads ballistically, like `t`.
- **Sim / preset**: `quantum_walk` → **Hadamard Ballistic** (`hadamard_ballistic`) vs **Dephased / Classical-like** (`decoherent`) — `Spread (σ)` grows linearly, then slows to diffusive once `decoherence` turns on.

### 10. Why a free quantum packet refuses to stay a point
A narrow wave packet contains many wavelengths, so it inevitably disperses: width grows even with zero force.
- **Sim / preset**: `quantum` → **Free Packet** (`free_packet`) — `Centroid` drifts steadily while `Width σ` grows; reducing `packet_width` or `mass` makes spreading faster.

## Flow & Instability

### 11. A flagpole whistles when the wind gets fast enough
Below a threshold, flow hugs the cylinder; past a critical Reynolds number the wake becomes unstable and sheds alternating vortices.
- **Sim / preset**: `fluid` → **Karman Vortex Street** (`karman`) — lower `omega` to raise `Viscosity ν` and drop `Reynolds Re`; vortex shedding stops.

### 12. Hot air rises in rolls, not as a calm sheet
A fluid heated from below stays motionless by conduction until buoyancy beats viscosity and diffusion; then convection cells appear.
- **Sim / preset**: `rayleigh_benard` → **Conduction** (`conduction`, Ra = 1000) vs **Convection Rolls** (`rolls`, Ra = 8000) — `Nusselt Number` jumps above 1 as `Kinetic Energy` rises; onset sits near `Ra_c ≈ 1708`.

### 13. Heavy liquid on top of light liquid grows mushrooms
Any small ripple on an inverted density interface is amplified by buoyancy — the Rayleigh–Taylor instability.
- **Sim / preset**: `rayleigh_taylor` → **Single-Mode Mushroom** (`single_mode`) — raise `Atwood Number` from `0.1` to `0.95` and watch `Mixing Fraction` climb faster; switch `view_mode` to `vorticity` to see the rolls.

### 14. Charged particles drift sideways regardless of charge or speed
In crossed electric and magnetic fields, gyration and `E` push combine into a uniform drift `E/B` that does not depend on `q/m` or `v`.
- **Sim / preset**: `plasma` → **ExB Drift** (`exb`) — turn `E` to 0 to see circles of `Cyclotron r_c`; turn it back on and watch the whole ensemble drift sideways.

## Patterns, Solitons & Statistical Physics

### 15. A solitary wave can pass through another and survive
In a balance of nonlinearity and dispersion, KdV solitons collide elastically: they overlap, exchange identities, and emerge with the same shapes and speeds.
- **Sim / preset**: `soliton` → **Two-Soliton Collision** (`two_soliton`) — the taller soliton overtakes the smaller; `Mass` and `L2 Norm` stay conserved at `damping = 0`.

### 16. Tiny chemistry changes turn spots into stripes
Two reacting, diffusing chemicals can self-organize into spots, labyrinths, or coral branches from almost identical rules.
- **Sim / preset**: `reaction` → **Spots** (`spots`) vs **Maze** (`maze`) — nudge `Kill k` between `0.062` and `0.057` at `Feed F ≈ 0.03` and watch `B mass` reorganize.

### 17. Why heat melts order: there are simply more ways to be messy
At low temperature spins line up; as temperature rises, entropy wins and domains dissolve — but not smoothly at the critical point.
- **Sim / preset**: `ising` → **Ferromagnetic** (`ferromagnetic`, `T = 1.2`) → **Critical (Tc=2.269)** (`critical`) → **Paramagnetic** (`paramagnetic`, `T = 4.5`) — `|Magnetization|` collapses toward 0 while `Domain walls` proliferate.

### 18. Energy in a lattice can disappear and come back
Fermi expected a nonlinear chain to thermalize, but with weak nonlinearity the energy spreads into many modes and then re-focuses into the initial one — FPU recurrence.
- **Sim / preset**: `fpu_chain` → **Fermi Recurrence** (`recurrence`) — `Recurrence` dips toward 0, then climbs back near `1.0`; compare **Alpha FPU** (`alpha_chain`) and **Beta FPU** (`beta_chain`).

## Emergence, Life & Computation

### 19. A sandpile shows avalanches of every size
Add grains one at a time to a self-organized critical pile: most grains trigger tiny slides, while a rare single grain can move the whole slope.
- **Sim / preset**: `sandpile` → **Random Rain** (`random_rain`) — watch `Last Avalanche` spike unpredictably and `Mean Avalanche` settle into a power-law-like balance.

### 20. A brainless slime mold solves mazes
Physarum reinforces tubes that carry more flow and prunes tubes that carry little (`dD/dt = |Q|^γ − μD`), so dead ends vanish and the shortest route survives.
- **Sim / preset**: `slime_mold` → **Maze Shortest Path** (`maze`) — `Active Veins` shrink to a few main tubes; raise `flow_gamma` for sharper selection. Compare **Habituation & Memory** (`habituation`) for memory without neurons.

### 21. Fireflies, pacemaker cells, and audiences clap in unison
Coupled oscillators synchronize when coupling is strong enough relative to their frequency spread — and neural populations do the same with excitation and inhibition.
- **Sim / preset**: `kuramoto` → **Synchronized** (`sync`) vs **Desynchronized** (`desync`) — `Order Parameter r` approaches 1 only above the coupling threshold. In `izhikevich_network` → **Synchronized Burst** (`synchronized_burst`) vs **Asynchronous** (`asynchronous`), `Sync Index` separates the two regimes.

### 22. Resonant kicks carve empty lanes in the asteroid belt
An asteroid whose orbital period is a simple ratio (2:1, 3:1, 3:2) to a planet gets kicked at the same orbital phase again and again, until it leaves that lane — a Kirkwood gap.
- **Sim / preset**: `orbital_resonance` → **Kirkwood Gaps** (`kirkwood`) vs **Trojan Clouds** (`trojan`) — increase `planet_mass` and watch gaps widen and `Resonant Fraction` shift; compare `Mean Radius`.
