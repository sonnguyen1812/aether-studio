# Mẹo xuất hình, CSV và trích dẫn kết quả

Ghi chú thực hành cho Aether: chụp PNG sạch, xuất CSV đúng mục đích, chia sẻ liên kết và trích dẫn kết quả trong báo cáo.

## 1. Chụp PNG sạch từ canvas mô phỏng

- **Export PNG** (panel Export, nút trên thanh công cụ, phím `P` hoặc `Ctrl+K` → Export PNG) tải `aether-<sim>.png` chỉ gồm khung hình canvas — không có thanh công cụ, biểu đồ hay bảng chỉ số.
- Muốn ảnh nét hơn: bật toàn màn hình (`F`) hoặc kéo rộng vùng mô phỏng trước khi xuất; canvas xuất theo kích thước hiển thị hiện tại (tối đa 2× mật độ điểm ảnh của màn hình).
- Dừng mô phỏng (`Space`) hoặc bước từng khung (`.`) để chọn đúng khoảnh khắc, rồi bấm `P`. Hàm xuất tự vẽ lại khung hình hiện tại nên ảnh không bị lệch do đang chạy.
- Đổi bảng màu trước khi xuất: phím `C` xoay vòng 12 bảng màu hoặc chọn trong menu Palette. Giao diện sáng/tối (`T`) giúp biểu đồ và trang dễ in hơn, nhưng không nằm trong ảnh PNG canvas.
- Muốn trạng thái ban đầu ổn định: bấm Reset (`R`) rồi để mô phỏng chạy vài giây trước khi chụp, thay vì chụp ngay giữa chu kỳ.
- Sau khi xuất, Aether hiện toast kèm tên tệp; nếu chưa chọn mô phỏng sẽ báo lỗi thay vì tải ảnh rỗng.

## 2. Chọn đúng loại CSV

- **Telemetry CSV** (Export → **Export CSV**, `aether-<sim>-telemetry.csv`): `timestamp_ms,iso_timestamp,<plotKey>`, tối đa 90 điểm gần nhất (cập nhật khoảng 160 ms/lần). Dùng khi cần chuỗi ngắn kèm mốc giờ UTC.
- **Metric history CSV** (panel Metric history → **Export CSV**, `metric-history-<sim>.csv`): `step,metric,value`, tối đa 300 mẫu. `step` và biểu đồ được đặt lại khi bấm `R`, đổi preset hoặc đổi mô phỏng — nên ghi liền mạch sau khi đã cố định cấu hình.
- **Recording CSV** (Export → **Record**, bấm lần nữa để dừng, `aether-recording-<sim>-<timestamp>.csv`): `time_s,metric_key,value`, lấy mẫu mỗi 200 ms cho mọi chỉ số. `time_s` là đồng hồ thực của trình duyệt, không phải thời gian mô phỏng; khi FPS thấp, khoảng cách mẫu có thể lớn hơn 0,2 s.
- Recording lấy một mẫu ngay khi bắt đầu và một mẫu lúc dừng; tên tệp dùng id mô phỏng tại lúc bấm Record, nên cố định preset/seed trước khi ghi.
- **Copy metrics** (dưới tiêu đề Telemetry) chép bảng chỉ số hiện tại dạng `key,value` mỗi dòng, không có header, để dán nhanh vào báo cáo.
- Nếu chưa có mẫu nào trong Metric history, nút Export CSV sẽ báo lỗi bằng toast thay vì tải tệp trống.

## 3. Chia sẻ liên kết và tái lập

- **Share link** / **Copy URL** chép `?sim=<id>&preset=<preset>&lang=<vi|en>` — chỉ gồm mô phỏng, preset và ngôn ngữ.
- Thanh địa chỉ tự cập nhật hash `#sim=...&colormap=...&preset=...&p.<key>=...` (trễ 120 ms). Sau khi bấm Share/Copy URL, sao chép trực tiếp URL trên thanh địa chỉ nếu muốn gửi kèm bảng màu và tham số đã chỉnh.
- Muốn chắc chắn người nhận mở đúng cấu hình: dùng **Export State** (`Ctrl+K` → Export State) gửi kèm `aether-state-<sim>-<timestamp>.json`, hoặc ghi rõ seed và tham số vào báo cáo.
- Chỉnh bất kỳ tham số nào sẽ bỏ chọn preset hiện tại; khi chia sẻ nên nói rõ đang dùng preset hay tham số tùy chỉnh.
- Khi mở link, preset/bảng màu/tùy chọn không hợp lệ bị bỏ qua hoặc về mặc định, giá trị range được kẹp vào giới hạn; `?lang=vi` hoặc `?lang=en` ép ngôn ngữ giao diện.

## 4. Trích dẫn kết quả trong báo cáo

- Luôn ghi kèm: tên mô phỏng, preset (hoặc giá trị tham số), seed, bảng màu, ngôn ngữ và liên kết/URL hoặc tệp State JSON để người đọc tái lập được.
- PNG không chứa số liệu: chèn ảnh PNG cùng bảng chỉ số (từ **Copy metrics**) hoặc trích vài dòng CSV làm bằng chứng định lượng.
- Với Telemetry CSV, kiểm tra tên cột thứ ba — đó là `plotKey` của mô phỏng (hoặc `value` nếu không có chuỗi chính); mốc `iso_timestamp` theo UTC (kết thúc bằng `Z`).
- Với Recording CSV ở dạng dài: dùng PivotTable hoặc `pivot_table` theo `time_s` × `metric_key`; ép kiểu số trước khi vẽ vì vài chỉ số là chuỗi (ví dụ `Mode` của `slime_mold`).
- Trích số liệu gốc từ CSV thay vì gõ tay từ màn hình để tránh sai số làm tròn; lưu ảnh PNG, CSV và State JSON trong cùng thư mục kết quả.
