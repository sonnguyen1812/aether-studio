# Aether — Lộ trình tự học 8 tuần (Vật lý tính toán)

> Lộ trình tự học 8 tuần dành cho sinh viên, giáo viên và người tự học vật lý tính toán trên studio **Aether** (Rust → WebAssembly, 89 mô phỏng). Mỗi tuần gắn với một nhóm hiện tượng, một tutorial nhập môn, 2–4 mô phỏng/preset, 2–3 bài tập thực hành, một tiểu dự án có sản phẩm đo lường và câu hỏi kiểm tra cuối tuần.

## Tài liệu đi kèm & quy trình học

- **Hướng dẫn nhập môn:** [Hướng dẫn sử dụng Aether](huong-dan-vi.md) · [Tutorials VI](tutorials-vi/README.md) · [Danh mục mô phỏng](sims-vi/README.md) · [Bộ bài tập](bai-tap-vi/README.md).
- **Chuyên đề mở rộng:** [Nấm nhầy Physarum polycephalum](slime-mold-vi.md) · [Chuỗi phi tuyến FPU](fpu-chain-vi.md) · [Bước đi lượng tử](quantum-walk-vi.md) · [Thí nghiệm gợi ý](experiments-vi.md) · [Thuật ngữ](thuat-ngu-vi.md).
- **Bản tiếng Anh:** [8-Week Self-Study Curriculum (English)](curriculum.md).
- **Quy trình mỗi tuần:**
  1. Đọc tutorial của tuần và đọc nhanh panel **Hiện tượng & Giải thích** cho từng mô phỏng.
  2. Chạy lần lượt các preset, đổi **một tham số mỗi lần**, ghi lại chỉ số HUD và xuất CSV/PNG hoặc lưu vào **Sổ thí nghiệm**.
  3. Làm 2–3 bài tập được chỉ định, tự dự đoán xu hướng trước khi đối chiếu phần đáp án.
  4. Hoàn thành tiểu dự án (báo cáo ngắn kèm ảnh chụp và bảng số liệu) rồi tự trả lời câu hỏi kiểm tra.

## Bảng tổng quan 8 tuần

| Tuần | Chủ đề | Tutorial chính | Bài tập chính |
|---|---|---|---|
| 1 | Cơ học & Hỗn loạn | [mechanics](tutorials-vi/mechanics.md), [chaos](tutorials-vi/chaos.md) | [co_hoc](bai-tap-vi/co_hoc.md), [hon_loan](bai-tap-vi/hon_loan.md) |
| 2 | Sóng, Quang học & Soliton | [quantum_waves](tutorials-vi/quantum_waves.md), [fields_optics](tutorials-vi/fields_optics.md) | [song](bai-tap-vi/song.md) |
| 3 | Chất lưu & Nhiệt động | [fluids](tutorials-vi/fluids.md) | [chat_long](bai-tap-vi/chat_long.md) |
| 4 | Điện từ, Trường & Plasma | [fields_optics](tutorials-vi/fields_optics.md) | [dien_tu](bai-tap-vi/dien_tu.md) |
| 5 | Cơ học Lượng tử | [quantum_waves](tutorials-vi/quantum_waves.md) | [luong_tu](bai-tap-vi/luong_tu.md) |
| 6 | Vật lý Thống kê & Vật liệu | [materials_stats](tutorials-vi/materials_stats.md) | [thong_ke](bai-tap-vi/thong_ke.md) |
| 7 | Sinh học, Hệ phức hợp & Nấm nhầy | [slime_mold](tutorials-vi/slime_mold.md), [biology_emergence](tutorials-vi/biology_emergence.md) | [slime_mold](bai-tap-vi/slime_mold.md), [sinh_hoc](bai-tap-vi/sinh_hoc.md) |
| 8 | Thiên văn, Tương đối & Toán ứng dụng | [astronomy](tutorials-vi/astronomy.md), [mechanics](tutorials-vi/mechanics.md) | [thien_van](bai-tap-vi/thien_van.md), [toan_vat_ly](bai-tap-vi/toan_vat_ly.md) |

---

## Tuần 1 — Cơ học & Hỗn loạn

- **Mục tiêu:** Phân biệt dao động tuần hoàn, biên phân ly và hỗn loạn tất định; hiểu bảo toàn năng lượng, độ nhạy điều kiện đầu, số mũ Lyapunov, giản đồ phân nhánh và động lực học vật rắn 3D.
- **Mô phỏng & preset:**
  - [`double_pendulum`](sims-vi/double_pendulum.md) (`chaotic`, `near_separatrix`) · [`rigid_body`](sims-vi/rigid_body.md) (`dzhanibekov`, `stable_spin`)
  - [`chaos_map`](sims-vi/chaos_map.md) (`logistic_bifurcation`, `period_doubling`, `chaos_windows`) · [`lorenz`](sims-vi/lorenz.md) (`lorenz_classic`, `rossler_spiral`)
- **Tutorial:** [mechanics.md](tutorials-vi/mechanics.md) (Bài 1–2) và [chaos.md](tutorials-vi/chaos.md) (Bài 1–3).
- **Bài tập:** [co_hoc.md](bai-tap-vi/co_hoc.md) (Bài 1, 2, 7) và [hon_loan.md](bai-tap-vi/hon_loan.md) (Bài 1.1, 2.1).
- **Tiểu dự án / sản phẩm nộp:** Chạy `double_pendulum` (`chaotic`) và `rigid_body` (`dzhanibekov`) ở `damping = 0`, xuất CSV `Energy`/`Rotational energy` chứng minh bảo toàn năng lượng; đo độ tách quỹ đạo hoặc `Lyapunov λ` trên `lorenz` và ghi lại các cửa sổ tuần hoàn của `chaos_map` kèm ảnh chụp.
- **Câu hỏi kiểm tra:**
  1. Vì sao hệ hỗn loạn (`λ > 0`) vẫn bảo toàn năng lượng khi `damping = 0`?
  2. Trục quán tính trung gian `I₂` trong hiệu ứng Dzhanibekov mất ổn định vì sao?
  3. Ở ánh xạ Logistic, phân nhánh chu kỳ 2 xuất hiện quanh `r = 3` với cơ chế nào?

## Tuần 2 — Sóng, Quang học & Soliton

- **Mục tiêu:** Nắm quan hệ `λ = c/f`, giao thoa–nhiễu xạ Fraunhofer/Fresnel, quang hình học (Snell, thấu kính, tán sắc), hoa văn Chladni và cân bằng phi tuyến–tán sắc của soliton.
- **Mô phỏng & preset:**
  - [`wave`](sims-vi/wave.md) (`Double Slit`, `Standing Modes`) · [`fourier_optics`](sims-vi/fourier_optics.md) (`Single Slit`, `Double Slit`, `Airy Disk`)
  - [`rayoptics`](sims-vi/rayoptics.md) (`convex_lens`, `prism`) · [`soliton`](sims-vi/soliton.md) (`Single Soliton`, `Two-Soliton Collision`)
- **Tutorial:** [quantum_waves.md](tutorials-vi/quantum_waves.md) (Bài 1, 3) và [fields_optics.md](tutorials-vi/fields_optics.md) (Bài 4).
- **Bài tập:** [song.md](bai-tap-vi/song.md) (Câu 4, 8, 9, 12).
- **Tiểu dự án / sản phẩm nộp:** Lập bảng đo `Wavelength` theo `frequency` ở `wave` và `Central Width`/`First Minimum` theo `slit_width` ở `fourier_optics`; so sánh `Focal Estimate`/`Dispersion Angle` ở `rayoptics`; ghi kymograph `Two-Soliton Collision` chứng minh va chạm đàn hồi (`Peaks = 2`, `Max Amplitude` giữ nguyên).
- **Câu hỏi kiểm tra:**
  1. Vì sao tăng `slit_width` làm vân trung tâm hẹp lại, còn tăng `slit_separation` làm vân con dày lên?
  2. Điều kiện nào tạo soliton KdV bền vững và vì sao va chạm chỉ lệch pha?
  3. Khi nào `propagate_z` và `wavelength` ảnh hưởng đến ảnh nhiễu xạ ở `fourier_optics`?

## Tuần 3 — Chất lưu, Khí động học & Nhiệt động

- **Mục tiêu:** Đọc số Reynolds, Rayleigh, Nusselt, hệ số lực nâng `Cl` và hiệu suất nhiệt; nhận biết dòng tách xoáy, đối lưu, sóng xung kích và chu trình nhiệt động.
- **Mô phỏng & preset:**
  - [`fluid`](sims-vi/fluid.md) (`Karman Vortex Street`) · [`rayleigh_benard`](sims-vi/rayleigh_benard.md) (`Conduction`, `Onset of Convection`, `Convection Rolls`)
  - [`airfoil`](sims-vi/airfoil.md) (`Flat Plate`, `Cambered Wing`) · [`heat_engine`](sims-vi/heat_engine.md) (`Carnot`, `Otto`) và [`shock_tube`](sims-vi/shock_tube.md) (`Sod Shock Tube`)
- **Tutorial:** [fluids.md](tutorials-vi/fluids.md) (Bài 1, 3, 4, 5).
- **Bài tập:** [chat_long.md](bai-tap-vi/chat_long.md) (Câu 3, 5, 7, 11).
- **Tiểu dự án / sản phẩm nộp:** Vẽ đường cong `Reynolds Re` và hình thái dải xoáy Karman khi quét `Relaxation ω`; lập bảng `Nusselt Number` theo `Ra` qua ngưỡng `Ra_c ≈ 1708`; kiểm chứng `Cl ≈ 2π sin α` ở `airfoil` và so sánh hiệu suất `Carnot` với `Otto`.
- **Câu hỏi kiểm tra:**
  1. Vì sao `Nu ≈ 1` dưới ngưỡng đối lưu và `Nu > 1` khi vượt `Ra_c`?
  2. Ở `airfoil`, vì sao `camber > 0` vẫn cho `Cl > 0` khi góc tấn bằng 0?
  3. Chu trình Carnot đạt hiệu suất cao nhất với cùng `T_hot`, `T_cold` vì lý do gì?

## Tuần 4 — Điện từ, Quang học trường & Plasma

- **Mục tiêu:** Hiểu phương trình Poisson/Laplace và che chắn tĩnh điện; sóng Maxwell FDTD 1D/2D; phản xạ–truyền qua điện môi; bộ đẩy Boris và động lực plasma PIC (tắt dần Landau, hai dòng).
- **Mô phỏng & preset:**
  - [`electrostatic`](sims-vi/electrostatic.md) (`capacitor`, `faraday_cage`) · [`em_wave`](sims-vi/em_wave.md) (`Dielectric Slab`, `Impedance Mismatch`)
  - [`maxwell_2d`](sims-vi/maxwell_2d.md) (`Double Slit Interference`, `Dielectric Lens`) · [`plasma_pic`](sims-vi/plasma_pic.md) (`landau`, `two_stream`)
- **Tutorial:** [fields_optics.md](tutorials-vi/fields_optics.md) (Bài 1–3) và [quantum_waves.md](tutorials-vi/quantum_waves.md) (Bài 2).
- **Bài tập:** [dien_tu.md](bai-tap-vi/dien_tu.md) (Bài 5, 7, 10, 11).
- **Tiểu dự án / sản phẩm nộp:** Khảo sát `Solver Residual` và `Total Field Energy` theo `solver_iterations` ở `faraday_cage`; đối chiếu `Reflection` của `em_wave` với `(n−1)/(n+1)` khi tăng `n_dielectric`; so sánh năng lượng trường `Field Energy` và động năng ở `landau` (giảm dần) với `two_stream` (tăng bùng nổ).
- **Câu hỏi kiểm tra:**
  1. Vì sao lồng Faraday nối đất giữ `φ = 0` và che chắn trường bên ngoài?
  2. Trong `plasma_pic` `landau`, năng lượng trường biến đi đâu khi không có va chạm?
  3. `maxwell_2d` bảo đảm `∇·B = 0` và `div B residual` cực nhỏ nhờ đâu?

## Tuần 5 — Cơ học Lượng tử

- **Mục tiêu:** Nắm tiến hóa unita và bảo toàn chuẩn, tán sắc gói sóng, xuyên hầm và cộng hưởng hai rào, orbital Hydro (`E_n`, `Nodes`), dao động Bloch và ngưng tụ Bose–Einstein.
- **Mô phỏng & preset:**
  - [`quantum`](sims-vi/quantum.md) (`Free Packet`, `Barrier Tunneling`, `Resonant Double Barrier`) · [`hydrogen`](sims-vi/hydrogen.md) (`1s`, `2p`, `3d`)
  - [`bloch`](sims-vi/bloch.md) (`Bloch Oscillation`, `Wannier-Stark Ladder`) · [`gpe`](sims-vi/gpe.md) (`Vortex Lattice`)
- **Tutorial:** [quantum_waves.md](tutorials-vi/quantum_waves.md) (Bài 5); đọc thêm chuyên đề [quantum-walk-vi.md](quantum-walk-vi.md) nếu muốn mở rộng `quantum_walk`.
- **Bài tập:** [luong_tu.md](bai-tap-vi/luong_tu.md) (Bài 1.1, 1.2, 2.1, 2.5).
- **Tiểu dự án / sản phẩm nộp:** Đo `Transmitted` khi quét `barrier_height` và `barrier_width` ở `quantum`, xác nhận `Norm ≈ 1.000000`; kiểm chứng `Energy Eₙ = −13.6/n² eV` và `Nodes = n − 1` cho `hydrogen`; kiểm tra chu kỳ `T_B = 2π/F` giữa `Bloch Oscillation` và `Wannier-Stark Ladder`.
- **Câu hỏi kiểm tra:**
  1. Vì sao `Norm ⟨ψ|ψ⟩` được bảo toàn nhờ split-step Fourier?
  2. Vì sao rào đôi ở `Resonant Double Barrier` cho truyền qua lớn hơn rào đơn cùng chiều cao?
  3. Trong `gpe`, lõi xoáy thay đổi thế nào khi tăng độ phi tuyến `g`?

## Tuần 6 — Vật lý Thống kê & Vật liệu

- **Mục tiêu:** Đo chuyển pha qua `Cv`, `χ`, `Binder U4`, từ hóa; đọc hàm phân bố xuyên tâm `g(r)`; theo dõi tách pha – thô hóa Cahn–Hilliard và đối xứng quasicrystal.
- **Mô phỏng & preset:**
  - [`ising`](sims-vi/ising.md) (`critical`, `paramagnetic`, `wolff_critical`) · [`molecular_dynamics`](sims-vi/molecular_dynamics.md) (`gas`, `liquid`, `crystal`)
  - [`cahn_hilliard`](sims-vi/cahn_hilliard.md) (`spinodal`, `coarsening`) · [`quasicrystal`](sims-vi/quasicrystal.md) (`Five-Fold`, `Diffraction Peaks`)
- **Tutorial:** [materials_stats.md](tutorials-vi/materials_stats.md) (Bài 1–2, 4).
- **Bài tập:** [thong_ke.md](bai-tap-vi/thong_ke.md) (Bài 1, 2, 8, 12).
- **Tiểu dự án / sản phẩm nộp:** Vẽ `|Magnetization|`, `Cv`, `χ` quanh `T_c = 2.269` ở `ising` (nhớ reset sau mỗi nhiệt độ); so sánh `g(r)` khí–lỏng–tinh thể ở `molecular_dynamics`; theo dõi `Free Energy` giảm và `Domain Count` giảm ở `cahn_hilliard`; chụp ảnh FFT đỉnh Bragg của `quasicrystal` đối xứng 5 cánh.
- **Câu hỏi kiểm tra:**
  1. Vì sao chất lỏng có đỉnh `g(r)` sắc nhưng không có trật tự tầm xa?
  2. Vì sao `Mean Composition` của Cahn–Hilliard bảo toàn dù các miền thô hóa?
  3. Vì sao tinh thể tuần hoàn không thể có đối xứng quay bậc 5 còn `quasicrystal` thì có?

## Tuần 7 — Sinh học, Hệ phức hợp & Chuyên đề Nấm nhầy

- **Mục tiêu:** Hiểu tự tổ chức từ quy tắc cục bộ: hóa hướng động và mạng tối ưu của *Physarum polycephalum*, giải mê cung Tero–Nakagaki, dòng chảy con thoi – đồng bộ Kuramoto, quen hóa/dự đoán; bên cạnh đó là đàn Boids và mẫu hình Turing.
- **Mô phỏng & preset (trọng tâm Nấm nhầy):**
  - [`slime_mold`](sims-vi/slime_mold.md) (`Foraging Network`/`foraging_network`, `Maze Shortest Path`/`maze`, `Shuttle Streaming`/`shuttle`, `Habituation & Memory`/`habituation`)
  - [`physarum`](sims-vi/physarum.md) (`network`, `aggregation`, `swirl`) · [`boids`](sims-vi/boids.md) (`murmuration`, `split`) · [`turing`](sims-vi/turing.md) (`spots`, `stripes`)
- **Tutorial:** [slime_mold.md](tutorials-vi/slime_mold.md) (Cấp 1–5) và [biology_emergence.md](tutorials-vi/biology_emergence.md) (Bài 1–3); tham khảo [slime-mold-vi.md](slime-mold-vi.md) và [slime-mold-lab-vi.md](slime-mold-lab-vi.md).
- **Bài tập:** [slime_mold.md](bai-tap-vi/slime_mold.md) (Bài 4, 5, 11) và [sinh_hoc.md](bai-tap-vi/sinh_hoc.md) (Bài 2, 5, 6).
- **Tiểu dự án / sản phẩm nộp (chuyên đề nấm nhầy):** Thiết kế thí nghiệm so sánh `slime_mold` `maze` khi đổi `flow_gamma` (`1.0`, `1.8`, `2.5`) và `mortality` (`0.05`, `0.35`, `0.80`), ghi bảng `Active Veins`/`Path Length` ở các mốc 30–600 bước; chạy `shuttle` ghi `Flow Reversal`/`Sync Order`; chạy `habituation` ghi đường cong `Habituation` và đỉnh `Anticipation`; đối chiếu với `physarum` (`Heading Entropy`, `Total Trail Mass`).
- **Câu hỏi kiểm tra:**
  1. Vì sao `flow_gamma > 1` tạo phân nhánh chọn lọc giữa mạch mạnh và mạch yếu?
  2. Vì sao `Flow Reversal` đổi dấu theo chu kỳ còn `Sync Order` tăng dần ở `shuttle`?
  3. `Habituation` và `Anticipation` xuất hiện thế nào khi tắt dải muối định kỳ trong chế độ `memory`?

## Tuần 8 — Thiên văn, Tương đối & Toán ứng dụng

- **Mục tiêu:** Hiểu bảo toàn năng lượng symplectic, bài toán ba vật, thấu kính lỗ đen, sóng hấp dẫn chirp; đồng thời ứng dụng mô hình rời rạc/lưới cho giao thông, tự động ô bào và phân dạng.
- **Mô phỏng & preset:**
  - [`orbital3d`](sims-vi/orbital3d.md) (`Solar System 3D`, `Trojan Asteroids`) · [`three_body`](sims-vi/three_body.md) (`Figure-Eight Choreography`, `Pythagorean Problem`)
  - [`blackhole`](sims-vi/blackhole.md) (`Einstein Ring`, `Accretion Disk`) · [`grav_wave`](sims-vi/grav_wave.md) (`Chirp`)
  - Toán ứng dụng: [`traffic`](sims-vi/traffic.md) (`Free Flow`, `Critical Density`, `Traffic Jam`) · [`celauto`](sims-vi/celauto.md) (`Gosper Glider Gun`, `Pulsar`)
- **Tutorial:** [astronomy.md](tutorials-vi/astronomy.md) (Bài 1, 4–5) và [mechanics.md](tutorials-vi/mechanics.md) (Bài 5: `traffic`, `celauto`).
- **Bài tập:** [thien_van.md](bai-tap-vi/thien_van.md) (Bài 2, 9, 11) và [toan_vat_ly.md](bai-tap-vi/toan_vat_ly.md) (Bài 1, 7).
- **Tiểu dự án / sản phẩm nộp:** Khảo sát `Shadow Radius` theo `Mass` và vòng Einstein ở `blackhole`; đo `GW Frequency`/`Strain Amplitude` của `Chirp` ở `grav_wave`; vẽ giản đồ cơ bản của `traffic` (`Flow` theo `Density`) qua ba preset và chứng minh sự xuất hiện của kẹt xe ảo; lưu ảnh phân dạng/ô bào từ `celauto` hoặc `fractal`.
- **Câu hỏi kiểm tra:**
  1. Vì sao `Figure-Eight Choreography` giữ `Energy ≈ 1` và `Momentum ≈ 0`?
  2. Vì sao bán kính bóng lỗ đen tăng tuyến tính theo khối lượng còn vòng Einstein tăng chậm hơn (`∝ √M`)?
  3. Trong `traffic`, vì sao `Flow` đạt cực đại ở mật độ trung bình và giảm ở mật độ cao?

---

## Đánh giá cuối lộ trình

- **Tích lũy dữ liệu:** Mỗi tuần nộp ít nhất một báo cáo ngắn gồm mục tiêu, preset đã chạy, 2–3 chỉ số đo kèm CSV/PNG và nhận xét cơ chế.
- **Tiêu chí đạt:** Giải thích đúng phương trình chủ đạo, dự đoán đúng xu hướng khi đổi một tham số và trả lời được các câu hỏi kiểm tra của ít nhất 6/8 tuần.
- **Dự án tổng hợp (tùy chọn):** Chọn một chủ đề yêu thích (ví dụ Nấm nhầy `slime_mold` hoặc `lorenz` / `ising`) để mở rộng thành nghiên cứu nhỏ 2–3 trang dựa trên dữ liệu xuất từ Aether.
