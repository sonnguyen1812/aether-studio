# FAQ nhanh — Mô phỏng Nấm nhầy (`slime_mold`)

> Hỏi–đáp ngắn bám sát `crates/aether-core/src/sims/slime_mold.rs` (lưới gốc `160 × 120`, bảng màu mặc định `copper`, thể loại Biology). Bản chi tiết hơn xem [slime-mold-faq-vi.md](slime-mold-faq-vi.md).

## 1. Mô phỏng `slime_mold` có những chế độ nào?
Bốn chế độ qua tham số `behavior_mode`: `foraging` (Foraging Network), `maze` (Maze Solver — Tero), `streaming` (Shuttle Streaming), `memory` (Memory & Habituation). Đổi `behavior_mode` sẽ tự động gọi `reset()` để dựng lại bố cục. Mặc định: `agents = 3500`, `sensor_angle_deg = 22.5`, `sensor_offset = 9`, `turn_angle_deg = 45`, `decay = 0.04`, `diffusion = 0.35`, `flow_gamma = 1.8`, `mortality = 0.35`, `stimulus_period = 30`, `time_scale = 1.0`, `seed = 1337`.

## 2. Năm preset tương ứng ra sao?
`apply_preset` ánh xạ: `foraging_network` → `foraging` không có tường xua đuổi; `chemotaxis` → `foraging` có tường `repel` 6 cột giữa lưới (`gx ∈ [W/2 − 3, W/2 + 2]`); `maze` → `maze`; `shuttle` → `streaming`; `habituation` → `memory`. Mọi preset đều gọi `reset()`.

## 3. Làm sao chạy chế độ kiếm ăn (`foraging`)?
Chọn preset `foraging_network` (hoặc `chemotaxis` để xem hóa hướng âm). Mặc định 3500 tác nhân (500–8000), 3 nguồn thức ăn bán kính 7, lõi PTS kiểu Jones (2010): 3 cảm biến, xoay `±turn_angle_deg`, lắng đọng vết, khuyếch tán 5 điểm và phân rã. Chỉ số chính là **Trail Mass**.

## 4. Làm sao chạy chế độ giải mê cung (`maze`)?
Chọn preset `maze`. Mê cung `48 × 32` sinh bằng DFS backtracker rồi braid ~35% tường nội thất; nguồn `(1, 1)`, điểm hút `(45, 29)`. Mỗi bước chạy 30 vòng SOR giải áp suất, tính lưu lượng `Q = (d/len)Δp`, rồi cập nhật độ dẫn `d`. Chỉ số chính là **Active Veins**.

## 5. Làm sao chạy chế độ dòng chảy con thoi (`streaming`)?
Chọn preset `shuttle`. Lưới `16 × 12` (192 nút, 356 cạnh), bán kính ống `r` ban đầu `0.8`, nguồn áp dao động hình sin, 20 vòng SOR với `c = r⁴`, ghép pha Kuramoto (`K = 0.8`) và thích nghi bán kính theo ứng suất cắt. Chỉ số chính là **Mean Flow**.

## 6. Làm sao chạy chế độ trí nhớ (`memory`)?
Chọn preset `habituation`. Dùng lõi PTS như `foraging` với một nguồn thức ăn ở `(0.85W, 0.5H)` và dải `repel` giữa lưới; dải bật 6 chu kỳ rồi tắt 2 chu kỳ (chu kỳ 8) để mô phỏng quen và phục hồi tự phát. Chỉ số chính là **Habituation**.

## 7. Các chỉ số trong bảng Metrics nghĩa là gì?
- **Trail Mass:** `foraging`/`memory` = trung bình trường `trail`; `maze` = trung bình độ dẫn `d`; `streaming` = bán kính ống `r` trung bình.
- **Food Reached:** `foraging`/`memory` = tỉ lệ ô thức ăn (`food > 0.5`) có `trail > 0.2`.
- **Active Veins:** `foraging`/`memory` = số ô có `trail > 0.15`; `maze` = số cạnh có `d > 0.1·max_d` và `d > 1e-3`.
- **Path Length:** chỉ dùng ở `maze` — độ dài BFS qua các cạnh đang hoạt động (`d ≥ 0.15·max_d`), fallback về đường ngắn nhất.
- **Mean Flow:** `maze` = `q_ref` (trung bình `|Q|`); `streaming` = trung bình `|Q|` toàn lưới.
- **Flow Reversal:** `streaming` = `clamp(h_net / h_abs, -1, 1)` trên các cạnh ngang; đổi dấu thể hiện chiều dòng đảo.
- **Sync Order:** `streaming` = tham số trật tự Kuramoto `|Σ e^{iφ}| / 192 ∈ [0, 1]`.
- **Habituation / Anticipation:** `memory` — trung bình `hab` và cờ cửa sổ dự đoán (`1.0` ở 4 bước cuối chu kỳ 4, suy giảm `×0.9`).

## 8. Vì sao các mạch trong mê cung tự teo (prune)?
Vì cập nhật độ dẫn `d ← clamp(d + 0.08·scale·(min((|Q|/q_ref)^γ, 50) − μ·d), 1e-4, 200)` với `γ = 1.8 > 1` tạo phản hồi dương phi tuyến: cạnh nhiều dòng được củng cố nhanh hơn, hút thêm dòng; nhánh ít dòng bị `−μ·d` (`μ = 0.35`) bào mòn. Muốn mạng phân tán hơn hãy giảm `flow_gamma` về gần `1.0`, hoặc tăng `mortality` để teo nhanh hơn.

## 9. Muốn tương tác bằng chuột thì làm sao?
Trong `foraging` và `memory`: giữ chuột trái (`buttons & 1`) để đóng dấu thức ăn, chuột phải (`buttons & 2`) để đóng dấu chất xua đuổi — bán kính `8.0` ô, biên độ `+1.0`, trường kẹp `[0, 2]`; nếu bấm cả hai, chuột phải được ưu tiên. Ở `maze` và `streaming`, tương tác chuột bị vô hiệu hóa.

## 10. Cách đặt lại (reset) và so sánh hai lần chạy?
`reset()` đặt `rng_state = seed + 1` rồi dựng lại bố cục; tham số `seed` (1–9999, mặc định 1337), `behavior_mode` và `agents` (ở `foraging`/`memory`) tự gọi `reset()`. Cùng `seed` cho cùng bố cục và kết quả tái lập được; đổi `seed` sẽ đổi mê cung/tác nhân. Để so sánh công bằng, giữ cố định `seed` và chỉ thay một tham số (ví dụ `flow_gamma`, `mortality`, `diffusion`, `time_scale` — các tham số này đổi trực tiếp không reset).

## 11. `time_scale` và `stimulus_period` ảnh hưởng thế nào?
Mỗi bước dùng `scale = clamp(dt·60, 0.25, 2.0) · time_scale`; `time_scale` (0.1–4.0, mặc định 1.0) tăng/giảm tốc độ tiến hóa mà không đổi bố cục. `stimulus_period` (10–120, mặc định 30 bước) chỉ điều khiển chu kỳ kích thích/phòng vệ ở chế độ `memory`.

## 12. Mô hình có những giới hạn gì?
- Kích thước lưới gốc cố định (`160 × 120` cho `foraging`/`memory`, `48 × 32` cho `maze`, `16 × 12` cho `streaming`); chỉ hiển thị co giãn theo cửa sổ.
- `foraging`/`memory` dùng biên tuần hoàn (toroidal); khuyếch tán 5 điểm đơn giản; SOR số vòng cố định (30 ở `maze`, 20 ở `streaming`).
- Mỗi chế độ chỉ cập nhật một phần chỉ số; các chỉ số còn lại đứng ở `0`.
- `maze` chỉ có một cặp nguồn–hút cố định và không hỗ trợ chuột; `streaming` là mô hình hiện tượng học với nguồn áp hình sin; `memory` lưu `hab` theo từng tác nhân và `anticipation` là cửa sổ cố định `cycle == 3`.
