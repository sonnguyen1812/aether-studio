# Báo cáo Phân tích Hiệu năng Kiến trúc Aether

Tài liệu này phân tích các đặc tính hiệu năng của studio vật lý tính toán Aether (Rust lõi + WebAssembly) theo góc độ kỹ thuật định tính. **Không có số đo thực nghiệm nào bị bịa đặt**; mọi độ phức tạp và ước lượng đều mang tính phân tích để hướng dẫn đo lường và tối ưu hóa.

## 1. Kiến trúc biên dịch WASM và Profile Release

- Toàn bộ lõi mô phỏng nằm trong `crates/aether-core` (không phụ thuộc crate ngoài), biên dịch dùng chung cho native (`aether-cli`, `aether-server`) và `wasm32-unknown-unknown` (`crates/aether-wasm`).
- Workspace áp dụng `[profile.release]` với `opt-level = 3`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`. Thiết lập này tối đa hóa nội tuyến (inlining), loại bỏ mã chết và giảm kích thước tệp `.wasm`, nhưng thời gian biên dịch lâu hơn.
- Script `tools/build-wasm.ps1` chạy `cargo build --release --target wasm32-unknown-unknown -p aether-wasm` rồi sao chép `aether_wasm.wasm` sang `web/aether_core.wasm`.
- `crates/aether-wasm` xuất ABI C thuần (không dùng `wasm-bindgen`) trên một `OnceLock<Mutex<AetherEngine>>` toàn cục. Dữ liệu trường (`pixel_buf`) và danh sách vẽ (`segments`, `circles`) ghi trực tiếp vào bộ nhớ tuyến tính WASM; JS đọc qua con trỏ/độ dài mà không serialize JSON cho pixel hay primitive.
- Do bộ nhớ WASM có thể tách (`detach`) khi Rust cấp phát thêm, JS phải tạo lại `Uint8Array`/`Float32Array` mỗi khung hình. Các lệnh gọi `aether_step` và `aether_render` chịu chi phí khóa mutex đơn luồng và không tận dụng đa luồng hay SIMD mặc định.

## 2. Lưới cố định so với độ phân giải Canvas

- `web/app.js` giới hạn `devicePixelRatio <= 2`, kích thước sân khấu tối thiểu `200x200` CSS px; `aether_resize(stageW, stageH)` nhận kích thước CSS px.
- Nhiều mô phỏng trường dùng **lưới nội bộ cố định hoặc có trần** để tách chi phí tính toán khỏi kích thước canvas:
  - `fluid`: D2Q9 `nx = clamp(w/scale, 32, 200)`, `ny = clamp(h/scale, 32, 160)`.
  - `maxwell_2d`: cố định `128x96` (`12,288` ô), 5 mảng `Vec<f32>` (`ez`, `hx`, `hy`, `eps`, `damp`).
  - `rayleigh_benard`: cố định `64x40` (`2,560` ô), 5 mảng trạng thái (`temp`, `vort`, `psi`, `nt`, `nv`).
  - `ising_3d`: lưới lập phương `L = 10` (`10^3 = 1,000` spin kiểu `i8`).
  - `lenia`: lưới giữ tỉ lệ với cạnh lớn nhất `150` (`32..150`).
  - `slime_mold`: lưới vết cố định `160x120` (`19,200` ô), mê cung `48x32` (`1,536` nút), mạch `16x12` (`192` nút, `356` cạnh).
  - `plasma_pic`: `200..400` hạt trên lưới trường `64` ô (`NCELL = 64`).
- Ngược lại, `seismic` (FDTD đàn hồi 9 lưới), `wave`, `erosion`, `chladni` giải trực tiếp tại `width x height`, nên tăng kích thước hiển thị làm tăng tuyến tính cả bước mô phỏng lẫn kết xuất.
- Khi kết xuất trường (`renderMode = 0`), `render_field` nội suy/ánh xạ sang đệm RGBA `width * height * 4` và `write_field` quét toàn bộ điểm ảnh đầu ra, nên chi phí kết xuất luôn là `O(width * height)` bất kể lưới nội bộ nhỏ đến đâu.

## 3. Ngân sách bước mỗi khung hình (60 Hz = 16,67 ms)

- Mỗi lần gọi `step(dt)` thực hiện các vòng lặp con với số bước con bị chặn trên:
  - `seismic`: `n_sub = ceil(total_dt_req / sub_dt).clamp(1, 8)`; mỗi bước con chạy 5 lượt quét toàn lưới (`vx/vy`, ứng suất pháp, ứng suất cắt, biên mặt thoát, đệm hấp thụ) cộng 1 lượt chẩn đoán, tối đa ~41 lượt quét/khung.
  - `maxwell_2d`: cố định `4` vòng lặp cập nhật `hx`, `hy`, `ez` mỗi bước, tức `12` lượt quét `128x96` mỗi khung.
  - `rayleigh_benard`: `substeps = ceil(total / h_max).clamp(1, 64)`; mỗi bước con chạy `10` vòng SOR giải `∇²ψ = −ω` trên `64x40` rồi một lượt cập nhật xoáy/nhiệt.
  - `lenia`: tích lũy `step_accum`, số bước con `clamp(0, 8)`; mỗi bước con tích chập nhân hạt nhân vòng bán kính `4..20`.
  - `ising_3d`: `sweeps` từ `1..10` (mặc định `4`), mỗi sweep đề xuất `1,000` spin ngẫu nhiên kèm bảng `exp` 26 mục, sau đó `compute()` quét `6 * 1,000` liên kết láng giềng.
  - `plasma_pic`: `nsub = ceil(total / dt).max(1)`, mỗi bước con đẩy hạt leapfrog, cộng dồn CIC `O(n)`, tính trường `O(64)`.
  - `slime_mold`: chế độ `maze` chạy `30` vòng SOR (ω = 1.5) + cập nhật độ dẫn `powf` + BFS; `streaming` chạy `20` vòng SOR + ghép Kuramoto; `foraging/memory` mặc định `3,500` agent.
- Chi phí mỗi khung là tổng của bước Rust (hoặc WASM) và kết xuất; trong trình duyệt còn cộng thêm vòng lặp JS, sao chép `ImageData`/`putImageData`/`drawImage` hoặc dựng `Path2D` và vẽ Canvas2D.

## 4. Các điểm nóng (hotspots) điển hình

- **`seismic`**: nặng nhất về bước mô phỏng do tỉ lệ `width * height * n_sub` (không có trần nội bộ) và hai lượt quét biên độ trong `render_field`.
- **`fluid`**: hai lượt BGK + pull-streaming trên `nx * ny * 9` phần tử `f32`, cộng truyền vận dye nội suy song tuyến và quét thống kê trường.
- **`maxwell_2d`**: 12 lượt quét `12,288` ô mỗi bước với chia cho `eps` và kẹp giá trị; chi phí chủ yếu ở băng thông bộ nhớ.
- **`rayleigh_benard`**: vòng SOR (10 vòng/bước con × tối đa 64 bước con) và các phép chia `(x + GX - 1) % GX` trong vòng lặp trong cùng.
- **`lenia`**: tích chập `O(gw * gh * |kernel|)`; với bán kính 13, `|kernel|` xấp xỉ vài trăm ô, nhân với tối đa 8 bước con.
- **`boids`**: kiểm tra láng giềng `O(N^2)` (`40..600` con), cộng cấp phát `Vec` lực mỗi bước và phát trail ra drawlist.
- **`sph`**: băm không gian lưới `cell = h_rad.max(4.0)` quét 3x3 ô, nhưng vẫn cấp phát `Vec<(usize,usize,f64,f64,f64)>` `pairs` mỗi bước.
- **`plasma_pic`**: `rem_euclid` và nội suy trường cho từng hạt; `deposit_and_field` dùng mảng tĩnh `[f64; 64]` trên stack.
- **`slime_mold`**: chế độ `foraging/memory` gọi nhiều `sin`/`cos` mỗi agent, cấp phát `Vec` `rands`, cộng quét khuếch tán 19,200 ô và quét thống kê hai lần; `maze` chịu `powf` trên từng cạnh.
- **`ising_3d`**: `1,000 * sweeps` đề xuất với tra bảng `exp` và `%` không gian 3D, cộng `compute()` mỗi bước.
- **Kết xuất DrawList**: `web/app.js` định dạng chuỗi `rgba(...)` và gom vào `Map<string, Path2D>` mỗi khung; với hàng nghìn primitive (như `percolation` ~27.6k), JS/Canvas2D có thể chiếm ưu thế so với bước Rust.

## 5. Bố cục bộ nhớ và Cấp phát

- Mô phỏng trường dùng mảng phẳng `Vec<f32>` (SoA) và đệm kép (`f`/`f_next`, `temp`/`nt`, `trail`/`trail_next`), hoán đổi bằng `std::mem::swap` để tránh cấp phát lại.
- `fluid` lưu `f` kích thước `n * 9`, `solid: Vec<u8>`, `dye: Vec<f32>`; `maxwell_2d` và `rayleigh_benard` giữ các `Vec<f32>` độ dài cố định `N`.
- DrawList dùng hai mảng phẳng `f32`: đoạn thẳng 8 float `[x1,y1,x2,y2,r,g,b,a]` và hình tròn 7 float `[x,y,r,r,g,b,a]`.
- Một số vòng lặp nóng vẫn cấp phát `Vec` mới mỗi bước: `forces` trong `boids`, `pairs` trong `sph`, `rands` trong `slime_mold::step_pts`, các `Vec` tạm trong `mhd::solve_poisson`, `spiked` trong `izhikevich_network`, `acc` trong `coupled_pendulums`. Đây là nguồn rác heap và biến động thời gian bước.

## 6. Bộ sinh số ngẫu nhiên tất định

- `crates/aether-core/src/math/rng.rs` cung cấp `Rng` dùng xorshift64* (`next_u64`), chuyển sang `f64`/`f32` qua 53 bit hàng đầu, cùng `range`, `gaussian` (Box-Muller), `shuffle`.
- Một số mô phỏng cài LCG nội bộ (`rayleigh_benard`, `plasma_pic`, `slime_mold`). Seed mặc định khi benchmark là `1337`; cùng seed, kích thước, preset và chuỗi sự kiện con trỏ cho kết quả tất định theo từng mục tiêu biên dịch.
- Lưu ý: kết quả bit cuối có thể khác giữa native `x86_64` và `wasm32-unknown-unknown` do hợp nhất FMA và thư viện hàm siêu việt khác nhau.

## 7. Cơ hội tối ưu hóa

- **SIMD (`wasm128` / AVX2)**: vector hóa các vòng lặp stencil đều đặn (`maxwell_2d`, `fluid` collision/streaming, `seismic`, `rayleigh_benard`, `turing`, `reaction`).
- **Gộp vòng lặp và tiling**: gộp các lượt quét `update_diagnostics` hoặc `field_stats` vào vòng cập nhật; xử lý theo khối cache cho `lenia` và các lưới lớn để giảm băng thông.
- **Tái sử dụng bộ đệm**: dùng lại `Vec` scratch (`forces`, `pairs`, `rands`, `spiked`) thay vì cấp phát mỗi khung; loại bỏ `Vec` tạm trong `mhd`.
- **Băm không gian**: áp dụng spatial hash cho `boids`, `hard_disks`, `kelvin_helmholtz` để giảm `O(N^2)` xuống gần `O(N)`; hiện `sph` đã dùng lưới băm.
- **Tối ưu toán học**: dùng bảng tra hoặc xấp xỉ nhanh cho `sin_cos`/`exp`/`atan2` trong `slime_mold`, `gpe`, `seismic`; thay modulo trong vòng lặp bằng chỉ số biên hoặc padding (giảm `%` trong `rayleigh_benard`, `ising_3d`).
- **Kết xuất và giao diện**: giảm tần suất thăm dò `metrics` (hiện giới hạn 160 ms), lượng tử hóa màu/alpha trong drawlist để giảm số bucket `Path2D`, hoặc chuyển drawlist sang `Float32Array`/WebGL. Xem xét hạt nhân FFT cho `lenia` và WebGL/GPU cho các trường lớn.

## 8. Cách tái lập benchmark với `aether-cli`

Luôn biên dịch bản `release` và ghi lại CPU, RAM, hệ điều hành, phiên bản `rustc`, độ phân giải, seed và số bước:

```powershell
$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
cargo build --release -p aether-cli
.\target\release\aether-cli.exe bench-suite 60
.\target\release\aether-cli.exe bench 60
.\target\release\aether-cli.exe convergence
.\target\release\aether-cli.exe metrics seismic --steps 60 --width 640 --height 480 --format json
.\target\release\aether-cli.exe report report.json
```

- `bench [steps]` đo `simMs`, `msPerStep`, `renderMs` ở `640x480`, seed `1337`, mặc định 60 bước.
- `bench-suite [steps]` chạy lặp 3 lần trên engine mới, báo `min/median/meanMsPerStep`, `renderMs`, `renderMode`, `outputBufferBytes` — dùng cho bảng số liệu công bố.
- `convergence` kiểm tra bậc RK4, Velocity Verlet, FFT round-trip `256..16384` và các nghiên cứu bảo toàn của từng mô phỏng.
- `validate`, `check-all`, `fuzz` kiểm tra tính hữu hạn và bất biến bộ đệm trên toàn bộ mô phỏng đã đăng ký.
- Để đo chi phí thực tế trong trình duyệt, xây dựng WASM bằng `tools/build-wasm.ps1` và đo riêng `aether_step`, `aether_render`, cập nhật `ImageData`/`Path2D` cùng toàn bộ callback `requestAnimationFrame` bằng DevTools.
