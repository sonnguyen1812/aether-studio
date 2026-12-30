# Bắt đầu nhanh với Aether trong 5 phút

Aether là studio vật lý tính toán chạy trên trình duyệt (engine Rust biên dịch sang WebAssembly) với **89 mô phỏng** thuộc 22 lĩnh vực, giao diện tiếng Việt mặc định cùng bản dịch tiếng Anh. Hướng dẫn dưới đây giúp bạn khởi chạy, thao tác và khám phá studio chỉ trong vài phút.

## 1. Khởi chạy studio

Cách nhanh nhất là dùng máy chủ HTTP tích hợp sẵn trong kho mã (nếu chưa build bản release, chạy `cargo build --release -p aether-server` trước):

```powershell
# Windows PowerShell
.\target\release\aether-server.exe 4173 web
```

```bash
# Linux / macOS
./target/release/aether-server 4173 web
```

Hai tham số `4173` (cổng) và `web` (thư mục tĩnh) là tùy chọn. Sau đó mở `http://127.0.0.1:4173/` trên trình duyệt hiện đại.

- Bạn cũng có thể phục vụ thư mục `web/` bằng bất kỳ máy chủ HTTP tĩnh nào khác, miễn là trả đúng MIME `application/wasm` cho tệp `.wasm`.
- Không mở trực tiếp `web/index.html` qua `file://` vì ES module, `fetch` và `WebAssembly.instantiate` cần giao thức HTTP.
- Nếu cần build lại engine WASM từ mã nguồn, chạy `powershell -NoProfile -File tools/build-wasm.ps1`.

## 2. Chọn mô phỏng đầu tiên: Con lắc kép hỗn loạn

1. Ở cột trái **Lĩnh vực**, nhấn `/` hoặc gõ vào ô tìm kiếm để tìm `double_pendulum`, rồi chọn **Con Lắc Kép Hỗn Loạn** (Cơ học). Bạn cũng có thể chọn từ hộp kéo xuống trên thanh trên cùng hoặc qua bảng lệnh `Ctrl+K`.
2. Nhấn `Space` để chạy / tạm dừng, `R` để đặt lại, `.` để tiến một khung và `F` để bật toàn màn hình.
3. Bấm chuột lên khung vẽ để truyền xung vận tốc làm đổi quỹ đạo; kéo chuột để tương tác trực tiếp (nút trái/phải được phân biệt tùy mô phỏng) và cuộn chuột để thu phóng nếu mô phỏng hỗ trợ.

## 3. Chuyển đổi ngôn ngữ Việt / Anh

Giao diện mặc định là tiếng Việt (`vi`):

- Nhấn phím `L` hoặc bấm nút `EN` / `VI` trên thanh trên cùng để chuyển qua lại; nút luôn hiển thị mã ngôn ngữ đích.
- Lựa chọn được lưu trong `localStorage` (`aether-lang`) và có thể ghi đè bằng tham số URL `?lang=vi` hoặc `?lang=en`.
- Tên mô phỏng, mô tả, tham số, chỉ số và phần giải thích hiện tượng đều cập nhật theo ngôn ngữ đang chọn.

## 4. Đọc giải thích và điều chỉnh mô phỏng

- **Cấu hình mẫu**: ở cột phải, thử các điểm bắt đầu **Hỗn loạn**, **Dao động nhỏ**, **Lật vòng**, **Năng lượng cao**, **Gần đường phân ly**; chuyển nhanh bằng `[` / `]`.
- **Tham số**: kéo thanh trượt như **Khối lượng 1/2**, **Chiều dài thanh 1/2**, **Trọng lực**, **Độ tắt dần**, **Góc thanh 1/2**, **Độ dài vệt quỹ đạo**, **Tốc độ thời gian** hay **Hạt giống**; thay đổi có hiệu lực ngay lập tức.
- **Bảng màu**: chọn một trong 12 bảng màu khoa học (`viridis`, `inferno`, `plasma`, `magma`, `turbo`, `coolwarm`, `ocean`, `fire`, `neon`, `copper`, `cyanotype`, `grayscale`) hoặc nhấn `P`.
- **Hiện tượng & Giải thích**: khung ở cột phải giải thích cơ chế vật lý của hiện tượng đang quan sát kèm gợi ý thao tác, tự cập nhật khi đổi mô phỏng hoặc ngôn ngữ.

## 5. Theo dõi chỉ số, xem lịch sử và xuất dữ liệu

- Dải dưới khung vẽ hiển thị **phương trình chủ đạo** và các **chỉ số trực tiếp**.
- Mục **Đo lường** ở cột phải có đồ thị đường thời gian thực và bảng giá trị chi tiết của mô phỏng.
- Mục **Lịch sử chỉ số** vẽ biểu đồ lịch sử chỉ số chính (tối đa 300 mẫu gần nhất); bấm **Xuất CSV** để tải `metric-history-<id>.csv` gồm các cột `step,metric,value`.
- Mục **Xuất & Dữ liệu** cho phép:
  - tải **CSV** lịch sử đo lường (`aether-<id>-telemetry.csv`);
  - xuất **PNG** khung hình hiện tại (`aether-<id>.png`) — cũng có nút **Xuất PNG** trên thanh trên cùng;
  - ghi lại CSV theo thời gian, xuất/nhập trạng thái JSON và lưu ảnh chụp vào **Sổ thí nghiệm**.

## 6. Chia sẻ liên kết và mở bảng lệnh nhanh

- Bấm **Chia sẻ liên kết** trên thanh trên cùng để sao chép URL chia sẻ (kèm tham số `sim`, `preset`, `lang` và trạng thái hash hiện tại). Mọi thay đổi về mô phỏng, preset, bảng màu và tham số cũng tự đồng bộ vào hash URL (`#sim=...&colormap=...&preset=...&p.<khóa>=...`).
- Nhấn `Ctrl+K` (hoặc `Cmd+K` trên macOS, hay nút **Lệnh**) để mở **bảng lệnh nhanh**:

```text
↑ / ↓ : di chuyển   Enter : thực thi   Esc : đóng
```

- Trong bảng lệnh, bạn có thể tìm kiếm trên toàn bộ 89 mô phỏng và chạy nhanh các hành động như đổi ngôn ngữ, đặt lại mô phỏng, xuất trạng thái JSON, sao chép liên kết chia sẻ, đổi giao diện (`T`), mở trợ giúp (`?`), bật/tắt đồ thị đo lường hay chạy/tạm dừng.

## 7. Đi tiếp từ đây

- **Tour có hướng dẫn**: [guided-tour.md](guided-tour.md) dẫn qua 12 mô phỏng tiêu biểu (con lắc kép, Lorenz, nấm nhầy, Ising, Rayleigh–Bénard, Maxwell FDTD 2D, bước đi lượng tử, chuỗi FPU, cộng hưởng quỹ đạo, BEC, Turing, Rayleigh–Taylor).
- **Bài hướng dẫn nhập môn**: thư mục [tutorials-vi/](tutorials-vi/README.md) gồm các chủ đề `chaos`, `mechanics`, `fluids`, `quantum_waves`, `biology_emergence`, `fields_optics`, `materials_stats`, `astronomy` và `slime_mold`.
- **Bài tập thực hành**: xem [bai-tap-vi/](bai-tap-vi/README.md) và danh sách thí nghiệm dẫn dắt tại [experiments-vi.md](experiments-vi.md).
- **Thử Nấm nhầy Physarum (`slime_mold`)**: chọn lĩnh vực Sinh học, thử 5 cấu hình mẫu (`foraging_network`, `chemotaxis`, `maze`, `shuttle`, `habituation`); giữ chuột trái để thả thức ăn, giữ chuột phải để vẽ chất xua (trong chế độ `foraging` và `memory`). Đọc thêm [slime-mold-vi.md](slime-mold-vi.md) và [slime-mold-lab-vi.md](slime-mold-lab-vi.md).
- **Tra cứu thêm**: [huong-dan-vi.md](huong-dan-vi.md) (giao diện và phím tắt đầy đủ), [huong-dan-cai-dat-vi.md](huong-dan-cai-dat-vi.md) (cài đặt PWA/ngoại tuyến, CLI, kiểm thử), thư mục [sims-vi/](sims-vi/) cho từng mô phỏng và hộp thoại trợ giúp `?` ngay trong studio.
