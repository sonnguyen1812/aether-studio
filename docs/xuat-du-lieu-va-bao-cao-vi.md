# Xuất dữ liệu và báo cáo trong Aether

Tài liệu dành cho sinh viên và nhà nghiên cứu sử dụng Aether để ghi lại, xuất và phân tích dữ liệu mô phỏng. Mọi thao tác chạy cục bộ trong trình duyệt (WASM), không gửi dữ liệu lên máy chủ.

## Tổng quan các định dạng xuất

| Định dạng | Nút / vị trí | Tên tệp | Nội dung | Phạm vi |
| --- | --- | --- | --- | --- |
| Ảnh PNG | Export → **Export PNG** (hoặc phím `P`) | `aether-<sim>.png` | Khung hình canvas hiện tại | 1 khung hình |
| Metric history CSV | Metric history → **Export CSV** (Xuất CSV) | `metric-history-<sim>.csv` | `step,metric,value` | Tối đa 300 mẫu gần nhất |
| Telemetry CSV | Export → **Export CSV** | `aether-<sim>-telemetry.csv` | `timestamp_ms,iso_timestamp,<plotKey>` | Tối đa 90 điểm gần nhất |
| Recording CSV | Export → **Record** (bấm lần nữa để dừng) | `aether-recording-<sim>-<timestamp>.csv` | `time_s,metric_key,value` | Lấy mẫu mỗi 200 ms |
| State JSON | Export → **Export State** | `aether-state-<sim>-<timestamp>.json` | `sim, preset, colormap, seed, params, notebook` | 1 trạng thái |
| Notebook JSON | Lab Notebook → **Export Notebook** | `aether-notebook.json` | Mảng snapshot | Tối đa 40 mục |
| Clipboard | **Copy metrics** (panel Telemetry) | — | `key,value` mỗi dòng, không header | Bảng chỉ số hiện tại |

## 1. Metric history CSV (chuỗi chỉ số chính)

- Panel **Metric history** hiển thị biểu đồ chỉ số chính (primary metric) theo thời gian; bấm **Export CSV** để tải `metric-history-<sim>.csv`.
- Cột: `step` (số thứ tự mẫu, tăng dần từ 1), `metric` (tên chỉ số), `value` (giá trị số thực thô).
- Cửa sổ cuộn tối đa 300 mẫu; `step` và biểu đồ được đặt lại khi bấm Reset (`R`), đổi preset hoặc đổi mô phỏng. Nếu chưa có mẫu, nút báo lỗi bằng toast.
- Phù hợp nhất để phân tích một chuỗi thời gian dài của chỉ số chính.

## 2. Telemetry CSV (Export → Export CSV)

- Tải `aether-<sim>-telemetry.csv` với header `timestamp_ms,iso_timestamp,<plotKey>` (cột thứ ba là tên `plotKey`, hoặc `value` nếu mô phỏng không có chuỗi chính).
- Mỗi hàng là một điểm trong lịch sử biểu đồ Telemetry (tối đa 90 điểm gần nhất, cập nhật khoảng 160 ms/lần).
- `timestamp_ms` là thời gian epoch (ms); `iso_timestamp` là chuỗi ISO 8601 theo giờ UTC (kết thúc bằng `Z`).
- Dùng khi cần vài chục điểm gần nhất kèm mốc thời gian thực.

## 3. Recording CSV (Export → Record)

- Bấm **Record** để bắt đầu ghi; nút đổi thành trạng thái dừng. Bấm lần nữa để dừng và tải `aether-recording-<sim>-<timestamp>.csv`.
- Định dạng dài (long format): `time_s,metric_key,value` — mỗi mốc thời gian có một hàng cho `plotKey` (nếu có) và mọi chỉ số trong bảng metrics hiện tại.
- Lấy mẫu ngay khi bắt đầu, sau đó mỗi 200 ms, và thêm một mẫu lúc dừng. `time_s` là số giây kể từ lúc bắt đầu (3 chữ số thập phân).
- `time_s` tính theo đồng hồ thực của trình duyệt, không phải thời gian mô phỏng; khi FPS thấp, khoảng cách mẫu có thể lớn hơn 0,2 s.
- Tên tệp dùng id mô phỏng tại lúc bấm Record; nên cố định preset/seed trước khi ghi.

## 4. Copy metrics và ảnh chụp PNG

- **Copy metrics** (dưới tiêu đề Telemetry) sao chép bảng chỉ số hiện tại vào clipboard dạng các dòng `key,value` không có header, tự thêm dấu ngoặc kép theo chuẩn RFC-4180 khi cần.
- **Export PNG** (panel Export, nút trên thanh công cụ, hoặc phím `P`) tải `aether-<sim>.png` — ảnh canvas mô phỏng hiện tại, không kèm biểu đồ hay giao diện. Chọn bảng màu (Palette) và giao diện sáng/tối (phím `T`) trước khi xuất để phù hợp báo cáo hoặc in ấn.

## 5. Xuất và nhập State JSON

- **Export State** tải `aether-state-<sim>-<timestamp>.json` (JSON thụt lề 2 khoảng trắng) gồm `sim`, `preset`, `colormap`, `seed`, `params`, `notebook`.
- **Import State** chọn tệp `.json`: khôi phục mô phỏng, preset, bảng màu và tham số. Khi nhập, `sim` phải tồn tại; tham số dạng range được kẹp vào `[min, max]`; giá trị select không hợp lệ bị bỏ qua và báo bằng toast; mảng `notebook` (nếu có) được gộp vào Lab Notebook (tối đa 40 mục).
- Có thể gọi nhanh **Export State** từ Command palette (`Ctrl+K`).

## 6. Liên kết chia sẻ và URL trạng thái

- Nút **Share link** trên thanh trên ("Chia sẻ liên kết") và nút **Copy URL** trong panel Export sao chép URL dạng `?sim=<id>&preset=<preset>&lang=<vi|en>` vào clipboard (có toast xác nhận).
- Trong khi thao tác, thanh địa chỉ tự cập nhật phần hash `#sim=...&colormap=...&preset=...&p.<key>=...` (trễ 120 ms). Lưu ý: Share link/Copy URL chỉ chứa `sim`, `preset`, `lang`; muốn chia sẻ đầy đủ bảng màu và tham số đã chỉnh, hãy sao chép trực tiếp URL trên thanh địa chỉ.
- Khi mở link, query `?sim=&preset=&lang=` được áp dụng trước rồi hash ghi đè. Preset/bảng màu/option không hợp lệ bị bỏ qua hoặc trở về mặc định; range được kẹp vào giới hạn; chỉnh tham số khi có preset sẽ bỏ chọn preset.
- `?lang=vi` hoặc `?lang=en` ép ngôn ngữ giao diện.

## 7. Sổ tay thí nghiệm (Lab Notebook)

- Panel **Lab Notebook** gồm **Save snapshot**, **Export Notebook**, **Import Notebook**, **Clear**; mỗi mục đã lưu có nút **Restore** và **Delete**.
- Dữ liệu lưu trong `localStorage` (khóa `aether-notebook-v1`), tối đa 40 mục, mục mới nhất ở trên cùng.
- Mỗi snapshot ghi lại: `id`, `timestamp`, `sim`, `simName`, `preset`, `colormap`, `params`, `plot` (khóa, tổng số mẫu, giá trị mới nhất, min/max và tối đa 12 giá trị cuối; `null` nếu chưa có chuỗi) và `metrics` (cặp `[key, value]` hiện tại).
- **Export Notebook** tải `aether-notebook.json` (mảng JSON). **Import Notebook** chấp nhận mảng, `{ "snapshots": [...] }` hoặc `{ "items": [...] }`, gộp theo `id`, sắp xếp mới nhất trước và giữ tối đa 40 mục.
- **Restore** nạp lại mô phỏng, preset, bảng màu, tham số rồi đặt lại mô phỏng — đây là khôi phục cấu hình, không phải trạng thái vật lý tại thời điểm chụp.
- State JSON xuất kèm mảng `notebook`; Import State sẽ gộp sổ tay trong tệp vào sổ tay hiện tại.

## 8. Phân tích CSV bằng bảng tính và Python

### Bảng tính (Excel, Google Sheets, LibreOffice)

- Mở tệp CSV với phân cách dấu phẩy và mã hóa UTF-8.
- `metric-history-<sim>.csv`: vẽ biểu đồ đường `value` theo `step`.
- `aether-recording-...csv` ở dạng dài: tạo PivotTable với Hàng = `time_s`, Cột = `metric_key`, Giá trị = `value` để chuyển sang dạng rộng rồi vẽ biểu đồ. Lưu ý `value` có thể là chuỗi (ví dụ chỉ số `Mode` của `slime_mold`), cần lọc hoặc chuyển sang số trước khi vẽ.

### Python (pandas + matplotlib)

```python
import pandas as pd
import matplotlib.pyplot as plt

# 1) Metric history: chuỗi chỉ số chính
df = pd.read_csv("metric-history-pendulum.csv")
df.plot(x="step", y="value", title=str(df["metric"].iloc[0]))

# 2) Recording dạng dài -> bảng rộng theo từng chỉ số
rec = pd.read_csv("aether-recording-pendulum-2026-12-31T01-00-00-000Z.csv")
rec["value"] = pd.to_numeric(rec["value"], errors="coerce")
wide = rec.pivot_table(index="time_s", columns="metric_key", values="value", aggfunc="last")
wide.plot(subplots=True, figsize=(9, 6))

# 3) Telemetry
tel = pd.read_csv("aether-pendulum-telemetry.csv", parse_dates=["iso_timestamp"])
tel.plot(x="iso_timestamp", y=tel.columns[2])

plt.tight_layout()
plt.show()
```

- Luôn ghi kèm seed và tham số (qua Export State hoặc URL) để kết quả có thể tái lập.
- Dùng `pd.to_numeric(..., errors="coerce")` khi trộn chỉ số số và chuỗi; kiểm tra tên cột thứ ba của Telemetry CSV trước khi vẽ.
