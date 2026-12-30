# Sinh học và Hệ phức hợp: Từ Physarum đến Đồng bộ hóa và Động lực học Thần kinh

Tài liệu chuyên sâu này đi qua các mô phỏng sinh học và hệ phức hợp trong `aether-core`, nối liền cơ chế toán học trong mã nguồn với các thí nghiệm có thể tái lập trực tiếp trên Aether Studio. Trọng tâm là mô hình bốn chế độ của nấm nhầy *Physarum polycephalum*, mẫu hình Turing, phản ứng Belousov–Zhabotinsky (BZ), đàn boids, môi trường kích thích, đồng bộ Kuramoto, Lotka–Volterra và mạng nơ-ron Izhikevich/FitzHugh–Nagumo.

---

## 1. *Physarum polycephalum* — Mô hình 4 chế độ (`slime_mold`)

`SlimeMoldSim` cài đặt bốn cơ chế khác nhau của plasmodium nấm nhầy, mỗi chế độ tương ứng với một hành vi sinh học và một cấu trúc tính toán riêng:

### 1.1 Foraging Network — Đa tác tử Jones (2010) PTS
- **Không gian & quần thể**: lưới tuần hoàn `160 × 120`, mặc định `3500` tác tử (500–8000), phát tán theo góc vàng `0.6180339` quanh tâm.
- **Cảm biến 3 điểm (PTS)**: mỗi tác tử dò mùi tại `(θ - α)`, `θ`, `(θ + α)` với khoảng cách `sensor_offset` (mặc định `9.0` cells, dải 2–30) và `sensor_angle_deg` (`22.5°`, dải 5–90°). Ngưỡng trường hóa học:
  `sense = trail * (1 + 2 * food) - 3 * repel * (1 - 0.9 * habituation)`.
- **Quy tắc rẽ**: nếu cảm biến trước lớn hơn hai bên thì giữ hướng; nếu cả hai bên đều lớn hơn thì rẽ ngẫu nhiên `± turn_angle_deg` (`45°`); nếu một bên lớn hơn thì rẽ về phía đó.
- **Khuếch tán – suy giảm**: sau mỗi bước, trường vết được làm mờ 5 điểm (`blur = (4*center + 4 láng giềng)/8`) rồi trộn theo `diffusion` (`0.35`) và nhân `(1 - decay * scale)` với `decay = 0.04`.
- **Đo lường**: `Trail Mass` (trung bình trường vết), `Food Reached` (tỉ lệ điểm thức ăn có `trail > 0.2`), `Active Veins` (số ô `trail > 0.15`).
- **Preset**: `foraging_network` (3 cụm thức ăn), `chemotaxis` (thêm dải chất đẩy dọc `x ≈ GW/2`).

### 1.2 Maze Solver (Tero–Nakagaki) — Mạng dẫn điện thích ứng
- **Đồ thị mê cung**: lưới `48 × 32`, sinh bằng DFS backtracker rồi bện ngẫu nhiên ~35% tường nội để tạo nhiều đường vòng; chiều dài cạnh `len ∈ [1.0, 1.15]`.
- **Giải áp lực Kirchhoff**: lặp Gauss–Seidel 30 vòng với độ dẫn `c_e = D_e / L_e`, nguồn `b = 1` tại `src`, `b = 0` tại `sink`, hệ số giãn `ω = 1.5`.
- **Lưu lượng Poiseuille & thích ứng**:
  `Q_e = (D_e / L_e)(p_u - p_v)`,
  `dD_e/dt = rate * ((|Q_e| / q_ref)^γ - μ D_e)`,
  với `flow_gamma γ` (mặc định `1.8`, dải 1.0–2.5), `mortality μ` (`0.35`, dải 0.05–1.0), `rate = 0.08 * scale`, kẹp `D ∈ [1e-4, 200]`.
- **Cơ chế**: các ống có lưu lượng cao được tăng cường theo luật phi tuyến `|Q|^γ`, trong khi các nhánh chết teo dần bởi `μD` — tái hiện hiện tượng tối ưu hóa đường đi ngắn nhất của nấm nhầy.
- **Đo lường**: `Active Veins` (số cạnh `D > 0.1 * D_max`), `Path Length` (BFS trên mạng chỉ giữ cạnh `D ≥ 0.15 * D_max`), `Mean Flow` (`q_ref`), `Trail Mass`.

### 1.3 Shuttle Streaming — Dòng chảy nhu động & Đồng bộ pha Kuramoto
- **Mạng lưới**: lưới `16 × 12` (192 nút, ~352 cạnh), bán kính ống ban đầu `r = 0.8`.
- **Nguồn áp lực nhu động**: mỗi nút có pha `φ_i` và tần số `ω_i ≈ 2π/60` (biến thiên ±2.5%), tạo nguồn thể tích
  `src_i = -0.6 * ω_i * cos(φ_i) * (0.4 + 0.6 * x_norm)`.
- **Giải Kirchhoff theo Poiseuille**: độ dẫn `c_e = r_e^4`, lặp 20 vòng, `p_0 = 0`; lưu lượng `Q_e = c_e (p_u - p_v)`.
- **Thích ứng bán kính theo ứng suất trượt**: `τ = |Q| / (r^3 + 0.05)`, `dr/dt = 0.02 * (τ - 0.4 r)`, kẹp `r ∈ [0.15, 2.2]`.
- **Khớp pha Kuramoto trên lưới**: `dφ_u/dt = ω_u + 0.8 * mean_v sin(φ_v - φ_u)`.
- **Đo lường**: `Flow Reversal` (tỉ số dòng ròng / dòng tuyệt đối theo phương ngang, dao động âm–dương), `Sync Order` (`|Σ e^{iφ}| / N`), `Mean Flow`, `Trail Mass` (bán kính trung bình).

### 1.4 Memory & Habituation — Thích nghi chất đắng & Dự báo sốc khô
- **Bối cảnh**: nguồn thức ăn tại `(0.85W, 0.5H)`, rào chắn chất đẩy `repel = 1` dải giữa `GW/2 ± 4`, tác tử xuất phát tại `0.34W`.
- **Giảm nhạy cảm (habituation)**: mỗi tác tử có biến `hab ∈ [0, 1]`; khi đi qua dải chất đẩy (|x - GW/2| ≤ 14) và `strip_on` (6 chu kỳ bật, 2 chu kỳ tắt trong chu kỳ 8), `hab` tăng theo `dhab/dt = 0.006 * (1 - hab)`; khi dải tắt, hồi phục `dhab/dt = -0.002 * hab`. Hiệu ứng lực đẩy giảm còn `(1 - 0.9 * hab)`, cho phép tác tử vượt qua chất đắng.
- **Dự báo xung kích định kỳ**: chu kỳ `stimulus_period` (mặc định 30 bước); trong 3 chu kỳ đầu có xung "sốc" 4 bước đầu (`speed = 0.4`, không lắng vết); ở chu kỳ thứ 4 xuất hiện cửa sổ `withheld_window` (4 bước cuối chu kỳ) — tác tử phản ứng phòng vệ ngay cả khi kích thích bị rút đi.
- **Đo lường**: `Habituation` (trung bình `hab`), `Anticipation` (cờ cửa sổ dự báo 1.0 hoặc suy giảm ×0.9).
- **Tương tác chuột**: kéo trái thả thức ăn, kéo phải thả chất đẩy (`stamp` bán kính 8.0).

---

## 2. Mẫu hình Turing (`turing`) — Gierer–Meinhardt
- **Trường**: lưới tuần hoàn `128 × 128`, activator `a` (kẹp `[0, 20]`) và inhibitor `h` (kẹp `[0.05, 40]`).
- **Phương trình rời rạc** (tích phân Euler với bước con thích ứng):
  `∂a/∂t = D_a ∇²a + ρ * (a² / h) / (1 + sat * a²) - μ_a a`,
  `∂h/∂t = D_h ∇²h + ρ a² - μ_h h`,
  trong đó `ρ = 30 * feed_rate` (mặc định `0.08`), `μ_a = 30 * decay_rate` (`0.03`), `μ_h = 36 * decay_rate`, `sat = saturation` (`0.05`).
- **Điều kiện bất ổn Turing**: `diff_a` mặc định `0.08` (0.02–0.5) nhỏ hơn nhiều `diff_h = 0.8` (0.2–2.0), tạo cơ chế "kích hoạt tầm ngắn — ức chế tầm xa".
- **Preset**: `spots` (`F=0.08, μ=0.03, Da=0.08, Dh=0.8, sat=0.05`), `stripes` (nhiễu dạng dải theo `y`), `labyrinth`, `holes` (đỉnh inhibitor → lỗ đảo ngược), `self_rep` (hạt activator thưa → tự nhân bản).
- **Đo lường**: `Pattern Contrast = (max a - min a)/(max a + min a + 1e-6)`, `Activator Mass`, `Dominant Wavelength` (đếm số lần cắt mức trung bình theo hàng/cột).
- **Thí nghiệm**: chạy `spots` 60 frame → contrast tăng >15%; vẽ chuột trái (`a += 3`) hoặc chuột phải (`h += 4`) để tạo nút sóng cục bộ.

---

## 3. Phản ứng Belousov–Zhabotinsky (`bz_reaction`) — Môi trường kích thích Oregonator
- **Phương trình Oregonator** trên lưới tuần hoàn `128 × 128` (4 bước con/frame, `h ≤ 0.08`):
  `∂u/∂t = D_u ∇²u + (1/ε)(u - u² - f v (u - q)/(u + q))`,
  `∂v/∂t = D_v ∇²v + u - v`,
  với `f = feed_rate` (`0.08`, 0.02–0.20), `ε = epsilon` (`0.02`, 0.005–0.08), `q = q_param` (`0.002`), `D_u = 0.2`, `D_v = 0.08`.
- **Preset**: `spiral_wave` (vết u=1 nửa đường + vùng v tăng bậc), `target_waves` (chấm tròn bán kính 6), `turbulence` (nhiễu ngẫu nhiên toàn miền), `broken_wave` (hai khe hở trên sóng phẳng), `pacemaker` (một điểm kích hoạt duy nhất).
- **Đo lường**: `Excited Fraction` (`u > 0.5`), `Mean Inhibitor`, `Wave Speed` (tốc độ lan ước lượng `√(D_u/ε)` trên các ô vượt ngưỡng 0.5).
- **So sánh với FHN/Barkley trong `reaction`**: `bz_reaction` dùng động học hóa học 2 biến có hằng số `q`; `reaction` gộp 4 mô hình (Gray-Scott, FitzHugh–Nagumo, Brusselator, Barkley) với cùng giao diện vẽ và tường chắn nhịp (chuột phải).

---

## 4. Đàn Boids (`boids`) — Tự tổ chức ba quy tắc Reynolds
- **Phương trình lực**:
  `v' = w_s S + w_a A + w_c C`, chỉ số trật tự `φ = |Σ v̂_i| / N`.
- **Bán kính & trọng số**: `vision_radius` mặc định `75 px` (20–160), `separation = 1.4` (bán kính tách `0.45 * vision`), `alignment = 1.5`, `cohesion = 1.0`, `max_speed = 150 px/s`, tốc độ tối thiểu `0.35 * max_speed`, lực tối đa `4 * max_speed`.
- **Hệ số khuếch đại lực trong mã**: alignment `×2.0`, cohesion `×1.2`, separation `×2.4`; tương tác con trỏ (bán kính `180 px`, đẩy hoặc hút tùy chuột phải/trái).
- **Preset**: `murmuration` (300 boids), `vortex` (khởi tạo vòng xoáy), `predator` (kích hoạt con trỏ đẩy), `split` (hai bầy đối đầu), `swarm` (bầy dày đặc).
- **Đo lường**: `Order φ`, `Mean Speed`, `Avg Neighbors`, `Boundary` (Wrap/Steer).
- **Thí nghiệm kiểm chứng**: bật `alignment = 2.0`, tắt `separation` và `cohesion` → `φ` tăng >0.25 sau 150 bước.

---

## 5. Đồng bộ hóa Kuramoto (`kuramoto`)
- **Phương trình**:
  `dθ_i/dt = ω_i + (K / deg_i) Σ_{j ∈ N(i)} sin(θ_j - θ_i)`,
  với `ω_i` phân bố đều trong `[-freq_spread, +freq_spread]`, mặc định `K = 2.0`, `freq_spread = 1.0`, `dt = 0.02`.
- **Ba topology**: `all` (liên kết hoàn toàn), `ring` (2 láng giềng), `random` (bậc cố định 4).
- **Tham số trật tự**: `r = |(1/N) Σ e^{iθ_j}|`, `ψ = arg(Σ e^{iθ_j})`, độ lệch chuẩn pha `Phase Spread`.
- **Preset**: `desync` (K=0.2, Δ=1.5), `critical` (K=2.0, Δ=1.0), `sync` (K=8.0, Δ=0.5), `traveling` (vòng, K=4.0, Δ=0.4), `chimera` (nửa vòng đồng bộ `ω=0`, nửa rối `ω∈[-1.2,1.2]`).
- **Thí nghiệm**: K=10, Δ=0.5, 1500 bước → `r > 0.8`; K=0, Δ=1.5 → `r < 0.5`.

---

## 6. Lotka–Volterra (`lotka_volterra`) — Con mồi – Kẻ săn mồi
- **Phương trình**:
  `dx/dt = αx - βxy - damp - allee - harvest`, `dy/dt = δxy - γy`,
  tích phân RK4 8 bước con/frame (`h ≤ 0.02`), kẹp `[0.01, 200]`.
- **Mặc định**: `α=1.0`, `β=0.4`, `γ=0.5`, `δ=0.2`, `prey0=10`, `pred0=5`.
- **Điểm bất động**: `(x*, y*) = (γ/δ, α/β) = (2.5, 2.5)`. Đại lượng bảo toàn `H = δx - γ ln x + βy - α ln y`.
- **Preset đặc biệt**:
  - `classic`: quỹ đạo khép kín, bảo toàn `H`.
  - `stable`: xuất phát gần điểm bất động.
  - `damped`: thêm `-0.08x` (suy giảm xoắn ốc).
  - `outbreak`: thêm hiệu ứng Allee `-0.03 x²/(x+1)`, `α=1.2`.
  - `harvest`: thêm thu hoạch `-0.55`, có thể dẫn tới tuyệt diệt con mồi.
- **Hiển thị**: đồ thị pha (trục `x, y ∈ [0, 30]`) + hộp thời gian 240 mẫu.

---

## 7. Động lực học thần kinh & môi trường kích thích
- **FitzHugh–Nagumo 2D (`fitzhugh_nagumo`)**: lưới `96 × 96`,
  `∂v/∂t = v - v³/3 - w + D∇²v + I(t)`, `∂w/∂t = ε(v + β - γw)`,
  mặc định `I=0.3`, `ε=0.08`, `β=0.7`, `γ=0.8`, `D=0.3`. Preset: `traveling_pulse`, `spiral_wave`, `periodic` (`I` dao động hình sin), `quiescent`, `depressed` (`v=-1.2, w=0.6`).
- **Izhikevich 100 nơ-ron (`izhikevich_network`)**: lưới 10×10,
  `v' = 0.04v² + 5v + 140 - u + I`, `u' = a(bv - u)`; ngưỡng `v ≥ 30 mV` → `v ← c`, `u ← u + d`.
  Tỉ lệ kích thích `excitatory_ratio = 0.8` (dải 0.5–0.95), synapse toàn cục với cường độ `coupling * (±2.0)` mỗi lần bắn; nhiễu `noise = 1.0`.
  Đo lường: `Firing Rate`, `Sync Index`, `Mean Voltage`. Preset: `tonic_spiking`, `synchronized_burst`, `asynchronous`, `chattering`, `fast_spiking`.

---

## 8. Môi trường kích thích lan truyền khác
- **Dịch tễ không gian SIR (`epidemic`)**: lưới tối đa `120×120`, trạng thái S/I/R/V; xác suất lây `p = 1 - (1 - β)^k` với `β = 0.22`, thời gian hồi phục 18 bước, di chuyển ngẫu nhiên `mobility = 0.25`. `R0 = 4β(0.4 + 0.6m)·T_rec·0.35`; theo dõi `Reff`, đỉnh dịch và ngưỡng miễn dịch cộng đồng.
- **Cháy rừng CA (`wildfire`)**: lưới `140×100`, 5 trạng thái (nhiên liệu/bùng cháy/tàn lửa/tro/nước), xác suất cháy
  `P ∝ p0 · (1 - 0.9·moisture) · fuel · (1 + w·u) · exp(k·Δh)`, có tia lửa cuốn theo gió (nhảy 2–7 ô).
- **Automata di động (`celauto`) & Lenia (`lenia`)**: Life/HighLife/Brian's Brain/Rule 110/Wireworld/Langton's Ant và mô hình liên tục với hạt nhân vòng Gauss `A(t+1) = clamp(A + dt(2e^{-((K*A - μ)/σ)²} - 1), 0, 1)`.
- **Giao thông Nagel–Schreckenberg (`traffic`)**: vòng 160 ô × 2–6 làn, tăng tốc `min(v+1, v_max, gap)`, phanh ngẫu nhiên `brake_prob`, tỉ lệ xe tự hành giảm phanh còn 30%, tạo tắc nghẽn ma (phantom jam).

---

## 9. Bộ thí nghiệm gợi ý trên Aether Studio
1. **Physarum Maze**: preset `maze`, `flow_gamma = 1.8`, `mortality = 0.35`; quan sát `Active Veins` giảm dần trong khi `Path Length` tiến về BFS ngắn nhất.
2. **Physarum Memory**: preset `habituation`, đặt `stimulus_period = 30`; theo dõi `Habituation` tăng dần và cờ `Anticipation` xuất hiện ở chu kỳ 4 khi nguồn sốc bị rút.
3. **Turing sang BZ**: so sánh `turing` preset `spots` (bất ổn tuyến tính, `D_h > D_a`) với `bz_reaction` preset `spiral_wave` (sóng xoắn phi tuyến kích thích).
4. **Đồng bộ Kuramoto**: chuyển `topology` từ `all` sang `ring`, giữ `K = 4.0`; quan sát `r` và đồ thị pha ở góc dưới phải.
5. **Izhikevich vs FHN**: đối chiếu 100 nơ-ron Izhikevich (`synchronized_burst`, tăng `coupling = 1.0`) với trường FHN 2D (`spiral_wave`, `D = 0.3`).
