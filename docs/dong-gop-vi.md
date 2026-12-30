# Đóng góp cho Aether

Tài liệu đóng góp cho **Aether** — phòng thí nghiệm vật lý tính toán viết bằng Rust + WebAssembly — trong `d:\tools\random\aether`.

## 1. Cấu trúc kho mã

- `crates/aether-core/src/sims/` — lõi mô phỏng vật lý, mỗi mô phỏng là một module Rust kèm `#[cfg(test)]`.
- `crates/aether-core/tests/` — kiểm định tích hợp: `physics_validation.rs`, `convergence.rs`, `property_fuzz.rs`, `slime_mold_behavior.rs`.
- `crates/aether-wasm/` — lớp C-ABI xuất sang WebAssembly (`web/aether_core.wasm`).
- `crates/aether-server/`, `crates/aether-cli/` — HTTP server phục vụ `web/` và CLI bench/validate/fuzz.
- `web/` — giao diện tĩnh không cần build: `index.html`, `styles.css`, `app.js`, `i18n*.js`, `sw.js`.
- `tests/` — script kiểm tra Node 22+ ESM không phụ thuộc gói ngoài (`wasm_abi.mjs`, `i18n_check.mjs`, `static_ui_check.mjs`, `ui_e2e.mjs`).
- `tools/` — `build-wasm.ps1`, `check-all.ps1` (PowerShell 7).
- `docs/` — tài liệu kỹ thuật (xem mục 8).

## 2. Phong cách mã nguồn

- **Rust**: giữ code rõ ràng, tối ưu vòng lặp mô phỏng mà không hy sinh tính ổn định số học; tránh `unwrap()`/`expect()` trên đường chạy nóng; chỉ dùng `f64` khi cần độ chính xác, còn buffer trường/drawlist dùng `f32`.
- **JavaScript**: ESM thuần, không cài thêm package; giữ tương thích Node 22+ cho `tests/*.mjs` và trình duyệt cho `web/`.
- **Xử lý lỗi**: hàm công khai trả lỗi hoặc giá trị mặc định an toàn; không làm panic engine khi nhận tham số/pointer ngoài miền.
- **Định dạng & đặt tên**: bám nhất quán tên mô phỏng, khóa tham số, id preset hiện có để metadata và bản dịch khớp nhau.

## 3. Kiểm định vật lý

Mọi mô phỏng mới hoặc thay đổi mô hình vật lý phải có kiểm chứng số học:

1. **Chọn đúng nơi đặt test** (theo `docs/testing.md`):
   - Kiểm tra thuần/nhỏ: `#[cfg(test)] mod tests` trong file `.rs` của mô phỏng.
   - Bất biến xuyên mô phỏng (bảo toàn, chặn trên, đáp ứng định tính): `crates/aether-core/tests/physics_validation.rs`.
   - Nghiên cứu bậc hội tụ / kích thước bước: `convergence.rs`.
   - Bất biến toàn engine: `property_fuzz.rs` (tự chạy mọi mô phỏng từ `all_meta()`).
   - Hành vi đặc thù: file tích hợp riêng (ví dụ `slime_mold_behavior.rs`).
2. **Dùng API công khai**: `Sim::new(w, h, seed)` hoặc `AetherEngine::new()` + `create(id, w, h, seed)`, `apply_preset`, `set_param`, bước với `dt = 1.0 / 60.0`, rồi kiểm tra `metrics()`, accessor có kiểu và đầu ra `render`.
3. **Kiểm tra bảo toàn và ổn định**:
   - Năng lượng / chuẩn (`norm`) / khối lượng dye / hạt: kiểm tra độ trôi tương đối thay vì so khớp số thực tuyệt đối.
   - Biên và tính hữu hạn: mọi giá trị, metric JSON và drawlist phải hữu hạn (`is_finite()`, không `NaN`/`inf`).
   - Bất biến vật lý: `div B`, miền `p_c`, hiệu suất Carnot, v.v. tùy mô hình.
   - Bố cục drawlist: mỗi đoạn thẳng 8 `f32`, mỗi hình tròn 7 `f32`, màu trong `0.0..=1.0`.
4. **Ngân sách thời gian**: dùng độ phân giải nhỏ (`240x180` hoặc `160x120`) cho test smoke/thuộc tính; chỉ dùng `800x600` khi cần độ phân giải không gian. Một test tập trung một bất biến với thông điệp lỗi rõ ràng.

## 4. Yêu cầu tất định

- Mọi mô phỏng phải **tất định theo seed**: cùng seed + cùng chuỗi tham số/pointer phải cho kết quả và metrics giống nhau.
- Không dùng đồng hồ thời gian thực, `rand` không seed hoặc trạng thái toàn cục phụ thuộc môi trường bên trong bước mô phỏng.
- Test phải cố định seed (ví dụ `1337`), không đặt ngưỡng dựa trên thời gian chạy; kiểm tra tính bất biến thay vì thời gian wall-clock.
- `property_fuzz.rs` xác nhận: registry không trùng, mọi preset áp dụng được, mọi tham số hợp lệ và pointer fuzz cho buffer hữu hạn, metrics JSON hợp lệ.

## 5. Danh sách kiểm tra i18n

Aether mặc định tiếng Việt (`vi`), hỗ trợ `vi`/`en` trong `web/i18n.js` và `web/i18n_ui.js` (chi tiết ở `docs/localization.md`):

- Mỗi mô phỏng **bắt buộc** có mục trong `SIM_TRANSLATIONS` (`web/i18n_sims_1.js` … `web/i18n_sims_6.js` hoặc `SLIME_MOLD_I18N`), gồm đầy đủ:
  - `name_vi`, `category_vi`, `desc_vi` (không rỗng).
  - `explain_vi` (tối thiểu 100 ký tự) và `explain_en` (tối thiểu 50 ký tự), ngăn đoạn bằng `\n\n`.
  - `controls_vi` cho mọi control không phải `button`.
  - `options_vi` cho mọi control `select` và mọi option.
  - `presets_vi` cho mọi preset.
- Nếu thêm file `web/i18n_sims_N.js` mới: import trong `web/i18n.js`, gộp vào `SIM_TRANSLATIONS`, thêm vào `ASSETS` và tăng `CACHE` trong `web/sw.js`.
- Chuỗi UI dùng chung: khóa trong `UI_STRINGS.en` và `UI_STRINGS.vi` phải khớp nhau; mọi `data-i18n`, `data-i18n-title`, `data-i18n-aria` trong `web/index.html` phải tồn tại ở cả hai bảng.
- Kiểm tra: `node tests/i18n_check.mjs` (yêu cầu `>= 89` mô phỏng, các ID bắt buộc, độ dài `explain_*`, khớp khóa) và `node tests/static_ui_check.mjs`.

## 6. Ràng buộc giao diện chống slop

Theo `docs/visual-design.md` và được kiểm bởi `tests/static_ui_check.mjs`:

- **Không chữ dưới 11px** (mọi font-size tính toán phải `>= 11px`).
- **Không viền màu bên trái kiểu thẻ tab**; trạng thái chọn dùng viền đầy đủ + `--copper-wash`.
- **Không violet/lavender**; chỉ dùng copper, cyanotype, sage, terracotta và xám trung tính.
- **Không chữ gradient**, **không `backdrop-filter`/glass blur**; chỉ `.help-dialog` và `.toast` có đổ bóng.
- **Không lồng thẻ**; dùng `.panel-block` và `.block-title` phẳng trong cột phải.
- **Không emoji**; dùng SVG inline `stroke="currentColor"`, `stroke-width="1.8"`, 13–16px (kèm `aria-hidden="true"` khi có chữ).
- **Dùng token ngữ nghĩa** trong `:root` (không hardcode mã hex trong rule gốc); mỗi thành phần mới phải có override `html[data-theme="paper"]`.
- **Bo góc `var(--radius)` (2px)**, nút/panel tái dùng class sẵn có (`.preset-btn`, `.action-btn`, `.icon-btn`, …).
- **Tiếp cận**: mọi control tương tác có `:focus-visible` (2px solid `--copper`, offset 2px); vùng chạm 44px ở `max-width: 760px`; mọi animation/transition tôn trọng `prefers-reduced-motion: reduce`.

## 7. Rebuild WASM và kiểm tra ABI

- Sau **bất kỳ thay đổi Rust nào**, chạy `pwsh tools/build-wasm.ps1` để build `wasm32-unknown-unknown` và chép đè `web/aether_core.wasm`.
- Giữ nguyên hợp đồng C-ABI và bố cục bộ nhớ trong `docs/wasm-abi.md`: 26 export, scratch 4096 byte căn 16 byte, pixel buffer RGBA8, drawlist 8/7 `f32`, meta/metrics JSON.
- Trong JS, luôn gọi `*_ptr()`/`*_len()` trước khi tạo `Uint8Array`/`Float32Array` (bộ nhớ có thể tăng và làm mất view cũ).
- Kiểm tra WASM: `node tests/wasm_abi.mjs` (chạy mọi mô phỏng ở `640x480`, seed `1337`, 20 bước `dt = 1/60`, kiểm tra preset/params/pointer/render/metrics).
- Kiểm tra UI đầu-cuối (khi sửa `web/`): chạy `cargo run --release -p aether-server` rồi `node tests/ui_e2e.mjs` (cần `dev-browser`).

## 8. Cấu trúc tài liệu

- `docs/testing.md` — sơ đồ test suite, quy ước viết test, ngân sách runtime.
- `docs/visual-design.md` — token màu, kiểu chữ, bố cục, quy tắc giao diện chống slop.
- `docs/wasm-abi.md` — đặc tả C-ABI và bố cục bộ nhớ WASM.
- `docs/localization.md` — kiến trúc i18n và quy trình thêm chuỗi/bản dịch.
- `docs/benchmarks.md` — cờ CLI và phương pháp benchmark.
- `docs/dong-gop-vi.md` (bản này) và `docs/contributing.md` (bản tiếng Anh) — hướng dẫn đóng góp.
- Khi thay đổi ABI, hành vi UI, khóa i18n hoặc quy trình test, cập nhật tài liệu tương ứng trong cùng thay đổi.

## 9. Quy trình kiểm tra cục bộ

```powershell
pwsh tools/check-all.ps1          # cargo test -> build-wasm -> wasm_abi -> i18n_check
node tests/static_ui_check.mjs    # kiểm tra tĩnh DOM/hooks/i18n/sw.js/manifest
```

- `tools/check-all.ps1` chạy tuần tự `cargo test --workspace`, `tools/build-wasm.ps1`, `node tests/wasm_abi.mjs`, `node tests/i18n_check.mjs`, in `PASS`/`FAIL` từng bước và trả mã lỗi khác 0 nếu có bước thất bại.
- Khi lặp nhanh có thể chạy riêng: `cargo test -p aether-core --test physics_validation`.

## 10. Danh sách kiểm tra khi review

- [ ] Mô phỏng/thay đổi vật lý có unit test và `physics_validation` (bảo toàn, chuẩn/biên, hữu hạn) cùng test hội tụ nếu sửa tích phân.
- [ ] Kết quả tất định theo seed; không phụ thuộc thời gian thực; metrics JSON hợp lệ.
- [ ] Mọi mô phỏng có bản dịch VI + EN đầy đủ (`explain_vi`/`explain_en`, `controls_vi`, `options_vi`, `presets_vi`).
- [ ] Khóa `UI_STRINGS` cân đối `en`/`vi`; `data-i18n*` trong `index.html` và `sw.js` `ASSETS`/`CACHE` được cập nhật.
- [ ] UI tuân thủ `docs/visual-design.md`: font `>= 11px`, token màu, theme paper override, không viền trái, không blur/emoji, `:focus-visible`, `prefers-reduced-motion`.
- [ ] Đã rebuild `web/aether_core.wasm` sau thay đổi Rust; ABI khớp `docs/wasm-abi.md`.
- [ ] `pwsh tools/check-all.ps1`, `node tests/static_ui_check.mjs` (và `node tests/ui_e2e.mjs` nếu đổi UI) đều PASS.
- [ ] Tài liệu trong `docs/` được cập nhật khi thay đổi hành vi/ABI/quy ước; không để lại file tạm.
