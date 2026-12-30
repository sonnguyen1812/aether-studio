# Tự động thể liên tục Lenia (Lenia Continuous Automata)

- **Mã mô phỏng:** `lenia`
- **Danh mục:** Hoa văn (Patterns)
- **Phương trình hiển thị trong META:** `A(t+1) = clamp(A + dt * (2*exp(-((K*A - mu)/sigma)^2) - 1), 0, 1)`
- **Bảng màu mặc định:** `copper`

## 1. Hiện tượng quan sát được trên màn hình

Trường sự sống `A(x, y) ∈ [0, 1]` hiển thị trên lưới 2D với bảng màu đồng `copper` (nền tối cho vùng rỗng, sáng dần lên tông cam đồng khi giá trị tiến gần 1). Không có ô rời rạc như Game of Life mà mọi giá trị biến thiên liên tục, tạo ra các sinh vật dạng đốm, vòng, vệt bơi uốn lượn như Orbium hay Tàu lượn tự di chuyển trên biên tuần hoàn, hoặc các mạng lưới mê cung và cụm bong bóng tự tổ chức.

Tùy tổ hợp tham số `μ`, `σ`, bán kính hạt nhân `R` và mẫu gieo ban đầu, hệ có thể tiến hóa thành sinh vật ổn định bơi vòng quanh khung, phân rã về nền tối hoặc loang thành hoa văn lốm đốm. Người dùng có thể giữ chuột trái để vẽ thêm sự sống (nội suy nét cọ mượt theo quỹ đạo kéo), cuộn chuột để tăng/giảm bán kính cọ (`2–28` ô).

## 2. Cơ chế vật lý / toán học theo code

Mô phỏng hiện thực tự động thể di động liên tục Lenia 2D trên lưới kích thước tối đa 150 ô ở cạnh dài (`grid_dims`: cạnh ngang hoặc dọc được kẹp trong `[32, 150]` theo tỉ lệ khung), biên tuần hoàn (toroidal) dùng phép modulo `rem_euclid` ở cả bước tích chập lẫn bước gieo/vẽ.

- **Hạt nhân vòng chuẩn hóa (`rebuild_kernel`):** với bán kính `R = kernel_radius` (kẹp `[4, 20]`), duyệt mọi lệch `(dx, dy)` có `d = √(dx² + dy²) ≤ R`. Trọng số Gauss quanh vòng có đỉnh tại `peak = 0,5·R` và độ rộng `width = max(0,15·R, 0,8)`: `w = exp(-((d - peak)/width)²)`. Bỏ qua ô có `w ≤ 1e-4`, sau đó chia toàn bộ trọng số cho tổng `sum` để hạt nhân chuẩn hóa (tổng trọng số bằng 1).
- **Luật cập nhật (`step_once`):** đồng bộ kiểu Jacobi (đọc `a`, ghi `next` rồi hoán đổi). Tại mỗi ô, tính tiềm năng cục bộ bằng tích chập `u = Σ w · A(x+dx, y+dy)`; đưa qua hàm tăng trưởng Gauss `growth = 2·exp(-((u - μ)/σ)²) - 1 ∈ [-1, 1]`; rồi cập nhật `A_next = clamp(A + dt · growth, 0, 1)`. Khi `u ≈ μ` thì `growth ≈ +1` (tăng trưởng mạnh); càng xa `μ` về hai phía thì `growth → -1` (suy thoái).
- **Bước thời gian con (`step`):** mỗi frame cộng dồn `step_accum += dt.clamp(0, 0,05) · 60 · time_scale`; số bước con thực hiện là `clamp(floor(step_accum), 0, 8)` (tối đa 8 bước mỗi frame), phần dư giữ lại cho frame sau và kẹp trần `2,0`.
- **Gieo mầm (`seed_layout`):** đặt `base = clamp(0,5·R, 2, 14)` và `thick = clamp(0,22·R, 1,1, 3,5)`, bộ sinh số giả ngẫu nhiên khởi tạo từ `seed ^ 0x4C454E4941` (`"LENIA"` trong ASCII hex). Dùng hai hàm đóng dấu:
  - `stamp_disk`: đĩa bán kính `radius`, suy giảm biên `falloff = 1 - 0,35·(d²/r²)`, cộng `value · falloff` và kẹp `[0, 1]`.
  - `stamp_ring`: vòng bán kính trung bình `mid_r` biến điệu góc `target = mid_r·(1 + mod_amp·cos(θ + phase))`, biên độ Gauss `val = exp(-((d - target)/max(thick, 0,8))²)`, bỏ qua điểm có `val < 0,05`.
- **Tương tác con trỏ (`pointer`):** nhấn/kéo chuột trái gọi `paint_at` quy đổi tọa độ pixel sang lưới và đóng dấu đĩa giá trị `1,0` bán kính `brush_radius`. Khi kéo, khoảng cách giữa hai sự kiện được nội suy thành `clamp(ceil(dist / step_len), 1, 32)` điểm với `step_len = max(0,5·brush_radius, 1,0)` px để nét vẽ không bị đứt quãng. Cuộn chuột tăng/giảm `brush_radius` 1 đơn vị (`[2, 28]`).

## 3. Bảng điều khiển và cấu hình mẫu

### Bảng điều khiển

| Khóa | Nhãn (VI) | Ý nghĩa | Miền giá trị | Mặc định |
|---|---|---|---|---|
| `mu` | Tâm tăng trưởng μ | Mức tiềm năng cục bộ `u` mà vùng đó tăng trưởng mạnh nhất | 0,02–0,5 (bước 0,005) | 0,10 |
| `sigma` | Độ rộng tăng trưởng σ | Độ dung sai quanh `μ`; càng nhỏ thì vùng tăng trưởng càng hẹp và chọn lọc gắt hơn | 0,005–0,08 (bước 0,001) | 0,035 |
| `kernel_radius` | Bán kính hạt nhân R | Bán kính vòng tích chập (đỉnh tại `R/2`, rộng `0,15R`); đổi sẽ dựng lại hạt nhân | 4–20 ô (bước 1) | 13 ô |
| `dt` | Bước thời gian dt | Hệ số nhảy thời gian trong công thức cập nhật `A + dt·growth` | 0,02–0,25 (bước 0,005) | 0,1 |
| `time_scale` | Tốc độ thời gian | Hệ số nhân tốc độ tích lũy bước con mỗi frame | 0,1–4,0 (bước 0,1) | 1,0 |
| `init_mode` | Mẫu gieo ban đầu | Hình dạng ban đầu (đổi sẽ gieo lại toàn lưới) | `orbium`, `glider`, `multi`, `rings`, `bubbles`, `maze`, `blobs` | `orbium` |
| `seed` | Hạt giống ngẫu nhiên | Hạt giống cho các mẫu ngẫu nhiên (đổi sẽ gieo lại) | 0–9999 (bước 1) | 1337 |
| `brush_radius` | Bán kính cọ vẽ | Bán kính đĩa sự sống đóng dấu khi vẽ bằng chuột (cuộn chuột cũng đổi) | 2–28 ô (bước 1) | 8 ô |

### Cấu hình mẫu (presets)

| ID | Tên (VI) | Tham số chính | Cách khởi tạo (`init_mode`) |
|---|---|---|---|
| `orbium` | Orbium | `mu=0,10`; `sigma=0,035`; `R=13`; `dt=0,1`; `time_scale=1,0`; `brush=8` | `orbium`: một vòng ở tâm (`mod_amp=0,16`) |
| `glider` | Tàu lượn (Glider) | `mu=0,11`; `sigma=0,035`; `R=13`; `dt=0,1` | `glider`: vòng `base·1,05` (`mod_amp=0,22`) cộng đĩa lệch phải bán kính `thick·1,4`, giá trị 0,85 |
| `multi_orbium` | Nhiều Orbium | `mu=0,10`; `sigma=0,035`; `R=13`; `dt=0,1` | `multi`: 5 vòng xếp zigzag dọc trục ngang (`fx = 0,18–0,82`, `fy = 0,35/0,65`), nhiễu ±4 ô, pha ngẫu nhiên |
| `rings` | Các vòng tròn | `mu=0,10`; `sigma=0,04`; `R=12`; `dt=0,1` | `rings`: 4 vòng đồng tâm quanh tâm, bán kính `0,75–3,0·base`, lệch nhẹ và pha xoay dần |
| `bubbles` | Bong bóng | `mu=0,11`; `sigma=0,04`; `R=11`; `dt=0,12` | `bubbles`: 14 đĩa ngẫu nhiên trong 10%–90% khung, bán kính `0,35–0,85·base`, giá trị 0,9 |
| `maze` | Mê cung | `mu=0,12`; `sigma=0,04`; `R=9`; `dt=0,12` | `maze`: các hàng ngang dày `stroke`, cách nhau `step ≈ 1,15R`; hàng chẵn liền mạch, hàng lẻ đứt đoạn ngẫu nhiên (bỏ 22% cột, bước 2 ô) |

## 4. Chỉ số đo lường và cách đọc

- **Biomass (chỉ số chính):** tổng khối lượng `Σ A(x, y)` trên toàn lưới. Tăng nghĩa là sinh vật đang sinh sôi/lan rộng; giảm dần về 0 nghĩa là toàn bộ mẫu đang thoái hóa và sắp tắt.
- **Max Value:** giá trị sự sống lớn nhất trên lưới (`∈ [0, 1]`). Gần `1,0` cho thấy có vùng bão hòa đạt trần kẹp; thấp và tụt dần báo hiệu trường đang suy yếu.
- **Active:** phần trăm số ô có `A > 0,1`. Đo độ phủ không gian của sự sống: thấp (`vài %`) là sinh vật cô đặc; cao (`30–70%`) là hoa văn loang rộng.
- **Entropy:** entropy Shannon của phân bố khối lượng `H = -Σ p·ln(p)` với `p = A / Biomass` (chỉ tính ô có `A > 1e-6`). `H = 0` khi toàn bộ khối lượng dồn vào một ô; `H` càng lớn khi sự sống phân tán trên nhiều ô (tối đa `ln(N)` khi đều khắp lưới).
- **Center of Mass:** tâm khối lượng chuẩn hóa `(cx, cy) ∈ [0, 1]²` theo trục ngang/dọc; trả `(0,50, 0,50)` khi lưới trống. Theo dõi vị trí này để thấy hướng bơi của sinh vật hoặc độ lệch của cụm.
- **Kernel R:** giá trị `kernel_radius` đang dùng (số ô).
- **Steps:** tổng số bước con `step_once` đã chạy kể từ lần gieo gần nhất.

## 5. Thí nghiệm gợi ý

1. **Bản đồ sống chết theo `μ` và `σ`:** chọn preset `orbium` (`mu=0,10`; `sigma=0,035`; `R=13`; `dt=0,1`), để chạy vài giây quan sát sinh vật bơi vòng. Giữ `sigma=0,035`, lần lượt tăng `mu` lên `0,15`, `0,20`, `0,30`; sau đó đặt lại `mu=0,10` và quét `sigma` qua `0,01` rồi `0,06`. Quan sát `Biomass`, `Max Value` và `Active`. *Câu hỏi:* Dải `μ` nào giữ Orbium sống lâu nhất, và vì sao thu hẹp `σ` làm hệ trở nên "mong manh" (dễ suy thoái hoặc bão hòa cục bộ)?
2. **Vai trò bán kính hạt nhân `R` và hạt giống `seed`:** so sánh preset `rings` (`R=12`) với `maze` (`R=9`). Trên `rings`, lần lượt tăng `kernel_radius` lên `16`, `20` rồi giảm về `6`; sau đó đổi `init_mode` sang `blobs` và thử `seed = 42` so với `seed = 1337`. *Câu hỏi:* Kích thước hoa văn thay đổi thế nào khi `R` đổi (liên hệ đỉnh vòng `R/2` và độ rộng `0,15R`), và mẫu `bubbles`/`blobs` nhạy với `seed` ra sao?
3. **Vẽ và tái sinh bằng con trỏ:** chọn preset `maze` hoặc `bubbles`, cuộn chuột tăng `brush_radius` lên `14–18` rồi vẽ một nét cắt ngang hoa văn; sau đó giảm `brush_radius` về `4–6` và chấm vài mầm mới vào vùng tối. Theo dõi `Biomass`, `Center of Mass` và `Entropy`. *Câu hỏi:* Vì sao nét cọ quá dày (đĩa đặc lớn hơn `R/2`) thường tự thoái hóa thay vì mọc thành sinh vật mới, còn nét mảnh cỡ `R/2` lại dễ hòa vào hoặc tạo mầm mới?

## 6. Hạn chế mô hình

- Lưới bị giới hạn cạnh dài tối đa 150 ô (`[32, 150]`) và dùng biên tuần hoàn, nên sinh vật bơi qua mép sẽ quấn sang cạnh đối diện và có thể tương tác với dấu vết cũ của chính nó.
- Tích chập tính trực tiếp cho từng ô trên mọi điểm của hạt nhân (`O(N · |K|)`); tăng `kernel_radius` lên 20 làm số điểm hạt nhân tăng theo diện tích `πR²`, khiến mỗi bước chậm rõ rệt.
- `step()` kẹp tối đa 8 bước con mỗi frame và lấy `dt.clamp(0, 0,05)`, nên khi `time_scale` lớn hoặc frame rate thấp, tốc độ mô phỏng bị bão hòa thay vì tăng tuyến tính.
- Chỉ hỗ trợ một hàm tăng trưởng Gauss đối xứng đơn kênh và một loại hạt nhân vòng; không có đa kênh (multi-channel Lenia), nhiều vòng hạt nhân hay biên phản xạ.
- Mẫu gieo là các vòng/đĩa Gauss đơn giản hóa (không phải Orbium chuẩn giải tích), nên không phải mọi tổ hợp `(μ, σ, R, dt)` đều cho sinh vật bền; ngoài ra thay đổi `kernel_radius` không tự gieo lại trường mà giữ nguyên trạng thái hiện tại.
