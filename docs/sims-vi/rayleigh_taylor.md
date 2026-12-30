# Bất ổn định Rayleigh–Taylor (`rayleigh_taylor`)

**Danh mục:** Chất lưu · **Lưới:** 96×64 (tuần hoàn theo x) · **Bảng màu mặc định:** `coolwarm`

## 1. Hiện tượng quan sát được trên màn hình

Chất lưu nặng (mật độ 1, màu đỏ trong `coolwarm`) nằm phía trên chất lưu nhẹ (mật độ 0, màu xanh) trong trọng trường. Một gợn sóng nhỏ dạng cosin dọc theo mặt phân cách ban đầu lớn dần thành các ngón (fingers) đi xuống và bọt khí đi lên, xoắn thành các cuộn xoáy kiểu "nấm" rồi hòa trộn hai chất lưu. Trường hiển thị được phóng to lân cận từ lưới 96×64 lên canvas bằng nội suy lân cận gần nhất.

Ba chế độ xem (`view_mode`):
- **Density** (mặc định): hiển thị trường `rho` trong khoảng cố định `[0, 1]`.
- **Vorticity**: hiển thị `vort * 0.1 + 0.5` (thang `[0, 1]`), làm nổi bật các xoáy ở hai bên ngón và bọt.
- **Speed**: theo code hiện tại **rơi về nhánh mặc định** và vẽ `rho` giống Density (chưa có trường vận tốc).

Nhấn chuột trái trên canvas sẽ lật mật độ (`rho → 1 - rho`) và cộng `+3.0` vào vorticity trên một khối 5×5 ô lưới tại vị trí con trỏ, tạo nhiễu cục bộ để kích hoạt bất ổn định.

## 2. Cơ chế vật lý và toán học

Phương trình trong `META`:

\[
\frac{\partial \omega}{\partial t} + \mathbf{u}\cdot\nabla\omega = \nu \nabla^2\omega - g A \frac{\partial \rho}{\partial x},\qquad
\frac{\partial \rho}{\partial t} + \mathbf{u}\cdot\nabla\rho = \kappa \nabla^2\rho,\qquad
\nabla^2 \psi = -\omega
\]

Trong code thực tế chỉ cài đặt phiên bản **tuyến tính hóa, khuếch tán + nổi** trên lưới 96×64:

- Khởi tạo (`reset`): `iface(y, x) = 0.35 + perturbation * 0.5 * cos(2π · x / 96)`, với \(y_f = y / 63\), \(x_f = x / 96\). Ô có \(y_f < \text{iface}\) nhận \(\rho = 1.0\) (chất nặng phía trên), còn lại \(\rho = 0.0\); `vort = 0`, `psi = 0`, `steps = 0`. RNG được khởi tạo từ `seed` nhưng không được dùng.
- Bước thời gian (`step`): `h = min(dt * time_scale * 2.0, 0.2)`; `g = gravity * atwood`; `nu = viscosity`; `kap = diffusion`.
- Với các hàng trong \(y \in [1, 62]\) (hàng 0 và 63 giữ nguyên), lưới tuần hoàn theo \(x\):
  - `d1 = rho(x+1, y) - rho(x-1, y)` (sai phân trung tâm theo \(x\)).
  - `lv`, `lr`: Laplacian 5 điểm của vorticity và mật độ.
  - `vort_new = clamp(vort + h * (nu * lv - g * d1), -80, 80)`
  - `rho_new  = clamp(rho  + h * kap * lr, 0, 1)`
- Sau đó đặt `vort_new = 0` tại cột \(x = 0\) và \(x = 95\) cho mọi hàng, hoán đổi buffer, tăng `steps`.
- Không có bước giải phương trình Poisson cho `psi`, không tính trường vận tốc hay số hạng bình lưu \(\mathbf{u}\cdot\nabla\); `psi` được khởi tạo 0 và không bao giờ cập nhật.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Nhãn giao diện | Miền giá trị (bước) | Mặc định | Ý nghĩa |
|---|---|---|---|---|
| `atwood` | Atwood Number | 0.1 – 0.95 (0.05) | 0.6 | Số Atwood \(A\); nhân với `gravity` trong lực nổi \(gA\). |
| `gravity` | Gravity | 0.1 – 3.0 (0.1) | 1.0 | Cường độ trọng trường \(g\). |
| `viscosity` | Viscosity | 0.005 – 0.2 (0.005) | 0.02 | Hệ số nhớt \(\nu\), khuếch tán vorticity. |
| `diffusion` | Diffusion | 0.001 – 0.05 (0.001) | 0.005 | Hệ số khuếch tán khối lượng \(\kappa\) của `rho`. |
| `perturbation` | Perturbation | 0.0 – 0.3 (0.01) | 0.05 | Biên độ gợn cosin ban đầu; thay đổi sẽ gọi `reset()`. |
| `time_scale` | Time Scale | 0.1 – 3.0 (0.1) | 1.0 | Nhân tốc độ mô phỏng. |
| `view_mode` | View Mode | `density` / `vorticity` / `speed` | `density` | Trường hiển thị; `speed` hiện vẽ `rho`. |
| `seed` | Seed | 1 – 9999 (1) | 1337 | Khởi tạo RNG và gọi `reset()`; RNG không được dùng khi tạo trường. |

| ID preset | Tên hiển thị |
|---|---|
| `single_mode` | Single-Mode Mushroom |
| `multi_mode` | Multi-Mode Fingers |
| `bubble_spike` | Bubble & Spike |
| `weak_gravity` | Weak Gravity |
| `turbulent` | Turbulent Mixing |

Lưu ý quan trọng: `apply_preset()` chỉ đặt tên preset và gọi `reset()`, **không thay đổi tham số nào**; mọi preset hiện dùng cùng bộ tham số mặc định.

## 4. Chỉ số đo lường và cách đọc

- **Mixing Fraction**: tỉ lệ ô lưới có \(0.2 < \rho < 0.8\) trên tổng \(96 \times 64 = 6144\) ô — đây cũng là `primary_metric`. Ban đầu bằng 0 (mặt phân cách sắc), tăng khi khuếch tán và cuộn xoáy trộn hai chất lưu, rồi bão hòa quanh giá trị cân bằng phụ thuộc `diffusion` và `viscosity`.
- **Steps**: số bước `step()` kể từ lần reset gần nhất.

## 5. Thí nghiệm gợi ý

1. **Mọc ngón đơn và cuộn nấm.** Chạy preset `single_mode` với `view_mode = density`. Theo dõi `Mixing Fraction` tăng dần từ 0: gợn cosin một bước sóng phát triển thành ngón chất nặng đi xuống ở giữa và bọt nhẹ đi lên ở hai biên. Thử tăng `atwood` lên 0.9 rồi reset — tốc độ tăng `Mixing Fraction` nhanh hơn rõ rệt.
2. **Vai trò nhớt và khuếch tán.** Chạy `viscosity = 0.005` rồi tăng lên 0.2: nhớt thấp cho xoáy sắc, nhớt cao làm mượt vorticity (chuyển sang `view_mode = vorticity` để quan sát). Tăng `diffusion` lên 0.05: mặt phân cách nhòe ngay cả khi không có cuộn xoáy, `Mixing Fraction` tăng đều đặn.
3. **Kích hoạt bằng chuột.** Đặt `perturbation = 0.0` (mặt phân cách phẳng), chạy vài bước thấy hệ gần như đứng yên; sau đó nhấn chuột trái vài điểm khác nhau trên canvas để tạo nhiễu 5×5. Quan sát các ngón mọc lên tại đúng vị trí chấm và theo dõi `Mixing Fraction` nhảy bậc.

## 6. Hạn chế mô hình

- Mô hình rút gọn chỉ có khuếch tán và lực nổi tuyến tính hóa; thiếu hoàn toàn số hạng bình lưu \(\mathbf{u}\cdot\nabla\omega\), \(\mathbf{u}\cdot\nabla\rho\) và bước giải \(\nabla^2\psi = -\omega\) nên trường `psi` luôn bằng 0 và không có dòng chảy thực sự.
- Lưới thô cố định 96×64, sai phân hữu hạn bậc thấp; biên trên/dưới không có điều kiện vật lý rõ ràng (hàng 0 và 63 không cập nhật), hai cột biên \(x = 0, 95\) bị ép `vort = 0` phá vỡ tính tuần hoàn theo \(x\).
- Năm preset đều giống nhau về tham số vì `apply_preset()` không nạp giá trị; `seed` không ảnh hưởng trường ban đầu; `view_mode = speed` chưa có trường vận tốc nên hiển thị nhầm `rho`.
- Clamp cứng `vort ∈ [-80, 80]` và `rho ∈ [0, 1]` giới hạn cường độ xoáy; `h` bị chặn `0.2` và cập nhật tường minh nên dễ khuếch tán số học khi tăng `viscosity` hoặc `time_scale`.
