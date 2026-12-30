# So sánh các họ phương pháp số trong Aether

Tài liệu này đối chiếu các họ phương pháp số được cài đặt thực tế trong `crates/aether-core/src/sims/`
của Aether theo các tiêu chí: độ chính xác, bảo toàn năng lượng/đại lượng, giới hạn ổn định và
chi phí tính toán trong bối cảnh chạy tương tác 60 FPS. Mọi liên hệ sim bên dưới đều bám sát mã nguồn.

## 1. Euler hiện, RK4 và Verlet/leapfrog symplectic

| Tiêu chí | Euler hiện | RK4 | Velocity Verlet / leapfrog |
|---|---|---|---|
| Sai số cục bộ / toàn cục | \(O(h^2)\) / \(O(h)\) | \(O(h^5)\) / \(O(h^4)\) | \(O(h^3)\) / \(O(h^2)\) |
| Bảo toàn năng lượng dài hạn | Kém, trôi mạnh | Không symplectic, trôi chậm | Symplectic: sai số năng lượng dao động có biên |
| Ràng buộc bước | Rất nhỏ khi hệ cứng | Nhỏ để giữ pha hỗn loạn | Nhỏ khi lực đổi nhanh (va chạm LJ, cận điểm) |
| Chi phí mỗi bước | 1 lần đánh giá RHS | 4 lần đánh giá RHS | 1 lần đánh giá lực mới |

- **Euler hiện**: đơn giản, rẻ, dùng cho trường khuếch tán/pha chậm hoặc hệ tác tử nhẹ như `reaction.rs`,
  `rayleigh_benard.rs`, `rayleigh_taylor.rs`, `kuramoto.rs` (`h ∈ [0.0005, 0.1]`), `boids.rs`
  (`dt ∈ [0.001, 0.05]`) và `sph.rs` (dạng bán ngầm `v += a·dt`, `x += v·dt`, `dt ∈ [1e-4, 0.02]`).
- **RK4**: chính xác bậc 4, dùng cho hệ hỗn loạn/dao động ngắn hạn nơi sai số pha là đối tượng quan sát:
  `lorenz.rs` (tích phân cả vector tiếp tuyến, test đạt `err < 1e-6`), `double_pendulum.rs` và
  `pendulum.rs` (`h ≤ 0.002`, tối đa 64 bước con, kèm quỹ đạo bóng lệch `1e-6` để ước lượng Lyapunov),
  `magnetic_pendulum.rs`, `chua_circuit.rs`, và bước phi tuyến của `soliton.rs`.
- **Verlet / leapfrog symplectic**: bảo toàn thể tích pha, không trôi năng lượng dài hạn nhưng chỉ bậc 2:
  `molecular_dynamics.rs` (`h ≥ 0.0005`, ≤12 bước con), `three_body.rs` (8 bước con, `h ≤ 0.002`),
  `phonon_lattice.rs`, `sine_gordon.rs`, `nbody.rs` (Barnes–Hut khi `N > 32`, trực tiếp `O(N²)` khi `N ≤ 32`),
  `orbital3d.rs`, `orbital_resonance.rs` (4 bước con, `h ≤ 0.015`) và `plasma_pic.rs`.

## 2. Sai phân hữu hạn FDTD và phổ / split-step Fourier

- **FDTD lưới Yee**: cập nhật điện–từ xen kẽ nửa bước, khu trú theo ô lân cận, phân tán số bậc 2 và
  chịu giới hạn CFL nghiêm ngặt; biên hấp thụ rẻ (Mur bậc 1 hoặc lớp sponge).
  - `em_wave.rs`: Yee 1D cho `(E_y, B_z)`, Courant `s ∈ [0.05, 0.95]`, biên Mur `(s−1)/(s+1)` hoặc Dirichlet.
  - `maxwell_2d.rs`: TMz 2D, `h ≤ 0.7/(√2·C)` (`C = 0.5`), sponge `SPONGE = 6` ô suy giảm `1 − 0.28·t²`.
  - `seismic.rs`: P-SV 2D lưới so le vận tốc–ứng suất với mặt tự do.
  - `wave.rs`: Laplacian 5 điểm + leapfrog có giảm chấn, bước con theo CFL `c·Δt/0.45`, kẹp 1–64.
- **Phổ / split-step Fourier**: độ chính xác phổ (sai số phân tán gần như triệt tiêu), chi phí `O(N log N)`
  nhờ FFT 2D nhưng đòi hỏi biên tuần hoàn.
  - `quantum.rs` (128²) và `gpe.rs` (64²): Strang split-step Fourier (nửa pha thế → FFT2D pha động năng →
    IFFT2D → nửa pha thế), unita chính xác, sai số tách toán tử `O(Δt³)` cục bộ.
  - `cahn_hilliard.rs`: bán ẩn Fourier, ẩn hóa hoàn toàn toán tử tuyến tính bậc 4 nên ổn định với `Δt` lớn;
    phần phi tuyến `c³ − 2c` tường minh bậc 1.
  - `mhd.rs`: dạng xoáy–từ thông với Poisson phổ FFT cho `ψ` và `J`, kèm CFL `0.2·Δx/(v_max + v_A + 1)`.
  - `soliton.rs` (split-step + RK4), `bloch.rs`, `fourier_optics.rs`.
- **Đánh đổi**: FDTD chịu được biên phức tạp, vật cản và nguồn cục bộ nhưng cần `Δt` nhỏ theo CFL và
  kém chính xác ở bước sóng ngắn; phổ/split-step cho pha lượng tử và mẫu hình mềm rất chính xác nhưng
  chi phí FFT 2D lớn ở lưới cao và bước phi tuyến tường minh vẫn bị giới hạn bởi biên độ trường.

## 3. Lưới Euler (grid Eulerian) và hạt Lagrange (SPH, PIC, boids)

- **Lưới Euler**: trường lưu cố định trên lưới đều, dễ tính đạo hàm không gian và song song hóa.
  - `fluid.rs` dùng D2Q9 LBM (va chạm BGK, `ω ∈ [0.6, 1.9]`, streaming kiểu pull + bounce-back vật rắn):
    bảo toàn khối lượng cục bộ tốt, xử lý vật cản đơn giản, không có bước chiếu áp suất kiểu Chorin.
  - Các sim trường khác như `reaction.rs`, `rayleigh_benard.rs`, `wave.rs`, `electrostatic.rs` đều thuộc nhóm này.
  - Nhược điểm: lưới thưa gây khuếch tán số, khó theo dõi ranh giới tự do và vật thể biến dạng mạnh.
- **Hạt Lagrange**: không có lưới cố định, dễ xử lý biến dạng lớn và ranh giới tự do.
  - `sph.rs`: lưới băm không gian tìm cặp trong bán kính `h`, hạt nhân Poly6/Spiky, EOS tuyến tính
    `p = max(0, k·250·(ρ − ρ₀))`, tích phân Euler bán ngầm (không symplectic, cần `dt` nhỏ phụ thuộc `h`, `k`).
  - `molecular_dynamics.rs`, `nbody.rs`, `three_body.rs`: hạt tương tác cặp qua thế LJ hoặc hấp dẫn,
    dùng Verlet/leapfrog bảo toàn năng lượng.
  - `boids.rs`: tác tử Reynolds (separation/alignment/cohesion) duyệt lân cận `O(N²)` với 40–600 con,
    tích phân Euler hiện kèm kẹp tốc độ và giới hạn lực.
- **Lai PIC (`plasma_pic.rs`)**: kết hợp hai thế mạnh — hạt `(x, v)` kiểu Lagrange tiến bằng leapfrog,
  phân bổ mật độ CIC lên lưới 64 ô, giải trường tĩnh điện 1D bằng cộng dồn tiền tố `dE/dx = ρ − n₀`
  (trừ trung bình để tuần hoàn), rồi nội suy CIC trả lực về hạt. Chi phí `O(N_hạt + N_ô)` thay vì `O(N²)`.

## 4. Bộ giải Poisson bằng giãn / SOR

- `electrostatic.rs` (lưới `128×96`): giải `∇²φ = −ρ/ε₀` bằng SOR với hệ số giãn `OMEGA = 1.85`, mặc định
  20 vòng/khung, hỗ trợ ô dẫn nối đất (`fixed`) và nạp điện tích điểm.
- `rayleigh_benard.rs` và `rayleigh_taylor.rs`: giải `∇²ψ = −ω` bằng 10–12 vòng SOR (`ω_relax = 1.7` và `1.75`),
  kẹp `|ψ| ≤ 500`; RT dùng công thức Thom cho biên không trượt trên/dưới.
- `slime_mold.rs::step_maze`: Tero–Nakagaki giải áp suất trên đồ thị bằng Gauss–Seidel 30 vòng (`ω = 1.5`).
- **Đánh đổi**: SOR không cần FFT, dễ áp đặt vật dẫn/biên phức tạp, chi phí `O(N²)` mỗi vòng; tuy nhiên
  số vòng bị giới hạn vì mục tiêu 60 FPS nên nghiệm chỉ xấp xỉ (`∇·u = 0` không chính xác tuyệt đối).
  Ngược lại, Poisson phổ FFT (`mhd.rs`) chính xác tới làm tròn và `O(N log N)` nhưng đòi hỏi biên tuần hoàn.

## 5. Monte Carlo Metropolis và Động lực học phân tử (MD)

- **Monte Carlo (`ising.rs`, `ising_3d.rs`)**: chuỗi Markov thỏa chi tiết cân bằng lấy mẫu phân bố
  Boltzmann ở trạng thái cân bằng.
  - `ising.rs` (96×96) có 4 chế độ: Metropolis ngẫu nhiên (hỗ trợ liên kết dị thể), checkerboard cập nhật
    song song không xung đột, Kawasaki hoán đổi spin (bảo toàn từ hóa), và Wolff lật cụm
    (`p_add = 1 − exp(−2J/T)`) giảm hiện tượng tới hạn gần `T_c`.
  - `ising_3d.rs` (`L = 10`) dùng Metropolis với bảng tra `exp_tab[spin][Σnbr]` 13 mục và 6 láng giềng,
    preset quench hạ nhiệt từ 7.0 xuống 1.5 trong 240 khung.
  - Sai số thống kê `∝ 1/√N_sweep`, thời gian tự tương quan tăng mạnh gần `T_c`; không cho động lực thời gian
    thực (trừ Kawasaki mô phỏng khuếch tán).
- **MD (`molecular_dynamics.rs`)**: tích phân quỹ đạo Newton thực bằng velocity Verlet với thế Lennard-Jones 12–6
  cắt tại `rc ≥ 1.2`, dịch `u_cut`, kẹp lực `FMAX = 450`, làm mềm `r² ≥ 0.36`, ảnh tuần hoàn tối thiểu.
  - Thermostat **Langevin** (`c1 = exp(−2.5h)`) lấy mẫu chính xác tập hợp chính tắc; **Berendsen** (nhân vận tốc
    `λ`, kẹp 0.7–1.3) chỉ ổn định nhiệt độ gần đúng. Đo trực tiếp nhiệt độ, áp suất virial `(2KE + W)/2L²`, `g(r)`.
  - MD theo dõi động lực học theo thời gian thực nhưng cần bước `h` nhỏ cho va chạm LJ cứng và dễ mắc kẹt trong
    hố thế năng; Monte Carlo vượt rào thế tốt hơn nhưng mất thông tin thời gian.

## 6. Tác tử / PTS và Phản ứng–Khuếch tán liên tục (RD)

- **Hướng tác tử (agent-based)**: mô phỏng từng cá thể rời rạc tương tác với trường hoặc hàng xóm.
  - `physarum.rs` (lưới 160×120 tuần hoàn, tới 12.000 tác tử): mỗi tác tử cảm nhận vết tại 3 điểm
    (trước, trái, phải), quay theo hướng mạnh nhất, bước đi và kí sinh pheromone; trường vết khuếch tán + phân rã mỗi bước.
  - `slime_mold.rs`: `step_pts` (bản PTS có chế độ memory/habituation/anticipation), `step_stream` (liên kết Kuramoto),
    `step_maze` (mạng ống thích nghi Tero–Nakagaki).
  - `boids.rs` (đàn chim), `epidemic.rs` (SIR/SEIR lưới ô bào ngẫu nhiên với 4 láng giềng và di động).
  - Ưu: mô tả tự nhiên hành vi rời rạc, ngẫu nhiên và cấu trúc nổi lên; không bị giới hạn CFL của PDE.
    Nhược: chi phí `O(N_tác tử)`, có nhiễu thống kê, khó phân tích hội tụ liên tục theo lưới.
- **Hướng liên tục RD**: rời rạc hóa PDE phản ứng–khuếch tán trên lưới.
  - `reaction.rs` (lưới tối đa 180×180): 4 mô hình Gray–Scott, FitzHugh–Nagumo, Brusselator, Barkley;
    Laplacian 5 điểm `u[up]+u[down]+u[left]+u[right] − 4u`, Euler hiện 1–12 bước/khung, kẹp trường.
  - `cahn_hilliard.rs` (bán ẩn phổ), `fitzhugh_nagumo.rs`, `turing.rs`, `bz_reaction.rs`.
  - Ưu: xác định, trơn, chi phí `O(N_lưới)` mỗi bước, dễ đối chiếu lý thuyết ổn định và mẫu hình.
    Nhược: bước tường minh chịu điều kiện ổn định `Δt ∝ Δx²/D` (phải chạy nhiều bước con/khung), kém tự nhiên
    với hành vi rời rạc quy mô cá thể.

## 7. Bảng tổng hợp lựa chọn thực dụng

| Nhu cầu mô phỏng | Họ phương pháp phù hợp trong Aether | Đại diện mã nguồn |
|---|---|---|
| Hệ hỗn loạn, quỹ đạo ngắn hạn cần độ chính xác pha | RK4 (`f64`) | `lorenz.rs`, `double_pendulum.rs`, `chua_circuit.rs` |
| Bảo toàn năng lượng dài hạn, trọng lực, mạng tinh thể | Verlet / leapfrog symplectic | `nbody.rs`, `molecular_dynamics.rs`, `three_body.rs`, `sine_gordon.rs` |
| Sóng điện từ, địa chấn có biên hấp thụ | FDTD Yee / lưới so le + CFL | `em_wave.rs`, `maxwell_2d.rs`, `seismic.rs`, `wave.rs` |
| Sóng lượng tử, mẫu hình mềm biên tuần hoàn | Split-step Fourier / phổ bán ẩn | `quantum.rs`, `gpe.rs`, `cahn_hilliard.rs`, `mhd.rs` |
| Chất lưu không nén có vật cản, bảo toàn khối lượng | LBM D2Q9 (lưới Euler) | `fluid.rs` |
| Ranh giới tự do, giọt nước, đàn cá thể | SPH, boids, PTS tác tử | `sph.rs`, `boids.rs`, `physarum.rs`, `slime_mold.rs` |
| Plasma hạt–trường quy mô lớn | PIC lai (hạt + lưới Poisson) | `plasma_pic.rs` |
| Trường tĩnh điện / hàm dòng với biên tùy ý | Giãn SOR / Gauss–Seidel | `electrostatic.rs`, `rayleigh_benard.rs`, `rayleigh_taylor.rs` |
| Cân bằng nhiệt động Ising gần điểm tới hạn | Metropolis, checkerboard, Wolff cluster | `ising.rs`, `ising_3d.rs` |
| Mẫu hình phản ứng–khuếch tán liên tục | Euler hiện 5 điểm (hoặc bán ẩn phổ) | `reaction.rs`, `turing.rs` |

**Kết luận thực dụng**: Aether không chọn một phương pháp vạn năng mà ghép từng họ theo tính chất vật lý
và ngân sách 60 FPS. Nơi cần bảo toàn năng lượng dài hạn thì dùng symplectic Verlet/leapfrog; nơi cần độ
chính xác pha trên quỹ đạo hỗn loạn ngắn thì dùng RK4 `f64`; nơi cần bảo toàn chuẩn lượng tử thì dùng
split-step Fourier unita; nơi cần tương tác trực quan với biên phức tạp thì ưu tiên FDTD/LBM/SPH/tác tử
kèm kẹp bước con, kẹp trường và đôi khi chấp nhận nghiệm xấp xỉ (SOR) để giữ khung hình ổn định.
