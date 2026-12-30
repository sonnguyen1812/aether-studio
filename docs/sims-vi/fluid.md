# Chất lưu Boltzmann mạng (Lattice Boltzmann Fluid)

Mô phỏng dòng chảy chất lưu 2D trên lưới **D2Q9** dùng phương trình Boltzmann mạng với va chạm BGK, phản xạ ngược (bounce-back) quanh vật cản, vận chuyển thuốc nhuộm bán Lagrangian, lực nổi nhiệt và tương tác kéo chuột. Bản đồ màu mặc định là `copper`.

## 1. Hiện tượng quan sát được trên màn hình

- Màn hình hiển thị trường vô hướng của chất lưu theo **Chế độ hiển thị trường**: độ xoáy (curl), tốc độ, mật độ, thuốc nhuộm hoặc áp suất.
- Ở chế độ **Độ xoáy (Curl)** và preset **Đường xoáy Karman**, dòng chảy đi từ trái sang phải vòng qua trụ tròn và tách thành hai hàng xoáy đỏ–xanh xen kẽ trôi về phía phải.
- Ở **Cột khói nhiệt**, một chấm thuốc nhuộm phát ra từ đáy giữa bốc lên, uốn lượn và cuộn thành các xoáy đối lưu.
- Ở **Vỡ đập**, khối chất lỏng bên trái đổ ập sang phải rồi dội lại tường phải và tường đáy.
- Ở **Khoang nắp trượt**, thành phía đáy trượt ngang tạo dòng tuần hoàn trong khoang kín; ở **Bất ổn định Rayleigh-Taylor**, mặt phân cách gợn sóng giữa hai lớp mật độ bị kéo xuống thành các ngón tay rơi.
- Kéo chuột đẩy dòng và phun mực; bật cọ vẽ vật cản có thể vẽ/xóa rào chắn rồi quan sát bóng lưu vết phía sau.

## 2. Cơ chế vật lý và toán học

### Phương trình từ META

```
f_i(x + c_i, t + 1) = f_i(x, t) - ω (f_i - f_i^eq(ρ, u)),   ν = (1/ω - 1/2) / 3
```

Lưới **D2Q9** gồm 9 hướng: 1 hướng đứng yên (trọng số `4/9`), 4 hướng trục (`1/9`) và 4 hướng chéo (`1/36`). Hàm phân bố cân bằng Maxwell–Boltzmann rời rạc:

```
f_i^eq(ρ, u) = w_i ρ [1 + 3(c_i·u) + (9/2)(c_i·u)^2 - (3/2)|u|^2]
```

### Các bước của một bước lưới (`lbm_step`)

1. **Va chạm BGK tại chỗ (Pass 1):** tính `ρ = Σ f_i`, `u = (Σ f_i c_i)/ρ` (chặn `|u| ≤ 0.3`), rồi cập nhật `f_i ← f_i + ω(f_i^eq - f_i)`.
   - **Lực nổi:** `u_y ← u_y/ρ − buoyancy · dye · 0.5` (trục `y` hướng xuống dưới trong mảng lưới, nên `buoyancy > 0` đẩy chất lỏng nổi lên).
   - **Nguồn phun (plume):** gần ô phát, `u_y` được giảm thêm `0.02 · max(dye, 0.4)` để tạo dòng bốc lên.
   - **Nắp trượt (cavity):** hàng `y = ny − 2` bị ép vận tốc `(u_x, u_y) = (0.12, 0)`.
2. **Stream kiểu kéo (Pass 2):** mỗi ô lấy `f_i` từ ô lân cận `(x − c_ix, y − c_iy)`. Nếu ô nguồn là rắn, dùng **phản xạ ngược** `f_{opp(i)}` (điều kiện không trượt); ô rắn và biên ngoài được đặt về trạng thái nghỉ `W`.
3. **Điều kiện vào/ra (karman, jet):** 3 cột trái trong dải `inflow_y0..inflow_y1` được đặt lại `f_i^eq(ρ=1, u_inflow)` và mức nhuộm `0.9·dye_amt`; biên phải mở bằng cách sao chép cột `nx − 2` sang cột `nx − 1`.
4. **Vận chuyển thuốc nhuộm bán Lagrangian:** nội suy song tuyến tính tại vị trí ngược `(x − 2u_x, y − 2u_y)`, kèm suy giảm `×0.999` mỗi bước; ô rắn đặt `dye = 0`; ô phát đặt `dye = max(dye, dye_amt)`.
5. **Số bước mỗi khung hình:** `step()` chạy `round(time_scale)` bước lưới (từ 1 đến 2 bước/khung).

### Tham số lưới và cách chuẩn hóa hiển thị

- Lưới mô phỏng co theo kích thước cửa sổ: `nx ∈ [32, 200]`, `ny ∈ [32, 160]`; biên ngoài luôn là ô rắn trừ biên phải mở của karman/jet.
- Các trường hiển thị: **Curl** `0.5·[(∂u_y/∂x) − (∂u_x/∂y)]` bằng sai phân trung tâm; **Speed** `|u|`; **Density** `ρ`; **Pressure** `(ρ − 1)/3` (phương trình trạng thái `p = c_s²ρ`, `c_s² = 1/3`); **Dye** là nồng độ thuốc nhuộm.
- Chuẩn hóa màu: curl và pressure đối xứng quanh 0; density lấy khoảng quanh 1 (lề 0.05, chặn trong `[0.5, 1.5]`); speed và dye từ `0` đến giá trị lớn nhất.

## 3. Bảng điều khiển và cấu hình mẫu

### Tham số điều khiển

| Khóa | Nhãn | Kiểu / Miền giá trị | Mặc định | Ý nghĩa |
|---|---|---|---|---|
| `preset` | Kịch bản | chọn 1 trong 7 preset | `karman` | Áp dụng kịch bản mẫu và đặt lại lưới |
| `omega` | Tốc độ thư giãn ω (1/τ) | `0.6 .. 1.9` (bước `0.01`) | `1.72` | Tốc độ thư giãn BGK; ω càng lớn thì độ nhớt `ν` càng nhỏ |
| `buoyancy` | Lực nổi | `-0.02 .. 0.04` (bước `0.001`) | `0.0` | Hệ số lực nổi tỷ lệ với thuốc nhuộm; dương đẩy lên, âm kéo xuống |
| `force` | Lực con trỏ | `0.0 .. 0.4` (bước `0.01`) | `0.16` | Cường độ xung vận tốc khi kéo chuột (xung tối đa ±0.35 tại lõi) |
| `barrier` | Vật cản / Rào chắn | bật/tắt | `true` | Bật/tắt vật cản dựng sẵn của preset (trụ Karman) và dựng lại lưới |
| `paint_solid` | Cọ vẽ vật cản (kéo chuột) | bật/tắt | `false` | Khi bật, kéo chuột trái để vẽ ô rắn, chuột phải để xóa |
| `dye` | Phun thuốc nhuộm | `0.0 .. 1.0` (bước `0.05`) | `0.6` | Mức thuốc nhuộm phun tại nguồn vào (karman/jet) và ô phát (plume) |
| `view` | Chế độ hiển thị trường | `curl`, `speed`, `density`, `dye`, `pressure` | `curl` | Trường vật lý được tô màu lên màn hình |
| `time_scale` | Tỷ lệ thời gian | `0.25 .. 2.0` (bước `0.05`) | `1.0` | Làm tròn và chặn 1–2 bước lưới mỗi khung hình |

**Tương tác chuột:** kéo chuột trái tạo xung vận tốc tỷ lệ độ dời con trỏ và phun thuốc nhuộm; cuộn chuột đổi bán kính cọ `brush` trong `[2, 20]` (mặc định `6` ô lưới).

### Cấu hình mẫu (preset)

| ID | Tên tiếng Việt | ω | Buoyancy | View | Thiết lập ban đầu |
|---|---|---|---|---|---|
| `karman` | Đường xoáy Karman | 1.72 | 0.0 | `curl` | Trụ tròn tại `(0.22·nx, ny/2)`, bán kính `max(0.09·ny, 3)` (nếu `barrier`); dòng vào `u_x = 0.10` ở dải giữa `ny/2 ± ny/6`; biên phải mở |
| `plume` | Cột khói nhiệt | 1.80 | 0.02 | `dye` | Ô phát tại `(nx/2, ny − 3)` với nhuộm ban đầu `0.8`; nổi lên nhờ lực nổi dương |
| `dam_break` | Vỡ đập | 1.70 | -0.012 | `dye` | Cột thuốc nhuộm `dye = 1.0` ở `x ∈ [2, 0.28·nx)`, `y ∈ [2, ny − 2)`; lực nổi âm kéo khối lỏng xuống |
| `jet` | Vòi phun | 1.78 | 0.0 | `curl` | Dòng vào hẹp `u_x = 0.13` trong dải `ny/2 ± ny/14`; biên phải mở |
| `swirl` | Xoáy lốc | 1.65 | 0.0 | `curl` | Hai xoáy Gauss quay ngược chiều tại `(0.36·nx, 0.5·ny)` và `(0.64·nx, 0.5·ny)`, `σ = max(0.14·ny, 4)`, biên độ `0.12/σ` (chặn ±0.25), nhuộm theo `(g₁+g₂)·0.7` |
| `cavity` | Khoang nắp trượt | 1.80 | 0.0 | `speed` | Hàng `y = ny − 2` trượt ngang `u_x = 0.12`; nhuộm nền tăng dần `0.6·(y/ny) + 0.2·(x/nx)` |
| `rayleigh_taylor` | Bất ổn định Rayleigh-Taylor | 1.75 | -0.018 | `density` | Nửa trên (`y < ny/2`) có `dye = 1.0` với mặt phân cách hình sin 4 bước sóng biên độ 3 ô; lực nổi âm kéo lớp trên chìm xuống |

## 4. Chỉ số đo lường và cách đọc

| Chỉ số | Công thức / Nguồn | Ý nghĩa |
|---|---|---|
| **Viscosity ν** | `(1/ω − 0.5)/3` | Độ nhớt động học lưới; tăng `ω` làm giảm `ν` và tăng xu hướng rối |
| **Max Speed** | `max |u|` trên các ô lỏng | Tốc độ đỉnh của dòng; vượt ~0.3 là dấu hiệu chạm ngưỡng chặn/bất ổn định |
| **Mean Speed** | Trung bình `|u|` trên các ô lỏng (chỉ số chính) | Cường độ chuyển động trung bình; dùng để theo dõi dòng suy giảm hay ổn định |
| **Reynolds Re** | `0.1 · ny / ν` (nếu `ν > 1e-4`, ngược lại `0`) | Số Reynolds ước lượng theo vận tốc đặc trưng `0.1` và chiều dài `ny` ô; Re thấp → dòng tầng, Re cao → xoáy/tách dòng |
| **Total Dye** | `Σ dye` trên các ô lỏng | Tổng lượng thuốc nhuộm; giảm nhẹ do suy giảm `0.999` mỗi bước và rò qua biên mở |
| **Steps** | Bộ đếm bước lưới | Số bước LBM đã thực hiện kể từ lần đặt lại gần nhất |

## 5. Thí nghiệm gợi ý

1. **Ngưỡng tách xoáy Karman:** chọn preset `karman`, giữ `view = curl`, `time_scale = 1.0`. Ghi lại `Viscosity ν` và `Reynolds Re` ở `omega = 1.90`, sau đó giảm dần `omega` xuống `1.50` và `1.20`. Quan sát khi nào vệt xoáy xen kẽ sau trụ xuất hiện rõ và khi nào dòng trở nên đối xứng ổn định; câu hỏi: giá trị `Re` ước lượng nào đi kèm sự chuyển tiếp sang đường xoáy Karman?
2. **Đối lưu và bất ổn định mật độ:** chạy `plume` với `buoyancy = 0.02`, `dye = 0.6`; sau đó tăng `dye` lên `1.0` và giảm `omega` xuống `1.40` để thấy cột khói cuộn mạnh hơn. Tiếp theo chọn `rayleigh_taylor` và so sánh `Max Speed`, `Mean Speed` khi đổi `buoyancy` từ `-0.018` sang `-0.005`. Câu hỏi: lực nổi yếu đi làm chậm sự sụp của mặt phân cách và kéo dài thời gian phát triển ngón tay ra sao?
3. **Vật cản tùy biến và cọ vẽ:** ở preset `jet`, bật `paint_solid`, cuộn chuột chỉnh bán kính cọ rồi kéo chuột trái vẽ một vách nghiêng chắn trước vòi phun (chuột phải để xóa); thử kéo trực tiếp khi tắt `paint_solid` với `force = 0.3` để khuấy dòng. Quan sát ở `view = pressure` và `view = speed`: câu hỏi: vật cản làm thay đổi phân bố áp suất và tạo vùng tốc độ thấp phía sau như thế nào?

## 6. Hạn chế của mô hình

- **Chất lưu 2D nén nhẹ:** mô hình BGK đơn thư giãn (SRT) trên D2Q9 chỉ xấp xỉ dòng chảy gần không nén được; vận tốc bị chặn `±0.3` và mật độ lệch khỏi 1 khi dòng mạnh.
- **Độ ổn định giới hạn:** ω tiến gần `1.9` (ν nhỏ) dễ mất ổn định số học; va chạm chỉ dùng một thời gian thư giãn, không có mô hình rối hay MRT.
- **Lực nổi đơn giản hóa:** không giải phương trình nhiệt/năng lượng; lực nổi được mô phỏng bằng cách chỉnh trực tiếp `u_y` tỷ lệ với `dye`.
- **Thuốc nhuộm là trường thụ động xấp xỉ:** vận chuyển bán Lagrangian với bước dịch `2u` và nội suy song tuyến tính gây khuếch tán số học; nhuộm không phản hồi ngược vào động lực ngoài lực nổi.
- **Biên và độ phân giải:** lưới giới hạn tối đa `200×160` ô; biên vào/ra của karman và jet chỉ sao chép cột gần biên phải và đặt lại 3 cột trái, không dùng điều kiện áp suất/vận tốc phức tạp.
- **Chỉ số Re chỉ mang tính ước lượng:** công thức cố định `U = 0.1`, `L = ny` không phản ánh trực tiếp lưu lượng của từng preset (ví dụ `jet` dùng `0.13`, `cavity` dùng `0.12`).
