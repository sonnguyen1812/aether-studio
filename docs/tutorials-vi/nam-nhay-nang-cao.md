# Hướng dẫn nâng cao: Thiết kế thí nghiệm có kiểm soát với Nấm nhầy (*Physarum polycephalum*)

> Hướng dẫn thực hành nâng cao cho mô phỏng `slime_mold` (`crates/aether-core/src/sims/slime_mold.rs`).
> Cách khám phá đủ 4 chế độ, đọc đúng ý nghĩa mọi chỉ số, và thiết kế thí nghiệm có đối chứng (quét tham số, tránh vật cản, kích thích định kỳ).

---

## 1. Bốn chế độ hành vi và năm preset chính xác

Chế độ được chọn bằng `behavior_mode` (`foraging`, `maze`, `streaming`, `memory`) hoặc qua 5 preset:

| Preset (`id`) | Tên hiển thị | `behavior_mode` tương ứng | Thiết lập ban đầu |
|---|---|---|---|
| `foraging_network` | Foraging Network | `foraging` | Lưới toroidal `160 × 120`; 3 đĩa thức ăn bán kính 7 tại `(0.22W, 0.28H)`, `(0.78W, 0.30H)`, `(0.50W, 0.78H)`; 3500 tác nhân phóng quanh `(0.5W, 0.5H)` bán kính 12 |
| `chemotaxis` | Chemotaxis & Aversion | `foraging` | Giống `foraging_network` nhưng thêm tường `repel = 1.0` tại 6 cột `gx ∈ [W/2 − 3, W/2 + 2]` chia đôi lưới |
| `maze` | Maze Shortest Path | `maze` | Mê cung DFS `48 × 32` (braid ~35% tường), nguồn `src = (1, 1)`, điểm hút `sink = (45, 29)` |
| `shuttle` | Shuttle Streaming | `streaming` | Lưới `16 × 12` (192 nút, 356 cạnh), bán kính ban đầu `r = 0.8`, chu kỳ dao động ~60 bước |
| `habituation` | Habituation & Memory | `memory` | Thức ăn bán kính 8 tại `(0.85W, 0.5H)`; dải `repel = 1.0` tại 9 cột `gx ∈ [W/2 − 4, W/2 + 4]`; xuất phát tại `(0.34W, 0.5H)` bán kính 8 |

**Tham số điều khiển mặc định (`CONTROLS`):**
`agents = 3500` (500–8000), `sensor_angle_deg = 22.5°` (5–90°), `sensor_offset = 9` (2–30 ô), `turn_angle_deg = 45°` (5–90°), `decay = 0.04` (0.005–0.15), `diffusion = 0.35` (0–1), `flow_gamma = 1.8` (1.0–2.5), `mortality = 0.35` (0.05–1.0), `stimulus_period = 30` (10–120), `time_scale = 1.0` (0.1–4.0), `seed = 1337` (1–9999).

> **Lưu ý khi Reset:** đổi `seed`, `behavior_mode`, preset hoặc `agents` (ở `foraging`/`memory`) sẽ khởi tạo lại toàn bộ mô phỏng. Ở `maze`, cùng `seed` luôn tái tạo đúng một mê cung — điều kiện bắt buộc để so sánh `flow_gamma`/`mortality`.

---

## 2. Đọc đúng toàn bộ 11 chỉ số (`metrics`)

Thứ tự hiển thị: `Mode`, `Trail Mass`, `Food Reached`, `Active Veins`, `Path Length`, `Mean Flow`, `Flow Reversal`, `Sync Order`, `Habituation`, `Anticipation`, `Steps`. Mỗi bước dùng `scale = clamp(dt * 60, 0.25, 2.0) * time_scale` (ở 60 FPS, `scale = time_scale`).

- **`Trail Mass`** *(chỉ số chính của `foraging`)*: trung bình trường `trail` trên 19 200 ô (foraging/memory), trung bình độ dẫn `d` (maze) hoặc bán kính trung bình `r` (streaming).
- **`Food Reached`**: tỉ lệ ô thức ăn (`food > 0.5`) có vết (`trail > 0.2`) — chỉ dùng ở `foraging`/`memory`.
- **`Active Veins`** *(chỉ số chính của `maze`)*: số ô `trail > 0.15` (foraging/memory) hoặc số cạnh có `d > 0.1·max_d && d > 1e-3` (maze).
- **`Path Length`**: BFS từ `src` tới `sink` chỉ qua cạnh active `d ≥ 0.15·max_d`; rơi về đường ngắn nhất toàn mạng (`shortest`) khi mất liên thông.
- **`Mean Flow`** *(chỉ số chính của `streaming`)*: `q_ref = max(Σ|Q|/E, 1e-9)` (maze) hoặc `Σ|Q_e|/E` (streaming).
- **`Flow Reversal`**: `clamp(h_net / h_abs, -1.0, 1.0)` trên các cạnh ngang của lưới streaming; dấu đổi qua lại khi dòng con thoi đảo chiều.
- **`Sync Order`**: tham số trật tự Kuramoto `|Σ e^{iφ_i}| / 192 ∈ [0, 1]` đo mức khóa pha.
- **`Habituation`** *(chỉ số chính của `memory`)*: trung bình mảng `hab` từng tác nhân, kẹp `[0, 1]`.
- **`Anticipation`**: `1.0` trong cửa sổ `withheld_window`, `0.0` khi `cycle < 3`, sau đó suy giảm `×0.9` mỗi bước.
- **`Steps`**: số bước đã chạy.

---

## 3. Khám phá từng chế độ và thao tác tay

### 3.1 `foraging` — Mạng kiếm ăn (Jones 2010)
- **Cơ chế:** mỗi tác nhân cảm nhận 3 điểm (`trước`, `trái`, `phải`) theo `sensor_offset` và `sensor_angle_deg`: `trail·(1 + 2·food) − 3·repel·(1 − 0.9·hab)`. Lắng đọng `(1 + 0.5·food)·scale` (kẹp 40.0); làm mờ 5 điểm `(4c + l + r + u + d)/8` trộn theo `diffusion`; nhân `(1 − decay·scale)`.
- **Thao tác:** chạy `foraging_network` tới `Steps = 600–900`, quan sát `Trail Mass` tăng rồi bão hòa, `Active Veins` hội tụ thành dải mạch nối 3 nguồn, `Food Reached` tiến về `1.00`. **Chuột trái/kéo** đóng dấu thêm `food` bán kính 8 (biên độ 1.0, trường kẹp `[0, 2]`); **chuột phải/kéo** đóng dấu `repel` bán kính 8.

### 3.2 `maze` — Giải mê cung (Tero–Nakagaki)
- **Cơ chế:** 30 vòng SOR (`ω = 1.5`, `p[src] → 1`, `p[sink] = 0`), `Q_e = (d_e/len_e)(p_u − p_v)`, `q_ref = max(Σ|Q|/E, 1e-9)`, `gain = min((|Q|/q_ref)^γ, 50)`, cập nhật `d_e ← clamp(d_e + 0.08·scale·(gain − μ·d_e), 1e-4, 200)`. `len_e ∈ [1.0, 1.15)`.
- **Thao tác:** chạy `maze` tới `Steps = 300–600`; theo dõi `Active Veins` giảm từ gần toàn bộ cạnh về vài nhánh chính, `Path Length` giảm về sát đường ngắn nhất, `Mean Flow > 0`. Chuột bị vô hiệu hóa trong chế độ này.

### 3.3 `streaming` — Dòng chảy con thoi
- **Cơ chế:** nguồn áp `src_i = −0.6·ω_i·cos(φ_i)·(0.4 + 0.6x)`, `ω_i = (2π/60)·(1 + 0.05(rand − 0.5))`, độ dẫn Poiseuille `c_e = r_e^4`, 20 vòng SOR (`ω = 1.4`, `p[0] = 0`); ứng suất cắt `τ = |Q_e|/(r^3 + 0.05)`, `r_e ← clamp(r + 0.02·scale·(τ − 0.4r), 0.15, 2.2)`; Kuramoto `K = 0.8`.
- **Thao tác:** chạy `shuttle` tới `Steps = 300–600`; lấy mẫu `Flow Reversal` cách 10–15 bước trong `0..120` để thấy đảo dấu theo chu kỳ ~60 bước; `Sync Order` tăng lên mức khóa pha cao; `Trail Mass` (bán kính trung bình) phân hóa theo `τ`.

### 3.4 `memory` — Quen, phục hồi và dự đoán định kỳ
- **Cơ chế:** với `period = max(round(stimulus_period), 5)`, `cycle = steps/period`, `pos = steps%period`:
  - `pulse`: `cycle < 3 && pos < 4`; `withheld_window`: `cycle == 3 && pos ≥ period − 4` → pha phòng vệ (`defensive = pulse || withheld_window`): tốc độ `0.4·scale`, không lắng đọng vết.
  - `strip_on = (steps/period) % 8 < 6` (bật 6 chu kỳ, tắt 2 chu kỳ để phục hồi tự phát).
  - Trong vùng tiếp xúc `|gx − W/2| ≤ 14`: khi `strip_on`, `hab += 0.006·scale·(1 − hab)`; khi `!strip_on`, `hab −= 0.002·scale·hab`. Trọng số `repel` hiệu dụng giảm còn `1 − 0.9·hab`.
- **Thao tác:** chạy `habituation` (`stimulus_period = 30`) tới `Steps = 300` rồi `480`; ghi `Habituation`, `Anticipation`, `Food Reached` tại `Steps = 30, 60, 90, 116, 119, 120, 180, 240, 300, 480` (lưu ý `withheld_window` ở `Steps 116–119`, nghỉ `strip_on = false` ở chu kỳ 6–7 tức `180–239` và chu kỳ 14–15 tức `420–479`).

---

## 4. Thiết kế ba nhóm thí nghiệm có kiểm soát

Nguyên tắc chung: chỉ đổi **một biến độc lập** mỗi lượt; giữ `seed = 1337`, `time_scale = 1.0`, cùng mốc `Steps`; ghi lại đủ 11 chỉ số (tối thiểu chỉ số chính + 2–3 chỉ số phụ) để tránh kết luận vội.

### 4.1 Thí nghiệm A — Quét số mũ độ dẫn `flow_gamma` và teo mạch `mortality` (chế độ `maze`)
- **Giả thuyết:** `flow_gamma > 1` tạo phản hồi dương phi tuyến (bifurcation) khu trú mạch mạnh nhất; `mortality` chủ yếu điều khiển tốc độ teo mạch và độ thưa của mạng.
- **Thiết kế:**
  1. Preset `maze`, `seed = 1337`, `mortality = 0.35`; chạy lần lượt `flow_gamma = 1.0`, `1.4`, `1.8`, `2.2`, `2.5` tới `Steps = 300`.
  2. Reset (giữ `seed = 1337`), `flow_gamma = 1.8`; chạy lần lượt `mortality = 0.05`, `0.35`, `0.80` tới `Steps = 300`.
  3. Đối chứng cấu trúc: giữ `flow_gamma = 1.8`, `mortality = 0.35`, đổi `seed = 42` tới `Steps = 300`.
- **Bảng ghi:** `flow_gamma` (hoặc `mortality`, `seed`) | `Active Veins` | `Path Length` | `Mean Flow` | `Trail Mass` | `Steps`.
- **Phân tích:** so sánh độ giảm `Active Veins` và `Path Length` giữa `γ = 1.0` (mạng dàn đều, nhiều nhánh vòng) và `γ = 2.5` (khu trú mạnh, ít cạnh active); kiểm tra `Mean Flow > 0` và liệu mạng active còn liên thông `src`–`sink` (nếu đứt, `Path Length` nhảy về `shortest`).

### 4.2 Thí nghiệm B — Vật cản đẩy (`repel`: muối/ánh sáng) và `habituation`
- **Thiết kế B1 (foraging):** so sánh `foraging_network` với `chemotaxis` (tường `repel = 1.0` tại `gx ∈ [W/2 − 3, W/2 + 2]`), cùng `seed = 1337`, ghi tại `Steps = 300, 900`. Sau đó dùng chuột phải/kéo thêm một đoạn tường ngắn gần một nguồn thức ăn, chạy tới `Steps = 1200` để xem mạng có vòng qua đầu tường (lưới toroidal) hay không.
- **Thiết kế B2 (memory):** chạy `habituation` với `stimulus_period = 15, 30, 60` (ghi ngay trước/sau `withheld_window`: `Steps = 56/59, 116/119, 236/239`), rồi chạy `stimulus_period = 30`, `time_scale = 2.0` tới `Steps = 90` để kiểm tra `Habituation` tăng nhanh gấp đôi theo `scale` (do `0.006·scale·(1 − hab)`).
- **Chỉ số ghi:** `Food Reached`, `Active Veins`, `Trail Mass`, `Habituation`, `Anticipation`, `Steps`.
- **Phân tích:** giải thích vì sao trọng số phạt `−3·repel·(1 − 0.9·hab)` lớn hơn ưu đãi `+2·food`; kiểm tra `Habituation` giảm nhẹ khi `!strip_on` (nhịp phục hồi `0.002` bằng 1/3 nhịp học `0.006`); xác nhận `Anticipation = 1.00` chỉ xuất hiện đúng 4 bước cuối chu kỳ 4 rồi tắt dần `×0.9` — đây là chỉ báo cửa sổ cố định (`cycle == 3`) chứ chưa phải mô hình học pha động lực.

### 4.3 Thí nghiệm C — Kích thích định kỳ, thang thời gian và độ bền theo `seed` (`streaming` / `foraging`)
- **Thiết kế C1 (`streaming`):** preset `shuttle`, `seed = 1337`; chạy `time_scale = 0.2`, `1.0`, `2.0` tới `Steps = 300`; sau đó reset `seed = 42` (`time_scale = 1.0`) tới `Steps = 300`. Lấy mẫu `Flow Reversal` mỗi 10 bước trong `0..120` để đếm số lần đổi dấu.
- **Thiết kế C2 (`foraging` + tác động định kỳ bằng chuột):** chạy `foraging_network`, mỗi 30 bước dùng chuột trái đóng dấu `food` tại cùng một vị trí cố định trong 3 chu kỳ đầu, bỏ 1 chu kỳ (không đóng dấu) rồi quan sát phản ứng tụ vết tại vùng chờ (`trail`, `Active Veins`, `Food Reached`). Đây là biến thể thực hành để liên hệ trực tiếp với chu kỳ `stimulus_period` của chế độ `memory`.
- **Phân tích:** `Sync Order` có tiến nhanh theo `time_scale` và vẫn bền vững khi đổi `seed` không; `Mean Flow > 0` và `Flow Reversal` đổi dấu có lặp lại ở cả hai seed không.

---

## 5. Mẫu ghi kết quả và câu hỏi tự kiểm tra

Gợi ý cột ghi cho mỗi lần chạy:

```text
Preset | Mode | Tham số đổi | Seed | Steps | Trail Mass | Food Reached | Active Veins | Path Length | Mean Flow | Flow Reversal | Sync Order | Habituation | Anticipation
```

Câu hỏi tự kiểm tra sau mỗi thí nghiệm:
1. Chỉ số chính của chế độ đó (`Trail Mass`, `Active Veins`, `Mean Flow`, `Habituation`) có đơn điệu theo tham số không, hay có điểm uốn/ngưỡng?
2. Hiện tượng còn giữ nguyên khi đổi `seed` (hoặc đổi cấu trúc mê cung) không, hay chỉ là đặc thù của một hạt giống?
3. Các chỉ số phụ mâu thuẫn nhau thế nào (ví dụ `Food Reached` tăng nhưng `Active Veins` giảm; `Habituation` tăng trong khi `Anticipation` chỉ là cửa sổ thời gian cố định)?

> Tài liệu lý thuyết và ánh xạ phương trình: `docs/slime-mold-vi.md`. Bộ 10 giao thức thí nghiệm chuẩn hóa: `docs/slime-mold-experiments-vi.md`. Mã nguồn tham chiếu: `crates/aether-core/src/sims/slime_mold.rs`.
