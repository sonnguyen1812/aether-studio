# Tổng kết dự án Aether (Tiếng Việt)

> **Aether** là studio vật lý tính toán & hỗn loạn chạy trực tiếp trên trình duyệt, kết hợp engine mô phỏng viết bằng **Rust an toàn thuần không phụ thuộc crate ngoài**, biên dịch sang **WebAssembly (WASM)**, cùng giao diện web **ES module thuần + Canvas2D** và bộ công cụ native (CLI, HTTP server).

---

## 1. Quy mô hiện tại

- **89 mô phỏng** thuộc **22 lĩnh vực khoa học**, được đăng ký đầy đủ trong `crates/aether-core/src/sims/mod.rs` (89 module `pub mod`, 89 nhánh `create_sim`, 89 mục `all_meta`).
- **4 crate trong workspace Rust** (`crates/`):
  - `aether-core`: engine toán học, kiến trúc `Simulation`, 12 bảng màu khoa học và toàn bộ 89 mô phỏng.
  - `aether-wasm`: cầu nối C ABI cho `wasm32-unknown-unknown`.
  - `aether-cli`: công cụ dòng lệnh chạy headless, benchmark, kiểm tra hội tụ, validate, fuzz và xuất ảnh PPM.
  - `aether-server`: máy chủ HTTP/1.1 không phụ thuộc phục vụ thư mục `web/`.
- **Studio web (`web/`)**: `index.html`, `app.js`, `styles.css`, `sw.js`, `manifest.webmanifest`, `aether_core.wasm`, 6 file dịch mô phỏng (`i18n_sims_1.js` … `i18n_sims_6.js`), `i18n.js`, `i18n_ui.js`, font tự lưu trữ (`web/fonts/`).
- **Hệ thống kiểm thử & công cụ**: 8 file integration test Rust trong `crates/aether-core/tests/`, 5 kịch bản ESM kiểm thử trong `tests/`, 3 script PowerShell trong `tools/`.

---

## 2. Đặc điểm kỹ thuật nổi bật

### 2.1 Engine Rust thuần (`crates/aether-core`)
- Không dùng crate bên ngoài; dùng chung một lõi mã cho cả bản native và bản WASM.
- Thư viện toán `math/`: `Vec2`, `Vec3`, `Rng` có hạt giống, tích phân RK4, Velocity Verlet, leapfrog symplectic, FFT radix-2 1D/2D, value noise và fBm.
- Hệ thống `engine/`: trait `Simulation`, metadata `SimMeta`/`ParamSpec`/`PresetSpec`, bộ đệm hình học `DrawList` (`f32`, đoạn thẳng 8 float, đường tròn 7 float), 12 bảng màu khoa học (`viridis`, `inferno`, `plasma`, `magma`, `turbo`, `coolwarm`, `ocean`, `fire`, `neon`, `copper`, `cyanotype`, `grayscale`), facade `AetherEngine` và xuất JSON metadata/chỉ số.

### 2.2 WebAssembly & Studio web (`crates/aether-wasm`, `web/`)
- `aether-wasm` là `cdylib` xuất C ABI trên `Mutex<AetherEngine>`, ghi pixel RGBA hoặc `DrawList` trực tiếp vào bộ nhớ tuyến tính WASM, chuỗi đi qua bộ đệm nháp 4096 byte (không dùng `wasm-bindgen`).
- Giao diện **song ngữ Việt/Anh** mặc định tiếng Việt (`vi`), chuyển đổi VI/EN qua nút hoặc phím `L`, lưu `localStorage` (`aether-lang`), hỗ trợ ghi đè bằng `?lang=vi` hoặc `?lang=en`.
- **Bảng "Hiện tượng & Giải thích"** (`#explanation-panel`, `#sim-explanation`) giải thích cơ chế vật lý và gợi ý thao tác cho từng mô phỏng theo ngôn ngữ hiện tại.
- **Tương tác & phân tích**: đồ thị telemetry, biểu đồ lịch sử chỉ số kèm xuất CSV, ghi CSV theo thời gian, xuất PNG, liên kết chia sẻ qua URL hash, bảng lệnh nhanh (`Ctrl+K`), sổ thí nghiệm (`aether-notebook-v1`, tối đa 40 ảnh chụp, xuất/nhập JSON), 2 theme (tối "đồng oxy hóa" và Archive Paper).
- **PWA & ngoại tuyến**: `web/manifest.webmanifest` và service worker `web/sw.js` (cache `aether-v25`, chiến lược network-first cho asset shell, bỏ qua `/credit.json`).

### 2.3 Mô hình *Physarum polycephalum* 4 chế độ (`slime_mold`)
Mô phỏng `slime_mold` (lĩnh vực Sinh học, lưới toroidal `160 × 120`, bảng màu `copper`) tích hợp 4 chế độ hành vi trong cùng engine:
1. **`foraging` (Jones 2010)**: đa tác nhân 3 cảm biến, stigmergy, khuếch tán và phân rã trường vết; hình thành mạng mạch nối các nguồn thức ăn.
2. **`maze` (Tero–Nakagaki)**: dòng Poiseuille `Q = (D/L)Δp`, bảo toàn Kirchhoff, cập nhật độ dẫn `dD/dt = |Q|^γ − μD` trên mê cung `48 × 32` sinh DFS có braid; củng cố đường ngắn nhất và teo ngõ cụt.
3. **`streaming` (dòng chảy con thoi)**: mạng `16 × 12` (192 nút, 356 cạnh), nguồn áp actomyosin dao động, đồng bộ pha Kuramoto và thích nghi bán kính theo ứng suất cắt.
4. **`memory` (trí nhớ & quen hóa)**: quen hóa trước rào cản `repel` lặp lại, phục hồi tự phát và dự đoán nhịp kích thích đều (`Habituation`, `Anticipation`).

Cả 4 chế độ có 5 cấu hình mẫu (`foraging_network`, `chemotaxis`, `maze`, `shuttle`, `habituation`), tương tác chuột trái/phải để thả thức ăn/chất xua và được kiểm chứng riêng qua các bộ test hành vi.

### 2.4 CLI & Server native (`crates/aether-cli`, `crates/aether-server`)
- **CLI**: `list`, `meta`, `run`, `bench`, `bench-suite`, `convergence`, `report`, `check-all`, `validate`, `fuzz`, `gallery`, `render`, `metrics`.
- **Server**: HTTP/1.1 không phụ thuộc, mặc định `127.0.0.1:4173`, phục vụ `web/` (MIME `application/wasm`, `Cache-Control: no-cache` cho asset shell), cùng các endpoint `/health`, `/api/sims` và `/credit.json`.

---

## 3. Tình trạng kiểm thử & kiểm chứng

Các bộ kiểm thử được tổ chức thành nhiều tầng độc lập:

- **Integration test Rust (`crates/aether-core/tests/`)** — đếm trực tiếp từ mã nguồn có **111 hàm `#[test]`** trên 8 file:
  - `physics_validation.rs`: **80** test kiểm chứng vật lý xuyên mô phỏng qua API `Simulation` (bảo toàn năng lượng/norm/khối lượng/hạt cát, ổn định và biên, bất biến và tính hữu hạn của `DrawList`/trường kết xuất).
  - `convergence.rs`: **6** test bậc hội tụ số (RK4, Velocity Verlet, FFT 1D/2D, hình số 8 N-body, bảo toàn norm lượng tử, Barnes–Hut).
  - `legacy_validation.rs`: **6** test kiểm chứng bổ sung.
  - `property_fuzz.rs`: **5** test engine-wide (tính duy nhất registry, mọi mô phỏng chạy/kết xuất hữu hạn, fuzz tham số/con trỏ, áp preset, tính tất định cùng seed, JSON chỉ số hợp lệ).
  - `slime_mold_behavior.rs` (**8** test) và `slime_mold_extra.rs` (**4** test): hành vi 4 chế độ *Physarum*, tương tác con trỏ, tính tất định.
  - `sim_invariants.rs` (**1** test) và `state_roundtrip.rs` (**1** test): bất biến và tuần hoàn trạng thái.
- **Unit test trong mã nguồn Rust**: các khối `#[cfg(test)]` trong `crates/aether-core/src/sims/*.rs` và `crates/aether-server/src/main.rs` kiểm tra số học, preset, bất biến cục bộ và phục vụ HTTP.
- **Kiểm thử ESM bằng Node 22+ (`tests/`)**: 5 file gồm `wasm_abi.mjs` (C ABI và chạy toàn bộ mô phỏng qua WASM), `i18n_check.mjs` và `i18n_logic.mjs` (độ phủ song ngữ), `static_ui_check.mjs` (tĩnh UI/PWA/service worker), `ui_e2e.mjs` (smoke test trình duyệt qua `dev-browser`).
- **Kiểm tra bằng CLI & script**: `aether-cli validate`, `check-all`, `fuzz`, `convergence`, `bench-suite`; `tools/check-all.ps1` điều phối tuần tự `cargo test --workspace` → `build-wasm.ps1` → `wasm_abi.mjs` → build release → (tùy chọn `-Ui`) `ui_e2e.mjs`. Lưu ý `tests/i18n_check.mjs` chạy riêng; repo không có cấu hình `.github/workflows`.

---

## 4. Bản đồ tài liệu (`docs/`)

Thư mục `docs/` hiện chứa **315 tệp**:
- **Tài liệu gốc `docs/` (73 tệp)**: hướng dẫn và tham chiếu tiếng Việt (`gioi-thieu-du-an-vi.md`, `huong-dan-vi.md`, `phuong-phap-so-vi.md`, `danh-muc-vat-ly-vi.md`, `khac-phuc-su-co-vi.md`, `faq-vi.md`, `slime-mold-vi.md`, `slime-mold-lab-vi.md`, `slime-mold-faq-vi.md`, `so-tay-thi-nghiem-vi.md`, `thuat-ngu-vi.md`, `truc-giac-vat-ly-vi.md`, `wasm-internals-vi.md`, `benchmark-report-vi.md`, `lich-su-phien-ban-vi.md`, …) và tài liệu kỹ thuật tiếng Anh (`architecture.md`, `wasm-abi.md`, `cli.md`, `cli-server-guide.md`, `testing.md`, `physics.md`, `physics-catalog.md`, `numerical-methods.md`, `performance.md`, `benchmarks.md`, `design.md`, `visual-design.md`, `localization.md`, `user-guide.md`, `simulations.md`, `simulations-extended.md`, `data-formats.md`, `reading-visuals.md`, `contributing.md`, `roadmap.md`, `glossary.md`, …).
- **Tham chiếu từng mô phỏng**: `docs/sims-vi/` (**90** tệp) và `docs/sims-en/` (**90** tệp) — mỗi mô phỏng một bài kèm `README.md`.
- **Chuyên đề & học liệu**:
  - `docs/chuyen-sau/` (**10** tệp): phân tích chuyên sâu theo chủ đề vật lý.
  - `docs/bai-tap-vi/` (**13** tệp) và `docs/exercises-en/` (**13** tệp): bài tập theo lĩnh vực.
  - `docs/tutorials-vi/` (**10** tệp) và `docs/tutorials-en/` (**10** tệp): hướng dẫn từng bước.
  - `docs/so-sanh/` (**5** tệp): bảng so sánh các mô phỏng cùng nhóm.
  - `docs/danh-muc-preset/` (**1** tệp): danh mục cấu hình mẫu.

---

## 5. Bắt đầu nhanh

Yêu cầu: Rust toolchain (Cargo), target `wasm32-unknown-unknown`, Node 22+ (không cần `npm install` cho các script kiểm tra) và PowerShell cho `tools/*.ps1`.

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

Sau bước 5, mở `http://127.0.0.1:4173/` để sử dụng studio; chạy `node tests/ui_e2e.mjs` khi server đang hoạt động để kiểm tra giao diện đầu-cuối.
