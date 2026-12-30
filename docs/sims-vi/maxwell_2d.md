# Phương trình Maxwell 2D (FDTD TMz)

## 1. Hiện tượng quan sát được trên màn hình

Lưới điện từ trường 2D kích thước `128 × 96` ô hiển thị theo thang màu `coolwarm` (miền giá trị `[-1.5, 1.5]`). Một nguồn sóng tại `x = source_x · 128`, `y = 48` phát sóng phẳng lan sang phải, gặp chướng ngại điện môi (hoặc khe hở) tạo ra giao thoa, nhiễu xạ và dao động cộng hưởng:

- **Ba chế độ hiển thị** (`view_mode`): `ez` (điện trường `Ez`), `hy` (từ trường `Hy`), `energy` (`Ez²`, mật độ năng lượng xấp xỉ).
- **Biên hấp thụ mềm**: 4 ô sát mép lưới bị nhân hệ số tắt dần `0.985` mỗi bước con, giảm phản xạ từ biên.
- **Chướng ngại dựng sẵn** (`eps = 20.0`) tại hai cột lưới `x = 70, 71` (`0.55 · 128`) tùy preset; riêng `lens` và `scattering` không dựng chướng ngại sẵn.
- **Tương tác chuột**: nhấn chuột trái đặt `Ez = 2.0` trên vùng `3 × 3` ô; nhấn chuột phải (`buttons & 2`) vẽ `3 × 3` ô vật liệu có hằng số điện môi `epsilon_obs`.

## 2. Cơ chế vật lý và toán học

Phương trình Maxwell TMz trong `META`:

```text
∂Hx/∂t = −∂Ez/∂y,   ∂Hy/∂t = ∂Ez/∂x,
∂Ez/∂t = (1/ε)(∂Hy/∂x − ∂Hx/∂y − σEz − Jz)
```

- **Tích phân FDTD**: mỗi khung hình tính `h = min(dt · time_scale · 8.0, 0.4)` và chạy `4` bước con với hệ số `c = 0.5`; cập nhật `Hx`, `Hy` bằng sai phân trung tâm bậc một theo không gian rồi cập nhật `Ez` với `curl = (Hy[i] − Hy[i−1]) − (Hx[i] − Hx[i−128])`.
- **Điện môi và ổn định**: `Ez` chia cho `max(ε, 0.2)` và được kẹp trong `[-20, 20]`. Ô biên trong (`x < 4`, `y < 4`, `x > 123`, `y > 91`) nhân thêm `0.985` mỗi bước con để hấp thụ sóng.
- **Nguồn sóng**: `t = steps`, đặt trực tiếp `Ez[src_x, src_y] = src`. Chế độ `cw`: `sin(0.25 · f · t)`. Chế độ `pulse`: `exp(−((t − 20)/8)²) · sin(0.25 · f · t)`.
- **Chướng ngại theo preset** tại `bx = 70, 71`: `double_slit` chặn mọi hàng trừ hai khe rộng 5 ô quanh `y = 48 − 8` và `y = 48 + 8`; `waveguide` chặn hai dải biên `y < 20` và `y > 75`; `cavity` chặn hai dải biên nhưng chừa cửa giữa rộng `|y − 48| ≤ 6`; `lens` và `scattering` không dựng rào.
- **Nền điện môi**: `reset()` điền toàn bộ lưới bằng `epsilon_bg`; ô rào đặt `ε = 20.0`. Tham số `epsilon_obs` chỉ dùng khi vẽ bằng chuột phải.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Ý nghĩa | Miền giá trị / tùy chọn | Mặc định |
|---|---|---|---|
| `frequency` | Tần số nguồn `f` (nhân `0.25` trong pha) | `2.0 – 40.0`, bước `0.5` | `12.0` |
| `epsilon_bg` | Hằng số điện môi nền `εr` | `1.0 – 4.0`, bước `0.05` | `1.0` |
| `epsilon_obs` | `εr` của vật liệu vẽ bằng chuột phải | `1.0 – 12.0`, bước `0.5` | `4.0` |
| `source_x` | Vị trí nguồn theo trục x (tỉ lệ chiều rộng lưới) | `0.1 – 0.9`, bước `0.01` | `0.2` |
| `time_scale` | Hệ số nhân tốc độ thời gian | `0.1 – 3.0`, bước `0.1` | `1.0` |
| `source_mode` | Dạng nguồn | `cw` (liên tục), `pulse` (xung Gauss) | `cw` |
| `view_mode` | Trường hiển thị | `ez`, `hy`, `energy` | `ez` |
| `seed` | Hạt giống (lưu giá trị, không dùng trong bước mô phỏng) | `1 – 9999`, bước `1` | `1337` |

Các cấu hình mẫu (`presets`): `double_slit` (Giao thoa hai khe), `lens` (Thấu kính điện môi), `waveguide` (Ống dẫn sóng), `scattering` (Tán xạ), `cavity` (Hốc cộng hưởng). Lưu ý `reset()` không đổi tham số, chỉ dựng lại lưới `eps` và xóa trường.

## 4. Chỉ số đo lường và cách đọc

- **Field Energy** (chỉ số chính): trung bình `Ez²` trên toàn lưới `128 × 96`, định dạng 3 chữ số thập phân; tăng khi nguồn bơm năng lượng, giảm khi sóng thoát ra biên.
- **Max |Ez|**: giá trị tuyệt đối lớn nhất của `Ez` trên lưới (kẹp tối đa `20`).
- **Steps**: số bước mô phỏng đã chạy kể từ lần đặt lại.

## 5. Thí nghiệm gợi ý

1. **Giao thoa hai khe**: chạy preset `double_slit` với `view_mode = ez`, quan sát các vân sáng/tối sau rào chắn. Sau đó đổi `frequency` từ `6` lên `24`. *Câu hỏi*: vì sao tăng tần số làm các vân giao thoa dày và hẹp hơn?
2. **Xung Gauss và phản xạ**: chọn `source_mode = pulse`, `time_scale = 1.0`, quan sát xung lan qua lưới rồi hấp thụ ở biên. Đổi sang `view_mode = energy`. *Câu hỏi*: năng lượng `Ez²` tập trung chủ yếu ở đâu so với đỉnh xung?
3. **Vẽ vật liệu bằng chuột**: chọn `scattering`, giữ chuột phải kéo để tạo một chướng ngại `epsilon_obs`, rồi nhấn chuột trái để kích thích sóng tại một điểm. *Câu hỏi*: hằng số điện môi cao ảnh hưởng thế nào đến bước sóng bên trong vật liệu?

## 6. Hạn chế mô hình

- Sơ đồ FDTD bậc một với `c = 0.5` và `4` bước con, `h` bị kẹp ở `0.4`, chưa có điều kiện CFL động; biên hấp thụ chỉ là lớp tắt dần `0.985` (không phải PML), nên vẫn có phản xạ biên và nhiễu số.
- Preset `lens` và `scattering` không dựng sẵn thấu kính hay tán xạ thể (chỉ khác ở việc không có rào tại `x = 0.55W`); muốn có vật thể phải vẽ bằng chuột phải với `epsilon_obs`.
- `epsilon_bg` chỉ được áp dụng trong `reset()`; thay đổi sau khi chạy không cập nhật lưới hiện tại cho đến khi đặt lại.
- `seed` được lưu nhưng không ảnh hưởng mô phỏng (bài toán hoàn toàn tất định); nguồn `cw`/`pulse` phụ thuộc `steps` nên nhịp phát chỉ tăng theo từng bước.
