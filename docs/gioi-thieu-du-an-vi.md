# Aether — Studio Vật lý Tính toán & Hỗn loạn

> **Aether** là một studio vật lý tính toán chạy hoàn toàn trên trình duyệt, kết hợp engine mô phỏng viết bằng **Rust an toàn không phụ thuộc crate ngoài**, biên dịch sang **WebAssembly**, cùng giao diện **ES module thuần + Canvas2D**. Dự án quy tụ **89 mô phỏng thuộc 22 lĩnh vực khoa học**, giao diện song ngữ Việt/Anh với giải thích hiện tượng, công cụ đo lường – xuất dữ liệu và bộ kiểm thử nhiều tầng.

---

## 1. Tổng quan dự án

Aether được thiết kế cho cả mục đích khám phá, học tập lẫn nghiên cứu thị giác: mỗi mô phỏng là một hệ động lực hoàn chỉnh có phương trình chủ đạo, cấu hình mẫu, tham số trực tiếp, chỉ số đo lường, đồ thị telemetry và bảng giải thích cơ chế vật lý. Toàn bộ engine và studio không dựa vào framework frontend hay crate Rust bên ngoài, giúp mã nguồn gọn nhẹ, dễ kiểm toán và chạy ổn định ngay trong trình duyệt lẫn dòng lệnh.

- **Engine Rust thuần (`crates/aether-core`)**: thư viện toán (`Vec2`, `Vec3`, `Rng` có hạt giống, RK4, Velocity Verlet, leapfrog symplectic, FFT radix-2 1D/2D, value noise/fBm), hệ thống trait `Simulation`, metadata tham số/preset, bộ đệm hình học `DrawList` và 12 bảng màu khoa học.
- **Cầu nối WebAssembly (`crates/aether-wasm`)**: C ABI tối giản trên `Mutex<AetherEngine>`, ghi pixel RGBA hoặc `DrawList` trực tiếp vào bộ nhớ tuyến tính WASM, không dùng `wasm-bindgen`.
- **Studio web (`web/`)**: ES module thuần, Canvas2D, giao diện tiếng Việt mặc định, font tự lưu trữ (Newsreader, IBM Plex), theme tối "đồng oxy hóa" và theme giấy Archive Paper, cùng service worker cache ngoại tuyến.
- **Công cụ native (`crates/aether-cli`, `crates/aether-server`)**: CLI chạy headless, benchmark, kiểm tra hội tụ, validate, fuzz, xuất ảnh PPM và máy chủ HTTP/1.1 không phụ thuộc phục vụ studio cục bộ.

---

## 2. 89 mô phỏng trên 22 lĩnh vực

Bộ sưu tập hiện có **89 mô phỏng** trải rộng 22 lĩnh vực, mỗi mô phỏng đều có phương trình chủ đạo, nhiều preset, thanh trượt tham số, chỉ số đo lường trực tiếp và bảng giải thích hiện tượng:

| Lĩnh vực | Số lượng | Mô phỏng tiêu biểu |
|---|---:|---|
| Hấp dẫn & Thiên văn | 8 | `nbody`, `blackhole`, `grav_wave`, `three_body`, `orbital_resonance` |
| Chất lưu | 10 | `fluid` (LBM D2Q9), `sph`, `vortex`, `shock_tube`, `rayleigh_benard`, `rayleigh_taylor` |
| Sóng | 3 | `wave`, `soliton` (KdV), `sine_gordon` |
| Hỗn loạn | 7 | `pendulum`, `lorenz`, `billiards`, `chua_circuit`, `rossler_attractor` |
| Mẫu hình & Hoa văn | 6 | `reaction` (Gray-Scott), `lenia`, `crystal_growth`, `quasicrystal`, `cahn_hilliard` |
| Hóa học | 1 | `bz_reaction` (Belousov–Zhabotinsky) |
| Điện từ & Từ học | 5 | `plasma` (Boris), `electrostatic`, `em_wave`, `maxwell_2d`, `spin_wave` |
| Plasma | 2 | `mhd`, `plasma_pic` |
| Fractal | 3 | `fractal`, `raymarch3d`, `mandelbulb` |
| Lượng tử | 5 | `quantum`, `hydrogen`, `gpe`, `bloch`, `quantum_walk` |
| Vật lý thống kê | 10 | `ising`, `ising_3d`, `molecular_dynamics`, `percolation`, `hard_disks` |
| Cơ học | 6 | `cloth`, `rigid_body`, `elastic_beam`, `double_pendulum`, `fpu_chain` |
| Nổi lên (Emergence) | 3 | `boids`, `kuramoto`, `physarum` |
| Sinh học | 2 | `slime_mold` (4 chế độ), `turing` |
| Thần kinh học | 2 | `izhikevich_network`, `fitzhugh_nagumo` |
| Quang học | 2 | `rayoptics`, `fourier_optics` |
| Tăng trưởng | 1 | `dla` |
| Hệ phức hợp | 7 | `traffic`, `epidemic`, `falling_sand`, `celauto`, `wildfire`, `hopfield`, `lotka_volterra` |
| Địa vật lý | 2 | `erosion`, `seismic` |
| Âm học | 1 | `chladni` |
| Nhiệt động học | 2 | `heat_flow`, `heat_engine` |
| Thuyết tương đối | 1 | `relativity` |

Hai chế độ kết xuất được engine hỗ trợ: mô phỏng trường ghi pixel RGBA qua 12 bảng màu khoa học (`viridis`, `inferno`, `plasma`, `magma`, `turbo`, `coolwarm`, `ocean`, `fire`, `neon`, `copper`, `cyanotype`, `grayscale`), còn mô phỏng `DrawList` phát mảng `f32` phẳng gồm đoạn thẳng và đường tròn để vẽ sắc nét trên Canvas2D.

---

## 3. Giao diện song ngữ VI/EN & giải thích hiện tượng

- **Tiếng Việt là ngôn ngữ mặc định (`vi`)**, chuyển đổi sang tiếng Anh (`en`) qua nút thanh trên cùng hoặc phím tắt `L`. Lựa chọn được lưu vào `localStorage` (`aether-lang`) và có thể ghi đè bằng tham số URL `?lang=vi` hoặc `?lang=en`.
- **Bố cục ba cột**: cột trái chọn lĩnh vực, tìm kiếm nhanh (`/`), gắn sao yêu thích và nhóm Gần đây; khung giữa hiển thị canvas tương tác cùng phương trình chủ đạo và dải chỉ số trực tiếp; cột phải gồm cấu hình mẫu, tham số, bảng màu, đo lường, sổ thí nghiệm, mô tả và bảng **Hiện tượng & Giải thích**.
- **Bảng "Hiện tượng & Giải thích"** giải thích cơ chế vật lý của hiện tượng đang quan sát kèm gợi ý thao tác cho từng mô phỏng, tự cập nhật theo mô phỏng và ngôn ngữ (tách đoạn, hỗ trợ `aria-live="polite"`).
- **Dữ liệu dịch đầy đủ**: `web/i18n.js` gom `SIM_TRANSLATIONS` từ `i18n_sims_1.js` … `i18n_sims_6.js`, chuỗi giao diện trong `i18n_ui.js`, phủ tên, lĩnh vực, mô tả, giải thích hiện tượng, nhãn tham số, preset và tùy chọn chọn hộp.
- **Tương tác trực tiếp trên canvas**: kéo chuột phân biệt nút trái/phải (thả thức ăn/chất xua, kéo vật thể, vẽ trường) và cuộn chuột gửi sự kiện thu phóng cho các mô phỏng hỗ trợ.

---

## 4. Điểm nhấn khoa học: mô hình *Physarum polycephalum* 4 chế độ

Mô phỏng `slime_mold` thuộc lĩnh vực Sinh học tái hiện nấm nhầy *Physarum polycephalum* trên lưới toroidal `160 × 120` (bảng màu mặc định `copper`), tích hợp bốn mô hình hành vi trong cùng một engine:

| Chế độ (`behavior_mode`) | Mô hình khoa học | Đặc trưng quan sát |
|---|---|---|
| `foraging` — Mạng kiếm ăn | Đa tác nhân Jones (2010): 3 cảm biến, stigmergy, khuếch tán & phân rã | Mạng mạch tự tổ chức nối các nguồn thức ăn; theo dõi `Trail Mass`, `Food Reached`, `Active Veins` |
| `maze` — Giải mê cung | Tero–Nakagaki: Poiseuille, bảo toàn Kirchhoff, `dD/dt = \|Q\|^γ − μD` | Mê cung `48 × 32` sinh bằng DFS có braid; đường ngắn nhất củng cố, ngõ cụt teo dần; theo dõi `Path Length`, `Active Veins` |
| `streaming` — Dòng chảy con thoi | Nguồn áp actomyosin, đồng bộ pha Kuramoto, thích nghi bán kính theo ứng suất cắt | Mạng `16 × 12` (192 nút, 356 cạnh); đảo chiều con thoi và mức đồng bộ pha `Sync Order`, `Mean Flow` |
| `memory` — Trí nhớ & quen hóa | Quen hóa (habituation), phục hồi tự phát, dự đoán nhịp kích thích đều | Theo dõi `Habituation`, `Anticipation` theo chu kỳ `stimulus_period` |

- **Năm cấu hình mẫu**: `foraging_network` (Mạng kiếm ăn), `chemotaxis` (Hóa hướng động & Né tránh), `maze` (Đường ngắn nhất trong mê cung), `shuttle` (Dòng chảy con thoi), `habituation` (Quen hóa & Trí nhớ).
- **Tương tác chuột**: giữ chuột trái để thả thức ăn (`food`, bán kính 8 ô), giữ chuột phải để vẽ vùng muối/chất xua (`repel`, bán kính 8 ô); hai chế độ `maze` và `streaming` không nhận tác động chuột.
- **Chỉ số & tham số tiêu biểu**: `Trail Mass`, `Food Reached`, `Active Veins`, `Path Length`, `Mean Flow`, `Flow Reversal`, `Sync Order`, `Habituation`, `Anticipation`; các tham số `agents` (500–8000, mặc định 3500), `sensor_angle_deg`, `sensor_offset`, `turn_angle_deg`, `decay`, `diffusion`, `flow_gamma`, `mortality`, `stimulus_period`.

Cơ sở sinh học, phương trình rời rạc chi tiết và tài liệu tham khảo được trình bày trong [slime-mold-vi.md](slime-mold-vi.md).

---

## 5. Tính năng tương tác, đo lường & xuất dữ liệu

- **Đồ thị lịch sử chỉ số & CSV**: đồ thị telemetry theo dõi chỉ số chính (giữ 90 mẫu gần nhất); hỗ trợ sao chép CSV chỉ số hiện tại, xuất lịch sử đo lường (`aether-<id>-telemetry.csv`) và ghi lại CSV theo thời gian (`aether-recording-<id>-<thời-gian>.csv`, lấy mẫu mỗi 200 ms).
- **Xuất ảnh PNG**: tải trực tiếp khung hình hiện tại (`aether-<id>.png`).
- **Liên kết chia sẻ (share links)**: mọi thay đổi mô phỏng, bảng màu, preset và tham số tự đồng bộ vào hash URL (`#sim=...&colormap=...&preset=...&p.<khóa>=...`); nút **Sao chép URL** giúp tái lập đúng trạng thái thí nghiệm.
- **Bảng lệnh nhanh (command palette)** và đầy đủ phím tắt: `Space` chạy/tạm dừng, `R` đặt lại, `.` tiến một khung, `F` toàn màn hình, `T` đổi theme tối/Archive Paper, `L` đổi ngôn ngữ, `S` yêu thích, `1`–`9` chọn nhanh, `[`/`]` chuyển preset, `/` tìm kiếm, `P` đổi bảng màu, `?` mở trợ giúp.
- **Sổ thí nghiệm (Lab Notebook)**: lưu, khôi phục, xóa và xuất/nhập ảnh chụp tham số – chỉ số (`aether-notebook.json`, lưu `localStorage` tối đa 40 mục).
- **Xuất/Nhập trạng thái JSON & ngẫu nhiên hóa**: tải hoặc khôi phục cấu hình thí nghiệm dạng JSON; ngẫu nhiên hóa hạt giống hoặc tham số có kiểm tra miền hợp lệ.

---

## 6. Kiến trúc hệ thống

- **`crates/aether-core`**: engine mô phỏng Rust an toàn thuần, không phụ thuộc crate ngoài; gồm `math/`, `engine/` (trait `Simulation`, `SimMeta`, `ParamSpec`, `PresetSpec`, `DrawList`, 12 bảng màu, facade `AetherEngine`) và `sims/` (89 mô phỏng).
- **`crates/aether-wasm`**: `cdylib` cho `wasm32-unknown-unknown`; phơi C ABI trên `Mutex<AetherEngine>`, chuỗi đi qua bộ đệm nháp 4096 byte, ghi trực tiếp bộ đệm pixel RGBA hoặc `DrawList` vào bộ nhớ WASM.
- **`crates/aether-cli`**: CLI native với các lệnh `list`, `meta`, `run`, `bench`, `bench-suite`, `convergence`, `report`, `check-all`, `validate`, `fuzz`, `gallery`, `render`, `metrics`.
- **`crates/aether-server`**: máy chủ HTTP/1.1 không phụ thuộc, phục vụ `web/` và `/credit.json` (mặc định cổng 4173), kèm các điểm cuối `/health` và `/api/sims`.
- **`web/`**: studio trình duyệt gồm `index.html`, `app.js`, `styles.css`, `sw.js`, các module `i18n*.js`, font tự lưu trữ và `aether_core.wasm`.
- **`tests/` & `tools/`**: kiểm thử ESM bằng Node 22+ (`wasm_abi.mjs`, `i18n_check.mjs`, `ui_e2e.mjs`) và script PowerShell (`build-wasm.ps1`, `check-all.ps1`, `credit_watch.ps1`).

---

## 7. Phương pháp số & độ chặt chẽ kiểm chứng

Aether ưu tiên tính tương tác thời gian thực nhưng vẫn giữ nền tảng số học rõ ràng cho từng nhóm mô phỏng:

- **Tích phân quỹ đạo & hỗn loạn**: RK4 cho Lorenz, con lắc kép, mạch Chua; leapfrog symplectic (Barnes–Hut quadtree cho N-body) và Velocity Verlet cho cơ học thiên thể, MD Lennard-Jones, mạng phonon; hệ quỹ đạo và MD giữ trạng thái `f64` để hạn chế trôi sai số.
- **Trường liên tục & sóng**: D2Q9 LBM (BGK, bounce-back), SPH Poly6/Spiky với lưới băm, FDTD lưới Yee 1D/2D với CFL và biên Mur/sponge, xoáy–hàm dòng + SOR (Rayleigh–Bénard, Rayleigh–Taylor), split-step Fourier unita (Schrödinger, Gross–Pitaevskii), bán ẩn phổ (Cahn–Hilliard).
- **Hạt & thống kê**: đẩy Boris cho plasma, Monte Carlo Metropolis/checkerboard/Kawasaki/Wolff cho Ising 2D và bảng tra `exp` cho Ising 3D.
- **Mạng sinh học & lượng tử**: PTS + Tero–Nakagaki + Kuramoto cho `slime_mold`, bước đi lượng tử rời rạc với đồng tiền unita và khử kết hợp.

Độ tin cậy được kiểm chứng bằng nhiều tầng độc lập:

1. **`cargo test --workspace`**: unit và integration test Rust cho bất biến vật lý, bảo toàn, tính tất định, preset và kết xuất.
2. **`node tests/wasm_abi.mjs`**: kiểm tra C ABI của `web/aether_core.wasm`, biên bộ đệm nháp, JSON metadata, tham số/preset/con trỏ, bộ đệm trường và `DrawList`, JSON chỉ số, cũng như việc tạo lại typed-array view sau khi bộ nhớ WASM phát triển.
3. **`node tests/i18n_check.mjs`**: kiểm tra độ phủ song ngữ VI/EN cho tên, lĩnh vực, mô tả, giải thích hiện tượng, nhãn tham số/preset/tùy chọn và chuỗi giao diện.
4. **`node tests/ui_e2e.mjs`**: smoke-test giao diện trình duyệt qua server cục bộ (khởi động, danh sách mô phỏng, điều khiển phát/xuất/ngẫu nhiên, chuyển ngôn ngữ, lỗi console).
5. **CLI & script kiểm tra**: `aether-cli check-all`, `validate`, `fuzz` kiểm tra tính hữu hạn và ổn định trên mọi mô phỏng; `convergence` đo bậc RK4, trôi Velocity Verlet, co giãn FFT và trôi hình số 8; `bench-suite` báo cáo thống kê min/median/mean; `tools/check-all.ps1` gom toàn bộ chuỗi kiểm tra cục bộ.

---

## 8. Hệ sinh thái tài liệu

- **Tài liệu tiếng Việt**: [huong-dan-vi.md](huong-dan-vi.md) (sử dụng studio, phím tắt, chơi nấm nhầy), [slime-mold-vi.md](slime-mold-vi.md) (cơ sở sinh học & 4 mô hình), `slime-mold-lab-vi.md`, `slime-mold-math-notes.md`, `slime-mold-faq-vi.md`, `experiments-vi.md`, [phuong-phap-so-vi.md](phuong-phap-so-vi.md) (khảo sát phương pháp số), `thuat-ngu-vi.md`, `faq-vi.md`, `i18n-vi.md`, `lo-trinh-vi.md`, `lich-su-phien-ban-vi.md` và bộ tham chiếu từng mô phỏng trong `docs/sims-vi/`.
- **Tài liệu kỹ thuật & tiếng Anh**: `docs/architecture.md`, `docs/wasm-abi.md`, `docs/cli.md`, `docs/testing.md`, `docs/physics.md`, `docs/benchmarks.md`, `docs/performance.md`, `docs/design.md`, `docs/visual-design.md`, `docs/localization.md`, `docs/user-guide.md`, `docs/experiments.md`, `docs/simulations.md`, `docs/simulations-extended.md`, `README.md` và `CHANGELOG.md`.

---

## 9. Bắt đầu nhanh

Yêu cầu: Rust toolchain (Cargo), target `wasm32-unknown-unknown`, Node 22+ cho kiểm thử ESM và PowerShell cho các script trong `tools/`.

```powershell
# 1. Chạy toàn bộ kiểm thử Rust
cargo test --workspace

# 2. Build engine WASM và chép sang web/aether_core.wasm
powershell -NoProfile -File tools/build-wasm.ps1

# 3. Kiểm tra C ABI của WASM và smoke-test mọi mô phỏng
node tests/wasm_abi.mjs

# 4. Build CLI và server bản release
cargo build --release -p aether-cli -p aether-server

# 5. Khởi động studio cục bộ (cổng 4173, thư mục web/)
.\target\release\aether-server.exe 4173 web

# 6. Chạy toàn bộ chuỗi kiểm tra cục bộ (thêm -Ui để bật kiểm thử giao diện)
powershell -NoProfile -File tools/check-all.ps1
```

Sau bước 5, mở `http://127.0.0.1:4173/` trên trình duyệt. Để chạy smoke-test giao diện trình duyệt khi server đang chạy, dùng `node tests/ui_e2e.mjs`.

---

## 10. Liên kết nhanh

- [README.vi.md](../README.vi.md) — tổng quan dự án, danh sách đầy đủ 89 mô phỏng, lệnh CLI và phím tắt.
- [huong-dan-vi.md](huong-dan-vi.md) — hướng dẫn thao tác studio, bố cục, đổi ngôn ngữ và mô phỏng nấm nhầy.
- [slime-mold-vi.md](slime-mold-vi.md) — lý thuyết *Physarum polycephalum* và ánh xạ 4 chế độ.
- [phuong-phap-so-vi.md](phuong-phap-so-vi.md) — khảo sát các phương pháp số thực sự có trong `aether-core`.
- [simulations.md](simulations.md) — tham chiếu phương trình, tham số, preset và chỉ số từng mô phỏng.
