# Aether — Bảng tra nhanh (Cheatsheet)

> Tóm tắt 1 trang các phím tắt, thao tác chuột, xuất/nhập dữ liệu, bảng nhanh mô phỏng **Nấm nhầy *Physarum polycephalum*** (`slime_mold`), điểm cuối máy chủ và lệnh kiểm thử.

## 1. Phím tắt bàn phím

Phím tắt được bỏ qua khi đang nhập liệu (`input` / `select` / `textarea`) hoặc giữ `Ctrl` / `Meta` / `Alt`.

| Phím | Chức năng |
|---|---|
| `Space` | Chạy / tạm dừng mô phỏng |
| `R` | Đặt lại mô phỏng |
| `.` | Tiến một khung (single step) |
| `F` | Bật / tắt toàn màn hình khung mô phỏng |
| `T` | Đổi giao diện (nền tối / nền giấy) |
| `L` | Đổi ngôn ngữ giao diện VI / EN |
| `S` | Bật / tắt yêu thích mô phỏng hiện tại |
| `1`–`9` | Chọn nhanh mô phỏng theo thứ tự 1–9 |
| `[` / `]` | Chuyển cấu hình mẫu (preset) trước / sau |
| `/` | Đưa con trỏ vào ô tìm kiếm mô phỏng |
| `P` | Chuyển bảng màu trường tiếp theo (12 bảng màu) |
| `?` | Mở / đóng hộp thoại Trợ giúp & Phím tắt |
| `Esc` | Đóng hộp thoại Trợ giúp |

## 2. Thao tác chuột trên khung mô phỏng

- **Kéo chuột trái**: gửi sự kiện nút 1 cho engine (vẽ trường / kéo vật thể tùy mô phỏng).
- **Kéo chuột phải**: gửi sự kiện nút 2 cho engine (tác động phụ / vẽ chất xua tùy mô phỏng).
- **Cuộn chuột (wheel)**: gửi tín hiệu cuộn / thu phóng cho mô phỏng có hỗ trợ điều hướng.
- Trên màn hình nhỏ, nút **Mô phỏng / Điều khiển** ở thanh trên cùng bật/tắt cột trái và cột phải.

## 3. Nút ngôn ngữ VI/EN & Panel Hiện tượng

- **Nút VI/EN (`#lang-toggle-btn`)** hoặc phím `L`: chuyển qua lại tiếng Việt / English; nút hiển thị ngôn ngữ đích (`EN` khi đang ở `vi`, `VI` khi đang ở `en`). Lựa chọn lưu trong `localStorage` (`aether-lang`) và hỗ trợ tham số URL `?lang=vi` / `?lang=en`.
- **Panel Hiện tượng & Giải thích (`#explanation-panel`)**: nằm cuối cột phải, tự cập nhật theo mô phỏng và ngôn ngữ đang chọn; giải thích cơ chế vật lý của hiện tượng và ý nghĩa các chỉ số quan sát được.

## 4. Xuất / nhập dữ liệu & Sổ thí nghiệm

- **PNG (`export-png-btn`)**: tải khung hình hiện tại `aether-<id>.png`.
- **CSV (`export-csv-btn`)**: tải lịch sử đồ thị chính `aether-<id>-telemetry.csv` (`timestamp_ms,iso_timestamp,<chỉ-số-chính>`).
- **Xuất trạng thái JSON (`export-state-btn`)**: tải `aether-state-<id>-<thời-gian>.json` gồm mô phỏng, preset, bảng màu, seed, tham số và sổ thí nghiệm.
- **Nhập trạng thái JSON (`import-state-btn`)**: khôi phục từ tệp JSON (kiểm tra mã mô phỏng/tùy chọn, kẹp tham số trong miền, gộp sổ thí nghiệm theo `id`).
- **Ghi lại (`record-telemetry-btn`)**: ghi mẫu mỗi 200 ms (chỉ số chính + toàn bộ chỉ số), bấm dừng tải `aether-recording-<id>-<thời-gian>.csv` (`time_s, metric_key, value`).
- **Sao chép CSV chỉ số (`copy-metrics-btn`)**: chép bảng chỉ số hiện tại vào bộ nhớ tạm dạng CSV.
- **Sao chép URL (`copy-url-btn`)**: đồng bộ hash `#sim=...&colormap=...&preset=...&p.<khóa>=...` rồi chép liên kết chia sẻ.
- **Ngẫu nhiên hóa**: nút đổi seed (`random-seed-btn`) hoặc ngẫu nhiên thanh trượt (`random-params-btn`) rồi đặt lại; nút chuyển preset tiếp theo (`next-preset-btn`).
- **Sổ thí nghiệm (`#notebook-panel`, khóa `aether-notebook-v1`, tối đa 40 mục)**:
  - **Lưu ảnh chụp**: lưu mô phỏng, preset, bảng màu, tham số, 12 mẫu đồ thị cuối và chỉ số hiện tại vào `localStorage`.
  - **Xuất / Nhập / Xóa**: xuất/nhập `aether-notebook.json` (chấp nhận mảng hoặc `{ snapshots }` / `{ items }`, gộp theo `id`), xóa từng mục hoặc xóa toàn bộ; mỗi mục có nút **Khôi phục** và **Xóa**.

## 5. Bảng nhanh — Nấm nhầy *Physarum polycephalum* (`slime_mold`)

Lưới toroidal `160 × 120`, bảng màu mặc định `copper`.

### 5.1. Bốn chế độ hành vi (`behavior_mode`)

| Chế độ | Cơ chế chính | Chỉ số cần xem (chính in đậm) |
|---|---|---|
| `foraging` | Jones (2010) đa tác nhân PTS + hóa hướng động + củng cố mạch | **Trail Mass**, Food Reached, Active Veins |
| `maze` | Tero–Nakagaki (`dD/dt = \|Q\|^γ − μD`), Kirchhoff / Poiseuille | **Active Veins**, Path Length, Mean Flow |
| `streaming` | Nhu động actomyosin, khóa pha Kuramoto, thích nghi bán kính | **Mean Flow**, Flow Reversal, Sync Order, Trail Mass |
| `memory` | Quen hóa rào cản lặp lại + phục hồi tự phát + dự đoán chu kỳ | **Habituation**, Anticipation, Food Reached |

### 5.2. Năm cấu hình mẫu (Preset)

| Preset | Chế độ | Đặc điểm |
|---|---|---|
| `foraging_network` | `foraging` | 3 nguồn thức ăn, đàn tác nhân phóng xoắn ốc từ giữa |
| `chemotaxis` | `foraging` | Thêm tường `repel = 1.0` dọc giữa lưới chia đôi vùng |
| `maze` | `maze` | Mê cung có vòng (braid ~35% tường mở), nguồn → đích |
| `shuttle` | `streaming` | Lưới mạch `16 × 12` với dao động nhu động và đảo chiều |
| `habituation` | `memory` | Rào cản `repel` lặp lại theo `stimulus_period` (mặc định 30) |

### 5.3. Mẹo kéo chuột & tham số chính

- **Giữ chuột trái và kéo**: thả / thêm nguồn **thức ăn** (`food`, bán kính 8 ô, biên độ 1.0) — tác nhân bị thu hút.
- **Giữ chuột phải và kéo**: vẽ vùng **muối / chất xua** (`repel`, bán kính 8 ô, biên độ 1.0) — tác nhân né tránh.
- Kéo chuột chỉ có tác dụng ở chế độ `foraging` và `memory`; bị bỏ qua ở `maze` và `streaming`.
- Thử tăng `flow_gamma` lên khoảng `2.0` ở `maze` để hội tụ mạch nhanh hơn; chỉnh `decay` (0.005–0.15) và `diffusion` (0–1) ở `foraging` để thấy sự chuyển đổi giữa mạng dày và mạch mảnh; đổi `stimulus_period` (10–120) ở `memory` để quan sát nhịp quen hóa.

## 6. Điểm cuối máy chủ (khi chạy kèm server cục bộ)

- `GET /health`: kiểm tra tình trạng hoạt động của máy chủ.
- `GET /api/sims`: trả về danh sách mô phỏng hiện có.

## 7. Lệnh build & kiểm thử nhanh

```bash
cargo test --workspace
node tests/wasm_abi.mjs
node tests/i18n_check.mjs
node tests/static_ui_check.mjs
pwsh tools/check-all.ps1
```
