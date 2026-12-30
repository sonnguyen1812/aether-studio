# Chuỗi Con Lắc Liên Kết (`coupled_pendulums`)

**Phân loại:** Cơ học (`Mechanics`) · **Mô tả:** Chuỗi 8–48 con lắc treo trên cùng thanh ngang, nối với nhau bằng các lò xo yếu: mode chuẩn, truyền năng lượng dạng phách và gói sóng tán sắc dọc theo mạng. **Bảng màu mặc định:** `copper`.

---

## 1. Hiện tượng quan sát được trên màn hình

- **Chuỗi con lắc:** 8–48 quả cầu màu đồng treo trên một thanh ngang ở gần mép trên (`y = 0.14h`), trải đều theo chiều ngang. Chiều dài dây cố định theo bề ngang chuỗi.
- **Lò xo liên kết:** Các đường mảnh màu xanh lam nhạt nối giữa các quả cầu kề nhau, biểu diễn lực ghép yếu giữa các con lắc.
- **Tốc độ góc trực quan:** Bán kính quả cầu phình to và màu chuyển sang sáng/nóng hơn tỉ lệ với tốc độ góc tức thời `|ω_i|` (bão hòa ở mức 1.5 rad/s), giúp nhận ra ngay vị trí đang dao động mạnh nhất.
- **Dải đồ thị đáy:** Hai đường cong ở gần đáy màn hình (`y = 0.87h`):
  - **Màu đồng cam:** đường bao góc lệch `θ_i` theo vị trí con lắc (chuẩn hóa theo góc cực đại).
  - **Màu xanh ngọc lam:** đường bao tốc độ góc `|ω_i|` (chuẩn hóa theo tốc độ cực đại).
- **Tương tác chuột:** Nhấp chuột vào bất kỳ vị trí nào trên chuỗi sẽ truyền một cú giật vận tốc `+2.0 rad/s` cho con lắc gần nhất theo tọa độ ngang.

---

## 2. Cơ chế vật lý và thuật toán

### Phương trình chuyển động

Mô tả chính thức từ `META`:

```
θ_i'' = −(g/L) sin θ_i + κ(θ_{i+1} − 2θ_i + θ_{i−1}) − γ θ_i'
```

Trong code (`accel_at`), chiều dài dây được ngầm định **`L = 1`**, nên gia tốc góc của con lắc thứ `i` là:

```
θ_i'' = −g sin θ_i + κ(θ_{i-1} − 2θ_i + θ_{i+1}) − γ ω_i
```

- **Phi tuyến trọng trường:** `−g sin θ_i` giữ nguyên hàm `sin` (không tuyến tính hóa `sin θ ≈ θ`), nên biên độ lớn (tới `60°`) làm chu kỳ giãn ra và tạo tán sắc phi tuyến.
- **Ghép lò xo kề nhau:** `κ(θ_{i-1} − 2θ_i + θ_{i+1})` là dạng sai phân bậc hai (toán tử Laplacian rời rạc). Đây là **chuỗi hở (open chain)** với biên tự do: con lắc đầu/cuối thiếu hàng xóm thì lấy chính nó thay thế (`θ_{-1} = θ_0`, `θ_N = θ_{N-1}`).
- **Tắt dần nhớt:** `−γ ω_i` tỉ lệ tuyến tính với vận tốc góc.
- **Mode chuẩn tuyến tính:** Với biên mở và biên độ nhỏ, các tần số riêng xấp xỉ `ω_m = √(g + 4κ sin²(mπ / 2N))` (`m = 0, 1, …, N−1`).

### Tích phân số (Velocity-Verlet)

- Mỗi bước khung hình (`step(dt)`): đặt `total = dt · time_scale`, chọn bước con `h = min(total / 4, 0.01)` giây và chạy **4 bước con** `substep(h)`.
- Mỗi `substep(h)` thực hiện một chu trình Velocity-Verlet:
  1. Tính gia tốc `acc[i] = accel_at(i)` cho mọi con lắc.
  2. Cập nhật nửa vận tốc `ω_i += ½ h · acc_i`, sau đó cập nhật góc `θ_i += h · ω_i`.
  3. Tính lại `acc[i]` tại vị trí mới.
  4. Cập nhật nửa vận tốc còn lại `ω_i += ½ h · acc_i`.
- Khi `time_scale` cao hoặc khung hình trễ khiến `dt · time_scale / 4 > 0.01`, giới hạn `h ≤ 0.01` làm tốc độ thời gian mô phỏng chậm hơn danh nghĩa để bảo đảm ổn định số học.

### Năng lượng và điều kiện ban đầu

- Năng lượng cơ học trên đơn vị khối lượng (với `L = 1`):
  `E = Σ [ ½ ω_i² + g(1 − cos θ_i) ] + Σ ½ κ (θ_{i+1} − θ_i)²`.
- Mỗi lần `reset()`, vận tốc ban đầu `ω_i = 0`; góc ban đầu `θ_i` (với `f = i / (N − 1)`) phụ thuộc `initial_mode`:
  - `fundamental`: `A sin(π f)` — gần dạng mode cơ bản đứng yên.
  - `second`: `A sin(2π f)` — hai bụng sóng ngược pha.
  - `beat`: nửa trái `A`, nửa phải `0` — năng lượng chuyển qua lại giữa hai nửa chuỗi.
  - `localized`: `A exp(−((i − 0.25N)/2)²)` — gói sóng Gauss khu trú ở 1/4 chuỗi.
  - `random`: `A (2·rnd − 1)` dùng bộ sinh LCG 64-bit khởi tạo từ `seed + 1`.

---

## 3. Bảng điều khiển và cấu hình mẫu

### Bảng điều khiển (`CONTROLS`)

| Khóa | Tên hiển thị | Kiểu | Miền / Bước | Mặc định | Ý nghĩa & hành vi |
|---|---|---|---|---|---|
| `count` | Số con lắc | range | `8`–`48`, bước `1` | `24` | Số con lắc `N` trong chuỗi; đổi giá trị sẽ gọi `reset()`. |
| `coupling` | Độ liên kết κ | range | `0.0`–`1.0`, bước `0.02` | `0.2` | Cường độ lò xo ghép giữa hai con lắc kề nhau. |
| `gravity` | Trọng lực g | range | `1.0`–`15.0`, bước `0.5` | `9.81` | Gia tốc trọng trường hiệu dụng `g/L` (với `L = 1`). |
| `damping` | Độ tắt dần γ | range | `0.0`–`0.3`, bước `0.005` | `0.01` | Hệ số cản nhớt tuyến tính (`0` = không tắt dần). |
| `amplitude` | Biên độ ban đầu | range | `1.0°`–`60.0°`, bước `1.0°` | `15.0°` | Biên độ góc đặt ban đầu `A`; đổi giá trị sẽ gọi `reset()`. |
| `initial_mode` | Mode ban đầu | select | 5 lựa chọn | `beat` | Kiểu phân bố góc ban đầu; đổi giá trị sẽ gọi `reset()`. |
| `time_scale` | Tốc độ thời gian | range | `0.1`–`3.0`, bước `0.1` | `1.0` | Hệ số nhân thời gian `dt` mỗi khung hình. |
| `seed` | Hạt giống | range | `1`–`9999`, bước `1` | `1337` | Hạt giống cho mode `random`; đổi giá trị sẽ gọi `reset()`. |

Các lựa chọn của `initial_mode`: `fundamental` (Mode cơ bản), `second` (Mode bậc hai), `beat` (Phách), `localized` (Gói sóng khu trú), `random` (Ngẫu nhiên).

### Cấu hình mẫu (`PRESETS`)

Cả 5 preset chỉ thay đổi `initial_mode` (và ghi nhớ `preset`) rồi gọi `reset()`, giữ nguyên các tham số số học hiện tại (`N=24`, `κ=0.2`, `g=9.81`, `γ=0.01`, `A=15°`, `time_scale=1.0` ở trạng thái khởi tạo):

| ID preset | Tên hiển thị | Mô tả trạng thái ban đầu |
|---|---|---|
| `fundamental` | Mode cơ bản | Cả chuỗi lệch theo hình sin `sin(π f)`, dao động gần như cùng pha như một mode chuẩn dừng. |
| `second` | Mode bậc hai | Phân bố `sin(2π f)` với hai bụng sóng dao động ngược pha nhau. |
| `beat` | Phách năng lượng | Nửa trái lệch góc `A`, nửa phải đứng yên; năng lượng chuyển qua lại tuần hoàn giữa hai nửa (mặc định khi khởi tạo). |
| `localized` | Gói sóng khu trú | Gói Gauss đặt tại 1/4 chuỗi, lan tản dần sang hai phía dưới dạng gói sóng tán sắc. |
| `random` | Pha ngẫu nhiên | Góc ban đầu ngẫu nhiên đều trong `[−A, +A]` theo `seed`. |

---

## 4. Chỉ số đo lường (Metrics)

| Chỉ số | Công thức / Ý nghĩa | Cách đọc |
|---|---|---|
| **Total Energy** *(chỉ số chính)* | `E = Σ [½ ω_i² + g(1 − cos θ_i)] + Σ ½ κ (θ_{i+1} − θ_i)²` | Tổng năng lượng chuẩn hóa trên khối lượng. Khi `damping = 0` phải gần như bất biến; khi `damping > 0` giảm dần về `0`. |
| **Max Angle** | `max_i |θ_i|` (rad) | Biên độ góc lớn nhất trong chuỗi; cho biết mức lệch cực đại và mức độ phi tuyến hiện tại. |
| **Mean Angle** | `(1/N) Σ θ_i` (rad, có dấu) | Trung bình góc lệch toàn chuỗi. Ở mode chẵn/đối xứng hoặc `beat` ban đầu có thể gần `0`; lệch khỏi `0` khi cả chuỗi nghiêng đồng pha. |
| **Steps** | Số bước `step(dt)` đã thực hiện | Đếm khung hình tích phân từ lần `reset()` gần nhất (mỗi bước gồm 4 bước con Velocity-Verlet). |

---

## 5. Thí nghiệm gợi ý

1. **Kiểm chứng bảo toàn năng lượng và vai trò của tắt dần**
   - *Thiết lập:* Chọn preset `random` (hoặc `localized`), đặt `damping = 0.0`, `amplitude = 15°`, `coupling = 0.2`, chạy vài giây rồi tăng `damping = 0.05`.
   - *Quan sát:* Theo dõi `Total Energy` trên HUD/bảng chỉ số khi `γ = 0` so với khi `γ = 0.05`, đồng thời xem dải đồ thị tốc độ màu xanh ngọc thu hẹp dần khi tăng cản.
   - *Câu hỏi:* Vì sao năng lượng gần như không đổi khi `γ = 0` ngay cả khi góc lệch tới vài chục độ, và năng lượng mất đi chủ yếu ở giai đoạn nào của chu kỳ dao động?

2. **Phách năng lượng (energy beat) và tán sắc theo độ liên kết `κ`**
   - *Thiết lập:* Chọn preset `beat` (mặc định), `damping = 0.0`, `count = 24`. Thử lần lượt `coupling = 0.05`, `0.2` và `0.8` (có thể tăng `time_scale = 2.0` để quan sát nhanh hơn).
   - *Quan sát:* Đường bao góc màu đồng cam và đường bao tốc độ màu xanh ngọc chuyển năng lượng từ nửa trái sang nửa phải rồi quay lại. Khi `κ` tăng, nhịp truyền nhanh hơn rõ rệt; khi `κ` rất lớn so với `g`, dao động đồng pha và lệch pha xen kẽ (optical-like) chiếm ưu thế.
   - *Câu hỏi:* Chu kỳ phách thay đổi thế nào theo `κ`, và ở `κ = 0` thì nửa trái và nửa phải còn trao đổi năng lượng được không?

3. **Gói sóng khu trú, biên mở và cú giật vận tốc bằng chuột**
   - *Thiết lập:* Chọn preset `localized`, đặt `amplitude = 30°`, `damping = 0.0`, `coupling = 0.3`, `count = 32`. Sau khi gói sóng lan ra, nhấp chuột vào con lắc đầu mút hoặc giữa chuỗi để thêm `+2.0 rad/s`, rồi thử lại với `amplitude = 5°`.
   - *Quan sát:* Gói sóng Gauss ban đầu tách thành các xung lan sang hai phía, phản xạ ở biên tự do rồi giao thoa; ở biên độ lớn (`30°`) hình dạng xung méo dần và để lại phần năng lượng dừng (mode thấp) so với biên độ nhỏ (`5°`).
   - *Câu hỏi:* Điều kiện biên tự do ảnh hưởng thế nào đến pha phản xạ của gói sóng, và vì sao biên độ `30°` gây tán sắc phi tuyến mạnh hơn `5°`?

---

## 6. Hạn chế mô hình

- **Chiều dài dây cố định `L = 1`:** Phương trình hiển thị `(g/L)` nhưng code không có tham số `L`; `gravity` thực chất điều khiển tỉ số `g/L`.
- **Ghép tuyến tính và chỉ hàng xóm gần nhất:** Lực lò xo dùng xấp xỉ góc nhỏ `θ_{i+1} − 2θ_i + θ_{i−1}` (không dùng `sin(θ_{i+1} − θ_i)`), nên ở biên độ lớn (`30°–60°`) phần ghép lò xo kém chính xác hơn phần trọng trường phi tuyến.
- **Biên mở cố định:** Hai đầu chuỗi luôn tự do (không hỗ trợ điều kiện biên tuần hoàn hay cố định).
- **Không có kích thích ngoài liên tục:** Nguồn năng lượng duy nhất ngoài điều kiện ban đầu là cú giật vận tốc `+2.0 rad/s` khi nhấp chuột; không có cơ cấu điều khiển biên dạng theo thời gian.
- **Giới hạn bước thời gian `h ≤ 0.01`:** Ở `time_scale = 3.0` với `count = 48` và `coupling` lớn, bước con bị kẹp khiến thời gian mô phỏng chậm hơn tỉ lệ `time_scale`; đồng thời dải đồ thị đáy tự chuẩn hóa theo giá trị cực đại hiện tại nên độ cao tuyệt đối giữa các thời điểm không thể so trực tiếp bằng mắt.
