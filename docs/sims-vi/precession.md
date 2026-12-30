# Tiến Động Quỹ Đạo (Orbital Precession)

- **ID mô phỏng:** `precession` — **Nhóm:** Hấp dẫn (`Gravity`) — **Bảng màu mặc định:** `inferno`
- **Mô tả trong code:** Tiến động điểm cận nhật tương đối tính: quỹ đạo hình hoa thị dưới hiệu chỉnh hấp dẫn `1/r⁴` (Sao Thủy / sao S2).
- **Phương trình trong META:** `a = -GM·r/r³ - g·GM·h²·r/r⁵`

## 1. Hiện tượng quan sát được trên màn hình

- Ngôi sao trung tâm nằm cố định ở giữa màn hình: quầng cam bán kính 15 px (alpha 0,18) và lõi vàng bán kính 7 px.
- Hành tinh/sao là một chấm xanh lam nhạt (quầng 8 px, lõi 4 px) chuyển động quanh sao, để lại **vệt quỹ đạo** chuyển màu từ xanh lam (cũ) sang xanh lục nhạt (mới), độ đậm tăng dần về cuối vệt.
- Khi `gr_strength > 0`, quỹ đạo elip **không khép kín** mà quay dần tạo thành hình hoa thị; mỗi lần đi qua điểm cận nhật, chương trình vẽ một **tia và vòng tròn màu cam** từ tâm tới điểm đó (lưu tối đa 24 điểm gần nhất).
- Khi `gr_strength = 0`, quỹ đạo elip khép kín lặp lại đúng chỗ cũ và góc tiến động đứng yên.
- Nhấn chuột trên màn hình truyền một xung vận tốc hướng về phía con trỏ (độ lớn tối đa 0,4 đơn vị vận tốc), làm thay đổi quỹ đạo ngay lập tức.

## 2. Cơ chế vật lý và toán học

- **Trạng thái:** `st = [x, y, vx, vy]` của một chất điểm thử trong mặt phẳng 2D quanh khối lượng trung tâm cố định `M = mass` (hằng số hấp dẫn `G = 1`).
- **Gia tốc trong `deriv`:** với `r² = x² + y²`, `r = max(√r², 1e-6)` và mô men động lượng riêng `h = x·vy − y·vx`:
  ```
  k = -M / r³ - g·M·h² / r⁵
  ax = k·x,  ay = k·y
  ```
  tức gia tốc Newton `−GM·r/r³` cộng số hạng hiệu chỉnh tương đối tính `−g·GM·h²·r/r⁵`. Vì `h` được tính lại từ trạng thái hiện tại, mô hình là xấp xỉ hiệu chỉnh bậc hậu Newton, không phải nghiệm hình học Schwarzschild đầy đủ.
- **Điều kiện đầu (`reset_orbit`):** xuất phát tại điểm cận nhật trên trục `+x`: `r_p = max(a(1−e), 0,05)`, `v_p = √(M(1+e)/r_p)`, trạng thái `[r_p, 0, 0, v_p]`. Chu kỳ lý thuyết Newton ban đầu `T = 2π·√(a³/M)`.
- **Tích phân:** mỗi khung hình với `dt` (giây) lấy bước `h = dt·3,0·time_scale/8,0` và chạy **8 bước con Runge–Kutta bậc 4 (RK4)** cố định.
- **Phát hiện điểm cận nhật:** mỗi bước con tính góc `ang = atan2(y, x)`, độ biến thiên cuộn `dth` trong `[−π, π]` và vận tốc hướng tâm `rv = x·vx + y·vy`. Khi `rv` đổi từ âm sang không âm (`prev_rv < 0` và `rv ≥ 0`), nội suy tuyến tính `frac = clamp(−prev_rv/(rv−prev_rv), 0, 1)` để ước lượng góc và thời điểm qua cận nhật. Nếu đã có lần trước, cộng dồn `advance += wrap(th − prev)` và cập nhật `period = max(t_cross − last_peri_time, 1e-6)`.
- **Vệt quỹ đạo:** chỉ thêm 1 điểm mỗi khung hình (không phải mỗi bước con), cắt bớt khi vượt `trail_length`.
- **Tỉ lệ hiển thị:** `scale = 0,42·min(W,H) / max(a(1+e), 0,6)`; gốc tọa độ ở giữa khung, trục `y` hướng lên.
- **Tương tác chuột:** tại điểm nhấn (quy đổi về tọa độ thế giới), cộng vào `(vx, vy)` một vector hướng về con trỏ có độ lớn `min(0,35·d, 0,4)` với `d` là khoảng cách từ vật tới con trỏ.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Nhãn tiếng Việt | Ý nghĩa | Miền giá trị (bước) | Mặc định |
|---|---|---|---|---|
| `gr_strength` | Độ mạnh hiệu chỉnh tương đối | Hệ số `g` của số hạng `1/r⁴`; `0` = cơ học Newton | 0,0 – 0,2 (0,001) | 0,02 |
| `eccentricity` | Độ lệch tâm | Độ lệch tâm ban đầu `e` (đổi giá trị sẽ reset quỹ đạo) | 0,0 – 0,9 (0,01) | 0,2056 |
| `semi_major` | Bán trục lớn | Bán trục lớn `a` (đổi giá trị sẽ reset quỹ đạo) | 0,5 – 2,5 (0,05) | 1,0 |
| `mass` | Khối lượng trung tâm | Khối lượng `M` của sao trung tâm (đổi giá trị sẽ reset quỹ đạo) | 0,5 – 3,0 (0,05) | 1,0 |
| `time_scale` | Tốc độ thời gian | Hệ số nhân thời gian mô phỏng mỗi khung hình | 0,1 – 5,0 (0,05) | 1,0 |
| `trail_length` | Độ dài vệt quỹ đạo | Số điểm tối đa của vệt | 100 – 4000 (50) | 1500 |
| `seed` | Hạt giống | Lưu giá trị; hiện không ảnh hưởng động lực học | 1 – 999 (1) | 1,0 |

**Cấu hình mẫu** (`apply_preset` đặt `gr_strength`, `eccentricity`, `semi_major`, `mass`, `time_scale` rồi gọi `reset_orbit()`; giữ nguyên `trail_length` và `seed`):

| Preset ID | Tên hiển thị | g | e | a | M | time_scale | Đặc trưng |
|---|---|---|---|---|---|---|---|
| `mercury` | Sao Thủy | 0,015 | 0,2056 | 1,0 | 1,0 | 1,0 | Độ lệch tâm Sao Thủy thực, hoa thị rõ sau vài vòng |
| `s2_star` | Sao S2 | 0,008 | 0,884 | 1,0 | 1,0 | 1,4 | Elip rất dẹt quanh lỗ đen, cận nhật sát tâm |
| `binary_pulsar` | Pulsar đôi | 0,012 | 0,617 | 0,9 | 1,3 | 1,1 | Khối lượng trung tâm lớn, bán trục nhỏ hơn |
| `eccentric_comet` | Sao chổi lệch tâm | 0,01 | 0,8 | 1,3 | 1,0 | 0,8 | Quỹ đạo lớn, lệch tâm cao, chạy chậm |
| `newtonian_control` | Đối chứng Newton | 0,0 | 0,5 | 1,0 | 1,0 | 1,0 | Không hiệu chỉnh GR, elip khép kín, tiến động 0 |

## 4. Chỉ số đo lường (metrics) và cách đọc

| Chỉ số | Công thức trong code | Cách đọc |
|---|---|---|
| **Perihelion Advance** *(chỉ số chính)* | Tổng có dấu của `wrap(th − prev)` qua các lần qua cận nhật, đổi sang độ | Góc tiến động tích lũy kể từ reset, hiển thị `{:.3}°`. Tăng dần theo từng vòng khi `gr_strength > 0`; gần 0 (trôi nhỏ do tích phân) khi `gr_strength = 0`. |
| **Orbital Period** | Thời gian giữa hai lần qua cận nhật liên tiếp (nội suy), khởi tạo `2π√(a³/M)` | Chu kỳ quỹ đạo hiện tại theo thời gian mô phỏng; giảm khi tăng `mass`, tăng khi tăng `semi_major`. |
| **Eccentricity** | `|e|` với `e_x = v_y·h/M − x/r`, `e_y = −v_x·h/M − y/r` | Độ lệch tâm tức thời tính từ vector trạng thái; với `g = 0` gần như giữ nguyên giá trị ban đầu, với `g > 0` dao động nhẹ. |
| **Energy** | `½(vx² + vy²) − M/r` | Năng lượng riêng Newton (không gồm thế năng hiệu chỉnh GR); âm với quỹ đạo liên kết, càng gần 0 quỹ đạo càng dẹt/tiến tới parabol. |
| **Steps** | Số bước con RK4 đã chạy kể từ reset | Tăng 8 mỗi khung hình (không phải số khung hình). |

## 5. Thí nghiệm gợi ý

1. **Hoa thị tương đối tính so với đối chứng Newton.** Chạy preset `mercury` (g = 0,015; e = 0,2056) và để chạy khoảng 5–10 vòng: quan sát các tia cam tại điểm cận nhật xoay dần theo chiều ngược chiều kim đồng hồ và `Perihelion Advance` tăng đều mỗi vòng (xấp xỉ vài độ/vòng). Sau đó chuyển sang `newtonian_control` (g = 0; e = 0,5). Câu hỏi: vì sao khi `g = 0` các điểm cận nhật trùng lên nhau và `Perihelion Advance` dừng gần 0, còn khi `g > 0` quỹ đạo không còn khép kín?
2. **Ảnh hưởng của độ mạnh GR và độ lệch tâm.** Chọn `s2_star` (g = 0,008; e = 0,884), ghi lại `Perihelion Advance` sau vài vòng; rồi tăng `gr_strength` lên 0,03 và 0,08 (hoặc đổi sang `eccentric_comet` với e = 0,8 rồi giảm dần `eccentricity` về 0,2). Câu hỏi: tiến động mỗi vòng thay đổi thế nào theo `g` và theo `e`? Kết quả có phù hợp với xu hướng xấp xỉ yếu `Δϖ ≈ 2π·g·M / (a(1−e²))` (tỉ lệ thuận với `g` và tăng nhanh khi `e → 1`) không?
3. **Chu kỳ, tốc độ thời gian và cú đá vận tốc.** Chạy `binary_pulsar` (M = 1,3; a = 0,9; ts = 1,1) rồi tăng `mass` lên 2,5 hoặc `semi_major` lên 2,0 để so sánh `Orbital Period` với `2π√(a³/M)`. Sau đó dùng `eccentric_comet` (ts = 0,8), nhấn chuột lệch ra ngoài quỹ đạo vài lần và theo dõi `Eccentricity`, `Energy` và `Orbital Period`. Câu hỏi: vì sao tăng `mass` làm chu kỳ ngắn lại, và cú đá vận tốc làm thay đổi độ lệch tâm/năng lượng ra sao (khi nào quỹ đạo gần như mở/unbound)?

## 6. Hạn chế của mô hình

- Hiệu chỉnh `−g·GM·h²·r/r⁵` là xấp xỉ hậu Newton đơn giản trong mặt phẳng 2D, không phải trắc địa Schwarzschild đầy đủ; không có hiệu ứng tự quay (Lense–Thirring), bức xạ hấp dẫn hay chuyển động của khối lượng trung tâm (bài toán một vật thử, `M` cố định tại gốc).
- `Energy` chỉ tính `½v² − M/r` nên không bảo toàn chính xác khi `g > 0`; sự trôi năng lượng do số hạng GR và do tích phân bước cố định không được phản ánh trực tiếp trong chỉ số này.
- RK4 8 bước con cố định mỗi khung hình (`h = dt·3·ts/8`); với `time_scale` hoặc `gr_strength` lớn, điểm cận nhật rất sát tâm (`r` nhỏ) có thể gây sai số tích phân rõ rệt.
- Danh sách điểm cận nhật chỉ giữ 24 điểm gần nhất để vẽ; `Perihelion Advance` là tổng cộng dồn không có dấu hiệu reset ngoài nút reset/đổi tham số reset quỹ đạo.
- `seed` không tác động đến quỹ đạo (hệ tất định, không có nhiễu). Cú đá chuột có thể đẩy quỹ đạo thành không liên kết (năng lượng dương), khi đó không còn điểm cận nhật và tiến động ngừng cập nhật.
