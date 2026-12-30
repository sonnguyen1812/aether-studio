# Chladni Plate Modes — Hình Chladni trên bản rung

- **Mã mô phỏng:** `chladni`
- **Danh mục:** Âm học (`Acoustics`)
- **Bảng màu mặc định:** `copper`
- **Phương trình (META):** `∇⁴u = k⁴u,  ψ = sin(mπx)sin(nπy) or J_m(kr)cos(mθ)`

## 1. Hiện tượng quan sát được trên màn hình

- Bề mặt bản rung 2D (hình chữ nhật hoặc hình tròn) được tô bằng bảng màu đồng (`copper`) đối xứng qua trục, thể hiện rõ các bụng sóng dao động mạnh (sáng/tối trái dấu) và các dải yên tĩnh có biên độ gần bằng 0 (đường nút).
- Hàng nghìn hạt cát màu kem `[245, 228, 190]` khởi tạo ngẫu nhiên trên bản, rồi từ từ trôi khỏi vùng bụng sóng và lắng tụ thành những hoa văn đối xứng dọc theo các đường nút.
- Nhấn hoặc kéo chuột làm khuấy động cát quanh con trỏ đồng thời tăng tạm thời biên độ kích thích (`pointer_boost`); cuộn chuột tăng hoặc giảm tần số kích thích theo bước `0.2 Hz`.

## 2. Cơ chế vật lý và toán học

### Trường mode riêng

- Phương trình mode uốn bản mỏng từ `META`: `∇⁴u = k⁴u`, với tọa độ chuẩn hóa `x, y ∈ [0, 1]` lấy tại tâm ô lưới `(i + 0.5)/W`, `(j + 0.5)/H`.
- **Bản chữ nhật (`rect`):** `v1 = sin(mπx)·sin(nπy)`. Khi `s = superposition ≤ 1e-6`, `ψ = v1`; ngược lại:
  `ψ = [sin(mπx)sin(nπy) + s·sin(min(m+1,14)πx)·sin(min(n+1,14)πy)] / (1 + s)`.
- **Bản tròn (`circle`):** với `dx = x − 0.5`, `dy = y − 0.5`, `r = 2√(dx² + dy²)`; nếu `r ≥ 1` thì `ψ = 0`, ngược lại:
  `ψ = [J_m(k1·r)·cos(mθ) + s·J_{m2}(k2·r)·cos((m+1)θ)] / (1 + s)`,
  trong đó `θ = atan2(dy, dx)`, `m2 = min(m+1, 14)`, `k1 = bessel_root(m, n)`, `k2 = bessel_root(m2, n)`.
- **Hàm Bessel và nghiệm xấp xỉ:** `bessel_j(m, x)` tính bằng chuỗi lũy thừa tới 60 số hạng (dừng khi `|term| < 1e-12·max(|sum|, 1e-12)`). `bessel_root(m, n)` dùng xấp xỉ McMahon bậc một cho nghiệm thứ `n` của `J_m`: `X = (n + 0.5m − 0.25)π`, `k ≈ X − (4m² − 1)/(8·max(X, 1))`. Hai bảng tra `LUT_N = 512` mẫu theo `r ∈ [0, 1]` cho `J_m(k1 r)` và `J_{m2}(k2 r)` được nội suy tuyến tính khi truy vấn.
- Trường lưới được dựng lại (`rebuild_field`) khi thay đổi `mode_m`, `mode_n`, `shape` hoặc `superposition`.

### Chuyển động của hạt cát

- Với mỗi hạt, tính `u = ψ(x, y)` và gradient `∇ψ` bằng sai phân trung tâm với `e = 0.003`.
- Bước cập nhật mỗi khung (với `dt = clamp(dt_đầu_vào, 0, 0.05)`):
  - `v ← clamp(v·damp_v − u·∇ψ·gain·dt, −0.22, 0.22)`
  - `x ← clamp(x + vx·dt·3.5, 0.005, 0.995)` (tương tự cho `y`).
- Vì `u∇ψ = ∇(u²/2)`, gia tốc `−u∇ψ` đẩy hạt ngược hướng tăng `|u|`: hạt rời bụng sóng (nơi `|u|` lớn) và lắng dần về nơi `ψ ≈ 0` (đường nút).
- Hệ số phụ thuộc tham số:
  - `damp_v = clamp(0.88 − 0.10·damping, 0.5, 0.95)`
  - `gain = 20·(1 − 0.65·damping)·(0.5 + 0.5·time_scale)`.
- Với bản tròn: lúc tạo lại hạt (`respawn_sand`), vị trí được ép vào bán kính `≤ 0.48` quanh `(0.5, 0.5)`; trong `step`, hạt vượt bán kính `0.485` được chiếu về vòng tròn bán kính `0.485`.

### Kích thích, pha và năng lượng

- `sdt = dt·time_scale`; thời gian `time += sdt`; pha `phase += 2π·frequency·sdt`.
- `pointer_boost` phân rã theo `exp(−(0.6 + 3·damping)·sdt)` và về `0` khi nhỏ hơn `1e-4`.
- Biên độ kích thích: `drive_amp = (0.85 + 0.15·cos(phase)) · clamp(0.4 + 0.6·(1 − damping) + pointer_boost, 0.05, 2.5)`.
- Năng lượng bản: `E = (1/N)·Σ ψ² · drive_amp²`. Khi vẽ, trường được ánh xạ trong miền `[-vmax, vmax]` với `vmax = 1 / max(drive_amp, 0.15)`.

### Tương tác chuột

- **Nhấn/kéo (`Down`/`Move`):** `pointer_boost ← min(pointer_boost + 0.8, 2.0)`; các hạt trong bán kính bình phương `d² < 0.015` quanh con trỏ bị đẩy ra xa theo `0.25/(d + 0.02)`, vận tốc clamp `±0.3`.
- **Cuộn (`Wheel`):** thay đổi `frequency` `±0.2 Hz` (giữ `buttons > 0` giảm), clamp `0.2–4.0 Hz`.
- **Thả (`Up`):** không làm gì.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Nhãn (VI) | Miền / lựa chọn | Bước | Mặc định | Ý nghĩa & tác dụng |
|---|---|---|---|---|---|
| `mode_m` | Bậc mode m | `1.0 – 12.0` | `1.0` | `3` | Bậc mode theo trục `x` (hoặc bậc Bessel `m`); làm tròn, dựng lại trường |
| `mode_n` | Bậc mode n | `1.0 – 12.0` | `1.0` | `4` | Bậc mode theo trục `y` (hoặc thứ tự nghiệm Bessel `n`); dựng lại trường |
| `shape` | Hình dạng bản | `rect` (Chữ nhật), `circle` (Hình tròn) | — | `rect` | Chọn bản chữ nhật hoặc tròn; dựng lại trường và tạo lại hạt cát |
| `frequency` | Tần số kích thích | `0.2 – 4.0 Hz` | `0.05` | `1.2` | Tốc độ tiến pha `phase`; điều biến `drive_amp` và hiển thị |
| `damping` | Độ tắt dần | `0.0 – 1.0` | `0.02` | `0.15` | Giảm `drive_amp` và `gain`, tăng ma sát `damp_v`, rút ngắn `pointer_boost` |
| `superposition` | Chồng chập mode | `0.0 – 1.0` | `0.05` | `0.0` | Trọng số `s` cộng mode bậc `(m+1, n)` hoặc góc `(m+1)θ`; chuẩn hóa `1/(1+s)` |
| `sand_particles` | Số hạt cát | `200 – 6000` | `100` | `2400` | Số hạt cát (code clamp `0–8000`); gọi `respawn_sand` |
| `time_scale` | Tốc độ thời gian | `0.1 – 3.0` | `0.05` | `1.0` | Tỉ lệ `sdt` cho `time`, `phase`, `pointer_boost` và tăng `gain` qua `(0.5 + 0.5·time_scale)` |
| `seed` | Hạt giống | `1 – 9999` | `1.0` | `1337` | Khởi tạo RNG xorshift64 cho vị trí cát; gọi `reset()` |

### Cấu hình mẫu (presets)

| Preset ID | Tên (VI) | `shape` | `m`, `n` | `superposition` | `frequency` | `damping` | `sand_particles` |
|---|---|---|---|---|---|---|---|
| `rectangular` | Mode bản chữ nhật | `rect` | `3, 4` | `0.0` | `1.2 Hz` | `0.15` | `2400` |
| `square` | Đối xứng hình vuông | `rect` | `4, 4` | `0.0` | `1.6 Hz` | `0.12` | `2600` |
| `circular` | Bản tròn | `circle` | `3, 4` | `0.0` | `1.4 Hz` | `0.15` | `2400` |
| `superposition` | Chồng chập mode | `rect` | `3, 5` | `0.55` | `1.8 Hz` | `0.10` | `3000` |
| `high_freq` | Tần số cao nhiều cát | `rect` | `7, 9` | `0.25` | `3.2 Hz` | `0.08` | `5000` |

- `apply_preset` giữ nguyên `seed` và `time_scale` hiện tại rồi gọi `reset()` (đặt `time = phase = pointer_boost = 0`, dựng lại trường và tạo lại cát).

## 4. Chỉ số đo lường (metrics) và cách đọc

- **`Mode`:** chuỗi `Rect (m, n)` hoặc `Circ (m, n)` — cấu hình bản và cặp bậc mode hiện tại.
- **`Frequency`:** `"{:.2} Hz"` — tần số kích thích hiện tại.
- **`Nodal Fraction`:** tỉ lệ `%` điểm lưới có `|ψ| < 0.08` trên tổng số điểm trường — đặc trưng cho độ phủ của dải đường nút; bậc `m, n` càng cao thì mạng nút càng dày và chỉ số càng lớn.
- **`Sand Concentration`:** tỉ lệ `%` hạt cát có `|ψ| < 0.18` (ngưỡng khác `0.08`) — mức độ cát đã lắng vào vùng nút; tăng dần theo thời gian và bằng `0.0%` nếu không có hạt cát.
- **`Plate Energy` (chỉ số chính):** `E = mean(ψ²)·drive_amp²` định dạng `{:.4}` — tỉ lệ với bình phương biên độ kích thích; dao động tuần hoàn nhỏ theo `cos(phase)` với chu kỳ `1/frequency`, tăng tạm thời khi nhấn chuột (`pointer_boost`) và giảm khi tăng `damping`.

## 5. Thí nghiệm gợi ý

1. **Đối xứng chữ nhật so với vuông:** Chọn preset `rectangular` (`m = 3, n = 4`), quan sát hoa văn bất đối xứng giữa hai trục và ghi lại `Nodal Fraction`, `Sand Concentration` sau khi cát lắng. Chuyển sang `square` (`m = 4, n = 4`): đối xứng 4 nhánh xuất hiện thế nào và các chỉ số thay đổi ra sao? *Câu hỏi:* Vì sao cùng `m = n` tạo đối xứng đường chéo, còn lệch `m ≠ n` phá vỡ đối xứng quay 90°?
2. **Chồng chập mode:** Chọn preset `superposition` (`m = 3, n = 5, s = 0.55`), chờ cát ổn định rồi kéo `superposition` về `0.0` (hoặc lên `1.0`). Quan sát mạng đường nút thay đổi và `Plate Energy` biến đổi do hệ số chuẩn hóa `1/(1+s)`. *Câu hỏi:* Vì sao hạt cát vẫn hội tụ vào tập `ψ = 0` mới dù trường có thêm mode phụ?
3. **Khuấy cát, tắt dần và tần số:** Chọn preset `high_freq` (`m = 7, n = 9, 3.2 Hz, damping = 0.08, 5000 hạt`), nhấn giữ và kéo chuột qua bản rồi thả ra: quan sát `Plate Energy` tăng vọt rồi phân rã, cát xáo trộn rồi tái lắng. Sau đó tăng `damping` lên `0.8` để so sánh tốc độ lắng và mức năng lượng; cuộn chuột giảm `frequency` xuống `0.5 Hz` để theo dõi chu kỳ dao động của `Plate Energy`.

## 6. Hạn chế của mô hình

- Trường mode là hàm riêng dừng dựng sẵn từ công thức giải tích (`rebuild_field`), không giải phương trình đàn hồi Kirchhoff–Love theo thời gian; `frequency` chỉ điều biến pha/biên độ kích thích và hiển thị, không chọn lại mode cộng hưởng vật lý.
- Hạt cát chuyển động theo gradient descent nhớt trên `−u∇ψ` (tương đương hạ thế năng `½u²`), không mô phỏng tương tác hạt–hạt, va chạm hay lực quán tính nảy hạt đặc trưng của bản rung thực tế.
- Với bản tròn, tọa độ chuẩn hóa theo khung chữ nhật `[0, 1]²` nên khi vùng vẽ không vuông, bản tròn có thể méo thành elip; `bessel_root` dùng xấp xỉ McMahon bậc một thay vì nghiệm chính xác của `J_m`.
- Chồng chập chỉ cộng thêm một mode phụ `(m+1, n)` hoặc `(m+1)θ` cùng pha với trọng số cố định `s/(1+s)`, không cho phép nhiều mode độc lập hay pha riêng.
