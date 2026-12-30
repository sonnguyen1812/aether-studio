# 10 Ý tưởng Dự án Nghiên cứu Nhỏ với Aether

Tài liệu gợi ý 10 đề tài nghiên cứu tính toán quy mô nhỏ, mỗi đề tài gắn trực tiếp với một hoặc hai mô phỏng, preset, thanh điều khiển và chỉ số đo hiện có trong Aether.

- **Thu thập dữ liệu CSV:** dùng nút **Xuất CSV** lịch sử chỉ số (`metric-history-<id>.csv`, cột `step,metric,value`), **Ghi lại** telemetry (`aether-recording-<id>-<ts>.csv`, cột `time_s,metric_key,value`, lấy mẫu mỗi 200 ms) hoặc **Export CSV** (`aether-<id>-telemetry.csv`, cột `timestamp_ms,iso_timestamp,<plotKey>`). Với các quét tham số tự động, dùng `aether-cli metrics <sim_id> --steps N --preset <preset> --format csv`.
- **Độ khó:** ★ (ngắn, 1–2 buổi) · ★★ (trung bình, cần quét tham số và làm sạch dữ liệu) · ★★★ (khó, cần phân tích thống kê hoặc co giãn nhiều lần chạy).

---

## 1. Tối ưu mạng mạch giải mê cung của nấm nhầy (`slime_mold` — `maze`)

- **Câu hỏi:** Tham số phi tuyến dòng chảy `flow_gamma` và tốc độ teo mạch `mortality` ảnh hưởng thế nào đến khả năng chọn đường ngắn nhất của mô hình Tero–Nakagaki?
- **Mô phỏng / preset:** `slime_mold`, chế độ `maze` (preset `maze`), lưới mê cung `48 × 32` có braid 35%.
- **Thiết kế thí nghiệm:** Quét `flow_gamma` trong `[1.0, 2.5]` (bước 0.25) và `mortality` trong `[0.05, 1.0]` (bước 0.1), giữ `time_scale = 1.0`; chạy mỗi cấu hình 120–300 bước, lặp 5 `seed` để lấy trung bình.
- **Chỉ số / CSV:** `Active Veins`, `Path Length`, `Mean Flow`, `Trail Mass` (độ dẫn trung bình `d`), `Steps`; xuất CSV lịch sử chỉ số.
- **Phân tích:** So sánh `Path Length` cuối kỳ với đường BFS ngắn nhất, tính tỉ lệ `Active Veins` còn lại theo thời gian; vẽ bản đồ nhiệt theo `(flow_gamma, mortality)`.
- **Kỳ vọng / độ khó:** `flow_gamma` cao khuếch đại chọn lọc mạch (ít `Active Veins` hơn, `Path Length` tiến gần đường ngắn nhất); `mortality` cao làm mạng thưa và dễ mất liên thông. Độ khó ★★.

## 2. Đồng bộ pha và đảo dòng trong shuttle streaming (`slime_mold` — `streaming`)

- **Câu hỏi:** Dòng chảy con thoi trong mạng mạch nấm nhầy đồng bộ pha Kuramoto (`K = 0.8`) và thích nghi bán kính theo ứng suất cắt ra sao khi thay đổi điều kiện khởi tạo?
- **Mô phỏng / preset:** `slime_mold`, chế độ `streaming` (preset `shuttle`), lưới `16 × 12` (192 nút, 356 cạnh).
- **Thiết kế thí nghiệm:** Chạy 60–120 bước với `time_scale = 1.0` qua nhiều `seed` khác nhau; lặp lại ở `time_scale = 0.5` và `2.0` để kiểm tra tính ổn định của số bước SOR và bước cập nhật pha.
- **Chỉ số / CSV:** `Mean Flow`, `Flow Reversal`, `Sync Order`, `Trail Mass` (bán kính trung bình `r`), `Steps`; ghi telemetry mỗi 200 ms để bắt chu kỳ đảo dòng.
- **Phân tích:** Tìm chu kỳ đổi dấu của `Flow Reversal`, tính thời gian hội tụ của `Sync Order` lên mức cao và phân bố `Trail Mass` quanh khoảng ổn định `0.4–1.5`.
- **Kỳ vọng / độ khó:** `Flow Reversal` dao động dương/âm tuần hoàn, `Sync Order` tăng do ghép Kuramoto, `r` tự điều chỉnh trong `[0.15, 2.2]`; lưu ý `stimulus_period` thuộc chế độ `memory`, không điều khiển `streaming`. Độ khó ★★.

## 3. Tái diễn Fermi–Pasta–Ulam–Tsingou và chia sẻ năng lượng (`fpu_chain`)

- **Câu hỏi:** Chu kỳ tái diễn Fermi (`Recurrence`) thay đổi thế nào theo độ phi tuyến bậc hai `alpha` và bậc bốn `beta` trên chuỗi 128 khối lượng?
- **Mô phỏng / preset:** `fpu_chain` với các preset `alpha_chain`, `beta_chain`, `recurrence` (và đối chứng `thermal`).
- **Thiết kế thí nghiệm:** Từ `alpha_chain`, quét `alpha` từ `0.0` đến `1.0` (bước 0.1) với `beta = 0`; từ `beta_chain`, quét `beta` từ `0.0` đến `1.0` (bước 0.1) với `alpha = 0`; giữ `damping = 0` và chạy đủ dài để thấy ít nhất một lần `Recurrence` phục hồi.
- **Chỉ số / CSV:** `Recurrence`, `Total Energy`, `Kinetic Energy`, `Potential Energy`, `Energy Drift`, `Max Displacement`, `Steps`; xuất lịch sử chỉ số CSV cho từng lần chạy.
- **Phân tích:** Xác định thời điểm và giá trị đỉnh của `Recurrence` gần `1.0`, ước lượng độ trôi năng lượng (`Energy Drift < 5%` kỳ vọng ở `damping = 0`) và so sánh thời gian gần equipartition giữa alpha và beta.
- **Kỳ vọng / độ khó:** Hệ yếu phi tuyến cho `Recurrence` giảm rồi hồi về gần `1.0`; tăng phi tuyến làm chu kỳ hồi phục ngắn/lệch hoặc trộn mạnh hơn; `damping > 0` làm `Total Energy` giảm đơn điệu. Độ khó ★.

## 4. Chuyển tiếp ballistic–khuếch tán của bước sóng lượng tử (`quantum_walk`)

- **Câu hỏi:** Mức dephasing `decoherence` làm mất tương tác giao thoa và chuyển lan truyền từ ballistic (`σ ~ t`) sang khuếch tán (`σ ~ √t`) như thế nào?
- **Mô phỏng / preset:** `quantum_walk` với `hadamard_ballistic` (đối chứng), `decoherent` (`decoherence = 0.12`) và `localized` (Zeno-like, `coin_angle = 0.001`).
- **Thiết kế thí nghiệm:** Bắt đầu từ `hadamard_ballistic`, quét `decoherence` từ `0.0` đến `0.3` (bước 0.025), giữ `time_scale = 1.0`; ghi dữ liệu theo `Steps` trước khi gói chạm biên hấp thụ 256 site.
- **Chỉ số / CSV:** `Spread (σ)`, `Mean Position`, `Norm`, `Peak Probability`, `Inverse IPR`, `Entropy`, `Steps`; xuất CSV lịch sử chỉ số.
- **Phân tích:** Hồi quy `log(Spread)` theo `log(Steps)` để ước lượng số mũ `α` trong `σ ~ t^α`; theo dõi `Norm` (kỳ vọng giữ `~1.0` khi chưa chạm biên) và `Entropy`/`Inverse IPR`.
- **Kỳ vọng / độ khó:** `decoherence = 0` cho `α ≈ 1` (ballistic); `decoherence` lớn giảm `α` về gần `0.5` (khuếch tán) đồng thời tăng `Entropy`; `localized` giữ `Spread` nhỏ. Độ khó ★★.

## 5. Giản đồ pha và thang đo tới hạn của mô hình Ising 2D (`ising`)

- **Câu hỏi:** Chuyển pha sắt từ–thuận từ quanh `T_c = 2.269 J/k_B` biểu hiện thế nào qua `|Magnetization|`, năng lượng trên spin và mật độ vách miền trên lưới `96 × 96`?
- **Mô phỏng / preset:** `ising` với các preset `ferromagnetic` (`T = 1.2`), `critical` (`T = 2.269`), `paramagnetic` (`T = 4.5`), `domain_wall` (`T = 1.5`) và `nucleation` (`T = 2.0, H = 0.35`).
- **Thiết kế thí nghiệm:** Giữ `coupling = 1.0`, `sweep_speed = 12`; quét `temperature` từ `0.2` đến `5.0` (bước 0.1–0.2) với `field = 0`, mỗi điểm chạy đủ lâu sau giai đoạn làm nóng/ủ để giảm phụ thuộc khởi tạo; lặp 3–5 `seed`.
- **Chỉ số / CSV:** `Magnetization`, `|Magnetization|`, `Energy / spin`, `Domain walls`, `Temperature / Field`; ghi lại telemetry để theo dõi thăng giáng tại `T_c`.
- **Phân tích:** Vẽ `|m|(T)` và `Energy / spin(T)`, xác định vùng chuyển tiếp quanh `T_c`; kiểm tra `Domain walls` tăng mạnh ở `critical`; so sánh `sweep_mode = checkerboard` và `random` ở cùng số bước.
- **Kỳ vọng / độ khó:** `T < T_c` có `|m|` lớn và ít vách miền; `T ≈ T_c` có thăng giáng lớn do chậm tới hạn; `T > T_c` có `|m| ≈ 0`. Độ khó ★★.

## 6. Ngưỡng khởi phát đối lưu Rayleigh–Bénard (`rayleigh_benard`)

- **Câu hỏi:** Trên lưới `96 × 64` của Aether, đối lưu bắt đầu vượt ngưỡng dẫn nhiệt ở `Ra_c ≈ 1708` như thế nào khi quét `rayleigh` và độ nhớt?
- **Mô phỏng / preset:** `rayleigh_benard` với `conduction` (`Ra = 1000`), `onset` (`Ra = 1800`), `rolls` (`Ra = 8000`), `plumes` (`Ra = 15000`) và `turbulent` (`Ra = 40000`).
- **Thiết kế thí nghiệm:** Từ `conduction`, quét `rayleigh` từ `500` đến `4000` (bước 250) với `buoyancy = 1.0`, `viscosity = 0.1`, `diffusion = 0.1`; sau đó so sánh các preset cao hơn với `view_mode = temp, vorticity, speed`.
- **Chỉ số / CSV:** `Nusselt Number`, `Max Speed`, `Kinetic Energy`, `Steps`; ghi telemetry để tìm thời điểm `Kinetic Energy` bật khỏi mức gần 0.
- **Phân tích:** Vẽ `Kinetic Energy` và `Nusselt Number` theo `rayleigh`; xác định khoảng chuyển tiếp nơi động năng tăng rõ và đối chiếu với `Ra_c ≈ 1708`; kiểm tra chuyển từ cuộn ổn định sang plume rối.
- **Kỳ vọng / độ khó:** Dưới ngưỡng `Kinetic Energy ≈ 0` và `Nusselt Number ≈ 1`; trên ngưỡng xuất hiện cuộn đối lưu, `Kinetic Energy` và `Nusselt Number` tăng theo `rayleigh`; `turbulent` có `Max Speed` và thăng giáng lớn. Độ khó ★★.

## 7. Cộng hưởng quỹ đạo và khoảng trống Kirkwood (`orbital_resonance`)

- **Câu hỏi:** Khối lượng hành tinh `planet_mass` và bán kính quỹ đạo `planet_radius` định hình các khoảng trống cộng hưởng 2:1, 3:1, 3:2 và cụm Trojan như thế nào?
- **Mô phỏng / preset:** `orbital_resonance` với `kirkwood`, `trojan`, `plutinos` (`r ≈ 3.9` cho hành tinh `R_p = 2.5`), `inner_belt` và `scattered`.
- **Thiết kế thí nghiệm:** Từ `kirkwood`, quét `planet_mass` từ `0.0005` đến `0.01` (bước 0.0005–0.001) ở `asteroids = 300`, `planet_radius = 2.5`; lặp lại với `trojan` và `plutinos` ở cùng các mức `planet_mass`; dùng `seed` khác nhau để kiểm tra độ ổn định.
- **Chỉ số / CSV:** `Mean Radius`, `Resonant Fraction`, `Steps`; xuất CSV lịch sử chỉ số theo từng lần chạy.
- **Phân tích:** Theo dõi `Mean Radius` giảm khi các tiểu hành tinh bị đẩy khỏi vùng cộng hưởng; so sánh `Resonant Fraction` giữa `kirkwood`, `plutinos` và `trojan` theo `planet_mass`; đối chiếu vị trí hốc với tỉ số `R_p / r = 2, 3, 1.5`.
- **Kỳ vọng / độ khó:** `planet_mass` tăng làm khoảng trống rộng hơn và `Resonant Fraction` thay đổi rõ; `trojan` giữ cụm quanh `L4` tốt hơn ở khối lượng nhỏ; `scattered` cho tán xạ hỗn loạn. Độ khó ★★.

## 8. Chọn lọc hình thái hoa văn Turing (`turing`)

- **Câu hỏi:** Tỉ số khuếch tán `diff_h / diff_a`, `feed_rate` và `decay_rate` chọn lọc chấm, sọc, mê lộ hay lỗ đảo ngược như thế nào trong mô hình Gierer–Meinhardt?
- **Mô phỏng / preset:** `turing` với `spots`, `stripes`, `labyrinth`, `holes` và `self_rep` (tự nhân bản chấm).
- **Thiết kế thí nghiệm:** Từ `spots`, quét `feed_rate` trong `[0.02, 0.16]` (bước 0.01) và `decay_rate` trong `[0.015, 0.055]` (bước 0.005) với `diff_a = 0.15`, `diff_h = 0.8`, `saturation = 0.05`; cố định `seed` hoặc lặp 3 `seed` cho mỗi điểm.
- **Chỉ số / CSV:** `Pattern Contrast`, `Activator Mass`, `Steps`; ghi lại lịch sử chỉ số để xác định thời gian bão hòa hoa văn.
- **Phân tích:** Vẽ bản đồ pha theo `(feed_rate, decay_rate)` với màu là `Pattern Contrast` và nhãn hình thái quan sát được; so sánh `diff_h / diff_a` giữa các preset (`8.0` ở `spots`, `5.0` ở `stripes`, `6.0` ở `labyrinth`).
- **Kỳ vọng / độ khó:** `diff_h > diff_a` là điều kiện bất ổn khuếch tán; tăng `feed_rate`/giảm `decay_rate` đẩy từ đồng nhất sang chấm, sọc, mê lộ/lỗ; `self_rep` cho các chấm lớn tách đôi. Độ khó ★★.

## 9. Đồng bộ mạng nơ-ron Izhikevich (`izhikevich_network`)

- **Câu hỏi:** Ngưỡng ghép synapse `coupling` và mức nhiễu `noise` điều khiển chuyển tiếp từ phát xung bất đồng bộ sang bùng nổ đồng bộ trong mạng 100 nơ-ron như thế nào?
- **Mô phỏng / preset:** `izhikevich_network` với `tonic_spiking`, `synchronized_burst`, `asynchronous`, `chattering` và `fast_spiking`.
- **Thiết kế thí nghiệm:** Từ `synchronized_burst`, quét `coupling` từ `0.0` đến `2.0` (bước 0.1) ở `noise = 1.0`; sau đó quét `noise` từ `0.0` đến `5.0` (bước 0.25) ở `coupling` cố định; giữ `excitatory_ratio = 0.8`, `input_current = 5.0`, lặp 5 `seed`.
- **Chỉ số / CSV:** `Firing Rate`, `Sync Index`, `Mean Voltage`, `Steps`; ghi telemetry mỗi 200 ms hoặc xuất CSV lịch sử chỉ số.
- **Phân tích:** Tính trung bình và độ lệch chuẩn của `Sync Index` theo `coupling` và `noise`; xác định ngưỡng `coupling` nơi `Sync Index` chuyển sang mức cao bền vững; kiểm tra `Firing Rate` ở `fast_spiking` so với `tonic_spiking`.
- **Kỳ vọng / độ khó:** `coupling` thấp hoặc `noise` cao giữ `Sync Index` thấp (`asynchronous`); `coupling` tăng kích hoạt bùng nổ đồng bộ toàn mạng; `input_current` thấp có thể tắt hoạt động. Độ khó ★★.

## 10. Giao thoa điện từ 2D Maxwell FDTD (`maxwell_2d`)

- **Câu hỏi:** Tần số nguồn `frequency` và hằng số điện môi `epsilon_obs` thay đổi khoảng vân giao thoa, năng lượng trường và hiệu ứng thấu kính điện môi như thế nào?
- **Mô phỏng / preset:** `maxwell_2d` với `double_slit`, `lens`, `waveguide`, `cavity` và `scattering` trên lưới `128 × 96`.
- **Thiết kế thí nghiệm:** Ở `double_slit` với `source_mode = cw`, quét `frequency` từ `6.0` đến `30.0` (bước 1.0) ở `epsilon_bg = 1.0`, `epsilon_obs = 4.0`; sau đó ở `lens`, vẽ cùng một thấu kính bằng chuột phải với `epsilon_obs = 6.0` và so sánh xung (`source_mode = pulse`) với mặt phẳng điện môi.
- **Chỉ số / CSV:** `Field Energy`, `Max |Ez|`, `Steps`; ghi telemetry và lưu ảnh chụp từng chế độ `view_mode = ez, hy, energy` vào Sổ thí nghiệm.
- **Phân tích:** Xác định thời điểm `Field Energy` đạt bão hòa ở chế độ CW, đo chu kỳ dao động của `Max |Ez|` theo `frequency`; ở `double_slit`, đối chiếu khoảng vân quan sát với bước sóng tỉ lệ nghịch với `frequency`; kiểm tra `cavity` có cộng hưởng đứng thông qua dao động `Field Energy`.
- **Kỳ vọng / độ khó:** Tăng `frequency` làm khoảng vân hẹp lại; `epsilon_obs` cao làm chậm pha cục bộ (`v = c / sqrt(ε)`) và bẻ cong sóng; `lens` hội tụ sóng truyền qua; `waveguide` và `cavity` cho dạng sóng đứng. Độ khó ★★.

---

## Ghi chú triển khai chung

- Mỗi đề tài nên lưu cấu hình tham số, `seed`, preset và ảnh chụp trong **Sổ thí nghiệm**; xuất cả `metric-history-<id>.csv` (theo `step`) và `aether-recording-<id>-<ts>.csv` (theo `time_s`, mẫu 200 ms) khi cần phân tích động học theo thời gian.
- Với các quét tham số lặp lại, dùng `aether-cli metrics <sim_id> --steps N --preset <preset> --format csv` để thu `key,value` nhất quán, rồi tổng hợp bằng bảng tính hoặc Python.
- Giới hạn cần lưu ý: lưới và bước thời gian cố định trong từng mô phỏng, nhiễu ngẫu nhiên phụ thuộc `seed`, nên mọi kết luận định lượng cần lặp nhiều `seed` và ghi rõ điều kiện chạy.
