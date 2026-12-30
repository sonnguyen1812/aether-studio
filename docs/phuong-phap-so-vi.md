# Khảo sát phương pháp số trong Aether

Tài liệu này tổng hợp các phương pháp số thực sự được cài đặt trong `crates/aether-core/src/sims/`
và kiến trúc mô phỏng của `crates/aether-core/src/engine/mod.rs`. Mọi mô tả dưới đây bám sát mã
nguồn hiện có; những phương pháp không xuất hiện trong mã sẽ được nêu rõ là không có.

## 1. Kiến trúc thời gian và giao diện mô phỏng

- `AetherEngine` (`engine/mod.rs`) sở hữu một `Box<dyn Simulation>` duy nhất và gọi `step(dt)` mỗi
  khung hình với `dt: f32` do tầng gọi truyền vào (mặc định khung 60 Hz ở phía UI).
- Trait `Simulation` gồm `meta`, `resize`, `reset`, `step`, `set_param`, `param`, `apply_preset`,
  `pointer`, `metrics`, `primary_metric`, `render_field`, `render_drawlist`.
- Hầu hết sim dùng `f32` cho trường lưới/không gian (tiết kiệm băng thông và bộ nhớ), nhưng các
  hệ tích phân quỹ đạo (Lorenz, con lắc kép, N-body, MD, ba vật, cộng hưởng quỹ đạo) giữ trạng thái
  bằng `f64` để hạn chế trôi sai số pha và năng lượng.
- `dt` từ engine chỉ là "thời gian khung"; nhiều sim tự chuẩn hóa theo `time_scale`, tự chia bước
  con (`substeps`) và kẹp số bước tối đa (thường 1–64) để giữ ổn định khi người dùng kéo thanh trượt.

## 2. Tích phân hệ phương trình vi phân thường

### 2.1 Runge–Kutta bậc 4 (RK4)

- **Lorenz và các attractor 3D** (`lorenz.rs`): `rk4` tích phân đồng thời vị trí `p` và vector tiếp
  tuyến `v` bằng đạo hàm `deriv(p)` và ma trận Jacobian `jac_vec(p, v)`. Vector tiếp tuyến được chuẩn
  hóa lại mỗi bước (`tlen.ln()` cộng vào `lyap_sum`) để tính số mũ Lyapunov; có kiểm tra nổ (`is_blown_up`)
  và tự `reset()`. Mỗi khung chạy `STEPS_PER_FRAME` bước con. Có unit test so RK4 với tham chiếu 200
  bước nhỏ hơn (`err < 1e-6`, tốt hơn Euler ít nhất 1000 lần).
- **Con lắc kép** (`double_pendulum.rs`, `pendulum.rs`): `rk4_step` cho `(θ₁, θ₂, ω₁, ω₂)` với gia tốc
  suy ra từ Lagrangian; bước con được chọn sao cho `h ≤ 0.002`, tối đa 64 bước con. Một bản sao thứ hai
  lệch `1e-6` ở `θ₁` được tích phân song song để ước lượng Lyapunov theo thời gian thực.
- **Các hệ khác dùng RK4**: `magnetic_pendulum.rs`, `chua_circuit.rs`, và bước phi tuyến của
  `soliton.rs` (split-step Fourier + RK4).
- **Độ chính xác và bảo toàn**: RK4 cục bộ bậc 5, toàn cục bậc 4, nhưng **không bảo toàn năng lượng
  symplectic** — năng lượng có thể trôi chậm theo thời gian. Vì vậy Aether chỉ dùng RK4 cho hệ ngắn
  hoặc hệ cần theo dõi hỗn loạn (nơi sai số pha là đối tượng quan sát), không dùng cho hệ bảo toàn
  năng lượng dài hạn.

### 2.2 Velocity Verlet và leapfrog symplectic

- **Velocity Verlet** (`molecular_dynamics.rs`, `three_body.rs`, `phonon_lattice.rs`, `sine_gordon.rs`):
  - MD: `step_verlet` cập nhật `v += ½h·F`, `x += h·v` (bao tuần hoàn), tính lại lực, rồi `v += ½h·F`.
    Bước `h = dt.max(0.0005)` với bộ tích lũy `accum` và tối đa 12 bước con mỗi khung. Lực Lennard-Jones
    cắt bỏ tại `rc` (dịch thế `u_cut`), trọng số virial cho áp suất `(2KE + W)/2L²`.
  - Ba vật (`three_body.rs`): dạng vị trí–vận tốc tương đương leapfrog `x += vh + ½a h²`, `a_new`,
    `v += ½(a + a_new)h`, 8 bước con với `h ≤ 0.002`, làm mềm lực bằng `softening`.
  - `phonon_lattice.rs` và `sine_gordon.rs` dùng cùng sơ đồ Verlet cho dao động mạng/tường đàn hồi.
- **Leapfrog kick–drift–kick** (`nbody.rs`, `orbital3d.rs`, `orbital_resonance.rs`, `plasma_pic.rs`):
  - N-body: `v += ½h·a`, `x += h·v`, tính lại gia tốc, `v += ½h·a`. Với `N ≤ 32` dùng tổng cặp trực
    tiếp `O(N²)`; với `N > 32` dùng cây tứ phân Barnes–Hut (`quadtree.accumulate_force`) với tiêu chuẩn
    mở nút `w² < θ² r²` và làm mềm `ε²`.
  - Cộng hưởng quỹ đạo: hành tinh lớn được tiến đúng trên quỹ đạo tròn (`pangle += ωh`), tiểu hành tinh
    massless dùng kick–drift–kick 4 bước con, `h ≤ 0.015`; thiên thạch thoát (`r > 12`) được tái sinh.
  - `plasma_pic.rs` dùng leapfrog cho hạt tích điện với nội suy CIC và giải Poisson.
- **Bảo toàn**: sơ đồ symplectic giữ thể tích pha và bảo toàn năng lượng gần đúng theo thời gian dài
  (sai số năng lượng dao động có biên, không trôi tuyến tính). Nhược điểm: chỉ bậc 2 toàn cục, cần
  `h` nhỏ khi lực đổi nhanh (va chạm LJ, cận tiếp cận trong quỹ đạo).

## 3. Phương pháp lưới cho trường liên tục

### 3.1 FDTD Maxwell (Yee) với CFL và biên hấp thụ

- **1D** (`em_wave.rs`): lưới Yee cho `(E_y, B_z)`, cập nhật `B` rồi `E` theo hệ số Courant
  `s = cfl ∈ [0.05, 0.95]` (mặc định 0.5), hằng số điện môi `eps[i]` cho slab. Biên phản xạ Dirichlet
  hoặc hấp thụ **Mur bậc 1** với `mur = (s−1)/(s+1)`. Có test bảo toàn năng lượng khi ổn định.
- **2D TMz** (`maxwell_2d.rs`): `(E_z, H_x, H_y)` cập nhật xen kẽ nửa bước; bước thời gian bị kẹp bởi
  CFL `h ≤ 0.7/(√2·C)` với `C = 0.5`, đồng thời kẹp `min(dt·8, 0.99)`, chạy 4 vòng mỗi khung. Biên
  hấp thụ là **lớp sponge** dày `SPONGE = 6` ô, hệ số suy giảm `1 − 0.28·t²` với `t` giảm tuyến tính
  từ 1 ở mép vào; `E_z` bị kẹp `±20`.
- **Seismic** (`seismic.rs`): FDTD lưới so le vận tốc–ứng suất P-SV 2D với mặt tự do.
- **Ưu/nhược**: FDTD Yee bảo toàn xấp xỉ năng lượng điện từ khi không có nguồn/hấp thụ, phân tán số
  bậc 2 (lệch pha với bước sóng ngắn), cần CFL nghiêm ngặt; sponge Mur rẻ nhưng gây phản xạ nhỏ.

### 3.2 Phương trình sóng 2D

- `wave.rs` dùng sai phân hữu hạn 5 điểm cho `∇²u` và sơ đồ leapfrog có giảm chấn:
  `u^{n+1} = [2u^n − (1−γΔt)u^{n−1} + c²Δt²∇²u^n] / (1+γΔt)`.
- Bước con được chọn theo **CFL**: `n_sub = ceil(c·Δt / 0.45)`, kẹp 1–64; biên ngoài Dirichlet 0
  (hấp thụ) hoặc Neumann gương (phản xạ); có mask `WALL_SOLID` và `WALL_SPONGE` (nhân 0.94 mỗi bước).
- Nguồn điều hòa (đơn, đôi, mặt phẳng) cộng trực tiếp vào `next`.

### 3.3 Vorticity–streamfunction + SOR

- **Rayleigh–Bénard** (`rayleigh_benard.rs`): giải `∇²ψ = −ω` bằng **SOR** (10 vòng, hệ số giãn
  `ω_relax = 1.7`), điều kiện biên `ψ = 0` ở hai bản, tuần hoàn theo `x`. Vận tốc `u = ∂ψ/∂y`,
  `v = −∂ψ/∂x`. Phương trình tiến hóa ω và nhiệt độ T dùng **upwind bậc 1** cho bất đối lưu, sai phân
  trung tâm cho khuếch tán và nổi `∂T/∂x`, Euler hiện. `Nu` tính từ gradient nhiệt đáy.
- **Rayleigh–Taylor** (`rayleigh_taylor.rs`): cùng SOR 12 vòng (`ω_relax = 1.75`, kẹp `|ψ| ≤ 500`),
  biên trượt tự do ở hai bên (`ω = 0`) và **công thức Thom** cho biên không trượt trên/dưới
  (`ω = −2ψ_1/Δx²`), nổi `g_eff·∂ρ/∂x`, kẹp trường.
- **Kiểm soát bước**: RB chọn `h_max = min(0.18·Δx²/ν, 0.02)`; RT chọn `h_max = max(0.045/√(0.5+g_eff), 0.015)`,
  tối đa 64/12 bước con. SOR là lặp không chính xác tuyệt đối mỗi bước (10–12 vòng), nên `∇·u = 0`
  chỉ đạt xấp xỉ; chi phí `O(N²)` mỗi vòng nhưng đơn giản và không cần FFT.

### 3.4 Lattice Boltzmann (D2Q9 BGK)

- `fluid.rs` là mô hình **D2Q9 LBM** với va chạm BGK `f_i ← f_i + ω(f_i^{eq} − f_i)`,
  `f_i^{eq} = w_i ρ (1 + 3 c_i·u + ½(3c_i·u)² − 1.5 u²)`. `ω` là tham số người dùng (0.6–1.9, mặc định 1.72).
- Streaming kiểu "pull" kèm **bounce-back** tại vật rắn (dùng trạng thái nghỉ `W`), nội suy CIC cho
  thuốc nhuộm, lực nổi nhiệt, inflow/outflow. Đây **không phải** phương pháp projection kiểu Chorin;
  Aether không có bước chiếu áp suất (pressure projection) tách riêng cho chất lỏng không nén được.
- Giải Poisson/elliptic thay thế xuất hiện ở `mhd.rs` (Poisson quang phổ bằng FFT cho `ψ` và `J`),
  `electrostatic.rs` (SOR Poisson/Laplace), và `rayleigh_benard/taylor` (SOR).
- **Ưu/nhược LBM**: bảo toàn khối lượng cục bộ tốt, dễ xử lý biên phức tạp, nhưng ổn định số phụ
  thuộc `ω` (nghiệm cứng khi `ω → 2`, mất ổn định ở Mach thấp/viscosity thấp), điều kiện nhớt và lực
  ngoài được kẹp thủ công (`u` kẹp ±0.3).

## 4. Phương pháp hạt: SPH và MD

- **SPH** (`sph.rs`): lưới băm không gian (spatial hash) tìm cặp trong bán kính `h`.
  - Hàm làm mượt mật độ **Poly6**: `W = 4/(πh⁸)·(h² − r²)³`.
  - Gradient áp suất **Spiky**: `∇W = 30/(πh⁵)·(h − r)²/r · r̂`.
  - Phương trình trạng thái tuyến tính kiểu Tait đơn giản: `p = max(0, k·250·(ρ − ρ₀))`, `ρ₀ = 0.6·ρ̄`.
  - Xung lực đối xứng cặp `i–j`, nhớt nhân tạo `μ`, giảm chấn `damp`, kẹp vận tốc `900` và biên đàn hồi.
  - Tích phân **Euler hiện bán ngầm** (`v += a·dt`, `x += v·dt`) — không symplectic; cần `dt ∈ [1e-4, 0.02]`
    để ổn định, phụ thuộc trực tiếp vào `h` và độ cứng `k`.
- **Molecular Dynamics** (`molecular_dynamics.rs`): thế **Lennard-Jones 12–6** cắt tại `rc ≥ 1.2`,
  sửa năng lượng `u_cut`, kẹp lực `FMAX`, làm mềm `r² ≥ 0.36`, ảnh tuần hoàn tối thiểu. Velocity Verlet
  + thermostat: **Langevin** (OR cấu hình `c1 = exp(−2.5h)`, `c2 = √((1−c1²)T)`, Gaussian) hoặc
  **Berendsen** (nhân vận tốc `λ = √(1 + (h/0.18)(T/T_inst − 1))`, kẹp 0.7–1.3). Berendsen không sinh
  chính xác tập hợp chính tắc; Langevin thì có. Nhiệt độ, áp suất virial, và `g(r)` được đo trực tiếp.

## 5. Monte Carlo cho Ising

- **2D Ising** (`ising.rs`, lưới 96×96): bốn chế độ:
  - **Metropolis** ngẫu nhiên: `ΔE = 2s(J_avg·Σnbr + H)`, nhận nếu `ΔE ≤ 0` hoặc `rand < exp(−ΔE/T)`.
    `J_avg` cho phép liên kết dị thể (bond disorder).
  - **Checkerboard**: hai màu chẵn/lẻ để cập nhật song song không xung đột (vẫn dùng cùng hàm `metropolis_flip`).
  - **Kawasaki**: hoán đổi hai spin ngẫu nhiên (giữ từ hóa, mô phỏng khuếch tán).
  - **Wolff**: cụm liên kết với xác suất `p_add = 1 − exp(−2J/T)`, DFS trên lưới tuần hoàn, lật cả cụm —
    giảm hiện tượng tới hạn (critical slowing down).
- **3D Ising** (`ising_3d.rs`, `L = 10`): Metropolis với **bảng tra `exp_tab[spin][Σnbr]`** (13 giá trị)
  thay cho gọi `exp` mỗi lần; 6 láng giềng; preset "quench" hạ nhiệt độ mượt từ 7.0 xuống 1.5 qua 240 khung.
- Số "sweep" mỗi khung dùng bộ tích lũy thực (`acc`) và kẹp (24 cho 2D, 10 cho 3D). Chuỗi Markov
  thỏa **chi tiết cân bằng** (detailed balance); sai số thống kê `∝ 1/√N_sweep`; thời gian tương quan
  tăng mạnh gần `T_c`.

## 6. Phương pháp phổ và split-step

- **Schrödinger 2D** (`quantum.rs`, lưới 128²): **Strang split-step Fourier**:
  nửa pha thế `exp(−iVΔt/2ħ)` → FFT2D → pha động năng `exp(−i ħ k² Δt/(2m))` → IFFT2D → nửa pha thế.
  Unitary chính xác (chuẩn `‖ψ‖²` bảo toàn tới làm tròn) nếu bỏ qua hấp thụ biên; sai số tách toán tử
  `O(Δt³)` cục bộ. Có tính động năng qua định lý Parseval.
- **Gross–Pitaevskii 2D** (`gpe.rs`, lưới 64²): cùng Strang split-step; bước động năng là pha `k²` trong
  không gian Fourier, bước thế–phi tuyến `V_trap + g|ψ|²` trong không gian thực kèm suy giảm `exp(−diss·Δt)`.
- **Cahn–Hilliard** (`cahn_hilliard.rs`): sơ đồ **bán ẩn Fourier** (stabilized semi-implicit spectral):
  `ĉ^{n+1} = [ĉ^n − a·F̂(c^n)] / [1 + a(1 + κk²)]` với `a = Δt·M·k²` và `F = c³ − 2c`. Toán tử bậc 4
  tuyến tính được ẩn hóa hoàn toàn nên ổn định với `Δt` lớn hơn hẳn sơ đồ hiện; phi tuyến đánh giá
  tường minh bậc 1.
- **MHD 2D** (`mhd.rs`): dạng xoáy–từ thông `(ω, A)` với Poisson quang phổ FFT, bước thời gian CFL
  `0.2·Δx/(v_max + v_A + 1)` kết hợp giới hạn khuếch tán.
- **Split-step Fourier + RK4** (`soliton.rs`), **split-step Fourier** (`bloch.rs`, `fourier_optics.rs`).
- **Ưu/nhược**: chính xác phổ (sai số phân tán giảm theo cấp số mũ), rất nhanh nhờ FFT `O(N log N)`;
  nhưng cần biên tuần hoàn, FFT 2D chi phí lớn ở lưới lớn, và bước phi tuyến tường minh vẫn có giới
  hạn `Δt` theo biên độ trường.

## 7. Hệ dao động pha và sinh học

### 7.1 Kuramoto

- `kuramoto.rs`: mạng láng giềng trên vòng tròn; `dθ_i/dt = ω_i + (K/deg_i)·Σ_j sin(θ_j − θ_i)`,
  tích phân **Euler hiện** với `h = dt.clamp(0.0005, 0.1)` và gói góc về `[0, 2π)`. Tham số trật tự
  `R = |Σ e^{iθ_j}|/N` tính mỗi bước. Euler hiện đủ vì hệ pha chậm và `h` nhỏ; sai số toàn cục `O(h)`.
- `slime_mold.rs` (`step_stream`) cũng dùng liên kết Kuramoto trên đồ thị lưới streaming
  (`dφ = ω + 0.8·(1/deg)Σ sin(φ_v − φ_u)`).

### 7.2 PTS (Physarum Transport Network) và Tero–Nakagaki

- **PTS** (`slime_mold.rs::step_pts`, `physarum.rs`): hàng trăm/nghìn tác tử cảm nhận hóa chất tại
  3 điểm (trước, trái, phải) cách `sensor_offset`, quay theo hướng có mùi mạnh nhất (`turn_angle`),
  bước đi và **kí sinh pheromone** lên lưới `trail`. Trường vết được khuếch tán bằng bộ lọc
  `(4u + Σnbr)/8` (tương đương Laplacian rời rạc) rồi nhân hệ số phân rã `keep = 1 − decay·scale`.
  Lưới tuần hoàn; chế độ "memory" thêm habituation và anticipation.
- **Tero–Nakagaki** (`slime_mold.rs::step_maze`): mô hình mạng dẫn thích nghi cho bài toán mê cung:
  1. Giải **áp suất** trên đồ thị bằng Gauss–Seidel (30 vòng, giãn `ω = 1.5`), độ dẫn
     `c_e = D_e / L_e` (dạng Hagen–Poiseuille), nguồn tại `src`, đích `sink`.
  2. Lưu lượng `q_e = c_e (p_u − p_v)`.
  3. Cập nhật độ dẫn theo ODE sinh–diệt: `dD_e/dt = rate·[(|q_e|/q_ref)^γ − μ·D_e]`, kẹp `[1e-4, 200]`.
  Kết quả tự tổ chức thành mạng đường ống gần ngắn nhất; ổn định nhờ kẹp và bước `rate = 0.08·scale`.

## 8. Đi bộ lượng tử rời rạc (discrete-time quantum walk)

- `quantum_walk.rs`: biểu diễn hai thành phần `(L, R)` phức tại `N = 256` vị trí.
  1. **Đồng tiền** unita: `L' = cosθ·L + sinθ·R`, `R' = sinθ·L − cosθ·R` (ma trận Hadamard tổng quát).
  2. **Dịch chuyển** điều kiện: `L` sang trái, `R` sang phải, biên hấp thụ bằng 0.
  3. **Dephasing** tùy chọn: pha ngẫu nhiên `U(±decoherence·2.5π)` tại mỗi vị trí để chuyển từ lan
     truyền ballistic (`σ ∝ t`) sang khuếch tán (`σ ∝ √t`).
- Không có bước thời gian vật lý; mỗi `step` chạy 1–8 bước rời rạc (`round(dt·60·time_scale)`).
  Chuẩn được bảo toàn chính xác khi không có dephasing/biên; dephasing là nhiễu ngẫu nhiên có thể làm
  mất chuẩn chậm (nếu có, chỉ ở mức làm tròn).

## 9. Tổng hợp độ ổn định và bảo toàn

| Nhóm phương pháp | Sim tiêu biểu | Ổn định / ràng buộc bước | Bảo toàn |
|---|---|---|---|
| RK4 | lorenz, double_pendulum, pendulum, chua | `h ≤ 0.002`, `dt` nhỏ cho hỗn loạn | Bậc 4, không symplectic |
| Velocity Verlet / leapfrog | nbody, three_body, molecular_dynamics, orbital_resonance, sine_gordon | `h ≤ 0.002–0.015`, substeps kẹp 8–12 | Symplectic, năng lượng dao động có biên |
| FDTD Yee | em_wave, maxwell_2d, seismic | CFL `s ≤ 0.95`, `h ≤ 0.7/(√2 C)` | Xấp xỉ năng lượng EM |
| Sóng 2D | wave | CFL 0.45, substeps 1–64 | Leapfrog có giảm chấn |
| Vorticity–ψ SOR | rayleigh_benard, rayleigh_taylor | `h ~ Δx²/ν`, SOR 10–12 vòng | `∇·u` xấp xỉ; kẹp trường |
| LBM D2Q9 | fluid | `ω < 2`, `|u| ≤ 0.3` | Khối lượng cục bộ tốt |
| SPH | sph | `dt ∈ [1e-4, 0.02]`, phụ thuộc `k, h` | Không symplectic; kẹp v |
| MD LJ | molecular_dynamics | `h ≥ 0.0005`, ≤12 substeps | Verlet + thermostat |
| Metropolis MC | ising, ising_3d | sweep kẹp 10–24/khung | Detailed balance (thống kê) |
| Split-step Fourier | quantum, gpe, cahn_hilliard, mhd, soliton | `Δt` theo phi tuyến; CH bán ẩn vô điều kiện tuyến tính | Unitary (Schrödinger/GPE) |
| Kuramoto | kuramoto, slime_mold stream | `h ∈ [0.0005, 0.1]` | Gói pha |
| PTS / Tero–Nakagaki | slime_mold, physarum | 20–30 vòng Gauss–Seidel, kẹp `D` | Kẹp tường minh |
| Quantum walk | quantum_walk | 1–8 bước/khung | Unitary (không dephasing) |

## 10. Nhận xét thiết kế

- Aether ưu tiên **tính tương tác 60 FPS** hơn độ chính xác hội tụ nghiêm ngặt: hầu hết sim kẹp số bước
  con, kẹp trường/vận tốc, và dùng `f32` cho lưới.
- Các điểm mạnh nổi bật: split-step Fourier unita cho lượng tử/GPE, Verlet/leapfrog symplectic cho
  trọng lực và MD, bảng tra `exp` cho Ising 3D, Wolff cluster cho tới hạn, Tero–Nakagaki cho tối ưu mạng.
- Các giới hạn cần lưu ý: SOR không hội tụ hoàn toàn mỗi bước (nghiệm Poisson xấp xỉ), SPH dùng Euler
  hiện và EOS tuyến tính đơn giản, LBM dùng BGK với kẹp vận tốc thủ công, RK4 không bảo toàn năng lượng
  dài hạn, và không có bộ giải projection áp suất kiểu Chorin cho chất lỏng không nén được.
