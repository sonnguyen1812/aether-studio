# So sánh các mô phỏng Aether (Tiếng Việt)

Bộ tài liệu đối chiếu các mô phỏng trong **Aether** (studio vật lý tính toán viết bằng Rust và biên dịch sang WebAssembly) theo nhóm lĩnh vực. Toàn bộ phương pháp số, tham số, preset và chỉ số đo được trích trực tiếp từ mã nguồn Rust (`META`, `CONTROLS`, `PRESETS`, `step`, `metrics` trong `crates/aether-core/src/sims/`), không thêm chỉ số ngoài mã.

Thư mục này gồm **5 tài liệu so sánh**: **4 tài liệu theo nhóm lĩnh vực** bao phủ đầy đủ **82 mô phỏng** (không trùng lặp) được phân loại và đối chiếu theo góc nhìn vật lý và phương pháp số, cùng **1 tài liệu tóm tắt bổ sung** cho 7 mô phỏng mới được thêm gần đây (cả 7 mô phỏng này đã được tích hợp vào các bảng của 4 tài liệu nhóm).

## Tổng quan theo nhóm mô phỏng

| Nhóm mô phỏng | Số lượng | Tệp |
|---|---:|---|
| Cơ học & Hỗn loạn | 15 | [`co-hoc-hon-loan-vi.md`](./co-hoc-hon-loan-vi.md) |
| Sóng & Lượng tử | 17 | [`song-luong-tu-vi.md`](./song-luong-tu-vi.md) |
| Chất lỏng – Điện tử – Plasma | 14 | [`chat-long-dien-tu-vi.md`](./chat-long-dien-tu-vi.md) |
| Thống kê – Sinh học – Thiên văn – Fractal | 36 | [`thong-ke-sinh-hoc-thien-van-vi.md`](./thong-ke-sinh-hoc-thien-van-vi.md) |
| **Tổng cộng (không trùng lặp)** | **82** | 4 tài liệu nhóm |
| Bảy mô phỏng mới (tóm tắt bổ sung, đã nằm trong 4 nhóm trên) | 7 | [`mo-phong-moi-vi.md`](./mo-phong-moi-vi.md) |

## Chi tiết từng tài liệu

### 1. [Cơ học & Hỗn loạn](./co-hoc-hon-loan-vi.md) — 15 mô phỏng

So sánh 15 mô phỏng thuộc các danh mục `Chaos` (7), `Mechanics` (6), `Gravity` (1) và `Statistical` (1): `pendulum`, `double_pendulum`, `coupled_pendulums`, `magnetic_pendulum`, `cloth`, `elastic_beam`, `rigid_body`, `billiards`, `galton`, `three_body`, `fpu_chain`, `lorenz`, `rossler_attractor`, `chua_circuit`, `chaos_map`.

- **Nội dung chính:** ma trận phương pháp tích phân (RK4, Velocity-Verlet, Verlet kèm ràng buộc, phản xạ hình học, ánh xạ rời rạc, Monte Carlo có seed), bảo toàn năng lượng và chuẩn hóa quaternion, cơ chế đo số mũ Lyapunov (ghost, quỹ đạo bóng, cặp orbit tái chuẩn hóa, vector tiếp tuyến Jacobian), mặt cắt Poincaré, tương tác con trỏ và thứ tự học gợi ý.

### 2. [Sóng & Lượng tử](./song-luong-tu-vi.md) — 17 mô phỏng

Đối chiếu 17 mô phỏng thuộc nhóm sóng, điện từ, địa chấn, quang học, lượng tử, từ học và bán tinh thể: `wave`, `soliton`, `em_wave`, `maxwell_2d`, `ocean_wave`, `chladni`, `fourier_optics`, `rayoptics`, `sine_gordon`, `seismic`, `quantum`, `quantum_walk`, `hydrogen`, `bloch`, `gpe`, `spin_wave`, `quasicrystal`.

- **Nội dung chính:** so sánh sóng cổ điển với sóng lượng tử, hệ tuyến tính với phi tuyến, split-step Fourier với FDTD/sai phân hữu hạn, bộ tích phân bảo toàn cấu trúc với mô hình giải tích/bán tĩnh, cùng bảng phương trình chủ đạo, kích thước lưới và biên hiển thị.

### 3. [Chất lỏng – Điện tử – Plasma](./chat-long-dien-tu-vi.md) — 14 mô phỏng

Ma trận so sánh 14 mô phỏng thuộc `Fluid` (8), `Thermodynamics` (2), `Electromagnetism` (2) và `Plasma` (2): `fluid`, `sph`, `rayleigh_benard`, `kelvin_helmholtz`, `rayleigh_taylor`, `airfoil`, `porous_flow`, `shock_tube`, `heat_flow`, `heat_engine`, `electrostatic`, `plasma`, `plasma_pic`, `mhd`.

- **Nội dung chính:** dòng không nén so với nén được (`shock_tube`), biểu diễn hạt so với lưới (Eulerian/Lagrangian), bốn cấp độ mô tả điện từ–plasma (tĩnh điện → hạt thử → PIC 1D tự hợp → MHD 2D), bộ giải SOR/FFT/HLL/Boris/leapfrog và ghi chú chọn mô phỏng theo mục tiêu.

### 4. [Thống kê – Sinh học – Thiên văn – Fractal](./thong-ke-sinh-hoc-thien-van-vi.md) — 36 mô phỏng

Tổng hợp 36 mô phỏng chia thành 5 phần:

- **Vật lý thống kê & hệ nhiều hạt (7):** `ising`, `ising_3d`, `sandpile`, `percolation`, `hard_disks`, `brownian`, `molecular_dynamics`.
- **Phản ứng–khuếch tán, tăng trưởng & tự tổ chức (7):** `cahn_hilliard`, `crystal_growth`, `reaction`, `bz_reaction`, `turing`, `lenia`, `phyllotaxis`.
- **Sinh học, tập thể & hệ phức hợp (12):** `slime_mold`, `physarum`, `boids`, `epidemic`, `wildfire`, `celauto`, `hopfield`, `lotka_volterra`, `izhikevich_network`, `fitzhugh_nagumo`, `traffic`, `kuramoto`.
- **Thiên văn, hấp dẫn & tương đối (8):** `nbody`, `orbital3d`, `orbital_resonance`, `spiral_galaxy`, `blackhole`, `precession`, `grav_wave`, `relativity`.
- **Fractal (2):** `fractal`, `mandelbulb`.

- **Nội dung chính:** đối chiếu các cặp mô hình cùng hiện tượng nhưng khác cấp độ mô tả (`ising` vs `ising_3d`, `slime_mold` vs `physarum`, `nbody` vs `orbital3d` vs `orbital_resonance`, `fractal` vs `mandelbulb`) và đề xuất thứ tự học theo từng nhóm.

### 5. [Bảy mô phỏng mới — bảng so sánh và ghi chú](./mo-phong-moi-vi.md) — 7 mô phỏng (bổ sung cho 4 tài liệu nhóm)

Tóm tắt 7 mô phỏng bổ sung cho Aether (`fpu_chain`, `quantum_walk`, `maxwell_2d`, `orbital_resonance`, `rayleigh_taylor`, `izhikevich_network`, `slime_mold`) — đều đã có mặt trong các bảng của 4 tài liệu nhóm ở trên.

- **Nội dung chính:** bảng so sánh tổng hợp theo nhóm, phương pháp số, điều khiển chính, 5 preset, chỉ số chính + phụ và chế độ hiển thị; ghi chú tương tác chuột từng mô phỏng; liên hệ với các mô phỏng hiện có (`maxwell_2d` vs `em_wave`, `rayleigh_taylor` vs `rayleigh_benard`, `quantum_walk` vs `quantum`, `fpu_chain` vs `wave`/`soliton`, `orbital_resonance`, `izhikevich_network`, `slime_mold`) cùng lộ trình học gợi ý 6 bước.

## Tài liệu liên quan

- [Hướng dẫn sử dụng Aether (Tiếng Việt)](../huong-dan-vi.md) — hướng dẫn giao diện, điều khiển, phím tắt và phần chơi chi tiết cho mô phỏng `slime_mold`.
- [Aether Simulations Reference](../simulations.md) — tài liệu tham chiếu đầy đủ phương trình, phương pháp số, điều khiển, preset và chỉ số đo của các mô phỏng (phần mở rộng xem thêm [`simulations-extended.md`](../simulations-extended.md)).
- [Chuyên đề chuyên sâu Vật lý Tính toán](../chuyen-sau/README.md) — các bài lý thuyết nền tảng, thuật toán số và thực nghiệm tái tạo được gắn với preset và chỉ số trong ứng dụng.

## Quy ước đọc tài liệu

- Cột `id` (hoặc tên trong ngoặc) là khóa mô phỏng trong mã nguồn, dùng cho CLI, API và preset.
- Phạm vi tham số phản ánh thanh trượt trong `CONTROLS`; `set_param` ở một số mô phỏng có thể kẹp giá trị rộng hoặc hẹp hơn.
- Chỉ số in đậm ở cột chỉ số đo tương ứng `primary_metric()` dùng cho biểu đồ và so sánh nhanh; các chỉ số còn lại nằm trong `metrics()`.
- Đơn vị đo có thể là đơn vị nội tại của miền tính, đơn vị SI (`m`, `s`, `eV`, `a₀`) hoặc pixel (`px`) tùy mô phỏng; đại lượng không thứ nguyên thường được ghi bằng `—` hoặc không kèm đơn vị.
