# Gợi ý nghiên cứu cho sinh viên cao học và nhà nghiên cứu

Tài liệu này hướng dẫn cách khai thác Aether như một phòng thí nghiệm số phục vụ học phần
cao học, luận văn hoặc nghiên cứu thăm dò. Mọi mô tả dưới đây đối chiếu trực tiếp với mã nguồn
trong `crates/aether-core/src/sims/` và CLI `crates/aether-cli/src/main.rs`. Các tài liệu đi kèm
nên đọc trước: `docs/phuong-phap-so-vi.md`, `docs/numerical-methods.md`, `docs/simulations.md`,
`docs/simulations-extended.md` và `docs/slime-mold-model-review.md`.

## 1. Bản đồ mô phỏng cho các chủ đề nâng cao

| Chủ đề | Sim ID (`src/sims/`) | Thuật toán chính & điểm cần lưu ý |
|---|---|---|
| Cộng hưởng ngẫu nhiên | `stochastic_resonance` (`stochastic_resonance.rs`) | Hạt `f64` trong giếng đôi `V = barrier(x²−1)²`, Langevin có giảm chấn, Euler–Maruyama `h ≤ 0.008` (tối đa 8 bước con). Đo `Switching Rate`, `Synchronization`, `Mean Position`, `Energy` (không có sẵn metric SNR). |
| MHD Orszag–Tang | `mhd` (`mhd.rs`) | 64×64 tuần hoàn, dạng `(ω, A)`, giải Poisson `ψ, J` bằng `fft2d`, RK2 midpoint + CFL/viscous limit. `div B residual < 1e-8` nhờ `B = ∇×(A ẑ)`. |
| Xoáy lượng tử GPE | `gpe` (`gpe.rs`) | 64×64, `L = 16`, Strang split-step Fourier `f64`, bẫy điều hòa + barrier con trỏ. Đếm xoáy bằng winding pha trên ô 2×2; norm bảo toàn khi không có `dissipation` và biên hấp thụ. |
| Tách pha Cahn–Hilliard | `cahn_hilliard` (`cahn_hilliard.rs`) | 64×64 tuần hoàn, bán ẩn Fourier: `ĉ^{n+1} = [ĉ^n − a·F̂(c^n)] / [1 + a(1 + κk²)]`, `a = Δt·M·k²`, `F = c³ − 2c`. Bảo toàn `Mean Composition`. |
| Bất ổn định Turing | `turing` (`turing.rs`) | 128×128 tuần hoàn, Gierer–Meinhardt kích hoạt–ức chế (`D_h > D_a`), Euler hiện chia bước con tới 32, kẹp `a∈[0,20]`, `h∈[0.05,40]`. |
| Mạng thích nghi Tero–Nakagaki | `slime_mold` chế độ `maze` (`slime_mold.rs`) | Đồ thị mê cung `48×32`, 30 vòng SOR (`ω = 1.5`) cho áp suất Kirchhoff `c_e = D_e/L_e`, cập nhật `D_e` theo `dD/dt = |Q|^γ − μD` (chuẩn hóa bởi `q_ref` mỗi bước). |
| Đồng bộ Kuramoto | `kuramoto` (`kuramoto.rs`) | `dθ_i/dt = ω_i + (K/deg_i) Σ sin(θ_j − θ_i)`, Euler hiện `h ∈ [0.0005, 0.1]`, topo `all`/`ring`/`random`, tham số trật tự `r = |Σ e^{iθ}|/N`. |
| Thermal hóa FPU | `fpu_chain` (`fpu_chain.rs`) | 128 khối lượng, hai đầu cố định, phi tuyến bậc hai `α` và bậc bốn `β`, Velocity Verlet symplectic (tối đa 220 bước con `h ≤ 0.015`). Theo dõi 32 mode chuẩn và `Recurrence = (q·q0)/(|q||q0|)`. |
| Decoherence lượng tử walk | `quantum_walk` (`quantum_walk.rs`) | 256 vị trí, đồng tiền Hadamard tổng quát `C(θ)` + dịch chuyển có điều kiện, biên hấp thụ. Dephasing pha ngẫu nhiên `U(±decoherence·2.5π)` theo từng vị trí chuyển lan truyền ballistic (`σ ∝ t`) sang khuếch tán (`σ ∝ √t`). |
| Kelvin–Helmholtz & Rayleigh–Taylor | `kelvin_helmholtz` (`kelvin_helmholtz.rs`), `rayleigh_taylor` (`rayleigh_taylor.rs`), preset `mhd/kelvin_helmholtz` | KH dùng xoáy điểm Biot–Savart (RK2 midpoint, làm trơn `ε² = 0.002 + 0.02ν`). RT dùng 96×64 Boussinesq xoáy–dòng, SOR 12 vòng (`ω = 1.75`), công thức Thom ở biên trên/dưới; `Mixing Fraction` làm metric chính. |

## 2. Đề xuất thực nghiệm số và hướng mở rộng

1. **Cộng hưởng ngẫu nhiên (`stochastic_resonance`)**: quét `noise` từ `0.01` đến `1.2` với preset
   `stochastic_resonance` hoặc `kramers_escape` (`drive_amp = 0`, `drive_freq = 0.2`); ghi `Switching Rate`
   và `Synchronization` để vẽ đường cong cộng hưởng. Mở rộng: thêm phép đo SNR qua FFT/lock-in vào
   `metrics()` hoặc xuất chuỗi `mean_hist` / `drive_hist` ra CSV theo bước.
2. **MHD Orszag–Tang (`mhd`)**: so sánh `resistivity` `0.0002` vs `0.02` trên preset `orszag_tang` và
   `current_sheet`; kiểm tra `div B residual` luôn `~0` và xem trao đổi giữa `Magnetic Energy` và
   `Kinetic Energy`. Mở rộng: nâng lưới `N` từ 64 lên 128, thay RK2 bằng RK3 hoặc thêm nhiễu nhỏ vào `A`.
3. **Xoáy GPE (`gpe`)**: chạy `vortex_lattice` với `nonlinearity g` từ 20 đến 160, đổi `view_mode = phase`
   để quan sát lưới xoáy và kiểm tra `Norm (particles)` cùng `Vortices`. Thử `quantum_turbulence` với
   `dissipation > 0` để đo tốc độ hủy cặp xoáy–phản xoáy.
4. **Cahn–Hilliard (`cahn_hilliard`)**: chạy `spinodal` với `kappa ∈ [0.25, 4.0]` và `mobility ∈ [0.1, 4.0]`;
   xác nhận `Free Energy` giảm đơn điệu, `Mean Composition` bất biến và `Interface Length` / `Domain Count`
   phản ánh đồng thô hóa. Mở rộng: xuất trường `c` theo thời gian để ước lượng luật `L(t) ~ t^{1/3}`.
5. **Turing (`turing`)**: so sánh `spots`, `stripes`, `labyrinth`, `holes`, `self_rep` khi quét `feed_rate`
   và tỉ số `diff_h / diff_a`; theo dõi `Pattern Contrast` tăng từ trạng thái gần đồng nhất.
6. **Tero–Nakagaki (`slime_mold`, preset `maze`)**: quét `flow_gamma` (`1.0..2.5`) và `mortality`
   (`0.05..1.0`); đối chiếu `Path Length` giảm theo thời gian và `Active Veins` thu gọn. Theo
   `docs/slime-mold-model-review.md`, mô hình hiện mới tái hiện mê cung một cặp nguồn–đích, chưa có mạng
   đa đầu cuối như Tero (2010); hướng mở rộng tự nhiên là thêm nhiều nguồn/đích và phép giải SOR có
   kiểm tra residual.
7. **Kuramoto (`kuramoto`)**: trên topo `all`, quét `coupling K` (`0.2..8.0`) với `N = 80..200` để định vị
   ngưỡng chuyển pha `K_c` qua `Order Parameter r`; so sánh `ring` và `random` (đặc biệt preset `chimera`
   và `traveling`). Mở rộng: thêm ma trận liên kết tùy ý hoặc bước tích phân RK4 thay Euler hiện.
8. **FPU (`fpu_chain`)**: chạy `alpha_chain` và `beta_chain` đến khi `Recurrence` chạm đáy rồi hồi phục;
   so sánh thời gian chia sẻ năng lượng giữa `alpha` và `beta`. Kiểm tra `Energy Drift` với `damping = 0`.
   Mở rộng: thêm nhiệt kế Nosé–Hoover hoặc đo năng lượng từng mode để kiểm tra equipartition.
9. **Quantum walk (`quantum_walk`)**: so sánh `hadamard_ballistic` (`decoherence = 0`) với `decoherent`
   (`decoherence = 0.12`); vẽ `Spread (σ)` theo `Steps` để thấy độ dốc `σ ~ t` chuyển sang `√t`, đồng
   thời kiểm tra `Norm` bảo toàn. Mở rộng: thêm dephasing tách biệt cho thành phần `L` và `R`, hoặc
   biên tuần hoàn.
10. **KH & RT (`kelvin_helmholtz`, `rayleigh_taylor`)**: trong KH, so sánh `low_noise` vs `strong_shear`
    và biến thiên `viscosity` (điều khiển `ε²`); trong RT, quét `atwood` (`0.1..0.95`) và `viscosity`
    (`0.005..0.2`), theo dõi `Mixing Fraction`. Mở rộng: thay biên `[-1.5, 1.5]` hộp cứng của KH bằng
    miền tuần hoàn hoặc bổ sung trường vận tốc nền.

## 3. Xuất dữ liệu CSV và tái lập bằng `aether-cli`

- Liệt kê và kiểm tra tham số/preset trước khi chạy:
  `aether-cli info <sim_id>` hoặc `aether-cli list --category <cat>`.
- Chạy nhanh và lấy metric dạng CSV (`key,value`) sau `N` bước:
  `aether-cli metrics <sim_id> --steps 500 --dt 0.0166667 --preset <preset> --width 800 --height 600 --format csv`
  (dùng `--format json` cho pipeline tự động). Lưu ý `metrics` chỉ in ảnh chụp cuối cùng; muốn chuỗi
  thời gian CSV, hãy gọi `Simulation::step` / `metrics()` trong một harness Rust nhỏ hoặc chạy CLI
  với nhiều giá trị `--steps` khác nhau.
- Xuất báo cáo năng lượng/norm của toàn bộ 89 sim: `aether-cli report out.json`; kiểm tra hội tụ bước
  thời gian: `aether-cli convergence`; xuất ảnh trường: `aether-cli render <sim> <steps> <out.ppm> <preset>`.
- Khi sửa nguồn (tham số, preset, công thức hoặc thêm metric), giữ nguyên quy ước `Simulation` trong
  `crates/aether-core/src/engine/mod.rs`: dùng `f64` cho đại lượng bảo toàn/diagnostic, `f32` cho lưới
  trường nếu cần tốc độ 60 FPS, và cập nhật `meta()` cùng tài liệu tương ứng.

## 4. Dùng bộ kiểm thử kiểm chứng làm thước đo tái lập

- **Kiểm thử vật lý xuyên mô phỏng** (`crates/aether-core/tests/physics_validation.rs`) chứa các kiểm tra
  tái lập trực tiếp cho từng chủ đề: `mhd_preserves_div_b_energies_decay_with_resistivity_and_orszag_tang_evolves`,
  `gpe_conserves_norm_and_evolves_vortex_and_dipole_presets`,
  `stochastic_resonance_noise_and_drive_response`,
  `cahn_hilliard_mean_composition_conserved_and_free_energy_decays`,
  `turing_pattern_contrast_grows_from_near_uniform_state`,
  `slime_mold_conductance_prunes_to_shortest_path`, `slime_mold_streaming_phase_sync`,
  `kelvin_helmholtz_enstrophy_finite_and_circulation_conserved`,
  `rayleigh_taylor_mixing_grows_and_presets_stay_finite`,
  `fpu_chain_conserves_energy_and_recurs`, `quantum_walk_norm_and_ballistic_spread` và
  `quantum_walk_decoherence_reduces_spread`.
- **Unit test trong module** (`#[cfg(test)]` trong `src/sims/*.rs`) khóa các bất biến số học cục bộ, ví dụ
  `mhd::tests::div_b_near_zero` (`< 1e-8`), `cahn_hilliard::tests::mean_composition_conserved`,
  `stochastic_resonance::tests::higher_noise_increases_switching`,
  `quantum_walk::tests::decoherence_suppresses_spread`.
- **Bất biến toàn hệ** (`crates/aether-core/tests/sim_invariants.rs` và `tests/slime_mold_behavior.rs`) quét
  mọi preset và biên tham số để chắc chắn metric hữu hạn và không có NaN/Inf.
- Quy trình kiểm chứng khi mở rộng mã: (1) chạy `aether-cli validate` và `aether-cli fuzz 4` để kiểm tra
  ổn định nhanh; (2) chạy các test trong `physics_validation.rs` liên quan bằng `cargo test`; (3) thêm
  test hồi quy mới kiểm tra định luật bảo toàn hoặc dấu hiệu vật lý mà bạn vừa khảo sát.
- **Cảnh báo phương pháp luận**: Aether ưu tiên tương tác 60 FPS nên nhiều sim kẹp trường/vận tốc và số bước
  con, giải Poisson bằng SOR xấp xỉ (10–30 vòng) hoặc dùng `f32` cho lưới; trước khi so sánh định lượng
  với thực nghiệm hoặc lý thuyết tiệm cận, hãy kiểm tra hội tụ theo `dt` và kích thước lưới.
