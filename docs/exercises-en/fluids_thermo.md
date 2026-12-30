# Fluids & Thermodynamics — Exercises

Worked exercises for the Aether fluid and thermodynamics simulations. Each item gives the simulation, the preset and controls to set, the metric to read, and the physical mechanism behind the expected result.

## Tier 1 — Conceptual

### 1. LBM relaxation ω and viscosity
**Question.** In **Lattice Boltzmann Fluid**, why does increasing "Relaxation ω" from 0.6 toward 1.9 change how fast vortices decay, and what happens as ω approaches 2?
**Steps.** Open Lattice Boltzmann Fluid, choose any preset (e.g. Karman Vortex Street), read the **Viscosity ν** and **Reynolds Re** metrics while sweeping ω.
**Answer.** The BGK collision rate is ω; the kinematic viscosity is ν = (1/ω − 1/2)/3. Larger ω → smaller ν → higher Re = 0.1·ny/ν → less damping and sharper eddies. As ω → 2, ν → 0 and the lattice scheme becomes numerically unstable (Re diverges).

### 2. Conduction versus convection threshold
**Question.** What separates pure thermal conduction from Rayleigh–Bénard convection, and what does the Nusselt number measure?
**Steps.** In **Rayleigh–Bénard Convection**, compare presets *Conduction* (Ra = 1000, buoyancy 0.5) and *Onset of Convection* (Ra = 1800). Read **Nusselt Number** and **Max Speed**.
**Answer.** Below the critical Rayleigh number (≈1708 for rigid plates, ≈657 for free-slip plates used here) buoyancy cannot overcome viscous and thermal diffusion: heat crosses by conduction alone, Nusselt ≈ 1, speed ≈ 0. Above onset, rising hot plumes carry heat, Nusselt > 1 and the fluid moves.

### 3. Potential flow lift: Kutta condition and circulation
**Question.** In ideal potential flow around an airfoil, where does lift come from, and why is a circulation term needed?
**Steps.** Open **Joukowski Airfoil Flow**, preset *Symmetric Airfoil* (α = 6°, camber 0). Read **Lift Coefficient Cl**, **Min Cp**, **Stagnation Angle**.
**Answer.** Without circulation, potential flow predicts zero lift (d'Alembert paradox) and a rear stagnation point not at the trailing edge. Imposing the Kutta condition fixes Γ = 4πRU sin(α + β) (scaled by Circulation Boost), shifting the rear stagnation point to the trailing edge and producing low pressure on the suction (upper) side → positive Cl.

### 4. Shock-tube wave pattern
**Question.** When a high-pressure driver meets a low-pressure driven gas in a 1D shock tube, what three wave structures emerge and in what order?
**Steps.** Open **1D Euler Shock Tube**, preset *Sod Shock Tube* (left ρ = 1, p = 1; right ρ = 0.125, p = 0.1; γ = 1.4). Watch the kymograph and the bottom density trace.
**Answer.** From left to right: a rarefaction fan (smooth expansion into the driver), a contact discontinuity (density jumps, pressure and velocity continuous), and a right-moving shock (sharp jump in ρ, p, u). The shock is fastest, the rarefaction head travels left at −c_L.

### 5. Heat engine efficiency bound
**Question.** Why can no heat engine between reservoirs at T_hot and T_cold beat 1 − T_cold/T_hot?
**Steps.** Open **Heat Engine**, preset *Carnot* (T_hot = 600 K, T_cold = 300 K, r = 6). Run a few cycles and read **Efficiency**.
**Answer.** For a reversible Carnot cycle η = 1 − T_c/T_h = 1 − 300/600 = 50%. Any real cycle (Otto, Diesel, Stirling, Rankine) has irreversibilities or exchanges heat over a finite temperature difference, so η < 50% for the same reservoirs; the second law forbids exceeding it.

## Tier 2 — Applied on Aether

### 6. Karman street and Reynolds number
**Question.** Show that the Karman Vortex Street preset produces periodic vortex shedding, and estimate how Re depends on ω.
**Steps.** Lattice Boltzmann Fluid → preset *Karman Vortex Street* (ω = 1.72, circular obstacle, inflow u = 0.10). View *Vorticity (Curl)*. Read **Viscosity ν** and **Reynolds Re**, then set ω = 1.2 and compare.
**Answer.** At ω = 1.72, ν = (1/1.72 − 0.5)/3 ≈ 0.0271 and Re ≈ 0.1·ny/ν ≈ 370 (for ny = 100), well above the shedding threshold (~50), so alternating vortices roll off the cylinder. Lowering ω to 1.2 raises ν ≈ 0.111 and drops Re to ≈ 90, weakening and slowing the shedding.

### 7. Dam break in LBM
**Question.** Why does a tall dye column collapse rightward and spread along the floor?
**Steps.** Lattice Boltzmann Fluid → preset *Dam Break* (ω = 1.70, buoyancy = −0.012, dye column on the left). View *Dye*; read **Total Dye** and **Mean Speed**.
**Answer.** The negative buoyancy applies a downward body force on dye-rich cells, mimicking gravity. The column's pressure imbalance drives a gravity current: the front runs out along the floor and a returning wave forms after hitting the right wall. Total dye stays roughly constant (advected, not created).

### 8. SPH stiffness and particle count
**Question.** How do "Stiffness" and "Smoothing h" affect the splash in SPH?
**Steps.** **SPH Fluid Particles** → preset *Droplet Impact* (count 500, h = 16, stiffness 450, viscosity 8, gravity 300). Read particle behavior after impact; then raise stiffness to 900 and compare.
**Answer.** Pressure is P = k·250·(ρ − ρ₀)₊, so higher stiffness resists compression more strongly and produces a sharper, bouncier rebound and thinner crown splash. Smoothing radius h controls kernel support (W_poly6 ∝ (h² − r²)³): larger h smooths density and softens the splash; too small h gives noisy, clustered particles.

### 9. Kelvin–Helmholtz growth with perturbation
**Question.** What controls the growth rate of Kelvin–Helmholtz billows in the vortex-sheet model?
**Steps.** **Kelvin–Helmholtz Instability** → compare *Low Noise* (shear 1.0, perturbation 0.02) and *Strong Shear* (shear 2.0, perturbation 0.12). Read **Enstrophy**, **Circulation**, **Max Vorticity**.
**Answer.** The sheet of alternating ±Γ vortices is linearly unstable: growth rate scales with shear strength and initial perturbation amplitude. *Strong Shear* rolls up faster into large paired billows and merges vortices, while **Circulation** (Σ|Γ|) is conserved and **Enstrophy** grows as vortices concentrate into tighter cores (higher Max Vorticity).

### 10. Rayleigh–Taylor Atwood number
**Question.** How does the Atwood number change bubble-spike growth?
**Steps.** **Rayleigh–Taylor Instability** → preset *Single-Mode Mushroom* (A = 0.6, g = 1.0, ν = 0.02). View *Density*; read **Mixing Fraction**. Then lower Atwood to 0.2 and compare.
**Answer.** The baroclinic source term is −gA ∂ρ/∂x, so growth rate scales with √(A g) (linear theory). Higher A gives faster rising light bubbles and falling dense spikes, a mushroom cap, and a larger **Mixing Fraction** (fraction of cells with 0.2 < ρ < 0.8). Lower A slows onset and reduces mixing.

### 11. Shock speed in strong-shock versus Sod
**Question.** Verify that a stronger pressure jump drives a faster shock.
**Steps.** **1D Euler Shock Tube** → run *Sod* (left p = 1, right p = 0.1) and *Strong Shock* (left p = 100, right p = 0.01, left ρ = 4) side by side for the same time. Read **Shock Speed** and **Max Density**.
**Answer.** The Rankine–Hugoniot jump conditions give shock Mach number increasing with pressure ratio p_L/p_R. *Strong Shock* has p_L/p_R = 10⁴ versus 10 for Sod, so its **Shock Speed** is several times larger (well above 1.5× in the test) and its **Max Density** is higher.

### 12. Darcy flow through layered media
**Question.** Why does dye move fastest in the high-permeability bands, and how does global permeability affect flow rate?
**Steps.** **Darcy Flow in Porous Media** → preset *Layered* (alternating K = 0.25, 1.2, 0.5, 2.2 bands; permeability 1.0, viscosity 1.0, flow rate 1.0). View *Dye + Velocity*; read **Flow Rate** and **Pressure Drop**. Double permeability to 2.0.
**Answer.** Darcy's law v = −(K/μ)∇p: for the same pressure gradient, flux is proportional to local K, so streamlines and dye concentrate in the K = 2.2 band. Scaling global permeability by 2 doubles K everywhere and doubles total **Flow Rate** at fixed boundary pressure, while the pressure field shape is unchanged (only gradient magnitude changes with the fixed Δp boundary).

## Tier 3 — Advanced / Extension

### 13. Carnot cycle from the PV diagram (Heat Engine)
**Question.** Compute the theoretical efficiency of the *Carnot* preset and compare with the simulated metric.
**Steps.** **Heat Engine** → preset *Carnot* (600 K / 300 K, r = 6, γ = 1.4). Let it run ≥ 1 cycle; read **Efficiency**, **Work Output**, **Heat In**, **Heat Out**.
**Answer.** η = 1 − 300/600 = 0.50. The code computes Q_in = T_h ln(r), W = Q_in(1 − T_c/T_h), Q_out = Q_in − W; the accumulated ratio Work/Heat In approaches 50%. Check the energy balance W ≈ Q_in − Q_out from the readouts.

### 14. Otto vs Diesel efficiency
**Question.** With T_cold = 300 K and T_hot = 900 K, r = 8, why is Otto efficiency below Carnot, and how does raising r affect it?
**Steps.** **Heat Engine** → preset *Otto* (900 K / 300 K, r = 8). Read **Efficiency**. Raise Compression to 10 and compare; also try *Diesel* (1000 K / 300 K, r = 10).
**Answer.** For Otto, η = 1 − r^(1−γ) = 1 − 8^(−0.4) ≈ 56.5% (vs Carnot 1 − 300/900 = 66.7%), because heat addition/removal is not isothermal. Increasing r raises η toward the Carnot limit. The Diesel preset uses constant-pressure heat addition with cutoff v_c = min(T_h/T_2, r), giving a different efficiency at r = 10.

### 15. Composite-wall flux continuity
**Question.** In steady state across a three-layer wall, what stays constant and where is the steepest temperature gradient?
**Steps.** **Heat Flow** → preset *Composite Wall* (K = 0.25 | 2.5 | 0.7; left 22 °C, right sink_temp 0 °C). View *Temperature* and *Heat Flux*; read **Gradient Energy** and **Mean Temp**.
**Answer.** In steady 1-D conduction q = −k dT/dx is continuous, so |dT/dx| = q/k is largest in the lowest-k layer (0.25) and smallest in the k = 2.5 layer. The *Heat Flux* view shows k|∇T| ≈ constant across interfaces; **Gradient Energy** drops as the profile relaxes to the linear piecewise-steady state.

### 16. Coupling buoyancy and viscosity in Rayleigh–Bénard
**Question.** In the solver, Ra_eff = rayleigh × buoyancy. How does raising buoyancy from 1.0 to 3.0 compare with tripling the Rayleigh Number?
**Steps.** **Rayleigh–Bénard Convection** → preset *Rolls* (Ra = 8000, buoyancy 1.0, Pr = 1.0, ν = 0.1, κ = 0.1). Note **Nusselt Number** and **Kinetic Energy**. Set buoyancy = 3.0, then instead reset and set Ra = 24000 with buoyancy = 1.0.
**Answer.** Both raise Ra_eff to 24000 and increase Nusselt and kinetic energy. However the code also sets ν = √(Pr/Ra)·10·viscosity and κ = √(1/(Pr·Ra))·10·diffusion from the *unscaled* `rayleigh`, so tripling `rayleigh` changes ν, κ and Ra_eff together, whereas tripling `buoyancy` only changes the effective Ra driving term — expect slightly different roll structure and amplitude.

### 17. Joukowski camber and circulation boost
**Question.** Separate the effects of camber and circulation boost on lift at fixed α.
**Steps.** **Joukowski Airfoil Flow** → preset *Symmetric Airfoil* (α = 6°, camber 0, boost 1.0) vs *Cambered Wing* (α = 4°, camber 0.08) vs *High Circulation* (α = 8°, boost 1.8). Read **Lift Coefficient Cl** and **Min Cp**.
**Answer.** Camber shifts the zero-lift angle (β = atan(camber)), so a cambered wing generates lift even at low α and has a lower Min Cp (stronger suction peak). Circulation Boost multiplies Γ linearly (k = boost·2rU sin(α+β)), so Cl scales linearly with boost; *High Circulation* also raises the suction peak. Cl = 4πk/(U·chord).

### 18. Porous-flow channeling and obstacle bypass
**Question.** How does an impermeable obstacle field redirect flow and change the pressure drop?
**Steps.** **Darcy Flow in Porous Media** → preset *Obstacle* (four circular K = 0.01 inclusions in a K = 1 background). View *Pressure* then *Speed*; read **Flow Rate**, **Pressure Drop**, **Mean Speed**. Paint a vertical barrier with right-drag across the domain.
**Answer.** The solver enforces fixed pressures at left (flow_rate) and right (0); obstacles force streamlines around them and reduce the effective cross-section, raising the pressure gradient and lowering total **Flow Rate**. A full-width low-K barrier nearly chokes flow; **Pressure Drop** jumps and **Mean Speed** falls, illustrating series resistance of low-permeability layers.
