# Lộ trình phát triển Aether (Hiện trạng & Đề xuất)

> **Lưu ý:** Phần 1 ghi nhận **hiện trạng đã triển khai** tại thời điểm soạn; phần 2–4 là **đề xuất lộ trình** (roadmap), không phải cam kết hay đặc tả đã triển khai. Hiện trạng mã nguồn: `aether-core` (Rust thuần không phụ thuộc ngoài) với **89 mô phỏng đã đăng ký (tất cả đã triển khai)** thuộc 22 lĩnh vực, `aether-wasm` (ABI C trên `wasm32-unknown-unknown`), `aether-cli`, `aether-server` và giao diện web ES module dùng Canvas2D song ngữ Việt/Anh.

## 1. Hiện trạng đã hoàn thành

- **89 mô phỏng vật lý:** phát triển từ 13 → 80 → 87 → 89 mô phỏng, gồm các bổ sung gần đây:
  - `maxwell_2d` — Maxwell FDTD 2D (TMz, lưới Yee 128×96).
  - `orbital_resonance` — Cộng hưởng quỹ đạo (bài toán 3 vật hạn chế).
  - `rayleigh_taylor` — Bất ổn định Rayleigh–Taylor (bản cài đặt đầy đủ Wave 35, lưới 96×64).
  - `izhikevich_network` — Mạng nơ-ron tăng vọt Izhikevich (bản cài đặt đầy đủ Wave 35, 100 nơ-ron).
  - `fpu_chain` — Chuỗi phi tuyến Fermi–Pasta–Ulam–Tsingou (128 khối lượng, lò xo bậc hai `α` và bậc bốn `β`).
  - `quantum_walk` — Bước đi lượng tử rời rạc (256 vị trí, đồng tiền `C(θ)` và dịch chuyển `S`).
- **Giao diện song ngữ Việt/Anh:** đầy đủ chuỗi giao diện và mô tả mô phỏng (`web/i18n*.js`), nút đổi ngôn ngữ ở thanh trên cùng, phím tắt `L`, tham số URL `?lang=vi|en`, lưu trong `localStorage` (`aether-lang`).
- **Giải thích hiện tượng:** bảng **"Hiện tượng & Giải thích"** cho từng mô phỏng (cơ chế vật lý, hiện tượng quan sát được và ý nghĩa chỉ số), có bản dịch Việt/Anh.
- **Mô phỏng nấm nhầy *Physarum polycephalum* 4 chế độ:** `slime_mold` (lưới 160×120 tuần hoàn) với `foraging` (kiếm ăn), `maze` (tìm đường mê cung Tero–Nakagaki), `streaming` (dòng chảy con thoi) và `memory` (habituation/dự đoán), 5 preset, tài liệu và phòng thí nghiệm song ngữ chuyên sâu (`docs/slime-mold*.md`, `docs/tutorials-*/slime_mold.md`, `docs/bai-tap-vi/slime_mold.md`, `docs/exercises-en/slime_mold.md`).
- **Phân tích & chia sẻ trong studio:**
  - **Biểu đồ lịch sử chỉ số + xuất CSV** (`metric-history-canvas`, `metric-history-csv-btn`).
  - Xuất PNG khung hình, CSV telemetry, CSV ghi lại theo thời gian và sao chép CSV chỉ số.
  - **Chia sẻ URL deep-link** kèm trạng thái hash (mô phỏng, preset, tham số, seed, bảng màu, ngôn ngữ).
  - **Command palette (bảng lệnh nhanh)** để chuyển mô phỏng/thực hiện thao tác bằng bàn phím.
- **Tài liệu, hướng dẫn và bài tập toàn diện (song ngữ):**
  - Hướng dẫn theo chủ đề: `docs/tutorials-vi/` và `docs/tutorials-en/` (9 chuyên đề: thiên văn, sinh học/emergent, hỗn loạn, trường/quang học, chất lưu, vật liệu/thống kê, cơ học, lượng tử/sóng, nấm nhầy).
  - Bài tập: `docs/bai-tap-vi/` (12 bộ) và `docs/exercises-en/` (12 bộ).
  - Tài liệu từng mô phỏng: `docs/sims-vi/` và `docs/sims-en/`; chuyên sâu: `docs/chuyen-sau/`; so sánh: `docs/so-sanh/`.
  - Khác: `curriculum.md`, `giao-an-giang-day-vi.md`, `teaching-guide.md`, `faq.md`/`faq-vi.md`, `glossary.md`/`thuat-ngu-vi.md`, `cheatsheet.md`/`cheatsheet-vi.md`, `code-tour.md`/`code-tour-vi.md`, `wasm-internals.md`/`wasm-internals-vi.md`, `cli.md`, `data-formats.md`, `testing.md`, `numerical-methods.md`/`phuong-phap-so-vi.md`, `physics-catalog.md`/`danh-muc-vat-ly-vi.md`, `references.md`/`tai-lieu-tham-khao.md`, `benchmark-report(-vi).md`.
- **Server & kiểm thử:** `aether-server` phục vụ `web/`, `/credit.json`, `GET /api/sims`, `GET /health`; bộ kiểm thử Rust, `tests/wasm_abi.mjs`, `tests/ui_e2e.mjs` và `tools/check-all.ps1`.
- **Nhất quán tài liệu:** README, README.vi, CHANGELOG, danh mục vật lý và kiến trúc đều thống nhất **89 mô phỏng đã triển khai**.

## 2. Bước tiếp theo (Đề xuất)

### 2.1. Thêm mô phỏng vật lý mới (đề xuất)
- **Thuỷ động 3D:** Lattice Boltzmann D3Q19 hoặc Euler 3D lưới nhỏ (`24³`–`32³`), hiển thị lát cắt hoặc chiếu thể tích; giữ tương thích `render_field` hoặc bổ sung chế độ render đa lát cắt.
- **Thuỷ động tương đối (SRHD):** bộ giải Euler tương đối tính 1D/2D (thông lượng HLLC, hệ số Lorentz, preset shock tube tương đối) theo phong cách finite-volume của `shock_tube`.
- **MHD/plasma nâng cao:** biến thể MHD nén được hoặc Hall MHD, lưới độ phân giải cao hơn, chẩn đoán làm sạch phân kỳ và thêm preset dựa trên `mhd`/`maxwell_2d`.
- **Ứng viên khác:** Navier–Stokes nén được, lattice Boltzmann đa pha, N-body có áp suất bức xạ, thêm mô phỏng sinh học/lượng tử/thần kinh — chỉ khi tái sử dụng các nguyên hàm `math`/`engine` hiện có, không thêm crate ngoài.

### 2.2. Tối ưu cảm ứng di động (đề xuất)
- Kích thước canvas thích ứng và xử lý device-pixel-ratio cho điện thoại/máy tính bảng (dọc và ngang), thanh điều khiển dạng ngăn kéo thu gọn để canvas luôn hiển thị.
- Cử chỉ cảm ứng ánh xạ vào hợp đồng con trỏ hiện có: kéo một ngón để vẽ/bơm hạt, chụm hai ngón để thu phóng (`nbody`, `fractal`, `raymarch3d`, `blackhole`), vùng chạm lớn hơn cho slider, preset và danh sách mô phỏng.
- Tôn trọng vùng an toàn (safe-area insets), chặn zoom nhấp đúp trên nút điều khiển, đảm bảo command palette và lớp phủ dùng tốt trên màn hình hẹp, giữ `prefers-reduced-motion`.

### 2.3. Thử nghiệm GPU / WASM SIMD (đề xuất)
- **WASM SIMD128:** thử nghiệm cờ `-C target-feature=+simd128` cho các vòng lặp lưới nặng (`fluid` LBM, reaction–diffusion, `mhd`, `maxwell_2d`, Schrödinger/GPE) kèm phát hiện tính năng lúc chạy và fallback vô hướng; đo bằng `aether-cli bench-suite`, kiểm soát kích thước WASM và tăng bộ nhớ.
- **WebGPU:** giữ đường CPU/WASM làm chuẩn, thêm backend WebGPU tuỳ chọn cho mô phỏng trường nặng với phát hiện khả năng và tự động fallback; cần shader tính toán WGSL, đọc lại bộ đệm dùng chung và ngưỡng hiệu năng rõ ràng; bắt đầu với một mô phỏng trường đại diện rồi mới mở rộng.
- **Web Worker:** chuyển vòng `step` của mô phỏng nặng sang worker nếu an toàn, truyền dữ liệu qua structured clone hoặc SharedArrayBuffer, giữ seed xác định.

### 2.4. Studio, bản địa hoá và trợ năng (đề xuất)
- Bổ sung mô tả/chú giải bản địa hoá cho **mọi** `ParamSpec` và khoá chỉ số (không chỉ mô tả mô phỏng, preset và bảng hiện tượng), kèm kiểm tra độ phủ bản dịch trong test để phát hiện khoá thiếu sớm.
- Thêm ngôn ngữ giao diện/mô phỏng ngoài cặp `vi`/`en` (dự kiến bắt đầu với một ngôn ngữ như `ja`, `fr` hoặc `zh`) để kiểm chứng cách chia khối `i18n*.js` và `SIM_TRANSLATIONS_1..6`.
- Kiểm tra trợ năng: điều hướng bàn phím và thứ tự focus, vùng ARIA live cho telemetry, giảm chuyển động, kiểm tra tương phản cả hai theme và nhãn trình đọc màn hình cho điều khiển canvas.
- Hiệu năng: giới hạn độ phân giải nội bộ theo mô phỏng (đã ghi trong `docs/performance.md`), tái sử dụng mảng có kiểu, giới hạn tần suất cập nhật DOM cho metrics/telemetry.

### 2.5. Nâng cấp nấm nhầy và xuất media (đề xuất)
Theo `docs/slime-mold-math-notes.md`:
- **Tiêu thụ dinh dưỡng/cân bằng năng lượng:** cho `food` suy giảm khi tác nhân/mạng mạch tiêu thụ, thêm chi phí bảo trì chuyển hoá để khép vòng năng lượng kiếm ăn.
- **Bước thời gian thích nghi `dt`:** thay chặn `scale` cố định bằng cập nhật bán ẩn/chia bước cho `D_e` và `φ_i`, thêm kiểm tra phần dư SOR cho bộ giải `maze`/`streaming`.
- **Trình vẽ mê cung tương tác:** cho phép vẽ tường, di chuyển nguồn/đích và đặt lại độ dẫn trong chế độ `maze`, kết hợp seed xác định.
- **Mạng mạch 3D:** đồ thị/voxel 3D thô cho `maze`/`streaming` với hiển thị lát cắt hoặc chiếu — thăm dò vì gây áp lực lên đường trường 2D.
- **Xuất video/GIF:** ghi khung hình phía trình duyệt (WebM qua MediaRecorder nếu hỗ trợ) và/hoặc xuất chuỗi frame từ CLI rồi mã hoá ngoài; giữ nguyên xuất PNG/CSV xác định như hiện tại.

### 2.6. API server và độ phủ kiểm thử (đề xuất)
- **API chạy hàng loạt:** mở rộng `aether-server` (hoặc binary đồng hành) với API JSON xếp hàng chạy headless, quét tham số và báo cáo preset dùng trực tiếp `aether-core`; giữ không phụ thuộc ngoài hoặc có lý do rõ ràng, cần giới hạn công việc, timeout và mặc định chỉ localhost.
- **Mở rộng kiểm thử:** thêm test bất biến Rust (bảo toàn năng lượng/khối lượng, xác định theo seed, smoke test preset) cho các mô phỏng mới; mở rộng `tests/wasm_abi.mjs` và `tests/ui_e2e.mjs` (xuất dữ liệu, đổi ngôn ngữ, command palette, URL deep-link, CSV lịch sử chỉ số, viewport nhỏ).

## 3. Thứ tự ưu tiên đề xuất

| Ưu tiên | Hạng mục | Lý do |
| --- | --- | --- |
| 1 | Tối ưu cảm ứng di động + kiểm tra trợ năng | Cải thiện trực tiếp trải nghiệm trên điện thoại/máy tính bảng |
| 2 | Thử nghiệm WASM SIMD128 + đo hiệu năng | Lợi ích cao, rủi ro kiến trúc thấp |
| 3 | Thêm mô phỏng vật lý (SRHD, fluid 3D, MHD sâu hơn) | Mở rộng chiều sâu khoa học trên engine hiện có |
| 4 | Nấm nhầy: dinh dưỡng/dt thích nghi + vẽ mê cung | Tận dụng nền 4 chế độ đã có |
| 5 | WebGPU, Web Worker, xuất video, API hàng loạt | Chi phí kỹ thuật cao, cần đo hiệu năng trước |

## 4. Ghi chú phạm vi

Các mục trong phần 2 là **đề xuất** để thảo luận và ưu tiên hoá; chưa có mục nào được xác nhận lên kế hoạch triển khai. Mỗi hạng mục khi bắt đầu nên có tài liệu thiết kế ngắn, tiêu chí nghiệm thu (kiểm tra bảo toàn, xác định theo seed, hiệu năng trên WASM) và cập nhật tài liệu tiếng Việt tương ứng.
