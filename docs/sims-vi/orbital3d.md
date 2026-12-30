# Cơ học quỹ đạo 3D (`orbital3d`)

Phòng thí nghiệm hệ N thiên thể tương tác hấp dẫn Newton trong không gian 3D, dùng camera phối cảnh, bộ tích phân leapfrog đối xứng và vệt quỹ đạo 3D chiếu lên màn hình. Thuộc danh mục **Hấp dẫn** (`Gravity`), colormap mặc định `copper`.

## 1. Hiện tượng quan sát được trên màn hình

- **Khung 3D và tham chiếu**: 3 trục tọa độ tham chiếu (`x`, `y`, `z`, mỗi trục dài 300 đơn vị sau tỉ lệ) và 2 vòng tròn tham chiếu: một vòng bán kính 110 nằm ngang, một vòng bán kính 80 nghiêng 1.1 rad.
- **Thiên thể và quầng sáng**: mỗi thiên thể là một hình tròn tô màu (từ bảng 8 màu), độ sáng thay đổi theo độ sâu `z` sau khi quay camera. Thiên thể có khối lượng lớn nhất được vẽ thêm 3 lớp quầng sáng (halo) nhấp nháy nhẹ theo `sin(2·time)`.
- **Vệt quỹ đạo 3D**: nối các vị trí liên tiếp của từng thiên thể, mờ dần về đầu cũ (`alpha` từ ~0.05 đến ~0.5 về phía mới).
- **Tương tác camera**: kéo chuột để xoay `yaw`/`pitch`, cuộn chuột để thu phóng; bật `auto_rotate` thì góc nhìn tự quay đều quanh trục đứng. Tùy kịch bản, bạn thấy quỹ đạo gần tròn đồng phẳng (Hệ Mặt Trời), hai sao lớn quay quanh khối tâm chung cùng vành đai thiên thể nhỏ (Sao đôi), ba thiên thể truy đuổi trên một đường số 8 nằm nghiêng (Hình số 8 3D), hai đám tiểu hành tinh tụ tại ±60° trước/sau hành tinh lớn (Trojan L4/L5), hoặc nhiều mặt phẳng quỹ đạo nghiêng đa dạng (Hành tinh nghiêng).

## 2. Cơ chế vật lý và toán học

Phương trình gia tốc trong `META`:

$$a_i = \sum_{j \ne i} \frac{G\,m_j\,(r_j - r_i)}{\left(|r_j - r_i|^2 + \varepsilon^2\right)^{3/2}}$$

- **Lực hấp dẫn Newton có làm mềm Plummer (`ε`)**: với mỗi cặp `i < j`, code tính `d = r_j - r_i`, `r² = |d|² + ε²`, `f = G / (r²)^{3/2}`, rồi cộng `m_j·f·d` vào `a_i` và trừ `m_i·f·d` vào `a_j` (độ phức tạp `O(N²)`). `ε` tránh kỳ dị khi hai thiên thể tiến sát nhau.
- **Tích phân leapfrog đối xứng (kick–drift–kick)**: mỗi bước dùng bước thời gian hiệu dụng `h = dt × time_scale`, `half = 0.5·h`:
  1. Kick nửa bước: `v_i += a_i · half`.
  2. Drift toàn bước: `r_i += v_i · h`.
  3. Tính lại toàn bộ gia tốc `a_i`.
  4. Kick nửa bước: `v_i += a_i · half`, đồng thời lưu `r_i` vào vệt (tối đa `trail_length` điểm).
  - Sau đó `time += h`, `step_count += 1`; cứ mỗi 4 bước mới tính lại năng lượng và độ trôi.
- **Năng lượng bảo toàn**: động năng `KE = Σ ½ m_i |v_i|²`, thế năng `PE = -Σ_{i<j} G m_i m_j / sqrt(|r_i - r_j|² + ε²)`, tổng năng lượng `E = KE + PE`. Độ trôi tương đối: `drift_pct = (E - E_0) / |E_0| × 100%`.
- **Vận tốc quỹ đạo tròn khởi tạo** (`add_orbit`): `v = sqrt(G (M + m) / r)` trên mặt phẳng nghiêng góc `incl` và pha `phase`.
- **Chiếu phối cảnh và sắp xếp độ sâu**: tọa độ nhân tỉ lệ `k = 1/150`, chiếu với `proj_scale = max(min(w, h)·0.5·zoom, 1.0)`. Các thiên thể được quay theo `(yaw, pitch)` rồi sắp xếp từ xa đến gần theo `z` để vẽ chồng đúng thứ tự.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Nhãn | Kiểu | Miền giá trị | Mặc định | Ghi chú |
|---|---|---|---|---|---|
| `preset` | Kịch bản | select | 5 kịch bản bên dưới | `solar_system_3d` | Đổi kịch bản sẽ `reset` |
| `count` | Số hành tinh / thiên thể | range | 3.0 – 120.0 (bước 1.0) | 8 | Đổi sẽ `reset`; mỗi preset có ngưỡng kẹp riêng |
| `gravity` | Hằng số hấp dẫn G | range | 0.1 – 5.0 (bước 0.05) | 1.0 | Đổi sẽ `reset` |
| `softening` | Độ làm mềm ε | range | 0.0 – 5.0 (bước 0.05) | 0.5 | Áp dụng ngay |
| `dt` | Bước thời gian | range | 0.0005 – 0.02 (bước 0.0005) | 0.003 | Bước cơ bản; `h = dt·time_scale` |
| `time_scale` | Tốc độ mô phỏng | range | 0.1 – 4.0 (bước 0.1) | 1.0 | Nhân vào `h` |
| `trail_length` | Độ dài vệt quỹ đạo | range | 0.0 – 300.0 (bước 10.0) | 120 | 0 sẽ xóa vệt |
| `yaw` | Góc xoay camera (Yaw) | range | -3.1416 – 3.1416 (bước 0.02) | 0.6 | rad |
| `pitch` | Góc ngẩng camera (Pitch) | range | -1.4 – 1.4 (bước 0.02) | 0.45 | rad |
| `zoom` | Thu phóng camera | range | 0.25 – 5.0 (bước 0.05) | 1.0 | Hệ số phóng đại |
| `auto_rotate` | Tự động xoay | toggle | bật/tắt | bật | `yaw += 0.22·dt_frame` |

**Cấu hình mẫu (presets):**

1. `solar_system_3d` — **Hệ Mặt Trời 3D**: Mặt Trời khối lượng 1000 ở tâm; `count` (kẹp 4–14) hành tinh bán kính `r = 30 + 14i`, nghiêng nhẹ `0.04 + 0.025i` rad, khối lượng 0.4–2.8. Tham số đặt: `count=8`, `softening=0.5`, `dt=0.003`, `trail_length=120`.
2. `binary_stars` — **Sao đôi**: hai sao `m1=420`, `m2=340` cách nhau 60, quay quanh khối tâm chung với mặt phẳng nghiêng 0.5 rad; thêm tối đa `min(count-2, 24)` thiên thể nhỏ (`m=0.2`) ở bán kính ~95–240. Tham số đặt: `count=14`, `softening=0.4`, `dt=0.002`, `trail_length=140`.
3. `figure_eight_3d` — **Quỹ đạo hình số 8 3D**: ba vật khối lượng bằng nhau (1.0) theo nghiệm choreography Chenciner–Montgomery (scale 50, nghiêng 0.35 rad). Tham số đặt: `count=3`, `gravity=1.0`, `softening=0.05`, `dt=0.002`, `trail_length=220`.
4. `trojan_asteroids` — **Tiểu hành tinh Trojan L4/L5**: Mặt Trời `1000` và hành tinh `20` tại `r=85` (nghiêng 0.12 rad); `count` (kẹp 8–120) tiểu hành tinh `m=1e-4` chia đều vào hai cụm L4 (`+60°`) và L5 (`-60°`), lệch góc ±0.22 rad, bán kính ±6%, cao độ `z ± 4`. Tham số đặt: `count=48`, `softening=0.4`, `dt=0.004`, `trail_length=120`.
5. `inclined_planets` — **Các hành tinh nghiêng quỹ đạo**: Mặt Trời `1000` và `count` (kẹp 3–14) hành tinh `r = 28 + 13i`, độ nghiêng `incl = 0.15 + |sin(0.55i)|·0.85` rad, khối lượng 0.5–3.5. Tham số đặt: `count=7`, `softening=0.5`, `dt=0.003`, `trail_length=160`.

## 4. Chỉ số đo lường và cách đọc

- **Bodies**: số thiên thể hiện có trong hệ (tổng sau khi tạo theo kịch bản).
- **Total Energy**: tổng năng lượng `E = KE + PE` định dạng khoa học (`%.4e`). Vì `PE < 0`, hệ liên kết thường có `E < 0`.
- **Energy Drift** (chỉ số chính `Energy Drift %`): phần trăm lệch `E` so với năng lượng ban đầu `E_0`. Giá trị gần `0%` (biến thiên nhỏ, không xu hướng tăng) chứng tỏ bước thời gian đủ nhỏ và tích phân leapfrog đang bảo toàn tốt; trôi tăng dần báo hiệu sai số tích phân hoặc quỹ đạo bắt đầu phân kỳ. Lưu ý chỉ số chỉ cập nhật mỗi 4 bước.
- **Camera Yaw / Camera Pitch**: góc xoay ngang và ngẩng dọc hiện tại (rad), dùng để đối chiếu góc quan sát 3D.
- **Steps**: số bước tích phân đã chạy kể từ lần `reset` gần nhất.

## 5. Thí nghiệm gợi ý

1. **Kiểm chứng bảo toàn năng lượng của leapfrog**: chọn `solar_system_3d`, tắt `auto_rotate`, đặt `softening = 0.0`, `time_scale = 1.0`. Chạy vài nghìn bước với `dt = 0.0005`, ghi nhận `Energy Drift`; sau đó tăng `dt = 0.02` và `time_scale = 4.0`. *Quan sát*: độ trôi năng lượng tăng mạnh và quỹ đạo bắt đầu méo/văng ra khi bước hiệu dụng `h` quá lớn. *Câu hỏi*: tại sao bộ tích phân đối xứng vẫn ổn định ở `dt` nhỏ nhưng mất ổn định khi `dt` tăng?
2. **Bầy tiểu hành tinh Trojan tại L4/L5**: chọn `trojan_asteroids`, bật `auto_rotate`, đặt `trail_length = 220`. *Quan sát*: hai cụm màu xanh lá (L4) và tím (L5) giữ vị trí lệch ±60° so với hành tinh và dao động nhẹ quanh điểm cân bằng. Thử tăng `dt` lên 0.015–0.02 hoặc thay đổi `count` lên 120 để xem độ ổn định của bầy và `Energy Drift`. *Câu hỏi*: vì sao khối lượng tiểu hành tinh rất nhỏ (`1e-4`) lại giúp chúng bám ổn định quanh L4/L5 trong thời gian dài?
3. **Quỹ đạo hình số 8 3D và tính nhạy cảm hỗn độn**: chọn `figure_eight_3d`, kéo `pitch`/`yaw` để thấy rõ mặt phẳng nghiêng 0.35 rad, đặt `trail_length = 300`. Chạy ở mặc định (`dt = 0.002`, `softening = 0.05`) rồi thử tăng `dt = 0.01`, `time_scale = 4.0` hoặc tăng `softening = 0.5`. *Quan sát*: ở điều kiện mặc định đường số 8 lặp lại đẹp; khi bước quá lớn hoặc làm mềm quá mạnh, đối xứng vỡ vụn và các vật tách nhau. *Câu hỏi*: nghiệm hình số 8 cần độ chính xác ban đầu và bước tích phân chặt đến mức nào?

## 6. Hạn chế mô hình

- **Không có thang đo vật lý thực**: `G = 1`, tọa độ cỡ 30–150, khối lượng cỡ 1–1000; kết quả mang tính chuẩn hóa tỉ lệ, không tương ứng trực tiếp SI.
- **Lực hấp dẫn Newton thuần + làm mềm Plummer**: bỏ qua hiệu ứng tương đối rộng (tiến động cận nhật, sóng hấp dẫn), không mô phỏng va chạm, hợp nhất, lực cản hay hiệu ứng thủy triều; bán kính chỉ dùng để vẽ.
- **Bước thời gian cố định**: `h = dt × time_scale` không thích ứng theo khoảng cách gần; tăng `time_scale` tương đương tăng bước thời gian vật lý, có thể làm trôi năng lượng nhanh.
- **Hiển thị xấp xỉ**: thứ tự che khuất dùng sắp xếp theo độ sâu `z` sau phép quay (painter's algorithm), không có bóng che hay nguồn sáng chiếu từ Mặt Trời; `auto_rotate` dùng `dt` khung hình nên độc lập với `time_scale`.
