# Aether — Hướng dẫn nhập môn theo chủ đề (Tiếng Việt)

Bộ **tutorial theo chủ đề** cho studio vật lý tính toán **Aether** (89 mô phỏng, engine Rust → WebAssembly). Mỗi tutorial đi qua một nhóm mô phỏng cùng lĩnh vực, gợi ý thứ tự khám phá và các hiện tượng, tham số đáng chú ý.

Tài liệu liên quan:
- [Hướng dẫn sử dụng Aether (Tiếng Việt)](../huong-dan-vi.md) — giao diện, phím tắt, Sổ thí nghiệm, xuất/nhập dữ liệu.
- [Danh mục hướng dẫn mô phỏng (Tiếng Việt)](../sims-vi/README.md) — trang chi tiết cho từng mô phỏng: phương trình, tham số, chỉ số, thí nghiệm gợi ý.
- [Chuyên đề chuỗi phi tuyến FPU](../fpu-chain-vi.md) — nền tảng lý thuyết và hiện tượng tái diễn của mô phỏng `fpu_chain`.
- [Chuyên đề bước đi lượng tử](../quantum-walk-vi.md) — nền tảng lý thuyết và giao thoa của mô phỏng `quantum_walk`.

---

## 1. Danh sách tutorial

### [mechanics.md](mechanics.md) — Cơ học cổ điển & vật rắn
- **Chủ đề:** con lắc, dao động ghép, dầm đàn hồi biến dạng lớn, vải lò xo – khối lượng, chuỗi phi tuyến FPU và chuyển động quay vật rắn (hiệu ứng Dzhanibekov).
- **Mô phỏng liên quan:** [pendulum](../sims-vi/pendulum.md), [double_pendulum](../sims-vi/double_pendulum.md), [coupled_pendulums](../sims-vi/coupled_pendulums.md), [elastic_beam](../sims-vi/elastic_beam.md), [fpu_chain](../sims-vi/fpu_chain.md), [cloth](../sims-vi/cloth.md), [rigid_body](../sims-vi/rigid_body.md).

### [chaos.md](chaos.md) — Hỗn loạn & phân dạng
- **Chủ đề:** nhạy cảm điều kiện đầu, ánh xạ rời rạc và giản đồ phân nhánh, hấp dẫn lạ, bi-a hỗn loạn, con lắc từ và thế giới fractal.
- **Mô phỏng liên quan:** [chaos_map](../sims-vi/chaos_map.md), [lorenz](../sims-vi/lorenz.md), [double_pendulum](../sims-vi/double_pendulum.md), [billiards](../sims-vi/billiards.md), [magnetic_pendulum](../sims-vi/magnetic_pendulum.md), [chua_circuit](../sims-vi/chua_circuit.md), [rossler_attractor](../sims-vi/rossler_attractor.md), [fractal](../sims-vi/fractal.md), [mandelbulb](../sims-vi/mandelbulb.md), [raymarch3d](../sims-vi/raymarch3d.md).

### [quantum_waves.md](quantum_waves.md) — Lượng tử & sóng
- **Chủ đề:** gói sóng Schrödinger, bước đi lượng tử, ngưng tụ Bose–Einstein, dao động Bloch, quỹ đạo nguyên tử Hydro và sóng phi tuyến (soliton).
- **Mô phỏng liên quan:** [quantum](../sims-vi/quantum.md), [quantum_walk](../sims-vi/quantum_walk.md), [gpe](../sims-vi/gpe.md), [bloch](../sims-vi/bloch.md), [hydrogen](../sims-vi/hydrogen.md), [wave](../sims-vi/wave.md), [soliton](../sims-vi/soliton.md), [sine_gordon](../sims-vi/sine_gordon.md).

### [fluids.md](fluids.md) — Chất lưu & khí động học
- **Chủ đề:** dòng chảy Boltzmann mạng (LBM), hạt lỏng SPH, dòng quanh cánh Joukowski, xoáy, bất ổn định Kelvin–Helmholtz, sóng biển, đối lưu nhiệt và ống sốc Euler.
- **Mô phỏng liên quan:** [fluid](../sims-vi/fluid.md), [sph](../sims-vi/sph.md), [airfoil](../sims-vi/airfoil.md), [vortex](../sims-vi/vortex.md), [kelvin_helmholtz](../sims-vi/kelvin_helmholtz.md), [ocean_wave](../sims-vi/ocean_wave.md), [shock_tube](../sims-vi/shock_tube.md), [rayleigh_benard](../sims-vi/rayleigh_benard.md), [rayleigh_taylor](../sims-vi/rayleigh_taylor.md), [porous_flow](../sims-vi/porous_flow.md).

### [biology_emergence.md](biology_emergence.md) — Sinh học, mẫu hình & hệ phức hợp
- **Chủ đề:** tự tổ chức và hành vi nổi sinh: phản ứng–khuếch tán, hoa văn Turing, nơ-ron kích thích, đàn chim, tự động thể liên tục và mạng lưới sinh học.
- **Mô phỏng liên quan:** [reaction](../sims-vi/reaction.md), [turing](../sims-vi/turing.md), [bz_reaction](../sims-vi/bz_reaction.md), [fitzhugh_nagumo](../sims-vi/fitzhugh_nagumo.md), [izhikevich_network](../sims-vi/izhikevich_network.md), [hopfield](../sims-vi/hopfield.md), [boids](../sims-vi/boids.md), [lenia](../sims-vi/lenia.md), [kuramoto](../sims-vi/kuramoto.md), [lotka_volterra](../sims-vi/lotka_volterra.md), [epidemic](../sims-vi/epidemic.md), [phyllotaxis](../sims-vi/phyllotaxis.md), [dla](../sims-vi/dla.md), [celauto](../sims-vi/celauto.md).

### [astronomy.md](astronomy.md) — Thiên văn, hấp dẫn & tương đối
- **Chủ đề:** trọng lực N vật thể, bài toán ba vật thể, cơ học quỹ đạo 3D, tiến động điểm cận nhật, thấu kính lỗ đen, sóng hấp dẫn và hiệu ứng tương đối.
- **Mô phỏng liên quan:** [nbody](../sims-vi/nbody.md), [three_body](../sims-vi/three_body.md), [orbital3d](../sims-vi/orbital3d.md), [orbital_resonance](../sims-vi/orbital_resonance.md), [precession](../sims-vi/precession.md), [blackhole](../sims-vi/blackhole.md), [grav_wave](../sims-vi/grav_wave.md), [relativity](../sims-vi/relativity.md), [spiral_galaxy](../sims-vi/spiral_galaxy.md).

### [materials_stats.md](materials_stats.md) — Vật liệu, thống kê & nhiệt động
- **Chủ đề:** cấu trúc vật liệu và vật lý thống kê: mọc tinh thể, phân tách pha Cahn–Hilliard, phonon, quasicrystal, mô hình Ising, động lực học phân tử, truyền nhiệt và quá trình ngẫu nhiên.
- **Mô phỏng liên quan:** [crystal_growth](../sims-vi/crystal_growth.md), [cahn_hilliard](../sims-vi/cahn_hilliard.md), [phonon_lattice](../sims-vi/phonon_lattice.md), [quasicrystal](../sims-vi/quasicrystal.md), [ising](../sims-vi/ising.md), [ising_3d](../sims-vi/ising_3d.md), [molecular_dynamics](../sims-vi/molecular_dynamics.md), [hard_disks](../sims-vi/hard_disks.md), [heat_flow](../sims-vi/heat_flow.md), [heat_engine](../sims-vi/heat_engine.md), [brownian](../sims-vi/brownian.md), [galton](../sims-vi/galton.md), [sandpile](../sims-vi/sandpile.md), [percolation](../sims-vi/percolation.md), [stochastic_resonance](../sims-vi/stochastic_resonance.md).

### [fields_optics.md](fields_optics.md) — Điện từ, quang học & plasma
- **Chủ đề:** trường điện–từ, sóng Maxwell FDTD, quang hình học và nhiễu xạ Fourier, bản rung Chladni, địa chấn, MHD, plasma hạt/PIC và sóng spin.
- **Mô phỏng liên quan:** [electrostatic](../sims-vi/electrostatic.md), [maxwell_2d](../sims-vi/maxwell_2d.md), [em_wave](../sims-vi/em_wave.md), [rayoptics](../sims-vi/rayoptics.md), [fourier_optics](../sims-vi/fourier_optics.md), [chladni](../sims-vi/chladni.md), [wave](../sims-vi/wave.md), [seismic](../sims-vi/seismic.md), [mhd](../sims-vi/mhd.md), [plasma](../sims-vi/plasma.md), [plasma_pic](../sims-vi/plasma_pic.md), [spin_wave](../sims-vi/spin_wave.md).

### [slime_mold.md](slime_mold.md) — Chuyên đề Nấm nhầy *Physarum polycephalum*
- **Chủ đề:** mạng vận chuyển không có hệ thần kinh: kiếm ăn (foraging), giải mê cung Tero–Nakagaki, dòng chảy con thoi và trí nhớ/quen hóa.
- **Mô phỏng liên quan:** [slime_mold](../sims-vi/slime_mold.md), [physarum](../sims-vi/physarum.md), [dla](../sims-vi/dla.md), [reaction](../sims-vi/reaction.md).

### [mo-phong-moi.md](mo-phong-moi.md) — Mô phỏng mới bổ sung
- **Chủ đề:** giới thiệu các mô phỏng mới được thêm vào Aether ngoài các nhóm chủ đề truyền thống, kèm gợi ý thứ tự khám phá và các tham số, hiện tượng đáng chú ý.
- **Mô phỏng liên quan:** các mô phỏng mới được trình bày trong bài (xem thêm danh mục đầy đủ tại [sims-vi/README.md](../sims-vi/README.md)).

---

## 2. Thứ tự học gợi ý cho người mới

1. [mechanics.md](mechanics.md) — nền tảng cơ học trực quan (con lắc, vật rắn); bắt đầu với [pendulum](../sims-vi/pendulum.md) và [rigid_body](../sims-vi/rigid_body.md).
2. [chaos.md](chaos.md) — nối tiếp con lắc kép sang nhạy cảm điều kiện đầu; thử [chaos_map](../sims-vi/chaos_map.md) rồi [lorenz](../sims-vi/lorenz.md).
3. [fields_optics.md](fields_optics.md) — sóng, quang học và điện từ dễ quan sát; thử [wave](../sims-vi/wave.md), [rayoptics](../sims-vi/rayoptics.md), [em_wave](../sims-vi/em_wave.md).
4. [fluids.md](fluids.md) — trực quan hóa dòng chảy; thử [fluid](../sims-vi/fluid.md), [vortex](../sims-vi/vortex.md), [airfoil](../sims-vi/airfoil.md).
5. [quantum_waves.md](quantum_waves.md) — làm quen cơ học lượng tử; thử [quantum](../sims-vi/quantum.md), [hydrogen](../sims-vi/hydrogen.md), [gpe](../sims-vi/gpe.md).
6. [materials_stats.md](materials_stats.md) — vật liệu và nhiệt động–thống kê; thử [ising](../sims-vi/ising.md), [crystal_growth](../sims-vi/crystal_growth.md), [molecular_dynamics](../sims-vi/molecular_dynamics.md).
7. [astronomy.md](astronomy.md) — quy mô thiên văn và tương đối; thử [orbital3d](../sims-vi/orbital3d.md), [nbody](../sims-vi/nbody.md), [blackhole](../sims-vi/blackhole.md).
8. [biology_emergence.md](biology_emergence.md) — hành vi nổi sinh và mẫu hình; thử [boids](../sims-vi/boids.md), [turing](../sims-vi/turing.md), [lenia](../sims-vi/lenia.md).
9. [slime_mold.md](slime_mold.md) — chuyên đề tổng hợp; bắt đầu bằng preset mạng kiếm ăn của [slime_mold](../sims-vi/slime_mold.md) rồi thử [physarum](../sims-vi/physarum.md).

> **Mẹo:** mỗi mô phỏng đều có preset, thanh trượt tham số và bảng chỉ số; dùng Sổ thí nghiệm để lưu ảnh chụp và xuất CSV/PNG. Xem thêm [huong-dan-vi.md](../huong-dan-vi.md) và [sims-vi/README.md](../sims-vi/README.md).

## 3. Lộ trình ngắn theo mục tiêu

- **Nhập môn nhanh:** [mechanics.md](mechanics.md) → [chaos.md](chaos.md) → [slime_mold.md](slime_mold.md).
- **Vật lý cổ điển & kỹ thuật:** [mechanics.md](mechanics.md) → [fluids.md](fluids.md) → [fields_optics.md](fields_optics.md) → [materials_stats.md](materials_stats.md).
- **Hệ phức hợp & sinh học:** [biology_emergence.md](biology_emergence.md) → [chaos.md](chaos.md) → [slime_mold.md](slime_mold.md).
- **Vũ trụ & lượng tử:** [quantum_waves.md](quantum_waves.md) → [astronomy.md](astronomy.md) → [materials_stats.md](materials_stats.md).
- **Khám phá mô phỏng mới:** [mo-phong-moi.md](mo-phong-moi.md) — các mô phỏng mới bổ sung ngoài các nhóm chủ đề.
