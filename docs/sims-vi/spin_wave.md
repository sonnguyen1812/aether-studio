# Sóng spin & magnon (`spin_wave`)

**Danh mục:** Từ học · **Mô hình:** Chuỗi spin Heisenberg cổ điển 1D gồm 56 spin đơn vị (`|s_i| = 1`), tiến hóa theo phương trình Landau–Lifshitz–Gilbert (LLG) dưới tác dụng của tương tác trao đổi, từ trường Zeeman, dị hướng đơn trục, tắt dần Gilbert và nguồn kích dao động hình sin.

## 1. Hiện tượng quan sát được trên màn hình

- **Chuỗi 56 spin:** 56 mũi tên được bố trí dọc theo đường trục ngang; mỗi mũi tên là hình chiếu 2D của spin đơn vị `s_i = (s_x, s_y, s_z)` lên mặt phẳng `(x, z)` (trục ngang biểu diễn `s_x`, trục dọc biểu diễn `-s_z` theo tọa độ màn hình). Đầu mút mỗi spin là một chấm tròn màu vàng nhạt.
- **Màu sắc:** độ cao `s_z` pha màu mũi tên từ cam/đỏ (`s_z ≈ -1`, hướng xuống) sang xanh lam/ngọc (`s_z ≈ +1`, hướng lên); thành phần `s_y` điều biến kênh màu xanh lá qua `sin(0.25·i + s_y)`.
- **Thanh chỉ báo từ độ `Mz`:** thanh ngang ở góc trên bên trái có tâm cố định; khi `Mz ≥ 0` vạch màu xanh lam lệch sang phải, khi `Mz < 0` vạch màu cam lệch sang trái, độ dài tỉ lệ với `|Mz|`.
- **Tương tác trực tiếp:** nhấn giữ và kéo chuột dọc theo chuỗi sẽ xoắn cục bộ các spin lân cận quanh trục `x` theo `twist_angle`; nhả chuột (khi đã thả nút trái) sẽ lật cục bộ một vùng theo góc `π` (tạo vách miền / đảo hướng spin). Cuộn con lăn chuột điều chỉnh từ trường `field_b` theo từng bước `±0.1`.

## 2. Cơ chế vật lý và toán học

Phương trình ghi trong `META` của `SpinWaveSim`:

```
ds_i/dt = -s_i × H_eff - α s_i × (s_i × H_eff)
H_eff  = J(s_{i-1} + s_{i+1}) + B ẑ + K(s_i · e)e + h_drive
```

- **Trường hiệu dụng `H_eff(i)`** được tính trong `h_eff(i)`:
  - Tương tác trao đổi với hai lân cận gần nhất: `bonds[i-1] · s_{i-1} + bonds[i] · s_{i+1}`. Với chế độ thường, mọi liên kết đều bằng `J = exchange_j`; với chế độ thủy tinh spin (`spin_glass`), mỗi liên kết là `J · σ · (0.7 + 0.6·r)` với `σ ∈ {-1, +1}` và `r ∈ [0, 1)` sinh ngẫu nhiên từ bộ sinh `xorshift64*`.
  - Từ trường Zeeman dọc trục `z`: `B ẑ` (thành phần `h.z = B + K·s_z`).
  - Dị hướng đơn trục theo `z`: `K·s_z` cộng vào `h.z`, tương ứng năng lượng `-½ K s_z²` mỗi spin.
  - Kích dao động hình sin dọc trục `x`: `h_drive = (drive_amp · sin(drive_freq · t), 0, 0)`.
- **Thuật toán tích phân (`step`):**
  - `dt` ngoài bị kẹp về `[0, 0.05]` (mặc định `1/60` nếu không hợp lệ); bước thời gian hiệu dụng `total_dt = dt · time_scale`.
  - Chia nhỏ bước con: `sub = ceil(total_dt / 0.008)` kẹp trong `[1, 16]`, bước con `h = total_dt / sub`.
  - Mỗi bước con cập nhật đồng loạt (Jacobi) tất cả spin bằng Euler tường minh kèm chuẩn hóa:
    `pre = s × H_eff`, `damp = s × pre = s × (s × H_eff)`, `ds = -pre - α·damp`, `s_next = normalize(s + h·ds)`.
  - Số hạng `-s × H_eff` gây tiến động (precession) quanh `H_eff`; số hạng `-α s × (s × H_eff)` là tắt dần Gilbert kéo spin hướng về `H_eff`.
- **Trạng thái khởi tạo:** `packet` đặt gói dao động Gauss `φ(u) = 0.35·exp(-((u-0.5)/0.12)²)·cos(6πu)` với `u = i/55`, `s = (sin φ, 0, cos φ)`; `domain_wall` dùng `θ(u) = 2·atan((u-0.5)·12)`, `s = (sin θ, 0, cos θ)`; `ferromagnetic_resonance` đặt đều `(0.15, 0, 0.9887)`; `antiferromagnetic` xen kẽ `±ẑ`; `spin_glass` chọn ngẫu nhiên hướng trên mặt cầu đơn vị.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa (`key`) | Tên hiển thị | Ý nghĩa | Miền giá trị (bước) | Mặc định |
|---|---|---|---|---|
| `exchange_j` | Exchange J / Tương tác trao đổi J | Hằng số trao đổi `J` giữa các spin lân cận | `0.0 – 2.0` (0.02) | `1.0` |
| `field_b` | Field B / Từ trường B | Từ trường ngoài `B` dọc trục `z` | `0.0 – 2.0` (0.02) | `0.5` |
| `anisotropy` | Anisotropy K / Dị hướng K | Cường độ dị hướng đơn trục `K` theo `z` | `0.0 – 1.5` (0.02) | `0.2` |
| `damping` | Damping α / Tắt dần Gilbert α | Hệ số tắt dần Gilbert `α` | `0.0 – 0.3` (0.005) | `0.02` |
| `twist_angle` | Twist Angle / Góc xoắn cọ chuột | Biên độ xoắn quanh `x` khi kéo chuột (bán kính Gauss `exp(-d²/10)`, `|k-idx| ≤ 6`) | `-3.14 – 3.14 rad` (0.05) | `0.0` |
| `drive_freq` | Drive Freq / Tần số kích ω | Tần số góc của trường kích `h_drive` | `0.0 – 4.0` (0.02) | `0.8` |
| `drive_amp` | Drive Amp / Biên độ kích h | Biên độ trường kích hình sin theo `x` | `0.0 – 2.0` (0.02) | `0.0` |
| `time_scale` | Time Scale / Tốc độ thời gian | Hệ số nhân tốc độ thời gian mô phỏng | `0.05 – 4.0 x` (0.05) | `1.0` |
| `seed` | Seed / Hạt giống | Hạt giống RNG cho mạng liên kết và spin thủy tinh | `1 – 9999` (1) | `1337` |

### Cấu hình mẫu (`PRESETS`)

| ID preset | Tên tiếng Việt | Khởi tạo & tham số đặt sẵn |
|---|---|---|
| `packet` | Gói sóng spin | `Init::Packet`, `J=1.0`, `B=0.5`, `K=0.2`, `α=0.02`, `h=0.0`, `ω=0.8` |
| `domain_wall` | Vách miền từ | `Init::DomainWall`, `J=1.0`, `B=0.05`, `K=0.35`, `α=0.03`, `h=0.0`, `ω=0.8` |
| `ferromagnetic_resonance` | Cộng hưởng sắt từ (FMR) | `Init::Fmr`, `J=0.4`, `B=1.0`, `K=0.1`, `α=0.01`, `h=0.35`, `ω=1.0` |
| `antiferromagnetic` | Chuỗi phản sắt từ | `Init::Afm`, `J=-1.0`, `B=0.3`, `K=0.0`, `α=0.02`, `h=0.0`, `ω=0.8` |
| `spin_glass` | Thủy tinh spin | `Init::Glass`, `J=1.0`, `B=0.4`, `K=0.15`, `α=0.04`, `h=0.0`, `ω=0.8` |

Mọi preset đều đặt lại `twist_angle = 0.0`, `time_scale` và `seed` giữ nguyên giá trị hiện tại; `reset()` khởi tạo lại `rng = seed ^ 0x9E37_79B9_7F4A_7C15`, tái tạo `bonds` (nếu là `Glass`) và khởi tạo `spins`, `t = 0`, `steps = 0`.

## 4. Chỉ số đo lường (`metrics`) và cách đọc

| Chỉ số | Công thức trong code | Ý nghĩa & cách đọc |
|---|---|---|
| **Mz magnetization** (chỉ số chính) | `(1/N) Σ s_i.z` | Từ độ trung bình dọc trục `z`, trong `[-1, +1]`. Gần `+1`: các spin gần như đồng hướng `+z`; dao động/biên độ giảm cho thấy sóng spin hoặc tiến động; gần `0` ở AFM hoặc spin glass. |
| **Total energy** | `Σ (-0.5 · s_i · H_eff(i))` | Năng lượng trao đổi + Zeeman + dị hướng (kể cả trường kích tức thời). Khi `h=0` và `α=0`, năng lượng gần bảo toàn (sai số tích phân nhỏ); khi `α>0`, năng lượng giảm dần. |
| **Precession amplitude** | `(1/N) Σ ‖s_i × H_eff(i)‖` | Độ lớn mô-men xoắn tiến động trung bình (không phải biên độ góc theo thời gian). Tăng vọt khi spin lệch mạnh khỏi trường hiệu dụng hoặc đúng cộng hưởng FMR; về `0` khi spin song song `H_eff` (cân bằng hoặc `H_eff = 0`). |
| **Domain wall width** | `max(count / walls, 1.0)` nếu `walls > 1e-6`, ngược lại `0.0`, với `walls = Σ ang_i` cho các liên kết có `ang_i = acos(s_{i-1}·s_i) > 0.05` | Nghịch đảo độ xoắn trung bình trên mỗi liên kết có xoắn lớn hơn `0.05 rad` (xấp xỉ số liên kết trên mỗi radian góc xoắn). `0.0` khi chuỗi đồng nhất; giá trị càng nhỏ thì chuyển tiếp càng dốc, càng lớn thì vách càng trải rộng. |
| **\|s\| norm error** | `max_i |‖s_i‖ - 1|` | Sai số chuẩn hóa độ dài spin sau khi chuẩn hóa lại; thường ở mức `~1e-16` (độ chính xác máy). Tăng đột biến cảnh báo mất ổn định số. |
| **Steps** | Số bước con đã thực hiện | Tổng số lần cập nhật bước con `h` kể từ lần reset gần nhất. |

## 5. Thí nghiệm gợi ý

1. **Lan truyền và tán sắc gói sóng magnon (`packet`):** Chọn preset `packet`, đặt `damping = 0.0`, `time_scale = 2.0`. Quan sát gói dao động ở giữa tách thành hai xung lan về hai đầu chuỗi rồi phản xạ ở biên hở. Sau đó tăng `exchange_j` lên `2.0` (hoặc giảm `0.3`) và so sánh tốc độ lan truyền; thử `damping = 0.15` để thấy biên độ tắt dần và `Mz` trở về `+1`. *Câu hỏi:* Vì sao `Precession amplitude` giảm khi `damping` tăng, và biên độ `Total energy` thay đổi thế nào?
2. **Cộng hưởng sắt từ (FMR) (`ferromagnetic_resonance`):** Chạy preset `ferromagnetic_resonance` (`B=1.0`, `K=0.1`, `J=0.4`, `h=0.35`, `ω=1.0`). Theo dõi `Precession amplitude` và `Mz magnetization` khi quét `drive_freq` từ `0.4` lên `2.0` (bước `0.2`). Sau đó đặt `drive_amp = 0.0` và thử `damping = 0.0` so với `0.25` với cùng độ nghiêng ban đầu. *Câu hỏi:* Gần tần số kích nào thì `Precession amplitude` đạt cực đại và `Mz` dao động mạnh nhất? Vì sao tần số Larmor xấp xỉ `B` khi `J = 0`, `K = 0`?
3. **Vách miền từ và điều khiển bằng chuột (`domain_wall` / `spin_glass`):** Chạy preset `domain_wall`, theo dõi `Domain wall width` và vị trí vách 180° ở giữa chuỗi. Kéo chuột dọc chuỗi với `twist_angle ≈ 1.5 rad` rồi thả chuột để lật cục bộ (góc `π`) và tạo thêm vách miền; cuộn chuột tăng `field_b` lên `1.5` để xem từ trường ngoài kéo các spin thẳng hàng `+z` và làm vách biến mất. Thử thêm preset `spin_glass` với các `seed` khác nhau (`1337`, `42`, `2024`). *Câu hỏi:* `Mz` và `Domain wall width` thay đổi ra sao khi có thêm vách miền và khi tăng `B`?

## 6. Hạn chế của mô hình

- Mô hình cổ điển 1D chỉ 56 spin, điều kiện biên hở (hai đầu chuỗi chỉ có một lân cận), không có tương tác lưỡng cực tầm xa hay nhiệt độ (không có trường nhiệt ngẫu nhiên động).
- Chỉ có dị hướng đơn trục dọc `z`; không hỗ trợ dị hướng dễ phẳng hay trục dễ nghiêng.
- Tích phân Euler tường minh + chuẩn hóa không bảo toàn năng lượng chính xác khi `α = 0`; `dt` bị kẹp ở `0.05`, số bước con tối đa 16 nên với `time_scale` lớn bước con thực tế có thể vượt `0.008` (tối đa `0.0125` khi `dt = 0.05`, `time_scale = 4`).
- Hình chiếu chỉ vẽ thành phần `(s_x, -s_z)`; thành phần `s_y` không biểu diễn bằng độ lệch mũi tên mà chỉ pha màu xanh lá, nên không quan sát trực tiếp đầy đủ góc pha 3D.
- Preset `antiferromagnetic` gán trực tiếp `exchange_j = -1.0` (ngoài miền thanh trượt `[0.0, 2.0]`); nếu kéo thanh trượt `exchange_j` sau đó, giá trị sẽ bị kẹp về `[0.0, 2.0]`.
