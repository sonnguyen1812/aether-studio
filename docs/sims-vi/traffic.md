# Giao thông ô tô — Tự động thể Nagel–Schreckenberg (`traffic`)

- **Nhóm**: Hệ phức hợp (`Complex Systems`) | **Bảng màu mặc định**: `copper`
- **Mô tả (META)**: `Nagel-Schreckenberg multi-lane ring-road traffic cellular automaton with autonomous vehicles, lane changing, and phantom jams.`
- **Phương trình (META)**: `v ← min(v + 1, v_max, gap); p_brake ⇒ v − 1; x ← x + v (mod L)`

## 1. Hiện tượng quan sát được trên màn hình

Màn hình mô phỏng một đường vành đai khép kín gồm các làn xe song song (mặc định 4 làn, mỗi làn dài `L = 160` ô) ngăn cách bằng vạch kẻ nét đứt trên nền tối. Xe chạy từ trái sang phải và vòng lại từ đầu trái khi ra khỏi mép phải.

- **Màu sắc xe**:
  - **Xe thường**: chuyển từ đỏ cam sẫm (chậm) sang vàng đồng rực (nhanh, gần `v_max`).
  - **Xe tự lái**: chuyển từ xanh lam đậm (chậm) sang xanh lam nhạt/cyan (nhanh).
  - **Xe tai nạn** (ở kịch bản tắc nghẽn ma): đỏ tươi, đứng yên cố định tại giữa làn và ô 80.
- Ở mật độ thấp, xe tản đều và chạy gần tốc độ tối đa. Khi mật độ hoặc xác suất phanh đủ lớn, các cụm xe dồn lại (tắc nghẽn) xuất hiện và **lan truyền ngược chiều chuyển động** vòng quanh vành đai dù không có vật cản nào.
- **Tương tác chuột**: nhấp hoặc kéo chuột trái lên ô trống để thêm xe (tốc độ ban đầu `0`, có xác suất là xe tự lái bằng `autonomous_fraction`); nhấp vào xe đang có để xóa nó.

## 2. Cơ chế vật lý / toán học (theo code)

Mô hình là tự động thể ô (CA) Nagel–Schreckenberg đa làn trên đường vành đai tuần hoàn (`mod 160`). Mỗi bước CA (`tick`) thực hiện hai pha:

**Pha 1 — Chuyển làn (khi `lane_change = true`)**:
- Quét các xe theo thứ tự làn và ô; bỏ qua xe tai nạn (`flags & 2`) và xe đã di chuyển trong cùng pha.
- Xét hai làn kề (`±1`): nếu ô cùng vị trí `(làn_đích, ô)` đang trống và khoảng trống phía trước `g_new > g_cur + 1` (hơn khoảng hiện tại ít nhất 2 ô), xe chuyển sang làn có khoảng trống lớn hơn (bảo toàn tốc độ và cờ).

**Pha 2 — Cập nhật tốc độ và dịch chuyển đồng bộ**:
Với mỗi xe (xe tai nạn giữ `v = 0` cố định):
1. **Tăng tốc**: `v ← min(v + 1, v_max)`.
2. **Giới hạn khoảng trống**: gọi `gap ∈ [1, 160]` là khoảng cách tới xe kế tiếp cùng làn; đặt `g = gap − 1` và `v ← min(v, g)`.
3. **Phanh ngẫu nhiên**: nếu `v > 0`, với xác suất `p` thì `v ← v − 1`, trong đó `p = brake_prob` cho xe thường và `p = 0.3 × brake_prob` cho xe tự lái.
4. **Dịch chuyển**: `x ← (x + v) mod 160`. Nếu ô đích đã bị chiếm trong bộ đệm mới, xe lùi dần từng ô (`x − 1 mod 160`, tối đa 160 lần) để tránh chồng lấn.

**Khởi tạo (`reset`)**: đặt `target = round(density × lanes × 160)` xe vào vị trí ngẫu nhiên (hoán vị Fisher–Yates), gán tốc độ ban đầu ngẫu nhiên đều trong `0..=v_max`, gán cờ tự lái với xác suất `autonomous_fraction`.

**Tốc độ thời gian**: mỗi lần gọi `step(dt)`, bộ tích lũy cộng `dt × time_scale × 20.0`; chạy `tick` tối đa 16 lần mỗi khung hình (nếu chạm 16, bộ tích lũy bị chặn ở `1.0` để tránh dồn bước).

## 3. Bảng điều khiển và cấu hình mẫu

### Khóa điều khiển (`CONTROLS`)

| Khóa | Nhãn (VI) | Miền giá trị (bước) | Mặc định | Ghi chú |
|---|---|---|---|---|
| `density` | Mật độ xe | `0.02 – 0.85` (`0.01`) | `0.20` | Đổi giá trị sẽ `reset` |
| `v_max` | Tốc độ tối đa | `1 – 10` (`1`) | `5` | Số nguyên; kẹp tốc độ xe hiện có, không reset |
| `brake_prob` | Xác suất phanh ngẫu nhiên | `0.0 – 0.8` (`0.01`) | `0.20` | Áp dụng trực tiếp |
| `lanes` | Số làn đường | `2 – 6` (`1`) | `4` | Số nguyên; đổi giá trị sẽ `reset` |
| `autonomous_fraction` | Tỉ lệ xe tự lái | `0.0 – 1.0` (`0.01`) | `0.0` | Dùng khi `reset` và khi thêm xe bằng chuột; không đổi cờ xe hiện có |
| `lane_change` | Cho phép chuyển làn | Bật / Tắt | `true` | Áp dụng trực tiếp |
| `time_scale` | Tốc độ thời gian | `0.1 – 8.0` (`0.1`) | `1.0` | `20 × time_scale` bước CA/giây mô phỏng |
| `seed` | Hạt giống ngẫu nhiên | `1 – 9999` (`1`) | `1337` | Đổi giá trị sẽ `reset` |

### Cấu hình mẫu (`PRESETS`)

| ID | Tên (VI) | Tham số chính | Mô tả |
|---|---|---|---|
| `free_flow` | Dòng thông thoáng | `density=0.06, v_max=5, brake_prob=0.05, lanes=4, auto=0.0` | Mật độ rất thấp, ít phanh — xe chạy gần tốc độ tối đa, hầu như không kẹt. |
| `critical_density` | Mật độ tới hạn | `density=0.32, v_max=5, brake_prob=0.25, lanes=4, auto=0.0` | Vùng chuyển pha: mật độ gần ngưỡng tới hạn, xuất hiện các đợt sóng chậm. |
| `traffic_jam` | Ùn tắc giao thông | `density=0.68, v_max=5, brake_prob=0.30, lanes=4, auto=0.0` | Mật độ cao, dòng xe sụp thành các cụm tắc nghẽn kéo dài. |
| `autonomous_mix` | Hỗn hợp xe tự lái | `density=0.35, v_max=6, brake_prob=0.30, lanes=4, auto=0.65` | 65% xe tự lái (giảm 70% xác suất phanh) ở mật độ trung bình–cao. |
| `phantom_jam` | Tắc nghẽn ma | `density=0.25, v_max=5, brake_prob=0.30, lanes=4, auto=0.0` + xe tai nạn | Đặt xe tai nạn đỏ đứng yên tại làn 2 (trên 4 làn), ô 80, minh họa sóng kẹt phía sau. |

Mọi preset đặt `lane_change = true` và `time_scale = 1.0`, đồng thời giữ nguyên `seed`.

## 4. Chỉ số đo lường (metrics)

- **Average Speed** (`cells/step`): tốc độ trung bình các xe hiện có (`sum_speed / cars`; bằng `0` nếu không có xe).
- **Flow** (`cars/cell*step`, chỉ số chính): tổng tốc độ chia cho tổng số ô (`sum_speed / (lanes × 160)`), tức thông lượng trung bình trên mỗi ô-làn.
- **Jam Fraction** (`%`): tỉ lệ xe có tốc độ `≤ 1` trên tổng số xe (`jammed / cars`).
- **Density**: mật độ thực tế hiện tại (`cars / tổng_số_ô`), có thể khác tham số `density` sau khi thêm/xóa xe thủ công.
- **Steps**: tổng số bước CA đã chạy kể từ lần `reset` gần nhất.

**Cách đọc**: Đường cong Flow theo Density có dạng vòm. Ở mật độ thấp, thêm xe làm Flow tăng gần tuyến tính; vượt ngưỡng tới hạn, Average Speed sụt nhanh hơn tốc độ tăng mật độ nên Flow giảm và Jam Fraction tăng mạnh.

## 5. Thí nghiệm gợi ý

### Thí nghiệm 1 — Đường cong cơ bản Flow–Density
- **Thiết lập**: Chọn `free_flow`, đặt `time_scale = 4.0`, chờ ổn định rồi lần lượt nâng `density` qua `0.10 → 0.20 → 0.32 → 0.50 → 0.68` (mỗi mốc chờ vài chục bước).
- **Quan sát**: Ghi lại `Flow`, `Average Speed`, `Jam Fraction` tại mỗi mốc. Mốc nào cho `Flow` cực đại?
- **Câu hỏi**: Vì sao sau mật độ tới hạn, thêm nhiều xe hơn lại làm tổng thông lượng giảm?

### Thí nghiệm 2 — Tắc nghẽn ma không có vật cản
- **Thiết lập**: Chọn `critical_density` hoặc `traffic_jam`, quan sát 40–100 bước; sau đó tắt `lane_change` và so sánh.
- **Quan sát**: Các cụm xe chậm tụ lại và di chuyển ngược chiều xe chạy quanh vành đai. Khi tắt chuyển làn, cụm kẹt kéo dài hơn hay ngắn hơn?
- **Câu hỏi**: Sóng kẹt có cần vật cản cố định hay chỉ hình thành từ các cú phanh ngẫu nhiên tích lũy?

### Thí nghiệm 3 — Xe tự lái và vật cản cố định
- **Thiết lập**: (a) Chọn `phantom_jam`, tăng `autonomous_fraction` lên `0.65` rồi bấm chạy lại (đổi `seed` hoặc chọn lại preset); (b) So sánh `phantom_jam` với `autonomous_mix` (`v_max=6, brake_prob=0.30, auto=0.65`).
- **Quan sát**: Xe tự lái (xanh lam/cyan) ít tạo sóng dừng đột ngột hơn. Ở `phantom_jam`, làn chứa xe tai nạn (đỏ) bị tắc kéo dài trong khi các làn khác vẫn chảy hoặc chịu ảnh hưởng khi chuyển làn.
- **Câu hỏi**: Vì sao giảm 70% xác suất phanh ở xe tự lái lại cải thiện dòng xe ngay cả khi mật độ không đổi?

## 6. Hạn chế mô hình

- Đường vành đai 1 chiều tuần hoàn, không có nút giao, đèn tín hiệu hay nhập/tách làn.
- Chuyển làn chỉ kiểm tra ô trống cùng vị trí và khoảng trống phía trước lớn hơn ít nhất 2 ô; không kiểm tra khoảng an toàn phía sau ở làn đích.
- Xung đột khi nhiều xe cùng nhắm một ô đích được xử lý tuần tự theo thứ tự quét (lùi dần về sau), không theo quy tắc nhường đường vật lý.
- Xe tự lái chỉ khác xe thường ở xác suất phanh `0.3 × brake_prob`; không có tầm nhìn xa hơn `v_max` và không phối hợp đội hình.
- Thay đổi `autonomous_fraction` không cập nhật cờ của các xe đã tồn tại cho tới lần `reset` kế tiếp.
