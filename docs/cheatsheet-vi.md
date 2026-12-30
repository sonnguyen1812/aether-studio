# Aether — Bảng tra nhanh (Cheatsheet)

> Tóm tắt 1 trang các phím tắt, thao tác chuột, đồ thị lịch sử chỉ số, xuất/nhập dữ liệu, tham số URL chia sẻ, bảng nhanh **Nấm nhầy *Physarum polycephalum*** (`slime_mold`), điểm cuối máy chủ và lệnh kiểm thử. Aether là studio vật lý tính toán trên trình duyệt (Rust + WebAssembly) gồm **89 mô phỏng**.

## 1. Phím tắt bàn phím

Phím tắt được bỏ qua khi đang nhập liệu (`input` / `select` / `textarea`) hoặc giữ `Ctrl` / `Meta` / `Alt` (không có bảng lệnh `Ctrl+K`). Riêng `Esc` vẫn đóng hộp thoại Trợ giúp.

| Phím | Chức năng |
|---|---|
| `Space` | Chạy / tạm dừng mô phỏng |
| `R` | Đặt lại mô phỏng |
| `.` | Tiến một khung (`1/60 s`) |
| `F` | Bật / tắt toàn màn hình khung `#stage` |
| `T` | Đổi giao diện (nền tối / nền giấy Archive Paper, khóa `aether-theme`) |
| `S` | Bật / tắt yêu thích mô phỏng hiện tại (`aether-favorites-v1`) |
| `L` | Đổi ngôn ngữ giao diện VI / EN (`aether-lang`) |
| `1`–`9` | Chọn nhanh mô phỏng theo thứ tự danh sách |
| `[` / `]` | Chuyển cấu hình mẫu (preset) trước / sau |
| `/` | Đưa con trỏ vào và bôi đen ô tìm kiếm (`#sim-search`) |
| `P` | Chuyển bảng màu trường tiếp theo (12 bảng màu) |
| `?` | Mở / đóng hộp thoại Trợ giúp & Phím tắt |
| `Esc` | Đóng hộp thoại Trợ giúp |

## 2. Thao tác chuột, khung vẽ & khám phá

- **Kéo chuột trái** (bitmask `1`): công cụ chính (nấm nhầy: thả thức ăn; dịch bệnh: lây nhiễm; cháy rừng: đốt).
- **Kéo chuột phải** (bitmask `2`): công cụ phụ (nấm nhầy: thả chất xua; dịch bệnh: cách ly; cháy rừng: đường cắt lửa).
- **Cuộn chuột (wheel)**: gửi tín hiệu thu phóng `(offsetX, offsetY, deltaY > 0 ? 1 : 0)` cho mô phỏng hỗ trợ.
- **Cột di động**: nút **Mô phỏng** (`#btn-toggle-sims`) và **Điều khiển** (`#btn-toggle-controls`) bật/tắt cột trái và cột phải.
- **Khám phá**: tìm kiếm bên trái, nút lọc **Chỉ yêu thích** (`#fav-filter-btn`), nhóm Yêu thích (`aether-favorites-v1`) và Gần đây (`aether-recent-v1`, tối đa 6 mục).

## 3. Đồ thị lịch sử chỉ số, xuất/nhập & sổ thí nghiệm

- **Đồ thị đo lường chính (`#plot-canvas`)**: đường diễn biến chỉ số chính (`plotKey`), giữ 90 mẫu gần nhất; nút **Sao chép CSV chỉ số** (`#copy-metrics-btn`) chép bảng chỉ số hiện tại dạng `key,value`.
- **Lịch sử chỉ số (`#metric-history-panel`)**: canvas `#metric-history-canvas` vẽ tối đa **300 mẫu** chỉ số chính (đặt lại khi đổi mô phỏng / preset / đặt lại), hiện thông báo rỗng khi chưa có mẫu; nút **Xuất CSV** (`#metric-history-csv-btn`) tải `metric-history-<id>.csv` (`step,metric,value`).
- **PNG (`#export-png-btn`)**: tải khung hình hiện tại `aether-<id>.png`.
- **CSV đo lường (`#export-csv-btn`)**: tải 90 mẫu gần nhất `aether-<id>-telemetry.csv` (`timestamp_ms,iso_timestamp,<plotKey>`).
- **Ghi lại (`#record-telemetry-btn`)**: lấy mẫu mỗi 200 ms; bấm lần nữa để dừng và tải `aether-recording-<id>-<ts>.csv` (`time_s,metric_key,value`).
- **Xuất trạng thái JSON (`#export-state-btn`)**: tải `aether-state-<id>-<ts>.json` (`sim`, `preset`, `colormap`, `seed`, `params`, `notebook`).
- **Nhập trạng thái JSON (`#import-state-btn`)**: kiểm tra mã mô phỏng/tùy chọn, kẹp tham số trong miền, báo số giá trị không hợp lệ bằng toast, gộp sổ thí nghiệm theo `id`.
- **Ngẫu nhiên hóa**: `#random-seed-btn` (seed 1–9999, đặt lại), `#random-params-btn` (thanh trượt trừ seed, đặt lại), `#next-preset-btn` (preset kế tiếp).
- **Sổ thí nghiệm (`#notebook-panel`, khóa `aether-notebook-v1`, tối đa 40 mục)**: lưu mô phỏng, preset, bảng màu, tham số, chỉ số và 12 mẫu đồ thị cuối; xuất/nhập `aether-notebook.json` (mảng hoặc `{ snapshots }` / `{ items }`, gộp theo `id`); khôi phục / xóa từng mục hoặc xóa toàn bộ.

## 4. Liên kết chia sẻ, tham số URL, ngôn ngữ & bảng

- **Nút chia sẻ (`#share-link-btn`, `#copy-url-btn`)**: đồng bộ URL và sao chép `<origin><pathname>?sim=<id>&preset=<preset>&lang=<vi|en>`.
- **Tham số truy vấn (`applyQueryState`)**: `?sim=<id>`, `?preset=<id>`, `?lang=en|vi` (ghi đè ngôn ngữ khi tải trang).
- **Tham số hash (`applyHashState`, sự kiện `hashchange`)**: `#sim=<id>&colormap=<tên>&preset=<id>&p.<khóa>=<giá trị>` (chấp nhận `cm=` và khóa trần; kẹp miền số, kiểm tra tùy chọn select). URL trực tiếp tự đồng bộ qua `history.replaceState`.
- **Thứ tự tải**: áp dụng query trước; hash được áp dụng khi `location.hash.length > 1` hoặc query không chọn được mô phỏng.
- **Ngôn ngữ (`#lang-toggle-btn`, phím `L`)**: nút hiển thị ngôn ngữ đích (`EN` khi ở `vi`, `VI` khi ở `en`); lưu `aether-lang`; `?lang=` ghi đè. Nút `#theme-toggle-btn` đổi giao diện tối/giấy.
- **Panel**: `#explanation-panel` (Hiện tượng & Giải thích) dưới `#sim-description`; dải trên khung vẽ hiện phương trình `#equation` và chỉ số trực tiếp `#metric-strip`.

## 5. Bảng nhanh — Nấm nhầy *Physarum polycephalum* (`slime_mold`)

Lĩnh vực **Biology**, lưới toroidal `160 × 120`, bảng màu mặc định `copper`. Đổi `behavior_mode`, `agents` hoặc `seed` sẽ đặt lại mô phỏng.

| Chế độ (`behavior_mode`) | Cơ chế chính | Điểm cần xem |
|---|---|---|
| `foraging` | Jones (2010) 3 cảm biến PTS + khuếch tán/phân rã vết + củng cố mạch | Mạng lưới nối 3 cụm thức ăn. |
| `maze` | Tero–Nakagaki (`dD/dt = \|Q\|^γ − μD`), Kirchhoff / Poiseuille | Đường sáng mọc từ nguồn trên-trái tới đích dưới-phải khi vòng bị cắt. |
| `streaming` | Lưới `16 × 12`, áp suất Kirchhoff, khóa pha Kuramoto | Mạng nhu động đảo chiều; `Sync Order → 1`. |
| `memory` | Quen hóa + rào cản đắng lặp lại có cửa sổ ngưng kích thích | Tác nhân vượt nhiều hơn khi `Habituation` tăng; `Anticipation` vọt lên ở cửa sổ ngưng. |

| Preset | Chế độ | Đặc điểm |
|---|---|---|
| `foraging_network` | `foraging` | 3 nguồn thức ăn, đàn tác nhân tỏa từ giữa |
| `chemotaxis` | `foraging` | Thêm dải chất xua thẳng đứng tại `x ≈ W/2` |
| `maze` | `maze` | Mê cung có vòng (braid), nguồn → đích |
| `shuttle` | `streaming` | Lưới mạch `16 × 12` nhu động và đảo chiều |
| `habituation` | `memory` | Rào cản lặp theo `stimulus_period` (mặc định 30) |

- **Chỉ số**: `Mode`, `Trail Mass`, `Food Reached`, `Active Veins`, `Path Length`, `Mean Flow`, `Flow Reversal`, `Sync Order`, `Habituation`, `Anticipation`, `Steps`.
- **Đường đồ thị chính**: `Trail Mass` (`foraging`), `Active Veins` (`maze`), `Mean Flow` (`streaming`), `Habituation` (`memory`).
- **Kéo chuột**: chuột trái thả thức ăn (bán kính 8 ô, biên độ 1.0, kẹp 2.0); chuột phải thả chất xua; bỏ qua ở `maze` và `streaming`.

## 6. Điểm cuối máy chủ & lệnh kiểm thử

- `GET /health`: `{"status":"ok","sims":<count>}` (`Cache-Control: no-store`).
- `GET /api/sims`: mảng JSON siêu dữ liệu mọi mô phỏng (`Cache-Control: no-cache`).
- `aether-server [port] [web_root]` phục vụ `web/` tĩnh (`GET`/`HEAD`; còn lại `405`), mặc định cổng `4173`, và ánh xạ `.audit/credit_latest.json` thành `/credit.json`.

```bash
cargo test --workspace
node tests/wasm_abi.mjs
node tests/i18n_check.mjs
node tests/static_ui_check.mjs
pwsh tools/check-all.ps1
```
