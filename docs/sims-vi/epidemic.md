# Mô phỏng dịch bệnh SIR không gian (Spatial Epidemic SIR)

- **Mã mô phỏng:** `epidemic`
- **Danh mục:** Hệ phức hợp (Complex Systems)
- **Phương trình hiển thị trong META:** `dS/dt=-beta*S*I/N-v, dI/dt=beta*S*I/N-gamma*I, dR/dt=gamma*I, Reff=R0*S/N`
- **Bảng màu mặc định:** `copper`

## 1. Hiện tượng quan sát được trên màn hình

Trên lưới ô vuông 2D, mỗi ô mang một trong bốn trạng thái dịch tễ: **S** (nhạy cảm — xanh thép tối `(42, 58, 84)`), **I** (đang nhiễm — đỏ tươi `(238, 64, 56)`), **R** (đã hồi phục/miễn dịch — xanh lục ngọc `(54, 196, 138)`) và **V** (đã tiêm chủng — xanh dương `(68, 148, 238)`). Lưới có biên tuần hoàn (nối mép trên–dưới, trái–phải), kích thước xấp xỉ `120×90` ô khi khung hình ngang (tỉ lệ 4:3) và dao động trong `30–120` ô mỗi chiều tùy tỉ lệ khung.

Ban đầu chỉ có một cụm nhỏ ô **I** màu đỏ cùng một phần ô **V** rải ngẫu nhiên trên nền **S** xanh tối. Theo từng bước, các đốm đỏ lan thành vòng tròn, tạo thành mặt trận sóng lây rồi khuếch tán khắp lưới; phía sau mặt trận là các dải ô **R** màu xanh lục. Khi mức độ di chuyển cao hơn, sóng lây vỡ thành nhiều ổ lệch pha thay vì một vòng tròn đều. Nếu bật tái nhiễm, một vùng **R** sẽ dần chuyển về **S** rồi bùng lại thành đợt sóng thứ hai.

Tương tác chuột: **kéo chuột trái** phủ cọ tròn gieo nhiễm (chuyển **S** hoặc **V** thành **I**), **kéo chuột phải** cách ly (chuyển **I** hoặc **S** thành **R**), và **cuộn chuột** thay đổi bán kính cọ trong `1–16` ô (mặc định `5`).

## 2. Cơ chế vật lý / toán học theo code

Mô hình là tự động thể hữu hạn 4 trạng thái (`S, I, R, V`) cập nhật đồng bộ từng bước (`step_once`) trên lưới tuần hoàn. Trong mỗi lần gọi `step(dt)`, mô phỏng chạy `time_scale` bước rời rạc (bỏ qua giá trị `dt` riêng).

- **Trạng thái ban đầu (`reset`):** trộn ngẫu nhiên toàn bộ chỉ số ô theo `seed`; gán `round(N · vaccination)` ô đầu tiên làm **V**; trong số ô còn lại **S**, gán tối đa `initial_infected` ô làm **I** (nếu không còn ô nào thì ép `idxs[vac_n]` thành **I**).
- **Hồi phục:** mỗi ô **I** tăng bộ đếm `age` thêm 1; khi `age >= recovery_steps` thì sang **R** và đặt lại `age = 0`.
- **Lây nhiễm cục bộ (4 láng giềng):** với mỗi ô **S**, **R**, **V**, đếm số láng giềng 4 phía (trái, phải, trên, dưới) đang là **I** (`k ∈ {0..4}`). Nếu `k > 0`, xác suất lây tối đa là `p = 1 − (1 − β)^k`. Hệ số cảm nhiễm `susc` tùy trạng thái: **S** = `1,0`; **R** = `0,5` nếu bật `reinfection`; **V** = `0,25` nếu bật `reinfection`; còn lại `0,0`. Ô chuyển sang **I** nếu số ngẫu nhiên `< p · susc`.
- **Suy giảm miễn dịch:** khi bật `reinfection`, mọi ô **R** có xác suất `0,004` (0,4% mỗi bước) chuyển ngược về **S**.
- **Di chuyển (khuếch tán cục bộ):** sau khi đổi trạng thái, thực hiện `min(floor(mobility · N · 0,12), N)` lần hoán đổi ngẫu nhiên: chọn ngẫu nhiên một ô và một trong 4 láng giềng; nếu hai ô khác trạng thái thì đổi chỗ cả `state` và `age`.
- **Ước lượng `R0` trong code:** `R0 = 4 · transmission · (0,4 + 0,6 · mobility) · recovery_steps · 0,35` (kẹp `≥ 0`); bước hồi phục tương ứng `γ ≈ 1 / recovery_steps`.
- **Hệ số tái sinh hiệu dụng `Reff`:** sau mỗi bước, tính tỉ lệ ca mới trên số ca đang nhiễm `inst = new_inf · recovery_steps / active_before` (0 nếu chưa có ca nhiễm), rồi làm trơn theo trung bình hàm mũ `Reff ← 0,85 · Reff + 0,15 · inst`. Khi reset, `Reff` khởi tạo bằng `R0`.

## 3. Bảng điều khiển và cấu hình mẫu

### Bảng điều khiển

| Khóa | Nhãn (VI) | Ý nghĩa | Miền giá trị | Mặc định |
|---|---|---|---|---|
| `transmission` | Xác suất lây truyền | Xác suất lây `β` truyền từ mỗi láng giềng nhiễm trong một bước | `0,02–0,90` (bước `0,01`) | `0,22` |
| `recovery_steps` | Thời gian hồi phục | Số bước nhiễm bệnh trước khi tự chuyển sang **R** | `4–40` bước (bước `1`) | `18` |
| `mobility` | Mức độ di chuyển | Tỉ lệ số lần hoán đổi ô lân cận mỗi bước (tăng trộn dân số) | `0,0–1,0` (bước `0,01`) | `0,25` |
| `vaccination` | Tỉ lệ tiêm chủng | Phần trăm ô ban đầu được tiêm chủng **V** (thay đổi sẽ reset) | `0,0–0,95` (bước `0,01`) | `0,10` |
| `initial_infected` | Số ca nhiễm ban đầu | Số ô **I** gieo lúc khởi tạo (thay đổi sẽ reset) | `1–200` (bước `1`) | `15` |
| `reinfection` | Tái nhiễm | Cho **R**/**V** có thể tái nhiễm và **R** suy giảm về **S** | bật / tắt | tắt |
| `time_scale` | Tốc độ thời gian | Số bước mô phỏng chạy trong mỗi lần `step` | `1–8x` (bước `1`) | `2x` |
| `seed` | Hạt giống ngẫu nhiên | Khóa sinh số ngẫu nhiên (thay đổi sẽ reset) | `0–9999` (bước `1`) | `1337` |

### Cấu hình mẫu (presets)

Mọi preset điền 7 tham số `transmission, recovery_steps, mobility, vaccination, initial_infected, reinfection, time_scale` rồi gọi `reset()` (giữ nguyên `seed` hiện tại):

| ID | Tên (VI) | Tham số chính (`β`, `T_hp`, `mob`, `vac`, `I₀`, `reinf`, `ts`) | Hành vi điển hình |
|---|---|---|---|
| `covid_wave` | Đợt dịch kiểu COVID | `0,22`; `18`; `0,25`; `0,10`; `15`; tắt; `2x` | Một đợt sóng lan rộng vừa phải rồi suy giảm nhờ hồi phục |
| `fast_flu` | Cúm lây nhanh | `0,45`; `8`; `0,45`; `0,02`; `25`; tắt; `3x` | Bùng phát nhanh, đỉnh cao và ngắn, hồi phục mau |
| `high_vaccination` | Tiêm chủng cao | `0,25`; `18`; `0,25`; `0,70`; `12`; tắt; `2x` | 70% dân số miễn dịch từ đầu, ca nhiễm bị chặn sớm |
| `superspreader` | Tâm siêu lây nhiễm | `0,30`; `16`; `0,55`; `0,08`; `45`; tắt; `2x` | Nhiều ổ nhiễm ban đầu kèm di chuyển mạnh, lan tỏa đa tâm |
| `second_wave` | Đợt sóng thứ hai / Tái nhiễm | `0,28`; `14`; `0,30`; `0,12`; `15`; bật; `2x` | Miễn dịch suy giảm dần nên xuất hiện đợt dịch kế tiếp |

## 4. Chỉ số đo lường và cách đọc

- **S, I, R, V:** số ô và tỉ lệ % của từng trạng thái trên tổng `N` ô. Bốn tỉ lệ luôn cộng lại `100%`.
- **I (chỉ số chính):** số ca đang nhiễm hiện tại, phản ánh gánh nặng dịch tức thời.
- **R0:** hệ số lây ước lượng theo công thức `4β(0,4 + 0,6·mobility)·T_hp·0,35`. `R0 > 1` nghĩa là điều kiện tham số còn cho phép dịch lan (nếu còn đủ ô **S**); `R0 < 1` thì dịch tự tắt.
- **Reff:** hệ số tái sinh hiệu dụng làm trơn theo công thức `new_inf · T_hp / active_before`. Khi còn nhiều **S**, `Reff` gần `R0`; khi tỉ lệ **S** giảm hoặc có nhiều **V**/**R** chắn đường, `Reff` tụt xuống dưới `1` báo hiệu dịch đang thoái trào.
- **Peak:** số ô nhiễm **I** lớn nhất từng đạt kể từ lúc reset — dùng để so sánh mức đỉnh giữa các kịch bản/chiến lược can thiệp.
- **Herd immunity:** ngưỡng miễn dịch cộng đồng lý thuyết `(1 − 1/R0) · 100%` khi `R0 > 1` (và `0%` nếu `R0 ≤ 1`). Đây là mốc lý thuyết, không tính trực tiếp tỉ lệ **V** hay **R** hiện có.
- **Steps:** tổng số bước nội bộ đã thực thi (`step_once`); tăng thêm `time_scale` mỗi khung.

## 5. Thí nghiệm gợi ý

1. **Tác động của tiêm chủng lên đỉnh dịch:** chọn `covid_wave`, ghi lại `Peak` và `Reff` khi `vaccination = 0,00` (nhớ đổi `seed` cố định, ví dụ `42`). Khởi động lại với cùng `seed = 42` và lần lượt đặt `vaccination = 0,30`, `0,50`, `0,60`, `0,70`. *Câu hỏi:* Tại ngưỡng `vaccination` nào thì `Peak` sụp mạnh nhất, và vì sao mốc đó lệch nhẹ so với `Herd immunity` hiển thị?
2. **Hiệu ứng trộn dân số và siêu lan tỏa:** chạy `covid_wave` với `mobility = 0,00` rồi tăng dần lên `0,25`, `0,55`, `1,00`. Sau đó chọn preset `superspreader` và giảm `initial_infected` từ `45` về `15` ở hai mức `mobility` `0,10` và `0,80`. *Câu hỏi:* `mobility` thay đổi hình dạng mặt trận lây và tốc độ đạt `Peak` như thế nào, và mức nào làm nhiều ổ nhiễm nhập lại thành một đợt lớn?
3. **Can thiệp cách ly và xu hướng sóng thứ hai:** chọn `second_wave`, theo dõi khi `Reff` rơi xuống dưới `1,0` rồi bặt lên lại quanh mốc `1,0`. Thử kéo chuột phải quét một dải cách ly cắt ngang đợt sóng đầu tiên, hoặc kéo chuột trái gieo thêm ca nhiễm vào vùng **R**/**V**. *Câu hỏi:* Vì sao xác suất cảm nhiễm của **V** khi tái nhiễm (`0,25`) thấp hơn **R** (`0,50`), và suy giảm miễn dịch `0,004`/bước mất bao nhiêu bước để chuyển một vùng lớn từ **R** về **S**?

## 6. Hạn chế mô hình

- Mô tả META có nhắc "SIR/SEIR", nhưng code chỉ hiện thực 4 trạng thái `S/I/R/V`, không có trạng thái ủ bệnh **E**; ngoài ra quá trình lây tính theo láng giềng 4 phía do các ô **I** cũ quét một lượt đồng bộ, chưa có trễ pha lan truyền theo khoảng cách.
- `R0` là công thức ước lượng giải tích theo `β`, `mobility`, `recovery_steps` và hệ số `0,85` từ biên tối đa 4 láng giềng (`4 × 0,35`), không được hiệu chỉnh động theo lưới hay tỉ lệ **V** thực tế; do đó ngưỡng `Herd immunity` chỉ mang tính tham khảo.
- `Reff` là tỉ lệ ca mới/lượng bệnh đang có trong một bước nhân `recovery_steps`, làm trơn với trọng số `0,15`, nên sẽ dao động mạnh hoặc trễ ngay sau khi người dùng kéo cọ tạo đột biến cục bộ.
- Di chuyển chỉ là hoán đổi ngắn hạn giữa hàng xóm 4 phía (`mobility ≤ 1`), không mô hình hóa mạng tiếp xúc, di tản đường dài hay dân số không đồng nhất; thời gian nhiễm bệnh cũng cố định thay vì phân phối xác suất.
