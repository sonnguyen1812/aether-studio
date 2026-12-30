# Thao tác giao diện Aether (Tiếng Việt)

> Hướng dẫn theo từng màn hình cho studio **Aether — Vật lý tính toán**: mô tả đúng các nút, bảng và tương tác đang có trên giao diện web.

---

## 1. Thanh trên cùng (Topbar)

- **Logo Aether — Vật lý tính toán** ở góc trái.
- **Hộp chọn mô phỏng (`#sim-select`)**: chọn nhanh mô phỏng trong danh sách; ngay bên dưới là **nhãn lĩnh vực** và **nút ngôi sao yêu thích** (`#fav-toggle-btn`, phím `S`).
- **Nút Mô phỏng / Điều khiển**: bật/tắt cột trái và cột phải (dùng trên màn hình nhỏ; thu gọn bằng lớp `rail-collapsed`).
- **Chỉ báo FPS** và **Credit**: FPS cập nhật khoảng 0,5 giây/lần; ô Credit chỉ hiện số liệu khi máy chủ có `/credit.json`.
- **Nút đổi ngôn ngữ VI/EN**: hiển thị ngôn ngữ đích (`EN` khi đang ở tiếng Việt); phím tắt `L`; lưu ở `localStorage` khóa `aether-lang`.
- **Nút Lệnh** (bảng lệnh nhanh, `Ctrl+K` / `Cmd+K`).
- **Nút Chia sẻ liên kết**: sao chép URL dạng `?sim=<id>&preset=<preset>&lang=<vi|en>` và hiện thông báo nổi (toast).
- **Nút Xuất PNG**: tải `aether-<id>.png` (cùng phím `P` và nút trong bảng Xuất); ô trạng thái `#export-png-status` báo kết quả trong ~2,2 giây.
- **Nút đổi giao diện** (biểu tượng mặt trời/mặt trăng, được dựng tự động): chuyển nền tối ↔ nền giấy Archive Paper; phím `T`; lưu khóa `aether-theme`.
- **Nhóm phát**: Bước một khung (`.`), Chạy / Tạm dừng (`Space`), Đặt lại (`R`), Toàn màn hình (`F`, phóng to vùng `#stage`).

---

## 2. Cột trái — Lĩnh vực & tìm kiếm

- Tiêu đề **Lĩnh vực**.
- **Ô tìm kiếm (`#sim-search`)**: lọc theo tên, lĩnh vực, mã hoặc mô tả; nhấn `/` để trỏ nhanh vào ô này.
- **Nút lọc Yêu thích** (`#fav-filter-btn`): chỉ hiện các mô phỏng đã gắn sao.
- **Danh sách mô phỏng (`#sim-list`)** chia nhóm: **Gần đây** (tối đa 6), **Yêu thích**, rồi toàn bộ theo **Lĩnh vực**. Bấm một mục để nạp mô phỏng; mục đang chọn được đánh dấu `active`. Khi lọc không có kết quả sẽ hiện thông báo trạng thái rỗng.
- **Chân cột**: nhắc nhanh `Space` chạy, `R` đặt lại, `.` bước, `F` toàn màn hình.

---

## 3. Vùng giữa — Khung mô phỏng

- **Canvas `#sim-canvas`**: hiển thị mô phỏng theo từng khung hình (ảnh điểm ảnh hoặc đoạn thẳng/hình tròn do engine trả về).
- **Tương tác chuột**:
  - **Nhấn / kéo / thả** (pointer down/move/up) gửi tọa độ và trạng thái nút chuột xuống engine để vẽ trường, kéo vật thể hoặc thả nguồn tác động tùy mô phỏng; nút trái và phải được phân biệt qua bit `buttons`.
  - **Cuộn chuột**: gửi tín hiệu bánh xe (chiều cuộn) cho engine; trình duyệt không cuộn trang khi con trỏ trên canvas.
- **Lớp phủ khởi tạo (`#loading-overlay`)**: hiện “Đang khởi tạo engine…”; nếu nạp WASM lỗi sẽ hiện tiêu đề, chi tiết và nút **Thử lại**.
- **Dải dưới khung**:
  - **Phương trình chủ đạo** (`#equation`).
  - **Thẻ chỉ số trực tiếp** (`#metric-strip`): từng chỉ số dạng viên thuốc kèm giá trị cập nhật liên tục.

---

## 4. Cột phải — Cấu hình & tham số

Theo thứ tự thực tế từ trên xuống:

1. **Cấu hình mẫu (`#preset-list`)**: các nút preset đã lưu; bấm để nạp (đặt lại đồ thị và lịch sử chỉ số); chuyển vòng bằng `[` / `]`; chỉnh bất kỳ tham số nào sẽ bỏ đánh dấu preset đang chọn.
2. **Tham số (`#controls-list`)**: thanh trượt (`range`) hiện nhãn và giá trị rút gọn, hộp kiểm (`toggle`) và hộp chọn (`select`); thay đổi áp dụng ngay vào engine.
3. **Bảng màu**: hộp chọn 12 bảng màu trường (`viridis`, `inferno`, `plasma`, `magma`, `turbo`, `coolwarm`, `ocean`, `fire`, `neon`, `copper`, `cyanotype`, `grayscale`); phím `C` chuyển bảng màu kế tiếp.

---

## 5. Đo lường, đồ thị & CSV

- **Đo lường (`#plot-header`, `#plot-canvas`, `#metrics-table`)**:
  - Tiêu đề đồ thị hiện tên chỉ số chính và giá trị hiện tại (hoặc thông báo chưa có chuỗi khi mô phỏng không trả `plotKey`).
  - **Đồ thị chính**: giữ tối đa **90 mẫu** gần nhất, có nhãn giá trị lớn nhất/nhỏ nhất.
  - **Bảng chỉ số hiện tại**: danh sách nhãn – giá trị.
  - **Nút Sao chép CSV chỉ số** (`#copy-metrics-btn`, nằm ngay dưới tiêu đề đồ thị): chép các dòng `khóa,giá trị` vào bộ nhớ tạm và báo toast.
- **Lịch sử chỉ số (`#metric-history-panel`)**:
  - **Nút Xuất CSV**: tải `metric-history-<id>.csv` với các cột `step,metric,value`; nếu chưa có mẫu sẽ báo toast lỗi.
  - **Biểu đồ lịch sử (`#metric-history-canvas`)**: giữ tối đa **300 mẫu** của chỉ số chính, kèm nhãn min/max; khi rỗng hiện dòng “Chưa có mẫu chỉ số”.

---

## 6. Xuất & Nhập dữ liệu (`#export-panel`)

Các nút nằm trong bảng **Xuất & Dữ liệu** (được dựng tự động, đặt trước phần mô tả):

- **Xuất PNG**: tải ảnh khung hình hiện tại `aether-<id>.png`.
- **Xuất CSV**: tải lịch sử đồ thị chính `aether-<id>-telemetry.csv` với cột `timestamp_ms,iso_timestamp,<chỉ-số-chính>`.
- **Xuất trạng thái JSON**: tải `aether-state-<id>-<thời-gian>.json` gồm `sim`, `preset`, `colormap`, `seed`, `params` và toàn bộ sổ thí nghiệm.
- **Nhập trạng thái JSON**: chọn tệp JSON để khôi phục; kiểm tra mã mô phỏng, bảng màu, preset và tùy chọn hợp lệ, kẹp tham số trong miền cho phép, bỏ qua giá trị không hợp lệ (báo số lượng bị bỏ qua) và gộp sổ thí nghiệm theo `id` (tối đa 40 mục).
- **Ghi lại**: bắt đầu ghi mẫu mỗi **200 ms** (cả chỉ số chính lẫn toàn bộ chỉ số hiện tại); nút đổi nhãn sang dừng, bấm lần nữa để tải `aether-recording-<id>-<thời-gian>.csv` với cột `time_s,metric_key,value`.
- **Sao chép URL**: sao chép liên kết chia sẻ và đổi nhãn tạm thời sang “Đã sao chép”.
- **Ngẫu nhiên hóa hạt giống**: chọn seed mới trong miền, đặt lại mô phỏng và đồng bộ URL.
- **Ngẫu nhiên hóa tham số**: ngẫu nhiên các thanh trượt (trừ `seed`) theo bước, rồi đặt lại.
- **Cấu hình mẫu tiếp theo**: chuyển vòng qua danh sách preset.
- **Đồng bộ URL**: mọi thay đổi mô phỏng, bảng màu, preset và tham số được ghi vào hash `#sim=...&colormap=...&preset=...&p.<khóa>=...`; khi mở trang, tham số query (`?sim=`, `?preset=`, `?lang=`) được áp dụng trước rồi hash (nếu có) ghi đè.

---

## 7. Sổ thí nghiệm (`#notebook-panel`)

- Nằm ngay sau bảng Xuất; dữ liệu lưu trong `localStorage` khóa `aether-notebook-v1`, tối đa **40 ảnh chụp**.
- **Nút Lưu ảnh chụp**: ghi lại mô phỏng, preset, bảng màu, toàn bộ tham số, 12 mẫu cuối của đồ thị chính (kèm min/max/mới nhất) và chỉ số hiện tại.
- **Nút Xuất sổ / Nhập sổ**: tải hoặc nhập `aether-notebook.json`; khi nhập sẽ gộp theo `id`, chấp nhận mảng hoặc `{ snapshots }` / `{ items }`, bỏ mục thiếu mã mô phỏng.
- **Nút Xóa**: xóa toàn bộ ảnh chụp (có toast xác nhận).
- **Danh sách ảnh chụp**: mỗi mục hiện tên mô phỏng, thời gian và hai nút **Khôi phục** (nạp lại mô phỏng, preset, bảng màu, tham số rồi đặt lại) và **Xóa**.

---

## 8. Mô tả & Giải thích hiện tượng

- **Mô tả (`#sim-description`)**: đoạn giới thiệu ngắn về mô phỏng đang chọn.
- **Hiện tượng & Giải thích (`#explanation-panel` / `#sim-explanation`)**: các đoạn văn giải thích cơ chế vật lý, tách theo dòng trống và tự cập nhật theo mô phỏng và ngôn ngữ đang chọn.

---

## 9. Bảng lệnh nhanh, Trợ giúp & Trạng thái

- **Bảng lệnh nhanh (`Ctrl+K` / `Cmd+K` hoặc nút Lệnh)**: gõ để lọc mô phỏng và các hành động (Xuất PNG, đổi ngôn ngữ, xuất trạng thái JSON, sao chép liên kết chia sẻ, đặt lại, đổi giao diện, mở trợ giúp, bật/tắt hiển thị đồ thị đo lường, chạy/tạm dừng); dùng `↑`/`↓`, `Enter`, `Tab`, `Esc` hoặc bấm ra ngoài để đóng.
- **Trợ giúp (`?`)**: lớp phủ liệt kê 14 phím tắt (`Space`, `R`, `.`, `F`, `T`, `S`, `L`, `1–9`, `[`/`]`, `/`, `P`, `C`, `?`, `Esc`), mô tả điều khiển và ghi chú vật lý (phương trình + mô tả mô phỏng hiện tại); đóng bằng `Esc`, nút Đóng hoặc bấm nền. Không có nút Trợ giúp riêng trên thanh trên cùng — mở bằng phím `?` hoặc qua bảng lệnh.
- **Thông báo trạng thái**: toast ở giữa mép dưới (xanh viền đồng khi thành công, viền đỏ khi lỗi, tự ẩn sau ~1,8 giây), dòng trạng thái xuất PNG cạnh nút trên thanh trên cùng, và chú thích `Credit —` khi không có `/credit.json`.
- **Phím tắt bị bỏ qua** khi đang gõ trong ô nhập/chọn/vùng văn bản hoặc giữ `Ctrl`/`Meta`/`Alt` (trừ `Ctrl+K` / `Cmd+K` vẫn hoạt động).
- **Ngoại tuyến**: ứng dụng đăng ký service worker (`./sw.js`) để xem lại khi rảnh mạng.
