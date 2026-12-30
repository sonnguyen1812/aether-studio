# Bài thực hành: Nấm nhầy *Physarum polycephalum* trong Aether

> Hướng dẫn thực hành kèm theo mô phỏng `slime_mold` (`crates/aether-core/src/sims/slime_mold.rs`) và tài liệu lý thuyết `docs/slime-mold-vi.md`.
> Gồm 5 bài thực hành trên giao diện Aether, đối chiếu với các thí nghiệm kinh điển (Jones 2010, Tero 2010, Boisseau 2016, Saigusa 2008).

---

## Bảng điều khiển chung (tham chiếu nhanh)

| Nhãn giao diện | Tham số | Khoảng | Mặc định |
|---|---|---|---|
| Behavior Mode | `behavior_mode` | `foraging`, `maze`, `streaming`, `memory` | `foraging` |
| Agents | `agents` | 500–8000 (bước 500) | 3500 |
| Sensor Angle | `sensor_angle_deg` | 5–90° (bước 1) | 22.5° |
| Sensor Offset | `sensor_offset` | 2–30 ô (bước 0.5) | 9 |
| Turn Angle | `turn_angle_deg` | 5–90° (bước 1) | 45° |
| Trail Decay | `decay` | 0.005–0.15 (bước 0.005) | 0.04 |
| Trail Diffusion | `diffusion` | 0–1 (bước 0.05) | 0.35 |
| Flow Nonlinearity γ | `flow_gamma` | 1.0–2.5 (bước 0.05) | 1.8 |
| Tube Mortality μ | `mortality` | 0.05–1.0 (bước 0.05) | 0.35 |
| Stimulus Period | `stimulus_period` | 10–120 (bước 5) | 30 |
| Time Scale | `time_scale` | 0.1–4.0 (bước 0.1) | 1.0 |
| Seed | `seed` | 1–9999 (bước 1) | 1337 |

**Năm preset:** `Foraging Network` (mạng kiếm ăn 3 nguồn thức ăn), `Chemotaxis & Aversion` (thêm tường `repel` ở giữa lưới), `Maze Shortest Path` (`maze`), `Shuttle Streaming` (`streaming`), `Habituation & Memory` (`memory`).

**Tương tác chuột:** chuột trái/kéo = đóng dấu `food` (bán kính 8 ô, biên độ 1.0); chuột phải/kéo = đóng dấu `repel` (bán kính 8 ô, biên độ 1.0). Không tác động được ở chế độ `maze` và `streaming`.

**Chỉ số cần ghi:** Mode, Trail Mass, Food Reached, Active Veins, Path Length, Mean Flow, Sync Order, Habituation, Anticipation, Steps.

---

## Bài 1 — Mạng kiếm ăn và hiệu ứng khuyếch tán – phân rã (Jones 2010)

**Mục tiêu:** Quan sát tự tổ chức mạng mạch (stigmergy) nối tâm xuất phát tới 3 nguồn thức ăn; đo ảnh hưởng của `decay` và `diffusion`.

**Giả thuyết (Jones 2010):** Cạnh tranh giữa lắng đọng vết dương tính và khuyếch tán/phân rã tiêu cực tạo dải băng mạch (vein-like bands). `decay` thấp → mạng dày, `Trail Mass` cao; `decay` cao → mạch mảnh, dễ đứt.

**Các bước thao tác:**
1. Chọn preset `Foraging Network` (Mode = `foraging`). Giữ mặc định: Agents 3500, Sensor Angle 22.5°, Sensor Offset 9, Turn Angle 45°, Trail Decay 0.04, Trail Diffusion 0.35, Time Scale 1.0, Seed 1337.
2. Nhấn Reset/Start, chạy đến **Steps = 300**, ghi lại các chỉ số vào bảng.
3. Chạy tiếp đến **Steps = 900**, ghi lại lần 2.
4. Reset; lần lượt đặt Trail Decay = **0.01**, **0.08**, **0.15** (các tham số khác giữ nguyên), mỗi lần chạy đến **Steps = 600**, ghi lại.
5. Reset; đặt Trail Decay = 0.04, quét Trail Diffusion = **0.05**, **0.50**, **0.85**, mỗi lần chạy **Steps = 600**, ghi lại.

**Kết quả kỳ vọng:** `Trail Mass` tăng nhanh rồi bão hòa; `Food Reached` tăng lên ~1.00 khi 3 nguồn đều có vết (`trail > 0.2`); `Active Veins` (số ô `trail > 0.15`) tăng rồi ổn định. Decay 0.01 cho `Active Veins` lớn nhất; decay 0.15 cho mạch mảnh và `Food Reached` thấp hơn.

**Câu hỏi thảo luận:**
1. Vì sao `Trail Mass` bão hòa thay vì tăng mãi? Liên hệ cân bằng lắng đọng–phân rã trong phương trình $\partial\Phi/\partial t = D\nabla^2\Phi - \delta\Phi + \text{deposit}$.
2. `Food Reached` và `Trail Mass` có luôn biến thiên cùng chiều không? Khi nào mạng "đậm" nhưng phủ thức ăn kém?

**Mẫu bảng dữ liệu:**

| Lần chạy | Preset | Decay | Diffusion | Steps | Trail Mass | Food Reached | Active Veins |
|---|---|---|---|---|---|---|---|
| 1a | foraging_network | 0.04 | 0.35 | 300 | | | |
| 1b | foraging_network | 0.04 | 0.35 | 900 | | | |
| 2a | foraging_network | 0.01 | 0.35 | 600 | | | |
| 2b | foraging_network | 0.08 | 0.35 | 600 | | | |
| 2c | foraging_network | 0.15 | 0.35 | 600 | | | |
| 3a | foraging_network | 0.04 | 0.05 | 600 | | | |
| 3b | foraging_network | 0.04 | 0.50 | 600 | | | |
| 3c | foraging_network | 0.04 | 0.85 | 600 | | | |

---

## Bài 2 — Hóa hướng âm và rào cản trung tâm (`Chemotaxis & Aversion`)

**Mục tiêu:** So sánh kiếm ăn có tường `repel` chia đôi lưới với không có tường; quan sát quyết định vòng qua hay dừng trước tường.

**Giả thuyết:** Trường cảm biến $\text{trail}\cdot(1+2\,\text{food}) - 3\,\text{repel}$ khiến tác nhân tránh dải `x ∈ [W/2−3, W/2+3]`. Tường đẩy ở giữa làm giảm tạm thời `Food Reached` do tác nhân phải vòng hai đầu lưới, nhưng mạng vẫn có thể nối các nguồn ở hai nửa.

**Các bước thao tác:**
1. Chọn preset `Chemotaxis & Aversion` (Mode = `foraging`, có tường `repel = 1.0` dọc giữa lưới). Giữ mặc định (Agents 3500, Sensor Angle 22.5°, Sensor Offset 9, Turn Angle 45°, Decay 0.04, Diffusion 0.35, Seed 1337).
2. Chạy đến **Steps = 300**, ghi lại; chạy tiếp đến **Steps = 900**, ghi lại.
3. Reset; thử kéo chuột phải tạo thêm một đoạn tường `repel` ngắn ở gần một nguồn thức ăn (bán kính 8 ô), chạy thêm **Steps = 300**, ghi lại.
4. So sánh với số liệu `Foraging Network` cùng Seed 1337 ở Bài 1 (Steps 300 và 900).

**Kết quả kỳ vọng:** Mạng phát triển từ hai phía tường; vùng tường có ít vết (`trail` thấp, hiển thị tối hơn do trừ `0.7·repel`). `Active Veins` phân bố dọc hai biên hoặc các lối vòng. `Food Reached` có thể tăng chậm hơn `Foraging Network`.

**Câu hỏi thảo luận:**
1. Vì sao hệ số phạt `repel` là 3.0 còn trọng số `food` chỉ 2.0? Điều này phản ánh phản ứng hóa hướng âm mạnh hơn hay yếu hơn hóa hướng dương trong tự nhiên?
2. Nếu tường `repel` chỉ phủ một đoạn (không kín), tác nhân có tìm lối đi vòng quanh không? Quan sát `Active Veins` và `Food Reached`.

**Mẫu bảng dữ liệu:**

| Lần chạy | Preset | Tường repel | Steps | Trail Mass | Food Reached | Active Veins |
|---|---|---|---|---|---|---|
| A | chemotaxis | Đầy đủ | 300 | | | |
| B | chemotaxis | Đầy đủ | 900 | | | |
| C | chemotaxis | Đầy đủ + vẽ tay | 1200 | | | |
| D (đối chứng) | foraging_network | Không | 300 | | | |
| E (đối chứng) | foraging_network | Không | 900 | | | |

---

## Bài 3 — Giải mê cung Tero–Nakagaki (`Maze Shortest Path`)

**Mục tiêu:** Quan sát mạng độ dẫn $D_{ij}$ tự khu trú về đường nối ngắn nhất giữa `src` (góc trên-trái) và `sink` (góc dưới-phải) trong mê cung 48×32 có vòng braid.

**Giả thuyết (Tero–Nakagaki 2007; Tero 2010):** Với $\gamma > 1$, phản hồi $dD/dt = |Q|^\gamma - \mu D$ tạo phân nhánh: đường dẫn nhiều dòng được tăng cường, đường yếu teo dần. `flow_gamma` cao và `mortality` thấp → khu trú mạnh, `Path Length` giảm về gần đường ngắn nhất; `flow_gamma` gần 1 → mạng dàn đều hơn, `Active Veins` cao hơn.

**Các bước thao tác:**
1. Chọn preset `Maze Shortest Path` (Mode = `maze`). Ghi lại Seed (mặc định 1337) vì cấu trúc mê cung phụ thuộc seed.
2. Giữ mặc định: Flow Nonlinearity γ = 1.8, Tube Mortality μ = 0.35, Time Scale 1.0. Chạy và ghi chỉ số tại **Steps = 30, 120, 300, 600**.
3. Reset; đặt Flow Nonlinearity γ = **1.0** (mortality 0.35), chạy **Steps = 300**, ghi lại.
4. Reset; đặt Flow Nonlinearity γ = **2.5** (mortality 0.35), chạy **Steps = 300**, ghi lại.
5. Reset; giữ γ = 1.8, đổi Tube Mortality μ = **0.05** rồi **0.80**, mỗi lần chạy **Steps = 300**, ghi lại.

**Kết quả kỳ vọng:** `Mean Flow` > 0 sau vài bước; `Active Veins` giảm dần từ gần toàn bộ số cạnh xuống một vài nhánh chính; `Path Length` (BFS trên mạng chỉ dùng cạnh có $D > 0.15\max D$) giảm dần về gần giá trị đường ngắn nhất của mê cung. `Trail Mass` = độ dẫn trung bình trên cạnh, ổn định ở mức cân bằng. γ = 2.5 khu trú rõ hơn γ = 1.0 (ít `Active Veins` hơn, `Path Length` ngắn hơn); μ = 0.80 làm mạng mỏng nhanh, μ = 0.05 giữ nhiều nhánh.

**Câu hỏi thảo luận:**
1. Vì sao `flow_gamma` là tham số quyết định hiện tượng phân nhánh (bifurcation) chứ không phải `mortality`?
2. Liên hệ kết quả với mạng tàu Tokyo (Tero 2010): mạng trong Aether có giữ vòng dự phòng (braid) hay chỉ một đường đơn? Điều này liên quan gì tới độ tin cậy (fault tolerance)?

**Mẫu bảng dữ liệu:**

| Lần chạy | γ | μ | Steps | Trail Mass | Active Veins | Path Length | Mean Flow |
|---|---|---|---|---|---|---|---|
| 1a | 1.8 | 0.35 | 30 | | | | |
| 1b | 1.8 | 0.35 | 120 | | | | |
| 1c | 1.8 | 0.35 | 300 | | | | |
| 1d | 1.8 | 0.35 | 600 | | | | |
| 2 | 1.0 | 0.35 | 300 | | | | |
| 3 | 2.5 | 0.35 | 300 | | | | |
| 4a | 1.8 | 0.05 | 300 | | | | |
| 4b | 1.8 | 0.80 | 300 | | | | |

---

## Bài 4 — Dòng chảy con thoi và đồng bộ pha Kuramoto (`Shuttle Streaming`)

**Mục tiêu:** Quan sát dao động co bóp theo chu kỳ, khóa pha giữa các đoạn mạch lưới 16×12 và sự thích nghi bán kính mạch theo ứng suất cắt.

**Giả thuyết (Kamiya 1950; Kuramoto 1984):** Mỗi đoạn mạch là dao động pha $\phi_i$ với tần số $\omega_i \approx 2\pi/60$ và ghép nối $\sin(\phi_j - \phi_i)$; khi ghép đủ mạnh, trật tự đồng bộ $r = |\sum e^{i\phi_i}|/N$ (`Sync Order`) tăng về gần 1. Bán kính $r_e$ tăng theo ứng suất cắt $\tau \propto |Q|/r^3$ và co lại theo $\mu_{\text{tube}}$, tạo mạch "xa lộ" dẫn lưu lượng cao.

**Các bước thao tác:**
1. Chọn preset `Shuttle Streaming` (Mode = `streaming`), giữ mặc định (Time Scale 1.0, Seed 1337).
2. Chạy và ghi chỉ số tại **Steps = 30, 120, 300, 600**.
3. Reset; đổi Time Scale = **0.2**, chạy **Steps = 300** (số bước ít nhưng mỗi bước nhỏ hơn — quan sát tốc độ tăng `Sync Order`), ghi lại.
4. Reset; đổi Time Scale = **2.0**, chạy **Steps = 300**, ghi lại.
5. Reset; đổi Seed = **42** (giữ Time Scale 1.0), chạy **Steps = 300**, ghi lại để kiểm tra tính ổn định của kết quả theo hạt giống.

**Kết quả kỳ vọng:** `Mean Flow` > 0 (lưu lượng trung bình theo cạnh, biến thiên theo pha dao động); `Sync Order` tăng từ thấp lên cao dần khi các pha khóa nhau; `Trail Mass` (bán kính trung bình mạch, khởi đầu 0.8) tăng nhẹ và phân hóa thành mạng không đều với một số mạch lớn. Ở Time Scale lớn, quá trình đồng bộ diễn ra nhanh hơn theo số bước.

**Câu hỏi thảo luận:**
1. Quan sát màn hình: các dải sáng (tích $r_e \cdot (0.5 + 0.5\tanh(3Q))$) có bị đảo chiều theo chu kỳ không? Liên hệ hiện tượng shuttle streaming đảo chiều ~90 giây ngoài tự nhiên.
2. Vì sao `Sync Order` bị giới hạn $\le 1$? Khi nào nó đạt gần 1 và khi nào dao động mạnh?

**Mẫu bảng dữ liệu:**

| Lần chạy | Time Scale | Seed | Steps | Trail Mass | Mean Flow | Sync Order |
|---|---|---|---|---|---|---|
| 1a | 1.0 | 1337 | 30 | | | |
| 1b | 1.0 | 1337 | 120 | | | |
| 1c | 1.0 | 1337 | 300 | | | |
| 1d | 1.0 | 1337 | 600 | | | |
| 2 | 0.2 | 1337 | 300 | | | |
| 3 | 2.0 | 1337 | 300 | | | |
| 4 | 1.0 | 42 | 300 | | | |

---

## Bài 5 — Quen (habituation), phục hồi và dự đoán định kỳ (`Habituation & Memory`)

**Mục tiêu:** Đo sự quen dần với dải `repel` lặp lại ở giữa lưới, sự phục hồi tự phát khi ngừng kích thích, và sự dự đoán trước cửa sổ kích thích bị bỏ qua (withheld shock).

**Giả thuyết (Boisseau 2016; Boussard 2019; Saigusa 2008; Reid 2012):** Khi tác nhân tiếp xúc dải `repel` trong các chu kỳ bật, `habituation` (trung bình `hab` của tác nhân, tăng theo $(1-h)$) tăng dần; khi dải tắt (2 chu kỳ cuối trong 8 chu kỳ), `hab` suy giảm nhẹ → phục hồi tự phát. Ở chu kỳ 3, cửa sổ kích thích cuối chu kỳ bị rút (`withheld_window`), khi đó `anticipation` = 1.00 rồi tắt dần (×0.9 mỗi bước) ở các chu kỳ sau.

**Các bước thao tác:**
1. Chọn preset `Habituation & Memory` (Mode = `memory`). Mặc định: Agents 3500, Stimulus Period 30, Time Scale 1.0, Seed 1337. (Thức ăn tại `(0.85W, 0.5H)` bán kính 8; dải `repel` tại `x ∈ [W/2−4, W/2+4]`; tác nhân xuất phát quanh `(0.15W, 0.5H)`.)
2. Chạy và ghi chỉ số tại **Steps = 30, 60, 90, 105, 120, 180, 300** (chú ý mốc cuối chu kỳ 3: Steps ≈ 90–120, nơi `withheld_window` bật tại `pos ≥ period−4`).
3. Chạy tiếp đến **Steps = 600** (khoảng 2 chu kỳ tắt `strip_on = false` của chu kỳ 8), ghi lại `Habituation` để thấy suy giảm nhẹ.
4. Reset; đổi Stimulus Period = **60**, chạy **Steps = 180** và **Steps = 240**, ghi lại `Habituation`, `Anticipation`; so sánh thời điểm đỉnh `Anticipation` với trường hợp Period = 30.
5. Reset; đổi Time Scale = **2.0**, chạy **Steps = 90**, ghi lại để kiểm tra tốc độ tích lũy quen theo `scale`.

**Kết quả kỳ vọng:** `Habituation` tăng đơn điệu từ 0.000 trong các chu kỳ đầu, rồi giảm nhẹ trong 2 chu kỳ tắt; `Anticipation` bằng 0 ở các chu kỳ 0–2, đạt **1.00** tại cửa sổ rút ở chu kỳ 3, sau đó tắt dần ×0.9 mỗi bước. `Food Reached` có xu hướng tăng dần khi tác nhân quen và vượt dải `repel` về phía thức ăn; `Trail Mass` tăng rồi bão hòa.

**Câu hỏi thảo luận:**
1. Vì sao `Habituation` không đạt 1.000 ngay mà tiệm cận chậm theo $(1-h)$? Điều này khác gì với phản xạ nhị phân "có/không"?
2. Trong mô hình, `Anticipation` chỉ bật trong `withheld_window` của chu kỳ 3 — liên hệ với thí nghiệm Saigusa 2008 (dự đoán thời điểm cho ăn) và Reid 2012 (bỏ qua vài chu kỳ). Cần bổ sung gì để mô phỏng chính xác hơn?
3. Nếu Reset sau khi đã quen, `Habituation` về 0 — đây tương ứng với hiện tượng nào (phục hồi tự phát hay mất trí nhớ khi phân mảnh)?

**Mẫu bảng dữ liệu:**

| Lần chạy | Stimulus Period | Time Scale | Steps | Trail Mass | Food Reached | Habituation | Anticipation |
|---|---|---|---|---|---|---|---|
| 1a | 30 | 1.0 | 30 | | | | |
| 1b | 30 | 1.0 | 60 | | | | |
| 1c | 30 | 1.0 | 90 | | | | |
| 1d | 30 | 1.0 | 105 | | | | |
| 1e | 30 | 1.0 | 120 | | | | |
| 1f | 30 | 1.0 | 300 | | | | |
| 1g | 30 | 1.0 | 600 | | | | |
| 2a | 60 | 1.0 | 180 | | | | |
| 2b | 60 | 1.0 | 240 | | | | |
| 3 | 30 | 2.0 | 90 | | | | |

---

## Tổng hợp & đối chiếu lý thuyết

| Bài | Chế độ | Cơ chế trọng tâm | Chỉ số chính (`primary_metric`) |
|---|---|---|---|
| 1 | `foraging` | Jones 2010, stigmergy, diffusion–decay | Trail Mass |
| 2 | `foraging` (chemotaxis) | Hóa hướng âm, trường `repel` | Trail Mass |
| 3 | `maze` | Tero–Nakagaki, Poiseuille–Kirchhoff–$dD/dt$ | Active Veins |
| 4 | `streaming` | Kuramoto, actomyosin, shear stress | Mean Flow |
| 5 | `memory` | Habituation, phục hồi, anticipation | Habituation |

> Ghi chú: tham khảo lý thuyết chi tiết trong `docs/slime-mold-vi.md` và mã nguồn `crates/aether-core/src/sims/slime_mold.rs`.
