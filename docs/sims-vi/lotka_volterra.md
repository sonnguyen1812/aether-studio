# Mô Hình Săn Mồi–Con Mồi Lotka–Volterra (`lotka_volterra`)

- **Danh mục:** Hệ phức hợp (`Complex Systems`)
- **Phương trình chính:** `dx/dt = αx − βxy,  dy/dt = δxy − γy`
- **Bảng màu mặc định:** `copper`

## 1. Hiện tượng quan sát được trên màn hình

Giao diện chia thành hai vùng chính:

- **Mặt phẳng pha (phần lớn màn hình):** trục ngang biểu diễn số lượng con mồi `x`, trục dọc biểu diễn số lượng thú săn mồi `y`, cả hai tuyến tính trong miền `[0, 30] × [0, 30]`. Quỹ đạo để lại vệt màu đồng (`copper`) sáng dần theo thời gian và chấm tròn vàng nhạt đánh dấu trạng thái hiện tại. Ở mô hình thuần, vệt quỹ đạo khép kín thành các vòng bao quanh điểm cân bằng `(γ/δ, α/β)`.
- **Biểu đồ chuỗi thời gian (góc trên bên phải):** vẽ hai đường dao động theo thời gian trên cùng thang đo chuẩn hóa theo giá trị lớn nhất: đường màu cam là con mồi, đường màu xanh lam là thú săn mồi. Đỉnh của thú săn mồi xuất hiện trễ pha sau đỉnh của con mồi do phản hồi dương/âm có độ trễ giữa hai quần thể.
- **Tương tác chuột:** nhấp chuột vào mặt phẳng pha để đặt ngay trạng thái ban đầu mới `(prey, pred)` tương ứng với vị trí con trỏ (xóa vệt cũ và lịch sử thời gian).

## 2. Cơ chế toán học và thuật toán

Hệ hai phương trình vi phân thường (ODE) mô tả hai quần thể tương tác:

- `dx/dt = αx − βxy`: con mồi tăng theo cấp số mũ với tốc độ `α` khi ít kẻ săn mồi, và bị ăn giảm theo tích `xy` với hệ số `β`.
- `dy/dt = δxy − γy`: thú săn mồi nhân lên nhờ chuyển hóa con mồi với hệ số `δ` và chết tự nhiên theo cấp số mũ với hệ số `γ`.

Với mô hình thuần (không có số hạng phụ), điểm cân bằng khác không là `(x*, y*) = (γ/δ, α/β)` và hệ có đại lượng bảo toàn `H(x, y) = δx − γ ln x + βy − α ln y`, nên các quỹ đạo trong mặt phẳng pha là những đường khép kín.

**Thuật toán tích phân (`step`):**
- Mỗi khung hình đặt tổng bước thời gian `total = dt · time_scale · 2.0`.
- Chia thành 8 bước con, mỗi bước có bước nhỏ `h = min(total / 8, 0.02)` và tích phân bằng **Runge–Kutta bậc 4 (RK4)** cổ điển (4 lần gọi `deriv` mỗi bước con).
- Sau mỗi bước con, cả `prey` và `pred` được kẹp trong `[0.01, 200.0]`; đầu vào `deriv` cũng lấy `max(0.0)`.
- Lịch sử lưu tối đa 1500 điểm vệt pha (khi vượt 1500 sẽ bỏ 500 điểm cũ nhất) và 240 mẫu cho mỗi chuỗi thời gian (khi vượt 240 sẽ bỏ 80 mẫu cũ nhất).
- Khi chọn preset đặc biệt, `dx/dt` được cộng thêm số hạng phụ tương ứng trong `deriv` (chi tiết ở Mục 3); `dy/dt` giữ nguyên ở mọi preset.

## 3. Bảng điều khiển và cấu hình mẫu

### Bảng điều khiển (`CONTROLS`)

| Khóa | Nhãn gốc | Ý nghĩa | Miền giá trị | Bước | Mặc định |
|---|---|---|---|---|---|
| `alpha` | Prey Growth α | Tốc độ tăng tự nhiên của con mồi | `0.1 – 3.0` | `0.05` | `1.0` |
| `beta` | Predation β | Hệ số săn mồi (tốc độ con mồi bị ăn) | `0.05 – 2.0` | `0.05` | `0.4` |
| `gamma` | Predator Death γ | Tốc độ chết tự nhiên của thú săn mồi | `0.05 – 2.0` | `0.05` | `0.5` |
| `delta` | Predator Growth δ | Hiệu suất sinh trưởng thú săn mồi từ con mồi | `0.02 – 1.5` | `0.02` | `0.2` |
| `prey0` | Initial Prey | Số con mồi ban đầu (đổi giá trị sẽ tự reset) | `0.5 – 30.0` | `0.5` | `10.0` |
| `pred0` | Initial Predators | Số thú săn mồi ban đầu (đổi giá trị sẽ tự reset) | `0.5 – 30.0` | `0.5` | `5.0` |
| `time_scale` | Time Scale | Hệ số nhân tốc độ thời gian mô phỏng | `0.1 – 3.0` | `0.1` | `1.0` |
| `seed` | Seed | Hạt giống (lưu lại nhưng không ảnh hưởng động lực học xác định) | `1.0 – 9999.0` | `1.0` | `1337.0` |

### Cấu hình mẫu (`PRESETS`)

| ID | Tên gốc | Tên tiếng Việt | Tham số (`α, β, γ, δ, prey0, pred0`) | Số hạng phụ thêm vào `dx/dt` |
|---|---|---|---|---|
| `classic` | Classic Cycles | Chu trình cổ điển | `1.0, 0.4, 0.5, 0.2, 10.0, 5.0` | Không có (quỹ đạo khép kín chuẩn) |
| `stable` | Stable Equilibrium | Cân bằng ổn định | `1.0, 0.4, 0.5, 0.2, 2.5, 2.5` (`γ/δ, α/β`) | Không có; khi `reset()` nhân `prey` thêm `1.002` và `pred` thêm `0.998` (thành `2.505` và `2.495`) |
| `damped` | Damped Spiral | Xoắn ốc tắt dần | `1.0, 0.4, 0.5, 0.2, 12.0, 6.0` | `−0.08x` (làm quỹ đạo xoắn ốc co dần về điểm cân bằng mới `(2.5, 2.3)`) |
| `outbreak` | Prey Outbreak | Bùng phát con mồi | `1.2, 0.4, 0.5, 0.2, 24.0, 1.0` | `−0.03·x²/(x+1)` (kiềm chế tăng trưởng khi mật độ con mồi cao) |
| `harvest` | Harvesting | Khai thác | `1.0, 0.4, 0.5, 0.2, 14.0, 4.0` | `−0.55` (khai thác cố định mỗi đơn vị thời gian) |

## 4. Chỉ số đo lường (`metrics`) và cách đọc

| Chỉ số | Ý nghĩa | Cách đọc |
|---|---|---|
| `Prey` | Giá trị hiện tại của quần thể con mồi `x` (2 chữ số thập phân) | Chỉ số chính (`primary_metric`); tăng nhanh khi thú săn mồi ít, giảm khi bị săn mạnh |
| `Predators` | Giá trị hiện tại của quần thể thú săn mồi `y` (2 chữ số thập phân) | Tăng trễ sau `Prey`, giảm khi con mồi cạn kiệt |
| `Mean Prey (window)` | Trung bình cộng `Prey` trên cửa sổ lịch sử gần nhất (160–240 mẫu cuối) | Cho biết mức nền con mồi trong khoảng vài giây gần đây, ít dao động hơn giá trị tức thời |
| `Mean Predators (window)` | Trung bình cộng `Predators` trên cùng cửa sổ lịch sử | Dùng so sánh mức nền hai quần thể giữa các preset hoặc sau khi tăng hệ số khai thác |
| `Steps` | Số khung hình đã tích phân kể từ lần reset gần nhất | Đếm thời gian mô phỏng đã trôi qua (tăng thêm 1 sau mỗi lần gọi `step`) |

## 5. Thí nghiệm gợi ý

1. **Khép kín so với tắt dần (`classic` vs `damped`):**
   - Chọn `classic` (`α=1, β=0.4, γ=0.5, δ=0.2`, bắt đầu tại `(10, 5)`), quan sát vệt pha khép kín quanh `(2.5, 2.5)` và đỉnh con mồi màu cam vượt trước đỉnh thú săn mồi màu xanh trên đồ thị thời gian.
   - Chuyển sang `damped` (bắt đầu tại `(12, 6)`), theo dõi vệt pha xoắn ốc thu nhỏ dần về vùng `(2.5, 2.3)` và biên độ hai đường thời gian giảm dần.
   - *Câu hỏi:* Vì sao `Mean Prey` và `Mean Predators` tiến gần `2.5` và `2.3` ở `damped` thay vì `2.5` và `2.5` như mô hình thuần?

2. **Bùng phát và khai thác (`outbreak` vs `harvest`):**
   - Chọn `outbreak` (`prey0=24, pred0=1, α=1.2`), quan sát pha bùng phát con mồi ban đầu rồi thú săn mồi tăng vọt và kéo con mồi tụt mạnh.
   - Chuyển sang `harvest` (`prey0=14, pred0=4`), ghi lại `Mean Prey (window)` và `Mean Predators (window)`, sau đó thử tăng `beta` lên khoảng `1.0–1.5` hoặc giảm `alpha` về `0.2–0.3` để xem hệ có bị đẩy về sát biên dưới `0.01` hay không.
   - *Câu hỏi:* Số hạng khai thác cố định `−0.55` làm thay đổi mức nền quần thể và nguy cơ sụp đổ như thế nào khi áp lực săn mồi `β` tăng?

3. **Chọn quỹ đạo bằng chuột và điểm bất động (`stable`):**
   - Chọn `stable`, quan sát vòng pha rất nhỏ quanh `(2.505, 2.495)` do độ lệch nhỏ khi reset.
   - Nhấp chuột vào các vị trí khác nhau trên mặt phẳng pha (ví dụ gần góc trên-trái `(2, 15)` rồi gần giữa `(12, 12)`) rồi thử đổi `delta` từ `0.2` lên `0.5` và `prey0` lên `20`.
   - *Câu hỏi:* Thay đổi `δ` làm điểm cân bằng `(γ/δ, α/β)` và hình dạng vòng pha biến đổi ra sao? Điều gì xảy ra khi nhấp quá sát trục hoặc vùng có giá trị lớn hơn `30`?

## 6. Hạn chế mô hình

- Mô hình hoàn toàn xác định, đồng nhất về không gian, không có nhiễu môi trường, cấu trúc tuổi hay giới hạn sức chứa tự nhiên trong dạng gốc (`seed` không được dùng trong tính toán).
- Tích phân dùng RK4 8 bước con/khung với bước nhỏ cố định `h ≤ 0.02` (không thích nghi sai số) và kẹp trạng thái trong `[0.01, 200.0]`; ở biên độ lớn có thể tích lũy sai số số học hoặc chạm biên kẹp.
- Khung mặt phẳng pha cố định `[0, 30] × [0, 30]`, nên các giá trị vượt `30` bị nén lên mép khung; đồ thị thời gian chỉ lưu tối đa 240 mẫu và tự co giãn theo giá trị lớn nhất hiện có nên khó so sánh trực tiếp biên độ tuyệt đối giữa các thời điểm khác nhau.
- Các số hạng bổ sung (`damped`, `outbreak`, `harvest`) gắn với tên preset hiện tại; đổi thủ công `α, β, γ, δ` sau khi chọn preset vẫn giữ số hạng phụ đó cho đến khi chuyển về preset thuần.
