# Trọng lực N vật thể (N-Body Gravity)

Mô phỏng 2D hệ N thiên thể tương tác hấp dẫn Newton có làm mềm (softened gravity), dùng cây tứ phân Barnes-Hut cho hệ lớn và bước tích phân symplectic leapfrog (velocity Verlet). Danh mục: **Trọng lực** (`id: "nbody"`).

## 1. Hiện tượng quan sát được trên màn hình

- Các thiên thể (hạt sao màu theo bảng 6 màu) chuyển động dưới lực hút lẫn nhau, để lại **vệt quỹ đạo phát sáng** mờ dần theo thời gian.
- Tùy kịch bản, bạn thấy:
  - Hai đĩa thiên hà lao vào nhau, xuyên qua rồi bị kéo giãn tạo đuôi thủy triều và cầu nối sao.
  - Hệ sao trung tâm với các hành tinh quay theo quỹ đạo gần tròn kèm vệ tinh nhỏ.
  - Ba thiên thể khối lượng bằng nhau chạy lặp lại trên quỹ đạo **hình số 8** khép kín, giữ nguyên hình dạng.
  - Sao đôi ở giữa với đĩa hạt bao quanh, cụm sao co lại rồi giãn, hoặc ba vật thể lao vào nhau theo quỹ đạo hỗn loạn.
- Bật **Vectơ vận tốc** để thấy mũi tên màu xanh lam chỉ hướng và độ lớn vận tốc tức thời của từng vật. Có thể **kéo chuột** để dịch chuyển góc nhìn (pan) và **cuộn chuột** để thu phóng.

## 2. Cơ chế vật lý và toán học

Phương trình gia tốc trong `META` (mỗi vật chịu tổng lực hấp dẫn Newton đã làm mềm):

```
a_i = Σ_j G·m_j·(r_j − r_i) / (|r_j − r_i|² + ε²)^{3/2}
```

- **Làm mềm (softening ε)**: cộng `ε²` vào bình phương khoảng cách để tránh kỳ dị khi hai vật tiến sát nhau; lực và thế năng đều dùng cùng `ε`.
- **Tính lực**:
  - Khi `N ≤ 32`: cộng trực tiếp từng cặp `i < j` (O(N²)) và cập nhật đối xứng cho cả hai vật.
  - Khi `N > 32`: dựng **cây tứ phân Barnes-Hut** bao quanh toàn bộ vật (cạnh lớn nhất × 1.05, chia đến độ sâu tối đa 28 hoặc cạnh `< 1e-9`). Mỗi nút lưu tổng khối lượng và khối tâm. Khi duyệt cây cho vật `i`, nếu `w² < θ²·r²` (cạnh nút `w` nhỏ hơn `θ` lần khoảng cách tới khối tâm) thì gộp cả nút thành một khối lượng điểm tại khối tâm; ngược lại đệ quy xuống 4 nút con.
- **Tích phân leapfrog (kick–drift–kick)**: với bước hiệu dụng `Δt = dt × time_scale`:
  1. `v ← v + a·(Δt/2)`
  2. `x ← x + v·Δt`
  3. Tính lại gia tốc `a`
  4. `v ← v + a·(Δt/2)`
  Nhờ cấu trúc symplectic, năng lượng hệ dao động nhỏ quanh giá trị ban đầu thay vì trôi tuyến tính.
- **Chẩn đoán** (`update_diagnostics`) chạy mỗi **6 bước** và khi reset: tính động năng `K = ½Σm|v|²`, thế năng `U = −Σ_{i<j} G·m_i·m_j / √(|r_i−r_j|² + ε²)` (chính xác O(N²)), tổng năng lượng `E = K + U`, khối tâm và tổng động lượng.

## 3. Bảng điều khiển và cấu hình mẫu

### Khóa điều khiển

| Khóa | Nhãn | Kiểu | Miền giá trị (bước) | Mặc định | Ghi chú |
|---|---|---|---|---|---|
| `preset` | Kịch bản | select | 8 kịch bản | `galaxy_collision` | Đổi kịch bản sẽ reset hệ |
| `count` | Số thiên thể | range | 3 – 600 (1) | 260 | Đổi sẽ reset hệ |
| `gravity` | Hằng số hấp dẫn G | range | 0.1 – 5.0 (0.05) | 1.0 | Tác động trực tiếp |
| `softening` | Làm mềm ε | range | 0.01 – 2.0 (0.01) | 0.25 | Tác động trực tiếp |
| `theta` | Góc mở Barnes-Hut θ | range | 0.1 – 1.2 (0.05) | 0.55 | Chỉ dùng khi N > 32 |
| `dt` | Bước thời gian | range | 0.001 – 0.04 (0.001) | 0.008 | Bước cơ sở trước `time_scale` |
| `time_scale` | Tốc độ | range | 0.1 – 4.0 (0.1) | 1.0 | Nhân vào `dt` mỗi bước |
| `trail_length` | Độ dài vệt quỹ đạo | range | 0 – 160 (5) | 45 | Số điểm vệt mỗi vật; 0 = tắt |
| `show_vectors` | Vectơ vận tốc | toggle | bật/tắt | `false` | Vẽ mũi tên vận tốc |
| `seed` | Hạt giống | range | 1 – 9999 (1) | 1337 | Đổi sẽ reset hệ |
| `zoom` | Thu phóng | range | 0.4 – 3.0 (0.05) | 1.0 | Cuộn chuột chỉnh thêm (0.85–3.0) |

### Cấu hình mẫu (preset)

Chọn preset sẽ đặt lại `count`, `softening`, `dt`, `trail_length` như bảng dưới rồi reset hệ (các tham số khác giữ nguyên):

| ID | Tên | `count` | `ε` | `dt` | `trail` | Mô tả cấu hình ban đầu |
|---|---|---|---|---|---|---|
| `galaxy_collision` | Va chạm thiên hà | 260 | 0.25 | 0.008 | 45 | Hai đĩa sao lệch tâm quanh lõi khối lượng 600, quay ngược chiều, tiến vào nhau từ (±140, ±35) rồi trừ động lượng tổng về 0 |
| `solar_system` | Hệ mặt trời | 60 | 0.15 | 0.008 | 80 | Mặt trời khối lượng 2400, các hành tinh vòng tròn bán kính 32+24i (m 1–5) và vệ tinh nhỏ (m 0.05) |
| `figure_eight` | Ba vật hình số 8 | 3 | 0.1 | 0.004 | 140 | 3 vật khối lượng 1.0 theo điều kiện đầu kinh điển của quỹ đạo hình số 8 (scale 80) |
| `binary_planets` | Đĩa hành tinh sao đôi | 180 | 0.2 | 0.008 | 40 | Sao đôi m1=900, m2=700 cách nhau 70 quay tròn; đĩa hạt nhẹ bán kính 120–330 |
| `cluster` | Sụp cụm sao | 220 | 0.4 | 0.008 | 30 | Cụm hạt ngẫu nhiên bán kính tới 230, khối lượng 0.5–3.0, vận tốc ban đầu nhỏ (±6) |
| `plummer_cluster` | Cụm Plummer | 240 | 0.3 | 0.008 | 35 | Mẫu bán kính Plummer `a = 80` (chặn 360), vận tốc vòng kèm thành phần hướng tâm nhỏ |
| `galactic_merger` | Sáp nhập thiên hà | 240 | 0.25 | 0.008 | 45 | Hai đĩa lõi 420 và 380 từ (±120, ±25) chuyển động ngang ngược chiều, bán kính đĩa tới 128 |
| `three_body_chaos` | Ba vật hỗn loạn | 3 | 0.1 | 0.004 | 140 | 3 vật khối lượng 120, 85, 55 tại các vị trí/vận tốc không đối xứng gây tương tác hỗn loạn |

## 4. Chỉ số đo lường (metrics)

| Chỉ số | Ý nghĩa và cách đọc |
|---|---|
| `Bodies` | Số thiên thể hiện có trong hệ. |
| `Kinetic E` | Động năng `K = ½Σm(vx² + vy²)`, hiển thị dạng khoa học. |
| `Potential E` | Thế năng hấp dẫn `U` (giá trị âm với hệ liên kết). |
| `Total E` | Tổng cơ năng `E = K + U`. Với hệ kín không va chạm vật lý, `E` phải gần như không đổi. |
| `Energy Drift` | Độ trôi tương đối `(E − E₀)/|E₀| × 100%` (cũng là chỉ số chính). Gần 0% là tích phân tốt; tăng nhanh cảnh báo `dt` quá lớn hoặc `θ`/`ε` quá thô. |
| `Virial Ratio` | `2K/|U|`. Với hệ tự hấp dẫn cân bằng virial, giá trị xấp xỉ `1`; lớn hơn 1 là hệ có xu hướng giãn/không liên kết, nhỏ hơn 1 là đang co lại. |
| `COM Drift` | Khoảng cách khối tâm dịch chuyển so với lúc khởi tạo. Lý tưởng bằng 0 (hệ cô lập). |
| `Momentum` | Độ lớn tổng động lượng `|Σ m·v|`. Với hệ cô lập phải bảo toàn (gần 0 nếu được khử ban đầu). |
| `Steps` | Số bước leapfrog đã thực hiện kể từ lần reset gần nhất. |

Lưu ý: các chỉ số năng lượng được cập nhật mỗi 6 bước, nên khi thay đổi `G`/`ε` hoặc bước nhanh, giá trị hiển thị có độ trễ ngắn.

## 5. Thí nghiệm gợi ý

1. **Kiểm chứng bảo toàn năng lượng và ảnh hưởng của bước thời gian**
   - Chọn `figure_eight` (hoặc `solar_system`), bật `trail_length` lớn (140) để quan sát quỹ đạo khép kín.
   - Lần lượt thử `dt = 0.004`, `0.016`, `0.04` và theo dõi `Energy Drift` cùng `Total E`.
   - Câu hỏi: Bước `dt` lớn gây trôi năng lượng nhanh thế nào, và từ ngưỡng nào quỹ đạo hình số 8 bị vỡ?

2. **Đánh đổi tốc độ – chính xác của Barnes-Hut**
   - Chọn `cluster` hoặc `galactic_merger` (`count = 240`), giữ `dt = 0.008`, `ε = 0.25`.
   - So sánh `theta = 0.1`, `0.55`, `1.2`: quan sát mức ổn định của `Energy Drift`, `Virial Ratio` và hình dạng cụm.
   - Câu hỏi: Tăng `θ` làm giảm số tương tác cần duyệt nhưng khiến năng lượng trôi và lực ước lượng kém chính xác hơn ra sao?

3. **Từ quỹ đạo trật tự đến hỗn loạn**
   - Chọn `three_body_chaos`, bật `show_vectors`, đặt `trail_length = 160`, `dt = 0.004`, rồi chạy với `seed = 1337` và một `seed` khác.
   - Sau đó thử `galaxy_collision` với `seed = 1337` so với `seed = 42` để so sánh cấu trúc đuôi thủy triều.
   - Câu hỏi: Chỉ thay đổi điều kiện đầu nhỏ (hoặc hạt giống) ảnh hưởng thế nào đến quỹ đạo dài hạn của hệ 3 vật và cấu trúc vụ va chạm?

## 6. Hạn chế của mô hình

- **Chỉ 2D**: vị trí và vận tốc nằm trên mặt phẳng `(x, y)`, không mô phỏng động lực học 3D hay quỹ đạo nghiêng.
- **Không có va chạm/sáp nhập**: các vật là hạt điểm có làm mềm `ε`; khi tiến sát chúng xuyên qua nhau thay vì va chạm, hấp thụ khối lượng hay bức xạ năng lượng.
- **Làm mềm cố định**: `ε` lớn làm lực yếu đi ở khoảng cách nhỏ, `ε` quá nhỏ với `dt` lớn dễ gây sai số tích phân hoặc vật bay thoát.
- **Xấp xỉ Barnes-Hut**: lực không còn đối xứng từng cặp nên bảo toàn động lượng/năng lượng kém chính xác hơn cộng trực tiếp; `θ` càng lớn càng xấp xỉ thô.
- **Bước thời gian cố định**: không có bước thích ứng theo khoảng cách; vùng tương tác gần đòi hỏi `dt` nhỏ. Chẩn đoán năng lượng O(N²) chỉ cập nhật mỗi 6 bước và không bao gồm các hiệu ứng ngoài mô hình (thuyết tương đối, lực cản, ngoại lực).
