# Aether — Studio Vật lý Tính toán & Hỗn loạn

Aether là một workspace Rust không phụ thuộc crate ngoài và một studio trình duyệt để khám phá vật lý tính toán theo thời gian thực. Engine mô phỏng viết bằng Rust an toàn thuần, biên dịch cả bản native (CLI và HTTP server) lẫn bản `wasm32-unknown-unknown` cho trình duyệt qua một C ABI nhỏ gọn. Studio web dùng ES module thuần với kết xuất Canvas2D, giao diện tiếng Việt mặc định, chuyển đổi VI/EN, theme tối "đồng oxy hóa" cùng theme giấy Archive Paper, cache ngoại tuyến bằng service worker và font tự lưu trữ.

Bộ sưu tập hiện có **89 mô phỏng** thuộc 22 lĩnh vực, kèm phương trình chủ đạo, cấu hình mẫu, tham số trực tiếp, 12 bảng màu khoa học, chỉ số đo lường, đồ thị telemetry, sổ thí nghiệm và bảng giải thích hiện tượng cho từng mô phỏng.

## Kiến trúc

- **`crates/aether-core`** — Engine mô phỏng Rust an toàn thuần, không crate ngoài:
  - `math/`: `Vec2`, `Vec3`, `Rng` có hạt giống, bộ tích phân RK4 / Velocity Verlet / leapfrog symplectic, FFT radix-2 1D/2D, value noise và fBm.
  - `engine/`: trait `Simulation`, metadata `SimMeta` / `ParamSpec` / `PresetSpec`, bộ đệm hình học `DrawList` dạng `f32`, 12 bảng màu khoa học (`viridis`, `inferno`, `plasma`, `magma`, `turbo`, `coolwarm`, `ocean`, `fire`, `neon`, `copper`, `cyanotype`, `grayscale`), facade `AetherEngine` và bộ xuất JSON metadata/chỉ số.
  - `sims/`: 89 mô phỏng đã đăng ký (liệt kê bên dưới).
- **`crates/aether-wasm`** — `cdylib` cho `wasm32-unknown-unknown`. Phơi một C ABI trên `Mutex<AetherEngine>` toàn cục, ghi pixel RGBA hoặc bộ đệm `DrawList` trực tiếp vào bộ nhớ tuyến tính WASM; chuỗi đi qua bộ đệm nháp 4096 byte. Không dùng `wasm-bindgen`.
- **`crates/aether-cli`** — CLI native để xem metadata, chạy headless, benchmark, kiểm tra hội tụ, xuất báo cáo, validate, fuzz, tạo gallery và xuất khung hình PPM.
- **`crates/aether-server`** — HTTP/1.1 không phụ thuộc, phục vụ `web/` và `.audit/credit_latest.json` tại `/credit.json` (mặc định cổng 4173).
- **`web/`** — Studio trình duyệt ES module thuần: `index.html`, `app.js`, `styles.css`, `sw.js`, `i18n.js`, `i18n_ui.js`, `i18n_sims_1.js` … `i18n_sims_6.js`, font Newsreader và IBM Plex, `aether_core.wasm`.
- **`tests/`** — Kiểm tra ESM chạy bằng Node 22+: `wasm_abi.mjs`, `i18n_check.mjs`, `ui_e2e.mjs`.
- **`tools/`** — Script PowerShell: `build-wasm.ps1`, `check-all.ps1`, `credit_watch.ps1`.

## 89 mô phỏng theo lĩnh vực

### Hấp dẫn & Thiên văn (8)
- `nbody` — Trọng lực N vật thể (Barnes-Hut quadtree, leapfrog symplectic)
- `blackhole` — Thấu kính hấp dẫn lỗ đen (Cong Schwarzschild theo điểm ảnh, đĩa bồi tụ Doppler)
- `orbital3d` — Cơ học quỹ đạo 3D
- `grav_wave` — Sóng hấp dẫn Chirp (lưỡng cực sao đôi, dạng sóng biến dạng, sáp nhập/ringdown)
- `spiral_galaxy` — Sóng mật độ thiên hà xoắn ốc (mô hình sóng mật độ xoay, quỹ đạo epicyclic)
- `precession` — Tiến động quỹ đạo (lực trung tâm tương đối tính `1/r³`, hoa hồng tiến động điểm cận nhật, ISCO)
- `three_body` — Bài toán 3 vật thể (hấp dẫn làm mềm trực tiếp 8 bước con, vệt quỹ đạo, bảo toàn năng lượng; hình số 8, tam giác Lagrange, tán xạ hỗn loạn, nhị phân thứ bậc, bài toán Pythagoras)
- `orbital_resonance` — Cộng hưởng quỹ đạo (bài toán 3 vật thể hạn chế: vành đai tiểu hành tinh dưới Mặt Trời và hành tinh kiểu Sao Mộc, cộng hưởng trung bình tạo khe Kirkwood, bẫy Trojan L4/L5, tán xạ hỗn loạn; khe Kirkwood, đám Trojan, Plutinos 3:2, vành đai trong, đĩa tán xạ)

### Chất lưu (10)
- `fluid` — Chất lưu Boltzmann mạng (D2Q9 LBM, va chạm BGK, vật cản bounce-back, nổi nhiệt)
- `sph` — Hạt lỏng SPH (nhân Poly6/Spiky, nhớt, lưới băm không gian)
- `vortex` — Động lực học xoáy điểm (lưỡng cực, đường Kármán, vòng xoáy, sáp nhập)
- `airfoil` — Dòng chảy cánh Joukowski (dòng thế bảo giác, tuần hoàn Kutta, trường áp suất)
- `shock_tube` — Ống sốc Euler 1D (thể tích hữu hạn HLL/Rusanov, Sod, Lax, sóng nổ)
- `ocean_wave` — Sóng biển phi tuyến (phổ JONSWAP, độ dốc sóng, tiêu tán khi vỡ)
- `porous_flow` — Dòng Darcy trong môi trường xốp (trường thấm, Poisson áp suất, vận chuyển chất đánh dấu)
- `kelvin_helmholtz` — Bất ổn định Kelvin–Helmholtz (lớp cắt xoáy điểm cuộn thành cuộn xoáy, sáp nhập xoáy)
- `rayleigh_benard` — Đối lưu nhiệt Rayleigh–Bénard (Boussinesq 2D lưới 96×64, xoáy–hàm dòng, số Rayleigh/Prandtl, dẫn nhiệt, cuộn đối lưu, chùm nhiệt)
- `rayleigh_taylor` — Bất ổn định Rayleigh–Taylor (bản cài đặt đầy đủ Wave 35: chất lưu nặng trên chất lưu nhẹ, xoáy–tỷ trọng 96×64, nổi theo `-g A ∂ρ/∂x`, nhớt/khuếch tán, nhiễu giao diện cosin, bong bóng và ngón tay; 5 preset single-mode, multi-mode, bubble & spike, weak gravity, turbulent; xem tỷ trọng, xoáy, tốc độ)

### Sóng (3)
- `wave` — Giao thoa sóng (phương trình sóng tắt dần 2D, khe đôi, phản xạ, nón Mach)
- `soliton` — Soliton KdV (split-step Fourier + RK4, va chạm đàn hồi hai soliton, kymograph)
- `sine_gordon` — Soliton Sine-Gordon (va chạm kink/antikink, breather, chuỗi con lắc, mạng fluxon)

### Hỗn loạn (7)
- `pendulum` — Con lắc kép hỗn loạn (RK4, vệt phát sáng, quần thể "ghost" nhạy điều kiện đầu)
- `lorenz` — Hấp dẫn lạ (Lorenz, Rössler, Aizawa, Thomas; chiếu phối cảnh 3D)
- `billiards` — Bi-a hỗn loạn (bàn Sinai, sân vận động Bunimovich, nấm, tam giác; mặt cắt Poincaré)
- `chaos_map` — Ánh xạ hỗn loạn & phân nhánh (logistic, lều, Hénon, chuẩn; sơ đồ phân nhánh, Lyapunov)
- `magnetic_pendulum` — Hỗn loạn con lắc từ (ba nam châm, bản đồ bồn hấp dẫn fractal)
- `chua_circuit` — Mạch Chua (RK4 mạch Chua với điốt tuyến tính từng đoạn; cuộn kép, cuộn đơn, tuần hoàn, phễu, hỗn loạn thay thế)
- `rossler_attractor` — Hấp dẫn Rössler (hệ RK4 `x' = −y − z`, `y' = x + a y`, `z' = b + z(x − c)`, 12 bước con, vệt 3D, tham số `a`/`b`/`c`; cổ điển, nhân đôi chu kỳ, phễu, dải Möbius, thưa; xem `z`)

### Mẫu hình & Hoa văn (6)
- `reaction` — Phản ứng - Khuếch tán (Gray-Scott, FitzHugh-Nagumo, Brusselator, Barkley; vẽ bằng chuột)
- `lenia` — Tự động thể liên tục Lenia (tích chập nhân vòng, hàm tăng trưởng Gaussian)
- `crystal_growth` — Mọc tinh thể nhánh cây (khuếch tán dị hướng giới hạn, supercooling, tạo mầm bằng click)
- `quasicrystal` — Quasicrystal & nhiễu xạ (chồng sóng phẳng tựa tuần hoàn n = 5, 7, 8, 10, 12; FFT 2D)
- `cahn_hilliard` — Phân tách pha Cahn-Hilliard (phân rã spinodal bậc bốn, thế hóa học, độ linh động)
- `phyllotaxis` — Sắp xếp lá góc vàng (xoắn ốc Vogel, góc phân kỳ 137.5078°, đường parastichy Fibonacci)

### Hóa học (1)
- `bz_reaction` — Phản ứng Belousov–Zhabotinsky (môi trường Oregonator dễ kích thích, sóng xoắn ốc, sóng đích, cuồng loạn)

### Điện từ & Từ học (5)
- `plasma` — Plasma hạt tích điện (đẩy Boris trong trường E/B: trôi ExB, gương từ, bẫy Penning)
- `electrostatic` — Tĩnh điện 2D (giải Poisson/Laplace bằng SOR, điện tích kéo được, vật dẫn nối đất)
- `em_wave` — Sóng điện từ Maxwell 1D (lưới Yee FDTD, biên Mur, phiến điện môi, khoang Fabry-Perot)
- `maxwell_2d` — Maxwell FDTD 2D (solver TMz lưới Yee 128×96, điện môi vật cản, biên tắt dần; nguồn CW/xung Gaussian, xem Ez/Hy/năng lượng; giao thoa khe đôi, thấu kính điện môi, ống dẫn sóng, tán xạ, khoang cộng hưởng)
- `spin_wave` — Sóng spin & magnon (chuỗi Heisenberg 1D, động lực học Landau-Lifshitz-Gilbert)

### Plasma (2)
- `mhd` — Thủy động lực học từ (MHD) (xoáy–hàm dòng + thế vectơ, Orszag-Tang, tái nối từ)
- `plasma_pic` — Plasma PIC (1D) (lưới 64 ô, gán điện tích CIC, đẩy leapfrog, Landau damping, hai dòng)

### Fractal (3)
- `fractal` — Khám phá Fractal (Mandelbrot, Julia, Burning Ship, Newton, Tricorn, Multibrot)
- `raymarch3d` — Fractal 3D dò tia hình cầu (Mandelbulb, Mandelbox, Menger, Gyroid, nút xuyến; đổ bóng mềm, AO)
- `mandelbulb` — Fractal Mandelbulb 3D (dò tia hình cầu qua lặp `z ← z^p + c` tọa độ cầu, bộ ước lượng khoảng cách DE, tô màu orbit-trap, chế độ shaded/orbit/depth; cổ điển, lập phương, chi tiết cao, cận cảnh, vệ tinh)

### Lượng tử (5)
- `quantum` — Gói sóng lượng tử (Schrödinger split-step Fourier 2D trên lưới 128×128)
- `hydrogen` — Quỹ đạo nguyên tử Hydro (hàm sóng ψ_nlm giải tích, n ≤ 4, đa thức Laguerre, cầu điều hòa)
- `gpe` — Ngưng tụ Bose–Einstein (Gross-Pitaevskii split-step Strang, mạng xoáy, soliton tối)
- `bloch` — Dao động Bloch (chuỗi liên kết chặt 1D, dao động Bloch, định xứ Wannier-Stark, xuyên hầm Landau-Zener)
- `quantum_walk` — Bước đi lượng tử rời rạc (lưới 1D 256 ô, toán tử coin `C(θ)` và dịch chuyển `S`, lan truyền ballistic σ ∝ t so với bước ngẫu nhiên cổ điển, khử kết hợp; Hadamard Ballistic, Grover Coin, Localized, Dephased, Wide Packet)

### Vật lý thống kê (10)
- `ising` — Mô hình Ising (Metropolis, kiểm bàn cờ, Kawasaki, cụm Wolff; quan sát trực tiếp)
- `sandpile` — Đống cát Abel (lật ngưỡng 4, theo dõi vết lở, tự tổ chức tới hạn, bảo toàn hạt)
- `galton` — Bàn Galton & Monte Carlo (mô phỏng phân phối nhị thức, đường chuẩn; Monte Carlo Pi, bước ngẫu nhiên)
- `hard_disks` — Động lực học phân tử đĩa cứng (va chạm đàn hồi, điều nhiệt rescaling, so sánh Maxwell-Boltzmann)
- `brownian` — Chuyển động Brown & Langevin (kéo, nhiễu nhiệt, bẫy quang, tự đẩy; MSD(t) so với 4Dt)
- `percolation` — Thấm & cụm liên kết (lưới 96×96, union-find, phát hiện cụm xuyên mạng, ngưỡng p_c ≈ 0.5927)
- `molecular_dynamics` — Động lực học phân tử Lennard-Jones (Velocity Verlet, cắt 2.5σ, điều nhiệt Berendsen/Langevin, g(r))
- `stochastic_resonance` — Cộng hưởng ngẫu nhiên (Langevin trong giếng đôi, lực tuần hoàn + nhiễu trắng, SNR theo nhiễu)
- `phonon_lattice` — Mạng phonon 2D (vuông/tam giác/honeycomb/lưỡng nguyên tử, gói sóng, tắm nhiệt Langevin)
- `ising_3d` — Mô hình Ising 3D (mạng lập phương 10×10×10, Metropolis Monte Carlo, từ hóa tự phát, vách miền, chuyển pha gần T_c ≈ 4.51 J)

### Cơ học (6)
- `cloth` — Vải lò xo - khối lượng (tích phân Verlet, ràng buộc cấu trúc/cắt/uốn, trọng lực, gió, xé, va chạm)
- `rigid_body` — Động lực học vật rắn (phương trình Euler RK4, hướng quaternion, lật Dzhanibekov)
- `elastic_beam` — Oằn dầm đàn hồi (elastica rời rạc, công xôn võng, oằn Euler, cầu võng, vòm bật)
- `double_pendulum` — Con lắc kép hỗn loạn (hai thanh cứng, phương trình Lagrange chính xác, lật vòng, vệt pha mờ dần)
- `coupled_pendulums` — Chuỗi con lắc ghép lò xo (tối đa 48 con lắc ghép lò xo yếu, bước symplectic Euler; mode chuẩn, truyền năng lượng phách, gói sóng tán sắc)
- `fpu_chain` — Chuỗi phi tuyến FPU (Fermi–Pasta–Ulam–Tsingou: lưới 128 khối lượng với lò xo bậc hai `α` và bậc bốn `β`, lan truyền năng lượng và tái hiện Fermi; Alpha FPU, Beta FPU, Localized Wavepacket, Thermalized Bath, Fermi Recurrence)

### Nổi lên / Emergence (3)
- `boids` — Đàn chim Boids (Flocking) (tách, thẳng hàng, kết tụ, bán kính nhìn, điểm hút/đẩy)
- `kuramoto` — Đồng bộ hóa Kuramoto (dao động pha ghép nối trên vòng tròn, tham số trật tự)
- `physarum` — Nấm nhầy Physarum (mô hình PTS một chế độ: 3 cảm biến, tiết pheromone, khuếch tán toroidal)

### Sinh học (2)
- `slime_mold` — Nấm nhầy Physarum polycephalum (lưới 160×120 toroidal, 4 chế độ hành vi, bảng màu `copper`)
- `turing` — Mẫu hình Turing (Gierer–Meinhardt phản ứng–khuếch tán 128×128, chất hoạt hóa a và chất ức chế h, vết đốm, sọc, mê lộ, lỗ đảo, tự nhân bản)

### Thần kinh học (2)
- `izhikevich_network` — Mạng nơ-ron xung Izhikevich (bản cài đặt đầy đủ Wave 35: 100 nơ-ron, synapse hưng phấn/ức chế, nhiễu và ghép nối toàn phần; xung đều, bùng nổ đồng bộ, bất đồng bộ, rung nhịp, xung nhanh)
- `fitzhugh_nagumo` — Môi trường dễ kích thích FitzHugh–Nagumo (mô hình màng thần kinh hai biến 96×96 tuần hoàn, điện thế hoạt động lan truyền, đuôi trơ và sóng xoắn ốc; xem màng v, hồi phục w hoặc cả hai)

### Quang học (2)
- `rayoptics` — Phòng thí nghiệm quang hình học (gương, thấu kính mỏng, khúc xạ Snell, lăng kính tán sắc, phản xạ toàn phần)
- `fourier_optics` — Quang học Fourier & nhiễu xạ (nhiễu xạ vô hướng FFT 64×64, khe đơn/đôi, đĩa Airy, lỗ lục giác, cách tử)

### Tăng trưởng (1)
- `dla` — Kết tụ giới hạn khuếch tán (DLA) (walker ngẫu nhiên, DLA hướng tâm, DLA cây, Eden, DLA có hướng)

### Hệ phức hợp (7)
- `traffic` — Giao thông ô tô (CA Nagel–Schreckenberg đa làn trên vành đai, xe tự hành, tắc nghẽn ma)
- `epidemic` — Mô phỏng dịch bệnh SIR không gian (SIR/SEIR ô bào; kéo trái lây nhiễm, kéo phải cách ly)
- `falling_sand` — Cát rơi tự động ô bào (bột và chất lỏng: cát, nước, lửa, hơi, cây mọc)
- `celauto` — Vườn tự động ô bào (Conway Life, HighLife, Brian's Brain, Rule 110, Wireworld, kiến Langton)
- `wildfire` — Lan truyền cháy rừng tự động ô bào (bản đồ độ cao 140×100, nhiên liệu, gió, than, đường cắt lửa)
- `hopfield` — Mạng Hopfield & trí nhớ liên tưởng (trọng số Hebb lưu mẫu pixel, cập nhật bất đồng bộ có nhiệt độ, năng lượng giảm dần, độ trùng khớp)
- `lotka_volterra` — Mô hình Lotka–Volterra (hệ ODE con mồi–vật săn RK4, quỹ đạo pha, chu kỳ dao động lệch pha; cổ điển, ổn định, tắt dần, bùng phát, thu hoạch)

### Địa vật lý (2)
- `erosion` — Xói mòn địa hình thủy lực (bản đồ độ cao fractal, giọt nước khắc và bồi lắng trầm tích)
- `seismic` — Sóng đàn hồi địa chấn 2D (lưới lệch FDTD P-SV, mặt tự do, vỏ phân lớp, khuếch đại lòng chảo)

### Âm học (1)
- `chladni` — Hình Chladni trên bản rung (mode riêng bản chữ nhật/tròn, chồng chập mode, cát lắng trên đường nút)

### Nhiệt động học (2)
- `heat_flow` — Truyền nhiệt (phương trình nhiệt 2D tường minh, biên Dirichlet/Neumann/tuần hoàn)
- `heat_engine` — Động cơ nhiệt (chu trình Carnot, Otto, Diesel, Stirling; giản đồ P-V, công, nhiệt, entropy)

### Thuyết tương đối (1)
- `relativity` — Hiệu ứng Doppler tương đối (mặt sóng tăng Lorentz, Doppler, quang sai, giãn thời gian, co độ dài, beaming)

Mô phỏng trường (`render_field`) ghi pixel RGBA vào `AetherEngine::pixel_buf` qua bảng màu khoa học. Mô phỏng DrawList (`render_drawlist`) phát mảng `f32` phẳng theo pixel màn hình: đoạn thẳng `[x1, y1, x2, y2, r, g, b, a]` và đường tròn `[x, y, radius, r, g, b, a]`. Mô phỏng cài cả hai cách sẽ vẽ ở chế độ trường khi `render_field` trả về `true`.

## Giao diện studio tiếng Việt

- **Ngôn ngữ mặc định là tiếng Việt (`vi`)**, với bố cục ba cột: cột trái chọn lĩnh vực và tìm kiếm mô phỏng, khung giữa là canvas cùng phương trình chủ đạo và dải chỉ số trực tiếp, cột phải là cấu hình mẫu, tham số, bảng màu, đo lường, sổ thí nghiệm, mô tả và bảng giải thích.
- **Chuyển đổi VI/EN**: nút `#lang-toggle-btn` ở thanh trên cùng hiển thị mã ngôn ngữ đích (`EN` khi đang ở tiếng Việt, `VI` khi đang ở tiếng Anh); phím tắt `L` cũng đổi ngôn ngữ. Lựa chọn lưu vào `localStorage` khóa `aether-lang`; tham số URL `?lang=vi` hoặc `?lang=en` được ưu tiên hơn giá trị đã lưu. Thuộc tính `document.documentElement.lang` luôn được cập nhật theo ngôn ngữ đang dùng.
- **Panel "Hiện tượng & Giải thích"** (`#explanation-panel`, `#sim-explanation`) nằm ở cột phải: giải thích cơ chế vật lý của hiện tượng đang quan sát và gợi ý thao tác cho từng mô phỏng, cập nhật khi đổi mô phỏng hoặc đổi ngôn ngữ, tách đoạn theo `\n\n` và dùng `aria-live="polite"`.
- **Dữ liệu dịch**: `web/i18n.js` gom `SIM_TRANSLATIONS` từ `web/i18n_sims_1.js` … `i18n_sims_6.js` và mục `SLIME_MOLD_I18N` nội tuyến; mỗi mục gồm `name_vi`, `category_vi`, `desc_vi`, `explain_vi`, `explain_en`, `controls_vi`, `options_vi`, `presets_vi`. Chuỗi giao diện nằm trong `web/i18n_ui.js` (`UI_STRINGS` cho `vi` và `en`, gồm `shortcuts` và `metrics`).
- **Khám phá & sắp xếp**: ô tìm kiếm (hỗ trợ cả tên tiếng Việt và tiếng Anh, phím `/`), gắn sao yêu thích, nhóm Gần đây, và danh sách theo từng lĩnh vực.
- **Đo lường & lịch sử chỉ số**: chỉ số trực tiếp, đồ thị telemetry, **biểu đồ lịch sử chỉ số** (`#metric-history-panel`) kèm **xuất CSV lịch sử** (`#metric-history-csv-btn`), sao chép CSV chỉ số, xuất PNG khung hình, ghi lại CSV theo thời gian.
- **Chia sẻ & bảng lệnh**: nút **chia sẻ liên kết** (`#share-link-btn`) sao chép URL đầy đủ kèm trạng thái hash; **bảng lệnh** (`Ctrl+K` hoặc nút `Lệnh`) tìm kiếm mô phỏng và chạy hành động nhanh.
- **Điều khiển**: trạng thái URL hash, ngẫu nhiên hóa hạt giống/tham số, đổi nhanh cấu hình mẫu.
- **Sổ thí nghiệm (Lab Notebook)**: lưu, khôi phục, xóa và xuất/nhập ảnh chụp tham số và chỉ số (`aether-notebook.json`), lưu trong `localStorage` (`aether-notebook-v1`, tối đa 40 ảnh chụp).
- **Hiển thị**: đổi theme tối / Archive Paper (`data-theme="paper"`, lưu `localStorage` khóa `aether-theme`), chỉ báo FPS, huy hiệu credit theo `/credit.json`, hộp thoại Trợ giúp & Phím tắt (`?`), cache ngoại tuyến qua `web/sw.js` (cache `aether-v19`), font tự lưu trữ.
- **Tương tác canvas**: kéo chuột gửi sự kiện con trỏ (phân biệt nút trái/phải) xuống engine; con lăn chuột gửi sự kiện wheel/thu phóng cho các mô phỏng hỗ trợ.

## Mô phỏng nấm nhầy *Physarum polycephalum* (`slime_mold`)

Mô phỏng `slime_mold` thuộc lĩnh vực Sinh học, dùng lưới toroidal `160 × 120` ô, bảng màu mặc định `copper`, với các trường vết (`trail`), thức ăn (`food`), chất xua (`repel`) và đàn tác nhân plasmodium. Tham số `behavior_mode` chọn một trong 4 chế độ:

1. **`foraging` — Mạng kiếm ăn (Jones 2010)**: mỗi tác nhân cảm nhận 3 điểm phía trước (thẳng, trái, phải) theo `sensor_angle_deg` và `sensor_offset`, bẻ hướng theo `turn_angle_deg`, tiết chất dẫn dụ (stigmergy); trường vết khuếch tán (`diffusion`) và phân rã (`decay`), làm nổi lên mạng mạch tự tổ chức nối các nguồn thức ăn.
2. **`maze` — Giải mê cung (Tero–Nakagaki)**: mạng dòng thích nghi theo Poiseuille `Q = (D/L)Δp` và bảo toàn Kirchhoff; độ dẫn cập nhật `dD/dt = |Q|^γ − μD` với `flow_gamma` (γ) và `mortality` (μ). Mê cung `48 × 32` sinh bằng DFS có braid, nguồn `(1,1)` và điểm hút `(45,29)`; đường ngắn nhất được củng cố, ngõ cụt teo dần.
3. **`streaming` — Dòng chảy con thoi**: mạng `16 × 12` (192 nút, 356 cạnh), nguồn áp dao động kiểu actomyosin, đồng bộ pha Kuramoto giữa các đoạn mạch và thích nghi bán kính theo ứng suất cắt; theo dõi `Mean Flow` và `Sync Order`.
4. **`memory` — Trí nhớ & quen hóa**: tái hiện quen hóa với rào cản `repel` lặp lại (giảm dần phản ứng né tránh), phục hồi tự phát khi ngừng kích thích, và dự đoán nhịp kích thích đều theo `stimulus_period`; theo dõi `Habituation` và `Anticipation`.

- **Năm cấu hình mẫu**: `foraging_network` (Mạng kiếm ăn), `chemotaxis` (Hóa hướng động & Né tránh), `maze` (Đường ngắn nhất trong mê cung), `shuttle` (Dòng chảy con thoi), `habituation` (Quen hóa & Trí nhớ).
- **Tương tác chuột**: giữ chuột trái để thả thức ăn (`food`, bán kính 8 ô, biên độ 1.0); giữ chuột phải để vẽ vùng muối/chất xua (`repel`, bán kính 8 ô, biên độ 1.0). Hai chế độ `maze` và `streaming` không nhận tác động chuột.
- **Chỉ số chính**: `Trail Mass`, `Food Reached`, `Active Veins`, `Path Length`, `Mean Flow`, `Sync Order`, `Habituation`, `Anticipation`, `Mode`, `Steps`.
- **Tham số tiêu biểu**: `agents` (500–8000, mặc định 3500), `sensor_angle_deg` (22.5°), `sensor_offset` (9), `turn_angle_deg` (45°), `decay` (0.04), `diffusion` (0.35), `flow_gamma` (1.8), `mortality` (0.35), `stimulus_period` (30), `time_scale` (1.0), `seed` (1337).

## Cài đặt & build

Yêu cầu: Rust toolchain (Cargo), target `wasm32-unknown-unknown`, Node 22+ cho kiểm thử ESM và PowerShell cho các script trong `tools/`. Trên Windows, thêm Cargo vào `PATH` nếu cần:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
rustup target add wasm32-unknown-unknown
```

Các lệnh thường dùng:

```powershell
# Chạy toàn bộ kiểm thử Rust (unit + integration)
cargo test --workspace

# Build engine WASM và sao chép sang web/aether_core.wasm
powershell -NoProfile -File tools/build-wasm.ps1

# Kiểm tra C ABI của WASM và smoke-test mọi mô phỏng (Node 22+)
node tests/wasm_abi.mjs

# Build CLI và server bản release
cargo build --release -p aether-cli -p aether-server

# Khởi động studio cục bộ (mặc định cổng 4173, thư mục web/)
.\target\release\aether-server.exe 4173 web

# Smoke-test giao diện trình duyệt (cần server đang chạy ở cổng 4173)
node tests/ui_e2e.mjs

# Chạy toàn bộ chuỗi kiểm tra cục bộ (thêm -Ui để chạy kiểm thử giao diện)
powershell -NoProfile -File tools/check-all.ps1
powershell -NoProfile -File tools/check-all.ps1 -Ui
```

Sau khi chạy server, mở `http://127.0.0.1:4173/`.

`tools/build-wasm.ps1` thêm Cargo vào `PATH`, build `aether-wasm` bản release cho `wasm32-unknown-unknown` rồi sao chép `target\wasm32-unknown-unknown\release\aether_wasm.wasm` thành `web\aether_core.wasm`. Client web tải `./aether_core.wasm` và khởi tạo trực tiếp bằng `WebAssembly.instantiate(bytes, {})`; JavaScript đọc bộ đệm qua cặp con trỏ/độ dài và tạo lại view typed-array sau mỗi lần gọi vì `wasm.memory.buffer` có thể tách khi Rust mở rộng bộ nhớ.

## CLI (`aether-cli`)

```powershell
# Liệt kê ID, lĩnh vực, tên và số preset của mọi mô phỏng
.\target\release\aether-cli.exe list

# In JSON metadata toàn bộ mô phỏng (tham số, preset, phương trình, bảng màu)
.\target\release\aether-cli.exe meta

# Chạy một mô phỏng headless: 800x600, seed 1337, dt = 1/60
.\target\release\aether-cli.exe run nbody 120 figure_eight

# Benchmark mọi mô phỏng ở 640x480, seed 1337 (mặc định 60 bước)
.\target\release\aether-cli.exe bench 60

# Bộ đo lặp nhiều lần: min / median / mean msPerStep, renderMs, kích thước bộ đệm
.\target\release\aether-cli.exe bench-suite 60

# Nghiên cứu hội tụ số: bậc RK4, trôi Velocity Verlet, co giãn FFT, trôi hình số 8
.\target\release\aether-cli.exe convergence

# Chạy mọi mô phỏng theo preset, thu chỉ số và thời gian (tùy chọn ghi JSON)
.\target\release\aether-cli.exe report bench_report.json

# Smoke-check tạo/đặt lại/bước/kết xuất/chỉ số hữu hạn cho toàn bộ mô phỏng
.\target\release\aether-cli.exe check-all
.\target\release\aether-cli.exe validate

# Stress-test tham số ngẫu nhiên và con trỏ có seed trên mọi mô phỏng
.\target\release\aether-cli.exe fuzz 8

# Xuất gallery 480x360, 45 bước (PPM cho mô phỏng trường, JSON cho DrawList, index.html)
.\target\release\aether-cli.exe gallery gallery

# Xuất một khung mô phỏng trường ra PPM nhị phân (P6)
.\target\release\aether-cli.exe render fluid 120 fluid.ppm
.\target\release\aether-cli.exe render quantum 60 quantum.ppm double_slit 320 240 cyanotype

# In chỉ số một mô phỏng dưới dạng CSV hoặc JSON
.\target\release\aether-cli.exe metrics slime_mold --steps 200 --preset maze --format json
```

`check-all` chạy 15 khung ở 480×360, còn `validate` chạy 20 khung ở 320×240; cả hai kiểm tra bộ đệm và tính hữu hạn của chỉ số, trả mã thoát khác 0 khi lỗi (giống `fuzz`). `report` chạy 30 bước ở 640×480 với preset đầu tiên của mỗi mô phỏng. Lệnh `render` từ chối mô phỏng DrawList vì không tạo bộ đệm pixel RGBA. Xem thêm phương pháp luận tại `docs/benchmarks.md` và giới hạn hiệu năng tại `docs/performance.md`.

## Kiểm thử

- **`cargo test --workspace`** — Kiểm thử unit và tích hợp Rust: bất biến vật lý, bảo toàn, tính tất định, preset và kết xuất trên các mô phỏng đã cài đặt.
- **`node tests/wasm_abi.mjs`** — Kiểm tra độc lập bằng Node 22+ cho `web/aether_core.wasm`: hàm ABI được xuất, biên bộ đệm nháp, JSON metadata, gọi tham số/preset/con trỏ, bộ đệm trường và DrawList, JSON chỉ số, và view bộ nhớ mới sau khi bộ nhớ phát triển.
- **`node tests/i18n_check.mjs`** — Kiểm tra độ phủ bản địa hóa: WASM có tối thiểu 83 mô phỏng và đủ các ID bắt buộc (`slime_mold`, `double_pendulum`, `bz_reaction`, `kelvin_helmholtz`, `turing`, `hopfield`, `rayleigh_benard`, `ising_3d`); mỗi mô phỏng có `name_vi`, `category_vi`, `desc_vi`, `explain_vi` (≥ 100 ký tự), `explain_en` (≥ 50 ký tự), nhãn `controls_vi`, `presets_vi` và `options_vi` cho mọi hộp chọn; `slime_mold` nhắc đủ thuật ngữ cốt lõi; `UI_STRINGS` có cùng khóa ở `en`/`vi`, đủ 12 hành động phím tắt và nội suy `creditRemaining` đúng; mọi mô phỏng có giải thích tiếng Việt khác rỗng.
- **`node tests/ui_e2e.mjs`** — Smoke-test trình duyệt qua dev-browser với `http://127.0.0.1:4173/`: khởi động ứng dụng, danh sách mô phỏng, điều khiển phát/xuất/ngẫu nhiên, chuyển ngôn ngữ và lỗi console/trang. Yêu cầu `aether-server` đang phục vụ `web/` ở cổng 4173.
- **`tools/check-all.ps1`** — Chạy chuỗi `cargo test --workspace`, build WASM, `node tests/wasm_abi.mjs`, build release; cờ `-SkipRelease` bỏ bước release, `-Ui` bật thêm kiểm thử giao diện.

## Cấu trúc thư mục

```text
.
├── Cargo.toml
├── CHANGELOG.md
├── README.md
├── README.vi.md
├── crates/
│   ├── aether-core/        # Engine Rust thuần: math, engine contracts, 89 mô phỏng, test
│   ├── aether-wasm/        # Wrapper C ABI cho wasm32-unknown-unknown
│   ├── aether-cli/         # CLI native: list, meta, run, bench, bench-suite, convergence,
│   │                       #   report, check-all, validate, fuzz, gallery, render, metrics
│   └── aether-server/      # HTTP server không phụ thuộc cho web/ và /credit.json
├── web/                    # Studio trình duyệt: index.html, app.js, styles.css, sw.js,
│                           #   i18n.js, i18n_ui.js, i18n_sims_1..6.js, fonts, aether_core.wasm
├── tests/
│   ├── wasm_abi.mjs        # Kiểm tra WASM ABI và smoke-test (Node 22+)
│   ├── i18n_check.mjs      # Kiểm tra độ phủ tiếng Việt / song ngữ
│   └── ui_e2e.mjs          # Smoke-test giao diện trình duyệt
├── tools/
│   ├── build-wasm.ps1      # Build WASM release và chép sang web/aether_core.wasm
│   ├── check-all.ps1       # Chuỗi kiểm tra cục bộ (tùy chọn -Ui, -SkipRelease)
│   └── credit_watch.ps1    # Giám sát sổ credit Delify
├── docs/
│   ├── huong-dan-vi.md     # Hướng dẫn sử dụng Aether bằng tiếng Việt
│   ├── slime-mold-vi.md    # Tài liệu lý thuyết nấm nhầy (tiếng Việt)
│   ├── slime-mold-lab-vi.md # 5 bài thực hành nấm nhầy (tiếng Việt)
│   ├── slime-mold-math-notes.md # Ghi chú toán học mô hình nấm nhầy
│   ├── experiments-vi.md   # Thí nghiệm dẫn dắt và thử thách (tiếng Việt)
│   ├── sims-vi/            # Tài liệu chi tiết từng mô phỏng (tiếng Việt)
│   ├── thuat-ngu-vi.md     # Bảng thuật ngữ vật lý, toán học và Aether (tiếng Việt)
│   ├── faq-vi.md           # Câu hỏi thường gặp về Aether (tiếng Việt)
│   ├── localization.md     # Hệ thống đa ngôn ngữ VI/EN
│   ├── architecture.md     # Trait Simulation, chế độ kết xuất, WASM ABI
│   ├── physics.md          # Phương trình chủ đạo và bất biến theo mô phỏng
│   ├── user-guide.md       # Bố cục studio, phím tắt, ví dụ CLI
│   ├── benchmarks.md       # Phương pháp đo thời gian và bảo toàn
│   ├── performance.md      # Kiến trúc hiệu năng, giới hạn phân giải, hồ sơ
│   ├── design.md           # Hệ thống thị giác, token, typography, accessibility
│   ├── experiments.md      # Thí nghiệm dẫn dắt và thử thách
│   ├── simulations.md      # Tham số, preset, chỉ số chi tiết
│   └── simulations-extended.md # Tham chiếu mở rộng
└── .audit/                 # credit_latest.json và credit_history.tsv được sinh ra
```

## Tài liệu

### Học & khám phá (VI / EN)
- [docs/huong-dan-vi.md](docs/huong-dan-vi.md) · [docs/user-guide.md](docs/user-guide.md) — hướng dẫn sử dụng studio, đổi ngôn ngữ VI/EN (nút thanh trên cùng hoặc phím tắt `L`), phím tắt và CLI.
- [docs/tutorials-vi/](docs/tutorials-vi/) · [docs/tutorials-en/](docs/tutorials-en/) — hướng dẫn nhập môn theo chủ đề.
- [docs/bai-tap-vi/](docs/bai-tap-vi/) · [docs/exercises-en/](docs/exercises-en/) — bộ bài tập thực hành theo lĩnh vực.
- [docs/sims-vi/](docs/sims-vi/) · [docs/sims-en/](docs/sims-en/) — tham chiếu chi tiết từng mô phỏng (đủ 89 mô phỏng: phương trình, tham số, preset, chỉ số, giải thích hiện tượng).
- [docs/chuyen-sau/](docs/chuyen-sau/) — chuyên đề chuyên sâu vật lý tính toán.
- [docs/so-sanh/](docs/so-sanh/) — bảng so sánh các mô phỏng.
- [docs/experiments-vi.md](docs/experiments-vi.md) · [docs/experiments.md](docs/experiments.md) — thí nghiệm dẫn dắt và thử thách.
- [docs/tai-lieu-tham-khao.md](docs/tai-lieu-tham-khao.md) · [docs/references.md](docs/references.md) — tài liệu tham khảo có chú giải.

### Giảng dạy & đánh giá (VI / EN)
- [docs/giao-an-giang-day-vi.md](docs/giao-an-giang-day-vi.md) · [docs/teaching-guide.md](docs/teaching-guide.md) — giáo án giảng dạy thực hành.
- [docs/so-tay-thi-nghiem-vi.md](docs/so-tay-thi-nghiem-vi.md) · [docs/lab-workbook.md](docs/lab-workbook.md) — sổ tay thí nghiệm.
- [docs/de-thi-mau-vi.md](docs/de-thi-mau-vi.md) · [docs/sample-exams.md](docs/sample-exams.md) — hai đề thi mẫu.
- [docs/lo-trinh-hoc-tap-vi.md](docs/lo-trinh-hoc-tap-vi.md) · [docs/curriculum.md](docs/curriculum.md) — lộ trình tự học 8 tuần.

### Tra cứu & hướng dẫn kỹ thuật (VI / EN)
- [docs/cheatsheet-vi.md](docs/cheatsheet-vi.md) · [docs/cheatsheet.md](docs/cheatsheet.md) — bảng tra nhanh (cheatsheet).
- [docs/faq-vi.md](docs/faq-vi.md) · [docs/faq.md](docs/faq.md) — câu hỏi thường gặp về Aether.
- [docs/thuat-ngu-vi.md](docs/thuat-ngu-vi.md) · [docs/glossary.md](docs/glossary.md) — bảng thuật ngữ vật lý, toán học và lập trình Aether.
- [docs/phuong-phap-so-vi.md](docs/phuong-phap-so-vi.md) · [docs/numerical-methods.md](docs/numerical-methods.md) — khảo sát phương pháp số trong Aether.
- [docs/code-tour-vi.md](docs/code-tour-vi.md) · [docs/code-tour.md](docs/code-tour.md) — hướng dẫn khảo sát mã nguồn Rust và web.
- [docs/wasm-internals-vi.md](docs/wasm-internals-vi.md) · [docs/wasm-internals.md](docs/wasm-internals.md) · [docs/wasm-abi.md](docs/wasm-abi.md) — cấu trúc bên trong WASM, C ABI và cách build.
- [docs/cli-server-guide.md](docs/cli-server-guide.md) · [docs/cli.md](docs/cli.md) — hướng dẫn thực hành CLI và server cục bộ.
- [docs/testing.md](docs/testing.md) — kiểm thử Rust, WASM ABI, i18n và giao diện trình duyệt.
- [docs/benchmarks.md](docs/benchmarks.md) · [docs/benchmark-report-vi.md](docs/benchmark-report-vi.md) · [docs/benchmark-report.md](docs/benchmark-report.md) — phương pháp benchmark và báo cáo hiệu năng kiến trúc.
- [docs/performance.md](docs/performance.md) — kiến trúc hiệu năng, giới hạn phân giải, hồ sơ và giới hạn đã biết.
- [docs/khac-phuc-su-co-vi.md](docs/khac-phuc-su-co-vi.md) — khắc phục sự cố Aether Studio.
- [docs/dong-gop-vi.md](docs/dong-gop-vi.md) · [docs/contributing.md](docs/contributing.md) — hướng dẫn đóng góp cho Aether.

### Kiến trúc, mô phỏng & nấm nhầy
- [docs/architecture.md](docs/architecture.md) — trait `Simulation`, chế độ kết xuất, WASM ABI.
- [docs/physics.md](docs/physics.md) — phương trình chủ đạo và bất biến theo mô phỏng.
- [docs/simulations.md](docs/simulations.md) · [docs/simulations-extended.md](docs/simulations-extended.md) — tham chiếu mở rộng về từng mô phỏng.
- [docs/design.md](docs/design.md) · [docs/visual-design.md](docs/visual-design.md) — hệ thống thị giác, token, typography, accessibility.
- [docs/i18n-vi.md](docs/i18n-vi.md) · [docs/localization.md](docs/localization.md) — hệ thống đa ngôn ngữ VI/EN và phím tắt `L` đổi ngôn ngữ.
- [docs/slime-mold-vi.md](docs/slime-mold-vi.md) · [docs/slime-mold.md](docs/slime-mold.md) — cơ sở sinh học, ba mô hình toán học (Jones 2010, Tero–Nakagaki, shuttle streaming), bảng tham số, chỉ số và tài liệu tham khảo.
- [docs/slime-mold-lab-vi.md](docs/slime-mold-lab-vi.md) · [docs/slime-mold-lab.md](docs/slime-mold-lab.md) — 5 bài thực hành trên giao diện Aether kèm giả thuyết, bảng dữ liệu và câu hỏi thảo luận.
- [docs/slime-mold-faq-vi.md](docs/slime-mold-faq-vi.md) · [docs/slime-mold-faq.md](docs/slime-mold-faq.md) — câu hỏi thường gặp về mô phỏng nấm nhầy.
- [docs/slime-mold-math-notes.md](docs/slime-mold-math-notes.md) — ghi chú toán học chi tiết về các mô hình nấm nhầy (Wave 21/22).
- [CHANGELOG.md](CHANGELOG.md) — lịch sử phiên bản và các giai đoạn phát triển.

## Phím tắt

Phím tắt bị bỏ qua khi đang gõ trong ô nhập liệu (`input`, `select`, `textarea`) hoặc khi giữ phím điều hợp (`Ctrl` / `Meta` / `Alt`).

| Phím | Chức năng |
|---|---|
| `Space` | Chạy / tạm dừng mô phỏng |
| `R` | Đặt lại mô phỏng |
| `.` | Tiến một khung (single step) |
| `F` | Bật / tắt toàn màn hình khung mô phỏng |
| `T` | Đổi giao diện (nền tối / nền giấy) |
| `S` | Bật / tắt yêu thích mô phỏng hiện tại |
| `1`–`9` | Chọn nhanh mô phỏng theo thứ tự trong danh sách đăng ký |
| `[` / `]` | Chuyển sang cấu hình mẫu trước / sau |
| `/` | Đưa con trỏ vào ô tìm kiếm mô phỏng |
| `P` | Chuyển sang bảng màu trường tiếp theo |
| `L` | Đổi ngôn ngữ giao diện VI / EN |
| `?` | Mở / đóng hộp thoại Trợ giúp & Phím tắt |
| `Esc` | Đóng hộp thoại trợ giúp |
