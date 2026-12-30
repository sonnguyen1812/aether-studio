# Nhật ký phát triển Aether (tiếng Việt)

Tài liệu này ghi lại hành trình phát triển của **Aether** — studio vật lý tính toán viết bằng Rust và WebAssembly — theo dạng kể chuyện có hệ thống, dựa trên các giai đoạn (Phase) và đợt bổ sung (Wave) được ghi nhận trong `CHANGELOG.md`, `README.vi.md`, `docs/lich-su-phien-ban-vi.md`, `docs/roadmap.md` và `docs/simulations.md`.

> Lưu ý về mốc thời gian: `CHANGELOG.md` và các tài liệu hiện có của workspace `0.1.0` (`Initial workspace`) **không ghi ngày phát hành hay hash commit cụ thể**. Vì vậy nhật ký này chỉ tổng hợp theo đúng trình tự Phase/Wave và trạng thái mã nguồn, không suy diễn hay thêm mốc thời gian ngoài tài liệu.

---

## 1. Khởi đầu: lõi Rust không phụ thuộc crate ngoài và studio Canvas2D

Aether bắt đầu từ một lựa chọn kỹ thuật nghiêm khắc: **không phụ thuộc bất kỳ crate bên ngoài nào** trong toàn bộ engine, CLI, HTTP server lẫn phía trình duyệt.

- **Phase 1 — Engine lõi và toán học (`crates/aether-core`)**:
  - Xây dựng engine mô phỏng bằng **safe Rust thuần**, định nghĩa trait `Simulation`, metadata `SimMeta`, `ParamSpec`, `PresetSpec` và hợp đồng đầu vào con trỏ (`Down`, `Move`, `Up`, `Wheel`).
  - Trang bị nền tảng toán học dùng chung: `Vec2`, `Vec3`, `Rng` có hạt giống, bộ tích phân `rk4_step`, `velocity_verlet_step`, leapfrog symplectic, FFT radix-2 1D/2D (`fft1d`, `fft2d`), value noise và fBm.
  - Thiết kế `DrawList` (bộ đệm hình học `f32` phẳng cho đoạn thẳng và hình tròn), facade `AetherEngine` cùng bộ tuần tự hóa JSON cho metadata và chỉ số đo lường.
  - Định nghĩa 12 bảng màu khoa học (`viridis`, `inferno`, `plasma`, `magma`, `turbo`, `coolwarm`, `ocean`, `fire`, `neon`, `copper`, `cyanotype`, `grayscale`) và hai chế độ kết xuất song song: trường RGBA (`render_field`) hoặc nguyên thủy DrawList (`render_drawlist`).
- **Phase 3 — WebAssembly, CLI gốc và server**:
  - `crates/aether-wasm` (`cdylib` cho `wasm32-unknown-unknown`) phơi một C ABI viết tay, **không dùng `wasm-bindgen`**, cho phép JavaScript đọc trực tiếp bộ nhớ tuyến tính WASM (zero-copy) cho pixel RGBA, segment/circle, màu nền, metadata JSON, metrics JSON và bộ đệm nháp chuỗi căn lề 4096 byte.
  - `crates/aether-cli` ra đời với các lệnh `list`, `meta`, `run`, `bench`, `report`, `validate`, `fuzz`, `render` (xuất ảnh P6 PPM), sau đó bổ sung `convergence`, `bench-suite`, `gallery`, `check-all`, `info` và `metrics`.
  - `crates/aether-server` là HTTP/1.1 server tự viết không crate ngoài, phục vụ `web/`, `/credit.json`, cùng các API cơ bản `GET /api/sims` và `GET /health`.
  - Các script PowerShell `tools/build-wasm.ps1`, `tools/check-all.ps1`, `tools/credit_watch.ps1` tự động hóa quy trình build và kiểm tra.
- **Phase 4 — Studio trình duyệt ES module thuần (`web/`)**:
  - Xây dựng `index.html`, `app.js`, `styles.css` dùng Canvas2D cho cả trường RGBA lẫn DrawList, giao diện tối **"Oxidized Copper & Cyanotype"** với font tự lưu trữ Newsreader và IBM Plex.
  - Bổ sung theme sáng **Archive Paper** (`data-theme="paper"`, khóa `localStorage` `aether-theme`), bảng **Sổ thí nghiệm (Lab Notebook)** lưu tối đa 40 ảnh chụp (`aether-notebook-v1`), cache ngoại tuyến PWA qua `web/sw.js`, cùng các quy tắc trợ năng và thiết kế tiết chế.

---

## 2. Mở rộng danh mục từ 13 lên 89 mô phỏng

Từ 13 mô phỏng đầu tiên (`nbody`, `fluid`, `wave`, `pendulum`, `lorenz`, `reaction`, `plasma`, `fractal`, `quantum`, `ising`, `sandpile`, `cloth`, `boids`), danh mục mở rộng dần lên 32 mô phỏng và đăng ký thêm 5 placeholder (`chaos_map`, `em_wave`, `soliton`, `vortex`, `wildfire`) — tổng 37 ID — trước khi bước vào chuỗi Wave tăng tốc:

- **Wave 10–11 (41 → 45)**: hoàn tất các placeholder (`soliton`, `em_wave`, `chaos_map`, `vortex`, `wildfire`) và bổ sung `hydrogen`, `brownian`, `crystal_growth`, `seismic`, `rigid_body`, `percolation`, `gpe`, `elastic_beam`.
- **Wave 12–13 (49)**: thêm và kiểm chứng vật lý `magnetic_pendulum`, `spin_wave`, `mhd`, `fourier_optics` bằng test đơn vị và test vật lý (bắt hạt nam châm, tiến động Larmor/bảo toàn norm, MHD không phân kỳ, tỉ lệ vân nhiễu xạ).
- **Wave 14–18 (53 → 57 → 61 → 65 → 69)**: mở rộng liên tục với `molecular_dynamics`, `plasma_pic`, `quasicrystal`, `airfoil`; `shock_tube`, `heat_flow`, `stochastic_resonance`, `grav_wave`; `cahn_hilliard`, `sine_gordon`, `bloch`, `ocean_wave`; `porous_flow`, `heat_engine`, `relativity`; `spiral_galaxy`, `phyllotaxis`, `phonon_lattice`, `precession`.
- **Wave 21–24 (72 → 76 → 80 → 83)**: bổ sung `double_pendulum`, `bz_reaction`, `kelvin_helmholtz`; `turing`, `hopfield`, `rayleigh_benard`, `ising_3d`; `lotka_volterra`, `chua_circuit`, `coupled_pendulums`, `izhikevich_network`; `three_body`, `fitzhugh_nagumo`, `mandelbulb`.
- **Wave 29–30 (85 → 87)**: thêm `rossler_attractor`, `rayleigh_taylor`, `maxwell_2d` và `orbital_resonance`.
- **Wave 35 (89)**: hoàn thiện bản cài đặt đầy đủ của `rayleigh_taylor` (xoáy–tỷ trọng 96×64) và `izhikevich_network` (100 nơ-ron), đồng thời thêm `fpu_chain` (chuỗi phi tuyến FPU 128 khối lượng) và `quantum_walk` (bước đi lượng tử rời rạc 256 ô) — đạt **89 mô phỏng đã đăng ký, tất cả đều đã triển khai** trên 22 lĩnh vực.

Song song với việc tăng số lượng, chất lượng vật lý và hiệu năng từng mô phỏng cũng được chuyên biệt hóa: Barnes-Hut quadtree kết hợp leapfrog cho `nbody`; LBM D2Q9 cho `fluid`; split-step Fourier trên lưới cố định 128×128 cho `quantum`; spatial hash grid cho `sph`; lưới nội bộ cố định/giới hạn cho `physarum`, `lenia`, `reaction`, `electrostatic`, `celauto`, `blackhole`, `raymarch3d`; và chia bước con theo CFL cho `wave`.

---

## 3. Bản địa hóa song ngữ Việt–Anh và bảng giải thích hiện tượng

Một bước ngoặt về trải nghiệm người dùng là đưa **tiếng Việt trở thành ngôn ngữ mặc định (`vi`)** và xây dựng hệ thống song ngữ VI/EN hoàn chỉnh (Wave 19, Wave 21, Wave 32–34):

- Giao diện cung cấp nút đổi ngôn ngữ trên thanh trên cùng, phím tắt `L`, tham số URL `?lang=vi|en`, lưu lựa chọn trong `localStorage` (`aether-lang`) và cập nhật `document.documentElement.lang`.
- Dữ liệu dịch được chia mô-đun gọn gàng trong `web/i18n.js`, `web/i18n_ui.js` (`UI_STRINGS`) và `web/i18n_sims_1.js` … `i18n_sims_6.js`, mỗi mô phỏng có đủ tên, lĩnh vực, mô tả, giải thích hiện tượng (`explain_vi`/`explain_en`), nhãn điều khiển, tùy chọn và preset bằng cả hai ngôn ngữ.
- Bổ sung panel **"Hiện tượng & Giải thích"** (`#explanation-panel`, `#sim-explanation`, `aria-live="polite"`): giải thích cơ chế vật lý của hiện tượng đang quan sát và gợi ý thao tác khám phá cho từng mô phỏng, cập nhật theo mô phỏng và ngôn ngữ đang chọn.
- Wave 21 ra mắt `README.vi.md`; các tài liệu chuyên sâu về bản địa hóa (`docs/localization.md`, `docs/i18n-vi.md`) và kiểm thử độ phủ dịch (`tests/i18n_check.mjs`) đi kèm.

---

## 4. Mô hình *Physarum polycephalum* bốn chế độ (`slime_mold`)

Wave 19 giới thiệu mô phỏng `slime_mold` (lĩnh vực Sinh học) trên lưới toroidal `160 × 120`, bảng màu `copper`, với ba trường `trail`, `food`, `repel` và bốn chế độ hành vi được mô hình hóa chính xác theo từng cơ chế khoa học:

1. **`foraging` — Mạng kiếm ăn (Jones 2010)**: đàn tác nhân cảm nhận ba điểm phía trước theo `sensor_angle_deg` và `sensor_offset`, bẻ hướng theo `turn_angle_deg`, tiết chất dẫn dụ (stigmergy); trường vết khuếch tán và phân rã tự tổ chức thành mạng mạch nối các nguồn thức ăn.
2. **`maze` — Giải mê cung (Tero–Nakagaki)**: mạng dòng thích nghi theo quan hệ Poiseuille `Q = (D/L)Δp` và bảo toàn Kirchhoff, độ dẫn cập nhật `dD/dt = |Q|^γ − μD`; mê cung `48 × 32` sinh bằng DFS có braid với nguồn `(1,1)` và điểm hút `(45,29)`, đường ngắn nhất được củng cố còn ngõ cụt teo dần.
3. **`streaming` — Dòng chảy con thoi**: mạng `16 × 12` (192 nút, 356 cạnh), nguồn áp dao động kiểu actomyosin, đồng bộ pha Kuramoto giữa các đoạn mạch và thích nghi bán kính theo ứng suất cắt.
4. **`memory` — Trí nhớ & quen hóa**: tái hiện quá trình quen hóa với rào cản `repel` lặp lại, phục hồi tự phát khi ngừng kích thích và dự đoán nhịp kích thích đều theo `stimulus_period`.

Mô phỏng đi kèm 5 preset (`foraging_network`, `chemotaxis`, `maze`, `shuttle`, `habituation`), tương tác chuột trái/phải để thả thức ăn/chất xua, và bộ chỉ số phong phú (`Trail Mass`, `Food Reached`, `Active Veins`, `Path Length`, `Mean Flow`, `Sync Order`, `Habituation`, `Anticipation`, `Mode`, `Steps`). Tài liệu song ngữ chuyên biệt được mở rộng qua `docs/slime-mold.md` + `docs/slime-mold-vi.md`, bộ phòng thí nghiệm `slime-mold-lab*.md`, FAQ `slime-mold-faq*.md` và ghi chú toán học `slime-mold-math-notes.md`.

---

## 5. Tính năng studio: phân tích chỉ số, chia sẻ và bảng lệnh

Sang Wave 36 và giai đoạn hoàn thiện, studio bổ sung loạt công cụ phân tích và điều hướng giúp biến Aether từ trình xem mô phỏng thành môi trường khảo sát thực thụ:

- **Biểu đồ lịch sử chỉ số (`#metric-history-panel`, `metric-history-canvas`)** kèm nút **xuất CSV lịch sử chỉ số (`#metric-history-csv-btn`)**, sao chép CSV chỉ số, ghi lại CSV telemetry theo thời gian và **xuất PNG** khung hình xác định.
- **Chia sẻ liên kết URL deep-link (`#share-link-btn`, `buildShareUrl`)**: sao chép URL đầy đủ mã hóa mô phỏng, preset, tham số, seed, bảng màu và ngôn ngữ qua hash/query.
- **Bảng lệnh (command palette)** mở bằng `Ctrl+K` hoặc nút `Lệnh`, cho phép tìm kiếm mô phỏng và thực thi thao tác nhanh.
- **Khám phá và thao tác**: ô tìm kiếm hỗ trợ cả tiếng Việt lẫn tiếng Anh (`/`), đánh dấu yêu thích (`S`), nhóm Gần đây, trạng thái URL hash, ngẫu nhiên hóa seed/tham số, phím tắt `Space`, `R`, `.`, `F`, `T`, `1`–`9`, `[`/`]`, `P`, `L`, `?`, `Esc`, cùng sổ thí nghiệm và hộp thoại Trợ giúp.

---

## 6. Kỷ luật kiểm chứng, hiệu năng và kiểm thử

Điểm đặc trưng của Aether là không dừng ở giao diện mà duy trì nhiều tầng kiểm chứng độc lập:

- **Kiểm thử Rust (`cargo test --workspace`)**: unit và integration test kiểm tra bất biến vật lý, bảo toàn năng lượng/khối lượng/norm, tính xác định, preset và kết xuất trên các mô phỏng.
- **`tests/wasm_abi.mjs` (Node 22+ ESM)**: xác minh độc lập C ABI của `web/aether_core.wasm`, giới hạn bộ đệm nháp 4096 byte, metadata, gọi tham số/preset/con trỏ, bộ đệm trường và DrawList, JSON chỉ số, và việc tạo lại typed-array view khi bộ nhớ WASM phát triển.
- **`tests/i18n_check.mjs`**: kiểm tra độ phủ bản địa hóa (tối thiểu 83 mô phỏng cùng các ID bắt buộc, độ dài tối thiểu của `explain_vi`/`explain_en`, nhãn điều khiển/preset/tùy chọn, đồng khóa `UI_STRINGS` en/vi và đủ 12 phím tắt).
- **`tests/ui_e2e.mjs`**: smoke-test trình duyệt chạy với `aether-server` ở `http://127.0.0.1:4173/`, kiểm tra khởi động, danh sách mô phỏng, điều khiển, chuyển ngôn ngữ và lỗi console.
- **Bộ công cụ CLI và script**: `aether-cli validate` (20 khung 320×240), `check-all` (15 khung 480×360), `fuzz 8`, `convergence` (bậc RK4/Verlet, co giãn FFT, trôi năng lượng hình số 8), `bench-suite` (min/median/mean msPerStep, renderMs, kích thước bộ đệm), `report`, `gallery`, và script tổng hợp `tools/check-all.ps1` (`-Ui`, `-SkipRelease`).

---

## 7. Hệ sinh thái tài liệu song ngữ toàn diện

Wave 37–38 đánh dấu sự trưởng thành về tài liệu, với hệ sinh thái tiếng Việt và tiếng Anh song hành:

- **Học và khám phá**: `docs/huong-dan-vi.md` / `docs/user-guide.md`, bộ hướng dẫn chuyên đề `docs/tutorials-vi/` và `docs/tutorials-en/` (9 chuyên đề + README), bộ bài tập `docs/bai-tap-vi/` và `docs/exercises-en/` (12 bộ), tham chiếu đủ 89 mô phỏng trong `docs/sims-vi/` và `docs/sims-en/`, chuyên đề sâu `docs/chuyen-sau/`, so sánh `docs/so-sanh/`, cùng `docs/experiments-vi.md` / `docs/experiments.md`, `docs/simulations.md`, `docs/simulations-extended.md`, `docs/faq-vi.md` / `docs/faq.md`, `docs/thuat-ngu-vi.md` / `docs/glossary.md`, `docs/cheatsheet-vi.md` / `docs/cheatsheet.md` và danh mục tham khảo `docs/tai-lieu-tham-khao.md` / `docs/references.md`.
- **Giảng dạy và đánh giá**: `docs/giao-an-giang-day-vi.md` / `docs/teaching-guide.md`, `docs/so-tay-thi-nghiem-vi.md` / `docs/lab-workbook.md`, hai đề thi mẫu `docs/de-thi-mau-vi.md` / `docs/sample-exams.md`, lộ trình tự học 8 tuần `docs/lo-trinh-hoc-tap-vi.md` / `docs/curriculum.md`.
- **Kỹ thuật và tra cứu**: `docs/architecture.md`, `docs/physics.md`, `docs/performance.md`, `docs/benchmarks.md` và `docs/benchmark-report(-vi).md`, `docs/testing.md`, `docs/numerical-methods.md` / `docs/phuong-phap-so-vi.md`, `docs/wasm-internals*.md` / `docs/wasm-abi.md`, `docs/code-tour*.md`, `docs/cli.md` / `docs/cli-server-guide.md`, `docs/data-formats.md`, `docs/design.md` / `docs/visual-design.md`, `docs/localization.md` / `docs/i18n-vi.md`, `docs/physics-catalog.md` / `docs/danh-muc-vat-ly-vi.md`, `docs/khac-phuc-su-co-vi.md`, `docs/contributing.md` / `docs/dong-gop-vi.md`.
- **Đồng bộ tài liệu (doc drift reconciliation)**: số lượng **89 mô phỏng** được thống nhất xuyên suốt `README.md`, `README.vi.md`, `CHANGELOG.md`, `docs/physics-catalog.md`, `docs/architecture.md` và `docs/roadmap.md`.

---

## 8. Nhìn về phía trước

`docs/roadmap.md` ghi rõ các mục trong phần đề xuất chỉ mang tính ứng viên, chưa được lên lịch hay cam kết. Những hướng tiềm năng gồm: tối ưu cảm ứng di động và kiểm toán trợ năng, thử nghiệm WASM SIMD128 cho vòng lặp lưới nặng, WebGPU/Web Workers cho mô phỏng trường lớn, mở rộng vật lý (chất lưu 3D, thủy động lực tương đối hẹp SRHD, mở rộng MHD), cải tiến nấm nhầy (tiêu thụ dinh dưỡng, bước thời gian thích nghi, trình chỉnh sửa mê cung, xuất video/GIF), cùng API chạy hàng loạt và mở rộng bộ kiểm thử.

Từ một engine Rust tối giản không phụ thuộc bên ngoài, Aether đã phát triển thành một studio vật lý tính toán hoàn chỉnh: **89 mô phỏng** chạy WebAssembly trong trình duyệt, giao diện song ngữ Việt–Anh với giải thích hiện tượng, mô hình *Physarum polycephalum* 4 chế độ, bộ công cụ phân tích/chia sẻ hiện đại, CLI và server không phụ thuộc crate ngoài, bộ kiểm thử nhiều tầng và hệ sinh thái tài liệu giáo dục–kỹ thuật song ngữ toàn diện.
