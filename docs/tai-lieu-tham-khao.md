# Tài liệu tham khảo — Aether

Thư mục này tổng hợp các nguồn gốc kinh điển (bài báo, sách chuyên khảo) làm nền tảng cho các mô phỏng vật lý trong Aether. Danh mục mô phỏng đầy đủ nằm tại [physics-catalog.md](physics-catalog.md); bản tiếng Anh tương ứng của tài liệu này nằm tại [references.md](references.md).

Mỗi mục gồm tác giả, năm, tựa đề, nơi công bố và ghi chú ngắn về độ liên quan đến Aether. Các nguồn được chọn lọc từ các công trình nổi tiếng, không bao gồm DOI tự bịa.

## 1. Hỗn loạn và động lực phi tuyến (Chaos)

- **Lorenz, E. N. (1963).** *Deterministic Nonperiodic Flow.* Journal of the Atmospheric Sciences, 20(2), 130–141. Nền tảng cho attractor Lorenz trong `lorenz` và khái niệm nhạy cảm điều kiện đầu.
- **Rössler, O. E. (1976).** *An Equation for Continuous Chaos.* Physics Letters A, 57(5), 397–398. Phương trình cho attractor Rössler một dải trong `rossler_attractor`.
- **Hénon, M. (1976).** *A Two-Dimensional Mapping with a Strange Attractor.* Communications in Mathematical Physics, 50, 69–77. Ánh xạ Hénon dùng trong `chaos_map`.
- **Feigenbaum, M. J. (1978).** *Quantitative Universality for a Class of Nonlinear Transformations.* Journal of Statistical Physics, 19, 25–52. Hằng số Feigenbaum và chuỗi nhân đôi chu kỳ của logistic map.
- **Chua, L. O. (1980).** *Dynamic Nonlinear Networks: State-of-the-Art.* IEEE Transactions on Circuits and Systems. Bối cảnh mạch Chua và mạng phi tuyến.
- **Matsumoto, T. (1984).** *A Chaotic Attractor from Chua's Circuit.* IEEE Transactions on Circuits and Systems, CAS-31(12), 1055–1058. Mô tả attractor hai cuộn trong `chua_circuit`.
- **Berry, M. V. (1981).** *Regularity and Chaos in Classical Mechanics.* European Journal of Physics. Tổng quan trực giác về chaos cổ điển và bàn bi-a.
- **Strogatz, S. H. (2015).** *Nonlinear Dynamics and Chaos* (2nd ed.). Westview Press. Sách nhập môn cho pendulum, maps và bifurcation trong `pendulum`, `double_pendulum`, `chaos_map`.

## 2. Cơ học và chuỗi Fermi–Pasta–Ulam (Mechanics)

- **Fermi, E., Pasta, J., & Ulam, S. (1955).** *Studies of Nonlinear Problems.* Los Alamos Scientific Laboratory Report LA-1940. Nguồn gốc của `fpu_chain` và hiện tượng hồi phục phi tuyến.
- **Zabusky, N. J., & Kruskal, M. D. (1965).** *Interaction of "Solitons" in a Collisionless Plasma and the Recurrence of Initial States.* Physical Review Letters, 15(6), 240–243. Đặt ra thuật ngữ soliton từ bài toán FPU; liên quan `soliton` và `sine_gordon`.
- **Goldstein, H., Poole, C. P., & Safko, J. L. (2002).** *Classical Mechanics* (3rd ed.). Addison-Wesley. Nền tảng cho `rigid_body`, `elastic_beam`, `coupled_pendulums`.
- **Landau, L. D., & Lifshitz, E. M. (1976).** *Mechanics* (Course of Theoretical Physics, Vol. 1). Pergamon Press. Cơ học giải tích và ràng buộc cho hệ nhiều vật.

## 3. Thủy động lực học (Fluid Dynamics)

- **Navier, C. L. M. H. (1822).** *Mémoire sur les lois du mouvement des fluides.* Mémoires de l'Académie Royale des Sciences. Dạng gốc của phương trình Navier–Stokes.
- **Stokes, G. G. (1845).** *On the Theories of the Internal Friction of Fluids in Motion.* Transactions of the Cambridge Philosophical Society. Xây dựng nhớt động lực cho chất lỏng.
- **Rayleigh, Lord (1916).** *On Convection Currents in a Horizontal Layer of Fluid.* Philosophical Magazine, 32, 529–546. Cơ sở cho `rayleigh_benard` và số Rayleigh.
- **Taylor, G. I. (1950).** *The Instability of Liquid Surfaces when Accelerated in a Direction Perpendicular to their Planes. I.* Proceedings of the Royal Society A, 201, 192–196. Cơ sở cho `rayleigh_taylor`.
- **Helmholtz, H. von (1868).** *Über discontinuirliche Flüssigkeits-Bewegungen.* Monatsberichte der Königlichen Preußischen Akademie der Wissenschaften zu Berlin. Nguồn gốc bất ổn định cắt Kelvin–Helmholtz trong `kelvin_helmholtz`.
- **Sod, G. A. (1978).** *A Survey of Several Finite Difference Methods for Systems of Nonlinear Hyperbolic Conservation Laws.* Journal of Computational Physics, 27(1), 1–31. Bài toán Sod shock tube dùng trong `shock_tube`.
- **Monaghan, J. J. (1992).** *Smoothed Particle Hydrodynamics.* Annual Review of Astronomy and Astrophysics, 30, 543–574. Nền tảng của `sph`.
- **Müller, M., Charypar, D., & Gross, M. (2003).** *Particle-Based Fluid Simulation for Interactive Applications.* ACM SIGGRAPH/Eurographics Symposium on Computer Animation. Kernel Poly6 và Spiky dùng trong `sph`.
- **Bhatnagar, P. L., Gross, E. P., & Krook, M. (1954).** *A Model for Collision Processes in Gases.* Physical Review, 94(3), 511–525. Xấp xỉ BGK cho `fluid` (lattice Boltzmann).
- **Qian, Y. H., d'Humières, D., & Lallemand, P. (1992).** *Lattice BGK Models for Navier–Stokes Equation.* Europhysics Letters, 17(6), 479–484. Mô hình D2Q9 dùng trong `fluid`.
- **Darcy, H. (1856).** *Les Fontaines Publiques de la Ville de Dijon.* Victor Dalmont. Định luật Darcy cho `porous_flow`.
- **Kutta, M. W. (1902) / Joukowski, N. E. (1910).** *Über die ebene Strömung um einen Kreiszylinder / Über die Konturen der Tragflächen der Drachenflieger.* Cơ sở lý thuyết cánh nâng cho `airfoil`.
- **Lamb, H. (1932).** *Hydrodynamics* (6th ed.). Cambridge University Press. Sách chuẩn về dòng thế, xoáy điểm và sóng nước cho `vortex`, `ocean_wave`.

## 4. Vật lý thống kê và nhiệt động lực học (Statistical Physics)

- **Boltzmann, L. (1872).** *Weitere Studien über das Wärmegleichgewicht unter Gasmolekülen.* Sitzungsberichte der Wiener Akademie. Phương trình vận chuyển Boltzmann và mũi tên thời gian.
- **Gibbs, J. W. (1902).** *Elementary Principles in Statistical Mechanics.* Yale University Press. Ensemble thống kê cho `ising`, `hard_disks`, `molecular_dynamics`.
- **Ising, E. (1925).** *Beitrag zur Theorie des Ferromagnetismus.* Zeitschrift für Physik, 31, 253–258. Mô hình Ising dùng trong `ising`, `ising_3d`.
- **Onsager, L. (1944).** *Crystal Statistics. I. A Two-Dimensional Model with an Order-Disorder Transition.* Physical Review, 65(3–4), 117–149. Nghiệm chính xác Ising 2D.
- **Metropolis, N., Rosenbluth, A. W., Rosenbluth, M. N., Teller, A. H., & Teller, E. (1953).** *Equation of State Calculations by Fast Computing Machines.* The Journal of Chemical Physics, 21(6), 1087–1092. Thuật toán Metropolis cho mô phỏng Ising.
- **Einstein, A. (1905).** *Über die von der molekularkinetischen Theorie der Wärme geforderte Bewegung von in ruhenden Flüssigkeiten suspendierten Teilchen.* Annalen der Physik, 17, 549–560. Chuyển động Brown cho `brownian`.
- **Bak, P., Tang, C., & Wiesenfeld, K. (1987).** *Self-Organized Criticality: An Explanation of 1/f Noise.* Physical Review Letters, 59(4), 381–384. Cơ sở cho `sandpile`.
- **Broadbent, S. R., & Hammersley, J. M. (1957).** *Percolation Processes: I. Crystals and Mazes.* Mathematical Proceedings of the Cambridge Philosophical Society, 53(3), 629–641. Lý thuyết percolation cho `percolation`.
- **Witten, T. A., & Sander, L. M. (1981).** *Diffusion-Limited Aggregation, a Kinetic Critical Phenomenon.* Physical Review Letters, 47(19), 1400–1403. Nguồn gốc mô hình DLA cho `dla`.
- **Kramers, H. A. (1940).** *Brownian Motion in a Field of Force and the Diffusion Model of Chemical Reactions.* Physica, 7(4), 284–304. Bối cảnh thoát rào thế và cộng hưởng ngẫu nhiên.

## 5. Điện từ học và Plasma (Electromagnetism)

- **Maxwell, J. C. (1865).** *A Dynamical Theory of the Electromagnetic Field.* Philosophical Transactions of the Royal Society of London, 155, 459–512. Hệ phương trình Maxwell cho `em_wave`, `maxwell_2d`.
- **Yee, K. S. (1966).** *Numerical Solution of Initial Boundary Value Problems Involving Maxwell's Equations in Isotropic Media.* IEEE Transactions on Antennas and Propagation, 14(3), 302–307. Lược đồ FDTD Yee-grid dùng trong `em_wave`, `maxwell_2d`.
- **Jackson, J. D. (1999).** *Classical Electrodynamics* (3rd ed.). Wiley. Sách chuẩn cho `electrostatic`, trường và bức xạ.
- **Birdsall, C. K., & Langdon, A. B. (1991).** *Plasma Physics via Computer Simulation.* Adam Hilger. Nền tảng cho `plasma`, `plasma_pic` và pusher Boris.
- **Boris, J. P. (1970).** *Relativistic Plasma Simulation—Optimization of a Hybrid Code.* Proceedings of the Fourth Conference on Numerical Simulation of Plasmas. Bộ tích phân Boris cho `plasma`.
- **Alfvén, H. (1942).** *Existence of Electromagnetic-Hydrodynamic Waves.* Nature, 150, 405–406. Sóng từ thủy động lực cho `mhd`.

## 6. Vật lý lượng tử (Quantum Mechanics)

- **Schrödinger, E. (1926).** *Quantisierung als Eigenwertproblem.* Annalen der Physik, 79, 361–376. Phương trình Schrödinger cho `quantum`, `hydrogen`.
- **Dirac, P. A. M. (1928).** *The Quantum Theory of the Electron.* Proceedings of the Royal Society A, 117(778), 610–624. Spin và phương trình Dirac.
- **Bloch, F. (1946).** *Nuclear Induction.* Physical Review, 70(7–8), 460–474. Phương trình Bloch cho `bloch`.
- **Gross, E. P. (1961).** *Structure of a Quantized Vortex in Boson Systems.* Il Nuovo Cimento, 20, 454–466. Phương trình Gross–Pitaevskii cho `gpe`.
- **Pitaevskii, L. P. (1961).** *Vortex Lines in an Imperfect Bose Gas.* Soviet Physics JETP, 13, 451–454. Dạng độc lập của GPE.
- **Aharonov, Y., Davidovich, L., & Zagury, N. (1993).** *Quantum Random Walks.* Physical Review A, 48(2), 1687–1690. Nguồn gốc quantum walk rời rạc cho `quantum_walk`.
- **Feynman, R. P. (1948).** *Space-Time Approach to Non-Relativistic Quantum Mechanics.* Reviews of Modern Physics, 20(2), 367–387. Tích phân đường và giao thoa lượng tử.
- **Griffiths, D. J., & Schroeter, D. F. (2018).** *Introduction to Quantum Mechanics* (3rd ed.). Cambridge University Press. Tài liệu học thuật cho `hydrogen`, `quantum`.

## 7. Thiên văn, hấp dẫn và tương đối (Astronomy & Gravity)

- **Newton, I. (1687).** *Philosophiæ Naturalis Principia Mathematica.* Hấp dẫn vạn vật và bài toán N-body cho `nbody`, `orbital3d`.
- **Einstein, A. (1916).** *Die Grundlage der allgemeinen Relativitätstheorie.* Annalen der Physik, 49, 769–822. Thuyết tương đối rộng cho `blackhole`, `precession`.
- **Schwarzschild, K. (1916).** *Über das Gravitationsfeld eines Massenpunktes nach der Einsteinschen Theorie.* Sitzungsberichte der Königlich Preußischen Akademie der Wissenschaften. Nghiệm Schwarzschild cho `blackhole`.
- **Lin, C. C., & Shu, F. H. (1964).** *On the Spiral Structure of Disk Galaxies.* The Astrophysical Journal, 140, 646–655. Sóng mật độ cho `spiral_galaxy`.
- **Barnes, J., & Hut, P. (1986).** *A Hierarchical O(N log N) Force-Calculation Algorithm.* Nature, 324, 446–449. Cây Barnes–Hut cho `nbody`.
- **Wisdom, J., & Holman, M. (1991).** *Symplectic Maps for the N-Body Problem.* The Astronomical Journal, 102(4), 1528–1538. Bộ tích phân symplectic leapfrog.
- **Abbott, B. P. et al. (LIGO Scientific Collaboration, 2016).** *Observation of Gravitational Waves from a Binary Black Hole Merger.* Physical Review Letters, 116(6), 061102. Nguồn cảm hứng cho `grav_wave`.
- **Press, W. H., & Teukolsky, S. A. (1972).** *On Formation of Close Binaries by Two-Body Capture.* The Astrophysical Journal, 181, 513–518. Bối cảnh bài toán ba vật và quỹ đạo hỗn loạn.

## 8. Sinh học, hình thái và Physarum polycephalum (Biology & Emergence)

- **Turing, A. M. (1952).** *The Chemical Basis of Morphogenesis.* Philosophical Transactions of the Royal Society B, 237(641), 37–72. Nguồn gốc mẫu Turing và cơ chế activator–inhibitor cho `turing`.
- **Gierer, A., & Meinhardt, H. (1972).** *A Theory of Biological Pattern Formation.* Kybernetik, 12(1), 30–39. Mô hình Gierer–Meinhardt cụ thể trong `turing`.
- **Hodgkin, A. L., & Huxley, A. F. (1952).** *A Quantitative Description of Membrane Current and its Application to Conduction and Excitation in Nerve.* The Journal of Physiology, 117(4), 500–544. Nền tảng điện thế hoạt động và mô hình neuron cho `fitzhugh_nagumo`, `izhikevich_network`.
- **FitzHugh, R. (1961).** *Impulses and Physiological States in Theoretical Models of Nerve Membrane.* Biophysical Journal, 1(6), 445–466. Rút gọn Hodgkin–Huxley cho `fitzhugh_nagumo`.
- **Izhikevich, E. M. (2003).** *Simple Model of Spiking Neurons.* IEEE Transactions on Neural Networks, 14(6), 1569–1572. Mô hình neuron cho `izhikevich_network`.
- **Hopfield, J. J. (1982).** *Neural Networks and Physical Systems with Emergent Collective Computational Abilities.* Proceedings of the National Academy of Sciences, 79(8), 2554–2558. Mạng Hopfield cho `hopfield`.
- **Nakagaki, T., Yamada, H., & Tóth, Á. (2000).** *Maze-Solving by an Amoeboid Organism.* Nature, 407(6803), 470. Thí nghiệm kinh điển về Physarum giải mê cung, động lực cho `slime_mold` và `physarum`.
- **Tero, A., Kobayashi, R., & Nakagaki, T. (2007).** *A Mathematical Model for Adaptive Transport Network in Path Finding by True Slime Mold.* Journal of Theoretical Biology, 244(4), 553–564. Mô hình mạng thích nghi dựa trên dòng chảy cho `slime_mold`.
- **Saigusa, T., Tero, A., Nakagaki, T., & Kuramoto, Y. (2008).** *Amoebae Anticipate Periodic Events.* Physical Review Letters, 100(1), 018101. Physarum dự đoán sự kiện tuần hoàn.
- **Tero, A., Takagi, S., Saigusa, T., Ito, K., Bebber, D. P., Fricker, M. D., Yumiki, K., Kobayashi, R., & Nakagaki, T. (2010).** *Rules for Biologically Inspired Adaptive Network Design.* Science, 327(5964), 439–442. Quy tắc thiết kế mạng thích nghi kiểu Physarum.
- **Jones, J. (2010).** *Characteristics of Pattern Formation and Evolution in Approximations of Physarum Transport Networks.* Artificial Life, 16(2), 127–153. Mô hình agent Physarum dùng trong `physarum`.
- **Reid, C. R., Latty, T., Dussutour, A., & Beekman, M. (2012).** *Slime Mold Uses an Externalized Spatial "Memory" to Navigate in Complex Environments.* Proceedings of the National Academy of Sciences, 109(43), 17490–17494. Bộ nhớ ngoài qua vết nhầy.
- **Boisseau, R. P., Vogel, D., & Dussutour, A. (2016).** *Habituation in Non-Neural Organisms: Evidence from Slime Moulds.* Proceedings of the Royal Society B, 283(1832), 20160446. Học tập không có não ở Physarum.
- **Boussard, A., Delescluse, J., Pérez-Escudero, A., & Dussutour, A. (2019).** *Memory and Habituation in a Non-Neural Organism.* (Xem thêm Boussard et al., PNAS 2019 về phản ứng với caffeine.) Nghiên cứu hành vi và trí nhớ ở Physarum.
- **Kuramoto, Y. (1975).** *Self-Entrainment of a Population of Coupled Non-Linear Oscillators.* In Lecture Notes in Physics, Vol. 39, Springer, 420–422. Mô hình đồng bộ pha cho `kuramoto`.
- **Reynolds, C. W. (1987).** *Flocks, Herds, and Schools: A Distributed Behavioral Model.* ACM SIGGRAPH Computer Graphics, 21(4), 25–34. Thuật toán boids cho `boids`.
- **Lotka, A. J. (1925).** *Elements of Physical Biology.* Williams & Wilkins. Cơ sở bắt mồi–con mồi cho `lotka_volterra`.
- **Volterra, V. (1926).** *Variazioni e fluttuazioni del numero d'individui in specie animali conviventi.* Memorie della R. Accademia Nazionale dei Lincei. Phương trình Lotka–Volterra.
- **Kermack, W. O., & McKendrick, A. G. (1927).** *A Contribution to the Mathematical Theory of Epidemics.* Proceedings of the Royal Society A, 115(772), 700–721. Mô hình SIR cho `epidemic`.
- **Nagel, K., & Schreckenberg, M. (1992).** *A Cellular Automaton Model for Freeway Traffic.* Journal de Physique I, 2(12), 2221–2229. Mô hình giao thông cho `traffic`.
- **Gardner, M. (1970).** *Mathematical Games: The Fantastic Combinations of John Conway's New Solitaire Game "Life".* Scientific American, 223(4), 120–123. Nguồn phổ biến Game of Life cho `celauto`.

## 9. Sóng, quang học, âm học và hiện tượng dạng mẫu (Waves, Optics & Patterns)

- **Cahn, J. W., & Hilliard, J. E. (1958).** *Free Energy of a Nonuniform System. I. Interfacial Free Energy.* The Journal of Chemical Physics, 28(2), 258–267. Phương trình Cahn–Hilliard cho `cahn_hilliard`.
- **Frenkel, J., & Kontorova, T. (1938).** *On the Theory of Plastic Deformation and Twinning.* Physikalische Zeitschrift der Sowjetunion, 13, 1–10. Phương trình sine-Gordon cho `sine_gordon`.
- **Chladni, E. F. F. (1787).** *Entdeckungen über die Theorie des Klanges.* Weidmanns Erben und Reich. Hình Chladni cho `chladni`.
- **Goodman, J. W. (2005).** *Introduction to Fourier Optics* (3rd ed.). Roberts & Company. Quang học Fourier cho `fourier_optics`.
- **Belousov, B. P. (1959).** *A Periodic Reaction and Its Mechanism.* Sbornik Referatov po Radiatsionnoi Meditsine. Phản ứng tuần hoàn BZ cho `bz_reaction`.
- **Field, R. J., & Noyes, R. M. (1974).** *Oscillations in Chemical Systems. IV. Limit Cycle Behavior in a Model of a Real Chemical Reaction.* The Journal of Chemical Physics, 60(5), 1877–1884. Cơ chế Oregonator cho `bz_reaction`.
- **Mandelbrot, B. B. (1982).** *The Fractal Geometry of Nature.* W. H. Freeman. Hình học phân dạng cho `fractal`, `mandelbulb`, `raymarch3d`.
- **Press, W. H., Teukolsky, S. A., Vetterling, W. T., & Flannery, B. P. (2007).** *Numerical Recipes* (3rd ed.). Cambridge University Press. Tài liệu tham khảo phương pháp số và tích phân.

## 10. Tài liệu nội bộ liên quan

- [physics-catalog.md](physics-catalog.md) — danh mục 89 mô phỏng theo nhóm.
- [simulations.md](simulations.md) — hướng dẫn các mô phỏng mở rộng.
- [slime-mold.md](slime-mold.md) và [slime-mold-math-notes.md](slime-mold-math-notes.md) — chi tiết Physarum.
- [fpu-chain-vi.md](fpu-chain-vi.md) — ghi chú chuỗi FPU.
- [quantum-walk-vi.md](quantum-walk-vi.md) — ghi chú quantum walk.
- [experiments.md](experiments.md) — bài thí nghiệm gợi ý.
- [glossary.md](glossary.md) — thuật ngữ vật lý.
