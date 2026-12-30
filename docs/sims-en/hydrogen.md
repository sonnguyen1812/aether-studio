# Hydrogen Atom Orbitals

## 1. What You See on Screen

A static 2D cross-section of a hydrogenic wavefunction `ψ_nlm` rendered on the copper colormap, where brightness scales with `|ψ|²` (probability density) normalized to the visible peak. With `phase_mix > 0`, positive lobes are tinted warm orange-red, negative lobes cool blue, and sign-changing nodal surfaces are traced as bright parchment contours. Drag to pan, scroll to zoom, and right-click to cycle the cross-section plane (`xz → xy → yz`). Time does not advance (`step()` is static).

## 2. Physical and Mathematical Mechanism

The simulation evaluates exact hydrogenic eigenfunctions in atomic units (`a₀ = 1`):

```
ψ_nlm(r, θ, φ) = R_nl(r) · Y_lm(θ, φ)
E_n = −13.6 / n² eV
```

- **Radial part:** `R_nl(r) = N · e^(−ρ/2) · ρ^l · L_{n−l−1}^{2l+1}(ρ)` with `ρ = 2r/n`, computed via the three-term recurrence for generalized Laguerre polynomials.
- **Angular part:** **real** spherical harmonics `Y_lm ∝ P_l^m(cos θ) · cos(mφ)` for `m ≥ 0` (not complex `e^{imφ}`), built from the associated Legendre recurrence with Condon–Shortley phase.
- **Cross-section planes:** `xz` evaluates `(x, 0, z)`, `xy` evaluates `(x, y, 0)`, `yz` evaluates `(0, x, y)`.
- **Hybrid superposition:** When enabled, adds `w·ψ_{n₂l₂m₂}` with `w = ±0.8` chosen by `seed` parity. The partner orbital is `(2,1,0)` if `n = 1`, `(n, l+1, 0)` if `l+1 < n`, `(n, l−1, 0)` if `l > 0`, else `(n, 1, 0)`. For `2p` (`n=2, l=1`), this mixes `2p_z` with `2s`.
- **Rendering:** `ψ` is sampled on a `gw × gh` grid (`gh = resolution`, `gw = resolution × aspect`) and bilinearly upsampled. Color intensity is `t = (|ψ|/max|ψ|)²`; phase tint adds `0.55·phase_mix·√t` toward red/blue, and sign-change edges add `0.75·phase_mix` parchment white.

## 3. Controls and Presets

| Key | Label | Range (step) | Default | Effect |
|---|---|---|---|---|
| `n` | Principal n | 1–4 (1) | 2 | Principal quantum number; clamps `l ≤ n−1`, `m ≤ l` |
| `l` | Angular l | 0–3 (1) | 1 | Orbital angular momentum (`0..n−1`) |
| `m` | Magnetic m | 0–3 (1) | 0 | Real-harmonic azimuthal index (`0..l`) |
| `slice` | Cross-Section | `xz` / `xy` / `yz` | `xz` | Coordinate plane sampled |
| `superposition` | Hybrid Superposition | On / Off | Off | Adds `±0.8 ×` partner orbital |
| `phase_mix` | Phase Hue / Contour | 0.0–1.0 (0.05) | 0.35 | Strength of sign-color tint and nodal lines |
| `zoom` | Scale / Zoom (a₀) | 4–80 (1) | 18.0 | Half-width of visible region in Bohr radii |
| `resolution` | Resolution | 64–512 (32) | 192 | Vertical grid samples (horizontal scales with aspect) |
| `seed` | Seed | 0–9999 (1) | 1337 | Even/odd parity selects `+0.8` or `−0.8` mixing weight |

**Presets:**
- `1s` (**1s Ground State**): `n=1, l=0, m=0, zoom=12`; spherical peak at origin.
- `2s` (**2s**): `n=2, l=0, m=0, zoom=24`; one spherical radial node.
- `2p` (**2p**): `n=2, l=1, m=0, zoom=24`; two-lobed `p_z` dumbbell.
- `3d` (**3d**): `n=3, l=2, m=0, zoom=40`; quadrupolar lobes with radial node.
- `4f` (**4f**): `n=4, l=3, m=0, zoom=60`; multi-lobed `f` orbital.
- `hybrid` (**Hybrid Superposition**): `n=2, l=1, m=0, zoom=24, superposition=true`; mixes `2p_z` and `2s`.

## 4. Metrics and How to Read Them

- **n, l, m**: Active quantum numbers (`l ∈ [0, n−1]`, `m ∈ [0, l]`).
- **Energy Eₙ** (primary): `−13.6 / n² eV`; depends only on `n` (e.g. `−13.6`, `−3.4`, `−1.5111`, `−0.85 eV`).
- **Mean Radius ⟨r⟩**: Exact hydrogenic expectation `0.5·(3n² − l(l+1)) a₀`; grows with `n` and shrinks with higher `l`.
- **Max Density |ψ|²**: Grid peak of `|ψ|²` within the current zoomed viewport; depends on scale and superposition.
- **Nodes**: Total nodal surfaces `n − 1` (equal to radial nodes `n−l−1` plus angular nodes `l`).

## 5. Guided Experiments

1. **Radial nodes in 2s vs. 3s:** Run `2s`, then set `n = 3` with `l = 0, m = 0, zoom = 40`. Turn `phase_mix = 0.8` and count the bright circular nodal rings; confirm they equal `n − l − 1`.
2. **Angular lobes vs. m:** Start from `3d` (`l = 2, m = 0`) and switch `slice` to `xy` with `m = 1` and `m = 2` (lowering `n` if needed). Compare how the real `cos(mφ)` harmonic splits the cross-section into angular wedges.
3. **Hybrid superposition asymmetry:** Select `hybrid` (`2p + 2s`), then toggle `seed` between even (`1336`) and odd (`1337`). Observe how the relative sign flips the interference between lobes; ask why a mixed-parity state is not a stationary eigenstate.

## 6. Model Limitations

- Static visualization only: no time-dependent Schrödinger evolution, dipole transitions, or spontaneous emission.
- Non-negative `m` only with real `cos(mφ)` harmonics; complex orbitals (`e^{imφ}`), `m < 0`, and spin are omitted.
- `n` is capped at 4; `Nodes` reports total `n − 1` rather than radial and angular nodes separately.
- The hybrid superposition is a fixed `±0.8` amplitude blend with no tunable weight or relative phase control.
