# Giao diện Web, `aether-cli` và `aether-server`: Khi nào dùng cái nào?

Aether cung cấp ba cách làm việc bổ trợ cho nhau: giao diện trình duyệt (WASM) để khám phá trực quan, `aether-cli` (native Rust) để chạy kiểm thử/đo hiệu năng/xuất dữ liệu, và `aether-server` (HTTP tĩnh + API) để phục vụ bản web và kiểm tra trạng thái.

## So sánh nhanh

| Tiêu chí | Giao diện trình duyệt | `aether-cli` | `aether-server` |
| --- | --- | --- | --- |
| Môi trường chạy | Trình duyệt (WASM) | Terminal native (Rust) | Máy chủ HTTP nội bộ (`127.0.0.1`) |
| Thế mạnh chính | Khám phá, tương tác, xem trực quan | Danh sách, thông tin, đo hiệu năng, dữ liệu JSON/CSV | Phục vụ `web/`, PWA, kiểm tra `/health` & `/api/sims` |
| Biểu đồ & lịch sử metrics | Có sẵn (Telemetry + Metric history) | Xuất CSV/JSON qua `metrics`, `run` | Không (chỉ API metadata tĩnh) |
| Tương tác chuột / cảm ứng | Có (vẽ, đặt vật, kéo, cuộn) | Không | Không |
| Xuất ảnh / trạng thái | PNG, CSV, JSON State, Notebook | `render` (PPM), `gallery` (PPM/JSON/HTML) | Phục vụ file tĩnh |
| Đo thời gian & hội tụ | Không có | `bench`, `bench-suite`, `convergence`, `report` | Không |
| Kiểm tra toàn bộ sim | Không có | `validate`, `check-all`, `fuzz` | Kiểm tra endpoint `/health` |

## Khi nào dùng giao diện trình duyệt

Dùng UI khi bạn cần **quan sát và tương tác trực quan**:

- Khám phá 80 mô phỏng theo chuyên ngành, tìm kiếm (`/`), yêu thích (`S`), đổi giao diện sáng/tối (`T`) và chuyển ngôn ngữ VI/EN (`L`).
- Theo dõi biểu đồ metrics thời gian thực (tối đa 300 mẫu ở **Metric history**), đổi bảng màu (`P`), chỉnh tham số trực tiếp bằng thanh trượt.
- Tương tác trên canvas bằng chuột (ví dụ `slime_mold`: chuột trái thả thức ăn, chuột phải thả chất xua; `epidemic`: lây nhiễm/cách ly; `wildfire`: châm lửa/vành đai cản lửa).
- Lưu và chia sẻ trạng thái: **Export PNG/CSV/State**, **Record**, **Lab Notebook**, hoặc sao chép URL `?sim=<id>&preset=<preset>&lang=<vi|en>`.

## Khi nào dùng `aether-cli`

Dùng CLI khi bạn cần **tốc độ native, kết quả có thể phân tích bằng máy, hoặc chạy hàng loạt**:

- Liệt kê và tra cứu nhanh metadata, phương trình, tham số, preset: `list`, `info <sim_id>`, `meta`.
- Đo hiệu năng và kiểm chứng số học: `bench [steps]`, `bench-suite [steps]`, `convergence`, `report [out.json]`.
- Lấy chuỗi metrics phục vụ script hoặc vẽ biểu đồ bên ngoài: `metrics <sim_id> --steps N --dt D --format csv|json --preset ID`, hoặc `run <sim_id> [steps] [preset]`.
- Kiểm tra hồi quy trước khi phát hành: `validate`, `check-all`, `fuzz [seeds]`.
- Kết xuất ảnh hàng loạt không cần trình duyệt: `render <sim> <steps> <out.ppm> [preset] [width] [height] [colormap]` (chỉ với sim chế độ field) và `gallery [out_dir]`.

## Khi nào dùng `aether-server`

Dùng `aether-server [port] [web_root]` (mặc định `4173 web`, chỉ nhận `GET`/`HEAD`) khi bạn cần:

- **Phục vụ bản web/PWA**: mở `http://127.0.0.1:4173/` để tải HTML/CSS/JS/WASM từ thư mục `web/` đúng MIME type (`application/wasm`, `application/manifest+json`, ...).
- **Kiểm tra sức khỏe dịch vụ**: `GET /health` trả `{"status":"ok","sims":N}` (`Cache-Control: no-store`).
- **Truy vấn danh mục mô phỏng qua HTTP**: `GET /api/sims` trả mảng JSON metadata của mọi mô phỏng (`Cache-Control: no-cache`), hoặc `/credit.json` trả `.audit/credit_latest.json`.
- **Chạy kiểm thử giao diện tự động**: `node tests/ui_e2e.mjs` với server đang chạy sẵn ở cổng `4173`.

## Ví dụ quy trình thực tế

### 1. Khám phá và thử nghiệm trực quan trên trình duyệt

```powershell
# Build bản web WASM và phục vụ thư mục web/
.\target\release\aether-server.exe 4173 web
# Mở http://127.0.0.1:4173/?sim=slime_mold&preset=foraging_network&lang=vi
```

Trong UI: nhấn `Ctrl+K` chọn preset hoặc mô phỏng, kéo chuột trái/phải trên canvas để thêm thức ăn/chất xua, quan sát **Metric history**, rồi bấm **Export CSV** hoặc **Export PNG** để lưu kết quả.

### 2. Phân tích và benchmark bằng `aether-cli`

```powershell
# Xem thông số và preset trước khi chạy
.\target\release\aether-cli.exe info nbody
# Xuất chuỗi metrics JSON qua 600 bước với preset figure_eight
.\target\release\aether-cli.exe metrics nbody --steps 600 --preset figure_eight --format json
# Đo hiệu năng toàn bộ mô phỏng và nghiên cứu hội tụ số học
.\target\release\aether-cli.exe bench-suite 60
.\target\release\aether-cli.exe convergence
```

Dùng khi cần so sánh `msPerStep`, `renderMs` hoặc đưa `metrics` vào pipeline kiểm thử tự động (`validate`, `fuzz 8`, `report bench_report.json`).

### 3. Triển khai và giám sát bằng `aether-server`

```powershell
# Chạy server ở cổng tùy chọn
.\target\release\aether-server.exe 8080 web
# Kiểm tra sức khỏe và danh mục API
Invoke-RestMethod http://127.0.0.1:8080/health
Invoke-RestMethod http://127.0.0.1:8080/api/sims
```

Phù hợp cho môi trường demo nội bộ, kiểm tra PWA/Service Worker, hoặc kiểm thử giao diện cuối-đến-cuối bằng `node tests/ui_e2e.mjs`.
