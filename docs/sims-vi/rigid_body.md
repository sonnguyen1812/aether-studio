# Động lực học vật rắn (`rigid_body`)

Mô phỏng chuyển động quay 3D của một vật rắn tự do hoặc chịu mô-men ngoài đơn giản trong hệ quy chiếu gắn với vật, tích phân số bằng RK4 kết hợp cập nhật hướng bằng quaternion.

## 1. Hiện tượng quan sát được trên màn hình

- Khung giữa màn hình là một hộp chữ nhật 3D viền màu đồng (kích thước nửa cạnh `0.9 × 0.55 × 0.38`, 8 đỉnh và 12 cạnh) quay quanh tâm cố định.
- Ba trục màu xanh lam nhạt xuất phát từ tâm là các **trục quán tính chính** (gắn cố định với hộp, dài `1.55` đơn vị theo hướng từng trục).
- Mũi tên màu trắng là **vectơ vận tốc góc** `ω` trong hệ trục thân. Độ dài hiển thị của mũi tên được co giãn theo `min(0.8 + 0.15|ω|, 1.7) / |ω|` để đầu mút luôn dễ thấy; khi `|ω| ≤ 10⁻⁶` mũi tên được ẩn.
- Ở preset mặc định **Lật Dzhanibekov**, hộp quay gần như quanh trục quán tính trung gian `I₂`; chỉ cần một thành phần nhiễu nhỏ là hộp đột ngột lật khoảng `180°` khi `ω₂` đổi dấu, rồi hiện tượng lặp lại tuần hoàn trong khi năng lượng quay và độ lớn mô-men động lượng gần như đứng yên.
- Khi bật **Mô-men trọng trường**, mũi tên `ω` nghiêng và tiến động quanh phương trọng trường. Khi bật **Tắt dần**, chuyển động và biên độ lật dịu dần theo thời gian.
- Tương tác chuột:
  - **Kéo chuột trái**: xoay góc nhìn (`view_yaw += dx·0.01`, `view_pitch` thay đổi `dy·0.01` và kẹp trong `[-1.4, 1.4]` rad).
  - **Giữ chuột phải và kéo**: đẩy trực tiếp vận tốc góc theo `ω₁ += dx·0.02`, `ω₂ += dy·0.02` (kẹp trong `[-50, 50]`).
  - **Cuộn chuột**: thu phóng theo cấp số nhân `zoom *= exp(-y·0.001)`, kẹp trong `[0.35, 3.5]`.
  - Khi **Tự động xoay góc nhìn** bật và không kéo chuột, góc nhìn quay đều `0.35 rad/s`.

## 2. Cơ chế vật lý và toán học

Phương trình ghi trong META (trường hợp không tắt dần):

$$I_1 \dot{\omega}_1 = (I_2 - I_3)\omega_2 \omega_3 + \tau_1, \qquad \dot{q} = \tfrac{1}{2}\, q \otimes (0, \boldsymbol{\omega})$$

Trong mã nguồn (`deriv`), hệ phương trình Euler 3D đầy đủ gồm cả tắt dần `γ` và mô-men ngoài `τ`:

- `I₁ ω̇₁ = (I₂ − I₃) ω₂ ω₃ − γ ω₁ + τ₁`
- `I₂ ω̇₂ = (I₃ − I₁) ω₃ ω₁ − γ ω₂ + τ₂`
- `I₃ ω̇₃ = (I₁ − I₂) ω₁ ω₂ − γ ω₃ + τ₃`

Các thành phần chính:

- **Mô-men trọng trường** (`gravity_torque = g`): tính hướng "xuống" trong hệ thân `down = q* ⊗ (0, −1, 0) ⊗ q`, rồi lấy `τ = g · (e₃ × down)` với `e₃ = (0, 0, 1)`. Khi `g = 0` thì `τ = 0`.
- **Động học hướng quaternion**: `q̇ = ½ q ⊗ (0, ω)` (nhân bên phải bởi vectơ vận tốc góc trong hệ thân).
- **Tích phân số**: mỗi lần gọi `step(dt)`, thời gian hiệu dụng `total = min(dt, 0.05) · time_scale` được chia thành `4` bước con đều nhau (`h = total / 4`). Mỗi bước con dùng **Runge–Kutta bậc 4 (RK4)** cho cả `(ω, q)`, sau đó chuẩn hóa lại `q` (`normalize()`; nếu chuẩn `≤ 10⁻¹²` thì đặt về `(1, 0, 0, 0)`).
- **Bất biến khi không mô-men, không tắt dần**: năng lượng quay `E = ½(I₁ω₁² + I₂ω₂² + I₃ω₃²)` và độ lớn mô-men động lượng `|L| = √((I₁ω₁)² + (I₂ω₂)² + (I₃ω₃)²)` được bảo toàn. Quay gần trục `I₁` (nhỏ nhất) hoặc `I₃` (lớn nhất) ổn định; quay gần trục trung gian `I₂` bất ổn định (hiệu ứng Dzhanibekov).

## 3. Bảng điều khiển và cấu hình mẫu

### Bảng điều khiển

| Khóa | Tên hiển thị (VI) | Miền giá trị (bước) | Mặc định | Ý nghĩa |
|---|---|---|---|---|
| `inertia1` | Mô-men quán tính I₁ | `0.2–6.0` (0.05) | `1.0` | Mô-men quán tính chính quanh trục x của thân |
| `inertia2` | Mô-men quán tính I₂ | `0.2–6.0` (0.05) | `2.5` | Mô-men quán tính chính quanh trục y của thân |
| `inertia3` | Mô-men quán tính I₃ | `0.2–6.0` (0.05) | `3.5` | Mô-men quán tính chính quanh trục z của thân |
| `spin1` | Tốc độ góc ω₁ | `-8.0–8.0` (0.05) | `0.25` | Thành phần vận tốc góc theo trục x |
| `spin2` | Tốc độ góc ω₂ | `-8.0–8.0` (0.05) | `3.0` | Thành phần vận tốc góc theo trục y |
| `spin3` | Tốc độ góc ω₃ | `-8.0–8.0` (0.05) | `0.05` | Thành phần vận tốc góc theo trục z |
| `damping` | Tắt dần | `0.0–0.5` (0.005) | `0.0` | Hệ số cản `γ` làm giảm dần vận tốc góc |
| `gravity_torque` | Mô-men trọng trường | `0.0–5.0` (0.05) | `0.0` | Cường độ `g` của mô-men ngoài gây tiến động |
| `time_scale` | Tốc độ thời gian | `0.1–3.0` (0.05) | `1.0` | Hệ số nhân bước thời gian mỗi khung hình |
| `auto_rotate` | Tự động xoay góc nhìn | Bật / Tắt | Bật | Tự quay camera quanh vật khi không kéo chuột |
| `seed` | Hạt giống | `1–9999` (1) | `1337` | Giá trị lưu cấu hình (không tác động quỹ đạo vì hệ xác định) |

### Cấu hình mẫu (Preset)

Mỗi lần chọn preset, hệ tự đặt lại `damping = 0`, `gravity_torque = 0`, `time_scale = 1`, `auto_rotate = bật`, đưa `q` về `(1, 0, 0, 0)`, đặt lại camera mặc định và `steps = 0`.

| Mã preset | Tên (VI) | Tham số chính |
|---|---|---|
| `dzhanibekov` | Lật Dzhanibekov | `I = [1.0, 2.5, 3.5]`, `ω = (0.25, 3.0, 0.05)`, `damping = 0`, `gravity_torque = 0` |
| `stable_spin` | Quay ổn định | `I = [1.0, 2.0, 3.0]`, `ω = (0.0, 0.0, 4.0)`, `damping = 0` |
| `tumbling_box` | Hộp nhào lộn | `I = [1.2, 2.4, 3.8]`, `ω = (1.5, 2.0, 0.8)`, `damping = 0.02` |
| `asymmetric_top` | Con quay bất đối xứng | `I = [1.5, 3.0, 2.2]`, `ω = (0.4, 1.2, 3.5)`, `damping = 0.01` |
| `precessing_gyro` | Con quay tiến động | `I = [1.0, 2.0, 1.2]`, `ω = (0.0, 0.0, 5.0)`, `gravity_torque = 1.5` |

## 4. Chỉ số đo lường và cách đọc

- **`|ω|`**: độ lớn vận tốc góc. Tăng vọt hoặc dao động mạnh khi vật lật; giảm dần khi có `damping`.
- **`Rotational energy`** (chỉ số chính): năng lượng quay `E = ½(I₁ω₁² + I₂ω₂² + I₃ω₃²)`. Ở trường hợp không mô-men, không tắt dần chỉ số này gần như hằng số (sai số tích phân nhỏ); có `damping` thì giảm đơn điệu.
- **`Angular momentum L`**: độ lớn `|L|`. Với `damping = 0` và `gravity_torque = 0`, `|L|` bảo toàn. Khi bật `gravity_torque`, mô-men ngoài làm `|L|` biến thiên theo thời gian.
- **`Quat norm error`**: sai lệch `|‖q‖ − 1|` dạng khoa học. Bình thường ở mức `~10⁻¹⁶` nhờ chuẩn hóa sau mỗi bước con RK4.
- **`Steps`**: số lần gọi `step()` kể từ lần đặt lại gần nhất (tăng `1` mỗi khung hình, bên trong mỗi lần gồm `4` bước con RK4).

## 5. Thí nghiệm gợi ý

1. **Quan sát lật Dzhanibekov và bảo toàn**
   - Chọn preset `dzhanibekov` (`I = [1.0, 2.5, 3.5]`, `ω = (0.25, 3.0, 0.05)`).
   - Quan sát mũi tên trắng `ω` ban đầu gần trùng trục trung gian `I₂`, sau đó hộp đột ngột lật `~180°` khi `ω₂` đổi dấu rồi lặp lại; theo dõi `Rotational energy` và `Angular momentum L` gần như không đổi.
   - Thử tăng `spin1` hoặc `spin3` lên `1.0–1.5` để xem chu kỳ lật thay đổi thế nào. *Câu hỏi:* Vì sao `ω₂` đổi dấu mà `E` và `|L|` vẫn bảo toàn?
2. **Trục ổn định so với trục bất ổn định**
   - Chọn preset `stable_spin` (`ω = (0, 0, 4)` quanh `I₃ = 3.0`), sau đó thử đặt `spin2 = 0.2, spin3 = 4.0` để quay quanh `I₂ = 2.0` với nhiễu nhỏ `spin1 = 0.2`.
   - Quan sát hộp quay êm quanh `I₃` nhưng lật mạnh quanh `I₂`; sau đó tăng `damping = 0.05` để thấy `|ω|`, `E` và `|L|` suy giảm dần. *Câu hỏi:* Vì sao trục trung gian `I₂` là trục bất ổn định duy nhất?
3. **Con quay tiến động có mô-men trọng trường**
   - Chọn preset `precessing_gyro` (`I = [1.0, 2.0, 1.2]`, `ω = (0, 0, 5)`, `gravity_torque = 1.5`).
   - Quan sát trục `ω` nghiêng và tiến động quanh phương trọng trường, đồng thời theo dõi `Angular momentum L` và `Rotational energy` biến thiên do mô-men ngoài.
   - Thử đổi `gravity_torque` về `0` rồi tăng lên `3.0–5.0`, và kéo chuột phải để đẩy trực tiếp `ω`. *Câu hỏi:* Mô-men trọng trường làm thay đổi `|L|` và `E` như thế nào?

## 6. Hạn chế mô hình

- Ba mô-men quán tính `I₁, I₂, I₃` được nhập độc lập trong `0.2–6.0` (mã kẹp rộng hơn trong `[0.05, 50]`), không ràng buộc bất đẳng thức tam giác của ten-xơ quán tính vật lý.
- Mô-men trọng trường là công thức minh họa `τ = g · (e₃ × down_body)` gắn với trục thân `e₃`, không dựng từ vị trí khối lượng và điểm treo của một con quay cụ thể.
- Không có va chạm, lực cản phụ thuộc hình dạng hay nhiễu ngẫu nhiên; `seed` không tham gia vào quỹ đạo chuyển động.
- Bước tích phân cố định `4` bước con với `dt` bị kẹp tối đa `0.05 s` và chuẩn hóa `q` sau mỗi bước con; ở `time_scale` lớn và vận tốc góc cao có thể phát sinh sai số tích phân rõ hơn.
- Hình ảnh là khung dây 12 cạnh với phép chiếu phối cảnh đơn giản, không có che khuất bề mặt hay ánh sáng.
