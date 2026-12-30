# Sóng điện từ Maxwell 1D (`em_wave`)

- **Mã mô phỏng:** `em_wave` — **Tên:** Sóng điện từ Maxwell 1D (1D Maxwell EM Waves)
- **Phân loại:** Điện từ học (Electromagnetism) — **Bảng màu mặc định:** `copper`
- **Phương trình chính:** `∂B_z/∂t = -∂E_y/∂x`, `∂E_y/∂t = -(1/ε) ∂B_z/∂x`, `ε = n²`

## 1. Hiện tượng quan sát được trên màn hình

Màn hình chia làm hai vùng theo chiều dọc:

- **Hai phần ba trên** là **biểu đồ không gian–thời gian** (lịch sử `160` dòng) của điện trường `E_y`: trục ngang là không gian `x` (`400` ô lưới), thời gian trôi từ dưới lên trên (dòng mới nhất ở sát đáy vùng trên). Một xung Gauss hiện lên như vệt sáng chéo; sóng liên tục tạo các dải sáng–tối xen kẽ; khi gặp bản điện môi sẽ thấy tia phản xạ dội ngược sang trái và tia truyền qua tiếp tục sang phải với bước sóng bị nén lại.
- **Một phần ba dưới** là **hồ sơ sóng tức thời** của tổ hợp `(E_y + 0.5·B_z) / scale`, trong đó `scale = max(max|E|, 0.2)`. Vùng bản điện môi (nếu có) được đánh dấu bằng một dải sáng cộng thêm `0.35 + 0.25·|vy − 0.5|` (sáng hơn nhẹ ở mép trên/dưới của khung dưới).

Màu được ánh xạ qua bảng `copper` trên miền `[-1.6, 1.6]`. Khi không có bản (`slab_width = 0`), xung lan truyền thẳng sang phải rồi biến mất ở biên hấp thụ Mur; khi có bản điện môi (`n > 1`), xuất hiện xung phản xạ bên trái và xung truyền qua bên phải. Kéo chuột trái trên khung để bơm xung Gauss tại vị trí bất kỳ.

## 2. Cơ chế vật lý và toán học

Mô phỏng dùng **phương pháp FDTD 1D trên lưới Yee** cho cặp trường `(E_y, B_z)` trong hệ đơn vị chuẩn hóa `c = ε₀ = μ₀ = 1`, `Δx = 1`, với lưới cố định `NX = 400` ô (`x = 0..399`) và nguồn cố định tại `SRC_X = 24`:

1. **Phương trình Maxwell chuẩn hóa:** Từ phương trình trong `META`, bước cập nhật rời rạc với hệ số Courant `s = cfl` (`dt` trên thanh trượt, kẹp trong `0.05..0.95`) là:
   - Cập nhật từ trường: `B_i ← B_i − s·(E_{i+1} − E_i)` cho `i = 0..NX−2` (tương ứng `∂B_z/∂t = −∂E_y/∂x`).
   - Cập nhật điện trường: `E_i ← E_i − (s / ε_i)·(B_i − B_{i−1})` cho `i = 1..NX−2` (tương ứng `∂E_y/∂t = −(1/ε) ∂B_z/∂x`).
   - Trong chân không `ε = 1` nên tốc độ truyền `c = 1` ô/bước; trong bản điện môi `ε = n²`, tốc độ giảm còn `1/n` và bước sóng co lại `n` lần.
2. **Hình học bản điện môi:** `slab_width` được làm tròn và kẹp trong `0..320` (`NX − 80`). Nếu `slab_width = 0`, bản rỗng `(200, 200)`. Ngược lại bản đặt đối xứng giữa miền: `start = 200 − sw/2`, `end = start + sw`; các ô trong `[start, end)` có `ε = n_dielectric²`, ngoài bản `ε = 1`.
3. **Điều kiện biên:** Mặc định (`reflective = false`) dùng **biên hấp thụ Mur bậc 1** với `mur = (s − 1)/(s + 1)`:
   - `E[0] ← E_old[1] + mur·(E[1] − E_old[0])`
   - `E[399] ← E_old[398] + mur·(E[398] − E_old[399])`
   Khi `reflective = true` (chỉ bật bởi preset `standing_wave`), hai biên là tường cứng `E[0] = E[399] = 0` gây phản xạ toàn phần đảo pha.
4. **Nguồn phát:**
   - Ở chế độ `pulse`, `reset()` bơm một xung Gauss vào `E`: `E_i += 1.0·exp(−0.5·((i − cx)/pulse_width)²)` với `cx = SRC_X + ((seed % 7) − 3)·0.5` (lệch `±1.5` ô quanh `24`).
   - Ở chế độ `continuous`, mỗi bước Yee cộng thêm `E[24] += 0.4·sin(2π·pulse_freq·t)·s`, với `t` tăng thêm `s` mỗi bước.
   - Kéo chuột trái bơm trực tiếp xung Gauss vào `E` tại `cx = (x/width)·400` (biên độ `1.0` khi nhấn, `0.5` mỗi sự kiện kéo), áp dụng cho cả hai chế độ nguồn.
5. **Tắt dần và bước con:** Sau mỗi bước Yee, nếu `damping > 0` thì mọi `E` và `B` nhân với `(1 − damping)`. Mỗi lần gọi `step(dt)`, số bước Yee thực hiện là `sub = clamp(round(dt·60·time_scale), 1, 4)`; sau đó ghi một dòng vào lịch sử và tính lại chẩn đoán.

## 3. Bảng điều khiển và cấu hình mẫu

### Tham số điều khiển

| Khóa | Tên hiển thị (VI) | Ý nghĩa | Miền giá trị | Mặc định |
|---|---|---|---|---|
| `source_mode` | Chế độ nguồn | Chọn `pulse` (Xung Gauss) hoặc `continuous` (Sóng liên tục) | `pulse` / `continuous` | `pulse` |
| `pulse_freq` | Tần số xung | Tần số góc của nguồn liên tục `ω = 2π·pulse_freq`; bước sóng chân không `λ = 1/pulse_freq` ô | `0.01` – `0.15` (bước `0.005`) | `0.04` |
| `pulse_width` | Độ rộng xung | Độ lệch chuẩn `σ` của đường bao Gauss (ô lưới) khi bơm xung | `4.0` – `40.0` (bước `1.0`) | `12.0` |
| `n_dielectric` | Chiết suất n | Chiết suất bản điện môi; `ε = n²`, tốc độ trong bản `1/n` | `1.0` – `4.0` (bước `0.1`) | `2.0` |
| `slab_width` | Độ rộng bản điện môi | Bề rộng bản (ô lưới); `0` là không có bản | `0.0` – `200.0` (bước `5.0`) | `60.0` |
| `damping` | Tắt dần | Hệ số nhân `(1 − damping)` lên `E`, `B` mỗi bước Yee | `0.0` – `0.02` (bước `0.0005`) | `0.0005` |
| `dt` | Bước CFL dt | Hệ số Courant `s = c·Δt/Δx` của lưới Yee | `0.1` – `0.9` (bước `0.05`) | `0.5` |
| `time_scale` | Tốc độ thời gian | Nhân số bước con mỗi khung (`1`–`4` bước Yee/khung) | `0.1` – `3.0` (bước `0.1`) | `1.0` |
| `seed` | Hạt giống | Dịch tâm xung Gauss ban đầu `±1.5` ô khi `reset()` ở chế độ `pulse` | `1` – `9999` (bước `1`) | `42` |

- **Tương tác chuột:** nhấn/kéo chuột trái để bơm xung Gauss vào vị trí con trỏ; con lăn không có tác dụng. Cờ nội bộ `reflective` không có trên bảng điều khiển (mặc định `false`, chỉ bật bởi preset `standing_wave`).

### Cấu hình mẫu (Presets)

| ID | Tên (VI) | Đặc điểm tham số chính |
|---|---|---|
| `vacuum_pulse` | Xung trong chân không | `source_mode=pulse`, `n_dielectric=1.0`, `slab_width=0.0`, `damping=0.0002`, `pulse_freq=0.04`, `pulse_width=12.0`, `dt=0.5`, `time_scale=1.0` |
| `dielectric_slab` | Bản điện môi | `source_mode=pulse`, `n_dielectric=2.0`, `slab_width=60.0`, `damping=0.0005`, `pulse_freq=0.04`, `pulse_width=12.0`, `dt=0.5` |
| `fabry_perot` | Khoang Fabry-Perot | `source_mode=continuous`, `n_dielectric=2.5`, `slab_width=90.0`, `pulse_freq=0.035`, `damping=0.0001`, `dt=0.5` |
| `standing_wave` | Sóng dừng | `source_mode=continuous`, `pulse_freq=0.02`, `n_dielectric=1.0`, `slab_width=0.0`, `damping=0.0`, `reflective=true` |
| `impedance_mismatch` | Lệch trở kháng | `source_mode=pulse`, `n_dielectric=3.5`, `slab_width=30.0`, `pulse_width=10.0`, `damping=0.0005`, `pulse_freq=0.04`, `dt=0.5` |

## 4. Chỉ số đo lường và cách đọc

| Chỉ số | Tên (VI) | Công thức trong code | Cách đọc |
|---|---|---|---|
| `E Energy` | Năng lượng điện | `0.5 · Σ_{i=0}^{399} E_i²` | Tổng năng lượng điện trường trong miền; tăng khi bơm xung liên tục, giảm khi bị biên hấp thụ hoặc tắt dần |
| `B Energy` | Năng lượng từ | `0.5 · Σ_{i=0}^{398} B_i²` | Tổng năng lượng từ trường (bỏ ô biên `B[399]`); ở sóng lan truyền xấp xỉ cân bằng với `E Energy` |
| `Total Energy` (chính) | Tổng năng lượng | `E Energy + B Energy` | Chỉ số chính; theo dõi sự bảo toàn/bơm/hấp thụ năng lượng theo thời gian |
| `Reflection` | Phản xạ | `L / (L + R)`, `L = Σ_{i<sa}(E_i²+B_i²)` | Tỉ phần năng lượng điện từ ở bên trái bản (`i < sa`) trên tổng năng lượng ở hai phía ngoài bản; `0.000` khi không còn năng lượng |
| `Transmission` | Truyền qua | `R / (L + R)`, `R = Σ_{i≥sb}(E_i²+B_i²)` | Tỉ phần năng lượng ở bên phải bản (`i ≥ sb`); vùng trong bản `[sa, sb)` không tính vào cả hai nên `Reflection + Transmission = 1` khi còn năng lượng ngoài bản |
| `Steps` | Số bước | `steps` | Tổng số bước con Yee đã chạy (tăng theo `time_scale` và thời gian chạy) |

## 5. Thí nghiệm gợi ý

1. **Lan truyền xung chân không và biên Mur:** Chọn preset `vacuum_pulse`, quan sát biểu đồ không gian–thời gian khi xung đi từ `x ≈ 24` sang phải. Thử đổi `dt` từ `0.5` lên `0.9` rồi xuống `0.1`, và tăng `damping` lên `0.005`. *Câu hỏi:* Vì sao xung đi hết miền rồi `Total Energy` giảm dần về gần `0` thay vì dội lại từ biên phải? Độ dốc vệt xung trên đồ thị thay đổi thế nào theo `dt`?
2. **Phản xạ, truyền qua và nén bước sóng trong bản điện môi:** Chọn `dielectric_slab`, sau đó tăng `n_dielectric` lần lượt `1.5 → 2.0 → 3.0 → 3.5` và so sánh với `impedance_mismatch` (`n=3.5`, `slab_width=30`, `pulse_width=10`). Quan sát bước sóng bên trong dải sáng giữa khung và đọc `Reflection` / `Transmission`. *Câu hỏi:* Khi `n` tăng, vì sao bước sóng trong bản ngắn lại theo `λ/n` và biên độ xung phản xạ tăng lên? Nếu giảm `slab_width` xuống `5` hoặc `0` thì kết quả thay đổi ra sao?
3. **Cộng hưởng Fabry-Perot và sóng dừng:** Chọn `fabry_perot` (`continuous`, `n=2.5`, `slab_width=90`, `pulse_freq=0.035`, `damping=0.0001`), rồi quét `pulse_freq` qua các giá trị `0.02`, `0.035`, `0.05`, `0.10`. Sau đó chuyển sang `standing_wave` (`reflective=true`, `damping=0`, `pulse_freq=0.02`). *Câu hỏi:* Vì sao một số tần số làm năng lượng tích lũy mạnh trong bản (cộng hưởng khoang) còn tần số khác thì không? Ở `standing_wave`, vì sao xuất hiện các vân đứng cố định và `Total Energy` tăng liên tục theo `Steps`?

## 6. Hạn chế mô hình

- **Mô hình 1D phân cực tuyến tính, chuẩn hóa:** Chỉ có `E_y` và `B_z` biến thiên theo `x` với `c = ε₀ = μ₀ = 1`, không mô phỏng không gian 2D/3D, phân cực chéo, điện môi có tán dẫn theo tần số hay vật liệu từ tính.
- **Bản điện môi lý tưởng, đồng nhất:** `ε = n²` không đổi trong toàn bản, không có hấp thụ cục bộ trong vật liệu; `damping` chỉ là hệ số nhân đều `(1 − damping)` lên toàn bộ `E`, `B` sau mỗi bước.
- **Biên Mur bậc 1:** Hấp thụ tốt cho sóng vuông góc tần số thấp nhưng vẫn có phản xạ dư nhỏ với xung rất hẹp/tần số cao; biên tường cứng `reflective` không có trên UI mà chỉ bật qua preset `standing_wave`.
- **Nguồn và hạt giống giới hạn:** Ở chế độ `continuous` nguồn chỉ là sin cố định tại `x = 24`; `seed` chỉ dịch tâm xung ban đầu `±1.5` ô ở chế độ `pulse` khi `reset()` và không có tác dụng ở chế độ `continuous`.
- **Lưới cố định và hiển thị chuẩn hóa động:** `NX = 400`, `HIST = 160`, bản luôn căn giữa miền; màu hiển thị chia cho `scale = max(max|E|, 0.2)` nên không phản ánh trực tiếp biên độ tuyệt đối. Ở `standing_wave` (`damping = 0`, biên phản xạ) năng lượng tiếp tục tăng không giới hạn theo thời gian.
