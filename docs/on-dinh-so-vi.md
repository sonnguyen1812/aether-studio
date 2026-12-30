# Hướng dẫn thực hành ổn định số trong Aether

Tài liệu này là kim chỉ nam thực dụng khi thêm hoặc sửa một mô phỏng trong `crates/aether-core/src/sims/`.
Mọi hằng số dưới đây được trích trực tiếp từ mã nguồn hiện có; phần lý thuyết nền nằm ở
[phuong-phap-so-vi.md](phuong-phap-so-vi.md).

## 1. Nguyên tắc chung

- `AetherEngine` gọi `step(dt)` mỗi khung hình (mặc định 60 Hz, `dt ≈ 1/60`). Sim **không được giả định**
  `dt` luôn dương hay hữu hạn — luôn mở đầu bằng guard kiểu `wave.rs`:
  `if !dt.is_finite() || dt <= 0.0 { return; }` (tương tự `molecular_dynamics.rs`, `rayleigh_benard.rs`).
- Lưới trường dùng `f32` để tiết kiệm băng thông; hệ tích phân quỹ đạo, MD, GPE, Cahn–Hilliard, SPH dùng `f64`.
  Khi chuyển đổi tham số từ UI (`f64`) sang vòng lặp `f32`, hãy đặt tên biến rõ ràng (`h`, `c2dt2`, `gdt`)
  như `wave.rs::step_sub` để tránh ép kiểu ngầm.
- `time_scale` là tham số người dùng (thường `0.1–3.0`, có sim tới `4.0/8.0`). Mọi phép tính bước phải
  nhân `dt * time_scale` rồi **kẹp lại** trước khi chia bước con.

## 2. Điều kiện CFL và chọn bước thời gian

- **Sóng 2D (`wave.rs`)**: CFL đích `max_courant = 0.45`. Số bước con tính động:
  `raw_steps = ceil(wave_speed * total_dt / 0.45)` rồi `clamp(1, 64)`; `sub_dt = total_dt / n_sub`.
  `total_dt = dt.clamp(0.0, 0.05) * time_scale`. Nếu tăng `c` hoặc `time_scale`, sim tự tăng bước con
  thay vì nổ; nhưng vì trần 64 bước, đừng để `c·total_dt > 64·0.45` (`wave_speed ≤ 260`, `dt ≤ 0.05`,
  `time_scale ≤ 3.0` trong mã hiện tại vẫn nằm trong biên).
- **Maxwell 2D FDTD (`maxwell_2d.rs`)**: `C = 0.5` (hệ số trường), `h_max = 0.7 / √2 / C ≈ 0.99`.
  Bước thực tế: `h = (dt.max(0) * time_scale * 8.0).min(0.99).min(h_max)`, mỗi khung chạy đúng **4 vòng**
  cập nhật `Hx → Hy → Ez`. Đây là CFL Yee 2D chuẩn `c·h ≤ 1/√2`; phần `0.7` là biên an toàn.
- **Rayleigh–Bénard (`rayleigh_benard.rs`)**: giới hạn khuếch tán+tường minh
  `h_max = min(0.18 * DX² / max(ν, 1e-4), 0.02)` với `DX = 1/40`, `ν = √(Pr/Ra)·max(10·viscosity, 0.1)`.
  `substeps = ceil(total / h_max).clamp(1, 64)`, `total = dt * time_scale * 0.4`.
  Lưu ý `0.18` nhỏ hơn ngưỡng ổn định lý thuyết `0.25` của 5 điểm khuếch tán — chừa đệm cho phi tuyến.
- **MD Lennard-Jones (`molecular_dynamics.rs`)**: bước không cố định từ `dt` khung mà tích lũy
  `accum += dt * time_scale`, rồi chạy while `accum >= h` với `h = self.dt.max(0.0005)`, tối đa **12 bước**
  mỗi khung; nếu `accum > h * 12` thì xả `accum = 0.0` để tránh tụt hậu vô hạn khi treo tab.
- **FPU chain (`fpu_chain.rs`)**: `h_total = dt * time_scale * 60`, `nsub = ceil(h_total / 0.015).clamp(1, 220)`,
  `h = h_total / nsub`. Trần 220 bước là cao nhất trong các sim, vì chuỗi 128 khối rất rẻ.
- **SPH (`sph.rs`)**: `dt = (self.dt * time_scale).clamp(0.0001, 0.02)` (tham số UI `0.0005–0.008`).
  Bước phụ thuộc trực tiếp vào `h_rad` và `stiffness`; nếu nâng `k` lên 1200 mà giữ `dt` lớn, hãy giảm `dt`.
- **Split-step / phổ**: `gpe.rs` dùng `dt` UI `0.005–0.08` (mặc định `0.02`), 3 bước Strang
  (kinetic nửa → potential đủ → kinetic nửa), không chia bước con; `cahn_hilliard.rs` kẹp
  `dt_sim = (dt * time_scale).clamp(1e-4, 0.5)`.
- **Kelvin–Helmholtz (`kelvin_helmholtz.rs`)**: `h = dt * time_scale`, RK2 midpoint; không chia bước con
  mà giới hạn dịch chuyển mỗi bước `(h * k2).clamp(-0.15, 0.15)`.

## 3. SOR và phương trình elliptic

- `rayleigh_benard.rs` giải `∇²ψ = −ω` bằng SOR **10 vòng** mỗi bước con, hệ số giãn `1.7`:
  `psi[i] += 1.7 * (target - psi[i])`, biên `ψ = 0` ở hai bản, tuần hoàn theo `x`.
  SOR ở đây là xấp xỉ có chủ đích: chưa hội tụ trọn mỗi bước, nhưng qua nhiều bước con `ψ` vẫn đủ mượt
  vì vế phải `ω` biến thiên chậm hơn nhiều so với 10 vòng.
- Cùng công thức nhưng số vòng khác ở `rayleigh_taylor.rs` (12 vòng, `ω_relax = 1.75`, kẹp `|ψ| ≤ 500`)
  và `slime_mold.rs::step_maze` (30 vòng, `ω = 1.5`); `electrostatic.rs` dùng SOR cho Poisson/Laplace.
- Nguyên tắc: `ω_relax` phải nằm trong `(1, 2)`; tiến gần 2 hội tụ nhanh hơn nhưng dễ mất ổn định khi
  lưới lớn hoặc biên tuần hoàn. Khi thêm một vòng SOR, luôn kẹp trường kết quả tương tự RB/RT.
- Vì SOR không chính xác tuyệt đối, `∇·u = 0` chỉ đạt xấp xỉ; hãy kiểm tra bằng `max_speed` và
  `kinetic` (đã có sẵn trong `metrics()`) thay vì kỳ vọng bảo toàn chính xác.

## 4. Ổn định khuếch tán và biên hấp thụ

- **Cahn–Hilliard (`cahn_hilliard.rs`)**: sơ đồ Fourier bán ẩn ổn định tuyến tính vô điều kiện:
  `a = dt_sim * M * k²`, `ĉ^{n+1} = (ĉ^n − a·F̂)/(1 + a(1 + κk²))`, `F = c³ − 2c`.
  Phần bậc 4 `κk²` hoàn toàn ẩn; nhưng phần phi tuyến `c³` đánh giá tường minh nên vẫn cần
  `dt_sim` hữu hạn (`≤ 0.5`). Số lượng tử `c` giữ `f64` để sai số làm tròn không tích lũy khi coarsening.
- **LBM (`fluid.rs`)**: tham số nhớt `ω ∈ [0.6, 1.9]` (mặc định `1.72`), `ν = (1/ω − 0.5)/3`.
  Tránh `ω → 2` (ν → 0, mất ổn định) — UI đã kẹp trên 1.9. Vận tốc kẹp `±0.3` giữ Mach thấp;
  `rho < 1e-4` trong ô được thay bằng trạng thái nghỉ `ρ=1, u=0`.
- **Biên hấp thụ rẻ**:
  - `wave.rs`: `WALL_SOLID` cố định `u = 0`, vành `WALL_SPONGE` nhân `0.94` mỗi bước (bề dày
    `clamp(min(w,h)/28, 10, 28)` ô); ngoài cùng Dirichlet 0 hoặc Neumann gương.
  - `maxwell_2d.rs`: sponge dày `SPONGE = 6` ô với `damp = 1 − 0.28·t²`, `t` giảm tuyến tính từ 1 ở mép.
  - Khi sponge quá mỏng hoặc quá yếu, sóng phản xạ lại thành nguồn nhiễu tích lũy — dấu hiệu là
    năng lượng không giảm dù nguồn đã tắt.
- **GPE (`gpe.rs`)**: `potential_step` nhân `damp = exp(-dissipation * dt_step)` để mô phỏng tiêu tán;
  `dissipation = 0` cho chế độ unitary, nơi chuẩn `‖ψ‖²` phải bảo toàn tới sai số làm tròn FFT.

## 5. Kẹp trường, van an toàn và làm mềm dị thể

- **FPU (`fpu_chain.rs`)**: `force_at` trả `f.clamp(-400, 400)` và `0.0` nếu không hữu hạn;
  sau mỗi nửa bước Verlet, `q[i]` và `v[i]` được kẹp `±60`, nếu `!is_finite()` thì gán `0.0`;
  giảm chấn `damp = (1 - damping * h).clamp(0, 1)`. Đây là ví dụ guard ba lớp (lực → trạng thái → NaN).
- **GPE (`gpe.rs`)**: sau khi cấy xoáy/dipole gọi `normalize()` để giữ `‖ψ‖²` chuẩn hóa; `g ≤ 200`;
  `update_diagnostics` tính `norm`, `energy`, `peak` mỗi bước để người dùng thấy bất thường ngay.
- **Rayleigh–Bénard (`rayleigh_benard.rs`)**: `nv[i] = nw.clamp(-200, 200)`, `nt[i] = n_t.clamp(-0.2, 1.2)`,
  `nusselt.clamp(0, 50)`; nhiệt độ khởi tạo kẹp `[0, 1]`. Biên nhiệt `y=0 -> 1.0`, `y=GY-1 -> 0.0`.
  `Ra·buoyancy` lấy `max(100)` để tránh chia cho 0; `Pr ≥ 0.05`.
- **Maxwell (`maxwell_2d.rs`)**: `Ez` kẹp `±20` ở cả vòng cập nhật, nguồn và thao tác chuột;
  `eps.max(0.2)` tránh chia cho 0 khi người dùng xóa điện môi.
- **LBM (`fluid.rs`)**: `ux, uy` kẹp `±0.3` (splash `±0.35`), `rho` khi splash kẹp `[0.5, 1.5]`,
  nhuộm `clamp(0, 1.5)` và suy giảm `0.999` mỗi bước; `render_field` thay giá trị không hữu hạn bằng `0.0`.
- **Kelvin–Helmholtz (`kelvin_helmholtz.rs`)**: làm mềm lõi xoáy `eps2 = 0.002 + 0.02·viscosity ≥ 2e-3`
  (tránh `1/r²` nổ khi hai xoáy trùng nhau); `dx, dy` kẹp `±0.15`; cả xoáy và tracer kẹp `[-1.5, 1.5]`.
- **SPH (`sph.rs`)**: bỏ qua cặp `r² < 1e-9`; `r.max(1e-6)` ở mẫu số; mật độ sàn `rho0 * 0.25` với
  `rho0 = max(0.6·mean_rho, 1e-5)`; áp suất `max(0, k·250·(ρ − ρ0))`; nhớt kẹp `.min(4.0)`;
  tốc độ kẹp `900`; tường đàn hồi hệ số `0.35`; nếu tọa độ không hữu hạn thì đưa về giữa khung.
- **MD (`molecular_dynamics.rs`)**: `FMAX = 450`; làm mềm `r² ≥ 0.36` (`inv_r2 = 1/r2.max(0.36)`);
  cắt lực tại `rc2 = max(cutoff, 1.2)²`; nếu `v² > 4e4` hoặc không hữu hạn thì co về `200`;
  Berendsen `λ = sqrt(max(1 + (h/0.18)(T/T_inst − 1), 0.05)).clamp(0.7, 1.3)` và bỏ qua khi `T_inst <= 1e-8`.

## 6. RNG tất định

- Sim có yếu tố ngẫu nhiên luôn lưu `seed: u64` và khởi tạo RNG trong `reset()` để cùng seed cho cùng
  kết quả: `kelvin_helmholtz.rs`, `fpu_chain.rs`, `sph.rs` dùng `Rng::new(seed.max(1))`;
  `cahn_hilliard.rs` tạo `Rng::new(self.seed)` trong `init_field()`.
- Một số sim tự cài RNG không phụ thuộc crate ngoài:
  - `rayleigh_benard.rs`: LCG 64-bit với `6364136223846793005`, `1442695040888963407`, lấy `(state >> 11) / 2^53`;
    `rng_state` đặt lại thành `seed + 1` trong `reset()`.
  - `gpe.rs` và `molecular_dynamics.rs`: xorshift64 (`^= <<13; ^= >>7; ^= <<17`), lấy `>> 11` chia `2^53`.
    GPE trộn seed bằng `seed ^ 0x9e37_79b9_7f4a_7c15` — hãy giữ nguyên hằng số này khi sửa để không
    làm đổi preset `quantum_turbulence`.
- MD khởi tạo `rng = seed * 6364136223846793005 + 1442695040888963407` trong `reset()`, và dùng
  Box–Muller `sqrt(-2 ln u1) · cos(2π u2)` (với `u1.max(1e-12)`) cho Langevin; nếu thêm chỗ gọi RNG mới,
  phải đảm bảo nó nằm sau khởi tạo seed hoặc trong `reset()`, không trong `step()` ngoài thermostat.

## 7. Chẩn đoán mất ổn định (NaN / nổ giá trị)

1. **Dấu hiệu sớm**: `peak`/`energy` trong `metrics()` tăng theo cấp số nhân dù nguồn tắt; `norm` GPE trôi;
   `Temperature` MD vọt lên hàng chục; trường hiển thị kẹt ở biên colormap.
2. **Kiểm tra ngay**: `f32::is_finite()` / `f64::is_finite()`. Mọi test hiện có (`wave::energy_stays_bounded…`,
   `maxwell_2d::double_slit_bounded_and_energetic`, `kelvin_helmholtz::enstrophy_finite_and_positions_bounded`,
   `fpu_chain::energy_is_conserved`, `sph::particles_finite_and_bounded`, `molecular_dynamics::crystal_ordered_gas_finite`,
   `gpe::norm_conserved_and_density_nonuniform`, `cahn_hilliard::spinodal_decomposes`) đều có câu kiểm tra
   `all(|v| v.is_finite())` và biên trên. Khi thêm sim mới, hãy chép ít nhất một test dạng này.
3. **Quy trình khoanh vùng**:
   - Thu nhỏ `dt` (hoặc `time_scale`) 2× và chạy lại: nếu ổn định → lỗi CFL/bước tường minh.
   - Đặt `damping`/`viscosity`/`dissipation` lớn hơn: nếu hết nổ → dao động tần số cao chưa được lọc.
   - Tắt nguồn/popper (`pointer`): nếu nổ từ trạng thái tĩnh → lỗi khởi tạo hoặc chia cho 0 (`rho`, `r`, `eps`).
   - Kiểm tra thứ tự `clamp` sau cùng: giá trị NaN đi qua `.clamp(-a, a)` vẫn là NaN, nên phải test
     `is_finite()` **trước** khi kẹp (như `fpu_chain.rs` đang làm).
4. **Nguyên nhân thường gặp trong Aether**:
   - Quên kẹp `time_scale` hoặc `dt` từ UI → bước vượt CFL khi người dùng kéo thanh trượt.
   - Khoảng cách giữa hai hạt/xoáy tiến về 0 mà không có làm mềm (`eps2` / `r2.max(...)`).
   - Chia cho `rho` hoặc `eps` chưa có sàn (`rho < 1e-4`, `eps.max(0.2)`).
   - `ω_relax` SOR ≥ 2 hoặc số vòng quá ít khiến lưới `ψ` dao động qua lại mỗi bước.
   - Đổi thứ tự gọi `fft2d`/chuẩn hóa trong split-step (GPE/Cahn–Hilliard) làm lệch pha chuẩn.
