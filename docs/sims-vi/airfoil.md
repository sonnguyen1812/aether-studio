# Dòng chảy cánh Joukowski (Joukowski Airfoil Flow)

Mô phỏng dòng chảy thế lý tưởng 2D quanh cánh Joukowski bằng ánh xạ bảo giác `z = ζ + a²/ζ`, với lưu số được đặt theo điều kiện Kutta tại mép sau. Bạn có thể xem hệ số áp suất `Cp`, tỷ số tốc độ `|V|/U` hoặc hàm dòng `ψ`, kéo chuột theo chiều dọc để đổi góc tấn và so sánh 5 cấu hình cánh mẫu. Bản đồ màu mặc định là `copper`.

## 1. Hiện tượng quan sát được trên màn hình

- Cánh nằm ngang giữa khung nhìn (miền `x ∈ [-2.5, 2.5]`, `y ∈ [-1.875, 1.875]`, dây cung dài khoảng `4a = 4`), mép trước bên trái, mép sau nhọn bên phải; thân cánh được tô màu tối cố định RGB `(14, 16, 22)`.
- Ở chế độ **Áp suất Cp**, vùng `Cp < 0` (hút) xuất hiện trên mặt trên cánh và lan rộng, đậm dần khi tăng góc tấn; điểm dừng có `Cp = +1`.
- Ở chế độ **Tốc độ |V|/U**, dòng tăng tốc quanh mép trước và mặt trên cánh, để lại hai điểm dừng tốc độ thấp trên bề mặt; cánh cong có điểm dừng lệch khỏi trục dây cung ngay cả khi góc tấn bằng 0.
- Ở chế độ **Hàm dòng ψ**, các dải đẳng trị `ψ` là các đường dòng uốn cong ôm quanh cánh; bề mặt cánh luôn là một đường dòng (`ψ = k·ln R`), và khi điều kiện Kutta thỏa mãn thì đường dòng chia tách đi qua đúng mép sau nhọn.
- Kéo chuột trái theo chiều dọc làm góc tấn thay đổi trực tiếp (0.15° mỗi pixel; kéo lên làm tăng góc tấn), toàn bộ trường được vẽ lại ngay lập tức. Hình ảnh là dòng chảy dừng nên không có tiến hóa theo thời gian.
- Ở **Hệ số tuần hoàn** khác 1.0, quanh mép sau xuất hiện vệt cực trị sắc nét (điểm kỳ dị vận tốc) do điều kiện Kutta bị vi phạm.

## 2. Cơ chế vật lý và toán học

### Phương trình từ META

```
z = ζ + a²/ζ,  Γ = 4πRU sin(α+β),  Cp = 1 - |V|²/U²
```

### Hình học cánh (`geo`)

- Đặt `a = 1`. Trong mặt phẳng `ζ`, cánh được sinh từ đường tròn tâm `c = (c_x, c_y) = (-thickness·a, +camber·a)`, bán kính `R = sqrt((a - c_x)² + c_y²) = a·sqrt((1 + thickness)² + camber²)`.
- Vòng tròn đi qua `ζ = a` (vì `|a - c| = R`), nên ảnh Joukowski có mép sau nhọn tại `z = 2a`; điểm trái nhất `ζ_le = c_x - R` cho mép trước `z_le = ζ_le + a²/ζ_le`, dây cung `c = |2a - z_le|`.
- Góc `β = atan2(c_y, a - c_x) = atan2(camber, 1 + thickness)` (radian) là góc nhìn từ tâm vòng tròn tới tiền ảnh mép sau. Tăng `camber` làm `β > 0`, cánh cong lên và sinh lực nâng dương ngay ở `α = 0`; tăng `thickness` phóng to vòng tròn và làm cánh dày hơn.

### Nghiệm giải tích và điều kiện Kutta (`sample`, `lift_coeff`)

- Thế phức trong mặt phẳng `ζ` (với `d = ζ - c`):
  `W(ζ) = U[d·e^{-iα} + R²·e^{iα}/d] + i·k·ln(d)`,  `k = circulation_boost · 2·R·U·sin(α + β)`.
- Lưu số tương ứng có độ lớn `Γ = 2πk = 4π·R·U·boost·sin(α + β)` (đúng công thức META khi `boost = 1`); với `α + β > 0` dòng tuần hoàn theo chiều kim đồng hồ nên tạo lực nâng hướng lên.
- Khi `boost = 1`, điểm dừng sau trên vòng tròn rơi đúng vào tiền ảnh mép sau (góc `-β`), tức điều kiện Kutta được thỏa mãn. Khi `boost ≠ 1`, điểm dừng rời mép sau và vận tốc lý thuyết trở nên kỳ dị tại mép sau nhọn.
- Vận tốc phức: `dW/dz = (dW/dζ)/(dz/dζ)` với
  `dW/dζ = U[e^{-iα} - R²·e^{iα}/d²] + i·k/d`,  `dz/dζ = 1 - a²/ζ²`.
  Từ đó tỷ số tốc độ `|V|/U = |dW/dz|/U` và `Cp = 1 - |V|²/U²`.
- Hàm dòng: `ψ = Im{U[d·e^{-iα} + R²·e^{iα}/d]} + k·ln|d|`.
- Ánh xạ ngược (`inverse`): giải `ζ² - zζ + a² = 0`, chọn nghiệm nằm xa tâm `c` hơn (ngoài vòng tròn); nếu `|ζ - c| < R` thì điểm nằm trong thân cánh. Tại gần `dz/dζ = 0` (mép sau), nếu `|dz/dζ| < 1e-4` code nhân vận tốc với `1e4` để tránh chia cho 0.
- Hệ số lực nâng theo Kutta–Joukowski: `Cl = 4πk/(U·c) = 8π·R·boost·sin(α+β)/c` (chặn trong `[-99, 99]`). Với bản phẳng mỏng `R ≈ a`, `c ≈ 4a` nên `Cl ≈ 2π·sin α`, khớp độ dốc `2π` của lý thuyết cánh mỏng.

### Bước tính mỗi khung hình và hiển thị (`step`, `render_field`)

- Đây là nghiệm dừng giải tích: `step()` chỉ tăng bộ đếm `steps`; mỗi lần vẽ, trường được tính lại từ tham số hiện tại. Vì vậy `time_scale` và `seed` không ảnh hưởng trường, còn `flow_speed` (`U`) triệt tiêu trong `|V|/U`, `Cp`, `Cl` và cả `ψ` sau khi chuẩn hóa theo `ψ_max`.
- Mỗi pixel trong khung nhìn `x ∈ [-2.5, 2.5]`, `y ∈ [-1.875, 1.875]` (trục `y` hướng lên) được ánh xạ ngược và lấy mẫu; pixel trong thân cánh gán RGB `(14, 16, 22, 255)`.
- Dải màu theo chế độ xem: **pressure** `[-2.5, 1.0]`; **speed** `[0.0, 2.5]`; **streamfunction** `[-ψ_max, ψ_max]` với `ψ_max = max|ψ|` ngoài cánh (màu đối xứng quanh `ψ = 0`).

## 3. Bảng điều khiển và cấu hình mẫu

### Tham số điều khiển

| Khóa | Nhãn tiếng Việt | Kiểu / Miền giá trị | Mặc định | Ý nghĩa |
|---|---|---|---|---|
| `preset` | Kịch bản | chọn 1 trong 5 preset | `symmetric_airfoil` | Áp dụng bộ tham số mẫu và đặt lại bộ đếm |
| `angle_of_attack` | Góc tấn | `-20 .. 20` (bước `0.5`), đơn vị `°` | `6.0` | Góc `α` giữa dòng tới và dây cung; dương cho lực nâng hướng lên |
| `camber` | Độ cong | `0.0 .. 0.2` (bước `0.005`) | `0.04`* | Độ lệch dọc `c_y = camber·a` của tâm vòng tròn; tạo cánh cong và lực nâng ở `α = 0` |
| `thickness` | Độ dày | `0.02 .. 0.25` (bước `0.005`) | `0.12` | Độ lệch ngang `c_x = -thickness·a` của tâm vòng tròn; tăng độ dày cánh |
| `circulation_boost` | Hệ số tuần hoàn | `0.0 .. 2.0` (bước `0.05`) | `1.0` | Nhân trực tiếp lưu số `Γ`; `1.0` là điều kiện Kutta chuẩn, khác 1 làm điểm dừng rời mép sau |
| `flow_speed` | Tốc độ dòng | `0.5 .. 3.0` (bước `0.1`) | `1.0` | Vận tốc dòng tới `U`; triệt tiêu khỏi mọi trường chuẩn hóa và chỉ số |
| `view_mode` | Chế độ xem | `pressure`, `speed`, `streamfunction` | `pressure` | Trường vật lý được tô màu (`Cp`, `|V|/U`, `ψ`) |
| `resolution` | Độ phân giải | `64 .. 256` (bước `32`) | `128` | Chỉ đặt mật độ lưới lấy mẫu cho `Max Speed`/`Min Cp`: `m = clamp(resolution/4, 16, 64)` |
| `time_scale` | Tốc độ thời gian | `0.1 .. 4.0` (bước `0.1`) | `1.0` | Lưu giá trị nhưng không có tác dụng (nghiệm dừng) |
| `seed` | Hạt giống ngẫu nhiên | `0 .. 9999` (bước `1`) | `1337` | Lưu giá trị, không ảnh hưởng mô phỏng |

\* Mặc dù `ParamSpec` khai báo `camber = 0.04`, hàm `new()` gọi `apply_preset("symmetric_airfoil")` nên trạng thái khởi tạo thực tế là `camber = 0.0`, `α = 6°`, `thickness = 0.12`, `boost = 1.0`.

**Tương tác chuột:** kéo chuột trái theo chiều dọc cập nhật trực tiếp `α ← clamp(α + 0.15·(y_cũ − y_mới), −20°, 20°)` với `y` là toạ độ pixel trên canvas (kéo lên trên làm `y` giảm nên `α` tăng, 0.15°/pixel); nhả chuột kết thúc kéo. Cuộn chuột không có tác dụng.

### Cấu hình mẫu (preset)

Mỗi preset đặt `flow_speed = 1.0` và gọi `reset()` (`steps = 0`, `dragging = false`); không thay đổi `view_mode`, `resolution`, `time_scale`, `seed`. ID không hợp lệ quay về `symmetric_airfoil`.

| ID | Tên tiếng Việt | α (°) | Camber | Thickness | Boost | Đặc điểm |
|---|---|---|---|---|---|---|
| `symmetric_airfoil` | Cánh đối xứng | `6.0` | `0.0` | `0.12` | `1.0` | Cánh đối xứng dày 12%; `Cl ≈ 0.73` |
| `cambered_wing` | Cánh có độ cong | `4.0` | `0.08` | `0.12` | `1.0` | Cong rõ; ngay ở `α = 0` đã có `Cl ≈ 0.50` (góc không nâng `α ≈ -4.1°`) |
| `high_aoa` | Góc tấn cao | `15.0` | `0.03` | `0.10` | `1.0` | Vùng hút mạnh, `Cl ≈ 1.95` nhưng vẫn không tách dòng |
| `high_circulation` | Tuần hoàn cao | `8.0` | `0.05` | `0.12` | `1.8` | `Cl ≈ 2.30` (gấp 1.8 lần chuẩn), có kỳ dị vận tốc ở mép sau |
| `flat_plate` | Bản phẳng | `6.0` | `0.0` | `0.02` | `1.0` | Cánh mảnh gần bản phẳng; `Cl ≈ 0.67`, sát `2π·sin 6° ≈ 0.66` |

## 4. Chỉ số đo lường và cách đọc

| Chỉ số | Công thức / Nguồn | Ý nghĩa |
|---|---|---|
| **Lift Coefficient Cl** | `clamp(4πk/(U·c), -99, 99) = 8π·R·boost·sin(α+β)/c` (chỉ số chính) | Hệ số lực nâng theo Kutta–Joukowski; dương là lực nâng hướng lên; tỷ lệ thuận `boost` và gần `2π·sin(α+β)` với cánh mỏng; không phụ thuộc `flow_speed` |
| **Stagnation Angle** | `(α + β + 180°) mod 360° − 180°` | Giá trị `α + β` (độ) đã gói vào `(-180°, 180°]` — góc đặc trưng của điều kiện Kutta; bằng `0` khi `α = −β` (cánh cong không lực nâng). Không phụ thuộc `circulation_boost` nên không phản ánh điểm dừng thực khi `boost ≠ 1` |
| **Max Speed** | `max |V|/U` ngoài cánh trên lưới `m×m`, `m = clamp(resolution/4, 16, 64)`, ô trải trên `x ∈ [-2.5, 2.5]`, `y ∈ [-1.875, 1.875]` | Tốc độ đỉnh chuẩn hóa; tăng theo `α`, `camber`, `boost`; đỉnh thường nằm trên mặt trên gần mép trước |
| **Min Cp** | `min (1 − |V|²/U²)` trên cùng lưới mẫu | Độ hút mạnh nhất trên cánh; càng âm càng dễ có `Cl` lớn; có thể rất âm nếu điểm mẫu rơi sát mép sau khi `boost ≠ 1` |
| **Steps** | Bộ đếm bước `step()` | Số khung hình/bước đã chạy kể từ lần `reset()` hoặc chọn preset gần nhất |

## 5. Thí nghiệm gợi ý

1. **Độ dốc lực nâng và lý thuyết cánh mỏng:** chọn preset `flat_plate`, giữ `view_mode = pressure`. Đặt `angle_of_attack` lần lượt `-6°`, `-2°`, `0°`, `2°`, `4°`, `6°`, `10°` và ghi `Lift Coefficient Cl` cùng `Stagnation Angle`. So sánh với `2π·sin α` (ví dụ ở `6°` code cho `Cl ≈ 0.67` so với `0.66`). Quan sát vùng `Cp` âm trên mặt trên cánh lan rộng dần khi `α` tăng. Câu hỏi: vì sao `Cl` gần như tuyến tính theo `α` và đối xứng qua `α = 0` với cánh đối xứng?
2. **Độ cong và hệ số tuần hoàn:** chọn `symmetric_airfoil`, kéo `camber` lên `0.08` rồi đặt `angle_of_attack = 0°`: `Cl` chuyển từ `0` sang dương (`≈ 0.50`) và `Stagnation Angle` báo `≈ 4.1°`. Tiếp theo chọn `high_circulation` (`boost = 1.8`) và chuyển `view_mode = speed`: so sánh `Cl ≈ 2.30` với `boost = 1.0` (`≈ 1.28`), đồng thời quan sát vệt cực trị sắc ở mép sau. Câu hỏi: tăng `boost` làm tăng `Cl` tuyến tính nhưng phá vỡ điều kiện Kutta ở mép sau như thế nào, và `Stagnation Angle` có đổi không?
3. **Góc tấn cao và không có hiện tượng dừng (stall):** chọn `high_aoa` (`α = 15°`), xem lần lượt `pressure`, `speed`, `streamfunction`; sau đó kéo chuột lên để đẩy `α` tới `20°` và quan sát `Min Cp` âm dần, `Max Speed` tăng, `Cl` tiếp tục tăng (tới `≈ 2.5`). Câu hỏi: vì sao mô hình không bao giờ có điểm dừng hay tách dòng dù `α` rất lớn?

## 6. Hạn chế của mô hình

- **Dòng thế lý tưởng 2D, không nhớt, không nén, không xoáy:** không có lớp biên, tách dòng, hiện tượng dừng (stall), bóng lưu vết hay lực cản (nghịch lý d'Alembert: lực cản bằng 0).
- **Không có động lực thời gian:** `step()` chỉ tăng bộ đếm; `time_scale` và `seed` vô tác dụng; `flow_speed` triệt tiêu khỏi mọi trường chuẩn hóa và chỉ số, nên đổi nó không làm thay đổi hình ảnh hay kết quả đo.
- **Điều kiện Kutta chỉ đúng ở `circulation_boost = 1.0`:** lệch khỏi 1 làm điểm dừng rời mép sau, tạo kỳ dị vận tốc tại mép sau nhọn; code khuếch đại thêm bằng ngưỡng `|dz/dζ| < 1e-4 → ×1e4`. Chỉ số `Stagnation Angle` vẫn chỉ báo `α + β` bất kể `boost`.
- **Hình học hạn chế:** chỉ là họ một tham số các vòng tròn Joukowski đi qua `ζ = a`, nên mép sau luôn nhọn và không mô phỏng được biên dạng cánh tùy ý; `camber` và `thickness` là độ lệch tâm vòng tròn trong mặt `ζ`, không phải tỷ lệ hình học trực tiếp của cánh.
- **Đo lường và hiển thị thô:** `Max Speed`/`Min Cp` lấy mẫu trên lưới tối đa `64×64` nên có thể bỏ sót đỉnh cục bộ hoặc trúng kỳ dị mép sau; `resolution` chỉ đổi lưới mẫu này chứ không đổi độ phân giải ảnh (theo kích thước canvas). Dải màu bị cắt ở `pressure [-2.5, 1.0]` và `speed [0, 2.5]` nên vùng cực trị bị bão hoà màu.
