# Mạng Nơ-ron Tăng Vọt Izhikevich (`izhikevich_network`)

- **Danh mục:** Thần kinh học (Neuroscience)
- **Mô tả ngắn:** Mạng 100 nơ-ron Izhikevich với synapse hưng phấn/ức chế, hiển thị điện thế màng, pháo hiệu tăng vọt và nhịp đồng bộ tập thể.
- **Phương trình META:** `v' = 0.04v² + 5v + 140 − u + I(t),  u' = a(bv − u);  if v ≥ 30 mV: v ← c, u ← u + d`

## 1. Hiện tượng quan sát được trên màn hình

Trên màn hình là lưới **10 × 10 gồm 100 ô tròn**, mỗi ô đại diện cho một nơ-ron:

- **Nơ-ron hưng phấn (excitatory)** có màu cam đồng ấm; độ sáng tăng theo mức khử cực `act = clamp((v + 70) / 100, 0, 1)`.
- **Nơ-ron ức chế (inhibitory)** có màu xanh lam lạnh; thành phần xanh lam cũng tăng theo `act`.
- **Khi nơ-ron phát xung** (`v ≥ 30 mV`), ô chuyển sang màu vàng nhạt `[1.0, 0.92, 0.7]` rồi mờ dần qua vài bước tiếp theo.
- **Nhấn chuột (Pointer Down)** vào vị trí ngang `x` sẽ ánh xạ tới nơ-ron `i = floor((x / width) × 100)` (bỏ qua tọa độ `y`) và đặt `v[i] = 30.0`; ở bước kế tiếp nơ-ron đó phát xung ngay và phát xung lan ra toàn mạng.
- Tùy tham số, mạng có thể phát xung rải rác (bất đồng bộ) hoặc dồn thành từng đợt lóe vàng đồng loạt (bùng nổ đồng bộ).

## 2. Cơ chế vật lý/toán học đúng với code

Mỗi nơ-ron tiến hóa theo mô hình Izhikevich hai biến: điện thế màng `v` (mV) và biến phục hồi `u`.

### Tích phân mỗi bước

Mỗi lần gọi `step(_dt)` (bỏ qua `_dt`), với từng nơ-ron `i`, sinh nhiễu đều:

- `noise_i = (rand01 − 0.5) × 2 × noise` (tức trong `[−noise, +noise]`)
- `I_i = input_current + noise_i`
- `dv = 0.5 × (0.04 v² + 5v + 140 − u + I_i)`
- `du = 0.5 × a (b v − u)`
- Cập nhật `v += dv`, `u += du`, đồng thời suy giảm `spikes[i] *= 0.9`.
- Nếu `v ≥ 30.0`: đặt lại `v = c`, tăng `u += d`, gán `spikes[i] = 1.0`, đếm nơ-ron phát xung.

### Tương tác synapse

Sau khi cập nhật toàn bộ nơ-ron, xét những nơ-ron vừa phát xung trong bước:

- Nơ-ron hưng phấn có `sign = +1.0`; nơ-ron ức chế có `sign = −1.0`.
- Mọi nơ-ron khác `j ≠ i` nhận cú nhảy điện thế:
  `v[j] ← clamp(v[j] + coupling × sign × 2.0, −90.0, 40.0)`
- Đây là liên kết **toàn cầu (all-to-all)**, không trọng số riêng, không độ trễ synapse; nếu nhiều nơ-ron cùng phát xung trong một bước, các cú nhảy được cộng dồn nối tiếp.

### Khởi tạo (`reset`)

RNG được tạo lại từ `seed.max(1)`; với mỗi nơ-ron trong 100 nơ-ron:

- Chọn loại: hưng phấn nếu `rand01 < excitatory_ratio`, còn lại là ức chế.
- **Hưng phấn:** `a = 0.02`, `b = 0.2`, `c = −65 + 15·rand01` (∈ `[−65, −50]` mV), `d = 8 − 6·rand01` (∈ `[2, 8]`).
- **Ức chế:** `a = 0.02 + 0.08·rand01` (∈ `[0.02, 0.10]`), `b = 0.25 − 0.05·rand01` (∈ `[0.20, 0.25]`), `c = −65.0`, `d = 2.0`.
- Ban đầu `v = −65 + 10·(rand01 − 0.5)` (∈ `[−70, −60]` mV), `u = b·v`, `spikes = 0.0`.

## 3. Bảng điều khiển và cấu hình mẫu

### Thanh điều khiển

| Khóa (`key`) | Tên hiển thị (VI) | Miền giá trị | Bước | Mặc định | Ý nghĩa |
|---|---|---:|---:|---:|---|
| `excitatory_ratio` | Tỉ lệ nơ-ron hưng phấn | 0.5 – 0.95 | 0.05 | 0.8 | Xác suất một nơ-ron là hưng phấn khi `reset()`; phần còn lại là ức chế. Chỉ có hiệu lực phân loại lại sau khi `reset()` (đổi seed/preset hoặc reset giao diện). |
| `input_current` | Dòng kích thích đầu vào | 0.0 – 15.0 | 0.5 | 5.0 | Dòng vào hằng số cộng mỗi bước cho mọi nơ-ron; tăng làm `v` nhanh chạm ngưỡng 30 mV và tăng tốc độ phát xung. |
| `noise` | Nhiễu | 0.0 – 5.0 | 0.1 | 1.0 | Biên độ nhiễu ngẫu nhiên đều trong `[−noise, +noise]` cộng vào dòng vào mỗi nơ-ron mỗi bước. |
| `coupling` | Độ liên kết synapse | 0.0 – 2.0 | 0.05 | 0.5 | Độ lớn cú nhảy điện thế mỗi xung lên mọi nơ-ron khác: `±2·coupling` mV (`+` hưng phấn, `−` ức chế). |
| `time_scale` | Tốc độ thời gian | 0.1 – 3.0 | 0.1 | 1.0 | Tham số nhịp thời gian được lưu lại; trong mã của sim hiện không đọc trực tiếp (`step(_dt)` bỏ qua `_dt`). |
| `seed` | Hạt giống | 1.0 – 9999.0 | 1.0 | 1337.0 | Hạt giống RNG (`seed.max(1)`); thay đổi sẽ gọi `reset()` ngay, tạo phân loại nơ-ron, tham số `a,b,c,d` và `v` ban đầu mới. |

### Cấu hình mẫu (presets)

| `id` | Tên trong META | Tên tiếng Việt | Diễn giải |
|---|---|---|---|
| `tonic_spiking` | Tonic Spiking | Phát xung đều | Chế độ phát xung đều đặn kinh điển. |
| `synchronized_burst` | Synchronized Burst | Bùng nổ đồng bộ | Các đợt phát xung đồng loạt toàn mạng. |
| `asynchronous` | Asynchronous | Bất đồng bộ | Hoạt động phát xung rải rác, ít đồng bộ. |
| `chattering` | Chattering | Ríu rít | Cụm phát xung nhanh lặp lại (chattering). |
| `fast_spiking` | Fast Spiking | Phát xung nhanh | Nơ-ron phát xung với tần suất cao. |

Lưu ý theo mã hiện tại: `apply_preset(id)` chỉ chấp nhận 5 `id` trên (id khác rơi về `tonic_spiking`), gán `self.preset` rồi gọi `reset()`. Hàm này **không** tự đổi giá trị thanh trượt hay phân phối `a, b, c, d`; các preset vì vậy dùng cùng công thức khởi tạo và chỉ khác nhau khi người dùng điều chỉnh thêm thanh trượt/seed.

## 4. Chỉ số đo lường (metrics) và cách đọc

| Chỉ số | Khóa nội bộ | Định dạng | Ý nghĩa và cách đọc |
|---|---|---:|---|
| **Firing Rate** (chỉ số chính) | `firing_rate` | 3 chữ số thập phân | `số nơ-ron phát xung trong bước hiện tại / 100`, thuộc `[0, 1]`. Đây là tỉ lệ tức thời mỗi bước, không phải tần số Hz trung bình theo thời gian. |
| **Sync Index** | `sync_index` | 3 chữ số thập phân | Gọi `sp_frac` là tỉ lệ nơ-ron có `spikes > 0.5`; khi phát xung `spikes = 1.0` rồi nhân `0.9` mỗi bước nên ngưỡng `> 0.5` kéo dài thêm 6 bước sau xung (cửa sổ 7 bước). `sync_index = min(1.0, 2 · sp_frac)`: gần 1 khi ≥ 50% mạng vừa phát xung gần đây, gần 0 khi rải rác. |
| **Mean Voltage** | `mean_v` | 2 chữ số thập phân | Trung bình điện thế màng `v` của 100 nơ-ron (mV); tăng khi khử cực mạnh/dòng vào cao, giảm khi ức chế chiếm ưu thế. |
| **Steps** | `steps` | số nguyên | Số bước tích phân đã chạy kể từ lần `reset()` gần nhất. |

## 5. Thí nghiệm gợi ý

### 1. Độ liên kết và nhiễu quyết định đồng bộ hóa thế nào?

- Chọn preset `tonic_spiking`, `seed = 1337`, `excitatory_ratio = 0.8`, `input_current = 5.0`.
- Đặt `noise = 0.0`, `coupling = 2.0`: quan sát các đợt lóe vàng lan nhanh ra toàn lưới, `Sync Index` tăng sát `1.000`, `Firing Rate` nhảy theo từng đợt.
- Giữ `coupling = 0.0`, nâng `noise = 5.0`: quan sát phát xung rải rác, `Sync Index` thấp và `Firing Rate` dao động không đều.
- **Câu hỏi:** Vì sao liên kết all-to-all mạnh ép mạng vào nhịp đồng bộ, còn nhiễu mạnh hoặc không liên kết lại phá vỡ trật tự đó?

### 2. Ngưỡng dòng vào và cân bằng hưng phấn–ức chế

- Giữ `seed = 1337`, `noise = 0.5`, `coupling = 0.5`, `excitatory_ratio = 0.8`. Hạ `input_current` lần lượt `5.0 → 2.0 → 0.0`: quan sát `Firing Rate` giảm về `0.000` và `Mean Voltage` lùi về vùng quanh `−65 mV`.
- Sau đó hạ `excitatory_ratio = 0.5` rồi đổi `seed` (để `reset()` phân loại lại mạng) và nâng `input_current = 5.0`: so sánh `Firing Rate`, `Mean Voltage` với trường hợp `excitatory_ratio = 0.8`.
- **Câu hỏi:** Khi tỉ lệ nơ-ron ức chế tăng từ 20% lên 50%, mạng bị kìm hãm ra sao và cần dòng vào lớn hơn bao nhiêu để duy trì phát xung?

### 3. Kích thích trực tiếp bằng chuột và lan truyền xung đơn lẻ

- Đặt `noise = 0.0`, `input_current = 3.0`, `coupling = 1.5` (hoặc thử preset `asynchronous`). Nhấn chuột vào một ô nơ-ron để đặt `v[i] = 30.0`.
- Quan sát bước kế tiếp: ô đó lóe vàng và phát xung; nếu là nơ-ron hưng phấn, `v` các ô khác cộng thêm `3.0 mV`, nếu là nơ-ron ức chế thì bị trừ `3.0 mV`, có thể kéo theo đợt lan truyền hoặc tắt dần.
- **Câu hỏi:** Một xung đơn lẻ lan truyền hay tắt dần phụ thuộc vào `coupling`, `input_current` và việc ô bị click là hưng phấn hay ức chế như thế nào?

## 6. Hạn chế mô hình ngắn

- Đây là mô hình rút gọn: synapse all-to-all không trọng số, không độ trễ, không cấu trúc không gian; mỗi xung cộng thẳng vào `v` thay vì mô tả dòng synapse có động học.
- `apply_preset` chỉ lưu tên preset và gọi `reset()`, không tự cấu hình tham số mạng; `time_scale` không được dùng trong `step(_dt)` và `_dt` bị bỏ qua — mỗi lần `step` là một bước Euler cố định với hệ số `0.5`.
- Bước Euler hệ số `0.5` khá thô, có thể sai lệch động học gần ngưỡng và khi `input_current`/`coupling` lớn; cú nhảy synapse còn bị kẹp cứng trong `[−90, 40]` mV.
- `Firing Rate` là tỉ lệ phát xung tức thời trong một bước (không phải Hz làm trơn), còn `Sync Index` là chỉ báo kinh nghiệm `min(1, 2·sp_frac)` dựa trên bộ đếm phát xung suy giảm `×0.9`, không phải thước đo đồng bộ pha chuẩn xác.
- `excitatory_ratio` chỉ được áp dụng khi `reset()`, nên kéo thanh trượt này không phân loại lại các nơ-ron đang chạy cho tới lần reset kế tiếp.
