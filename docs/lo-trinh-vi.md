# Lộ trình phát triển Aether (Bản đề xuất)

> **Lưu ý:** Đây là tài liệu **đề xuất lộ trình** (roadmap), không phải cam kết hay đặc tả đã triển khai. Mọi mục dưới đây dựa trên hiện trạng mã nguồn tại thời điểm soạn: `aether-core` (80 mô phỏng, Rust thuần không phụ thuộc ngoài), `aether-wasm` (ABI C trên `wasm32-unknown-unknown`), `aether-cli`, `aether-server` và giao diện web ES module dùng Canvas2D.

## 1. Mục tiêu tổng quát

- Mở rộng chiều sâu vật lý và không gian mô phỏng mà vẫn giữ triết lý **zero-dependency, biên dịch được cả native lẫn WASM**.
- Tăng chất lượng mô phỏng sinh học/emergent (đặc biệt `slime_mold`), khả năng tiếp cận, hiệu năng và công cụ nghiên cứu (xuất video, API, kiểm thử).
- Ưu tiên các nâng cấp có thể triển khai độc lập, không phá vỡ hợp đồng `Simulation` trait hiện có.

## 2. Giai đoạn ngắn hạn — Bản địa hóa, trợ năng và chất lượng nền

### 2.1. Mở rộng bản địa hóa (đề xuất)
- Tách lớp chuỗi hiện có (`web/i18n.js`, `i18n_ui.js`, `i18n_sims_1..6.js`) thành bộ từ điển theo ngôn ngữ (`vi`, `en`, dự kiến thêm `ja`, `fr` hoặc `zh`), tự động kiểm tra khóa thiếu bằng script Node.
- Thêm **giải thích chỉ số (metric tooltips)**: mỗi khóa trong `metrics()` / `primary_metric()` có mô tả ngắn, đơn vị, công thức và ý nghĩa vật lý (bảng ánh xạ đa ngôn ngữ), hiển thị khi di chuột hoặc qua nút trợ giúp.
- Bổ sung thuật ngữ nhất quán cho bảng điều khiển, preset và phần "Hiện tượng & Giải thích".

### 2.2. Hiệu năng và trợ năng (đề xuất)
- **Hiệu năng:** bổ sung bộ nhớ đệm tái sử dụng bộ đệm RGBA/DrawList để giảm cấp phát trong vòng `requestAnimationFrame`; tuỳ chọn chạy `step` trong Web Worker hoặc bật `-C target-feature=+simd128` cho các vòng lặp lưới; giới hạn tần suất cập nhật DOM của metrics/telemetry.
- **Trợ năng:** điều hướng bàn phím đầy đủ cho danh sách mô phỏng và thanh điều khiển, thuộc tính ARIA cho slider/nút, tôn trọng `prefers-reduced-motion`, chế độ tương phản cao, kiểm tra bảng màu an toàn mù màu và tuỳ chọn cỡ chữ lớn hơn.

### 2.3. Xuất video và kiểm thử (đề xuất)
- **Xuất video:** ghi khung hình canvas qua `MediaRecorder` (WebM) hoặc `WebCodecs` khi trình duyệt hỗ trợ; thêm lệnh CLI xuất chuỗi frame/MP4 hoặc gói frame tuần tự để mã hoá ngoài; cho phép chọn FPS, thời lượng và vùng crop.
- **Kiểm thử:** mở rộng `cargo test` với kiểm tra bảo toàn năng lượng/khối lượng/xung lượng theo ngưỡng, kiểm thử hồi quy xác định (cùng seed → cùng metrics), kiểm thử ABI WASM bổ sung cho các hàm mới, và kiểm thử E2E giao diện trên nhiều kích thước màn hình.

## 3. Giai đoạn trung hạn — Nâng cấp mô phỏng nấm nhầy (`slime_mold`)

Theo ghi chú toán học hiện có (`docs/slime-mold-math-notes.md`), `slime_mold` đã có 4 chế độ (`foraging`, `maze`, `streaming`, `memory`) trên lưới `160×120`. Các đề xuất tiếp theo:

### 3.1. Tiêu thụ dinh dưỡng và cân bằng năng lượng (đề xuất)
- Cho trường `food` suy giảm khi tác nhân đi qua hoặc khi mạng mạch tiêu thụ; thêm ngưỡng bão hoà và tốc độ tái sinh (nếu cần).
- Thêm chi phí bảo trì chuyển hoá cho mỗi cạnh/mạch (`D_e` hoặc bán kính `r_e`) để tạo vòng phản hồi năng lượng giữa kiếm ăn và mạng mạch; hiển thị chỉ số năng lượng dự trữ.

### 3.2. Bước thời gian thích nghi `dt` (đề xuất)
- Thay cập nhật Euler tường minh cố định cho `D_e` và pha `φ_i` bằng bước thời gian thích nghi hoặc bán ẩn/chia bước, tránh phụ thuộc vào các chặn cứng `gain ≤ 50` khi `time_scale` lớn.
- Theo dõi **phần dư hội tụ SOR** của bộ giải áp suất Kirchhoff để tự động điều chỉnh số vòng lặp hoặc báo cảnh báo chưa hội tụ.
- Dọn mã chết (`repel_eff` chưa dùng) và cân nhắc cập nhật tập tính theo cảm nhận thay vì vùng vị trí cố định.

### 3.3. Mạng mạch 3D (đề xuất)
- Mở rộng mô hình Tero–Nakagaki sang mạng lưới 3D (ví dụ `24×16×12` hoặc `16×16×16`) với bộ giải Laplacian thưa, hoặc dựng mạng mạch từ mô phỏng tác nhân 3D chiếu phối cảnh.
- Thêm chế độ xem lát cắt và xoay camera; đo thời gian hội tụ và kiểm tra tính bất biến theo tỷ lệ trước khi đưa vào WASM.

### 3.4. Trình vẽ mê cung tương tác (đề xuất)
- Bổ sung công cụ vẽ mê cung/tường chắn trực tiếp trên canvas trong chế độ `maze` (tô tường, xoá tường, đặt nguồn/đích, nhập/xuất lưới JSON).
- Hỗ trợ áp dụng lưới mê cung tuỳ biến vào bộ giải dòng chảy thích ứng và lưu vào Lab Notebook; thêm preset mê cung khó và so sánh đường đi tìm được với đường ngắn nhất.

## 4. Giai đoạn dài hạn — Vật lý mới, WebGPU và API server

### 4.1. Thêm mô phỏng mới (đề xuất)
- **Fluid 3D:** Lattice Boltzmann D3Q19 hoặc Euler 3D lưới nhỏ trên GPU/WASM (ví dụ `24³`–`32³`), hiển thị lát cắt hoặc raymarch mật độ/vận tốc; cần tối ưu bộ nhớ và thời gian `step`.
- **MHD 2D nâng cấp:** hiện `mhd` là MHD điện trở không nén được `64×64`; đề xuất bổ sung biến thể MHD nén được (hoặc lưới mở rộng `128×128`, nguồn nhiệt, điều kiện biên mở) và thêm chế độ kiểm tra từ thông/năng lượng từ.
- **Thuỷ động tương đối:** mô phỏng tương đối tính 1D/2D (Relativistic Euler / SRHD) với bộ giải HLL/HLLC, kiểm chứng bằng bài toán shock tube tương đối tính (Sod tương đối) và hiển thị hệ số Lorentz, mật độ năng lượng.

### 4.2. WebGPU (đề xuất)
- Thêm đường dựng hình WebGPU thay thế Canvas2D cho các mô phỏng trường và particle quy mô lớn, với fallback tự động về Canvas2D/WASM khi trình duyệt không hỗ trợ.
- Giai đoạn đầu: đưa bước tính toán lưới (LBM, reaction-diffusion, quantum) và hiển thị texture lên WGSL shader; giữ nguyên giao diện `Simulation` và ABI WASM làm chuẩn đối chiếu kết quả.

### 4.3. Mở rộng API server (đề xuất)
- Bổ sung REST/JSON có kiểm soát cho `aether-server` (hoặc server mới tuỳ chọn): liệt kê mô phỏng, tạo phiên mô phỏng theo tham số/seed, chạy headless N bước, đọc metrics và xuất ảnh/CSV.
- Thêm chế độ truyền dữ liệu realtime (SSE/WebSocket) cho telemetry và điều khiển từ xa; giới hạn tài nguyên, xác thực cục bộ và tài liệu OpenAPI.

## 5. Thứ tự ưu tiên đề xuất

| Ưu tiên | Hạng mục | Lý do |
| --- | --- | --- |
| 1 | Giải thích chỉ số + kiểm thử hồi quy | Giá trị người dùng cao, rủi ro thấp |
| 2 | Xuất video + trợ năng + hiệu năng bộ nhớ | Cải thiện trực tiếp trải nghiệm studio |
| 3 | Nâng cấp `slime_mold` (dinh dưỡng, dt thích nghi, vẽ mê cung) | Tận dụng nền toán học đã có |
| 4 | API server + MHD 2D nâng cấp + SRHD | Mở rộng nghiên cứu và tự động hoá |
| 5 | Mạng mạch 3D, Fluid 3D, WebGPU | Chi phí kỹ thuật cao, cần đo hiệu năng trước |

## 6. Ghi chú phạm vi

Đây là danh sách **đề xuất** để thảo luận và ưu tiên hoá; chưa có mục nào trong tài liệu này được xác nhận là đã lên kế hoạch triển khai hay đã hoàn thành. Mỗi hạng mục khi bắt đầu nên có tài liệu thiết kế ngắn, tiêu chí nghiệm thu (kiểm tra bảo toàn, xác định theo seed, hiệu năng trên WASM) và cập nhật tài liệu tiếng Việt tương ứng.
