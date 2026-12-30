# References — Aether

An annotated bibliography of classic primary sources and textbooks behind the simulations in Aether. For the full list of 89 simulations grouped by category, see [physics-catalog.md](physics-catalog.md). The Vietnamese equivalent of this document is [tai-lieu-tham-khao.md](tai-lieu-tham-khao.md).

Entries list authors, year, title, publication venue, and a short note on relevance to Aether. Only well-known works are cited; no fabricated DOIs.

## 1. Chaos and Nonlinear Dynamics

- **Lorenz, E. N. (1963).** *Deterministic Nonperiodic Flow.* Journal of the Atmospheric Sciences, 20(2), 130–141. Foundation for the Lorenz attractor in `lorenz` and sensitive dependence on initial conditions.
- **Rössler, O. E. (1976).** *An Equation for Continuous Chaos.* Physics Letters A, 57(5), 397–398. Single-scroll attractor used in `rossler_attractor`.
- **Hénon, M. (1976).** *A Two-Dimensional Mapping with a Strange Attractor.* Communications in Mathematical Physics, 50, 69–77. Hénon map used in `chaos_map`.
- **Feigenbaum, M. J. (1978).** *Quantitative Universality for a Class of Nonlinear Transformations.* Journal of Statistical Physics, 19, 25–52. Period-doubling universality for the logistic map.
- **Matsumoto, T. (1984).** *A Chaotic Attractor from Chua's Circuit.* IEEE Transactions on Circuits and Systems, CAS-31(12), 1055–1058. Double-scroll attractor in `chua_circuit`.
- **Strogatz, S. H. (2015).** *Nonlinear Dynamics and Chaos* (2nd ed.). Westview Press. Standard text for maps, bifurcations, and pendulums (`pendulum`, `double_pendulum`, `chaos_map`).

## 2. Mechanics and the FPU Chain

- **Fermi, E., Pasta, J., & Ulam, S. (1955).** *Studies of Nonlinear Problems.* Los Alamos Scientific Laboratory Report LA-1940. Origin of `fpu_chain` and nonlinear recurrence.
- **Zabusky, N. J., & Kruskal, M. D. (1965).** *Interaction of "Solitons" in a Collisionless Plasma and the Recurrence of Initial States.* Physical Review Letters, 15(6), 240–243. Coined "soliton" from the FPU problem; relevant to `soliton`, `sine_gordon`.
- **Goldstein, H., Poole, C. P., & Safko, J. L. (2002).** *Classical Mechanics* (3rd ed.). Addison-Wesley. Background for `rigid_body`, `elastic_beam`, `coupled_pendulums`.
- **Landau, L. D., & Lifshitz, E. M. (1976).** *Mechanics* (Course of Theoretical Physics, Vol. 1). Pergamon Press. Analytical mechanics for constrained multi-body systems.

## 3. Fluid Dynamics

- **Navier, C. L. M. H. (1822).** *Mémoire sur les lois du mouvement des fluides.* Mémoires de l'Académie Royale des Sciences. Original Navier–Stokes formulation.
- **Stokes, G. G. (1845).** *On the Theories of the Internal Friction of Fluids in Motion.* Transactions of the Cambridge Philosophical Society. Viscous stress formulation for fluids.
- **Rayleigh, Lord (1916).** *On Convection Currents in a Horizontal Layer of Fluid.* Philosophical Magazine, 32, 529–546. Basis for `rayleigh_benard` and the Rayleigh number.
- **Taylor, G. I. (1950).** *The Instability of Liquid Surfaces when Accelerated in a Direction Perpendicular to their Planes. I.* Proceedings of the Royal Society A, 201, 192–196. Basis for `rayleigh_taylor`.
- **Helmholtz, H. von (1868).** *Über discontinuirliche Flüssigkeits-Bewegungen.* Monatsberichte der Königlichen Preußischen Akademie der Wissenschaften zu Berlin. Shear instability behind `kelvin_helmholtz`.
- **Sod, G. A. (1978).** *A Survey of Several Finite Difference Methods for Systems of Nonlinear Hyperbolic Conservation Laws.* Journal of Computational Physics, 27(1), 1–31. The Sod shock tube problem in `shock_tube`.
- **Monaghan, J. J. (1992).** *Smoothed Particle Hydrodynamics.* Annual Review of Astronomy and Astrophysics, 30, 543–574. Foundation for `sph`.
- **Müller, M., Charypar, D., & Gross, M. (2003).** *Particle-Based Fluid Simulation for Interactive Applications.* ACM SIGGRAPH/Eurographics Symposium on Computer Animation. Poly6 and Spiky kernels in `sph`.
- **Bhatnagar, P. L., Gross, E. P., & Krook, M. (1954).** *A Model for Collision Processes in Gases.* Physical Review, 94(3), 511–525. BGK collision model for `fluid` (lattice Boltzmann).
- **Qian, Y. H., d'Humières, D., & Lallemand, P. (1992).** *Lattice BGK Models for Navier–Stokes Equation.* Europhysics Letters, 17(6), 479–484. D2Q9 model in `fluid`.
- **Darcy, H. (1856).** *Les Fontaines Publiques de la Ville de Dijon.* Victor Dalmont. Darcy's law for `porous_flow`.
- **Lamb, H. (1932).** *Hydrodynamics* (6th ed.). Cambridge University Press. Potential flow, point vortices, and water waves for `vortex`, `ocean_wave`, `airfoil`.

## 4. Statistical Physics and Thermodynamics

- **Boltzmann, L. (1872).** *Weitere Studien über das Wärmegleichgewicht unter Gasmolekülen.* Sitzungsberichte der Wiener Akademie. Boltzmann transport equation and the arrow of time.
- **Gibbs, J. W. (1902).** *Elementary Principles in Statistical Mechanics.* Yale University Press. Statistical ensembles for `ising`, `hard_disks`, `molecular_dynamics`.
- **Ising, E. (1925).** *Beitrag zur Theorie des Ferromagnetismus.* Zeitschrift für Physik, 31, 253–258. The Ising model used in `ising`, `ising_3d`.
- **Onsager, L. (1944).** *Crystal Statistics. I. A Two-Dimensional Model with an Order-Disorder Transition.* Physical Review, 65(3–4), 117–149. Exact solution of the 2D Ising model.
- **Metropolis, N., Rosenbluth, A. W., Rosenbluth, M. N., Teller, A. H., & Teller, E. (1953).** *Equation of State Calculations by Fast Computing Machines.* The Journal of Chemical Physics, 21(6), 1087–1092. Metropolis algorithm for Ising simulation.
- **Einstein, A. (1905).** *Über die von der molekularkinetischen Theorie der Wärme geforderte Bewegung von in ruhenden Flüssigkeiten suspendierten Teilchen.* Annalen der Physik, 17, 549–560. Brownian motion for `brownian`.
- **Bak, P., Tang, C., & Wiesenfeld, K. (1987).** *Self-Organized Criticality: An Explanation of 1/f Noise.* Physical Review Letters, 59(4), 381–384. Basis for `sandpile`.
- **Broadbent, S. R., & Hammersley, J. M. (1957).** *Percolation Processes: I. Crystals and Mazes.* Mathematical Proceedings of the Cambridge Philosophical Society, 53(3), 629–641. Percolation theory for `percolation`.
- **Witten, T. A., & Sander, L. M. (1981).** *Diffusion-Limited Aggregation, a Kinetic Critical Phenomenon.* Physical Review Letters, 47(19), 1400–1403. Origin of DLA for `dla`.
- **Kramers, H. A. (1940).** *Brownian Motion in a Field of Force and the Diffusion Model of Chemical Reactions.* Physica, 7(4), 284–304. Barrier escape and stochastic resonance context.

## 5. Electromagnetism and Plasma

- **Maxwell, J. C. (1865).** *A Dynamical Theory of the Electromagnetic Field.* Philosophical Transactions of the Royal Society of London, 155, 459–512. Maxwell's equations for `em_wave`, `maxwell_2d`.
- **Yee, K. S. (1966).** *Numerical Solution of Initial Boundary Value Problems Involving Maxwell's Equations in Isotropic Media.* IEEE Transactions on Antennas and Propagation, 14(3), 302–307. Yee-grid FDTD scheme used in `em_wave`, `maxwell_2d`.
- **Jackson, J. D. (1999).** *Classical Electrodynamics* (3rd ed.). Wiley. Standard reference for `electrostatic`, fields, and radiation.
- **Birdsall, C. K., & Langdon, A. B. (1991).** *Plasma Physics via Computer Simulation.* Adam Hilger. Basis for `plasma`, `plasma_pic`, and the Boris pusher.
- **Boris, J. P. (1970).** *Relativistic Plasma Simulation—Optimization of a Hybrid Code.* Proceedings of the Fourth Conference on Numerical Simulation of Plasmas. Boris integrator for `plasma`.
- **Alfvén, H. (1942).** *Existence of Electromagnetic-Hydrodynamic Waves.* Nature, 150, 405–406. Magnetohydrodynamic waves for `mhd`.

## 6. Quantum Mechanics

- **Schrödinger, E. (1926).** *Quantisierung als Eigenwertproblem.* Annalen der Physik, 79, 361–376. Schrödinger equation for `quantum`, `hydrogen`.
- **Dirac, P. A. M. (1928).** *The Quantum Theory of the Electron.* Proceedings of the Royal Society A, 117(778), 610–624. Spin and the Dirac equation.
- **Bloch, F. (1946).** *Nuclear Induction.* Physical Review, 70(7–8), 460–474. Bloch equations for `bloch`.
- **Gross, E. P. (1961).** *Structure of a Quantized Vortex in Boson Systems.* Il Nuovo Cimento, 20, 454–466. Gross–Pitaevskii equation for `gpe`.
- **Pitaevskii, L. P. (1961).** *Vortex Lines in an Imperfect Bose Gas.* Soviet Physics JETP, 13, 451–454. Independent form of the GPE.
- **Aharonov, Y., Davidovich, L., & Zagury, N. (1993).** *Quantum Random Walks.* Physical Review A, 48(2), 1687–1690. Discrete quantum walk for `quantum_walk`.
- **Feynman, R. P. (1948).** *Space-Time Approach to Non-Relativistic Quantum Mechanics.* Reviews of Modern Physics, 20(2), 367–387. Path integrals and quantum interference.
- **Griffiths, D. J., & Schroeter, D. F. (2018).** *Introduction to Quantum Mechanics* (3rd ed.). Cambridge University Press. Textbook for `hydrogen`, `quantum`.

## 7. Astronomy, Gravity, and Relativity

- **Newton, I. (1687).** *Philosophiæ Naturalis Principia Mathematica.* Universal gravitation and N-body dynamics for `nbody`, `orbital3d`.
- **Einstein, A. (1916).** *Die Grundlage der allgemeinen Relativitätstheorie.* Annalen der Physik, 49, 769–822. General relativity for `blackhole`, `precession`.
- **Schwarzschild, K. (1916).** *Über das Gravitationsfeld eines Massenpunktes nach der Einsteinschen Theorie.* Sitzungsberichte der Königlich Preußischen Akademie der Wissenschaften. Schwarzschild metric for `blackhole`.
- **Lin, C. C., & Shu, F. H. (1964).** *On the Spiral Structure of Disk Galaxies.* The Astrophysical Journal, 140, 646–655. Density-wave theory for `spiral_galaxy`.
- **Barnes, J., & Hut, P. (1986).** *A Hierarchical O(N log N) Force-Calculation Algorithm.* Nature, 324, 446–449. Barnes–Hut tree for `nbody`.
- **Wisdom, J., & Holman, M. (1991).** *Symplectic Maps for the N-Body Problem.* The Astronomical Journal, 102(4), 1528–1538. Symplectic leapfrog integrator.
- **Abbott, B. P. et al. (LIGO Scientific Collaboration, 2016).** *Observation of Gravitational Waves from a Binary Black Hole Merger.* Physical Review Letters, 116(6), 061102. Inspiration for `grav_wave`.
- **Press, W. H., & Teukolsky, S. A. (1972).** *On Formation of Close Binaries by Two-Body Capture.* The Astrophysical Journal, 181, 513–518. Three-body problem and chaotic orbits.

## 8. Biology, Morphogenesis, and Physarum polycephalum

- **Turing, A. M. (1952).** *The Chemical Basis of Morphogenesis.* Philosophical Transactions of the Royal Society B, 237(641), 37–72. Origin of Turing patterns for `turing`.
- **Gierer, A., & Meinhardt, H. (1972).** *A Theory of Biological Pattern Formation.* Kybernetik, 12(1), 30–39. Gierer–Meinhardt activator–inhibitor model used in `turing`.
- **Hodgkin, A. L., & Huxley, A. F. (1952).** *A Quantitative Description of Membrane Current and its Application to Conduction and Excitation in Nerve.* The Journal of Physiology, 117(4), 500–544. Action-potential foundation for `fitzhugh_nagumo`, `izhikevich_network`.
- **FitzHugh, R. (1961).** *Impulses and Physiological States in Theoretical Models of Nerve Membrane.* Biophysical Journal, 1(6), 445–466. Reduced Hodgkin–Huxley model for `fitzhugh_nagumo`.
- **Izhikevich, E. M. (2003).** *Simple Model of Spiking Neurons.* IEEE Transactions on Neural Networks, 14(6), 1569–1572. Spiking neuron model for `izhikevich_network`.
- **Hopfield, J. J. (1982).** *Neural Networks and Physical Systems with Emergent Collective Computational Abilities.* Proceedings of the National Academy of Sciences, 79(8), 2554–2558. Hopfield network for `hopfield`.
- **Nakagaki, T., Yamada, H., & Tóth, Á. (2000).** *Maze-Solving by an Amoeboid Organism.* Nature, 407(6803), 470. Classic Physarum maze-solving experiment behind `slime_mold` and `physarum`.
- **Tero, A., Kobayashi, R., & Nakagaki, T. (2007).** *A Mathematical Model for Adaptive Transport Network in Path Finding by True Slime Mold.* Journal of Theoretical Biology, 244(4), 553–564. Flow-based adaptive network model for `slime_mold`.
- **Saigusa, T., Tero, A., Nakagaki, T., & Kuramoto, Y. (2008).** *Amoebae Anticipate Periodic Events.* Physical Review Letters, 100(1), 018101. Physarum anticipation of periodic stimuli.
- **Tero, A., Takagi, S., Saigusa, T., Ito, K., Bebber, D. P., Fricker, M. D., Yumiki, K., Kobayashi, R., & Nakagaki, T. (2010).** *Rules for Biologically Inspired Adaptive Network Design.* Science, 327(5964), 439–442. Physarum-inspired adaptive network design rules.
- **Jones, J. (2010).** *Characteristics of Pattern Formation and Evolution in Approximations of Physarum Transport Networks.* Artificial Life, 16(2), 127–153. Agent-based Physarum model used in `physarum`.
- **Reid, C. R., Latty, T., Dussutour, A., & Beekman, M. (2012).** *Slime Mold Uses an Externalized Spatial "Memory" to Navigate in Complex Environments.* Proceedings of the National Academy of Sciences, 109(43), 17490–17494. Externalized spatial memory via slime trails.
- **Boisseau, R. P., Vogel, D., & Dussutour, A. (2016).** *Habituation in Non-Neural Organisms: Evidence from Slime Moulds.* Proceedings of the Royal Society B, 283(1832), 20160446. Habituation without a brain in Physarum.
- **Boussard, A., Delescluse, J., Pérez-Escudero, A., & Dussutour, A. (2019).** *Memory and Habituation in a Non-Neural Organism.* Behavioural studies of learning and memory in Physarum.
- **Kuramoto, Y. (1975).** *Self-Entrainment of a Population of Coupled Non-Linear Oscillators.* Lecture Notes in Physics, Vol. 39, Springer, 420–422. Phase synchronization model for `kuramoto`.
- **Reynolds, C. W. (1987).** *Flocks, Herds, and Schools: A Distributed Behavioral Model.* ACM SIGGRAPH Computer Graphics, 21(4), 25–34. Boids algorithm for `boids`.
- **Lotka, A. J. (1925).** *Elements of Physical Biology.* Williams & Wilkins. Predator–prey foundation for `lotka_volterra`.
- **Volterra, V. (1926).** *Variazioni e fluttuazioni del numero d'individui in specie animali conviventi.* Memorie della R. Accademia Nazionale dei Lincei. Lotka–Volterra equations.
- **Kermack, W. O., & McKendrick, A. G. (1927).** *A Contribution to the Mathematical Theory of Epidemics.* Proceedings of the Royal Society A, 115(772), 700–721. SIR model for `epidemic`.
- **Nagel, K., & Schreckenberg, M. (1992).** *A Cellular Automaton Model for Freeway Traffic.* Journal de Physique I, 2(12), 2221–2229. Traffic flow model for `traffic`.
- **Gardner, M. (1970).** *Mathematical Games: The Fantastic Combinations of John Conway's New Solitaire Game "Life".* Scientific American, 223(4), 120–123. Conway's Game of Life for `celauto`.

## 9. Waves, Optics, Acoustics, and Patterns

- **Cahn, J. W., & Hilliard, J. E. (1958).** *Free Energy of a Nonuniform System. I. Interfacial Free Energy.* The Journal of Chemical Physics, 28(2), 258–267. Cahn–Hilliard equation for `cahn_hilliard`.
- **Frenkel, J., & Kontorova, T. (1938).** *On the Theory of Plastic Deformation and Twinning.* Physikalische Zeitschrift der Sowjetunion, 13, 1–10. Sine-Gordon equation for `sine_gordon`.
- **Chladni, E. F. F. (1787).** *Entdeckungen über die Theorie des Klanges.* Weidmanns Erben und Reich. Chladni plate patterns for `chladni`.
- **Goodman, J. W. (2005).** *Introduction to Fourier Optics* (3rd ed.). Roberts & Company. Fourier optics for `fourier_optics`.
- **Belousov, B. P. (1959).** *A Periodic Reaction and Its Mechanism.* Sbornik Referatov po Radiatsionnoi Meditsine. Oscillating BZ reaction for `bz_reaction`.
- **Field, R. J., & Noyes, R. M. (1974).** *Oscillations in Chemical Systems. IV. Limit Cycle Behavior in a Model of a Real Chemical Reaction.* The Journal of Chemical Physics, 60(5), 1877–1884. Oregonator mechanism for `bz_reaction`.
- **Mandelbrot, B. B. (1982).** *The Fractal Geometry of Nature.* W. H. Freeman. Fractal geometry for `fractal`, `mandelbulb`, `raymarch3d`.
- **Press, W. H., Teukolsky, S. A., Vetterling, W. T., & Flannery, B. P. (2007).** *Numerical Recipes* (3rd ed.). Cambridge University Press. Numerical methods reference.

## 10. Related Aether Documentation

- [physics-catalog.md](physics-catalog.md) — all 89 simulations by category.
- [simulations.md](simulations.md) — extended simulation guide.
- [slime-mold.md](slime-mold.md) and [slime-mold-math-notes.md](slime-mold-math-notes.md) — Physarum model details.
- [fpu-chain-vi.md](fpu-chain-vi.md) — FPU chain notes.
- [quantum-walk-vi.md](quantum-walk-vi.md) — quantum walk notes.
- [experiments.md](experiments.md) — suggested experiments.
- [glossary.md](glossary.md) — physics glossary.
