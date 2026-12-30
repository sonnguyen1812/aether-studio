# Sóng hấp dẫn Chirp (`grav_wave`)

- **Danh mục:** Thiên văn vật lý (`Astrophysics`)
- **Mô tả:** Hệ đôi sao/ lỗ đen co quỹ đạo phát sóng hấp dẫn tứ cực với tần số tăng dần.
- **Bảng màu mặc định:** `plasma`
- **Phương trình hiển thị:** `f_orb = sqrt(GM/a^3), h ~ (M/a)/D, da/dt = -(64/5) m1 m2 M / a^3`

## 1. Hiện tượng quan sát được trên màn hình

Màn hình chia làm hai vùng:

1. **Vùng mô phỏng chính:** Hai vật thể đặc (lõi sáng) quay quanh khối tâm chung theo góc `phi` với bán kính quỹ đạo tỉ lệ nghịch khối lượng (`r1 = a·m2/M`, `r2 = a·m1/M`). Xung quanh là trường sóng hấp dẫn tứ cực hai nhánh xoắn ốc bung ra theo pha `2(θ - φ) + k·r`, kèm cấu trúc gần trường dạng lưỡng cực `cos(2θ - 2φ)`.
2. **Dải dạng sóng phía dưới (khoảng 1/5 chiều cao):** Đường cong biểu diễn biên độ và tần số tăng dần theo tiến trình co quỹ đạo (`progress`), cho thấy rõ hình bao tăng và các dao động dày lên về phía bên phải.

Theo thời gian, hai vật xoắn vào nhau nhanh dần: khoảng cách `a` giảm, sóng phát ra có bước sóng ngắn dần và tần số tăng vọt (hiệu ứng *chirp*) cho đến khi chạm ngưỡng sáp nhập `a <= 0.28`, sau đó chuyển sang pha tắt dần (`ringdown`) rồi tự đặt lại trạng thái sau `ringdown > 3.0`.

## 2. Cơ chế vật lý và thuật toán

Mô hình bán giải tích mô phỏng giai đoạn co quỹ đạo (inspiral), sáp nhập và tắt dần của hệ đôi gọn:

- **Tổng khối lượng:** `M = max(m1 + m2, 1e-3)`.
- **Tần số quỹ đạo và sóng hấp dẫn:** `f_orb = sqrt(M / a^3) · frequency_scale`, tần số sóng hấp dẫn `f_gw = 2 · f_orb` (bức xạ tứ cực gấp đôi tần số quỹ đạo).
- **Biên độ biến dạng (strain):**
  `h = (0.25 · M / a) / max(D, 0.05) · [1 / max(1 - e^2, 0.05)] · rd`,
  trong đó `D` là `distance`, `e` là `eccentricity`, và hệ số tắt dần `rd = exp(-2.5 · ringdown)` nếu đang ở pha ringdown (ngược lại `rd = 1`).
- **Tốc độ co quỹ đạo:**
  `da/dt = 0.015 · (64/5) · m1·m2·M / [a^3 · max(1 - e^2, 0.04)^3.5] · time_scale`.
  Mỗi bước thời gian (`dt` được kẹp trong `[0, 0.1]`), thuật toán cập nhật `a -= da_dt() · dt`.
- **Tốc độ quét tần số (chirp rate):**
  `df/dt = 1.5 · f_gw · (da/dt) / max(a, 0.05)` (xuất phát từ `f ∝ a^(-3/2)`).
- **Pha và sáp nhập:** `phi` tăng `f_orb · dt · 4.0 (mod 2π)`. Khi `a <= 0.28`, `a` bị kẹp tại `0.28` và `ringdown` khởi tạo `1e-4`, sau đó tăng theo `dt`; khi `ringdown > 3.0` hệ tự gọi `reset()` (`a = a_init = 1.4`, `phi = 0`, `t = 0`, `steps = 0`).
- **Dựng trường hiển thị (`render_field`):**
  Với `k = 2π·f_gw / 1.4`, bao biên độ xa trường `env = h · [a/(r + 0.35)] · exp(-0.45·r)`, pha xoắn `dphi = 2(θ - φ) + k·r`, gần trường `near = cos(2θ - 2φ) · h·a / (r^2 + 0.18)`:
  - `strain`: `[0.75·cos(dphi) + 0.45·cos(dphi + π/2)]·env + 0.45·near`
  - `chirp`: `0.55·cos(dphi)·env + 0.35·near`
  - `ringdown`: `0.7·cos(2θ)·cos(0.85·dphi)·env + 0.3·near`
  Hai lõi vật thể được tô giá trị `1.2`; toàn trường kẹp `[-1.2, 1.2]` rồi ánh xạ màu trên thang `[-1.0, 1.0]`.
- **Tương tác chuột:** Nhấn/kéo trên vùng mô phỏng đặt `phi = (x/w)·2π`, `a = 0.25 + (1 - y/h)·1.75` (kẹp `[0.25, 2.0]`) và xóa `ringdown = 0` để đặt lại quỹ đạo.

## 3. Bảng điều khiển và cấu hình mẫu

### Tham số điều khiển

| Khóa | Nhãn | Kiểu / Miền giá trị | Bước | Mặc định | Ý nghĩa |
|---|---|---|---|---|---|
| `mass1` | Khối lượng vật 1 | `0.2 – 3.0` (clamp `0.1 – 5.0`) | `0.05` | `0.6` | Khối lượng `m1` của vật chính |
| `mass2` | Khối lượng vật 2 | `0.2 – 3.0` (clamp `0.1 – 5.0`) | `0.05` | `0.5` | Khối lượng `m2` của vật thứ cấp |
| `eccentricity` | Độ lệch tâm | `0.0 – 0.85` (clamp `0.0 – 0.95`) | `0.01` | `0.1` | Độ lệch tâm `e`; tăng nhanh tốc độ co quỹ đạo (`(1-e²)^-3.5`) và biên độ |
| `distance` | Khoảng cách | `0.25 – 3.0` (clamp `0.1 – 10.0`) | `0.05` | `1.0` | Khoảng cách quan sát `D`; biên độ strain giảm tỉ lệ `1/D` |
| `frequency_scale` | Thang tần số | `0.2 – 3.0` (clamp `0.05 – 10.0`) | `0.05` | `1.0` | Nhân hệ số cho `f_orb` và `f_gw` |
| `time_scale` | Tốc độ thời gian | `0.1 – 4.0` (clamp `0.0 – 10.0`) | `0.05` | `1.0` | Nhân vào `da/dt`, làm hệ co nhanh hay chậm hơn |
| `view_mode` | Chế độ xem | `strain` / `chirp` / `ringdown` | — | `strain` | Kiểu trường tứ cực hiển thị: Biến dạng tứ cực / Dạng sóng chirp / Tắt dần sau sáp nhập |
| `seed` | Hạt giống ngẫu nhiên | `0.0 – 9999.0` (số nguyên) | `1.0` | `42.0` | Lưu trữ giá trị seed (mô hình hiện tất định, không dùng seed trong bước tính) |

### Cấu hình mẫu (Presets)

| ID | Tên hiển thị | Tham số chính | Chế độ xem & trạng thái ban đầu |
|---|---|---|---|
| `binary_inspiral` | Hệ đôi co quỹ đạo | `m1=0.6, m2=0.5, e=0.1, D=1.0, fs=1.0, ts=1.0` | `strain`, `a=1.4`, chưa ringdown |
| `chirp` | Chirp | `m1=0.8, m2=0.7, e=0.0, D=0.8, fs=1.5, ts=2.0` | `chirp`, `a=0.95`, co nhanh để nghe rõ quét tần số |
| `ringdown` | Ringdown | `m1=0.7, m2=0.6, e=0.0, D=1.0, fs=1.2, ts=1.0` | `ringdown`, `a=0.32`, `ringdown=0.15` (bắt đầu gần sáp nhập) |
| `circular_orbit` | Quỹ đạo tròn | `m1=0.6, m2=0.5, e=0.0, D=1.0, fs=0.7, ts=0.25` | `strain`, `a=1.15`, quay chậm, ổn định lâu |
| `extreme_mass_ratio` | Tỉ số khối lượng cực lớn | `m1=1.8, m2=0.2, e=0.2, D=1.2, fs=1.0, ts=1.0` | `strain`, `a=1.5`, vật nhỏ quay xa khối tâm |

## 4. Chỉ số đo lường và cách đọc

| Chỉ số | Định dạng | Ý nghĩa và cách đọc |
|---|---|---|
| `GW Frequency` *(chính)* | `x.xxx Hz` | Tần số sóng hấp dẫn `f_gw = 2·f_orb`; tăng đều rồi tăng vọt khi `a → 0.28` |
| `Strain Amplitude` | `x.xxxx` | Biên độ biến dạng không thứ nguyên `h`; tỉ lệ `M/a`, nghịch biến `D`, tăng theo độ lệch tâm và giảm mũ trong ringdown |
| `Chirp Rate` | `x.xxxx Hz/s` | Tốc độ quét tần số `df/dt`; càng lớn khi `a` nhỏ hoặc `m1·m2·M` lớn |
| `Separation` | `x.xxx R` | Khoảng cách quỹ đạo chuẩn hóa `a`; bắt đầu `1.4` (hoặc theo preset), sáp nhập tại `0.28` |
| `Steps` | Số nguyên | Số bước thời gian đã thực hiện kể từ lần reset gần nhất |

## 5. Thí nghiệm gợi ý

1. **Quan sát hiệu ứng chirp:** Chọn preset `chirp`, ghi lại `GW Frequency`, `Chirp Rate` và `Separation` ở đầu và gần lúc sáp nhập. Sau đó đổi `view_mode` sang `strain` rồi `ringdown` (hoặc tải preset `ringdown`) để so sánh hình dạng xoắn ốc và dải biểu đồ phía dưới. *Câu hỏi:* Vì sao `GW Frequency` tăng nhanh hơn tuyến tính khi `a` nhỏ, và vì sao biên độ tắt theo hàm mũ sau khi `a` chạm `0.28`?
2. **Ảnh hưởng của độ lệch tâm và khoảng cách:** Chọn `binary_inspiral`, lần lượt đặt `eccentricity = 0.0` so với `0.7`, giữ nguyên `m1, m2, distance`. Tiếp theo tăng `distance` từ `1.0` lên `2.0`. *Câu hỏi:* Vì sao cùng `a` ban đầu mà độ lệch tâm lớn lại khiến `Separation` giảm nhanh hơn rõ rệt, còn tăng `distance` chỉ làm giảm `Strain Amplitude` mà không đổi `GW Frequency` hay `Chirp Rate`?
3. **Tỉ số khối lượng cực đoan và tương tác chuột:** Chọn preset `extreme_mass_ratio`, quan sát bán kính quỹ đạo lệch mạnh giữa hai vật (`r2` lớn hơn `r1` nhiều lần). Sau đó kéo chuột về góc trên-trái rồi góc dưới-phải để đặt lại `phi` và `a` (thậm chí kích hoạt ngay `ringdown = 0` và `a = 0.25`). *Câu hỏi:* Tỉ số `m1/m2` ảnh hưởng thế nào đến `Chirp Rate` và khoảng thời gian từ lúc bắt đầu đến khi sáp nhập?

## 6. Hạn chế mô hình

- Mô hình bán giải tích 2D dùng công thức tứ cực xấp xỉ, không giải phương trình Einstein đầy đủ, bỏ qua góc nghiêng, hai phân cực độc lập và cấu trúc nền vũ trụ.
- Độ lệch tâm chỉ được đưa vào qua hệ số khuếch đại biên độ và tốc độ suy giảm `a`, không mô phỏng tiến động cận điểm hay các hài tần quỹ đạo lệch tâm.
- `time_scale` làm tăng `da/dt` nhưng `t` (thời gian mô phỏng) chỉ cộng `dt` thực; `seed` không tham gia tính toán hay dựng hình nên kết quả hoàn toàn tất định.
- Pha ringdown là hàm tắt dần đơn mũ `exp(-2.5·ringdown)` với ngưỡng sáp nhập cố định `a = 0.28` và tự reset sau `3.0` đơn vị thời gian, chưa mô tả động lực học hố đen quay (Kerr) hay hấp thụ chi tiết.
