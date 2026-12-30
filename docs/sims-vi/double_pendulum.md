# Con Lắc Kép Hỗn Loạn (Double Pendulum Chaos)

- **ID mô phỏng:** `double_pendulum` — **Nhóm:** Cơ học (`Mechanics`) — **Bảng màu mặc định:** `copper`
- **Mô tả trong code:** Hai thanh cứng nối tiếp với hai khối lượng `m1`, `m2`, tuân theo phương trình Lagrange chính xác; bộc lộ nhạy cảm điều kiện đầu, lật vòng và vệt quỹ đạo pha mờ dần.

## 1. Hiện tượng quan sát được trên màn hình

- Một con lắc kép gồm hai thanh màu đồng nối tại điểm treo cố định (lệch trái trên màn hình), đầu mỗi thanh có một khối cầu bán kính tăng theo khối lượng (`6 + m1`, `6.5 + m2` pixel).
- Đầu thanh thứ hai để lại một **vệt xanh nhạt** (`trail`) ghi lại đường đi của đầu con lắc trong `trail_length` khung hình gần nhất; vệt càng dài càng thấy rõ các vòng lật rối rắm.
- Ở góc phải màn hình có **hình chèn không gian pha** (θ1, ω1): trục ngang là θ1 mod 2π trong [−π, π], trục dọc là ω1/12 kẹp trong ±0,5 (tức |ω1| ≤ 6 rad/s), dấu thập vàng đánh dấu trạng thái hiện tại.
- Với preset hỗn loạn, con lắc lật vòng thất thường, không lặp lại; với preset dao động nhỏ, nó đung đưa gần điều hòa. Khi bật tắt dần, chuyển động thu nhỏ và dừng lại ở vị trí treo thẳng đứng. Nhấn chuột trái/phải vào màn hình truyền một cú đá vận tốc góc làm đổi quỹ đạo.

## 2. Cơ chế vật lý và toán học

Hệ gồm hai chất điểm khối lượng `m1`, `m2` gắn vào hai thanh cứng không khối lượng dài `l1`, `l2` trong mặt phẳng thẳng đứng; θ1, θ2 đo từ phương thẳng đứng xuống dưới, ω1 = θ1', ω2 = θ2'. Gia tốc góc theo phương trình Lagrange:

```
θ1'' = (−g(2m1+m2)sinθ1 − m2·g·sin(θ1−2θ2) − 2sin(θ1−θ2)·m2(θ2'^2·l2 + θ1'^2·l1·cos(θ1−θ2)))
       / (l1·(2m1+m2 − m2·cos²(θ1−θ2)))

θ2'' = 2sin(θ1−θ2)·(θ1'^2·l1(m1+m2) + g(m1+m2)cosθ1 + θ2'^2·l2·m2·cos(θ1−θ2))
       / (l2·(2m1+m2 − m2·cos²(θ1−θ2)))
```

- Mẫu số được chặn dưới `1e-6` để tránh chia cho 0; sau đó trừ thêm `damping·ω1` và `damping·ω2` (lực cản tuyến tính nhân tạo).
- **Tích phân:** mỗi khung hình lấy tổng thời gian `dt × time_scale`, chia thành các bước con sao cho `h ≤ 0,002 s` (tối đa 64 bước con/khung), rồi chạy **Runge–Kutta bậc 4 (RK4)** trên trạng thái `(θ1, θ2, ω1, ω2)`.
- **Năng lượng:** `KE = ½m1v1² + ½m2v2²` với `v1 = ω1²l1²`, `v2 = v1 + ω2²l2² + 2l1l2ω1ω2cos(θ1−θ2)`; `PE = −(m1+m2)g·l1·cosθ1 − m2·g·l2·cosθ2 + (m1+m2)g·l1 + m2·g·l2` (mốc 0 tại vị trí treo thẳng đứng).
- **Quỹ đạo bóng & Lyapunov:** một bản sao chỉ theo dõi `(s_θ1, s_ω1)` khởi đầu lệch `θ1 + 1e-6`, dùng chung `θ2, ω2` của quỹ đạo chính. Mỗi khung hình ước lượng độ tách `sep = max(|θ1 − s_θ1|, 1e-12)` và làm trơn: `L ← 0,995·L + 0,005·ln(sep/1e-6)/max(total, 1e-3)`.
- **Tương tác chuột:** nhấn chuột trái cộng `+1,5 rad/s` vào ω1 và `−1,05 rad/s` vào ω2; nhấn chuột phải làm ngược lại (`−1,5` và `+1,05`). Tọa độ nhấn không ảnh hưởng, chỉ cần nhấn trong vùng vẽ.
- **Hiển thị:** điểm treo ở `(0,42W, 0,38H)`, tỉ lệ `0,19·min(W,H)/max(l1+l2, 0,5)`; thanh màu đồng, vệt màu xanh nhạt alpha 0,45.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Nhãn tiếng Việt | Ý nghĩa | Miền giá trị (bước) | Mặc định |
|---|---|---|---|---|
| `m1` | Khối lượng 1 | Khối lượng đầu thanh 1 | 0,2 – 5,0 (0,1) | 1,0 |
| `m2` | Khối lượng 2 | Khối lượng đầu thanh 2 | 0,2 – 5,0 (0,1) | 1,0 |
| `l1` | Chiều dài thanh 1 | Chiều dài thanh trên | 0,3 – 2,0 (0,05) | 1,0 |
| `l2` | Chiều dài thanh 2 | Chiều dài thanh dưới | 0,3 – 2,0 (0,05) | 1,0 |
| `gravity` | Trọng lực | Gia tốc trọng trường g | 0,0 – 20,0 (0,1) | 9,81 |
| `damping` | Độ tắt dần | Hệ số cản tuyến tính theo vận tốc góc | 0,0 – 1,0 (0,01) | 0,0 |
| `theta1` | Góc thanh 1 | Góc thả ban đầu θ1 (đổi giá trị sẽ reset) | −180° – 180° (1°) | 120° (2,094 rad) |
| `theta2` | Góc thanh 2 | Góc thả ban đầu θ2 (đổi giá trị sẽ reset) | −180° – 180° (1°) | 0° |
| `trail_length` | Độ dài vệt quỹ đạo | Số điểm tối đa của vệt đầu con lắc | 0 – 600 (10) | 240 |
| `time_scale` | Tốc độ thời gian | Hệ số nhân thời gian mô phỏng mỗi khung | 0,1 – 3,0 (0,1) | 1,0 |
| `seed` | Hạt giống | Lưu hạt giống, đổi giá trị kích hoạt reset | 1 – 9999 (1) | 1337 |

**Cấu hình mẫu** (`apply_preset` chỉ đặt lại `init_theta1`, `init_theta2` rồi gọi `reset()`: xóa vận tốc, vệt, bộ đếm và lấy lại mốc năng lượng):

| Preset ID | Tên hiển thị | θ1 ban đầu | θ2 ban đầu | Đặc trưng |
|---|---|---|---|---|
| `chaotic` | Hỗn loạn | 2,094 rad (120°) | 0 rad (0°) | Mặc định, chuyển động hỗn loạn điển hình |
| `periodic_small` | Dao động nhỏ | 0,25 rad (~14,3°) | −0,1 rad (~−5,7°) | Biên độ nhỏ, gần điều hòa, ít hỗn loạn |
| `flip` | Lật vòng | 2,8 rad (~160,4°) | 0,2 rad (~11,5°) | Đủ năng lượng để thanh trên lật vòng |
| `high_energy` | Năng lượng cao | 3,05 rad (~174,8°) | 0,05 rad (~2,9°) | Thả gần thẳng đứng ngược, quay mạnh |
| `near_separatrix` | Gần đường phân ly | 2,4 rad (~137,5°) | −0,2 rad (~−11,5°) | Gần ngưỡng chuyển giữa đung đưa và lật vòng |

## 4. Chỉ số đo lường (metrics) và cách đọc

| Chỉ số | Công thức trong code | Cách đọc |
|---|---|---|
| **Energy** *(chỉ số chính)* | `energy() / max(|energy0|, 1e-6)` | Năng lượng chuẩn hóa so với lúc reset. Không tắt dần phải gần **1,000** (test kiểm tra trôi < 1e-4 sau 100 bước); bật `damping` thì giảm dần về 0. |
| **Max Angle** | `max(|θ1|, |θ2|)` tích lũy từ lúc reset | Góc lớn nhất từng đạt, đơn vị **radian**, không cuộn theo 2π; vượt 2π nghĩa là đã lật vòng. |
| **Tip Speed** | `|ω1·l1| + |ω2·l2|` | Tổng độ lớn vận tốc tiếp tuyến của hai khối lượng (không phải vận tốc vector tổng của đầu con lắc). |
| **Lyapunov Estimate** | EMA 0,995/0,005 của `ln(sep/1e-6)/max(total, 1e-3)`, ln chặn dưới −5 | Đơn vị xấp xỉ 1/s; lớn và dao động mạnh khi hỗn loạn, nhỏ khi tuần hoàn. Chỉ mang tính định tính. |
| **Steps** | Số lần gọi `step()` kể từ reset | Số khung hình mô phỏng đã chạy (không phải số bước con RK4). |

## 5. Thí nghiệm gợi ý

1. **Tuần hoàn so với hỗn loạn.** Chạy preset `periodic_small` (~14,3°, −5,7°) với `damping = 0`, `time_scale = 1`, quan sát vệt đầu con lắc gọn trong một vùng hẹp và `Max Angle` ổn định; sau đó chuyển sang `chaotic` (120°, 0°). Câu hỏi: vì sao ở góc nhỏ hệ gần như con lắc điều hòa và vệt không loang rộng, trong khi ở 120° vệt phủ kín vùng và `Max Angle` vượt 2π?
2. **Nhạy cảm điều kiện đầu.** Chọn `chaotic`, `damping = 0`. Đặt `theta1 = 120°`, chạy khoảng 10 giây và ghi lại vệt + `Steps`; reset rồi đặt `theta1 = 121°` (lệch 1°) và chạy cùng số bước. Câu hỏi: sau bao lâu hai vệt đầu con lắc tách hẳn nhau, và `Lyapunov Estimate` thay đổi thế nào so với khi lệch 1e-6 rad (quỹ đạo bóng nội bộ)?
3. **Tắt dần, trọng lực và cú đá chuột.** Chạy `flip` (160,4°, 11,5°): lần lượt tăng `damping` lên 0,2 rồi 1,0 để thấy `Energy` giảm dần và con lắc dừng ở vị trí thẳng đứng. Sau đó đặt `damping = 0`, `gravity = 0`, reset preset và nhấn chuột trái vài lần. Câu hỏi: khi g = 0 và không có cản, vì sao `Energy` vẫn giữ ~1,000 dù con lắc quay đều? Cú đá chuột đã thay đổi năng lượng như thế nào?

## 6. Hạn chế của mô hình

- Mô hình lý tưởng hóa: chất điểm trên thanh không khối lượng, chuyển động phẳng, không ma sát trục và không lực cản không khí; `damping` là lực cản tuyến tính cộng thẳng vào gia tốc góc, không mô tả tổn hao vật lý cụ thể.
- `Lyapunov Estimate` chỉ là ước lượng thô từ một quỹ đạo bóng **không được chuẩn hóa lại**, nên khi độ tách bão hòa chỉ số có thể trôi/dao động mạnh và không phải số mũ Lyapunov chính xác.
- `seed` hiện không tác động đến động lực học (hệ tất định, không có nhiễu); đổi `seed` chỉ kích hoạt `reset()`.
- `Max Angle` cộng dồn không cuộn modulo 2π nên sau nhiều vòng lật phản ánh tổng góc quay chứ không phải hướng hiện tại; `Tip Speed` là tổng độ lớn thành phần chứ không phải tốc độ vector đúng của đầu con lắc.
- Hình chèn pha chỉ hiển thị `(θ1, ω1)` và cắt ở `|ω1| ≤ 6 rad/s`, không có không gian pha của `(θ2, ω2)`.
- RK4 bước cố định `h ≤ 0,002 s` không phải bộ tích phân symplectic; năng lượng bảo toàn tốt trong thời gian ngắn nhưng có thể trôi tích lũy ở thời gian chạy rất dài hoặc khi `time_scale` lớn.
