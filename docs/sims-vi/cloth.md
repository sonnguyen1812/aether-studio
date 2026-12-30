# Vải lò xo – khối lượng (`cloth`)

**Chuyên mục:** Cơ học (Mechanics) · **Mô tả trong `META`:** *Mass-Spring Cloth — Verlet mass-spring cloth with structural, shear, and bend springs, wind turbulence, pressure inflation, tearing, floor/sphere/self collision, and pointer tools.*

---

## 1. Hiện tượng quan sát được

Trên màn hình là một tấm lưới vải gồm các nút khối lượng nối với nhau bằng ba loại lò xo:
- **Lò xo kết cấu** (ngang và dọc, màu be `PARCHMENT`, đậm nhất): giữ hình dạng và chiều dài cạnh ô lưới.
- **Lò xo cắt** (hai đường chéo trong mỗi ô, màu lam nhạt `CYAN`, mờ hơn): chống biến dạng trượt của ô lưới.
- **Lò xo uốn** (nối các nút cách nhau 2 ô theo hàng/cột, màu xanh lá nhạt `SAGE`, mờ nhất): tăng độ cứng chống gập khúc.

Các nút bị **ghim** hiển thị chấm tròn màu đồng (`COPPER`, bán kính 4 px). Khi tấm vải chịu lực, các sợi lò xo bị kéo giãn/nén và **đổi màu cảnh báo**: biến dạng tương đối vượt `0.18` chuyển sang đỏ gạch (`TERRA`); khi bật ngưỡng xé rách (`tear_strength > 0`) và biến dạng vượt `0.6 × tear_strength`, sợi chuyển sang màu đồng (`COPPER`) trước khi có thể đứt hẳn. Vải phấp phới dưới gió có nhiễu, có thể phồng lên khi áp suất dương, rách tơi khi chịu gió mạnh/con trỏ cắt, nảy và trượt trên sàn hoặc vướng vật cản hình cầu.

---

## 2. Cơ chế vật lý và toán học

Phương trình ghi trong `META`:

```text
x_{t+1} = 2x_t - x_{t-1} + a·Δt²;  F = -k(|p_j - p_i| - L₀) + P·n̂
```

- **Lưới và khởi tạo (`reset`):** lưới `cols × rows` nút (khối lượng chuẩn hóa bằng 1) trải trên hình chữ nhật rộng `0.62·W`, cao `0.60·H` (gốc tại `(0.19·W, 0.12·H)`). Mỗi lò xo lưu chiều dài nghỉ `L₀` bằng khoảng cách Euclid ban đầu giữa hai nút. Tùy `pin_mode` (chỉ đổi theo preset): `0` ghim 2 góc trên, `1` mép trái cách quãng (`r % 2 == 0` hoặc hàng cuối), `2` ghim 4 góc, `3` ghim cả hàng trên, `4` không ghim.
- **Bước thời gian (`step`):** `dt` được kẹp trong `[1e-4, 0.05] s`, chia thành `substeps = clamp(ceil(dt / 0.006), 1, 8)` bước con `h` để ổn định tích phân.
- **Tích phân Verlet (Position Verlet trong `substep`):**
  - Gia tốc cơ bản mỗi nút sống: `a_x = wind · (1 + gust)`, `a_y = g · 900` px/s² (trục `y` hướng xuống).
  - Nhiễu gió: `gust = (0.5·sin(2.1t) + 0.25·sin(5.3t)) · turbulence`, cộng thêm dao động pha theo cột `12·sin(3t + 0.35·(i % cols))·turbulence` vào `a_x`.
  - Áp suất (`pressure != 0`): lực hướng tâm từ khối tâm `(cx, cy)` với độ lớn `p_force = 4500·pressure`; áp suất dương đẩy nút ra xa (bơm phồng), áp suất âm hút vào trong.
  - Cập nhật với tắt dần `damp = 1 - damping`: `v = (x - px)·damp`, sau đó `x ← x + v + a·h²`.
- **Giải ràng buộc lò xo (PBD, lặp `iterations` lần):** với mỗi lò xo còn sống, chiều dài nghỉ hiệu dụng `L_eff = L₀ · clamp(1 + 0.10·pressure, 0.25, 2.5)`.
  - **Xé rách:** nếu `tear_strength > 0` và `|d - L_eff| / L_eff > tear_strength` thì lò xo bị đứt (`alive = false`).
  - **Chiếu vị trí:** `diff = (d - L_eff) / d`; hai đầu được dịch chuyển theo trọng số `w ∈ {0, 1}` (0 nếu ghim hoặc đã chết) với hệ số `stiff/2` (`stiff = clamp(stiffness, 0.05, 1.0)`), giúp lò xo hội tụ về `L_eff`.
- **Va chạm (`resolve_collisions`):**
  - *Sàn* (`floor_y = H − 28 px`): kẹp `y ≤ floor_y`, giảm vận tốc nảy còn 45% và giữ 12% vận tốc ngang (`px = x − (x − px)·0.88`).
  - *Vật cản cầu*: tâm `(0.5·W, 0.56·H)`, bán kính `max(24, 0.16·min(W, H))`; nút bên trong bị đẩy ra mặt cầu và giữ 30% vận tốc.
  - *Tự va chạm*: lưới không gian ô `18 px`; các cặp nút cùng ô, cách nhau hơn 2 ô lưới theo chỉ số `(c, r)` mà khoảng cách `< 8 px` bị đẩy tách ra mỗi bên một nửa `(8 − d)/2` (bỏ qua nút ghim).
- **Tương tác con trỏ:** kéo thả nút (`grab`), cắt lò xo trong bán kính 22 px (`cut` hoặc chuột phải, chớp màu `TERRA`), thổi gió bán kính 90 px (`gust`), bơm phồng bán kính 100 px với hệ số đẩy 2.2 (`inflate`); cuộn chuột chỉnh `wind` ±0.6 (chế độ thường) hoặc `pressure` ±0.15 (chế độ `inflate`).

---

## 3. Bảng điều khiển và cấu hình mẫu

### Bảng điều khiển (14 tham số)

| Khóa | Nhãn hiển thị | Miền giá trị (Bước) | Mặc định | Ý nghĩa |
|---|---|---|---|---|
| `cols` | Số cột | `4 – 32` (`1`) | `16` | Số cột nút lưới; thay đổi sẽ reset lưới |
| `rows` | Số hàng | `4 – 32` (`1`) | `12` | Số hàng nút lưới; thay đổi sẽ reset lưới |
| `stiffness` | Độ cứng lò xo | `0.05 – 1.0` (`0.01`) | `0.55` | Hệ số chiếu ràng buộc lò xo (`stiff/2` mỗi vòng) |
| `gravity` | Trọng lực g | `0 – 25 m/s²` (`0.1`) | `9.81` | Gia tốc trọng trường (`× 900` px/s² theo trục `y`) |
| `wind` | Gió | `-18 – 18` (`0.1`) | `0.0` | Gió nền dọc trục `x` (`+` sang phải, `−` sang trái) |
| `turbulence` | Nhiễu gió | `0 – 2.0` (`0.05`) | `0.5` | Biên độ nhiễu gió dao động theo thời gian và pha cột |
| `damping` | Tắt dần | `0 – 0.4` (`0.005`) | `0.03` | Tỉ lệ suy giảm vận tốc Verlet mỗi bước con (`1 − damping`) |
| `pressure` | Áp suất / Bơm phồng | `-1.5 – 3.0` (`0.05`) | `0.0` | Lực hướng tâm từ khối tâm và mở rộng `L₀` (`+10%` mỗi đơn vị) |
| `tear_strength` | Ngưỡng xé rách | `0 – 6.0` (`0.05`) | `0.0` | Ngưỡng biến dạng đứt lò xo (`0` = tắt; càng nhỏ càng dễ rách) |
| `iterations` | Số vòng giải ràng buộc | `1 – 12` (`1`) | `5` | Số vòng lặp PBD mỗi bước con |
| `floor` | Va chạm mặt sàn | bật/tắt | `false` | Bật sàn nằm ngang ở `H − 28 px` |
| `obstacle` | Vật cản hình cầu | bật/tắt | `false` | Bật chướng ngại hình tròn cố định ở giữa dưới |
| `self_collide` | Tự va chạm | bật/tắt | `false` | Đẩy tách cặp nút không kề trong cùng ô `18 px` khi `< 8 px` |
| `interaction` | Chế độ con trỏ | `grab` / `cut` / `gust` / `inflate` | `grab` | Chế độ tác động khi nhấn giữ chuột |

### Cấu hình mẫu (10 preset)

| ID | Tên tiếng Việt | Lưới | Stiff | g | Wind | Turb | Damp | Press | Tear | Iter | Ghim (`pin_mode`) | Va chạm |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| `hanging_curtain` | Rèm treo | 16×14 | 0.60 | 9.81 | 0.0 | 0.5 | 0.030 | 0.0 | 0.0 | 5 | 2 góc trên (`0`) | — |
| `flag_in_wind` | Cờ trong gió | 20×12 | 0.50 | 6.0 | 9.0 | 0.5 | 0.025 | 0.0 | 0.0 | 6 | Mép trái cách quãng (`1`) | — |
| `pinned_grid` | Lưới ghim góc | 16×12 | 0.70 | 9.81 | 2.5 | 0.5 | 0.050 | 0.0 | 0.0 | 6 | 4 góc (`2`) | — |
| `low_gravity` | Trọng lực thấp | 14×12 | 0.45 | 1.6 | 1.5 | 0.5 | 0.015 | 0.0 | 0.0 | 5 | 2 góc trên (`0`) | — |
| `stiff_sheet` | Tấm vải cứng | 18×14 | 0.95 | 12.0 | 4.0 | 0.5 | 0.080 | 0.0 | 2.2 | 10 | Cả hàng trên (`3`) | — |
| `flag_in_storm` | Cờ trong bão | 20×12 | 0.55 | 7.5 | 15.0 | 1.5 | 0.025 | 0.0 | 1.6 | 6 | Mép trái cách quãng (`1`) | — |
| `balloon_inflate` | Bơm phồng bóng bay | 18×14 | 0.70 | 0.4 | 0.0 | 0.2 | 0.060 | 1.6 | 0.0 | 6 | Không ghim (`4`) | — |
| `curtain_drop` | Rèm rơi | 18×14 | 0.55 | 12.0 | 0.8 | 0.4 | 0.020 | 0.0 | 0.0 | 5 | Không ghim (`4`) | Sàn |
| `net_catch` | Lưới hứng | 20×14 | 0.85 | 14.0 | 0.0 | 0.3 | 0.060 | 0.0 | 3.2 | 8 | 4 góc (`2`) | Sàn |
| `torn_strip` | Dải vải rách | 10×22 | 0.45 | 11.0 | 5.0 | 0.9 | 0.025 | 0.0 | 0.35 | 5 | Cả hàng trên (`3`) | — |

---

## 4. Chỉ số đo lường (`metrics`)

- **Kinetic E** (chỉ số chính `primary_metric`): tổng `Σ 0.5·(v_x² + v_y²)` trên các nút tự do còn sống (`v = (x − px)/dt`). Tăng vọt khi vải rơi/bật mạnh hoặc gió lớn; tiến về thấp khi `damping` lớn và tấm vải lắng xuống.
- **Max Speed** (`px/s`): tốc độ tức thời lớn nhất của một nút không ghim — dùng để phát hiện nút bị bắn văng khi lò xo đứt hoặc va chạm mạnh.
- **Nodes / Springs / Broken Springs:** tổng số nút; số lò xo còn sống / tổng số lò xo; số lò xo đã đứt (`Broken Springs = Springs tổng − còn sống`).
- **Strain Ratio:** biến dạng tương đối lớn nhất trên tất cả lò xo còn sống, tính theo `L_eff = L₀·rest_scale`; là thước đo mức căng cực đại của tấm vải (giá trị `> 0.18` tương ứng màu đỏ cảnh báo).
- **Center of Mass:** tọa độ `(x, y)` trung bình của mọi nút còn sống (kể cả nút ghim) — theo dõi xu hướng trôi và độ lệch tâm khi rách hoặc phồng.
- **Mean Depth** (`px`): độ sâu `y` trung bình của riêng các nút tự do (`alive && !pinned`); trục `y` hướng xuống nên càng tăng thì vải càng chùng xuống thấp (khi chạm sàn sẽ tiệm cận `H − 28 px`).
- **Wind / Pressure:** giá trị hiện tại của `wind` và `pressure` (hữu ích khi chỉnh nhanh bằng cuộn chuột).

---

## 5. Thí nghiệm gợi ý

1. **Bơm phồng dưới áp suất dương và âm**
   - Chọn preset `balloon_inflate`, quan sát lưới không ghim tự căng tròn thành đĩa phồng khi `pressure = 1.6` (`rest_scale ≈ 1.16`). Đổi con trỏ sang `inflate`, giữ chuột và cuộn chuột để tăng/giảm `pressure` theo bước `0.15`.
   - Kéo `pressure` về `-1.0` rồi bật `self_collide`: quan sát bán kính lưới co lại và các nút bị lực hướng tâm kéo cụm lại, sau đó bị đẩy tách khi cùng ô va chạm.
   - *Câu hỏi:* Tại sao ở `pressure` dương, `Strain Ratio` có thể giảm mặc dù vải phồng to hơn? (`L_eff` tăng `+10%` mỗi đơn vị áp suất.)

2. **Cờ trong bão và ngưỡng đứt lò xo**
   - Chọn preset `flag_in_storm` (`wind = 15`, `turbulence = 1.5`, `tear_strength = 1.6`). Hạ `tear_strength` xuống `0.4 – 0.8` và thử `iterations = 1` so với `iterations = 12`.
   - Quan sát các lò xo chuyển màu đồng (`COPPER`) rồi đỏ gạch (`TERRA`) trước khi `Broken Springs` tăng và mép vải bị xé toạc.
   - *Câu hỏi:* Với cùng `wind` và `tear_strength`, tăng `iterations` làm giảm `Strain Ratio` và ngăn rách như thế nào?

3. **Rèm rơi qua vật cản và tự va chạm**
   - Chọn preset `curtain_drop` (không ghim, `g = 12`, bật sàn). Bật thêm `obstacle` (cầu ở giữa dưới) và thử bật `self_collide`.
   - Theo dõi `Mean Depth`, `Strain Ratio`, `Kinetic E` và `Max Speed`: các nút chạm sàn dừng ở `y ≈ H − 28 px`, phần vải vướng cầu bị dâng lên và trượt sang hai bên.
   - *Câu hỏi:* Vì sao bật `obstacle` làm `Strain Ratio` và `Max Speed` tăng đột ngột ngay lúc vải đập vào đỉnh cầu?

---

## 6. Hạn chế của mô hình

- **Mô phỏng 2D phẳng:** các nút di chuyển trên mặt phẳng `(x, y)`; "áp suất" là lực hướng tâm từ khối tâm cộng co giãn `L₀`, không phải mô hình thể tích khí nén 3D hay pháp tuyến mặt thật.
- **Ràng buộc lặp PBD, không phải lò xo lực chính xác:** hiệu lực của `stiffness` phụ thuộc `iterations` và `substeps`, nên độ cứng hiệu quả thay đổi khi đổi bước thời gian.
- **Tự va chạm thô:** chỉ kiểm tra các cặp nút nằm **trong cùng ô lưới `18 px`**, bỏ qua cặp khác ô dù khoảng cách `< 8 px`; không xử lý ma sát giữa các lớp vải.
- **Gió và va chạm đơn giản hóa:** gió đồng nhất theo `x` kèm nhiễu sin, không có xoáy hay lực nâng theo góc nghiêng; va chạm sàn/cầu dùng hệ số phản xạ cố định (không có ma sát Coulomb, mọi nút cùng khối lượng `m = 1`).
- **Cấu hình lưới/ràng buộc cố định theo preset:** `pin_mode` không có control trực tiếp trên bảng điều khiển, chỉ thay đổi khi chọn preset.
