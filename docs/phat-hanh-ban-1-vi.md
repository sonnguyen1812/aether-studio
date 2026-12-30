# Aether v1.0 — Ghi chú phát hành (Tiếng Việt)

> **Aether** là studio vật lý tính toán & hỗn loạn chạy trực tiếp trên trình duyệt, kết hợp engine mô phỏng **Rust an toàn thuần không phụ thuộc crate ngoài**, biên dịch sang **WebAssembly (WASM)**, giao diện web **ES module thuần + Canvas2D**, cùng bộ công cụ native (CLI và HTTP server).

Bản phát hành **v1.0** đánh dấu cột mốc hoàn thiện danh mục **89 mô phỏng** thuộc **22 lĩnh vực khoa học**, hệ thống bản địa hóa song ngữ Việt–Anh, các công cụ phân tích/chia sẻ trong studio, bộ kiểm thử nhiều tầng và hệ sinh thái tài liệu song ngữ.

> Lưu ý về phiên bản: workspace Cargo hiện ghi nhận phiên bản `0.1.0` (`CHANGELOG.md`); tài liệu này tổng hợp nội dung phát hành v1.0 dựa trên trạng thái mã nguồn và tài liệu hiện có, không ghi ngày phát hành hay hash commit ngoài dữ liệu đã kiểm chứng.

---

## 1. Điểm nổi bật của bản phát hành

### 1.1 Danh mục 89 mô phỏng trên 22 lĩnh vực
- **89 mô phỏng** đã đăng ký và **triển khai đầy đủ** trong `crates/aether-core/src/sims/mod.rs` (89 module `pub mod`, 89 nhánh `create_sim`, 89 mục `all_meta`), trải rộng trên **22 lĩnh vực**: Hấp dẫn & Thiên văn, Chất lưu, Sóng, Hỗn loạn, Mẫu hình & Hoa văn, Hóa học, Điện từ & Từ học, Plasma, Fractal, Lượng tử, Vật lý thống kê, Cơ học, Nổi lên / Emergence, Sinh học, Thần kinh học, Quang học, Tăng trưởng, Hệ phức hợp, Địa vật lý, Âm học, Nhiệt động học và Thuyết tương đối.
- Mỗi mô phỏng đi kèm phương trình chủ đạo, cấu hình mẫu, tham số trực tiếp, **12 bảng màu khoa học** (`viridis`, `inferno`, `plasma`, `magma`, `turbo`, `coolwarm`, `ocean`, `fire`, `neon`, `copper`, `cyanotype`, `grayscale`), chỉ số đo lường, đồ thị telemetry, sổ thí nghiệm và bảng giải thích hiện tượng.
- Hỗ trợ hai chế độ kết xuất: trường RGBA (`render_field`) và nguyên thủy `DrawList` dạng `f32` (`render_drawlist`).

### 1.2 Engine không phụ thuộc crate ngoài (Rust / WASM / Canvas2D)
- **`aether-core`**: thư viện toán `Vec2`, `Vec3`, `Rng` có hạt giống, tích phân RK4 / Velocity Verlet / leapfrog symplectic, FFT radix-2 1D/2D, value noise, fBm; trait `Simulation`, metadata `SimMeta`/`ParamSpec`/`PresetSpec`, facade `AetherEngine` và xuất JSON metadata/chỉ số.
- **`aether-wasm`**: `cdylib` cho `wasm32-unknown-unknown`, phơi C ABI viết tay trên `Mutex<AetherEngine>` (không dùng `wasm-bindgen`), đọc trực tiếp bộ nhớ tuyến tính WASM (zero-copy) cho pixel RGBA, `DrawList`, màu nền, JSON metadata/chỉ số và bộ đệm nháp chuỗi 4096 byte.
- **Studio web (`web/`)**: ES module thuần + Canvas2D, giao diện tiếng Việt mặc định, theme tối "đồng oxy hóa" và theme giấy Archive Paper (`data-theme="paper"`), font tự lưu trữ Newsreader và IBM Plex.

### 1.3 Song ngữ Việt–Anh và bảng giải thích hiện tượng
- Tiếng Việt (`vi`) là ngôn ngữ mặc định; chuyển đổi VI/EN bằng nút thanh trên cùng hoặc phím tắt `L`, lưu vào `localStorage` (`aether-lang`), hỗ trợ ghi đè qua `?lang=vi` hoặc `?lang=en`.
- Dữ liệu dịch tách mô-đun trong `web/i18n.js`, `web/i18n_ui.js` (`UI_STRINGS`) và `web/i18n_sims_1.js` … `i18n_sims_6.js`, bao gồm tên, lĩnh vực, mô tả, giải thích, nhãn điều khiển, tùy chọn và cấu hình mẫu.
- Panel **"Hiện tượng & Giải thích"** (`#explanation-panel`, `#sim-explanation`, `aria-live="polite"`) giải thích cơ chế vật lý đang quan sát và gợi ý thao tác khám phá cho từng mô phỏng.

### 1.4 Mô hình *Physarum polycephalum* 4 chế độ (`slime_mold`)
Mô phỏng nấm nhầy (lĩnh vực Sinh học, lưới toroidal `160 × 120`, bảng màu `copper`) tích hợp 4 chế độ hành vi trong cùng engine:
1. **`foraging` (Jones 2010)**: đa tác nhân 3 cảm biến, stigmergy, khuếch tán và phân rã trường vết; tự tổ chức mạng mạch nối các nguồn thức ăn.
2. **`maze` (Tero–Nakagaki)**: dòng Poiseuille `Q = (D/L)Δp`, bảo toàn Kirchhoff, cập nhật độ dẫn `dD/dt = |Q|^γ − μD` trên mê cung `48 × 32` sinh bằng DFS có braid; củng cố đường ngắn nhất và teo ngõ cụt.
3. **`streaming` (dòng chảy con thoi)**: mạng `16 × 12` (192 nút, 356 cạnh), nguồn áp actomyosin dao động, đồng bộ pha Kuramoto và thích nghi bán kính theo ứng suất cắt.
4. **`memory` (trí nhớ & quen hóa)**: quen hóa trước rào cản `repel` lặp lại, phục hồi tự phát và dự đoán nhịp kích thích đều (`Habituation`, `Anticipation`).

Cả 4 chế độ dùng chung 5 cấu hình mẫu (`foraging_network`, `chemotaxis`, `maze`, `shuttle`, `habituation`), thao tác chuột trái/phải để thả thức ăn/chất xua (trừ `maze` và `streaming`) và được kiểm chứng bằng bộ test hành vi riêng.

### 1.5 Nâng cấp giao diện studio
- **Phân tích & xuất dữ liệu**: đồ thị telemetry, **biểu đồ lịch sử chỉ số** (`#metric-history-panel`, `#metric-history-canvas`) kèm **xuất CSV lịch sử** (`#metric-history-csv-btn`), sao chép CSV chỉ số và ghi CSV theo thời gian.
- **Xuất PNG**: nút xuất ảnh PNG khung hình trên thanh công cụ (phím tắt `P`).
- **Chia sẻ liên kết**: nút chia sẻ (`#share-link-btn`) sao chép URL deep-link đầy đủ mã hóa mô phỏng, preset, tham số, seed, bảng màu và ngôn ngữ.
- **Bảng lệnh (command palette)**: mở bằng `Ctrl+K` hoặc nút `Lệnh`, tìm kiếm mô phỏng và thực thi hành động nhanh (xuất PNG, đổi ngôn ngữ/theme, chia sẻ liên kết, đặt lại, bật/tắt chỉ số).
- **Khám phá & lưu trữ**: tìm kiếm VI/EN (`/`), yêu thích (`S`), nhóm Gần đây, sổ thí nghiệm (tối đa 40 ảnh chụp, xuất/nhập `aether-notebook.json`), trạng thái URL hash, ngẫu nhiên hóa hạt giống/tham số, hộp thoại Trợ giúp (`?`) và cải thiện trợ năng (ARIA, skip link, quản lý focus).

### 1.6 CLI, HTTP server và PWA ngoại tuyến
- **`aether-cli`**: `list`, `meta`, `run`, `bench`, `bench-suite`, `convergence`, `report`, `check-all`, `validate`, `fuzz`, `gallery`, `render` (PPM P6), `metrics` (CSV/JSON).
- **`aether-server`**: HTTP/1.1 không phụ thuộc, mặc định `127.0.0.1:4173`, phục vụ `web/` cùng các endpoint `/health`, `/api/sims` và `/credit.json`.
- **PWA**: `web/manifest.webmanifest` và service worker `web/sw.js` (cache `aether-v25`, chiến lược network-first, bỏ qua `/credit.json`) cho phép sử dụng ngoại tuyến.

---

## 2. Tóm tắt kiểm chứng

Các bộ kiểm thử được tổ chức độc lập theo tầng:

- **Integration test Rust (`crates/aether-core/tests/`)** — **111** hàm `#[test]` trên **8** tệp:
  - `physics_validation.rs` (**80** test): bảo toàn năng lượng/norm/khối lượng/hạt cát, ổn định biên, bất biến và tính hữu hạn của trường/DrawList.
  - `convergence.rs` (**6** test): bậc hội tụ số (RK4, Velocity Verlet, FFT 1D/2D, hình số 8 N-body, bảo toàn norm lượng tử, Barnes–Hut).
  - `legacy_validation.rs` (**6** test) và `property_fuzz.rs` (**5** test): kiểm chứng bổ sung, tính duy nhất registry, fuzz tham số/con trỏ, áp preset, tính tất định và JSON chỉ số.
  - `slime_mold_behavior.rs` (**8** test) và `slime_mold_extra.rs` (**4** test): hành vi 4 chế độ *Physarum*, tương tác con trỏ và tính tất định.
  - `sim_invariants.rs` (**1** test) và `state_roundtrip.rs` (**1** test): bất biến và tuần hoàn trạng thái.
- **Unit test trong mã nguồn Rust**: các khối `#[cfg(test)]` trong `crates/aether-core/src/sims/*.rs` và `crates/aether-server/src/main.rs`.
- **Kiểm thử ESM (Node 22+) trong `tests/`** — **5** tệp: `wasm_abi.mjs` (C ABI WASM, giới hạn bộ đệm nháp 4096 byte, chạy toàn bộ mô phỏng và tạo lại view khi bộ nhớ phát triển), `i18n_check.mjs` và `i18n_logic.mjs` (độ phủ song ngữ, đủ 12 phím tắt), `static_ui_check.mjs` (UI/PWA/service worker) và `ui_e2e.mjs` (smoke-test trình duyệt qua `dev-browser`).
- **CLI & script**: `aether-cli validate` (20 khung 320×240), `check-all` (15 khung 480×360), `fuzz 8`, `convergence`, `bench-suite`; `tools/check-all.ps1` điều phối `cargo test --workspace` → `build-wasm.ps1` → `wasm_abi.mjs` → build release → (tùy chọn `-Ui`) `ui_e2e.mjs`. Lưu ý `tests/i18n_check.mjs` chạy riêng và repo không có cấu hình `.github/workflows`.

---

## 3. Hệ sinh thái tài liệu

Thư mục `docs/` hiện có **315 tệp** bao phủ cả tiếng Việt lẫn tiếng Anh:

- **Tài liệu gốc `docs/` (73 tệp)**: hướng dẫn và tham chiếu kỹ thuật như `huong-dan-vi.md`, `faq-vi.md`, `thuat-ngu-vi.md`, `phuong-phap-so-vi.md`, `khac-phuc-su-co-vi.md`, `architecture.md`, `physics.md`, `wasm-abi.md`, `cli.md`, `testing.md`, `performance.md`, `benchmarks.md`, `design.md`, `localization.md`, `data-formats.md`.
- **Tham chiếu từng mô phỏng**: `docs/sims-vi/` (**90** tệp) và `docs/sims-en/` (**90** tệp) — mỗi mô phỏng một bài kèm `README.md`.
- **Chuyên đề & học liệu**:
  - `docs/chuyen-sau/` (**10** tệp) — phân tích chuyên sâu theo chủ đề.
  - `docs/bai-tap-vi/` (**13** tệp) và `docs/exercises-en/` (**13** tệp) — bộ bài tập thực hành.
  - `docs/tutorials-vi/` (**10** tệp) và `docs/tutorials-en/` (**10** tệp) — hướng dẫn từng bước.
  - `docs/so-sanh/` (**5** tệp) và `docs/danh-muc-preset/` (**1** tệp) — bảng so sánh và danh mục cấu hình mẫu.
- **Giảng dạy & đánh giá**: `giao-an-giang-day-vi.md` / `teaching-guide.md`, `so-tay-thi-nghiem-vi.md` / `lab-workbook.md`, hai đề thi mẫu `de-thi-mau-vi.md` / `sample-exams.md`, lộ trình tự học 8 tuần `lo-trinh-hoc-tap-vi.md` / `curriculum.md`.
- Tổng hợp dự án và tiến trình: [tong-ket-du-an-vi.md](tong-ket-du-an-vi.md), [nhat-ky-phat-trien-vi.md](nhat-ky-phat-trien-vi.md), [../CHANGELOG.md](../CHANGELOG.md).

---

## 4. Nâng cấp & Bắt đầu nhanh

Yêu cầu: Rust toolchain (Cargo), target `wasm32-unknown-unknown`, Node 22+ (không cần `npm install` cho script kiểm tra) và PowerShell cho `tools/*.ps1`.

```powershell
# Chạy toàn bộ kiểm thử Rust
cargo test --workspace

# Build WASM và chép sang web/aether_core.wasm
powershell -NoProfile -File tools/build-wasm.ps1

# Kiểm tra C ABI WASM và độ phủ song ngữ
node tests/wasm_abi.mjs
node tests/i18n_check.mjs

# Build CLI và server bản release
cargo build --release -p aether-cli -p aether-server

# Khởi động studio cục bộ (cổng 4173, thư mục web/)
.\target\release\aether-server.exe 4173 web

# Chạy toàn bộ chuỗi kiểm tra (thêm -Ui để bật smoke-test giao diện)
powershell -NoProfile -File tools/check-all.ps1 -Ui
```

Sau khi khởi động server, mở `http://127.0.0.1:4173/` để sử dụng studio (khi nâng cấp, chạy lại `tools/build-wasm.ps1` và tải lại trang để làm mới WASM/service worker).

- [../README.vi.md](../README.vi.md) — tổng quan và danh mục đầy đủ 89 mô phỏng
- [huong-dan-vi.md](huong-dan-vi.md) / [user-guide.md](user-guide.md) — hướng dẫn sử dụng studio, phím tắt, CLI
- [testing.md](testing.md) · [architecture.md](architecture.md) — kiến trúc engine và quy trình kiểm thử
- [cli-server-guide.md](cli-server-guide.md) · [faq-vi.md](faq-vi.md) — CLI/server và câu hỏi thường gặp
