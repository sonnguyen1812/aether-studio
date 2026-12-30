# Elastic Beam Buckling

**Category:** Mechanics · **ID:** `elastic_beam` · **Default colormap:** `copper`

## 1. What You See on Screen

A chain of nodes connected by a continuous beam line is drawn against a dark slate background. A faint gray-blue line marks the beam's initial (undeformed) shape, while the live beam is colored by local curvature: cool cyan-blue in straight regions and warm orange-yellow where bending is strong. Fixed endpoints appear as larger cyan circles; free nodes are smaller orange dots, and when the right end is anchored a red arrow points outward from it. Left-dragging grabs the nearest node and pulls the beam directly. Under gravity the beam sags; under compression it snaps into buckled modes; a driven base makes it whip periodically.

## 2. Physical and Mathematical Mechanism

The beam is modeled as a large-deflection discrete elastic rod (elastica) of `n` nodes `p₀ … p_{n−1}` with inextensible segments of rest length `L₀`:

```
ρ A ü = ∂/∂x(EI ∂²u/∂x²) + ρ A g,    |p_{i+1} − p_i| = L₀
```

- **Bending force:** using the discrete second difference `d_i = p_{i−1} − 2p_i + p_{i+1}`, bending stiffness is `k_b = 45 · stiffness`. The force derived from `E_b = ½ k_b Σ|d_i|²` adds `+2k_b d_i` to node `i` and `−k_b d_i` to neighbors `i−1, i+1`.
- **Gravity:** a constant downward acceleration `gravity` is added to every node's `y` acceleration.
- **Integration:** 4 substeps per frame (`h = min(dt, 0.05)·time_scale / 4`) use damped velocity-Verlet: `v = (p − p_prev)·clamp(1 − 0.5·damping, 0.5, 1)`, then `p ← p + v + a·h²`, clamped to a margin around the canvas. Fixed ends and any dragged node are held still.
- **Inextensibility:** after each position update, four Gauss–Seidel projection passes push each segment back to length `L₀`, splitting the correction equally between free endpoints or applying it entirely to the free side when one end is fixed or dragged.
- **Base drive:** when `drive_amp > 0`, node `0` is forced vertically to `y = base_y + drive_amp·sin(2π·drive_freq·t)` each substep, injecting energy into the beam.
- **Compression:** in `buckling_column`, the right anchor is placed at `span = 0.56w·(1 − compression)` while `L₀ = 0.56w/(n−1)` keeps total arc length fixed, forcing lateral buckling above the Euler load.

## 3. Controls and Presets

| Key | Label | Range / Step | Default | Effect |
|---|---|---|---|---|
| `stiffness` | Bending Stiffness | 0.1–12.0 / 0.1 | 2.5 | Bending rigidity (`k_b = 45·stiffness`) |
| `compression` | Compression | 0–0.6 / 0.01 | 0.0 | Fractional shortening of the buckling-column span |
| `damping` | Damping | 0–0.4 / 0.01 | 0.04 | Velocity damping factor `1 − 0.5·damping` per substep |
| `gravity` | Gravity | 0–1500 / 25 | 500 | Downward acceleration applied to every node |
| `drive_amp` | Drive Amp | 0–60 / 1 | 0.0 | Vertical sinusoidal amplitude of the base node |
| `drive_freq` | Drive Freq | 0.2–4.0 / 0.05 | 1.0 | Frequency of the base drive |
| `node_count` | Nodes | 12–64 / 1 | 36 | Number of discrete nodes; rebuilds beam |
| `time_scale` | Time Scale | 0.1–2.5 / 0.1 | 1.0 | Multiplier on simulated elapsed time |
| `seed` | Seed | 1–9999 / 1 | 1337 | Sets initial buckling perturbation amplitude; rebuilds |
| `reset` | Reset Beam | Button | — | Rebuilds beam in its initial configuration |

**Presets:**
- `cantilever_sag` — **Cantilever Sag:** `stiffness 2.5, damping 0.04, gravity 500`, left end fixed, right end free; horizontal beam sags under its own weight.
- `buckling_column` — **Buckling Column:** `stiffness 2.0, compression 0.35, damping 0.02, gravity 0.0`, both ends fixed; pre-bent by a small `sin(πt)` perturbation and compressed laterally.
- `bridge_span` — **Bridge Span:** `stiffness 3.0, damping 0.05, gravity 700.0`, both ends fixed high on the canvas; horizontal span sags into a catenary-like curve.
- `driven_oscillator` — **Driven Oscillator:** `stiffness 2.5, damping 0.02, gravity 200.0, drive_amp 18.0, drive_freq 1.2`, left end fixed and oscillated vertically, right end free.
- `snap_arch` — **Snap Arch:** `stiffness 1.6, damping 0.03, gravity 400.0`, both ends fixed low with an upward `sin(πt)` arch; gravity can drive snap-through.

## 4. Metrics and How to Read Them

- **Max Deflection:** largest node displacement from its initial position (px). Rises as the beam sags or buckles; jumps sharply during snap-through.
- **End Shortening:** `max(L₀(n−1) − |p_{n−1} − p₀|, 0)`, how much the endpoint distance has shortened relative to total arc length. A direct readout of geometric compression or sag.
- **Max Curvature:** largest `|d_i| / L₀` along the beam; peaks near clamped ends and at sharp buckles.
- **Energy:** discrete bending energy `½k_bΣ|d_i|²` plus kinetic energy scaled by `3600`; oscillates in undamped modes and settles when damping is active.
- **Mode:** `1 +` number of sign reversals in vertical curvature `d_y` above `0.02·L₀`; a straight or single-curve beam reads `1`, a buckled S-shape reads `≥ 2`.
- **Steps:** frames stepped since reset.

## 5. Guided Experiments

1. **Cantilever vs. bridge stiffness.** Load `cantilever_sag`, let it settle, then vary `stiffness` from `0.5` to `8.0` and `gravity` from `200` to `1200`. *Question: how does `Max Deflection` scale with `gravity / stiffness`, and where does the small-deflection linear regime break down?*
2. **Euler buckling threshold.** Load `buckling_column`, set `damping = 0.05` and `seed = 1`, then sweep `compression` from `0.05` to `0.40` in steps of `0.05` (click `Reset Beam` each time). *Question: at what compression does `Mode` jump above `1` and `End Shortening` become non-zero?*
3. **Snap-through and driven resonance.** Load `snap_arch` and watch the arch invert under gravity (`gravity 400`); then switch to `driven_oscillator` and sweep `drive_freq` from `0.4` to `3.0` with `drive_amp = 25`. *Question: at which drive frequency does the tip amplitude (`Max Deflection`) peak, and what happens to `Mode` when the arch snaps?*

## 6. Model Limitations

This is a 2D discrete rod with point masses, no rotational inertia, no axial elasticity (segments are strictly inextensible via position projection), and no self-contact or collision with the ground. Damping is a simple velocity multiplier rather than physical viscoelasticity. The bending model is linear in curvature (small-strain elastica), and the `snap_arch` preset's rest length is computed from the initial discretized arc rather than an analytic curve.
