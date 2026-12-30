# Mẹo trình bày dữ liệu Aether trong báo cáo và slide

Tài liệu gợi ý cách chọn chỉ số, vẽ biểu đồ, so sánh preset và trích dẫn kết quả mô phỏng Aether một cách trung thực, tránh gây hiểu nhầm. Mọi mô phỏng chạy cục bộ (WASM), không gửi dữ liệu lên máy chủ.

## 1. Chọn chỉ số thông tin thay vì chỉ nhìn ảnh đẹp

- Xác định trước hiện tượng cần kể (năng lượng, sai số, tần số, mật độ, biên độ...) và chọn 1–3 chỉ số chính trong bảng Telemetry hoặc Metric history.
- Chỉ kết luận trạng thái dừng sau khi chỉ số đã ổn định: Karman vortex, nạp CW của Maxwell, tỉa lối mê cung `slime_mold` và cân bằng Ising (ramp 240 khung) đều cần thời gian quá độ.
- Đối chiếu số liệu ở dải chỉ số (metrics strip) thay vì suy đoán từ độ sáng ảnh; với `double_pendulum`, khung chèn bên phải là tâm ngắm tức thời giữa θ1 và ω1, không phải đồ thị pha đầy đủ.

## 2. Vẽ biểu đồ từ Metric history và các tệp CSV

- `metric-history-<sim>.csv` (`step,metric,value`, tối đa 300 mẫu) phù hợp nhất để vẽ đường chuỗi chính theo `step`; nhớ biểu đồ và `step` tự đặt lại khi bấm Reset (`R`), đổi preset hoặc đổi mô phỏng.
- `aether-<sim>-telemetry.csv` có header `timestamp_ms,iso_timestamp,<plotKey>` (tối đa 90 điểm, ~160 ms/điểm), dùng cho vài chục điểm gần nhất kèm mốc UTC (`iso_timestamp`).
- `aether-recording-<sim>-<timestamp>.csv` dạng dài `time_s,metric_key,value` (lấy mẫu 200 ms) phù hợp để so sánh nhiều chỉ số song song; dùng PivotTable hoặc `pivot_table` trong pandas để chuyển sang dạng rộng.
- Luôn ép kiểu số trước khi vẽ vì một số chỉ số là chuỗi (ví dụ `Mode` của `slime_mold`): dùng `pd.to_numeric(..., errors="coerce")` và kiểm tra tên cột thứ ba của Telemetry CSV.
- Ghi rõ trục hoành là `step`, thời gian mô phỏng hay `time_s` thực; khi FPS thấp, khoảng cách mẫu Recording có thể lớn hơn 0,2 s.

## 3. So sánh preset một cách công bằng

- Giữ nguyên `seed`, tham số ban đầu, kích thước cửa sổ (với `fluid`, lưới `nx, ny` phụ thuộc canvas và reset khi đổi kích thước) và thời gian chạy trước khi so sánh hai preset.
- Không so sánh biên độ pixel giữa hai khung hình khác thời điểm ở các mô phỏng tự chuẩn hóa theo khung (fluid `curl`/`pressure`/`speed`, `slime_mold`, `quantum_walk`, FPU với `max_disp`/`vmax`): pixel sáng chỉ có nghĩa "gần cực trị hiện tại".
- Đổi tham số thủ công sẽ bỏ chọn preset; muốn chụp lại nhiều cấu hình cho một loạt thử nghiệm, dùng Lab Notebook (tối đa 40 mục) kèm **Save snapshot** và **Export Notebook**.
- Chạy cùng độ dài cửa sổ ghi (bấm **Record** cùng lúc sau khi đã ổn định) để đường cong có cùng số mẫu và mốc so sánh.

## 4. Mô tả thiết lập tham số đầy đủ

- Trong bài báo cáo/slide, ghi rõ: `sim`, `preset` (nếu dùng), `seed`, các `params` đã chỉnh, chế độ `view`/`behavior_mode` và bảng màu.
- Xuất `aether-state-<sim>-<timestamp>.json` (**Export State**) để lưu đủ `sim, preset, colormap, seed, params, notebook`; Import State khôi phục cấu hình (tham số range bị kẹp trong `[min, max]`).
- Lưu ý **Share link** / **Copy URL** chỉ chứa `?sim=&preset=&lang=`; muốn chia sẻ kèm bảng màu và tham số, hãy sao chép URL đầy đủ trên thanh địa chỉ (`#sim=...&colormap=...&preset=...&p.<key>=...`).
- Nêu rõ **Restore** trong Lab Notebook chỉ nạp lại cấu hình và đặt lại mô phỏng, không phải trạng thái vật lý tại lúc chụp snapshot.

## 5. Tránh ảnh chụp (Export PNG) gây hiểu nhầm

- Chọn bảng màu đúng bản chất trường: `coolwarm` cho trường có dấu (cần cửa sổ đối xứng quanh 0 như `ez`/`hy` của Maxwell hoặc `curl`/`pressure` của fluid), bảng tuần tự cho đại lượng không âm (`energy`, `speed`, `dye`, xác suất); tránh `turbo` khi cần đọc định lượng vì độ sáng không đơn điệu.
- Nhớ rằng các mô phỏng DrawList (`lorenz`, `double_pendulum`, `ising_3d`, `quantum_walk`, `fpu_chain`, `orbital_resonance`, `nbody`) bỏ qua bộ chọn bảng màu.
- Kiểm tra bão hòa và cửa sổ cố định: `maxwell_2d` kẹp `ez` trong `[-2, 2]`, `hy` trong `[-1, 1]`, `energy` trong `[0, 4]`; `fluid` `density` trong `[0.5, 1.5]`; `lenia` cố định `[0, 1]`. Vùng phẳng một màu có thể là bão hòa, không phải hết gradient.
- Tránh suy diễn sai từ quy ước hình ảnh: vệt màu `lorenz`/`nbody` thể hiện độ mới chứ không phải tốc độ; chiều cao cột `quantum_walk` là √(p/pmax) (đường cong Gauss cam là mốc cổ điển); trong `ising_3d`, cam `+1` và xanh `-1` đối xứng qua lật spin toàn cục; viền tối 6 ô ngoài của Maxwell là lớp hấp thụ, không phải thiếu trường.
- Với `orbital_resonance`, tiểu hành tinh vượt `r > 12` sẽ hồi sinh và xóa vệt; tránh dùng ảnh có dấu vết này như bằng chứng ổn định quỹ đạo.
- Trước khi **Export PNG** (phím `P`), chọn Palette và giao diện sáng/tối (`T`) phù hợp in ấn; ảnh xuất chỉ gồm canvas, không có biểu đồ hay giao diện, nên hãy đặt chú thích và chú giải bảng màu/cửa sổ giá trị bên ngoài.

## 6. Trích dẫn mô hình và kiểm chứng

- Ghi kèm phiên bản mô hình (`sim`), preset, seed, tệp State JSON (hoặc URL đầy đủ) và khoảng `step`/`time_s` của dữ liệu được dẫn.
- Phân biệt rõ kết quả quá độ và trạng thái dừng; nếu đã lọc bỏ phần quá độ, nêu rõ thời điểm bắt đầu lấy mẫu.
- Nêu phương pháp trích xuất (Metric history CSV, Telemetry CSV hay Recording CSV) và cách xử lý giá trị phi số để người đọc tái lập được kết quả.
