# Lịch sử phát triển Aether (tiếng Việt)

Aether là studio vật lý tính toán (computational physics studio) viết bằng Rust và WebAssembly, đi kèm CLI gốc và HTTP server không phụ thuộc crate ngoài. Toàn bộ lịch sử hiện được ghi trong `CHANGELOG.md` thuộc phiên bản workspace `0.1.0` (`Initial workspace`), phân theo Phase và Wave. `CHANGELOG.md` **không ghi ngày phát hành hay mốc thời gian cụ thể**, vì vậy tài liệu này chỉ tóm tắt theo đúng các phase/wave được ghi nhận, không suy diễn hay bịa thêm mốc thời gian.

## 1. Khởi tạo engine Rust + WebAssembly + giao diện

### Phase 1 — Engine lõi và toán học

- Tạo `crates/aether-core`: engine mô phỏng viết bằng Rust an toàn (safe Rust), không phụ thuộc crate ngoài.
- Bổ sung các nguyên hàm toán học: `Vec2`, `Vec3`, `Rng` có hạt giống, `rk4_step`, `velocity_verlet_step`, tích phân leapfrog đối xứng (symplectic), FFT radix-2 1D/2D (`fft1d`, `fft2d`), value noise và fBm.
- Định nghĩa trait `Simulation`, `SimMeta`, `ParamSpec`, `PresetSpec` và hợp đồng đầu vào con trỏ (`Down`, `Move`, `Up`, `Wheel`).
- Thêm `DrawList` (buffer hình học `f32` phẳng cho đoạn thẳng và hình tròn), facade `AetherEngine` và bộ tuần tự hóa JSON cho metadata/metrics.
- Cung cấp 12 bảng màu khoa học (`viridis`, `inferno`, `plasma`, `magma`, `turbo`, `coolwarm`, `ocean`, `fire`, `neon`, `copper`, `cyanotype`, `grayscale`) và hai chế độ render: trường RGBA (`render_field`) và nguyên thủy DrawList (`render_drawlist`).

### Phase 3 — WebAssembly, CLI gốc và server

- Thêm `crates/aether-wasm` (`cdylib`) cho target `wasm32-unknown-unknown`, dùng C ABI viết tay, không dùng `wasm-bindgen`.
- Ghi trực tiếp vào bộ nhớ tuyến tính của WASM (zero-copy) cho pixel RGBA, segment/circle của DrawList, màu nền, metadata JSON, metrics JSON, cùng scratch buffer 4096 byte căn lề cho chuỗi.
- Thêm `crates/aether-cli` với `list`, `meta`, `run`, `bench`, `report`, `validate`, `fuzz`, `render` (xuất ảnh P6 PPM cho mô phỏng dạng trường).
- Thêm `crates/aether-server`: HTTP/1.1 server tự viết phục vụ thư mục `web/` và `/credit.json`.
- Bổ sung bộ công cụ CLI (`convergence`, `bench-suite`, `gallery`, `check-all`) và các script PowerShell `tools/build-wasm.ps1`, `tools/check-all.ps1`, `tools/credit_watch.ps1`.

### Phase 4 — Studio trình duyệt và giao diện

- Xây dựng studio ES module thuần trong `web/` (`index.html`, `app.js`, `styles.css`), render bằng Canvas2D cho cả trường RGBA lẫn DrawList.
- Áp dụng giao diện công cụ tối "Oxidized Copper & Cyanotype" với font tự host Newsreader và IBM Plex; thêm theme sáng Archive Paper (`data-theme="paper"`), nút chuyển theme lưu trong `localStorage` (`aether-theme`) và biểu đồ telemetry thích ứng theme.
- Bổ sung điều khiển, preset, metrics trực tiếp, đồ thị telemetry, trạng thái trên URL hash, phím tắt bàn phím, toàn màn hình, random seed/tham số và xuất PNG/CSV.
- Thêm bảng Lab Notebook để lưu, khôi phục, xóa và xuất ảnh chụp mô phỏng trong `localStorage` (`aether-notebook-v1`).
- Thêm bộ nhớ đệm ngoại tuyến PWA qua `web/sw.js` (cache `aether-v3`) cho app shell, WASM, font, icon và bỏ qua `/credit.json`.
- Áp dụng quy tắc trợ năng và thiết kế tiết chế: vai trò/nhãn ngữ nghĩa, trạng thái focus, hỗ trợ giảm chuyển động, đường viền mảnh và bố cục gọn.

### Phase 5 — Kiểm thử và tài liệu

- Thêm unit test và integration test Rust cho bất biến vật lý, bảo toàn, tính xác định, preset và render.
- Thêm `tests/wasm_abi.mjs` (Node 22+ ESM) kiểm tra export WASM, giới hạn scratch buffer, metadata, tham số/preset, buffer field/DrawList, metrics JSON và việc tạo lại view khi bộ nhớ WASM tăng.
- Thêm `tests/ui_e2e.mjs` (Node 22+ ESM) chạy smoke test giao diện trình duyệt với `aether-server` tại `http://127.0.0.1:4173/`.
- Ghi tài liệu kỹ thuật và hướng dẫn trong `docs/architecture.md`, `docs/physics.md`, `docs/user-guide.md`, `docs/benchmarks.md`, `docs/simulations.md`, `docs/simulations-extended.md`, `docs/design.md`, `docs/experiments.md`, `docs/performance.md`, cùng danh mục 80 mô phỏng trong `README.md`.

## 2. Các đợt bổ sung mô phỏng (Wave 10–18 và trước đó)

Danh mục mô phỏng phát triển dần theo từng wave:

- **Nền tảng ban đầu**: 13 mô phỏng đầu tiên (`nbody`, `fluid`, `wave`, `pendulum`, `lorenz`, `reaction`, `plasma`, `fractal`, `quantum`, `ising`, `sandpile`, `cloth`, `boids`), sau đó mở rộng lên 32 mô phỏng và đăng ký thêm 5 placeholder (`chaos_map`, `em_wave`, `soliton`, `vortex`, `wildfire`) — tổng 37 ID.
- **Wave 10**: triển khai `soliton`, `em_wave`; thêm `hydrogen`, `brownian`, `crystal_growth`, `seismic` — 41 mô phỏng.
- **Wave 11**: triển khai nốt các placeholder `chaos_map`, `vortex`, `wildfire`; thêm `rigid_body`, `percolation`, `gpe`, `elastic_beam` — 45 mô phỏng.
- **Wave 12–13**: thêm và hoàn thiện, kiểm chứng `magnetic_pendulum`, `spin_wave`, `mhd`, `fourier_optics` bằng test đơn vị và test vật lý (bắt hạt nam châm, tiến động Larmor/bảo toàn norm, MHD không phân kỳ, tỉ lệ vân nhiễu xạ) — 49 mô phỏng.
- **Wave 14**: `molecular_dynamics`, `plasma_pic`, `quasicrystal`, `airfoil` — 53 mô phỏng.
- **Wave 15**: `shock_tube`, `heat_flow`, `stochastic_resonance`, `grav_wave` — 57 mô phỏng.
- **Wave 16**: `cahn_hilliard`, `sine_gordon`, `bloch`, `ocean_wave` — 61 mô phỏng.
- **Wave 17**: hoàn thiện `bloch`; thêm `porous_flow`, `heat_engine`, `relativity` — 65 mô phỏng.
- **Wave 18**: `spiral_galaxy`, `phyllotaxis`, `phonon_lattice`, `precession` — 69 mô phỏng.

Các nhóm lĩnh vực chính được phủ gồm: Gravity, Fluid, Waves, Chaos, Patterns, Chemistry, Electromagnetism, Magnetism, Plasma, Fractals, Quantum, Statistical, Mechanics, Emergence, Biology, Optics, Growth, Complex Systems, Neuroscience, Geophysics, Acoustics, Thermodynamics và Relativity.

Song song, engine bổ sung phương pháp và tối ưu theo bài toán vật lý: cây tứ phân Barnes-Hut và leapfrog cho `nbody`; LBM D2Q9 cho `fluid`; split-step Fourier cho `quantum` trên lưới 128×128 cố định; spatial hash grid cho `sph`; lưới nội bộ cố định/giới hạn cho `physarum`, `lenia`, `reaction`, `electrostatic`, `celauto`, `blackhole`, `raymarch3d`; và chia bước con CFL cho `wave`.

## 3. Wave 19 — Nấm nhầy Physarum polycephalum, tiếng Việt và giải thích hiện tượng

- Thêm mô phỏng `slime_mold` (Slime Mold — *Physarum polycephalum*) thuộc nhóm **Biology**, với 4 chế độ hành vi: `foraging` (mạng kiếm ăn), `maze` (tìm đường mê cung), `streaming` (dòng chảy con thoi), `memory` (trí nhớ/thích nghi).
- Cung cấp 5 preset: `foraging_network`, `chemotaxis`, `maze`, `shuttle`, `habituation`.
- Cài đặt các động lực nấm nhầy: tìm ăn đa tác tử, mạng dòng thích nghi Tero–Nakagaki, dòng chảy con thoi (shuttle streaming) và động lực ghi nhớ/habituation.
- Bổ sung bản địa hóa tiếng Việt (`web/i18n*.js`) và bảng giải thích hiện tượng `Hiện tượng & Giải thích`.
- Viết tài liệu song ngữ về nấm nhầy: `docs/slime-mold.md` và `docs/slime-mold-vi.md`.

## 4. Các wave sau và hoàn thiện

- **Wave 21**: thêm `double_pendulum` (Mechanics), `bz_reaction` (Chemistry), `kelvin_helmholtz` (Fluid) — 72 mô phỏng; bổ sung `README.vi.md`, cập nhật bảng và số lượng mô phỏng trong `README.md`, đồng thời ghi tài liệu mô phỏng mới và thí nghiệm có hướng dẫn vào `docs/simulations.md`, `docs/simulations-extended.md`, `docs/experiments.md`.
- **Wave 22**: thêm `turing` (Biology), `hopfield` (Complex Systems), `rayleigh_benard` (Fluid), `ising_3d` (Statistical) — 76 mô phỏng; tiếp tục cập nhật `README.md` và các tài liệu mô phỏng/thí nghiệm.
- **Wave 23**: thêm `lotka_volterra` (Complex Systems), `chua_circuit` (Chaos), `coupled_pendulums` (Mechanics), `izhikevich_network` (Neuroscience) — 80 mô phỏng (tất cả đều đã triển khai); cập nhật `README.md`, `docs/simulations.md`, `docs/simulations-extended.md`, `docs/experiments.md`.
- **Hoàn thiện giao diện, CLI, server, kiểm thử và tài liệu sau đó** (theo `docs/user-guide.md` và `crates/aether-cli` hiện tại):
  - **Server API**: ngoài phục vụ tĩnh `web/` và `/credit.json`, `aether-server` cung cấp `GET /api/sims` (mảng JSON metadata các mô phỏng đã đăng ký) và `GET /health` (`{"status":"ok","sims":<count>}`).
  - **CLI info**: thêm lệnh `aether-cli info <sim_id>` in id, tên, nhóm, mô tả, phương trình, colormap mặc định, danh sách control/preset và metrics; cùng lệnh `metrics <sim_id>` với các tùy chọn số bước, `dt`, định dạng CSV/JSON, kích thước và preset.
  - **Phím L**: phím tắt `L` (và nút trên thanh trên) chuyển ngôn ngữ giao diện VI/EN; mặc định là tiếng Việt (`vi`), lựa chọn lưu trong `localStorage` (`aether-lang`) và có thể ghi đè bằng `?lang=en` hoặc `?lang=vi` trên URL.
  - **Kiểm thử**: bộ kiểm thử Rust, `tests/wasm_abi.mjs`, `tests/ui_e2e.mjs`, script `tools/check-all.ps1` và các lệnh `validate`, `check-all`, `fuzz` của CLI.
  - **Tài liệu**: `docs/architecture.md`, `docs/physics.md`, `docs/user-guide.md`, `docs/benchmarks.md`, `docs/performance.md`, `docs/design.md`, `docs/experiments.md`, `docs/simulations.md`, `docs/simulations-extended.md`, `docs/slime-mold.md`, `docs/slime-mold-vi.md`, `README.md`, `README.vi.md`, `CHANGELOG.md` và tài liệu lịch sử này.

## 5. Tóm tắt nhanh các mốc phiên bản/wave

| Giai đoạn / Wave | Nội dung chính | Quy mô mô phỏng |
| --- | --- | --- |
| Phase 1–2 (0.1.0) | Engine Rust lõi, toán học, 12 colormap, 2 chế độ render, danh mục đầu tiên | 13 → 32 → 37 ID |
| Wave 10–11 | Hoàn tất placeholder, thêm mô phỏng vật lý mở rộng | 41 → 45 |
| Wave 12–13 | Thêm và kiểm chứng vật lý `magnetic_pendulum`, `spin_wave`, `mhd`, `fourier_optics` | 49 |
| Wave 14–18 | Mở rộng liên tục các nhóm mô phỏng | 53 → 57 → 61 → 65 → 69 |
| Wave 19 | `slime_mold` (Physarum polycephalum), tiếng Việt, bảng giải thích hiện tượng | 69 (theo CHANGELOG) |
| Wave 21 | `double_pendulum`, `bz_reaction`, `kelvin_helmholtz`; `README.vi.md` | 72 |
| Wave 22 | `turing`, `hopfield`, `rayleigh_benard`, `ising_3d` | 76 |
| Wave 23 | `lotka_volterra`, `chua_circuit`, `coupled_pendulums`, `izhikevich_network` | 80 |

Từ một engine Rust tối giản không phụ thuộc bên ngoài, Aether đã phát triển thành bộ studio gồm 80 mô phỏng vật lý, chạy trên WebAssembly trong trình duyệt, kèm CLI gốc, HTTP server có API, bộ kiểm thử tự động và hệ thống tài liệu song ngữ Việt–Anh.
