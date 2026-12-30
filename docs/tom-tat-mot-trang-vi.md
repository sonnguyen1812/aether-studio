# Aether — Tóm tắt một trang

> **Aether** là studio vật lý tính toán và hỗn loạn chạy trực tiếp trên trình duyệt, kết hợp engine mô phỏng viết bằng **Rust an toàn thuần không phụ thuộc crate ngoài**, biên dịch sang **WebAssembly (WASM)** qua C ABI nhỏ gọn, cùng giao diện web **ES module thuần + Canvas2D** và bộ công cụ native (CLI, HTTP server).

## Quy mô và kiến trúc

- **89 mô phỏng thuộc 22 lĩnh vực khoa học**: hấp dẫn và thiên văn, chất lưu, sóng, hỗn loạn, mẫu hình và hoa văn, hóa học, điện từ và từ học, plasma, fractal, lượng tử, vật lý thống kê, cơ học, nổi lên, sinh học, thần kinh học, quang học, tăng trưởng, hệ phức hợp, địa vật lý, âm học, nhiệt động học và thuyết tương đối.
- **Bốn crate trong workspace (`crates/`)**:
  - `aether-core`: lõi toán (`Vec2`, `Vec3`, `Rng` có hạt giống, RK4, Velocity Verlet, leapfrog symplectic, FFT radix-2 1D/2D, value noise/fBm), trait `Simulation`, 12 bảng màu khoa học và toàn bộ 89 mô phỏng.
  - `aether-wasm`: `cdylib` cho `wasm32-unknown-unknown`, phơi C ABI trên `Mutex<AetherEngine>`, ghi pixel RGBA hoặc `DrawList` trực tiếp vào bộ nhớ tuyến tính WASM (không dùng `wasm-bindgen`).
  - `aether-cli`: CLI native để xem metadata, chạy headless, benchmark, kiểm tra hội tụ, validate, fuzz, xuất gallery và ảnh PPM.
  - `aether-server`: máy chủ HTTP/1.1 không phụ thuộc phục vụ `web/` và `/credit.json` (cùng `/health`, `/api/sims`).

## Giao diện song ngữ và tính năng studio

- **Song ngữ Việt/Anh, mặc định tiếng Việt (`vi`)**: nút đổi ngôn ngữ trên thanh trên cùng hoặc phím `L`, lưu `localStorage` (`aether-lang`), ghi đè được bằng `?lang=vi` hoặc `?lang=en`.
- **Bảng Hiện tượng & Giải thích**: giải thích cơ chế vật lý và gợi ý thao tác cho từng mô phỏng theo ngôn ngữ hiện tại; toàn bộ 89 mô phỏng có bản dịch tên, lĩnh vực, mô tả, tham số, preset và giải thích.
- **Bố cục ba cột**: danh sách lĩnh vực và tìm kiếm (hỗ trợ cả tên Việt/Anh, phím `/`), canvas trung tâm kèm phương trình chủ đạo và chỉ số trực tiếp, cột phải chứa preset, tham số, bảng màu, đo lường, sổ thí nghiệm và giải thích.
- **Phân tích và xuất dữ liệu**: đồ thị telemetry, biểu đồ lịch sử chỉ số kèm xuất CSV, ghi CSV theo thời gian, sao chép chỉ số, xuất PNG khung hình.
- **Làm việc và điều hướng**: sao chép liên kết chia sẻ qua URL hash, bảng lệnh nhanh (`Ctrl+K`), sổ thí nghiệm lưu tối đa 40 ảnh chụp (`aether-notebook.json`), gắn sao yêu thích, nhóm Gần đây, ngẫu nhiên hóa hạt giống/tham số.
- **Giao diện và ngoại tuyến**: hai theme (tối "đồng oxy hóa" và Archive Paper), PWA với `manifest.webmanifest`, service worker cache ngoại tuyến (`web/sw.js`), font tự lưu trữ, huy hiệu credit.
- **Phím tắt**: `Space` chạy/tạm dừng, `R` đặt lại, `.` tiến một khung, `F` toàn màn hình, `T` đổi theme, `S` yêu thích, `1`–`9` chọn nhanh, `[`/`]` đổi preset, `/` tìm kiếm, `P` đổi bảng màu, `L` đổi ngôn ngữ, `?` trợ giúp, `Esc` đóng.

## Mô hình Physarum polycephalum (`slime_mold`)

Mô phỏng nấm nhầy thuộc lĩnh vực Sinh học, dùng lưới toroidal `160 × 120`, bảng màu `copper`, tích hợp 4 chế độ hành vi trong cùng engine:

1. **`foraging` (Jones 2010)**: mỗi tác nhân cảm nhận 3 điểm phía trước, bẻ hướng theo góc xoay, tiết chất dẫn dụ (stigmergy); trường vết khuếch tán và phân rã làm nổi lên mạng mạch nối các nguồn thức ăn.
2. **`maze` (Tero–Nakagaki)**: mạng dòng Poiseuille `Q = (D/L)Δp` và bảo toàn Kirchhoff, cập nhật độ dẫn `dD/dt = |Q|^γ − μD` trên mê cung `48 × 32` sinh DFS có braid; củng cố đường ngắn nhất và teo ngõ cụt.
3. **`streaming` (dòng chảy con thoi)**: mạng `16 × 12` (192 nút, 356 cạnh), nguồn áp actomyosin dao động, đồng bộ pha Kuramoto và thích nghi bán kính theo ứng suất cắt.
4. **`memory` (trí nhớ và quen hóa)**: quen hóa trước rào cản `repel` lặp lại, phục hồi tự phát và dự đoán nhịp kích thích đều (`Habituation`, `Anticipation`).

Có 5 cấu hình mẫu (`foraging_network`, `chemotaxis`, `maze`, `shuttle`, `habituation`); giữ chuột trái thả thức ăn, giữ chuột phải vẽ vùng xua.

## Kiểm chứng và kiểm thử

- **Integration test Rust (`crates/aether-core/tests/`)**: 111 hàm `#[test]` trên 8 file, gồm 80 test kiểm chứng vật lý xuyên mô phỏng (`physics_validation.rs`), 6 test bậc hội tụ số (`convergence.rs`), 6 test kiểm chứng bổ sung (`legacy_validation.rs`), 5 test property/fuzz engine-wide (`property_fuzz.rs`), 12 test hành vi *Physarum* (`slime_mold_behavior.rs`, `slime_mold_extra.rs`), 1 test bất biến và 1 test tuần hoàn trạng thái.
- **Unit test**: các khối `#[cfg(test)]` trong mã nguồn `aether-core` và `aether-server`.
- **Kiểm thử ESM (Node 22+)**: 5 kịch bản trong `tests/` gồm `wasm_abi.mjs` (C ABI và chạy mọi mô phỏng qua WASM), `i18n_check.mjs` và `i18n_logic.mjs` (độ phủ song ngữ), `static_ui_check.mjs` (UI/PWA/service worker) và `ui_e2e.mjs` (smoke test trình duyệt).
- **CLI và script**: `aether-cli validate`, `check-all`, `fuzz`, `convergence`, `bench-suite`; `tools/check-all.ps1` điều phối `cargo test` → build WASM → `wasm_abi.mjs` → build release → tùy chọn `-Ui` chạy `ui_e2e.mjs`.

## Chạy nhanh

Yêu cầu Rust toolchain (Cargo), target `wasm32-unknown-unknown`, Node 22+ và PowerShell cho `tools/*.ps1`.

```powershell
# 1. Chạy toàn bộ kiểm thử Rust
cargo test --workspace

# 2. Build WASM và chép sang web/aether_core.wasm
powershell -NoProfile -File tools/build-wasm.ps1

# 3. Kiểm tra C ABI WASM và độ phủ song ngữ
node tests/wasm_abi.mjs
node tests/i18n_check.mjs

# 4. Build CLI và server bản release
cargo build --release -p aether-cli -p aether-server

# 5. Khởi động studio cục bộ (cổng 4173, thư mục web/)
.\target\release\aether-server.exe 4173 web

# 6. Chạy toàn bộ chuỗi kiểm tra (thêm -Ui để bật smoke test trình duyệt)
powershell -NoProfile -File tools/check-all.ps1 -Ui
```

Sau bước 5, mở `http://127.0.0.1:4173/` để dùng studio; chạy `node tests/ui_e2e.mjs` khi server đang hoạt động để kiểm tra giao diện đầu-cuối.

## Liên kết chính

- [README.vi.md](../README.vi.md) · [docs/tong-ket-du-an-vi.md](tong-ket-du-an-vi.md) — tổng quan dự án và tổng kết chi tiết.
- [docs/gioi-thieu-du-an-vi.md](gioi-thieu-du-an-vi.md) · [docs/huong-dan-vi.md](huong-dan-vi.md) — giới thiệu và hướng dẫn sử dụng studio.
- [docs/slime-mold-vi.md](slime-mold-vi.md) · [docs/slime-mold-lab-vi.md](slime-mold-lab-vi.md) · [docs/slime-mold-math-notes.md](slime-mold-math-notes.md) — lý thuyết, bài thực hành và ghi chú toán học về nấm nhầy.
- [docs/physics.md](physics.md) · [docs/architecture.md](architecture.md) — phương trình chủ đạo và kiến trúc engine, WASM ABI.
- [docs/sims-vi/](sims-vi/) · [docs/cheatsheet-vi.md](cheatsheet-vi.md) · [docs/faq-vi.md](faq-vi.md) · [docs/thuat-ngu-vi.md](thuat-ngu-vi.md) — tham chiếu từng mô phỏng, bảng tra nhanh, FAQ và thuật ngữ.
- [docs/tutorials-vi/](tutorials-vi/) · [docs/bai-tap-vi/](bai-tap-vi/) · [docs/experiments-vi.md](experiments-vi.md) — hướng dẫn nhập môn, bài tập và thí nghiệm dẫn dắt.
