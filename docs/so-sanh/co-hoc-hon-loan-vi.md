# So sánh 15 mô phỏng Cơ học & Hỗn loạn (Aether)

Tài liệu tổng hợp 15 mô phỏng thuộc nhóm cơ học, cơ học hỗn loạn, hấp dẫn và thống kê trong `crates/aether-core/src/sims/`. Toàn bộ phương pháp số, tham số, preset và chỉ số đo được trích trực tiếp từ mã nguồn Rust (`META`, `CONTROLS`, `PRESETS`, `step`, `metrics`), không bổ sung chỉ số ngoài mã.

## 1. Phân loại tổng quan

- **Theo danh mục**: `Chaos` (7 mô phỏng: `pendulum`, `magnetic_pendulum`, `billiards`, `lorenz`, `rossler_attractor`, `chua_circuit`, `chaos_map`), `Mechanics` (6: `double_pendulum`, `coupled_pendulums`, `cloth`, `elastic_beam`, `rigid_body`, `fpu_chain`), `Gravity` (1: `three_body`), `Statistical` (1: `galton`).
- **Theo phương pháp tích phân**: RK4 (`pendulum`, `double_pendulum`, `magnetic_pendulum`, `rigid_body`, `lorenz`, `rossler_attractor`, `chua_circuit`); Velocity-Verlet (`coupled_pendulums`, `three_body`, `fpu_chain`); Verlet + ràng buộc lặp (`cloth`, `elastic_beam`); phản xạ đàn hồi hình học (`billiards`); ánh xạ rời rạc không có `dt` (`chaos_map`); mô phỏng ngẫu nhiên có seed (`galton`).
- **Điểm đáng chú ý**: hai mô phỏng cùng tên hiển thị "Double Pendulum Chaos" nằm ở hai danh mục khác nhau (`pendulum` → Chaos, `double_pendulum` → Mechanics); `lorenz` gộp 4 attractor 3D gồm cả Rössler, trong khi `rossler_attractor` là mô phỏng Rössler độc lập.

## 2. Bảng ma trận so sánh

| Mô phỏng | Danh mục | Phương pháp số | Tham số chính | Preset tiêu biểu | Chỉ số đo |
|---|---|---|---|---|---|
| `pendulum` (Con lắc kép – ghost ensemble) | Chaos | RK4 chia bước nhỏ (`h ≤ 0.004`, tối đa 16 bước) cho hệ chính và tối đa 7 ghost lệch `1e-4`–`1e-3` | `m₁, m₂` (0.2–5 kg), `l₁, l₂` (0.3–2 m), `g` (0.5–20 m/s²), `damping` (0–2 s⁻¹), `trail_length`, `sensitivity_ghosts` (0–7) | Classic Chaotic, Near-Periodic, High Energy, Coupled Pair / Sensitivity, Swarm of 5 | Total Energy (J), Energy Drift (%), Max Divergence (m), Lyapunov λ (s⁻¹), Pendulums, Time (s) |
| `double_pendulum` (Con lắc kép Lagrangian) | Mechanics | RK4 chia bước (`≤ 0.002`, tối đa 64 bước) + quỹ đạo bóng (`Δθ₁ = 1e-6`) ước lượng Lyapunov | `m₁, m₂` (0.2–5), `l₁, l₂` (0.3–2), `g` (0–20), `damping` (0–1), `θ₁, θ₂` (±180°), `trail_length`, `time_scale` (0.1–3) | Chaotic, Small Oscillation, Full Flip, High Energy, Near Separatrix | Energy (`E/E₀`), Max Angle, Tip Speed, Lyapunov Estimate, Steps |
| `coupled_pendulums` (Chuỗi con lắc liên kết) | Mechanics | Velocity-Verlet, 4 substep (`h ≤ 0.01`), chuỗi mở 8–48 con lắc | `count` (8–48), `coupling κ` (0–1), `g` (1–15), `damping` (0–0.3), `amplitude` (1–60°), `initial_mode` | Fundamental Mode, Second Mode, Energy Beat, Localized Wavepacket, Random Phases | Total Energy, Max Angle, Mean Angle, Steps |
| `magnetic_pendulum` (Con lắc từ trường) | Chaos | RK4 (`h ≤ 0.004`, tối đa 8 bước); lưới basin `24×18` (432 điểm) bằng Euler 90 bước `dt = 0.02` | `magnet_strength` (0.5–12), `magnet_radius` (0.2–1.2), `damping` (0–1), `gravity_pull` (0–2), `initial_x/y`, `show_basins` | Three Magnets, Fractal Basins, Two Magnets, Driven Swirl, Chaotic Swarm | Speed, Energy, Nearest Magnet, Distance, Trail, Steps |
| `cloth` (Vải khối lượng–lò xò) | Mechanics | Verlet + ràng buộc lò xò lặp (1–12 vòng; cấu trúc, cắt, uốn) + va chạm sàn/cầu/tự va chạm | `cols, rows` (4–32), `stiffness` (0.05–1), `g` (0–25), `wind` (±18), `turbulence` (0–2), `damping` (0–0.4), `pressure` (-1.5–3), `tear_strength` (0–6) | Hanging Curtain, Flag in Wind, Balloon Inflate, Curtain Drop, Torn Strip | Nodes, Springs, Broken Springs, Kinetic E, Max Speed, Strain Ratio, Center of Mass, Mean Depth, Wind, Pressure |
| `elastic_beam` (Thanh đàn hồi / uốn dọc) | Mechanics | Verlet + lực uốn sai phân bậc 2 + 4 vòng ràng buộc độ dài đoạn (4 substep/frame) | `stiffness` (0.1–12), `compression` (0–0.6), `damping` (0–0.4), `gravity` (0–1500), `drive_amp` (0–60), `drive_freq` (0.2–4), `node_count` (12–64) | Cantilever Sag, Buckling Column, Bridge Span, Driven Oscillator, Snap Arch | Max Deflection (px), End Shortening (px), Max Curvature, Energy, Mode, Steps |
| `rigid_body` (Vật rắn 3D) | Mechanics | RK4 phương trình Euler + quaternion (4 substep, chuẩn hóa `q` mỗi bước) | `inertia1/2/3` (0.2–6), `spin1/2/3` (±8), `damping` (0–0.5), `gravity_torque` (0–5), `auto_rotate` | Dzhanibekov Flip, Stable Spin, Tumbling Box, Asymmetric Top, Precessing Gyro | `\|ω\|`, Rotational energy, Angular momentum L, Quat norm error, Steps |
| `billiards` (Bi-a hỗn loạn) | Chaos | Vị trí Euler + phản xạ đàn hồi hình học (16 substep), cặp quỹ đạo lệch `1e-5` tái chuẩn hóa khi `d > 0.05`, mặt cắt Poincaré | `table` (sinai/stadium/circular/mushroom/triangle), `ball_speed` (0.2–4), `obstacle_radius` (0.05–0.35), `show_pair`, `show_section` | Sinai Billiard, Stadium (Bunimovich), Circular (Integrable), Mushroom, Lyapunov Pair | Table, Speed `\|v\|`, Bounces, Wall Hits (tường/chướng ngại), Divergence, Lyapunov λ |
| `galton` (Bàn Galton & Monte Carlo) | Statistical | Mô phỏng ngẫu nhiên rời rạc theo lưới chốt (RNG có seed), Monte Carlo ước lượng π, bước ngẫu nhiên 2D, kiểm định Chi² | `rows` (4–16), `balls_per_frame` (1–24), `bias` (0–1), `speed` (0.25–3), `mode` (galton/monte_carlo_pi/random_walk), `show_curve` | Fair Galton, Biased Board, Wide Board, Gaussian Fit, Monte Carlo Pi | Balls Landed, Mean Bin, Std Dev, Max Bin, Chi² Error (Galton); Pi Estimate, Abs Error (Monte Carlo); Mean Radius (Random Walk) |
| `three_body` (Bài toán ba vật) | Gravity | Velocity-Verlet, 8 substep (`h ≤ 0.002`), làm mềm hấp dẫn `ε` | `G` (0.1–5), `m1/m2/m3` (0.1–5), `softening` (0.01–0.3), `time_scale` (0.1–3), `trail_length` (20–1200) | Figure-Eight Choreography, Lagrange Triangle, Chaotic Scattering, Hierarchical Binary, Pythagorean Problem | Energy (`E/E₀`), Momentum, Min Distance, Steps |
| `fpu_chain` (Chuỗi phi tuyến FPU) | Mechanics | Velocity-Verlet trên `N = 128` nút biên cố định (`f32`, substep `≤ 0.015`) + phổ năng lượng 32 mode Fourier | `alpha` (0–1), `beta` (0–1), `damping` (0–0.05), `time_scale` (0.1–3), `view_mode` (displacement/velocity/energy) | Alpha FPU, Beta FPU, Localized Wavepacket, Thermalized Bath, Fermi Recurrence | Total/Kinetic/Potential Energy, Energy Drift (%), Recurrence, Mode Energy Spread, Max Displacement, Steps |
| `lorenz` (Strange Attractors 3D) | Chaos | RK4 cho trạng thái + vector tiếp tuyến Jacobian (Benettin, 4 bước/frame, warmup 600 bước) cho 4 attractor | `attractor` (lorenz/rossler/aizawa/thomas), `σ` (0.05–30), `ρ` (0.1–80), `β` (0.05–8), `dt` (0.0005–0.02), `zoom`, `auto_rotate` | Lorenz Butterfly, Rössler Spiral, Aizawa Bubble, Thomas Cyclone, Lorenz Wide Wing | Attractor, Position, Speed `\|v\|`, Divergence, Lyapunov λ, Time |
| `rossler_attractor` (Hệ Rössler) | Chaos | RK4 cố định 12 substep/frame (`h ≤ 0.008`), kẹp biên `±58` | `a` (0.05–0.4), `b` (0.05–1), `c` (1–12), `time_scale` (0.1–3), `trail_length` (50–2000), `seed` | Classic Rössler, Period Doubling, Funnel Chaos, Möbius Band, Sparse Chaos | x, y, z, Speed, Steps |
| `chua_circuit` (Mạch Chua) | Chaos | RK4 chia bước (`h ≤ 0.005`), diode tuyến tính từng đoạn `f(x)`, kẹp biên `±20` | `α` (5–20), `β` (10–40), `m₀` (-2..-0.2), `m₁` (-1..-0.01), `time_scale` (0.1–3), `trail_length` (50–2000) | Double Scroll, Single Scroll, Periodic Orbit, Funnel, Alternate Chaos | x, y, z, Speed, Steps |
| `chaos_map` (Ánh xạ hỗn loạn) | Chaos | Ánh xạ rời rạc (không có `dt`; tính lại khi đổi tham số), Lyapunov qua cặp orbit lệch `eps = 1e-7` + tái chuẩn hóa | `map` (logistic/henon/standard/tent), `r/a/K` (0–6.5), `x0` (0.001–0.999), `iterations` (10–1000), `transient` (0–1000), `view` (bifurcation/cobweb/lyapunov) | Logistic Bifurcation, Period Doubling, Chaos & Windows, Hénon Attractor, Cobweb Plot | Map, r/a/K, Lyapunov λ, Orbit Mean, Regime (Chaotic / Period-n), Points Plotted |

## 3. Bảo toàn, độ chính xác và cơ chế đo Lyapunov

| Nhóm đo lường / bảo toàn | Mô phỏng | Cơ chế trong mã nguồn |
|---|---|---|
| Năng lượng & sai lệch (%) | `pendulum`, `double_pendulum`, `coupled_pendulums`, `fpu_chain`, `three_body` | `pendulum` và `fpu_chain` báo trực tiếp `Energy Drift` (%); `double_pendulum` và `three_body` báo tỷ số `E/E₀`; `coupled_pendulums` báo tổng năng lượng dạng `f64` |
| Mô-men động lượng & chuẩn hóa quaternion | `three_body`, `rigid_body` | `three_body` đo độ lớn tổng động lượng 2D; `rigid_body` đo `Angular momentum L` và `Quat norm error` sau khi chuẩn hóa mỗi bước |
| Lyapunov qua ghost / quỹ đạo bóng | `pendulum`, `double_pendulum` | `pendulum` lấy cực đại khoảng cách đỉnh giữa hệ chính và ghost (`ln(d/d₀)/t`); `double_pendulum` làm trơn mũ với quỹ đạo bóng lệch `Δθ₁ = 1e-6` |
| Lyapunov qua cặp orbit + tái chuẩn hóa | `billiards`, `chaos_map` | `billiards` lệch vị trí `1e-5`, tái chuẩn hóa về `1e-5` khi `d > 0.05`; `chaos_map` dùng `eps = 1e-7` theo từng bước rời rạc |
| Lyapunov qua không gian tiếp tuyến Jacobian | `lorenz` | Tích phân đồng thời vị trí và vector tiếp tuyến bằng RK4, cộng `ln(|v|)` sau mỗi bước `dt` rồi chuẩn hóa `|v| = 1` |
| Không báo Lyapunov (chỉ tọa độ & tốc độ) | `magnetic_pendulum`, `rossler_attractor`, `chua_circuit` | `magnetic_pendulum` dùng `Speed` làm chỉ số chính kèm năng lượng và nam châm gần nhất; `rossler_attractor` báo `z`, `chua_circuit` báo `x` |
| Lưới pha & mặt cắt Poincaré | `pendulum`, `double_pendulum`, `billiards`, `rossler_attractor`, `chua_circuit` | `pendulum` vẽ inset `(θ₂, ω₂)`, `double_pendulum` vẽ inset `(θ₁, ω₁)`, `billiards` lưu tối đa 360 điểm mặt cắt, `rossler_attractor`/`chua_circuit` vẽ inset 2D `x–y` |
| Phổ mode & thống kê | `fpu_chain`, `galton` | `fpu_chain` chiếu `q, v` lên 32 mode sin Fourier để tính `Mode Energy Spread`; `galton` tính `Mean Bin`, `Std Dev`, `Chi² Error` hoặc `Pi Estimate` / `Mean Radius` tùy `mode` |

## 4. Ghi chú so sánh và khác biệt chính

### 4.1. Con lắc kép: cùng hiện tượng, hai góc nhìn
- `pendulum` thuộc **Chaos**: dùng bộ ghost tối đa 7 quỹ đạo lệch nhỏ, tính `Max Divergence` và `Lyapunov λ` trực tiếp, theo dõi `Energy Drift` và phase-space inset `(θ₂, ω₂)`.
- `double_pendulum` thuộc **Mechanics**: nhấn mạnh điều kiện đầu (`θ₁, θ₂`), `time_scale`, `Tip Speed`, `Max Angle` và chỉ dùng một quỹ đạo bóng cho `Lyapunov Estimate`.
- `pendulum` cho phép `gravity` thấp tới `0.5 m/s²` và `damping` tới `2 s⁻¹`, còn `double_pendulum` cho `gravity = 0` nhưng `damping ≤ 1`.
- `coupled_pendulums` mở rộng sang chuỗi N con lắc nối lò xò yếu (`κ`), minh họa nhịp đập năng lượng và gói sóng phân tán thay vì hỗn loạn đơn lẻ.
- Cả hai đều hỗ trợ vẽ dấu vết đỉnh con lắc (`trail_length` tới 600) nhưng `pendulum` gắn `primary_metric` với `Max Divergence`, còn `double_pendulum` ưu tiên `Energy` (`E/E₀`).

### 4.2. Hỗn loạn hình học, lưới pha và ánh xạ rời rạc
- `billiards` bảo toàn tốc độ (`|v| = const`): so sánh trực tiếp bàn hỗn loạn (Sinai, Stadium, Mushroom, Triangle) với bàn tích phân được (Circular), kèm mặt cắt Poincaré và cặp quỹ đạo Lyapunov.
- `magnetic_pendulum` kết hợp quỹ đạo 2D dưới lực hút từ của 2–3 nam châm với lưới basin `24×18`; preset `driven_swirl` thêm lực cưỡng bức tuần hoàn `0.9·sin(1.8t)`.
- `chaos_map` là hệ rời rạc thuần túy (`step()` rỗng): đổi tham số kích hoạt `recompute()` để vẽ phân nhánh, cobweb hoặc đường Lyapunov; hỗ trợ 4 ánh xạ (Logistic, Hénon, Standard, Tent).
- `lorenz` gộp 4 attractor 3D (Lorenz, Rössler, Aizawa, Thomas) với `dt` điều chỉnh được (`0.0005–0.02`), xoay camera 3D và đo Lyapunov bằng vector tiếp tuyến.
- `chaos_map` phát hiện chế độ bằng ngưỡng `lyapunov > 0.01` (`Chaotic`) hoặc dò chu kỳ lặp lại trên 64 điểm cuối (`Period-n`) và lấy `Lyapunov λ` làm chỉ số chính.

### 4.3. Ba mô hình hỗn loạn 3D liên tục và mức độ chẩn đoán
- `lorenz` có chẩn đoán đầy đủ nhất: Lyapunov λ, divergence tức thời, tốc độ `|v|`, warmup 600 bước và tự reset khi trạng thái vượt ngưỡng `1e8`.
- `rossler_attractor` tách riêng hệ Rössler với 12 substep cố định, 5 preset chế độ (`c = 4.0` period doubling, `c = 14.0` funnel, `c = 6.5` sparse…) nhưng chỉ báo `x, y, z, Speed, Steps`.
- `chua_circuit` mô phỏng mạch điện tự dao động với diode tuyến tính từng đoạn (`m₀, m₁`), tạo double-scroll; chỉ báo `x, y, z, Speed, Steps` và lấy `x` làm chỉ số chính.
- Cả ba đều dùng RK4 nhưng khác chiến lược bước: `lorenz` cố định 4 bước/frame theo `dt`, `rossler_attractor` cố định 12 bước (`h ≤ 0.008`), `chua_circuit` chia bước động `ceil(total/0.005)`.
- `rossler_attractor` và `chua_circuit` có tự động xoay góc chiếu (`angle += 0.002` và `+ 0.004` mỗi frame), còn `lorenz` có cờ `auto_rotate` bật/tắt được trong `CONTROLS`.

### 4.4. Cơ học ràng buộc, lưới nhiều hạt và hệ hấp dẫn
- `cloth` và `elastic_beam` đều dùng Verlet kết hợp ràng buộc khoảng cách lặp: `cloth` có 3 loại lò xò (cấu trúc/cắt/uốn), xé vải, áp suất phồng và tự va chạm lưới `18 px`; `elastic_beam` dùng lực uốn sai phân bậc 2 + 4 vòng ràng buộc độ dài đoạn, có `Buckling Column` và `Snap Arch`.
- `fpu_chain` dùng Velocity-Verlet `f32` cho chuỗi `N = 128` nút biên cố định với phi tuyến `α, β`, đo `Recurrence` (tương quan với `q₀`) và `Mode Energy Spread` trên 32 mode Fourier.
- `three_body` dùng Velocity-Verlet `f64` với `softening` tránh kỳ dị khi va chạm gần; preset `burrau` dùng khối lượng `[3, 4, 5]`.
- `rigid_body` dùng RK4 trên phương trình Euler + quaternion, theo dõi bảo toàn năng lượng quay, mô-men động lượng và sai số chuẩn hóa quaternion.
- `three_body` và `elastic_beam` cho phép đổi `node_count`/khối lượng `m1..m3` trực tiếp từ bảng điều khiển; `elastic_beam` có thêm nút `reset` làm mới thanh mà không đổi preset.

### 4.5. Mô phỏng thống kê và lưu ý chung
- `galton` khác biệt bản chất: không giải phương trình vi phân mà mô phỏng ngẫu nhiên có seed (Galton, Monte Carlo π, bước ngẫu nhiên 2D), tính `Chi² Error` so với xấp xỉ Gaussian và báo bộ chỉ số riêng theo từng `mode`.
- Một số chỉ số có đơn vị khác nhau giữa các mô phỏng: `pendulum` và `three_body` chuẩn hóa/báo `E/E₀` hoặc `J`, `cloth` và `elastic_beam` dùng đơn vị pixel (`px`, `px/s`) cho độ lệch, tốc độ và tâm khối.
- Các mô phỏng `fpu_chain` dùng `f32`, còn lại chủ yếu `f64`; `chaos_map` và `galton` phụ thuộc `seed` cho quỹ đạo/lấy mẫu.
- `cloth` có thêm 3 cờ va chạm (`floor`, `obstacle`, `self_collide`) và 4 chế độ con trỏ (`grab`, `cut`, `gust`, `inflate`), khiến nó giàu tương tác trực tiếp hơn các mô phỏng còn lại.
- `magnetic_pendulum` và `lorenz` dùng cùng tên hiển thị con trỏ kéo thả để tương tác nhưng mục đích khác nhau: kéo quả nặng phóng thả so với xoay góc nhìn 3D.

## 5. Thứ tự học gợi ý

1. **Chặng 1 – Nền tảng cơ học & bảo toàn**
   - `double_pendulum` (RK4, năng lượng `E/E₀`, góc ban đầu) và `pendulum` (ghost ensemble, `Energy Drift`, `Max Divergence`).
   - `rigid_body` (Euler + quaternion, hiện tượng lật Dzhanibekov) và `coupled_pendulums` (Velocity-Verlet, mode chuẩn và nhịp đập).
2. **Chặng 2 – Hệ nhiều hạt & ràng buộc**
   - `elastic_beam` (uốn, mất ổn định Euler, ràng buộc độ dài đoạn) → `cloth` (lò xò 3 loại, xé, áp suất, va chạm).
   - `fpu_chain` (chuỗi 128 nút, phổ mode, hồi quy Fermi) → `three_body` (hấp dẫn 3 vật, làm mềm `ε`, quỹ đạo tuần hoàn vs tán xạ hỗn loạn).
3. **Chặng 3 – Hình học hỗn loạn & ánh xạ**
   - `billiards` (bàn tích phân vs hỗn loạn, mặt cắt Poincaré) → `magnetic_pendulum` (lưới basin fractal, lực từ).
   - `chaos_map` (bifurcation, cobweb, Lyapunov rời rạc trên 4 ánh xạ).
4. **Chặng 4 – Attractor 3D liên tục**
   - `lorenz` (RK4 + Jacobian Lyapunov, 4 attractor) → `rossler_attractor` (period doubling, funnel, Möbius) → `chua_circuit` (mạch Chua, double-scroll).
5. **Chặng 5 – Thống kê & kiểm định**
   - `galton` (phân phối nhị thức/Gaussian, `Chi² Error`, Monte Carlo π, bước ngẫu nhiên 2D).

## 6. Thao tác con trỏ & tương tác trực tiếp

- `pendulum`: kéo bob 1 hoặc bob 2 để đặt lại góc ban đầu, nhấc tay khởi động lại bộ ghost; click không kéo sẽ reset.
- `double_pendulum`: click chuột trái cộng `(+1.5, −1.05)` vào vận tốc góc, chuột phải cộng `(−1.5, +1.05)`.
- `coupled_pendulums`: click gần con lắc thứ `i` cộng `ω_i += 2.0`; `fpu_chain`: click truyền xung vận tốc hình Gauss quanh nút gần nhất.
- `magnetic_pendulum`, `billiards`: kéo quả nặng để đặt vị trí/vận tốc; `billiards` cuộn chuột tăng/giảm `ball_speed` 10%.
- `cloth`: 4 chế độ con trỏ (`grab`, `cut`, `gust`, `inflate`), chuột phải luôn cắt lò xò trong bán kính 22; cuộn chuột chỉnh `wind` hoặc `pressure`.
- `elastic_beam`, `rigid_body`, `lorenz`, `rossler_attractor`, `chua_circuit`, `three_body`, `chaos_map`, `galton`: đều nhận thao tác kéo/chạm trực tiếp trên canvas để kéo nút, xoay camera 3D, đẩy trạng thái hoặc chọn tham số `r`/`x0`.

## 7. Ghi chú kỹ thuật khi đối chiếu mã nguồn

- Tên danh mục hiển thị theo `META.category` trong từng file `.rs`, không suy đoán từ tên tệp.
- Các ngưỡng tham số trong bảng là phạm vi `CONTROLS` (thanh trượt), trong khi `set_param` có thể clamp rộng/hẹp hơn ở một số khóa; ví dụ `pendulum` clamp `gravity` trong `[0.5, 20.0]`, `double_pendulum` cho phép `[0.0, 20.0]`.
- `lorenz` có `WARMUP_STEPS = 600` khi `reset()` (bị giới hạn bởi `trail_length`) để vẽ sẵn đoạn đầu quỹ đạo trên attractor.
- `magnetic_pendulum` chỉ tính lại lưới basin `432` điểm khi bật `show_basins` hoặc chuyển preset có basin (`fractal_basins`).
- `chaos_map` không sử dụng `dt` trong `step()`; thời gian chỉ là khóa tham số ánh xạ `r/a/K`.
- `lorenz` dùng tên khóa `sigma, rho, beta` chung cho cả 4 attractor (`a, c, b` với Rössler; `a, d, b` với Aizawa; `b` với Thomas), nên khi đổi `attractor` sẽ tự nạp lại bộ mặc định.
- `billiards` có 5 bàn nhưng chỉ `sinai` và `triangle` có chướng ngại tròn (`obstacle_radius`), các bàn còn lại phản xạ hoàn toàn trên biên ngoài.
- `pendulum` dùng `sensitivity_ghosts` tối đa 7 nhưng preset `swarm` (Swarm of 5) thực tế đặt `sensitivity_ghosts = 4` (tổng 5 con lắc gồm hệ chính), khớp với chỉ số `Pendulums`.
