# Checklist 5 phút làm quen Aether (lần đầu mở)

Danh sách kiểm tra nhanh để khởi chạy và làm quen studio vật lý tính toán Aether (engine Rust biên dịch sang WebAssembly, 89 mô phỏng, 22 lĩnh vực, giao diện tiếng Việt mặc định). Tick từng bước theo thứ tự:

- [ ] **1. Khởi chạy máy chủ cục bộ**
  - Nếu chưa có bản release, build trước: `cargo build --release -p aether-server`.
  - Windows PowerShell: `.\target\release\aether-server.exe 4173 web`.
  - Linux/macOS: `./target/release/aether-server 4173 web`.
  - Có thể dùng bất kỳ HTTP server tĩnh nào phục vụ thư mục `web/`, miễn trả đúng MIME `application/wasm` cho tệp `.wasm`.

- [ ] **2. Mở studio trên trình duyệt**
  - Truy cập `http://127.0.0.1:4173/`.
  - Không mở trực tiếp `web/index.html` qua `file://` (ES module, `fetch` và `WebAssembly.instantiate` cần giao thức HTTP).
  - Chờ lớp phủ **Đang khởi tạo engine…** biến mất và khung vẽ hiện mô phỏng đầu tiên.

- [ ] **3. Chọn mô phỏng đầu tiên**
  - Ở cột trái **Lĩnh vực**, nhấn `/` hoặc gõ `double_pendulum` vào ô tìm kiếm rồi chọn **Con Lắc Kép Hỗn Loạn** (Cơ học).
  - Cách khác: chọn từ hộp kéo xuống trên thanh trên cùng hoặc qua bảng lệnh `Ctrl+K`.
  - Thử `Space` (chạy/tạm dừng), `R` (đặt lại), `.` (tiến một khung), `F` (toàn màn hình); bấm hoặc kéo chuột lên khung vẽ để tương tác.

- [ ] **4. Chuyển đổi ngôn ngữ Việt / Anh**
  - Nhấn phím `L` hoặc nút `EN` / `VI` trên thanh trên cùng (nút luôn hiển thị mã ngôn ngữ đích).
  - Kiểm tra tên mô phỏng, tham số, chỉ số và phần giải thích đều cập nhật theo ngôn ngữ; lựa chọn được lưu trong `localStorage` (`aether-lang`) và có thể ghi đè bằng `?lang=vi` hoặc `?lang=en`.

- [ ] **5. Đọc phần giải thích hiện tượng**
  - Xem dải dưới khung vẽ: **phương trình chủ đạo** và các **chỉ số trực tiếp**.
  - Đọc mục **Hiện tượng & Giải thích** ở cột phải để nắm cơ chế vật lý và gợi ý thao tác; nội dung tự cập nhật khi đổi mô phỏng hoặc ngôn ngữ.
  - Bấm `?` để mở hộp thoại trợ giúp và danh sách phím tắt.

- [ ] **6. Đổi cấu hình mẫu và tham số**
  - Ở mục **Cấu hình mẫu** (cột phải), thử các điểm bắt đầu **Hỗn loạn**, **Dao động nhỏ**, **Lật vòng**, **Năng lượng cao**, **Gần đường phân ly**; chuyển nhanh bằng `[` / `]`.
  - Kéo thanh trượt **Tham số** (khối lượng, chiều dài thanh, trọng lực, độ tắt dần, góc thanh, độ dài vệt quỹ đạo, tốc độ thời gian, hạt giống) — thay đổi có hiệu lực ngay lập tức.
  - Thử đổi **Bảng màu** (12 bảng màu khoa học): dùng hộp chọn hoặc nhấn `C`.

- [ ] **7. Theo dõi đồ thị đo lường**
  - Xem mục **Đo lường** ở cột phải: đồ thị đường thời gian thực và bảng giá trị chi tiết của mô phỏng.
  - Xem mục **Lịch sử chỉ số**: biểu đồ lịch sử chỉ số chính (tối đa 300 mẫu gần nhất); bấm **Xuất CSV** để tải `metric-history-<id>.csv` gồm các cột `step,metric,value`.

- [ ] **8. Xuất dữ liệu và khám phá tiếp**
  - Nhấn `P` hoặc nút **Xuất PNG** trên thanh trên cùng để tải khung hình hiện tại (`aether-<id>.png`).
  - Mở mục **Xuất & Dữ liệu** (cột phải) để tải CSV lịch sử đo lường (`aether-<id>-telemetry.csv`), ghi lại CSV theo thời gian, xuất/nhập trạng thái JSON hoặc lưu ảnh chụp vào **Sổ thí nghiệm**.
  - Bấm **Chia sẻ liên kết** để sao chép URL chia sẻ (kèm `sim`, `preset`, `lang` và trạng thái hash); xem thêm [bat-dau-nhanh-vi.md](bat-dau-nhanh-vi.md) và [guided-tour.md](guided-tour.md).
