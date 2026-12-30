# Đống cát Abel (Abelian Sandpile)

- **Mã mô phỏng:** `sandpile` — **Phân loại:** Vật lý thống kê (Statistical)
- **Phương trình (META):** `z(x,y) ≥ 4 ⇒ z(x,y) −= 4, z(neighbors) += 1`
- **Bảng màu mặc định:** `copper`

## 1. Hiện tượng quan sát được trên màn hình

Mỗi ô trên lưới 2D lưu số hạt cát nguyên `z(x,y)`. Ban đầu lưới thường trống (hoặc được lấp sẵn tùy chế độ đặt lại); khi các hạt rơi xuống, ô nào chạm ngưỡng sẽ "đổ" và truyền hạt sang 4 ô kề cạnh (trái, phải, trên, dưới). Quá trình này lan truyền thành từng đợt lở cát và hội tụ về một trạng thái ổn định với mọi ô đều nhỏ hơn ngưỡng.

Trên màn hình, từ một nguồn điểm trung tâm sẽ dần mọc lên các mẫu hình đối xứng, có tính tự đồng dạng (fractal) với các vùng màu sáng/tối đan xen. Khi bật tô sáng đợt lở cát, các ô vừa đổ trong khung hình hiện tại được phủ màu cam đồng `(204, 108, 64)` hòa trộn 65% lên ảnh, giúp thấy rõ "sóng" hạt lan ra rồi tắt dần khi chạm biên hoặc tắt bên trong. Chuyển sang chế độ Số lần đổ, bức tranh hiển thị tần suất đổ theo thang log, làm nổi bật các đường mòn và nhánh lan truyền.

## 2. Cơ chế vật lý và toán học

**Quy luật đổ (toppling) và tính Abel.** Với ngưỡng `th` (mặc định 4), mỗi khi ô `idx = (x,y)` có `z ≥ th`, thuật toán giải phóng hàng loạt theo công thức trong `relax()`:

- `k = z / th` lượt đổ cùng lúc; ô giữ lại `z % th` hạt.
- Mỗi ô kề cạnh hợp lệ trong lưới nhận thêm `k` hạt; nếu đạt `≥ th` thì được đưa vào hàng đợi FIFO (`VecDeque`).
- Hạt vượt ra ngoài biên bị mất vào bể hấp thụ (`lost_grains += k` cho mỗi hướng ra biên). Nếu `th > 4`, mỗi lượt đổ còn ghi thêm `(th − 4) × k` hạt vào `lost_grains` để bảo toàn đại lượng `Grains Added = Σz + Lost to Sink`.
- Vì các toán tử đổ giao hoán với nhau, thứ tự xử lý trong hàng đợi không làm thay đổi trạng thái ổn định cuối cùng — đó là tính **Abel** của mô hình.

**Bước thời gian (`step`).** Mỗi khung hình tăng bộ đếm `frame` (bỏ qua 0 khi tràn số), rồi lặp `add_rate` lần: thêm 1 hạt vào ô nguồn (hoặc ô con trỏ nếu đang giữ chuột), gọi `relax()` ngay lập tức và ghi lại kích thước đợt lở (số lượt đổ) vào lịch sử 512 đợt gần nhất.

**Cách chọn ô nguồn (`source`):**
- `center`: cố định ô giữa lưới `(w/2, h/2)`.
- `random`: chọn ngẫu nhiên theo `rng` trên toàn lưới.
- `two`: xen kẽ giữa hai ô trên hàng giữa tại `x = w/3` (khi `grains_added` chẵn) và `x = 2w/3` (khi lẻ).
- `inverted`: chọn ngẫu nhiên đều theo diện tích trong đĩa bán kính `0.22 × min(w,h)` quanh tâm.

**Hiển thị (`render_field`).**
- `height`: trường màu là `z(x,y)` chuẩn hóa trên đoạn `[0, max(1, th − 1)]`.
- `topples`: trường màu là `ln(topples + 1) / ln(max_topples + 1)` trên `[0, 1]`.
- Ô có `recent_topple[i] == frame` được pha trộn 65% màu `(204, 108, 64)` khi bật `avalanche_highlight`.

**Tương tác chuột:** nhấn giữ chuột trái tại một ô thả ngay 4 hạt (mỗi hạt kèm `relax()`), kéo chuột sang ô mới thả thêm 1 hạt/ô; trong lúc giữ chuột, mọi hạt của `add_rate` đều dồn vào ô con trỏ thay vì nguồn tự động. Cuộn chuột tăng/giảm `add_rate` 2 đơn vị (cuộn xuống tăng, cuộn lên giảm), kẹp trong `[1, 64]`.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa control | Nhãn tiếng Việt | Kiểu | Miền / Tùy chọn | Mặc định | Ý nghĩa |
|---|---|---|---|---|---|
| `source` | Nguồn hạt | select | `center`, `random`, `two`, `inverted` | `center` | Vị trí thả hạt tự động mỗi bước |
| `add_rate` | Số hạt mỗi khung hình | range | `1.0 – 64.0` (bước 1) | `12.0` | Số hạt thả mỗi khung hình, mỗi hạt giải phóng ngay |
| `threshold` | Ngưỡng đổ | range | `4.0 – 8.0` (bước 1) | `4.0` | Số hạt tối thiểu để một ô bắt đầu đổ |
| `pattern_mode` | Chế độ hiển thị mẫu | select | `height`, `topples` | `height` | Hiển thị chiều cao hạt hay số lần đổ (thang log) |
| `seed` | Hạt giống | range | `1.0 – 9999.0` (bước 1) | `1337.0` | Khởi tạo lại bộ sinh ngẫu nhiên `Rng` cho `random`/`inverted`/`noise` |
| `reset_mode` | Chế độ đặt lại | select | `empty`, `noise`, `inverted` | `empty` | Trạng thái lưới khi `reset()` |
| `avalanche_highlight` | Tô sáng đợt lở cát | toggle | bật / tắt | `true` | Phủ màu cam lên các ô vừa đổ trong khung hình hiện tại |

**Ý nghĩa các chế độ đặt lại (`reset_mode`):**
- `empty`: lưới toàn 0.
- `noise`: mỗi ô nhận `th − 1` hạt với xác suất 68% và `th − 2` hạt với xác suất 32% (tạo hệ gần tới hạn, sẵn sàng lở hàng loạt).
- `inverted`: lấp đầy `th − 1` hạt ở mọi ô **ngoài** hình tròn bán kính `0.22 × min(w,h)` quanh tâm, để trống bên trong tạo "lỗ đảo ngược".

**Cấu hình mẫu (`PRESETS`):** mọi preset đều đặt `threshold = 4` và `avalanche_highlight = true`, sau đó gọi `reset()` (giữ nguyên `seed` hiện tại).

| Preset ID | Tên tiếng Việt | `source` | `reset_mode` | `add_rate` | `pattern_mode` | Mô tả |
|---|---|---|---|---|---|---|
| `central_point` | Điểm trung tâm | `center` | `empty` | 24 | `height` | Mặc định: thả liên tục tại tâm từ lưới trống để xem mẫu fractal cơ bản |
| `random_rain` | Mưa ngẫu nhiên | `random` | `empty` | 32 | `height` | Thả hạt ngẫu nhiên khắp lưới với tốc độ cao, tạo các cụm lở cục bộ |
| `two_sources` | Hai nguồn | `two` | `empty` | 24 | `topples` | Hai nguồn cách đều tâm, hiển thị vân giao thoa số lần đổ theo thang log |
| `inverted_hole` | Lỗ đảo ngược | `inverted` | `inverted` | 16 | `height` | Lưới lấp gần đầy quanh lỗ tròn giữa, hạt thả trong đĩa bán kính 0.22 để lấp lỗ |
| `avalanche` | Đợt lở cát | `center` | `noise` | 32 | `topples` | Lưới nhiễu gần tới hạn; một hạt tại tâm kích hoạt đợt lở lan rộng |

## 4. Chỉ số đo lường (Metrics)

| Chỉ số | Ý nghĩa | Cách đọc |
|---|---|---|
| `Source` | Nhãn nguồn hạt đang dùng | `Central Point`, `Random Rain`, `Two Sources`, `Inverted Ring` |
| `Grains Added` | Tổng hạt đã thêm vào hệ | Gồm cả hạt lấp sẵn khi `reset` (`noise`/`inverted`) lẫn hạt thả thêm |
| `Total Topples` | Tổng số lượt đổ tích lũy | Tăng theo mức độ hoạt động của đống cát |
| `Last Avalanche` | Số lượt đổ của đợt lở gần nhất | Cũng là chỉ số chính `Avalanche Size` (primary metric) |
| `Mean Avalanche` | Trung bình số lượt đổ của tối đa 512 đợt gần nhất | `0.0` nếu chưa có đợt nào; phản ánh mức hoạt động trung bình |
| `Lost to Sink` | Tổng hạt rơi ra biên (và phần tiêu hao khi `threshold > 4`) | Luôn thỏa `Grains Added = Σz + Lost to Sink` |

Khi `pattern_mode = topples`, độ sáng ô tỷ lệ với logarit của `topples + 1` chuẩn hóa theo ô đổ nhiều nhất, giúp so sánh các ô chênh nhau nhiều bậc độ lớn mà không bị bão hòa màu.

## 5. Thí nghiệm gợi ý

1. **Mẫu fractal và tính bất biến Abel (`central_point`):** chọn preset `central_point` (`source=center`, `add_rate=24`, `pattern_mode=height`), để chạy vài trăm khung hình. Quan sát các dải màu đối xứng bậc 4 quanh tâm. Thử đổi `seed` hoặc kéo chuột thả hạt lệch sang vùng khác rồi quay lại thả tâm: trạng thái ổn định cuối cùng có phụ thuộc thứ tự thả hạt không? (Gợi ý: không, theo tính Abel, miễn cùng số hạt rơi vào cùng ô và biên không bị chạm.)
2. **Độ nhạy của điểm tới hạn (`avalanche`):** chọn preset `avalanche` (`reset_mode=noise`, `pattern_mode=topples`, `add_rate=32`), quan sát `Last Avalanche` và `Mean Avalanche` khi thả hạt liên tục tại tâm. Sau đó giảm `add_rate` xuống 1–2 hoặc bật `avalanche_highlight`: đợt lở có xuất hiện theo cụm ngẫu nhiên với vài sự kiện rất lớn xen giữa nhiều đợt nhỏ không? Ghi lại vài giá trị `Last Avalanche` để thấy phân bố lệch rộng (dấu hiệu luật lũy thừa).
3. **Ngưỡng tổng quát và biên hấp thụ (`two_sources` và `threshold`):** chạy `two_sources` (`pattern_mode=topples`) rồi tăng `threshold` từ 4 lên 5–6. Quan sát vân số lần đổ thay đổi thế nào, đồng thời theo dõi `Lost to Sink` tăng nhanh khi ngưỡng lớn hơn 4. Câu hỏi: vì sao mỗi lượt đổ chỉ truyền 4 hạt trong khi ô mất `threshold` hạt, và phần chênh `threshold − 4` được tính vào đâu trong mô hình?

## 6. Hạn chế mô hình

- Chỉ mô phỏng mạng vuông 2D với 4 lân cận (von Neumann), không có láng giềng chéo hay lưới 3D.
- Không mô phỏng cơ học hạt rời liên tục (góc nghỉ, ma sát, trọng lực, vận tốc); đổ là quy tắc rời rạc tức thời theo ngưỡng nguyên `4–8`.
- Biên lưới là bể hấp thụ duy nhất; khi `threshold > 4`, lượng `threshold − 4` hạt mỗi lượt đổ được tính là mất vào bể (`Lost to Sink`) để giữ bảo toàn, không có cơ chế vật lý tương ứng.
- Kích thước lưới tối thiểu là `64×64` (`new`/`resize` kẹp `max(64)`); lịch sử đợt lở chỉ lưu tối đa 512 mục gần nhất nên `Mean Avalanche` không phải trung bình toàn cục.
- "Kích thước đợt lở" đo bằng tổng số lượt đổ trong một lần `relax()` sau mỗi hạt, không đo diện tích hay bán kính lan tỏa; thả nhiều hạt cùng khung hình được xử lý tuần tự từng hạt chứ không đồng thời.
