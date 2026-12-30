# Mẫu báo cáo thí nghiệm Aether (Bản tiếng Việt)

> Mẫu báo cáo tái sử dụng cho các thí nghiệm mô phỏng trong Aether (chạy WASM cục bộ trên trình duyệt, không gửi dữ liệu lên máy chủ).
> Điền đầy đủ các mục dưới đây; giữ nguyên tên chỉ số, tên tệp xuất và tham số để kết quả có thể tái lập.

---

## Khung báo cáo chuẩn

### 1. Mục tiêu thí nghiệm
- Nêu câu hỏi vật lý cần kiểm chứng và đại lượng định lượng cần đo (ví dụ: phân biệt chuyển động tuần hoàn và hỗn loạn, xác định ngưỡng chuyển pha).
- Ghi rõ giả thuyết hoặc kết quả định tính kỳ vọng trước khi chạy.

### 2. Mô phỏng, preset và tham số
- **Mô phỏng (`sim`):** `<id>` (ví dụ: `double_pendulum`, `ising`, `lorenz`).
- **Preset gốc:** `<tên preset>`; bảng màu và giao diện sáng/tối (`T`).
- **Tham số cố định:** `Seed` (mặc định `1337`), `time_scale` (mặc định `1.0`), cùng các tham số vật lý chính và giá trị thử nghiệm.
- **Thiết lập ban đầu:** mô tả trạng thái/điều kiện biên; bấm Reset (`R`) sau khi đổi tham số làm đặt lại trạng thái hoặc bộ tích lũy thống kê.

### 3. Quy trình thao tác
1. Nạp mô phỏng và chọn preset; kiểm tra lại `Seed`, `time_scale` và danh sách tham số cần quét.
2. Chạy từng cấu hình theo thứ tự cố định; ghi rõ mốc `Steps` hoặc `Time` lấy mẫu.
3. Khi quét một tham số, giữ cố định các tham số còn lại và Reset trước mỗi lần chạy nếu cần so sánh sạch.
4. Xuất dữ liệu (CSV, PNG, State JSON) và dùng Lab Notebook (**Save snapshot**) để lưu mốc đối chiếu; lưu ý **Restore** chỉ khôi phục cấu hình và đặt lại mô phỏng, không khôi phục trạng thái vật lý tại thời điểm chụp.

### 4. Chỉ số và tệp dữ liệu ghi nhận
- **Chỉ số cần đo:** liệt kê các chỉ số chính trong bảng Telemetry (ví dụ: `Energy`, `Max Angle`, `Lyapunov Estimate`).
- **Ảnh PNG:** panel Export → **Export PNG** (hoặc phím `P`) → `aether-<sim>.png` (khung hình canvas hiện tại, không kèm giao diện; chọn bảng màu và phím `T` trước khi xuất).
- **Metric history CSV:** panel **Metric history** → **Export CSV** → `metric-history-<sim>.csv` (`step,metric,value`, tối đa 300 mẫu gần nhất; reset khi bấm `R`, đổi preset hoặc đổi mô phỏng).
- **Recording CSV:** Export → **Record** (bấm lần nữa để dừng) → `aether-recording-<sim>-<timestamp>.csv` (`time_s,metric_key,value`, lấy mẫu mỗi 200 ms theo đồng hồ thực trình duyệt; tên tệp theo `sim` lúc bắt đầu ghi).
- **Telemetry CSV:** Export → **Export CSV** → `aether-<sim>-telemetry.csv` (`timestamp_ms,iso_timestamp,<plotKey>`, tối đa 90 điểm gần nhất).
- **Copy metrics:** dưới tiêu đề Telemetry, sao chép nhanh các dòng `key,value` không header.
- **State JSON & tái lập:** Export → **Export State** (hoặc `Ctrl+K`) → `aether-state-<sim>-<timestamp>.json` (`sim`, `preset`, `colormap`, `seed`, `params`, `notebook`); dùng **Import State** để khôi phục. Lưu ý **Share link** / **Copy URL** chỉ chứa `sim`, `preset`, `lang`; muốn chia sẻ đủ tham số hãy sao chép URL đầy đủ trên thanh địa chỉ (`#sim=...&colormap=...&preset=...&p.<key>=...`).

### 5. Quan sát và kết quả
- **Định tính:** mô tả hình thái hiển thị (quỹ đạo, mặt phẳng pha, vân giao thoa, cấu trúc miền/xoắn ốc) kèm tên ảnh PNG tương ứng.
- **Định lượng:** bảng giá trị tại các mốc `Steps`/`Time` (giá trị trung bình, min/max, độ lệch nếu có); trích dẫn tên tệp CSV đã xuất.
- **Đối chiếu:** so sánh kết quả đo với dự đoán lý thuyết hoặc giữa các preset/tham số.

### 6. Sai số và lưu ý số học
- Ghi rõ bước tích phân `dt`, kích thước lưới/số hạt, nhiễu ban đầu (`Seed`) và thời gian chờ ổn định thống kê sau Reset.
- Nêu ảnh hưởng của lực cản/điều kiện biên (ví dụ `damping`, biên phản xạ/hấp thụ, tự reset khi `dt` quá lớn).
- Lưu ý giới hạn cửa sổ cuộn: Metric history giữ tối đa 300 mẫu, Telemetry tối đa 90 điểm, Recording lấy mẫu theo đồng hồ thực (có thể giãn hơn 0,2 s khi FPS thấp).
- Khi xử lý CSV bằng Python/pandas, dùng `pd.to_numeric(..., errors="coerce")` nếu trộn chỉ số số với chỉ số chuỗi (như `Mode` của `slime_mold`).

### 7. Giải thích vật lý
- Liên hệ kết quả quan sát với cơ chế vật lý (bảo toàn/tản mất năng lượng, độ nhạy điều kiện đầu, tương tác phi tuyến, điều kiện biên).
- Giải thích nguyên nhân sai khác giữa thực nghiệm số và lý thuyết xấp xỉ.

### 8. Kết luận
- Trả lời ngắn gọn mục tiêu ban đầu, nêu 2–3 phát hiện chính kèm số liệu tiêu biểu.
- Nêu hướng mở rộng (quét thêm tham số, đổi `dt`/lưới, so sánh chế độ hiển thị hoặc preset khác).

### 9. Tài liệu tham khảo
- Tài liệu mô phỏng: `docs/sims-vi/<sim>.md` (hoặc bản tiếng Anh `docs/sims/<sim>.md`).
- Sổ tay thí nghiệm: `docs/so-tay-thi-nghiem-vi.md`.
- Xuất dữ liệu và phân tích: `docs/xuat-du-lieu-va-bao-cao-vi.md`.
- Tệp đi kèm: danh sách PNG, CSV, State JSON/Notebook và URL trạng thái đầy đủ.

---

## Ví dụ điền nhanh: Hỗn loạn con lắc kép (`double_pendulum`)

- **Mục tiêu:** Đo dấu hiệu hỗn loạn (`Lyapunov Estimate > 0`) và độ nhạy điều kiện đầu khi rời miền góc nhỏ.
- **Cấu hình:** `sim = double_pendulum`, preset `chaotic` (`θ1 = 2.094 rad`, `θ2 = 0°`, `damping = 0`), `Seed = 1337`, `time_scale = 1.0`; đối chứng với `periodic_small` và `chaotic` ở `damping = 0.2`.
- **Quy trình & ghi nhận:** Chạy `chaotic` ~5–10 s; bấm **Record** để ghi `aether-recording-double_pendulum-<timestamp>.csv`, xuất **Metric history CSV** (`metric-history-double_pendulum.csv`), xuất ảnh `aether-double_pendulum.png` bằng phím `P` (giao diện tối) và lưu cấu hình `aether-state-double_pendulum-<timestamp>.json`.
- **Quan sát mẫu:** `periodic_small` giữ `Energy ≈ 1.000` và `Lyapunov Estimate` nhỏ; `chaotic` cho vệt pha dày, `Max Angle` có thể vượt `π` và `Lyapunov Estimate > 0`; khi `damping = 0.2`, `Energy` giảm dần về `0`.
- **Sai số & lưu ý:** Với `damping = 0`, `Energy` lệch nhỏ do sai số tích phân; `time_s` trong Recording CSV là đồng hồ thực trình duyệt nên không dùng làm thời gian mô phỏng; khi chia sẻ kết quả, dùng URL trên thanh địa chỉ thay vì **Share link** để giữ đủ tham số.
- **Giải thích vật lý & kết luận:** Con lắc kép là hệ phi tuyến mạnh; gần separatrix, hai quỹ đạo lệch nhau chỉ `1°` phân kỳ theo hàm mũ nên `Lyapunov Estimate > 0` dù cơ năng vẫn bảo toàn khi `damping = 0`. Bật lực cản làm cơ năng tản dần về `0`.
- **Tài liệu:** `docs/sims-vi/double_pendulum.md`, `docs/so-tay-thi-nghiem-vi.md` (Mục 1), `docs/xuat-du-lieu-va-bao-cao-vi.md`.
