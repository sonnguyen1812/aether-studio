# Bản đồ khái niệm các mô phỏng Aether

Bản đồ này nối toàn bộ **89 mô phỏng** trong danh mục Aether theo **ý tưởng vật lý và toán học dùng chung** (sóng, phi tuyến, bảo toàn, trường, thống kê, nổi sinh, mạng lưới và bộ tích phân số) thay vì chỉ theo nhóm giao diện. Nguồn tham chiếu chính là [`simulations.md`](./simulations.md) (20 mô phỏng mô tả chi tiết, 69 mô phỏng còn lại trong [`simulations-extended.md`](./simulations-extended.md)) và 5 tài liệu đối chiếu tại [`so-sanh/README.md`](./so-sanh/README.md) (82 mã mô phỏng liệt kê không trùng lặp, gồm cả 7 mô phỏng mới trong [`mo-phong-moi-vi.md`](./so-sanh/mo-phong-moi-vi.md)).

## Cây khái niệm tổng quan

```text
Aether (89 mô phỏng) — giao nhau qua PDE, bảo toàn, trường & bộ tích phân
├── 1. Sóng & PDE ────────────── wave, maxwell_2d, em_wave, ocean_wave, seismic, grav_wave
│                                 soliton, sine_gordon, gpe, chladni, elastic_beam, spin_wave
├── 2. Phi tuyến & hỗn loạn ──── pendulum, double_pendulum, coupled_pendulums, magnetic_pendulum
│                                 lorenz, rossler_attractor, chua_circuit, chaos_map, fractal, mandelbulb
├── 3. Định luật bảo toàn ────── nbody, orbital3d, three_body, cloth, rigid_body, sandpile, shock_tube
├── 4. Trường & thế năng ─────── electrostatic, plasma, plasma_pic, mhd, hydrogen, bloch
│                                 blackhole, relativity, spiral_galaxy, precession
├── 5. Thống kê & chuyển pha ─── ising, ising_3d, percolation, galton, hard_disks, brownian
│                                 molecular_dynamics, sph, cahn_hilliard, crystal_growth, rayleigh_benard
├── 6. Phản ứng–khuếch tán & nổi sinh ─ reaction, turing, bz_reaction, fitzhugh_nagumo, lenia, celauto
├── 7. Mạng lưới & tác tử ────── kuramoto, hopfield, izhikevich_network, lotka_volterra, boids
│                                 slime_mold, physarum, epidemic, wildfire, traffic, phyllotaxis
└── 8. Bộ tích phân số ───────── symplectic, RK4, split-step FFT, Boris/PIC, PBD, FDTD, Metropolis, Abelian
```

## 1. Sóng & Phương trình đạo hàm riêng

- **Sóng cổ điển & giao thoa:** [`wave`](./simulations.md) (sóng vô hướng 2D tắt dần, Laplacian 5 điểm, CFL ≤ 0.45), [`maxwell_2d`](./simulations.md) (FDTD Yee 2D TMz cho `Ez, Hx, Hy`), [`em_wave`](./so-sanh/song-luong-tu-vi.md), [`ocean_wave`](./so-sanh/song-luong-tu-vi.md), [`seismic`](./so-sanh/song-luong-tu-vi.md), [`grav_wave`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md).
- **Sóng phi tuyến & soliton:** [`soliton`](./so-sanh/song-luong-tu-vi.md), [`sine_gordon`](./so-sanh/song-luong-tu-vi.md), [`gpe`](./so-sanh/song-luong-tu-vi.md) (phương trình Gross–Pitaevskii), [`shock_tube`](./so-sanh/chat-long-dien-tu-vi.md) (sóng xung kích nén được).
- **Sóng đàn hồi, spin & tinh thể:** [`chladni`](./so-sanh/song-luong-tu-vi.md), [`elastic_beam`](./so-sanh/co-hoc-hon-loan-vi.md), [`spin_wave`](./so-sanh/song-luong-tu-vi.md), [`quasicrystal`](./so-sanh/song-luong-tu-vi.md).
- **Sóng lượng tử & quang học:** [`quantum`](./simulations.md) (Schrödinger 2D, split-step Fourier bảo toàn chuẩn), [`quantum_walk`](./simulations.md) (bước đi lượng tử 256 vị trí), [`fourier_optics`](./so-sanh/song-luong-tu-vi.md), [`rayoptics`](./so-sanh/song-luong-tu-vi.md), [`airfoil`](./so-sanh/chat-long-dien-tu-vi.md).

## 2. Động lực phi tuyến & Hỗn loạn

- **Con lắc & cơ hệ nhiều khớp:** [`pendulum`](./simulations.md) (RK4 con lắc kép, đo phân kỳ và Lyapunov bằng ghost), [`double_pendulum`](./simulations.md) (explicit midpoint 8 bước con), [`coupled_pendulums`](./simulations.md) (Euler đối xứng), [`magnetic_pendulum`](./so-sanh/co-hoc-hon-loan-vi.md).
- **Hệ hấp dẫn 3D & mạch phi tuyến:** [`lorenz`](./simulations.md) (RK4 kèm vector tiếp tuyến Jacobian cho số mũ Lyapunov), [`rossler_attractor`](./simulations.md), [`chua_circuit`](./simulations.md), [`chaos_map`](./so-sanh/co-hoc-hon-loan-vi.md).
- **Tập fractal & ánh xạ lặp:** [`fractal`](./simulations.md) (Mandelbrot, Julia, Burning Ship, Newton), [`mandelbulb`](./simulations.md) (raymarching distance-estimator 3D).
- **Hồi quy, va chạm & cộng hưởng:** [`fpu_chain`](./simulations.md) (chuỗi phi tuyến α/β, hồi quy Fermi–Pasta–Ulam), [`billiards`](./so-sanh/co-hoc-hon-loan-vi.md), [`three_body`](./simulations.md) (bài toán 3 vật hỗn loạn), [`orbital_resonance`](./simulations.md) (cộng hưởng Kirkwood, Trojan, Plutinos).

## 3. Định luật bảo toàn

- **Năng lượng, động lượng & mô-men trong cơ học/hấp dẫn:** [`nbody`](./simulations.md), [`orbital3d`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md), [`three_body`](./simulations.md), [`coupled_pendulums`](./simulations.md), [`cloth`](./simulations.md), [`rigid_body`](./so-sanh/co-hoc-hon-loan-vi.md).
- **Bảo toàn khối lượng, hạt & dòng chảy:** [`sandpile`](./simulations.md) (`grains_added = sum(grid) + lost_grains`), [`fluid`](./simulations.md) (D2Q9 BGK), [`sph`](./so-sanh/chat-long-dien-tu-vi.md), [`porous_flow`](./so-sanh/chat-long-dien-tu-vi.md), [`shock_tube`](./so-sanh/chat-long-dien-tu-vi.md).
- **Chuẩn lượng tử & bảo toàn nội tại:** [`quantum`](./simulations.md) (toán tử tiến hóa đơn nhất giữ `⟨ψ|ψ⟩`), [`bloch`](./so-sanh/song-luong-tu-vi.md) (vector trạng thái trên mặt cầu Bloch), [`gpe`](./so-sanh/song-luong-tu-vi.md).
- **Năng lượng nhiệt & hiệu suất:** [`heat_flow`](./so-sanh/chat-long-dien-tu-vi.md), [`heat_engine`](./so-sanh/chat-long-dien-tu-vi.md).

## 4. Trường & Thế năng

- **Tĩnh điện & 4 cấp điện từ–plasma:** [`electrostatic`](./so-sanh/chat-long-dien-tu-vi.md) → [`plasma`](./simulations.md) (Boris pusher với E×B, gương từ, Penning, dipole, Coulomb) → [`plasma_pic`](./so-sanh/chat-long-dien-tu-vi.md) → [`mhd`](./so-sanh/chat-long-dien-tu-vi.md), cùng [`maxwell_2d`](./simulations.md) và [`em_wave`](./so-sanh/song-luong-tu-vi.md).
- **Thế năng lượng tử & từ tính:** [`quantum`](./simulations.md) (bẫy điều hòa, rào cản, hai khe, cặp xoáy), [`hydrogen`](./so-sanh/song-luong-tu-vi.md), [`bloch`](./so-sanh/song-luong-tu-vi.md).
- **Trường hấp dẫn & tương đối:** [`blackhole`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md), [`relativity`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md), [`spiral_galaxy`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md), [`precession`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md), [`grav_wave`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md).

## 5. Tập hợp thống kê & Chuyển pha

- **Trật tự từ & tới hạn:** [`ising`](./simulations.md) (2D Metropolis 96×96, `Tc ≈ 2.269`), [`ising_3d`](./simulations.md) (lập phương 10×10×10), [`percolation`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md), [`sandpile`](./simulations.md) (tự tổ chức tới hạn, phân bố luật lũy thừa), [`galton`](./so-sanh/co-hoc-hon-loan-vi.md).
- **Hệ nhiều hạt & phân bố vi mô:** [`hard_disks`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md), [`brownian`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md), [`molecular_dynamics`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md), [`sph`](./so-sanh/chat-long-dien-tu-vi.md).
- **Tách pha, đối lưu & bất ổn định thủy–nhiệt:** [`cahn_hilliard`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md), [`crystal_growth`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md), [`rayleigh_benard`](./so-sanh/chat-long-dien-tu-vi.md), [`rayleigh_taylor`](./simulations.md), [`kelvin_helmholtz`](./simulations.md).

## 6. Phản ứng–Khuếch tán & Nổi sinh

- **Phản ứng–khuếch tán liên tục:** [`reaction`](./simulations.md) (Gray–Scott: coral, mitosis, maze, spots, solitons), [`turing`](./simulations.md) (Gierer–Meinhardt), [`bz_reaction`](./simulations.md) (Oregonator Belousov–Zhabotinsky), [`fitzhugh_nagumo`](./simulations.md) (môi trường kích thích 2D, sóng xoắn).
- **Tăng trưởng, tự động hóa & mẫu hình:** [`crystal_growth`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md), [`lenia`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md), [`celauto`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md), [`phyllotaxis`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md).
- **Lan truyền sinh học & tập thể:** [`epidemic`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md), [`wildfire`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md), [`slime_mold`](./simulations.md) (hóa hướng động đa tác tử + mạng dòng Tero–Nakagaki), [`physarum`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md).

## 7. Mạng lưới & Tác tử

- **Đồng bộ hóa, trí nhớ & nơ-ron:** [`kuramoto`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md), [`hopfield`](./simulations.md) (luật Hebbian + cập nhật Glauber/Metropolis bất đồng bộ), [`izhikevich_network`](./simulations.md) (100 nơ-ron tăng vọt kết nối toàn phần).
- **Sinh thái & dòng tác tử:** [`lotka_volterra`](./simulations.md) (RK4 săn mồi–con mồi), [`boids`](./simulations.md) (lực lái Reynolds: tách, căn hàng, kết tụ), [`traffic`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md), [`slime_mold`](./simulations.md), [`physarum`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md).

## 8. Bộ tích phân số

- **Symplectic (bảo toàn cấu trúc, sai số năng lượng bị chặn):** [`nbody`](./simulations.md) (kick-drift-kick leapfrog), [`three_body`](./simulations.md) (symplectic Euler), [`orbital3d`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md), [`orbital_resonance`](./simulations.md), [`coupled_pendulums`](./simulations.md), [`fpu_chain`](./simulations.md) (Velocity Verlet), [`molecular_dynamics`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md), [`hard_disks`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md).
- **Runge–Kutta bậc 4 & phương trình biến phân:** [`pendulum`](./simulations.md), [`lorenz`](./simulations.md), [`rossler_attractor`](./simulations.md), [`chua_circuit`](./simulations.md), [`lotka_volterra`](./simulations.md).
- **Fourier split-step & lưới Boltzmann:** [`quantum`](./simulations.md), [`gpe`](./so-sanh/song-luong-tu-vi.md), [`fourier_optics`](./so-sanh/song-luong-tu-vi.md), [`fluid`](./simulations.md) (D2Q9 BGK).
- **Tích phân hạt chuyên biệt & ràng buộc:** [`plasma`](./simulations.md) (Boris pusher), [`plasma_pic`](./so-sanh/chat-long-dien-tu-vi.md), [`mhd`](./so-sanh/chat-long-dien-tu-vi.md), [`sph`](./so-sanh/chat-long-dien-tu-vi.md), [`cloth`](./simulations.md) (Verlet vị trí + chiếu Gauss–Seidel), [`double_pendulum`](./simulations.md), [`boids`](./simulations.md), [`kelvin_helmholtz`](./simulations.md) (Euler hạt tường minh).
- **Sai phân hữu hạn, FDTD & Monte Carlo/Abelian:** [`wave`](./simulations.md), [`maxwell_2d`](./simulations.md), [`reaction`](./simulations.md), [`turing`](./simulations.md), [`fitzhugh_nagumo`](./simulations.md), [`rayleigh_taylor`](./simulations.md), [`rayleigh_benard`](./so-sanh/chat-long-dien-tu-vi.md), [`ising`](./simulations.md), [`ising_3d`](./simulations.md), [`hopfield`](./simulations.md), [`sandpile`](./simulations.md).

## Cầu nối giữa các cấp độ mô tả

| Hiện tượng chung | Cặp / nhóm mô phỏng cùng hiện tượng, khác cấp mô tả |
|---|---|
| Giao thoa hai khe | [`wave`](./simulations.md) ↔ [`maxwell_2d`](./simulations.md) ↔ [`quantum`](./simulations.md) |
| Chuyển pha & tới hạn | [`ising`](./simulations.md) ↔ [`ising_3d`](./simulations.md) ↔ [`sandpile`](./simulations.md) ↔ [`cahn_hilliard`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md) |
| Môi trường kích thích & sóng xoắn | [`reaction`](./simulations.md) ↔ [`turing`](./simulations.md) ↔ [`bz_reaction`](./simulations.md) ↔ [`fitzhugh_nagumo`](./simulations.md) |
| Dòng chảy & bất ổn định | [`fluid`](./simulations.md) ↔ [`sph`](./so-sanh/chat-long-dien-tu-vi.md) ↔ [`kelvin_helmholtz`](./simulations.md) ↔ [`rayleigh_benard`](./so-sanh/chat-long-dien-tu-vi.md) ↔ [`rayleigh_taylor`](./simulations.md) |
| Tự tổ chức & mạng sinh học | [`slime_mold`](./simulations.md) ↔ [`physarum`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md) ↔ [`boids`](./simulations.md) |
| Hấp dẫn & cộng hưởng quỹ đạo | [`nbody`](./simulations.md) ↔ [`three_body`](./simulations.md) ↔ [`orbital3d`](./so-sanh/thong-ke-sinh-hoc-thien-van-vi.md) ↔ [`orbital_resonance`](./simulations.md) |
| Hỗn loạn & fractal lặp | [`pendulum`](./simulations.md) ↔ [`lorenz`](./simulations.md) ↔ [`chua_circuit`](./simulations.md) ↔ [`chaos_map`](./so-sanh/co-hoc-hon-loan-vi.md) ↔ [`fractal`](./simulations.md) ↔ [`mandelbulb`](./simulations.md) |

## Tài liệu liên quan

- [Đối chiếu theo nhóm lĩnh vực](./so-sanh/README.md) — 4 bảng so sánh chi tiết và [7 mô phỏng mới](./so-sanh/mo-phong-moi-vi.md).
- [Tham chiếu mô phỏng đầy đủ](./simulations.md) và [phần mở rộng](./simulations-extended.md) — phương trình, điều khiển, preset và chỉ số đo.
- [Hướng dẫn sử dụng Aether](./huong-dan-vi.md) và [Chuyên đề Vật lý Tính toán](./chuyen-sau/README.md).
