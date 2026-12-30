# Bộ giao thức thí nghiệm mô phỏng *Physarum polycephalum* (`slime_mold`)

> Tài liệu thực hành nâng cao cho `crates/aether-core/src/sims/slime_mold.rs` (Aether).
> Gồm 10 giao thức có cấu trúc, phủ đủ 4 chế độ `behavior_mode`: `foraging` (Jones PTS), `maze` (Tero–Nakagaki), `streaming` (Kuramoto + ứng suất cắt) và `memory` (quen, phục hồi, dự đoán).
> Mọi preset, tham số và chỉ số đều đối chiếu trực tiếp với mã nguồn. Chỉ số hiển thị theo thứ tự: `Mode`, `Trail Mass`, `Food Reached`, `Active Veins`, `Path Length`, `Mean Flow`, `Flow Reversal`, `Sync Order`, `Habituation`, `Anticipation`, `Steps`.

## Quy ước chung khi ghi dữ liệu

- **Thang thời gian:** `scale = clamp(dt * 60, 0.25, 2.0) * time_scale`; ở nhịp 60 FPS (`dt = 1/60`), `scale = time_scale`. Các bước dưới đây tính theo `Steps`.
- **Năm preset:** `foraging_network` (`foraging`, 3 nguồn thức ăn bán kính 7 tại `(0.22W, 0.28H)`, `(0.78W, 0.30H)`, `(0.50W, 0.78H)`; 3500 tác nhân phóng quanh `(0.5W, 0.5H)` bán kính 12), `chemotaxis` (`foraging` + tường `repel = 1.0` tại `gx ∈ [W/2−3, W/2+2]`), `maze` (`maze`), `shuttle` (`streaming`), `habituation` (`memory`: thức ăn bán kính 8 tại `(0.85W, 0.5H)`, dải `repel` tại `gx ∈ [W/2−4, W/2+4]`, tác nhân xuất phát tại `(0.34W, 0.5H)` bán kính 8).
- **Mặc định nền:** `agents = 3500`, `sensor_angle_deg = 22.5`, `sensor_offset = 9`, `turn_angle_deg = 45`, `decay = 0.04`, `diffusion = 0.35`, `flow_gamma = 1.8`, `mortality = 0.35`, `stimulus_period = 30`, `time_scale = 1.0`, `seed = 1337`.
- **Reset có kiểm soát:** đổi `seed`, `behavior_mode`, preset hoặc `agents` (ở `foraging`/`memory`) sẽ khởi tạo lại; riêng `maze`, cùng `seed` luôn sinh cùng một mê cung khi Reset nên so sánh `flow_gamma`/`mortality` là so sánh trên cùng cấu trúc.
- **Chuột (chỉ `foraging`/`memory`):** chuột trái/kéo đóng dấu `food` bán kính 8, biên độ 1.0; chuột phải/kéo đóng dấu `repel` bán kính 8, biên độ 1.0 (trường kẹp `[0, 2]`). Vô hiệu trong `maze` và `streaming`.

---

## Giao thức 1 — Tự tổ chức mạng kiếm ăn cơ bản (Jones 2010)

- **Mục tiêu:** Đo sự hình thành và bão hòa của mạng mạch stigmergy nối tâm xuất phát tới 3 nguồn thức ăn.
- **Preset & thiết lập:** `foraging_network`; giữ toàn bộ mặc định (`behavior_mode = foraging`, `agents = 3500`, `seed = 1337`).
- **Thao tác:** Reset → ghi ở `Steps = 0, 25, 300, 600, 900`.
- **Chỉ số ghi:** `Trail Mass`, `Food Reached`, `Active Veins`, `Steps` (chỉ số chính: `Trail Mass`).
- **Quan sát kỳ vọng:** sau 25 bước `Trail Mass > 0` và `Active Veins > 0`; `Food Reached` tăng dần về phía 1.00 khi cả 3 đĩa thức ăn (`food > 0.5`) có vết (`trail > 0.2`); `Active Veins` (ô có `trail > 0.15`) bão hòa quanh dải mạch nối nguồn thay vì phủ kín 19 200 ô; `Trail Mass` tăng nhanh rồi chững lại do cân bằng lắng đọng `(1 + 0.5·food)·scale` và phân rã `(1 − decay·scale)`.
- **Câu hỏi phân tích:** Vì sao `Trail Mass` bão hòa thay vì tăng mãi? `Food Reached` và `Trail Mass` có luôn biến thiên cùng chiều?
- **Diễn giải sinh học:** Phản ánh tự tổ chức mạng mạch plasmodium không cần hệ thần kinh: tác nhân để lại vết hóa chất, hội tụ thành băng mạch (vein-like bands) nối các điểm dinh dưỡng (Jones 2010).

## Giao thức 2 — Quét khuyếch tán – phân rã của trường vết

- **Mục tiêu:** Tách vai trò của `decay` (phân rã) và `diffusion` (làm mờ) lên độ đậm và độ sắc nét của mạng.
- **Preset & thiết lập:** `foraging_network`; giữ mặc định trừ biến cần đổi.
- **Thao tác:** (a) Quét `decay = 0.005, 0.04, 0.08, 0.15` với `diffusion = 0.35`; (b) Reset, đặt `decay = 0.04` và quét `diffusion = 0.0, 0.05, 0.35, 0.65, 1.0`; mỗi lần chạy đến `Steps = 600` rồi ghi.
- **Chỉ số ghi:** `Trail Mass`, `Active Veins`, `Food Reached`, `Steps`.
- **Quan sát kỳ vọng:** `decay` tăng từ 0.005 lên 0.15 làm giảm `Trail Mass` và thu hẹp `Active Veins`, mạch mảnh dễ đứt và `Food Reached` có thể giảm; `diffusion` cao làm nhòe vết 5 điểm `(4c+l+r+u+d)/8`, giảm tương phản mạch; `diffusion = 0` giữ vết cứng theo từng bước tác nhân.
- **Câu hỏi phân tích:** Ngưỡng `decay`/`diffusion` nào làm mạng chuyển từ dải băng liên tục sang các cụm rời rạc? Tỉ số `decay`/`diffusion` hay giá trị tuyệt đối quyết định hình thái?
- **Diễn giải sinh học:** Tương ứng cân bằng giữa khuếch tán chất dẫn dụ ngoài môi trường và hoạt tính phân hủy của plasmodium; mạng thật cũng phải giữ ghi nhớ không gian đủ lâu để củng cố mạch nhưng đủ nhạy để tái cấu trúc.

## Giao thức 3 — Hóa hướng âm và tường đẩy trung tâm (`Chemotaxis & Aversion`)

- **Mục tiêu:** So sánh kiếm ăn khi có dải `repel` chia đôi lưới với đối chứng không có tường.
- **Preset & thiết lập:** `chemotaxis` (tường `repel = 1.0` tại 6 cột `gx ∈ [W/2−3, W/2+2]`) so với `foraging_network`; cùng `seed = 1337`, mặc định còn lại.
- **Thao tác:** (1) Chạy `chemotaxis` đến `Steps = 300`, `900`; (2) Reset, dùng chuột phải/kéo thêm một đoạn tường `repel` ngắn gần một nguồn thức ăn (bán kính 8), chạy thêm đến `Steps = 1200`; (3) Chạy đối chứng `foraging_network` ở `Steps = 300`, `900`.
- **Chỉ số ghi:** `Food Reached`, `Active Veins`, `Trail Mass`, `Steps`.
- **Quan sát kỳ vọng:** vùng tường có ít vết (hiển thị tối do trừ `0.7·repel`); tác nhân vòng qua hai đầu lưới (lưới toroidal) hoặc dừng trước tường; `Food Reached` tăng chậm hơn đối chứng ở cùng mốc bước; tường vẽ thêm bằng chuột tạo thêm trở ngại cục bộ.
- **Câu hỏi phân tích:** Vì sao trọng số phạt `−3·repel·(1 − 0.9·hab)` lớn hơn ưu đãi `+2·food`? Nếu tường chỉ phủ một đoạn (không kín), mạng có tìm lối vòng quanh không?
- **Diễn giải sinh học:** Hóa hướng âm (tránh muối, chất độc, ánh sáng xanh) thường mang tính bảo vệ, ưu tiên né tránh hơn tìm kiếm; plasmodium thật chọn lối đi vòng quanh vật cản thay vì xuyên qua.

## Giao thức 4 — Hình học cảm biến và bước quay

- **Mục tiêu:** Xác định ảnh hưởng của góc cảm biến, tầm cảm biến và biên độ quay lên hình thái mạng.
- **Preset & thiết lập:** `foraging_network`; giữ mặc định trừ biến quét.
- **Thao tác:** (a) Quét `sensor_angle_deg = 10, 22.5, 45, 60, 90` (cố định `sensor_offset = 9`, `turn_angle_deg = 45`); (b) Reset, quét `sensor_offset = 2, 3, 9, 20, 30`; (c) Reset, quét `turn_angle_deg = 5, 15, 45, 80`; mỗi lần chạy đến `Steps = 600`.
- **Chỉ số ghi:** `Active Veins`, `Trail Mass`, `Food Reached`, `Steps`.
- **Quan sát kỳ vọng:** góc rộng (`60–90°`) phát hiện nguồn lệch bên tốt hơn nhưng dễ bỏ vết hẹp; `sensor_offset` nhỏ (`2–3`) bám vết cục bộ và tạo mạng vụn, offset lớn (`20–30`) nhìn xa hơn nhưng vượt qua khe mạch; `turn_angle_deg` rất nhỏ làm tác nhân khó đổi hướng, rất lớn (`80°`) tạo chuyển động giật cục, `Active Veins` tăng.
- **Câu hỏi phân tích:** Cặp `(sensor_angle_deg, sensor_offset)` nào cho `Food Reached` cao nhất tại 600 bước? Hình thái mạng thay đổi thế nào giữa "nhánh mịn" và "cụm vón cục"?
- **Diễn giải sinh học:** Tương ứng bán kính thăm dò của vùng đầu plasmodium (growth front) — cân bằng giữa tầm nhìn hóa học và độ chính xác theo dấu vết cũ.

## Giao thức 5 — Hội tụ đường đi ngắn nhất trong mê cung (Tero–Nakagaki)

- **Mục tiêu:** Theo dõi sự khu trú độ dẫn từ mạng đều ban đầu về hành lang dẫn nối `src = (1, 1)` tới `sink = (45, 29)` trên mê cung `48 × 32` (braid 35%).
- **Preset & thiết lập:** `maze` (`behavior_mode = maze`); mặc định `flow_gamma = 1.8`, `mortality = 0.35`, `time_scale = 1.0`, `seed = 1337`. Ghi lại seed vì cấu trúc mê cung phụ thuộc seed.
- **Thao tác:** Reset → ghi ở `Steps = 30, 120, 300, 600`. Chú ý `Path Length` trước khi có mạch active liên thông sẽ rơi về giá trị BFS toàn mạng (`shortest`).
- **Chỉ số ghi:** `Active Veins`, `Path Length`, `Mean Flow`, `Trail Mass`, `Steps` (chỉ số chính: `Active Veins`).
- **Quan sát kỳ vọng:** `Mean Flow > 0` ngay sau vài bước (30 vòng SOR, `ω = 1.5`, nguồn `p[src] → 1`, hút `p[sink] = 0`); phản hồi `d ← clamp(d + 0.08·scale·(min((|Q|/q_ref)^γ, 50) − μ·d), 1e-4, 200)` làm `Active Veins` (cạnh `d > 0.1·max_d` và `d > 1e-3`) giảm dần từ gần toàn bộ cạnh xuống vài nhánh chính; `Path Length` (BFS chỉ qua cạnh `d ≥ 0.15·max_d`) giảm về gần đường ngắn nhất; `Trail Mass` (độ dẫn trung bình) ổn định ở cân bằng.
- **Câu hỏi phân tích:** Vì sao `Path Length` có thể nhảy về giá trị `shortest` khi mạng active bị đứt liên thông? `Active Veins` cuối cùng xấp xỉ `Path Length` hay còn giữ nhánh vòng do braid 35%?
- **Diễn giải sinh học:** Mô phỏng thí nghiệm mê cung Nakagaki (2000) và mạng dòng Tero–Nakagaki (2007): mạch dẫn nhiều dòng được củng cố, mạch yếu teo đi, để lại đường ngắn nhất giữa hai nguồn.

## Giao thức 6 — Phân nhánh theo γ, μ và độ bền liên thông

- **Mục tiêu:** Kiểm chứng hiện tượng bifurcation theo `flow_gamma` và vai trò của `mortality` lên độ thưa mạng và khả năng giữ tuyến dự phòng.
- **Preset & thiết lập:** `maze`; giữ `seed = 1337` cho mọi lần reset để dùng đúng một mê cung.
- **Thao tác:** (a) Với `mortality = 0.35`, chạy `flow_gamma = 1.0, 1.8, 2.5` đến `Steps = 300`; (b) Reset, với `flow_gamma = 1.8`, chạy `mortality = 0.05, 0.35, 0.80` đến `Steps = 300`; (c) Reset, đổi `seed = 42` (giữ γ = 1.8, μ = 0.35), chạy `Steps = 300` để kiểm tra khác biệt do mê cung.
- **Chỉ số ghi:** `Active Veins`, `Path Length`, `Trail Mass`, `Mean Flow`, `Steps`.
- **Quan sát kỳ vọng:** `flow_gamma = 1.0` giữ mạng dàn đều hơn (`Active Veins` cao hơn), `flow_gamma = 2.5` khu trú mạnh nhất (`Active Veins` thấp, `Path Length` ngắn hơn); `mortality = 0.80` làm mạng mỏng nhanh, `mortality = 0.05` giữ nhiều nhánh; `Mean Flow` luôn dương và hữu hạn. Lưu ý `flow_gamma` bị kẹp nội bộ `[1.0, 3.0]`, `mortality` kẹp `[0.01, 2.0]`.
- **Câu hỏi phân tích:** Vì sao γ là tham số quyết định phân nhánh còn μ chủ yếu điều chỉnh tốc độ teo? Mạng giữ bao nhiêu vòng dự phòng (braid) — ảnh hưởng gì tới độ tin cậy (fault tolerance)?
- **Diễn giải sinh học:** Liên hệ Tero et al. (2010, mạng tàu Tokyo): mạng *Physarum* cân bằng giữa chi phí tổng chiều dài mạch (cost), độ tin cậy khi đứt một nhánh và hiệu quả vận chuyển.

## Giao thức 7 — Dòng chảy con thoi và đồng bộ pha Kuramoto

- **Mục tiêu:** Quan sát dao động con thoi theo chu kỳ, khóa pha các dao động actomyosin và thích nghi bán kính mạch trên lưới `16 × 12` (192 nút, 356 cạnh).
- **Preset & thiết lập:** `shuttle` (`behavior_mode = streaming`); mặc định `time_scale = 1.0`, `seed = 1337`. Tần số riêng `ω_i ≈ 2π/60` nên một chu kỳ xấp xỉ 60 bước khi `time_scale = 1`.
- **Thao tác:** Reset → ghi ở `Steps = 15, 30, 45, 60, 120, 300, 600`; quan sát dấu `Flow Reversal` qua các mốc để thấy đảo chiều con thoi.
- **Chỉ số ghi:** `Mean Flow`, `Flow Reversal`, `Sync Order`, `Trail Mass`, `Steps` (chỉ số chính: `Mean Flow`).
- **Quan sát kỳ vọng:** `Mean Flow = Σ|Q_e|/E > 0` do nguồn áp `src_i = −0.6·ω_i·cos(φ_i)·(0.4 + 0.6x)`; `Flow Reversal = h_net/h_abs` trên các cạnh ngang đổi dấu dương/âm qua mỗi chu kỳ (~60 bước), như kiểm thử `streaming_flow_reverses`; `Sync Order = |Σe^{iφ_i}|/192` tăng từ thấp lên cao khi ghép Kuramoto `K = 0.8` khóa pha; `Trail Mass` (bán kính trung bình, khởi đầu `r = 0.8`) thích nghi theo ứng suất cắt `τ = |Q|/(r³ + 0.05)`, `r ← clamp(r + 0.02·scale·(τ − 0.4r), 0.15, 2.2)`, phân hóa thành mạch lớn và mạch nhỏ.
- **Câu hỏi phân tích:** Vì sao `Sync Order` bị giới hạn `[0, 1]` và khi nào dao động mạnh? Chu kỳ đảo chiều trong mô phỏng (~60 bước) khác gì chu kỳ ~90 giây ngoài tự nhiên (Kamiya 1950)?
- **Diễn giải sinh học:** Sóng co bóp actomyosin tạo gradient áp suất kiểu Poiseuille (`Q ∝ r⁴Δp`), các đoạn mạch khóa pha qua tương tác thủy động, mạch dẫn nhiều nở rộng — cơ sở của shuttle streaming và tái cấu trúc mạch.

## Giao thức 8 — Thang thời gian và độ ổn định theo seed của streaming

- **Mục tiêu:** Kiểm tra tốc độ đồng bộ pha theo `time_scale` và tính lặp lại của kết quả theo `seed`.
- **Preset & thiết lập:** `shuttle`; giữ mặc định trừ biến đổi.
- **Thao tác:** (a) Chạy `time_scale = 0.2`, `1.0`, `2.0` (cùng `seed = 1337`) đến `Steps = 300`; (b) Reset, đặt `seed = 42` (giữ `time_scale = 1.0`), chạy đến `Steps = 300`; (c) Tùy chọn, ở `time_scale = 1.0` lấy mẫu `Flow Reversal` cách nhau 10 bước trong `Steps = 0..120`.
- **Chỉ số ghi:** `Sync Order`, `Mean Flow`, `Flow Reversal`, `Trail Mass`, `Steps`.
- **Quan sát kỳ vọng:** `time_scale` lớn làm `scale` lớn, `Sync Order` tiến nhanh hơn theo số bước và bán kính `r` thích nghi nhanh hơn; `time_scale = 0.2` cho tiến trình chậm, ít bước tích lũy; đổi `seed` làm pha ban đầu `φ_i = 0.12x + 0.1(rand − 0.5)` và `ω_i` lệch nhẹ, nhưng `Sync Order` vẫn tăng và `Mean Flow > 0`.
- **Câu hỏi phân tích:** Tốc độ tăng `Sync Order` theo `time_scale` có tuyến tính không? Kết quả định tính (đồng bộ, đảo chiều) có bền vững khi đổi seed không?
- **Diễn giải sinh học:** Nhịp co bóp của plasmodium thay đổi theo nhiệt độ và điều kiện nuôi cấy; mô hình cho thấy khóa pha toàn mạng là thuộc tính bền vững, không phụ thuộc chính xác pha khởi tạo từng đoạn mạch.

## Giao thức 9 — Quen (habituation) và phục hồi tự phát

- **Mục tiêu:** Đo sự giảm phản ứng né tránh dải `repel` sau các chu kỳ tiếp xúc lặp lại và sự phục hồi khi dải tạm tắt.
- **Preset & thiết lập:** `habituation` (`behavior_mode = memory`); mặc định `agents = 3500`, `stimulus_period = 30`, `time_scale = 1.0`, `seed = 1337`. Lịch: `pulse` ở 4 bước đầu của 3 chu kỳ đầu (`Steps 0–3, 30–33, 60–63`), `withheld_window` ở 4 bước cuối chu kỳ 4 (`Steps 116–119`), `strip_on` bật 6 chu kỳ tắt 2 chu kỳ theo chu kỳ 8 (`strip_on = false` tại các chu kỳ 6–7, tức `Steps 180–239`, và 14–15, tức `Steps 420–479`).
- **Thao tác:** Reset → ghi ở `Steps = 30, 60, 90, 116, 119, 120, 180, 240, 300`; chạy tiếp đến `Steps = 480` để xác nhận chu kỳ tắt thứ hai.
- **Chỉ số ghi:** `Habituation`, `Anticipation`, `Food Reached`, `Trail Mass`, `Active Veins`, `Steps` (chỉ số chính: `Habituation`).
- **Quan sát kỳ vọng:** `Habituation` (trung bình `hab`) tăng từ 0.000 theo `hab += 0.006·scale·(1 − hab)` khi tác nhân ở vùng `|gx − W/2| ≤ 14` và `strip_on`, nên tăng chậm dần tiệm cận; trong pha phòng vệ (`pulse`/`withheld_window`) tốc độ còn `0.4` và không lắng đọng vết; khi `!strip_on`, `hab -= 0.002·scale·hab` nên `Habituation` giảm nhẹ (phục hồi tự phát); `Anticipation = 0.00` ở các chu kỳ 0–2, đạt `1.00` tại `Steps 116–119`, sau đó suy giảm `×0.9` mỗi bước; trọng số `repel` hiệu dụng giảm còn `1 − 0.9·hab`, giúp tác nhân vượt dải về phía thức ăn nên `Food Reached` tăng dần.
- **Câu hỏi phân tích:** Vì sao `Habituation` không đạt 1.000 ngay? Nhịp phục hồi `0.002` chậm hơn nhịp học `0.006` bao nhiêu lần, và điều đó nói gì về trí nhớ ngắn hạn/trung hạn của plasmodium?
- **Diễn giải sinh học:** Tương ứng Boisseau et al. (2016) và Boussard et al. (2019): plasmodium quen dần với chất kích thích vô hại lặp lại và phục hồi phản ứng né tránh khi ngừng kích thích.

## Giao thức 10 — Pha dự đoán và ảnh hưởng của chu kỳ kích thích

- **Mục tiêu:** Kiểm tra `Anticipation` và tốc độ tích lũy `Habituation` khi thay đổi `stimulus_period` và `time_scale`; liên hệ dự đoán định kỳ (Saigusa 2008, Reid 2012).
- **Preset & thiết lập:** `habituation` (`behavior_mode = memory`); `seed = 1337`, `agents = 3500`.
- **Thao tác:** (a) Chạy `stimulus_period = 30` (mặc định) và ghi `Steps = 120` (đã có ở Giao thức 9); (b) Reset, đặt `stimulus_period = 60`, ghi ở `Steps = 120, 180, 236, 239, 240`; (c) Reset, đặt `stimulus_period = 15`, ghi ở `Steps = 56, 59, 60`; (d) Reset, giữ `stimulus_period = 30`, đặt `time_scale = 2.0`, chạy `Steps = 60` và `Steps = 90` để so sánh tốc độ tăng `Habituation` (nhớ `scale = 2.0`, `period` vẫn tính theo `Steps`).
- **Chỉ số ghi:** `Habituation`, `Anticipation`, `Food Reached`, `Trail Mass`, `Steps`.
- **Quan sát kỳ vọng:** `withheld_window` luôn rơi vào `cycle == 3`, tức 4 bước cuối của chu kỳ thứ tư: `period = 15 → Steps 56–59`, `period = 30 → Steps 116–119`, `period = 60 → Steps 236–239`; `Anticipation` chỉ bằng `1.00` đúng cửa sổ này rồi tắt `×0.9` mỗi bước; `Habituation` tăng nhanh gấp đôi khi `time_scale = 2.0` ở cùng số bước (do hệ số `0.006·scale`), nhưng vẫn bị kẹp `[0, 1]`.
- **Câu hỏi phân tích:** Trong mã nguồn, `Anticipation` là chỉ báo cửa sổ cố định (`cycle == 3`) chứ chưa học pha từ chuỗi kích thích thực tế — cần bổ sung gì để mô phỏng việc bỏ lỡ vài chu kỳ (Reid 2012) hoặc thay đổi pha cho ăn? Việc Reset đưa `Habituation` về 0 tương ứng phục hồi tự phát hay mất trí nhớ khi phân mảnh plasmodium?
- **Diễn giải sinh học:** Saigusa et al. (2008) và Reid et al. (2012) cho thấy *Physarum* chủ động hướng tới nguồn thức ăn trước giờ cho ăn định kỳ; mô phỏng Aether hiện ghi nhận hành vi phòng vệ trong cửa sổ rút kích thích và suy giảm sau đó, đồng thời cho thấy trí nhớ thời gian phụ thuộc nhịp kích thích.

---

## Bảng tổng hợp 10 giao thức

| # | Preset | Chế độ | Cơ chế trọng tâm | Chỉ số chính | Biến chính |
|---|---|---|---|---|---|
| 1 | `foraging_network` | `foraging` | Jones 2010, tự tổ chức mạng | `Trail Mass` | mặc định |
| 2 | `foraging_network` | `foraging` | Khuếch tán – phân rã | `Trail Mass` | `decay`, `diffusion` |
| 3 | `chemotaxis` / `foraging_network` | `foraging` | Hóa hướng âm, tường `repel` | `Trail Mass` | preset, chuột phải |
| 4 | `foraging_network` | `foraging` | Hình học cảm biến | `Trail Mass` | `sensor_angle_deg`, `sensor_offset`, `turn_angle_deg` |
| 5 | `maze` | `maze` | Tero–Nakagaki, hội tụ đường ngắn nhất | `Active Veins` | `flow_gamma`, `mortality` |
| 6 | `maze` | `maze` | Phân nhánh γ–μ, độ bền | `Active Veins` | `flow_gamma`, `mortality`, `seed` |
| 7 | `shuttle` | `streaming` | Kuramoto, con thoi, ứng suất cắt | `Mean Flow` | mặc định |
| 8 | `shuttle` | `streaming` | Thang thời gian, ổn định seed | `Mean Flow` | `time_scale`, `seed` |
| 9 | `habituation` | `memory` | Quen, phục hồi tự phát | `Habituation` | mặc định (`stimulus_period = 30`) |
| 10 | `habituation` | `memory` | Dự đoán định kỳ, nhịp kích thích | `Habituation` | `stimulus_period`, `time_scale` |

> Tham khảo lý thuyết và ánh xạ chi tiết tại `docs/slime-mold-vi.md`; hướng dẫn thực hành cơ bản tại `docs/slime-mold-lab-vi.md`; mã nguồn `crates/aether-core/src/sims/slime_mold.rs`.
