# Động Cơ Nhiệt (Heat Engine)

Mô phỏng chu trình khí lý tưởng hai nguyên tử (`γ = 1,4`) trong xi lanh piston với giản đồ P–V và hai nguồn nhiệt nóng/lạnh. Màn hình hiển thị trực quan piston, phân tử khí và giản đồ P–V theo thời gian thực, tính công `W = Q_in − Q_out` và hiệu suất `η = W / Q_in` cho 5 chu trình mẫu (Carnot, Stirling, Otto, Diesel, Rankine).

## 1. Hiện tượng quan sát được trên màn hình

- **Bên trái (khoảng 56% bề ngang):** xi lanh nằm ngang với piston dời sang phải/trái theo thể tích `V` chuẩn hóa; vùng khí bên trái piston chứa các chấm phân tử chuyển động, màu đỏ cam chuyển sang vàng nhạt theo nhiệt độ tức thời `T` (cao → ngả vàng).
- **Hai thanh nguồn nhiệt:** thanh đỏ (nguồn nóng) ở đáy, thanh xanh (nguồn lạnh) ở đỉnh. Một đường + chấm nối từ nguồn nóng xuống đáy xi lanh (đỏ) hoặc từ nguồn lạnh lên đỉnh xi lanh (xanh) tùy pha hiển thị: đỏ khi kỳ `0, 1` và kỳ `3` của Carnot; xanh cho các kỳ còn lại.
- **Bên phải (giản đồ P–V):** khung trục `V` ngang – `P` dọc (không có nhãn số), đường chu trình 4 đoạn khép kín: phần đã đi qua màu vàng, phần chưa tới màu xanh lam; chấm vàng lớn đánh dấu trạng thái hiện tại. Các đường nối mảnh màu xanh lục giữa hai nhánh chu trình gợi ý diện tích bao quanh (công).
- **Chuyển động:** pha chu trình tăng liên tục, piston và chấm trên giản đồ P–V chạy dọc chu trình; các phân tử khí va chạm biên và dịch chuyển với tốc độ tỷ lệ `T_hot`.
- **Kéo chuột ngang** trên vùng xi lanh/giản đồ sẽ tua thủ công pha chu trình theo thể tích chuẩn hóa.

## 2. Cơ chế vật lý và toán học

### Phương trình từ META

```
W = Q_in - Q_out,  eta = W / Q_in
```

Khí lý tưởng hai nguyên tử: `γ = 1,4`, nhiệt dung mol `c_v = 2,5`, `c_p = 3,5` (đơn vị `R = 1`). Trạng thái tại mỗi pha `ph ∈ [0, 1)` gồm 4 kỳ `st = 0..3` (mỗi kỳ `u ∈ [0, 1]`), trả về `(V, P = T/V, T, st)`.

### Các chu trình (`state_at` và `cycle_energy`)

- **Carnot (`mode = 0`):** đặt `v4 = (T_c/T_h)^(1/(γ−1)) = (T_c/T_h)^2,5`, `v1 = 1`, `v2 = r`, `v3 = r·v4`. Bốn kỳ: giãn đẳng nhiệt `T_h` (`V: 1 → r`), giãn đoạn nhiệt (`V: r → r·v4`, `T = T_h(r/V)^0,4`), nén đẳng nhiệt `T_c` (`V: r·v4 → v4`), nén đoạn nhiệt (`V: v4 → 1`, `T = T_c(v4/V)^0,4`). Năng lượng: `q = T_h·ln(r)`, `W = q(1 − T_c/T_h)` → `η = 1 − T_c/T_h` (giới hạn Carnot).
- **Stirling (`mode = 1`):** giãn đẳng nhiệt `T_h` (`1 → r`), đẳng tích làm lạnh tại `V = r` (`T_h → T_c`), nén đẳng nhiệt `T_c` (`r → 1`), đẳng tích gia nhiệt tại `V = 1` (`T_c → T_h`). Năng lượng dùng chung công thức với Carnot: `q = T_h·ln(r)`, `W = q(1 − T_c/T_h)` (bỏ qua trao đổi nhiệt đẳng tích, ngầm giả định hồi nhiệt hoàn hảo).
- **Otto (`mode = 2`):** `t2 = T_c·r^0,4`, `t3 = max(T_h, t2 + 5)`, `t4 = t3·r^−0,4`. Nén đoạn nhiệt (`V: r → 1`, `T_c → t2`), gia nhiệt đẳng tích tại `V = 1` (`t2 → t3`), giãn đoạn nhiệt (`1 → r`, `t3 → t4`), thải nhiệt đẳng tích tại `V = r` (`t4 → T_c`). `Q_in = c_v(t3 − t2)`, `Q_out = c_v(t4 − T_c)`, `W = Q_in − Q_out`.
- **Diesel (`mode = 3`):** như Otto nhưng kỳ cấp nhiệt đẳng áp: `v_c = min(t3/t2, r)`, `T = t2·V` (`V: 1 → v_c`), sau đó giãn đoạn nhiệt `v_c → r` với `t4 = t3(v_c/r)^0,4`. `Q_in = c_p(t3 − t2)`, `Q_out = c_v(t4 − T_c)`.
- **Rankine (`mode = 4`):** mô hình thay thế hiện tượng luận: đẳng tích tại `V = 1` (`T_c → T_h`), giãn theo `T = T_h·V^−0,25` (`1 → r`), nén đẳng nhiệt `T_c` (`r → 1`), giữ `T_c` tại `V = 1`. Năng lượng: `Q_in = T_h(1 + 0,5(r − 1))`, `W = 0,75·Q_in·(1 − T_c/T_h)`.

### Tích lũy thời gian và vẽ

- `temps()` kẹp `T_c ∈ [50, 1190]` và bảo đảm `T_h ≥ T_c + 20`.
- Mỗi bước `step(dt)`: `dt` kẹp `[0, 0,1]`; pha tăng `dph = dt·speed·time_scale·(0,25 + 0,5·load)` (mod 1); tích lũy `work += W·dph`, `heat_in += Q_in·dph`, `heat_out += Q_out·dph`; `steps += 1`.
- `efficiency() = clamp(work / heat_in, 0, 1)` khi `heat_in > 1e-9`, ngược lại `0`. Vì cùng nhân `dph`, tỷ số hội tụ về hiệu suất chu trình; nếu đổi tham số giữa chừng, chỉ số là trung bình tích lũy từ lần `reset()` gần nhất.
- Kéo chuột (`pointer`): `set_phase_from_x` quét 256 pha tìm pha có `V/r` gần `(x − 40)/(0,56w − 40)` nhất, kẹp `frac ∈ [0,05, 0,95]`.
- Phân tử khí: vị trí chuẩn hóa `[0, 1)²` cập nhật mỗi bước với `spd = (0,3 + 0,7·(T_h/600))·dt·2`; chỉ phục vụ minh họa.

## 3. Bảng điều khiển và cấu hình mẫu

### Tham số điều khiển

| Khóa | Nhãn tiếng Việt | Kiểu / Miền giá trị | Mặc định | Ý nghĩa |
|---|---|---|---|---|
| `t_hot` | Nhiệt độ nóng | `300 .. 1200` K (bước `10`) | `600` | Nhiệt độ nguồn nóng `T_h`; kẹp trong `set_param` |
| `t_cold` | Nhiệt độ lạnh | `100 .. 500` K (bước `10`) | `300` | Nhiệt độ nguồn lạnh `T_c`; `T_h` luôn được nâng tối thiểu `T_c + 20` |
| `compression_ratio` | Tỉ số nén | `2,0 .. 12,0` (bước `0,1`) | `6,0` | Tỉ số thể tích `r = V_max/V_min` (code lấy `max(r, 1,5)`) |
| `load` | Tải | `0,0 .. 1,0` (bước `0,05`) | `0,5` | Chỉ nhân tốc độ pha qua `(0,25 + 0,5·load)`; không đổi nhiệt động học |
| `speed` | Tốc độ | `0,1 .. 3,0` (bước `0,1`) | `1,0` | Hệ số tốc độ pha chu trình |
| `molecule_count` | Số phân tử | `10 .. 120` (bước `1`) | `48` | Số chấm khí minh họa; đổi giá trị sẽ tạo lại hạt |
| `time_scale` | Tốc độ thời gian | `0,1 .. 4,0` (bước `0,1`) | `1,0` | Hệ số nhân tốc độ pha và tích lũy |
| `seed` | Hạt giống | `1 .. 9999` (bước `1`) | `42` | Hạt giống tạo vị trí/vận tốc phân tử; đổi sẽ tạo lại hạt |

### Cấu hình mẫu (preset)

Mỗi preset đặt `mode`, `t_hot`, `t_cold`, `compression_ratio` rồi gọi `reset()` (đặt lại `phase = 0`, `steps`, `work`, `heat_in`, `heat_out` và tạo lại phân tử); không đổi `load`, `speed`, `time_scale`, `molecule_count`, `seed`.

| ID | Tên | Mode | `t_hot` (K) | `t_cold` (K) | `r` | Đặc điểm |
|---|---|---|---|---|---|---|
| `carnot` | Carnot | `0` | `600` | `300` | `6,0` | Chu trình Carnot; `η = 1 − 300/600 = 50%` |
| `stirling` | Stirling | `1` | `700` | `300` | `4,0` | Hai đường đẳng nhiệt + hai đường đẳng tích; `η ≈ 57,1%` theo công thức |
| `otto` | Otto | `2` | `900` | `300` | `8,0` | Nén/giãn đoạn nhiệt + cháy đẳng tích; `η ≈ 56,5%` (thấp hơn Carnot `66,7%`) |
| `diesel` | Diesel | `3` | `1000` | `300` | `10,0` | Cấp nhiệt đẳng áp một phần; hiệu suất phụ thuộc `v_c = min(t3/t2, r)` |
| `rankine` | Rankine | `4` | `800` | `300` | `5,0` | Mô hình khí thay thế hiện tượng luận; `η ≈ 0,75·(1 − 300/800) ≈ 46,9%` |

## 4. Chỉ số đo lường và cách đọc

| Chỉ số | Nguồn / Công thức | Ý nghĩa |
|---|---|---|
| **Efficiency** (chỉ số chính) | `100·clamp(work/heat_in, 0, 1)` | Hiệu suất tích lũy từ lần reset gần nhất; hội tụ về `η` chu trình sau vài vòng |
| **Work Output** | `work` (đơn vị `J`) | Công ròng tích lũy `∫ W dph`; tăng theo thời gian chạy |
| **Heat In** | `heat_in` (`J`) | Nhiệt nhận tích lũy `∫ Q_in dph` |
| **Heat Out** | `heat_out` (`J`) | Nhiệt thải tích lũy `∫ Q_out dph`; luôn có `Work = Heat In − Heat Out` |
| **Temperature** | `state_at(phase).2` (làm tròn, `K`) | Nhiệt độ tức thời của khí tại pha hiện tại (dao động giữa `T_c` và `T_h` tùy chu trình) |
| **Steps** | bộ đếm bước | Số bước `step()` kể từ lần `reset()`/preset gần nhất |

## 5. Thí nghiệm gợi ý

1. **Giới hạn Carnot:** chọn `carnot` (`T_h = 600 K`, `T_c = 300 K`), chạy tới khi `Efficiency` ổn định `≈ 50%`. Đổi `t_hot = 1200 K` (nhấn reset) → `η → 1 − 300/1200 = 75%`; đổi `t_cold = 150 K` → `η → 87,5%`. Quan sát giản đồ P–V giãn rộng khi `r` tăng và chấm trạng thái chạy qua 4 kỳ. Câu hỏi: vì sao hiệu suất chỉ phụ thuộc tỷ số `T_c/T_h`, không phụ thuộc chất khí hay `r`?
2. **So sánh các chu trình cùng nhiệt độ:** đặt `t_hot = 900 K`, `t_cold = 300 K`, `r = 8` (sau đó thử từng preset `carnot`, `stirling`, `otto`, `diesel`, `rankine`, reset sau mỗi lần). Ghi `Efficiency` sau vài vòng và so với giới hạn `66,7%`. Quan sát hình dạng P–V: Otto có hai đoạn đứng (đẳng tích), Diesel có một đoạn ngang (đẳng áp), Carnot/Stirling có hai đường đẳng nhiệt. Câu hỏi: vì sao cùng nhiệt độ nguồn mà các chu trình thực tế luôn thấp hơn Carnot?
3. **Ảnh hưởng tỉ số nén:** chọn `otto`, giữ `t_hot = 900 K`, `t_cold = 300 K`; tăng dần `compression_ratio` `4 → 6 → 8 → 10 → 12` (reset mỗi lần). Quan sát `Efficiency` tăng dần về gần giới hạn Carnot, `Temperature` cực đại trong kỳ nén tăng mạnh. Thử giảm `t_hot` xuống `600 K` với `r = 12`: thấy `t2 = 300·12^0,4 ≈ 810,6 K > T_h`, nên `t3` bị đẩy lên `t2 + 5`. Câu hỏi: khi nào tỉ số nén quá cao khiến nhiệt độ nén vượt nhiệt độ nguồn nóng?

## 6. Hạn chế của mô hình

- **Khí lý tưởng, chu trình khép kín lý tưởng:** bỏ qua ma sát, truyền nhiệt hữu hạn, tổn thất, rò rỉ, quán tính piston và các quá trình phi cân bằng.
- **Stirling dùng chung công thức Carnot** (`q = T_h·ln r`, `W = q(1 − T_c/T_h)`): bỏ qua trao đổi nhiệt đẳng tích, tương đương giả định hồi nhiệt hoàn hảo 100%.
- **Rankine chỉ là công thức hiện tượng luận** (`Q_in = T_h(1 + 0,5(r−1))`, `W = 0,75·Q_in(1 − T_c/T_h)`, đường giãn `T ∝ V^−0,25`), không phải chu trình hơi nước thực (không có hai pha lỏng–hơi).
- **Otto/Diesel dùng `t3 = max(T_h, t2 + 5)`:** khi `t2 ≥ T_h` (nén quá mạnh so với `T_h`), kỳ cấp nhiệt vẫn chạy ở `t2 + 5 K`, lệch khỏi ý nghĩa "nguồn nóng ở `T_h`"; hiệu suất có thể thấp bất thường và bị kẹp trong `[0, 1]`.
- **Chỉ báo nguồn nhiệt không chính xác theo kỳ:** đường đỏ/xanh chỉ dựa trên kỳ `st` (`st = 0, 1` hoặc Carnot `st = 3` → đỏ; còn lại → xanh), nên các kỳ đoạn nhiệt (trao đổi nhiệt bằng 0) vẫn có thể hiện đường đỏ/xanh; kỳ đẳng tích gia nhiệt của Stirling (`st = 3`) lại hiện xanh.
- **Phân tử khí chỉ để minh họa:** chuyển động dựa trên `T_h` và `seed`, không tương tác, không ảnh hưởng nhiệt động học; `molecule_count` và `seed` không thay đổi chỉ số.
- **`load`, `speed`, `time_scale`** chỉ thay tốc độ pha/tích lũy, không phải tải cơ học thật; đổi tham số giữa chừng làm `Efficiency` thành trung bình lịch sử nên cần reset để đo chu trình mới. Giản đồ P–V không có nhãn giá trị số; năng lượng có đơn vị `J` quy ước với `R = 1`.
