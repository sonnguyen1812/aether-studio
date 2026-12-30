# Bài học rút ra khi xây dựng Aether

Tài liệu tổng hợp các bài học thực tiễn sau hành trình phát triển **Aether** — studio vật lý tính toán viết bằng Rust + WebAssembly với 89 mô phỏng trên 22 lĩnh vực. Các bài học được đúc rút trực tiếp từ mã nguồn (`crates/aether-core/src/sims/`), bộ kiểm chứng (`crates/aether-core/tests/physics_validation.rs`), nhật ký phát triển và đợt rà soát mô hình *Physarum polycephalum*.

## 1. Vật lý trước, thuật toán sau

- **Câu hỏi vật lý quyết định họ mô hình, không phải sở thích lập trình.** Cần bảo toàn năng lượng dài hạn thì dùng bộ tích phân symplectic (Verlet/leapfrog cho `nbody`, `molecular_dynamics`, `three_body`); cần tính unita thì dùng split-step Fourier (`quantum`, `gpe`); cần bảo toàn nguyên tử từng hạt thì dùng mô hình rời rạc (`celauto`, `falling_sand`, `sandpile`); cần biên phức tạp và bảo toàn khối lượng cục bộ thì dùng LBM D2Q9 (`fluid`).
- **Chọn đúng đại lượng được bảo toàn chính xác.** `fluid` dùng LBM trong khi `rayleigh_benard` và `rayleigh_taylor` dùng hàm dòng–độ xoáy với SOR — cùng là môi trường liên tục nhưng đánh đổi khác nhau giữa bảo toàn khối lượng cục bộ và trường vận tốc trơn để đo số Nusselt.
- **Hiểu rõ giới hạn của từng lược đồ ngay từ đầu.** RK4 bậc 4 nhưng không symplectic nên chỉ phù hợp cho hệ ngắn hoặc hệ hỗn loạn (`lorenz`, `chua`) nơi sai số pha là đối tượng quan sát; velocity Verlet giữ năng lượng dao động có biên thay vì trôi tuyến tính.
- **Tách thời gian khung khỏi thời gian vật lý.** Mỗi mô phỏng phải chuẩn hóa theo `dt` và `time_scale`, dùng bộ tích lũy hoặc chia bước con để tốc độ mô phỏng không phụ thuộc tốc độ khung hình.
- **Ba họ mô hình bổ sung cho nhau, không loại trừ nhau.** Mô hình rời rạc (`celauto`, `falling_sand`, `sandpile`) bảo toàn nguyên tử và dễ hiểu nhưng kém đẳng hướng trên lưới vuông; trường liên tục (`wave`, `fluid`, `quantum`) dùng ngôn ngữ đạo hàm riêng nhưng bị ràng buộc CFL; tác tử (`nbody`, `sph`, `slime_mold`) tạo hiện tượng nổi lên từ tương tác cục bộ nhưng chịu nhiễu thống kê và chi phí tìm cặp.

## 2. Kiểm chứng là bản đặc tả chạy được của tuyên bố vật lý

- **Biến định luật bảo toàn thành chỉ số đo và bài test.** Mỗi bất biến (năng lượng `nbody` trôi `< 0.02`, chuẩn `⟨ψ|ψ⟩` trôi `< 1e-4` trong `quantum`, động năng `hard_disks` lệch `< 1e-4`, tổng hoàn lưu `vortex` bằng 0) được đưa vào `metrics()` và kiểm chứng tự động trong `physics_validation.rs`.
- **Phân biệt bất biến chính xác và xấp xỉ có ngưỡng.** Với mô phỏng cố tình không bảo toàn (`reaction`, `wildfire`, `erosion`), test chuyển sang kiểm tra biên (`Max Height ≤ 4`, `Peak V ≤ 1.2`) và xu hướng định tính thay vì đẳng thức bảo toàn.
- **Một tuyên bố vật lý đầy đủ cần cả số bảo toàn, dấu/xu hướng và điều kiện biên.** Ví dụ `hard_disks` kiểm tra đồng thời bảo toàn động năng, nhiệt độ đúng, có va chạm (`Collisions > 0`) và áp suất dương; `sandpile` kiểm tra đúng 250 hạt, không mất hạt ra biên và có đổ sập (`Total Topples > 0`).
- **Không so khớp vi mô với hiện tượng nổi lên.** Với Physarum, Ising, BZ và Turing, hãy kiểm tra chỉ số trật tự (`Sync Order`, `|m|`, `Coverage`, `Food Reached`) và xu hướng theo tham số thay vì từng ô lưới phụ thuộc hạt giống.
- **Thử ở biên ổn định, không chỉ ở giữa miền an toàn.** `wave_is_stable_at_max_dt_over_200_steps` chạy đúng ở `dt = 0.05` suốt 200 bước rồi kiểm tra năng lượng hữu hạn, biên độ đỉnh `< 50` và ảnh render không hằng số.
- **Dùng cùng một seed để làm so sánh có kiểm soát.** `wildfire` dựng hai kịch bản cùng `seed = 7`, chỉ khác `moisture` (0.0 so với 0.95), để chứng minh đám cháy khô lan rộng hơn đám cháy ẩm.
- **Gắn mỗi kịch bản với preset và seed cố định.** Nhờ đó kết quả kiểm chứng không phụ thuộc trạng thái UI hay lịch sử thao tác của người dùng, đồng thời giúp chạy lại tự động bằng CLI hoặc test.
- **Hỗn loạn tất định không có nghĩa là dự đoán được từng điểm.** Với `lorenz`, `double_pendulum` hay `billiards`, test kiểm tra tính chất thống kê và bất biến (số mũ Lyapunov dương, hộp giới hạn, phân kỳ quỹ đạo) thay vì so khớp tọa độ từng bước.

## 3. Ổn định số học và rào chắn phòng thủ

- **Tính ngưỡng ổn định từ lý thuyết từng lược đồ.** FDTD Yee kẹp hệ số Courant `s ≤ 0.95` và `h ≤ 0.7/(√2·C)`; sóng 2D chọn `n_sub = ceil(c·Δt / 0.45)`; khuếch tán–đối lưu chọn `h_max = min(0.18·Δx²/ν, 0.02)`; LBM yêu cầu `ω < 2`.
- **Chia bước con thích ứng và kẹp trần số bước.** Vì `dt` đến từ engine ở nhịp 60 Hz và người dùng có thể kéo `time_scale`, mỗi mô phỏng tự chia `substeps` (thường kẹp 1–64; MD kẹp 12; Ising 10–24 sweep/khung) để cân bằng độ chính xác và tính tương tác 60 FPS.
- **Kẹp trường phòng thủ để một cú kéo thanh trượt không làm sập khung hình.** `maxwell_2d` kẹp `E_z ∈ ±20`, `fluid` kẹp `|u| ≤ 0.3`, `sph` kẹp tốc độ `900` và `dt ∈ [1e-4, 0.02]`, `rayleigh_taylor` kẹp `|ψ| ≤ 500`. Đây là rào chắn cuối, không thay thế điều kiện ổn định.
- **Kiểm tra hữu hạn và giới hạn hình học ở mọi tầng.** Mọi giá trị phải `is_finite()`, mọi điểm vẽ nằm trong khung, ảnh render có alpha 255 và không hằng số; bộ `fuzz` và `validate` của CLI bắt các trường hợp biên này.
- **Tách tất định khỏi ngẫu nhiên vật lý.** Truyền `seed` xuyên suốt từ `AetherEngine::create` vào từng mô phỏng; dùng LCG có kiểm soát cho khởi tạo và Monte Carlo, nhưng ghi rõ đâu là nhiễu vật lý thực sự (Langevin thermostat trong `molecular_dynamics`, dephasing trong `quantum_walk`).
- **Dùng `primary_metric` làm nguồn sự thật duy nhất.** Cả giao diện hiển thị lẫn bài test đều đọc cùng một đại lượng vật lý trung tâm, tránh tình trạng nhãn hiển thị và công thức kiểm chứng lệch nhau theo thời gian.
- **Quản lý trạng thái mô phỏng rõ ràng khi chuyển chế độ.** Việc đặt lại trường khi đổi preset hoặc `behavior_mode` (như trong `slime_mold`) phải được kiểm soát và ghi rõ, tránh để dữ liệu cũ rò rỉ sang kịch bản mới.

## 4. Trải nghiệm song ngữ và giải thích hiện tượng

- **Đặt tiếng Việt làm mặc định, không phải bản dịch phụ.** Toàn bộ giao diện, tên, mô tả, nhãn tham số và preset đều có bản song ngữ VI/EN (`web/i18n.js`, `i18n_ui.js`, `i18n_sims_1.js`…`i18n_sims_6.js`), chuyển đổi bằng nút thanh trên, phím `L`, tham số `?lang=vi|en` và lưu trong `localStorage`.
- **Giải thích cơ chế vật lý ngay cạnh mô phỏng.** Panel "Hiện tượng & Giải thích" (`explain_vi`/`explain_en`, `aria-live="polite"`) trả lời câu hỏi *đang thấy gì và nên thử gì*, biến người xem thụ động thành người khám phá có định hướng.
- **Đưa kiểm thử vào chính bản địa hóa.** `tests/i18n_check.mjs` kiểm tra độ phủ cho tối thiểu 83 mô phỏng, độ dài tối thiểu của `explain_vi`/`explain_en`, đồng khóa `UI_STRINGS` en/vi và đủ 12 phím tắt — ngăn tài liệu và giao diện trôi lệch khi thêm mô phỏng.
- **Công cụ phân tích giúp biến quan sát thành dữ liệu.** Biểu đồ lịch sử chỉ số, xuất CSV/PNG, liên kết URL deep-link chia sẻ kèm seed/tham số và Sổ thí nghiệm giúp người dùng tái lập và so sánh thí nghiệm thay vì chỉ nhìn ảnh động.
- **Điều hướng nhanh và trợ năng là tính năng cốt lõi.** Bảng lệnh `Ctrl+K`, tìm kiếm cả tiếng Việt lẫn tiếng Anh (`/`), nhóm Gần đây, đánh dấu yêu thích (`S`), phím tắt đầy đủ (`Space`, `R`, `.`, `F`, `T`, `1`–`9`, `[`/`]`, `P`, `L`, `?`, `Esc`), theme sáng Archive Paper và `aria-live` giúp studio dùng được lâu dài trong lớp học và tự học.
- **Thiết kế tối giản, tiết chế về hình ảnh.** Giao diện tối "Oxidized Copper & Cyanotype" với font tự lưu trữ Newsreader và IBM Plex đặt mô phỏng và số liệu lên hàng đầu thay vì trang trí gây nhiễu.

## 5. Trung thực về mô hình và đánh đổi hiệu năng

- **Không mô phỏng nào là "chân lý"; ghi rõ giới hạn ngay trong mã và tài liệu.** Ví dụ `fluid` dùng LBM BGK với kẹp thủ công nên test chỉ khẳng định khối lượng thuốc nhuộm trôi `< 12%` và vận tốc hữu hạn, không tuyên bố khớp nghiệm Navier–Stokes đầy đủ.
- **Rà soát khoa học độc lập phát hiện khoảng cách giữa tên gọi và cơ chế.** Đợt review `slime_mold` chỉ ra rằng bốn chế độ (`foraging`, `maze`, `streaming`, `memory`) thực chất là bốn mô hình hiện tượng luận tách rời, `maze` trung thành nhất với Tero–Nakagaki (2007) nhưng chưa tái hiện mạng tối ưu 36 ga Tokyo (Tero 2010), còn `anticipation` chỉ là cờ thời gian chứ chưa phải bộ dự đoán pha. Ghi nhận thẳng thắn các điểm này giúp người dùng không hiểu sai phạm vi mô hình.
- **SOR cố định vòng là đánh đổi có ý thức.** `rayleigh_benard`/`rayleigh_taylor` chỉ chạy 10–12 vòng SOR và `slime_mold` chạy 20–30 vòng mỗi bước nên `∇·u = 0` chỉ đạt xấp xỉ; cần ghi rõ khi nào đủ cho xu hướng định tính và khi nào cần kiểm tra phần dư hội tụ.
- **Hiệu năng đạt được nhờ chọn cấu trúc dữ liệu đúng chỗ và lưới nội bộ cố định.** Barnes-Hut quadtree kết hợp leapfrog cho `nbody`, spatial hash grid cho `sph`, lưới cố định 128×128 cho split-step Fourier, lưới nội bộ giới hạn cho `physarum`/`reaction`/`celauto`, cùng `f32` cho trường lưới và `f64` cho quỹ đạo cần đo sai số pha.
- **Không phụ thuộc crate ngoài nhưng vẫn đủ năng lực.** Tự viết C ABI WASM (không `wasm-bindgen`), `DrawList` phẳng, FFT radix-2, RNG có seed và HTTP server bằng Rust thuần giữ kích thước gọn, dễ kiểm toán và cho phép JavaScript đọc trực tiếp bộ nhớ tuyến tính zero-copy.
- **Cẩn trọng khi mở rộng ABI WASM.** `tests/wasm_abi.mjs` kiểm tra giới hạn bộ đệm nháp 4096 byte và việc tạo lại typed-array view khi bộ nhớ WASM phát triển — một lỗi kinh điển dễ làm hỏng studio trình duyệt.
- **Lựa chọn mô hình phải tính cả chi phí tương tác thời gian thực.** Các mô phỏng nặng (`nbody`, `sph`, `fluid`) đều có phương án tăng tốc không gian hoặc lưới cố định để duy nhất giữ được trải nghiệm mượt trên trình duyệt mà vẫn giữ đủ độ trung thực định tính.
- **Đo hiệu năng bằng công cụ lặp lại được.** `aether-cli bench-suite` ghi nhận `min`/`median`/`mean` ms mỗi bước, thời gian render và kích thước bộ đệm; `convergence` kiểm tra bậc RK4/Verlet, co giãn FFT và trôi năng lượng hình số 8, biến tối ưu hiệu năng thành quy trình có số liệu.

## 6. Tài liệu là một phần của sản phẩm

- **Tài liệu song hành VI/EN ở mọi tầng.** Từ hướng dẫn người dùng, 89 trang mô phỏng (`docs/sims-vi/`), chuyên đề sâu, bài tập, giáo án giảng dạy, sổ tay thí nghiệm, đề thi mẫu đến tài liệu kỹ thuật (`architecture.md`, `physics.md`, `testing.md`, `numerical-methods.md`, `wasm-internals.md`).
- **Đồng bộ số liệu xuyên tài liệu (doc drift reconciliation).** Con số **89 mô phỏng** và danh sách lĩnh vực được đối chiếu nhất quán giữa `README.md`, `README.vi.md`, `CHANGELOG.md`, `docs/physics-catalog.md`, `docs/architecture.md` và `docs/roadmap.md`.
- **Tài liệu phải khớp hằng số trong mã nguồn.** Mỗi bài viết về mô hình nên đối chiếu trực tiếp với `crates/aether-core/src/sims/` và chỉ rõ đơn giản hóa (lưới toroidal cố định, bộ lọc 5 điểm, cửa sổ dự đoán cố định) thay vì che giấu.
- **Phân biệt rõ đề xuất và cam kết.** `docs/roadmap.md` ghi rõ các mục tương lai (SIMD128, WebGPU/Web Workers, nấm nhầy dinh dưỡng thích nghi, SRHD) chỉ là ứng viên, chưa lên lịch.
- **Nhật ký phát triển trung thực về mốc thời gian.** Khi `CHANGELOG.md` không ghi ngày phát hành hay hash commit, `docs/nhat-ky-phat-trien-vi.md` tổng hợp theo Phase/Wave và trạng thái mã nguồn, không suy diễn mốc thời gian ngoài dữ liệu.
- **Kiểm thử nhiều tầng bảo vệ tài liệu không bị lỗi thời.** `cargo test --workspace` kiểm chứng lõi Rust, `tests/wasm_abi.mjs` kiểm chứng ABI WASM, `tests/i18n_check.mjs` kiểm chứng độ phủ ngôn ngữ và `tests/ui_e2e.mjs` kiểm tra khởi động, chuyển ngôn ngữ cùng lỗi console trên trình duyệt thật.
- **Tự động hóa kiểm tra tổng hợp.** `tools/check-all.ps1` (cùng các lệnh `validate`, `fuzz 8`, `gallery`, `report`) giúp chạy lại toàn bộ chuỗi kiểm chứng trước mỗi mốc phát hành thay vì kiểm tra thủ công rời rạc.

## 7. Danh mục kiểm tra nhanh khi thêm mô phỏng mới

1. **Xác định câu hỏi vật lý và họ mô hình** trước khi chọn lược đồ số.
2. **Chọn độ chính xác số phù hợp:** `f32` cho trường lưới, `f64` cho quỹ đạo và hệ đo sai số pha.
3. **Đưa bất biến kiểm chứng được vào `metrics()` và `primary_metric`** ngay từ đầu.
4. **Tính ngưỡng ổn định từ lý thuyết**, cài `substeps` kẹp trần và kẹp trường phòng thủ.
5. **Viết test ở biên** (dt lớn nhất, nhiệt độ thấp/cao, cùng seed) kèm kiểm tra hữu hạn, biên hình học và ảnh render không hằng số.
6. **Thêm bản dịch VI/EN đầy đủ** (`explain_vi`/`explain_en`, nhãn, preset) và chạy `tests/i18n_check.mjs`.
7. **Ghi rõ giới hạn và đơn giản hóa** trong tài liệu mô phỏng, đối chiếu trực tiếp với hằng số trong mã nguồn.

## 8. Tóm tắt

Chất lượng của một studio vật lý tính toán không nằm ở số lượng thuật toán được cài đặt, mà ở sự nhất quán giữa **phương trình, rời rạc hóa, đại lượng bảo toàn, tiêu chí kiểm chứng và cách giải thích cho người dùng**. Aether giữ được sự nhất quán đó bằng cách ép mọi mô phỏng vào cùng giao diện `Simulation` (`step`, `metrics`, `primary_metric`, `apply_preset`, `render_field`/`render_drawlist`), biến mỗi định luật bảo toàn thành chỉ số đo, mỗi tuyên bố vật lý thành bài test tự động, và mỗi giới hạn mô hình thành một ghi chú trung thực trong mã lẫn tài liệu.
