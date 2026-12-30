# Bất Ổn Định Kelvin–Helmholtz

- **Mã mô phỏng:** `kelvin_helmholtz`
- **Danh mục:** Chất lưu (Fluid)
- **Phương trình hiển thị trong META:** `dx_i/dt = −(1/2π) Σ_{j≠i} Γ_j (y_i−y_j)/r²_{ij},  dy_i/dt = (1/2π) Σ_{j≠i} Γ_j (x_i−x_j)/r²_{ij}`
- **Bảng màu mặc định:** `coolwarm`

## 1. Hiện tượng quan sát được trên màn hình

Một lớp xoáy điểm rời rạc xếp xen kẽ dấu dương (đỏ cam) và dấu âm (xanh lam) chạy ngang qua vùng giữa màn hình. Ban đầu chúng nằm gần như thẳng hàng kèm một dao động hình sin nhỏ, rồi từng nhóm xoáy dồn lại và cuộn tấm xoáy thành các cuộn xoáy (billow) đối xứng: hai dòng trượt ngược chiều bị kéo vào nhau, các xoáy cùng dấu xích lại gần và nhập thành xoáy lớn hơn. Sau vài giây, mô hình chuyển sang các cụm xoáy lớn quay tròn rồi dần trộn thành đám rối xoáy nhỏ đan xen.

Ở chế độ **Độ xoáy** (`vorticity`), mỗi xoáy là một chấm tròn bán kính `2 + min(|Γ|·90, 4)` px (khoảng 2,75 px ở mặc định, tối đa 6 px khi lưu số lớn). Ở chế độ **Hạt xoáy** (`particles`), 120 hạt mồi vẽ vệt ngắn kéo dài gấp 6 lần độ dời thực trong bước vừa rồi, màu đỏ nếu tổng độ xoáy cục bộ dương và xanh nếu âm — vệt hạt cho thấy rõ hai dòng trượt bị cuốn vào lõi cuộn. Nhấp chuột trái vào màn hình sẽ bơm thêm một cặp xoáy lưỡng cực (dương và âm cách nhau 0,04 đơn vị thế giới, cường độ `±0,05·shear`).

## 2. Cơ chế vật lý / toán học theo code

Mô hình là hệ xoáy điểm 2D thuần Biot–Savart: mỗi xoáy `i` có lưu số cố định `Γ_i` (không đổi theo thời gian) và dịch chuyển theo tổng vận tốc do mọi xoáy khác gây ra, đúng phương trình trong META.

- **Khởi tạo lớp cắt (`reset`):** `n = clamp(vortex_count, 64, 600)` xoáy đặt tại `x_i = (i/n − 0,5)·1,6`, `y_i = A·sin(2πx/0,8) + (rng−0,5)·0,5A` với `A = perturbation`; dấu luân phiên `+1, −1, +1, …`; lưu số mỗi xoáy `Γ = ±g` với `g = shear / (0,5·n)`. Bước sóng nhiễu 0,8 trên miền rộng 1,6 nên có đúng 2 chu kỳ sin dọc lớp cắt (thành 2 cuộn chính). Tổng lưu số tuyệt đối bằng `2·shear`.
- **Làm mịn lõi xoáy:** bình phương bán kính lõi `ε² = 0,002 + 0,02·viscosity` (mặc định 0,0024, tức `ε ≈ 0,049`), thay `r²` bằng `r² + ε²` trong mọi mẫu số để tránh vận tốc phân kỳ khi hai xoáy tiến sát nhau. Đây là vai trò "độ nhớt" trong code — nó không khuếch tán hay tắt dần xoáy.
- **Tính vận tốc (`pair_vel`):** duyệt mọi cặp `i < j` (`O(N²)`), hằng số `k = 1/2π`, `inv = k / (r² + ε²)`, `r = (x_i − x_j, y_i − y_j)`; đóng góp cho `i`: `dx_i/dt −= Γ_j·r_y·inv`, `dy_i/dt += Γ_j·r_x·inv`; cặp đóng góp ngược dấu đối xứng cho `j`.
- **Tích phân thời gian:** bước `h = dt·time_scale`; phương pháp Runge–Kutta bậc 2 (trung điểm) — tính `k1 = pair_vel(p)`, nội suy `mid = p + 0,5h·k1`, tính `k2 = pair_vel(mid)`, cập nhật `p += clamp(h·k2, ±0,15)`. Mọi vị trí bị kẹp trong hộp thế giới `[−1,5; 1,5]²`.
- **Hạt mồi:** 120 hạt đặt ngẫu nhiên trong `x ∈ [−0,7; 0,7]`, `y ∈ [−0,6; 0,6]`, cũng tiến hóa bằng RK2 với trường vận tốc `point_vel` của toàn bộ xoáy. Màu hạt dùng tổng `Σ Γ/(r² + 4ε²)`.
- **Phạm vi hiển thị:** hệ số `sc = min(w, h)·0,55/0,85`, nên nửa cạnh ngắn ánh xạ tới tọa độ thế giới 0,85; xoáy có thể trôi ra ngoài khung nhưng vẫn tương tác cho tới biên cứng ±1,5.
- **Áp dụng preset và tham số:** `shear` và `perturbation` chỉ được đọc trong `reset()`, còn `set_param` không gọi `reset` cho hai khóa này — thay đổi chúng giữa chừng chỉ có hiệu lực sau khi đổi `seed`, `vortex_count` hoặc bấm lại preset. `viscosity`, `time_scale`, `view_mode` có hiệu lực tức thì; `seed` và `vortex_count` gọi `reset()` ngay.

## 3. Bảng điều khiển và cấu hình mẫu

### Bảng điều khiển

| Khóa | Nhãn (VI) | Ý nghĩa | Miền giá trị | Mặc định |
|---|---|---|---|---|
| `vortex_count` | Số xoáy | Số xoáy điểm của lớp cắt chính (đổi sẽ `reset`) | 64–600 (bước 16) | 240 |
| `shear` | Cường độ cắt | Tổng cắt của lớp; mỗi xoáy nhận `g = shear/(0,5n)` (chỉ áp dụng khi `reset`) | 0,2–3,0 (bước 0,05) | 1,0 |
| `perturbation` | Biên độ nhiễu loạn | Biên độ `A` của dao động sin và nhiễu ngẫu nhiên (±0,25A) khi `reset` | 0,0–0,5 (bước 0,01) | 0,08 |
| `viscosity` | Độ nhớt | Nới rộng lõi xoáy `ε² = 0,002 + 0,02·ν` (có hiệu lực ngay) | 0,0–0,2 (bước 0,005) | 0,02 |
| `time_scale` | Tốc độ thời gian | Hệ số nhân bước thời gian `h = dt·time_scale` | 0,1–3,0 (bước 0,1) | 1,0 |
| `view_mode` | Chế độ hiển thị | `vorticity` = Độ xoáy (chấm xoáy), `particles` = Hạt xoáy (vệt hạt mồi) | chọn 1 trong 2 | `vorticity` |
| `seed` | Hạt giống | Seed RNG cho nhiễu ngẫu nhiên và vị trí hạt mồi (đổi sẽ `reset`) | 1–9999 (bước 1) | 1337 |

### Cấu hình mẫu (presets)

| ID | Tên (VI) | Tham số chính | Cách khởi tạo |
|---|---|---|---|
| `classic` | Cuộn cổ điển | `shear 1,0`; `perturbation 0,08`; `viscosity 0,02` | Một lớp cắt ngang, 240 xoáy xen kẽ dấu, nhiễu sin 2 bước sóng |
| `double_shear` | Cắt kép | `shear 1,0`; `perturbation 0,08`; `viscosity 0,02` | Thêm lớp thứ hai song song tại `y = 0,7` với `n/2` xoáy (tối thiểu 8) đảo dấu, không có nhiễu ngẫu nhiên; tổng `1,5n` xoáy (360) |
| `strong_shear` | Cắt mạnh | `shear 2,0`; `perturbation 0,12`; `viscosity 0,02` | Một lớp cắt như `classic` nhưng lưu số gấp đôi, cuộn nhanh hơn |
| `low_noise` | Nhiễu thấp | `shear 1,0`; `perturbation 0,02`; `viscosity 0,02` | Một lớp gần như phẳng, chỉ nhiễu sin rất nhỏ nên thời gian ủ bất ổn lâu hơn |
| `turbulent` | Rối loạn | `shear 1,2`; `perturbation 0,25`; `viscosity 0,01` | Một lớp bị làm nhiễu mạnh, vỡ nhanh thành nhiều xoáy nhỏ đan xen |

Preset chỉ đặt `preset`, `shear`, `perturbation`, `viscosity` rồi gọi `reset()`; không thay đổi `vortex_count`, `time_scale`, `view_mode`, `seed`.

## 4. Chỉ số đo lường và cách đọc

- **Enstrophy (chỉ số chính):** `Σ Γ_i²` trên toàn bộ xoáy. Ở mặc định (240 xoáy, `g = 1/120`) hiển thị `0,017`; `double_shear` là `0,025`; `strong_shear` là `0,067`; `turbulent` là `0,024`. Vì `Γ_i` cố định trong lúc chạy, chỉ số này gần như bất biến và chỉ nhảy khi bơm xoáy bằng chuột hoặc `reset`.
- **Circulation:** `Σ |Γ_i|`, tức tổng lưu số tuyệt đối — bằng `2·shear` với lớp đơn (`2,000` ở mặc định) và `3·shear` với `double_shear` (`3,000`). Cũng là đại lượng bảo toàn ngoài lúc bơm xoáy/`reset`.
- **Max Vorticity:** `max|Γ_i| / (π·ε²)` — độ xoáy đỉnh ước lượng của lõi lớn nhất. Mặc định `≈ 1,105`; tăng khi `shear` lớn (lưu số lớn hơn), giảm khi tăng `viscosity` (lõi rộng hơn), và thay đổi ngay khi kéo thanh `viscosity`.
- **Vortex Count:** số xoáy hiện có trong hệ (gồm cả xoáy bơm bằng chuột; `double_shear` mặc định 360).
- **Steps:** số bước tích phân đã thực hiện kể từ lần `reset` gần nhất.

## 5. Thí nghiệm gợi ý

1. **Vai trò của nhiễu loạn:** so sánh `low_noise` (`perturbation 0,02`) với `classic` (`0,08`) và `turbulent` (`0,25`), giữ nguyên các tham số khác, ở chế độ `particles`. *Câu hỏi:* Thời gian từ lúc bắt đầu tới khi tấm xoáy cuộn rõ rệt thay đổi thế nào theo `perturbation`, và khi nào hệ vỡ thẳng thành đám rối thay vì hình thành hai cuộn lớn?
2. **Cường độ cắt và lõi nhớt:** chọn `strong_shear` (`shear 2,0`), quan sát tốc độ cuộn rồi kéo `viscosity` từ `0,0` lên `0,2` khi đang chạy. *Câu hỏi:* `Max Vorticity` giảm bao nhiêu lần giữa `ν = 0` và `ν = 0,2`, trong khi `Enstrophy` và `Circulation` có đổi không? Vì sao lõi rộng hơn làm các xoáy tương tác yếu hơn nhưng không làm tắt xoáy?
3. **Hai lớp cắt và bơm lưỡng cực:** chọn `double_shear` (lớp thứ hai ở `y = 0,7`, đảo dấu), sau đó nhấp chuột trái vài lần dọc theo lớp dưới để bơm cặp xoáy lưỡng cực. *Câu hỏi:* Hai lớp cuộn độc lập hay hút/đẩy lẫn nhau? Mỗi cú nhấp làm `Vortex Count`, `Circulation` và `Enstrophy` tăng thêm bao nhiêu?

## 6. Hạn chế mô hình

- Đây là hệ xoáy điểm rời rạc (mô hình Euler 2D lý tưởng hóa), không phải trường vận tốc trên lưới: không có phương trình áp suất, không có biên tuần hoàn hay điều kiện biên vật lý, chỉ kẹp vị trí cứng trong `[−1,5; 1,5]²`.
- "Độ nhớt" chỉ là bán kính lõi `ε²` làm mịn mẫu số Biot–Savart, không phải nhớt vật lý; `Γ_i` không bao giờ khuếch tán, tắt dần hay sáp nhập về lưu số (khi xoáy "nhập", chỉ vị trí thay đổi, số xoáy và `Σ Γ_i²` giữ nguyên).
- Tích phân chi phí `O(N²)` mỗi bước cho xoáy và `O(N)` cho từng hạt mồi; `RK2` với bước kẹp `±0,15` và trần vị trí `±1,5` có thể gây sai lệch khi `time_scale` lớn hoặc mật độ xoáy dày.
- Nhiễu ban đầu là sin thuần 2 bước sóng cố định (`λ = 0,8`), nên mô hình minh họa cơ chế cuộn và trộn chứ không phải phổ nhiễu rộng hay chuyển tiếp rối đầy đủ; đổi `shear`/`perturbation` cần `reset` mới thấy tác dụng.
