# Động lực học phân tử Lennard-Jones (2D)

- **Mã mô phỏng:** `molecular_dynamics`
- **Danh mục:** Thống kê (Statistical)
- **Mô tả:** Chất lỏng Lennard-Jones 2D với tích phân Verlet vận tốc, bộ điều nhiệt và hàm phân bố xuyên tâm `g(r)`.
- **Phương trình nền tảng:** `U(r) = 4·ε·[(σ/r)^12 − (σ/r)^6]`, `F = 24·ε·[2·(σ/r)^12 − (σ/r)^6]/r^2 · dr`

## 1. Hiện tượng quan sát được trên màn hình

Trên màn hình là một hộp vuông 2D có biên tuần hoàn chứa từ 16 đến 400 hạt tròn. Mỗi hạt có màu chuyển từ xanh nhạt (vận tốc thấp) sang cam/đỏ (vận tốc cao) theo độ lớn vận tốc tức thời, chuẩn hóa theo `max(√(2·max(T, 0.05)), 0.4)`.

- **Khí:** các hạt chuyển động nhanh, va chạm lẻ tẻ rồi bay xa nhau, lấp đầy hộp.
- **Lỏng:** các hạt bám dính thành cụm linh động, liên tục đổi hàng xóm nhưng giữ mật độ khá đều.
- **Tinh thể:** các hạt dao động quanh vị trí cân bằng xếp thành mạng lục giác đều đặn.
- **Đồng tồn tại pha:** nửa trái hộp tụ thành pha đậm đặc/trật tự hơn, nửa phải loãng hơn; biên pha di chuyển khi hệ tiến hóa.
- **Co cụm:** các hạt ban đầu xếp xoắn ốc ở giữa hộp nhanh chóng co lại thành cụm đậm đặc do lực hút.

Khi bật `Show g(r)` và hộp có `L > 2`, màn hình hiển thị thêm các đoạn nối mờ giữa những cặp hạt ở gần nhau (bán kính `min(1.6, rc)`, tối đa 600 đoạn) và biểu đồ đường màu cam ở góc trên bên phải biểu diễn hàm phân bố xuyên tâm `g(r)`. Với tinh thể hoặc lỏng, `g(r)` có các đỉnh sắc nét (đỉnh đầu gần `r ≈ 1`); với khí, đường gần phẳng ở mức `1`.

## 2. Cơ chế vật lý và thuật toán

Mô phỏng dùng đơn vị rút gọn (`ε = σ = k_B = m = 1`) cho `N` hạt trong hộp vuông 2D cạnh `L = max(√(N / density), 3.0)` với điều kiện biên tuần hoàn (minimum-image convention: `dx ← dx − L·round(dx/L)`).

- **Thế và lực Lennard-Jones:** với mỗi cặp hạt có khoảng cách `r < rc = max(cutoff, 1.2)` và `r^2 ≥ 10^-12`, đặt `inv_r2 = 1 / max(r^2, 0.36)` (làm mềm lõi đẩy khi `r < 0.6`), `sr6 = inv_r2^3`, `sr12 = sr6^2`. Thế năng cặp là `u(r) = 4(sr12 − sr6) − u_cut`, trong đó `u_cut = 4(sr6c^2 − sr6c)` tại `rc` giúp thế năng liên tục về `0` ở biên cắt. Lực xuyên tâm có độ lớn hệ số `f_or = 24(2·sr12 − sr6)·inv_r2`, mỗi thành phần lực bị chặn cứng ở `FMAX = 450.0`. Đồng thời tích lũy virial `W = Σ (f_x·dx + f_y·dy)`.
- **Tích phân Verlet vận tốc (`step_verlet`):**
  1. Cập nhật nửa bước vận tốc: `v ← v + 0.5·h·F`.
  2. Dịch chuyển vị trí trên hộp tuần hoàn: `x ← (x + h·v) mod L`.
  3. Tính lại lực `F(x)`, thế năng `PE` và virial `W`.
  4. Cập nhật nửa bước vận tốc còn lại: `v ← v + 0.5·h·F`. Nếu `v^2` không hữu hạn hoặc `v^2 > 4·10^4`, co vận tốc về độ lớn `200.0`.
  5. Áp dụng bộ điều nhiệt, rồi tính `KE = Σ 0.5·v^2`, `T_inst = KE / N` (2D, `k_B = 1`), áp suất `P = (2·KE + W) / (2·L^2)`, tăng `Steps` và cập nhật `g(r)`.
- **Bước thời gian con (`step`):** mỗi khung hình tích lũy `accum += dt_frame · time_scale`, chạy tối đa 12 bước `step_verlet(h)` với `h = max(dt, 0.0005)`; nếu phần tích lũy vượt `12h` thì đặt lại `accum = 0`.
- **Bộ điều nhiệt:**
  - `berendsen`: với `ratio = temperature / T_inst` (khi `T_inst > 10^-8`), hệ số co giãn `λ = sqrt(max(1 + (h/0.18)(ratio − 1), 0.05))` kẹp trong `[0.7, 1.3]`, nhân toàn bộ vận tốc với `λ`.
  - `langevin`: `c1 = exp(−2.5·h)`, `c2 = sqrt((1 − c1^2)·temperature)`, cập nhật `v ← c1·v + c2·G` với `G` là nhiễu Gauss (Box–Muller).
  - `none`: không can thiệp vận tốc, nhằm bảo toàn năng lượng theo sơ đồ Verlet.
- **Khởi tạo và `g(r)`:** vận tốc được trừ vận tốc khối tâm (tổng động lượng bằng 0) rồi co giãn để `Σv^2 = 2·N·temperature` (nếu bằng 0 thì rải đều trong `[−√T, √T]`). Hàm `g(r)` chia miền `[0, rmax]` (`rmax = min(max(cutoff, 1.5), L/2)`) thành 48 khoảng đều, đếm cặp hạt (`i < j`, cộng 2), chuẩn hóa theo mật độ lý tưởng `2π·r_mid·dr` và mật độ trung bình `ρ = N/L^2`.
- **Tương tác chuột:** kéo chuột trái trong bán kính `2.2` để kéo một hạt (vận tốc tỉ lệ `12·dx`, chặn ở `14.0`); chuột phải (hoặc click trống) tạo xung lực đẩy các hạt trong bán kính `4.0` với vận tốc cộng thêm `5·(1 − d/4)/d · (dx, dy)`.

## 3. Bảng điều khiển và cấu hình mẫu

### Tham số điều khiển

| Khóa | Tên hiển thị | Kiểu / Miền (UI) | Mặc định | Ý nghĩa |
|---|---|---|---|---|
| `particle_count` | Số hạt | 16–400 (bước 1) | 140 | Số hạt `N` trong hộp; đổi giá trị sẽ khởi tạo lại hệ |
| `temperature` | Nhiệt độ (`T`) | 0.02–4.0 (bước 0.02) | 0.9 | Nhiệt độ mục tiêu cho khởi tạo và bộ điều nhiệt |
| `density` | Mật độ | 0.03–1.2 (bước 0.01) | 0.72 | Mật độ hạt `N/L^2`; đổi giá trị sẽ tính lại cạnh `L` và reset |
| `thermostat` | Bộ điều nhiệt | `berendsen` / `langevin` / `none` | `berendsen` | Kiểu điều nhiệt: co giãn vận tốc / nhiễu+cản / bảo toàn năng lượng |
| `cutoff` | Bán kính cắt (`σ`) | 1.8–4.0 (bước 0.1) | 2.5 | Bán kính tương tác `rc` và phạm vi hiển thị `g(r)` |
| `dt` | Bước thời gian | 0.001–0.015 (bước 0.0005) | 0.004 | Bước thời gian `h` của mỗi bước Verlet |
| `time_scale` | Tốc độ thời gian | 0.1–4.0 (bước 0.1) | 1.5 | Hệ số nhân thời gian mô phỏng theo mỗi khung hình |
| `show_gr` | Hiển thị `g(r)` | Bật / Tắt | `true` | Bật/tắt biểu đồ `g(r)` và đường nối cặp hạt gần nhau |
| `seed` | Hạt giống ngẫu nhiên | 1–9999 (bước 1) | 1337 | Hạt giống cho khởi tạo ngẫu nhiên và Langevin; đổi sẽ reset |

### Cấu hình mẫu (Presets)

Tất cả preset đều đặt lại `thermostat = berendsen` trước khi thiết lập tham số và khởi tạo:

| ID | Tên hiển thị | `density` | `temperature` | Bố trí ban đầu (`layout`) |
|---|---|---|---|---|
| `gas` | Khí | 0.08 | 1.8 | `0`: chia ô ngẫu nhiên toàn hộp |
| `liquid` | Lỏng | 0.72 | 0.9 | `0`: chia ô ngẫu nhiên toàn hộp |
| `crystal` | Tinh thể | 0.85 | 0.15 | `1`: mạng lục giác đều với hằng số `a = √(2/(√3·ρ))`, hàng so le `0.5a` |
| `coexistence` | Đồng tồn tại pha | 0.45 | 0.75 | `2`: nửa đầu xếp lưới trong nửa trái hộp, nửa sau rải ngẫu nhiên nửa phải |
| `cluster_collapse` | Co cụm | 0.12 | 0.25 | `3`: đĩa xoắn ốc góc vàng (`2.39996 rad`) quanh tâm hộp, bán kính `r0 ≤ 0.28L` |

## 4. Chỉ số đo lường và cách đọc

Bảng chỉ số hiển thị 6 giá trị:

1. **Temperature (`T_inst`)**: `KE / N` (3 chữ số thập phân) — nhiệt độ động học tức thời; dao động quanh giá trị mục tiêu khi bật thermostat, tăng/giảm tự do khi `thermostat = none`.
2. **Potential Energy (`PE`)**: tổng thế năng Lennard-Jones đã trừ `u_cut` (2 chữ số thập phân) — càng âm (đậm đặc/trật tự) thì liên kết càng mạnh.
3. **Kinetic Energy (`KE`)**: tổng động năng `Σ 0.5·v^2` (2 chữ số thập phân) — tỉ lệ trực tiếp với `T_inst` theo `KE = N·T_inst`.
4. **Total Energy (`PE + KE`)**: tổng năng lượng hệ (2 chữ số thập phân) — gần như bảo toàn khi `thermostat = none` và `dt` nhỏ; thay đổi có kiểm soát khi có thermostat.
5. **Pressure (`P`)**: `(2·KE + W)/(2·L^2)` (3 chữ số thập phân) — áp suất 2D; tăng khi nhiệt độ hoặc mật độ tăng, có thể âm ở trạng thái co cụm chịu lực hút.
6. **Steps**: tổng số bước Verlet đã thực hiện — dùng để theo dõi thời gian mô phỏng trôi qua và tốc độ chạy.

## 5. Gợi ý thí nghiệm

1. **Khảo sát chuyển pha qua nhiệt độ:** chọn preset `crystal` (`ρ = 0.85`, `T = 0.15`), quan sát đỉnh sắc của `g(r)` và vị trí hạt gần như cố định. Tăng dần `temperature` lên `0.5` rồi `1.5` (giữ `thermostat = berendsen`): hệ nóng chảy thành lỏng, các đỉnh `g(r)` nhòe dần. *Câu hỏi:* nhiệt độ nóng chảy xấp xỉ ở đâu và vì sao `g(r)` vẫn có đỉnh thứ hai, thứ ba dù đã lỏng?
2. **Kiểm tra bảo toàn năng lượng:** chọn preset `liquid`, chuyển `thermostat` sang `none`, ghi lại `Total Energy` ban đầu, sau đó giảm `dt` từ `0.015` xuống `0.001`. *Câu hỏi:* bước thời gian ảnh hưởng thế nào đến độ trôi của `Total Energy`? So sánh với khi dùng `berendsen` và `langevin`.
3. **Co cụm và tương tác kéo hạt:** chọn preset `cluster_collapse` (`ρ = 0.12`, `T = 0.25`, `thermostat = none` hoặc `langevin`), quan sát đĩa hạt co lại thành cụm và `PE` giảm mạnh. Thử dùng chuột trái kéo một hạt ra xa hoặc chuột phải tạo xung lực phá cụm. *Câu hỏi:* vì sao cụm tự giữ hình sau khi bị kích thích, và `g(r)` thay đổi thế nào khi cụm hình thành?

## 6. Hạn chế của mô hình

- Hệ mô phỏng 2D với đơn vị rút gọn `ε = σ = k_B = m = 1`, không mô phỏng trực tiếp vật liệu 3D hay đơn vị SI.
- Tương tác bị cắt tại `rc` và chỉ dịch thế năng (`u_cut`), bỏ qua hiệu chỉnh đuôi hút dài hạn cho năng lượng và áp suất.
- Lõi đẩy được làm mềm (`inv_r2 = 1/max(r^2, 0.36)`), lực bị chặn `FMAX = 450` và vận tốc bị chặn `200` để ổn định số học, làm sai lệch vật lý khi hạt tiến rất gần nhau hoặc va chạm năng lượng cực cao.
- Bộ điều nhiệt Berendsen chỉ là bộ điều khiển vận tốc mục vụ, không tái tạo đúng tập hợp chính tắc và thăng giáng nhiệt độ; chỉ Langevin có nhiễu ngẫu nhiên nhiệt.
- `g(r)` được tính lại tức thời ở mỗi bước (không lấy trung bình theo thời gian), nên biểu đồ có thể nhiễu khi `N` nhỏ hoặc `dt` lớn.
- Biên tuần hoàn không có thành rắn; mỗi khung hình giới hạn tối đa 12 bước con nên `time_scale` quá lớn có thể bỏ qua thời gian tích lũy.
