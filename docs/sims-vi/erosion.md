# Xói mòn địa hình thủy lực (Hydraulic Terrain Erosion)

- **Mã mô phỏng:** `erosion`
- **Danh mục:** Địa vật lý (Geophysics)
- **Bảng màu mặc định:** `copper`

---

## 1. Hiện tượng quan sát được trên màn hình

Từ một bản đồ độ cao fractal thủ tục (nhiễu value-noise fBm 5 octave), hàng nghìn giọt nước rơi ngẫu nhiên chảy xuống theo độ dốc cục bộ. Sau vài giây, địa hình xuất hiện các mạng khe rãnh, thung lũng và sông suối phân nhánh sắc nét:

- **Bào mòn đỉnh núi và sườn dốc:** các vùng cao bị hạ thấp, khoét thành rãnh sâu.
- **Bồi lắng ở chân dốc và thung lũng:** trầm tích lắng lại khi dòng chảy chậm hoặc đi lên, làm phẳng và mở rộng đáy thung lũng.
- **Vệt nước màu xanh:** nơi các giọt nước vừa chảy qua được tô xanh lam nhạt (`RGB ≈ 40, 140, 230`), tan dần theo thời gian.
- **Đổ bóng địa hình (hillshading):** độ sáng bề mặt biến thiên theo hướng dốc, tạo cảm giác nổi khối 3D.

---

## 2. Cơ chế vật lý và toán học

Mỗi giọt nước được mô phỏng như một hạt rời rạc chạy tối đa **48 bước** trên lưới độ cao `h(x, y)` (tối thiểu `64 × 64`):

1. **Phương trình dung tích trầm tích (theo META):**
   $$\text{capacity} = \max(-\Delta h \cdot v \cdot w,\ c_{\min})$$
   Trong code: $c_{\min} = 0.001$, hệ số nhân $4.0$: `capacity = max(-Δh · v · w · 4.0, 0.001)`.

2. **Quy tắc bào mòn và bồi lắng:**
   - Nếu trầm tích hiện có $s > \text{capacity}$ hoặc giọt đi lên dốc ($\Delta h > 0$), xảy ra **bồi lắng**:
     - Đi lên dốc: $\text{deposit} = \min(\Delta h, s)$.
     - Quá tải trầm tích: $\text{deposit} = \min((s - \text{capacity}) \cdot k_d, s)$.
   - Ngược lại, xảy ra **xói mòn**:
     $$\text{erode} = \min\bigl((\text{capacity} - s) \cdot k_e \cdot 0.5,\ -\Delta h\bigr)$$
   Một nửa lượng xói được trừ theo nội suy song tuyến tính (`bilinear_apply`) vào 4 ô lân cận tại vị trí hiện tại; độ cao luôn kẹp trong $[0, 4.0]$.

3. **Hướng chảy và quán tính:**
   - Gradient được tính bằng nội suy song tuyến tính trên 4 đỉnh ô lưới.
   - Hướng chảy cập nhật: $\vec{d} \leftarrow \vec{d}\cdot I - \nabla h\cdot(1-I)$ rồi chuẩn hóa về độ dài 1 (nếu $|\vec{d}| < 10^{-8}$ thì dừng).
   - Nếu bước tiếp theo vượt biên $[0, w-1)\times[0, h-1)$, giọt dừng lại.

4. **Vận tốc, lượng nước và bay hơi:**
   - Ban đầu $v = 1.0$, $w = 1.0$, $s = 0$.
   - Cập nhật vận tốc: $v \leftarrow \min\bigl(\sqrt{\max(v^2 + 4(-\Delta h), 0)},\ 8.0\bigr)$.
   - Bay hơi: $w \leftarrow w \cdot (1 - k_{\text{evap}})$; giọt dừng khi $w < 0.01$.
   - Trường hiển thị nước cục bộ nhận thêm $0.35w$ (kẹp $\le 1.0$), và suy giảm $\times 0.985$ mỗi bước mô phỏng.
   - Kết thúc vòng lặp, nếu còn trầm tích $s > 0$, một nửa ($0.5s$) được bồi lắng ngay tại vị trí giọt dừng.

5. **Tạo địa hình ban đầu:** nhiễu fBm 5 octave, quy mô `scale = 3.0 / min(w, h)`, nhân độ gồ ghề `rough = 0.5 + terrain_roughness`; độ cao khởi tạo kẹp $[0, 2.5]$.

---

## 3. Bảng điều khiển và cấu hình mẫu

### Tham số điều khiển

| Khóa | Tên hiển thị | Miền giá trị | Bước | Mặc định | Ý nghĩa |
|---|---|---|---|---|---|
| `droplets_per_frame` | Giọt nước mỗi khung hình | 1 – 256 | 1 | 96 | Số giọt rơi ngẫu nhiên mỗi bước |
| `erosion_rate` | Tốc độ xói mòn ($k_e$) | 0.05 – 1.0 | 0.01 | 0.35 | Tốc độ bào mòn đất theo dung tích trầm tích |
| `deposition_rate` | Tốc độ bồi tụ ($k_d$) | 0.05 – 1.0 | 0.01 | 0.25 | Tốc độ lắng trầm tích khi vượt dung tích |
| `evaporation` | Tốc độ bay hơi ($k_{\text{evap}}$) | 0.001 – 0.1 | 0.001 | 0.01 | Tỉ lệ nước mất đi mỗi bước của giọt |
| `inertia` | Quán tính dòng chảy ($I$) | 0.0 – 0.99 | 0.01 | 0.05 | Mức giữ hướng cũ; cao thì chảy thẳng hơn |
| `terrain_roughness` | Độ gồ ghề địa hình | 0.0 – 1.0 | 0.01 | 0.6 | Độ lởm chởm khi sinh địa hình (áp dụng khi reset/đổi seed) |
| `seed` | Hạt giống | 1 – 9999 | 1 | 1337 | Mã ngẫu nhiên sinh địa hình (đổi seed sẽ reset) |
| `reset` | Reset Terrain | nút nhấn | — | — | Khôi phục địa hình ban đầu và xóa chỉ số |

**Tương tác chuột:** nhấn giữ chuột trái tạo 6 giọt tại vị trí trỏ, mỗi bước khi giữ thêm 8 giọt nhiễu quanh con trỏ (±4 ô), di chuyển chuột tạo 3 giọt; cuộn chuột tăng/giảm `droplets_per_frame` thêm ±8.

### Cấu hình mẫu (Presets)

| ID | Tên tiếng Việt | Giọt/khung | $k_e$ | $k_d$ | Bay hơi | Quán tính | Gồ ghề | Đặc điểm địa hình |
|---|---|---|---|---|---|---|---|---|
| `alpine_peaks` | Đỉnh núi Alps | 96 | 0.35 | 0.25 | 0.01 | 0.05 | 0.60 | Sống núi gấp khúc (ridged fBm) cao và gồ ghề |
| `canyon_river` | Hẻm núi có sông | 128 | 0.45 | 0.20 | 0.008 | 0.02 | 0.45 | Lòng sông uốn khúc ở giữa, hai bên là sườn hẻm |
| `volcanic_island` | Đảo núi lửa | 104 | 0.35 | 0.30 | 0.012 | 0.08 | 0.50 | Nón núi lửa bán kính với miệng hõm tròn ở tâm |
| `sand_dunes` | Đồi cát | 48 | 0.15 | 0.50 | 0.02 | 0.25 | 0.35 | Các sống cát hình sin song song, bồi tụ mạnh |
| `badlands` | Đồi xói mòn Badlands | 128 | 0.50 | 0.15 | 0.006 | 0.01 | 0.55 | Cao nguyên bậc thang bị xói sâu thành mạng rãnh |

---

## 4. Chỉ số đo lường (Metrics)

| Chỉ số | Ý nghĩa và cách đọc |
|---|---|
| **Total Eroded** (chỉ số chính) | Tổng khối lượng độ cao đã bị bào mòn tích lũy; tăng liên tục khi có xói mòn, dùng để so sánh cường độ bào mòn giữa các preset |
| **Sediment in Transit** | Tổng trầm tích hiện đang lơ lửng trong các giọt (không âm); tăng khi xói mạnh, giảm khi trầm tích lắng xuống |
| **Mean Height** | Độ cao trung bình toàn bản đồ; giảm dần nếu lượng trầm tích bị mang ra biên nhiều hơn bồi lắng |
| **Max Height** | Độ cao đỉnh cao nhất; cho thấy tốc độ bào mòn đỉnh núi |
| **Roughness Variance** | Phương sai phân bố độ cao $\text{Var}(h)$; giảm khi bề mặt bị san phẳng, tăng khi bị khoét rãnh sâu |
| **Droplets** | Tổng số giọt nước đã phát sinh (tự động, chuột trái, kéo chuột) |
| **Steps** | Số bước mô phỏng (khung hình) đã thực hiện |

---

## 5. Thí nghiệm gợi ý

### Thí nghiệm 1 — Ảnh hưởng của quán tính dòng chảy
- **Thiết lập:** Chọn preset `sand_dunes` (hoặc `canyon_river`), chạy 200 bước với `inertia = 0.02`, sau đó nhấn **Reset Terrain** và chạy 200 bước với `inertia = 0.85` (có thể tăng `evaporation = 0.05` để giọt đi xa hơn).
- **Quan sát:** Với quán tính thấp, dòng chảy bám sát sườn dốc tức thời, rẽ ngoặt theo khe nhỏ; với quán tính cao, giọt giữ hướng cũ, cắt thẳng qua gò nhỏ thành rãnh dài và thẳng hơn.
- **Câu hỏi:** Tại sao quán tính cao thường tạo ít nhánh hơn nhưng mỗi rãnh lại sâu và dài hơn?

### Thí nghiệm 2 — Cân bằng xói mòn và bồi tụ trên Badlands
- **Thiết lập:** Chọn preset `badlands`. Lần 1 đặt `erosion_rate = 0.80`, `deposition_rate = 0.05`; Lần 2 (sau Reset) đặt `erosion_rate = 0.10`, `deposition_rate = 0.80`. Chạy cùng 300 bước.
- **Quan sát:** So sánh **Total Eroded**, **Sediment in Transit**, **Mean Height** và mức độ lấp đầy các thung lũng.
- **Câu hỏi:** Vì sao tổng độ cao trung bình có thể giảm ở cả hai trường hợp, dù lần 2 bồi tụ rất mạnh?

### Thí nghiệm 3 — Vẽ dòng nước thủ công trên Đảo núi lửa
- **Thiết lập:** Chọn preset `volcanic_island`, cuộn chuột tăng `droplets_per_frame` lên khoảng 200. Nhấn giữ chuột trái trên sườn nón núi lửa và kéo từ đỉnh xuống chân trong vài giây.
- **Quan sát:** Khe xói nhân tạo hình thành dọc đường kéo, vệt nước xanh tích tụ và lan dần; theo dõi **Droplets** và **Total Eroded** tăng nhanh đột ngột.
- **Câu hỏi:** Nếu giữ chuột ở miệng hõm trung tâm thay vì sườn ngoài thì hình thái xói khác gì?

---

## 6. Hạn chế của mô hình

- **Mô hình giọt rời rạc:** mỗi giọt chỉ chạy tối đa 48 bước và không tương tác với nhau; không có dòng chảy mặt liên tục, mực nước dâng hay thủy lực mạng sông.
- **Trường nước chỉ để hiển thị:** `water` chỉ tô màu xanh và suy giảm tuyến tính (`×0.985`/bước), không tác động lại lực xói mòn hay bồi tụ.
- **Biên mở:** giọt nước biến mất khi chạm biên, không tuần hoàn; không mô phỏng trầm tích rửa ra biển hoặc lắng đọng ngoài khung.
- **Bỏ qua cơ chế địa chất phức tạp:** không có phân loại hạt, sạt lở khối, xói ngược đầu nguồn, khe nứt đá gốc hay thảm thực vật.
- **Giới hạn số học:** độ cao bị kẹp trong $[0, 4.0]$ (khởi tạo trong $[0, 2.5]$); `terrain_roughness` chỉ ảnh hưởng lúc sinh địa hình ban đầu, không thay đổi trực tiếp trong khi chạy.
