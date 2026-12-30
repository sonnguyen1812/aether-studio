# Danh mục Preset Aether (Tiếng Việt)

Bộ danh mục tra cứu toàn bộ **cấu hình mẫu (preset)** của **Aether** — studio vật lý tính toán viết bằng Rust và biên dịch sang WebAssembly gồm **89 mô phỏng**. Mỗi preset là một bộ tham số khởi tạo có tên và mã định danh ổn định (lấy trực tiếp từ mảng `PRESETS` trong `crates/aether-core/src/sims/`), giúp tái lập nhanh các hiện tượng vật lý tiêu biểu mà không cần chỉnh tay từng thanh trượt.

## Cách dùng mã preset

- **Giao diện (UI):** mở khung **Cấu hình mẫu** ở cột phải, bấm vào nút preset để nạp (đồng thời đặt lại lịch sử đồ thị) hoặc chuyển nhanh bằng phím `[` / `]` (hoặc nút **Cấu hình mẫu tiếp theo**). Khi chỉnh bất kỳ tham số nào, dấu chọn preset hiện tại sẽ bị bỏ.
- **Liên kết chia sẻ (URL):** dùng truy vấn `?sim=<id>&preset=<id>&lang=<vi|en>` (nút **Chia sẻ liên kết** / **Sao chép URL**), hoặc trạng thái hash trực tiếp `#sim=<id>&colormap=<tên>&preset=<id>&p.<khóa>=<giá trị>`. Khi tải trang, truy vấn được áp dụng trước, sau đó hash (nếu có) sẽ ghi đè.
- **Dòng lệnh (CLI):** dùng `aether-cli run <sim_id> [steps] [preset]`, `aether-cli render <sim> <steps> <out.ppm> [preset] ...` hoặc `aether-cli metrics <sim_id> --preset ID`; xem danh sách preset của từng mô phỏng bằng `aether-cli info <sim_id>` hoặc `aether-cli list`.

### Ví dụ nhanh

```text
# Mở trực tiếp trên trình duyệt
index.html?sim=nbody&preset=figure_eight&lang=vi
index.html?sim=slime_mold&preset=maze&lang=vi

# Chạy headless bằng CLI
aether-cli run nbody 120 figure_eight
aether-cli metrics slime_mold --steps 120 --format json --preset maze
aether-cli render wave 60 out.ppm double_slit 640 480 copper
```

## Cấu trúc bộ tài liệu

| Tệp | Nhóm mô phỏng | Trạng thái |
|---|---|---|
| [`co-hoc-song-luong-tu-vi.md`](./co-hoc-song-luong-tu-vi.md) | Cơ học, Hỗn loạn, Hấp dẫn, Sóng, Lượng tử | Dự kiến trong bộ |
| [`chat-long-dien-tu-thong-ke-vi.md`](./chat-long-dien-tu-thong-ke-vi.md) | Chất lưu, Nhiệt động, Điện từ, Plasma, Thống kê | Dự kiến trong bộ |
| [`sinh-hoc-thien-van-toan-vi.md`](./sinh-hoc-thien-van-toan-vi.md) | Sinh học, Hệ phức hợp, Thiên văn, Fractal | Dự kiến trong bộ |

Mỗi tệp trong bộ ghi mã preset, tên hiển thị và tóm tắt cấu hình/thí nghiệm gợi ý để chạy trực tiếp trong studio hoặc qua CLI.

## Quy ước mã preset

- Mã preset là chuỗi `snake_case` viết thường, không dấu cách, dùng làm giá trị cho `?preset=<id>`, `#preset=<id>` và đối số `<preset>` của CLI.
- Một số mô phỏng có preset trùng tên với giá trị mặc định của tham số `preset` (ví dụ `nbody` có `galaxy_collision`, `solar_system`, `figure_eight`; `slime_mold` có `foraging_network`, `chemotaxis`, `maze`, `shuttle`, `habituation`).
- Tham số trong preset được áp dụng qua cơ chế kiểm tra/kẹp miền của từng mô phỏng; nếu mã preset không tồn tại, cấu hình hiện tại được giữ nguyên.
- Có thể xem toàn bộ metadata preset dưới dạng JSON qua `aether-cli meta` hoặc `GET /api/sims` khi chạy máy chủ cục bộ.

## Tài liệu liên quan

- [Hướng dẫn sử dụng Aether (Tiếng Việt)](../huong-dan-vi.md) — giao diện, phím tắt, chia sẻ liên kết và phần chơi `slime_mold`.
- [Aether Simulations Reference](../simulations.md) — phương trình chủ đạo, phương pháp số, điều khiển, preset và chỉ số của các mô phỏng.
- [Bảng tra nhanh (Cheatsheet)](../cheatsheet-vi.md) — tóm tắt phím tắt, tham số URL và lệnh kiểm thử.
