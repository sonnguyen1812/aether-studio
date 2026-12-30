# Tổng kết phương pháp luận: Thiết kế và kiểm chứng mô hình tính toán trong Aether

Bài viết tổng hợp phương pháp luận rút ra từ 89 mô phỏng trong `crates/aether-core/src/sims/`, kiến trúc engine `crates/aether-core/src/engine/mod.rs` và bộ kiểm chứng vật lý `crates/aether-core/tests/physics_validation.rs`. Mục tiêu không phải liệt kê lại từng thuật toán — phần đó đã có trong [Khảo sát phương pháp số](../phuong-phap-so-vi.md) — mà là rút ra các nguyên tắc chung: chọn loại mô hình nào, dùng đại lượng bảo toàn ra sao, kiểm soát ổn định và tất định thế nào, và cách một bài test mã hóa tuyên bố vật lý.

## 1. Ba họ mô hình: rời rạc, liên tục và tác tử

Mỗi mô phỏng Aether rơi vào một trong ba họ, và việc chọn họ nào xuất phát từ câu hỏi vật lý chứ không phải từ sở thích lập trình:

| Họ mô hình | Mô phỏng tiêu biểu | Điểm mạnh | Điểm yếu / đánh đổi |
|---|---|---|---|
| Rời rạc / tổ hợp | `celauto`, `falling_sand`, `sandpile`, `ising`, `ising_3d` | Bảo toàn nguyên tử (số hạt), luật cục bộ rõ, dễ hiểu | Đẳng hướng kém trên lưới vuông, không có trường liên tục thật |
| Trường liên tục | `wave`, `em_wave`, `maxwell_2d`, `fluid`, `rayleigh_benard`, `quantum`, `gpe`, `cahn_hilliard`, `reaction` | Đạo hàm riêng là ngôn ngữ tự nhiên của lý thuyết, mô tả sóng và trường trơn | Bị ràng buộc CFL/ổn định, phân tán số, biên cần xử lý riêng |
| Hạt / tác tử | `nbody`, `molecular_dynamics`, `sph`, `hard_disks`, `plasma_pic`, `boids`, `slime_mold` | Bản thể rời rạc, tương tác cục bộ không đối xứng, nổi lên tự nhiên | Chi phí tìm cặp, nhiễu thống kê, khó bảo toàn chính xác nếu lực cứng |

Điểm đáng chú ý là Aether không ép mọi bài toán về một khuôn. `fluid` dùng Lattice Boltzmann D2Q9 (va chạm BGK, bounce-back, không có bước chiếu áp suất kiểu Chorin), trong khi `rayleigh_benard` và `rayleigh_taylor` lại dùng hàm dòng–độ xoáy với SOR. Cả hai đều là continuum, nhưng một bên thiên về bảo toàn khối lượng cục bộ và biên phức tạp, một bên thiên về trường vận tốc trơn và số đo Nusselt. Chọn mô hình thực chất là chọn đại lượng nào được bảo toàn chính xác và đại lượng nào chấp nhận xấp xỉ.

Với mô hình tác tử, `slime_mold` còn cho thấy một bài học sâu hơn: cùng một hiện tượng *Physarum* có thể được mô tả bằng ba lớp trừu tượng khác nhau trong cùng một tệp mã — tác tử PTS (Jones 2010), đồ thị dòng thích nghi (Tero–Nakagaki) và dao động pha Kuramoto (shuttle streaming). Không lớp nào "đúng" tuyệt đối; mỗi lớp trả lời một câu hỏi khác nhau về cùng một sinh vật.

## 2. Luật bảo toàn và bất biến như công cụ kiểm chứng

Trong tính toán khoa học, định luật bảo toàn là "la bàn" rẻ nhất để phát hiện lỗi cài đặt và mất ổn định. Aether biến chúng thành chỉ số đo (`metrics`) và kiểm chứng chúng trong `physics_validation.rs`:

| Bất biến / định luật | Mô phỏng | Cách kiểm chứng trong test |
|---|---|---|
| Năng lượng cơ học | `nbody` (figure-eight), `pendulum` | Trôi tương đối `< 0.02` sau 600 bước; `Energy Drift < 1e-3` sau 1000 bước |
| Động năng trong từ trường đều | `plasma_pic` | Sai lệch tương đối `< 1e-4` sau 400 bước (`B=1, E=0`) |
| Động năng & nhiệt độ | `hard_disks` | KE lệch `< 1e-4`, `Temperature` lệch `< 1e-3`, `Collisions > 0`, `Pressure > 0` |
| Chuẩn xác suất `⟨ψ|ψ⟩` | `quantum` | Ban đầu `|norm − 1| < 1e-5`, trôi `< 1e-4` sau 60 bước |
| Khối lượng / mật độ vết | `fluid`, `sandpile`, `falling_sand` | `Total Dye` trôi `< 12%`; số hạt cát bảo toàn tuyệt đối; đếm hạt đống cát chính xác (250) |
| Xung lượng & hoàn lưu | `vortex` | Tổng hoàn lưu `= 0`; xung lượng trôi `< 5%`; vận tốc lưỡng cực khớp `Γ/(2d)` trong 2% |
| Tốc độ & biên | `billiards`, `lorenz` | `Speed` trôi `< 1e-2`; quỹ đạo Lorenz nằm trong hộp giới hạn, `λ ∈ (0.2, 2.0)` |

Có một sắc thái quan trọng: **bảo toàn không đồng nghĩa với chính xác**. RK4 trong `lorenz` hay `double_pendulum` không symplectic nên năng lượng có thể trôi; vì vậy các hệ cần bảo toàn dài hạn (`nbody`, `molecular_dynamics`, `three_body`, `phonon_lattice`) dùng velocity Verlet/leapfrog symplectic, nơi sai số năng lượng dao động có biên thay vì trôi tuyến tính. Ngược lại, split-step Fourier trong `quantum`/`gpe` bảo toàn chuẩn gần như tới mức làm tròn vì mỗi nửa bước là toán tử unita; `cahn_hilliard` ẩn hóa hoàn toàn toán tử bậc 4 tuyến tính nên ổn định với `Δt` lớn hơn hẳn sơ đồ hiện.

Khi một mô phỏng cố tình không bảo toàn (reaction–diffusion có nguồn, wildfire lan rộng, `erosion` với `Max Height ≤ 4` và đỉnh không bao giờ tăng), test chuyển sang kiểm tra **biên (bounds)** và **xu hướng định tính** thay vì đẳng thức bảo toàn. Việc phân biệt "bất biến chính xác" và "bất biến xấp xỉ có ngưỡng" là nền tảng của mọi kiểm chứng số.

## 3. Ổn định, CFL và chia bước con

Mọi lược đồ hiện (explicit) đều có ngưỡng ổn định; vượt ngưỡng, trường nổ thành `NaN` hoặc `Inf` chỉ trong vài chục bước. Aether xử lý vấn đề này theo ba lớp:

1. **Ràng buộc lý thuyết từng lược đồ.** FDTD Yee (`em_wave`, `maxwell_2d`) bị kẹp bởi hệ số Courant `s ≤ 0.95` và `h ≤ 0.7/(√2·C)`; phương trình sóng 2D (`wave`) chọn `n_sub = ceil(c·Δt / 0.45)`; khuếch tán–đối lưu (`rayleigh_benard`) chọn `h_max = min(0.18·Δx²/ν, 0.02)`; MHD dùng CFL kết hợp giới hạn khuếch tán.
2. **Chia bước con thích ứng và kẹp số bước.** Vì `dt` từ engine là "thời gian khung" (mặc định 60 Hz) và người dùng có thể kéo `time_scale`, mỗi sim tự chia bước con (`substeps`), thường kẹp trong khoảng 1–64 (MD kẹp 12, con lắc kép tối đa 64, Ising kẹp 10–24 sweep/khung). Đây là thỏa hiệp có ý thức giữa độ chính xác và tính tương tác 60 FPS.
3. **Kẹp trường và vận tốc phòng thủ.** `maxwell_2d` kẹp `E_z ∈ ±20`; `fluid` kẹp `|u| ≤ 0.3`; `sph` kẹp tốc độ `900` và `dt ∈ [1e-4, 0.02]`; `rayleigh_taylor` kẹp `|ψ| ≤ 500`. Các kẹp này không thay thế điều kiện ổn định, nhưng ngăn một cú kéo thanh trượt làm sập toàn bộ khung hình.

| Lược đồ | Mô phỏng | Ràng buộc bước | Bảo toàn / ổn định |
|---|---|---|---|
| RK4 | `lorenz`, `double_pendulum`, `chua` | `h ≤ 0.002`, substeps ≤ 64 | Bậc 4, không symplectic, có kiểm tra nổ |
| Verlet / leapfrog | `nbody`, `three_body`, `molecular_dynamics`, `orbital_resonance` | `h ≤ 0.002–0.015`, substeps 8–12 | Symplectic, năng lượng dao động có biên |
| FDTD Yee | `em_wave`, `maxwell_2d`, `seismic` | CFL `s ≤ 0.95`, `h ≤ 0.7/(√2·C)` | Bảo toàn năng lượng EM xấp xỉ, biên Mur/sponge |
| Sóng 2D | `wave` | CFL 0.45, substeps 1–64 | Leapfrog có giảm chấn |
| Vorticity–ψ + SOR | `rayleigh_benard`, `rayleigh_taylor` | `h ~ Δx²/ν`, SOR 10–12 vòng | `∇·u` xấp xỉ, kẹp trường |
| LBM D2Q9 | `fluid` | `ω < 2`, `|u| ≤ 0.3` | Khối lượng cục bộ tốt |
| SPH | `sph` | `dt ∈ [1e-4, 0.02]`, phụ thuộc `k, h` | Euler hiện bán ngầm, không symplectic |
| Split-step Fourier | `quantum`, `gpe`, `cahn_hilliard`, `mhd` | `Δt` theo phi tuyến; CH bán ẩn | Unitary (Schrödinger/GPE), phổ chính xác |

Một bài test ổn định điển hình là `wave_is_stable_at_max_dt_over_200_steps`: chạy đúng ở `dt = 0.05` (biên trên) suốt 200 bước, kiểm tra năng lượng hữu hạn và `< 1e3`, biên độ đỉnh `< 50`, rồi kiểm tra ảnh render không hằng số. Đây là mẫu hình tốt: **thử đúng ở biên ổn định, không chỉ ở giữa miền an toàn**.

## 4. Tính tất định, RNG và tái lập

Aether truyền `seed` (mặc định `1337`) xuyên suốt từ `AetherEngine::create` vào từng sim. Nhờ đó các thí nghiệm số có thể tái lập: `wildfire` dựng hai kịch bản cùng `seed = 7`, chỉ khác `moisture` (0.0 so với 0.95), và khẳng định đám cháy khô lan rộng hơn đám cháy ẩm — một so sánh có kiểm soát. `slime_mold` dùng LCG 64-bit với hạt giống `seed` cho sinh mê cung, pha/tần số dao động và hướng tác tử.

Cần phân biệt hai loại ngẫu nhiên:

- **Ngẫu nhiên Monte Carlo có chi tiết cân bằng** (`ising`, `ising_3d`): chuỗi Markov phải thỏa detailed balance; Wolff cluster giảm chậm tới hạn gần `T_c`, còn Kawasaki giữ từ hóa để mô phỏng khuếch tán. Sai số thống kê giảm theo `1/√N_sweep`, nên test không kiểm tra giá trị từng bước mà kiểm tra chế độ (trật tự ở nhiệt độ thấp `|m| > 0.9`, mất trật tự ở nhiệt độ cao `|m| < 0.2`, chênh lệch `> 0.7`).
- **Nhiễu số / nhiễu vật lý** (`quantum_walk` dephasing, Langevin thermostat trong `molecular_dynamics`): ở đây RNG là một phần của mô hình vật lý (chuyển từ lan truyền ballistic sang khuếch tán, hoặc sinh tập hợp chính tắc), không chỉ là hạt giống khởi tạo. Việc dùng Langevin thay vì Berendsen chính là vì Berendsen không sinh đúng tập hợp chính tắc.

Với hệ hỗn loạn (`lorenz`, `double_pendulum`, `billiards`), tất định không có nghĩa là dự đoán được: test kiểm tra **tính chất thống kê và bất biến** (số mũ Lyapunov dương, phân kỳ, hộp giới hạn) chứ không so khớp quỹ đạo từng điểm. Tương tự, `chaos_map` kiểm tra logistic ở `r = 2.8` hội tụ về điểm bất động `1 − 1/2.8` với `λ < 0`, còn ở `r = 4` có `λ > 0.3` và trung bình quỹ đạo xấp xỉ `0.5`.

## 5. Hiện tượng nổi lên: Physarum, Ising, BZ và Turing

Bốn ví dụ tiêu biểu cho thấy cùng một triết lý: **luật cục bộ đơn giản + phản hồi phi tuyến → trật tự toàn cục**.

- **Physarum (`slime_mold`):** chế độ `foraging` theo mô hình Jones 2010 với 3 cảm biến trước–trái–phải, lắng đọng pheromone, làm mờ 5 điểm `(4c + l + r + u + d)/8` và phân rã; sự cân bằng giữa lắng đọng và phân rã tự tổ chức thành mạng mạch nối các nguồn thức ăn. Chế độ `maze` dùng Tero–Nakagaki: giải áp suất bằng SOR 30 vòng rồi cập nhật độ dẫn `dD/dt = |Q|^γ − μD` với `γ > 1` tạo phân nhánh chọn lọc mạch. Chế độ `streaming` ghép Kuramoto `K = 0.8` với thích nghi bán kính theo ứng suất cắt `τ = |Q|/(r³ + 0.05)`. Chế độ `memory` thêm quen từng tác tử (`hab`) và cửa sổ dự đoán định kỳ (`anticipation`).
- **Ising (`ising`, `ising_3d`):** chuyển pha sắt từ–thuận từ xuất hiện từ việc lật spin cục bộ theo xác suất Boltzmann; test kiểm chứng hai pha và bước nhảy từ hóa `> 0.7`.
- **Belousov–Zhabotinsky và Turing (`reaction`):** reaction–diffusion sinh sóng xoắn ốc và vân Turing từ khuếch tán khác nhau của hai thành phần; test kiểm tra trường bị chặn (`Peak V ≤ 1.2`), khối lượng pha B tăng, `Coverage ∈ [0, 100]`, và ảnh render thực sự tiến hóa. `cahn_hilliard` là họ hàng gần với tách pha bán ẩn phổ.
- **Kuramoto (`kuramoto`):** mạng dao động pha trên vòng tròn đồng bộ khi `K` vượt ngưỡng, đo bằng tham số trật tự `R = |Σe^{iθ}|/N`.

Bài học phương pháp luận: hiện tượng nổi lên **không nên** được kiểm chứng bằng cách so khớp từng ô lưới hay từng tác tử (vì chúng phụ thuộc hạt giống và chi tiết rời rạc), mà bằng **chỉ số trật tự** và **xu hướng theo tham số**:

| Hiện tượng | Mô phỏng | Chỉ số trật tự / đo lường |
|---|---|---|
| Mạng Physarum | `slime_mold` | `Trail Mass`, `Food Reached`, `Active Veins`, `Path Length` |
| Đồng bộ dòng chảy | `slime_mold` (streaming) | `Sync Order`, `Mean Flow`, `Flow Reversal` |
| Từ tính | `ising`, `ising_3d` | Từ hóa `|m|` |
| Sóng phản ứng–khuếch tán | `reaction` | `Peak V`, `Coverage`, `V mass` |
| Đàn bầy | `boids` | Tham số trật tự định hướng (tăng `> 0.25`) |

## 6. Giới hạn mô hình và cách test mã hóa tuyên bố vật lý

Không mô phỏng nào trong Aether là "chân lý"; chúng là các mô hình có phạm vi áp dụng rõ ràng, và bộ test chính là bản đặc tả có thể chạy được của phạm vi đó:

- **SOR không hội tụ tuyệt đối:** `rayleigh_benard`/`rayleigh_taylor` chỉ chạy 10–12 vòng SOR mỗi bước nên `∇·u = 0` chỉ đạt xấp xỉ; `slime_mold` cố định 20–30 vòng. Mô hình vẫn hữu ích cho xu hướng đối lưu và số Nusselt, nhưng không dùng để khẳng định nghiệm chính xác của PDE.
- **LBM BGK với kẹp thủ công:** `fluid` ổn định phụ thuộc `ω` và kẹp `|u| ≤ 0.3`; không có bước chiếu áp suất riêng. Test vì vậy kiểm tra khối lượng thuốc nhuộm trôi `< 12%` và vận tốc hữu hạn, thay vì kiểm tra trường vận tốc khớp nghiệm Navier–Stokes.
- **SPH Euler hiện và EOS tuyến tính:** phụ thuộc trực tiếp vào `h` và độ cứng `k`, không symplectic.
- **RK4 không bảo toàn năng lượng dài hạn:** chỉ dùng cho hệ ngắn hoặc hệ hỗn loạn nơi sai số pha là đối tượng quan sát.
- **Rời rạc hóa đơn giản trong sinh học:** `slime_mold` dùng lưới toroidal cố định, bộ lọc 5 điểm thay vì Laplacian đầy đủ, và `anticipation` là cửa sổ cố định chứ chưa học pha thực sự — được ghi rõ trong tài liệu mô phỏng.

Cách các test "nói" vật lý rất đáng học: mỗi test thường ghép một **định luật bảo toàn**, một **ràng buộc biên/giới hạn** và một **tuyên bố định tính** trong cùng một hàm. Ví dụ `hard_disks` vừa khẳng định bảo toàn động năng (`< 1e-4`), vừa khẳng định nhiệt độ đúng (`|T − 1| < 1e-2`), vừa khẳng định có va chạm (`Collisions > 0`) và áp suất dương. `sandpile` khẳng định đúng số hạt cộng thêm (250), không mất hạt ra biên, và có đổ sập (`Total Topples > 0`). `celauto` khẳng định cả chu kỳ 2 của blinker lẫn tính bất động của khối 2×2. `falling_sand` khẳng định cát bảo toàn tuyệt đối và nước dập lửa tạo hơi nước. Một tuyên bố vật lý được mã hóa đầy đủ khi nó có cả **số bảo toàn**, **dấu/xu hướng**, và **điều kiện biên**.

## 7. Danh mục kiểm tra khi thiết kế một mô phỏng mới

1. **Xác định câu hỏi vật lý trước khi chọn lược đồ.** Cần bảo toàn năng lượng dài hạn? → symplectic (Verlet/leapfrog). Cần tính unita? → split-step Fourier. Cần bảo toàn hạt nguyên tử? → mô hình rời rạc. Cần trường trơn có biên phức tạp? → LBM/FDTD.
2. **Chọn độ chính xác số phù hợp.** Trường lưới dùng `f32` để tiết kiệm bộ nhớ/băng thông; tích phân quỹ đạo và hệ cần đo sai số pha dùng `f64`.
3. **Xác định bất biến kiểm chứng được** (năng lượng, chuẩn, khối lượng, xung lượng, hoàn lưu, số hạt) và đưa chúng vào `metrics()` ngay từ đầu.
4. **Tính ngưỡng ổn định từ lý thuyết** (CFL, `Δt ∝ Δx²/ν`, giới hạn `ω < 2`, `h` theo độ cứng) rồi cài `substeps` kẹp trần và kẹp trường phòng thủ.
5. **Quản lý thời gian khung tách khỏi thời gian vật lý:** chuẩn hóa theo `dt`/`time_scale`, dùng bộ tích lũy `acc` nếu cần, tránh để tốc độ mô phỏng phụ thuộc tốc độ khung hình.
6. **Tách tất định khỏi ngẫu nhiên:** seed xuyên suốt từ engine; dùng RNG có kiểm soát cho khởi tạo và Monte Carlo; ghi rõ đâu là nhiễu vật lý (Langevin, dephasing).
7. **Chọn chỉ số trật tự (order parameter) cho hiện tượng nổi lên** thay vì so khớp vi mô: từ hóa `|m|`, `Sync Order`, `Burned Fraction`, `Coverage`, `Food Reached`.
8. **Viết test ở biên, không chỉ ở giữa miền:** chạy ở `dt` lớn nhất, ở nhiệt độ thấp/cao, ở `decay` thấp/cao, với cùng seed và một tham số thay đổi.
9. **Kiểm tra cả tính hữu hạn và biên hình học:** mọi giá trị `is_finite()`, mọi điểm vẽ nằm trong khung, ảnh render có alpha 255 và không hằng số.
10. **Ghi rõ giới hạn và đơn giản hóa** trong tài liệu mô phỏng, đối chiếu trực tiếp với hằng số trong mã nguồn.
11. **Dùng `primary_metric` cho đại lượng vật lý trung tâm** để UI và bài test cùng đọc một nguồn sự thật duy nhất, tránh lệch định nghĩa giữa hiển thị và kiểm chứng.
12. **Tái lập được bằng preset + seed:** mỗi kịch bản kiểm chứng nên gắn với một preset cụ thể và một seed cố định để kết quả không phụ thuộc trạng thái UI.

## 8. Kết luận

Điều làm nên chất lượng của một bộ mô phỏng vật lý tính toán không phải là số lượng phương pháp số được cài đặt, mà là sự nhất quán giữa **phương trình, rời rạc hóa, đại lượng bảo toàn và tiêu chí kiểm chứng**. Aether đạt được điều đó bằng cách ép mọi mô phỏng vào cùng một giao diện `Simulation` (`step`, `metrics`, `primary_metric`, `apply_preset`, `render_field`/`render_drawlist`), biến mỗi định luật bảo toàn thành một chỉ số đo được, và biến mỗi tuyên bố vật lý thành một bài test tự động. Ba họ mô hình — rời rạc, liên tục, tác tử — không loại trừ nhau mà bổ sung cho nhau, mỗi họ trả lời một lớp câu hỏi và chịu những giới hạn đã biết. Người thiết kế mô phỏng giỏi không trốn tránh các giới hạn đó, mà đặt chúng ở nơi dễ thấy nhất: trong mã nguồn, trong chỉ số đo, và trong bộ kiểm chứng.
