# Cát rơi tự động ô bào (Falling Sand Automaton)

- **Mã mô phỏng:** `falling_sand`
- **Danh mục:** Hệ phức hợp (Complex Systems)
- **Phương trình hiển thị trong META:** `x(t+1) = F(x(t), neighbors); sand/water/oil settle downward, fire/steam rise`
- **Bảng màu mặc định:** `copper` (trường vẽ dùng bảng màu cố định riêng cho từng vật liệu, không phụ thuộc colormap)

## 1. Hiện tượng quan sát được trên màn hình

Một hộp cát vật liệu 2D gồm 8 loại ô: Trống, Cát, Nước, Tường/Đá, Dầu, Lửa, Hơi nước và Cây cối. Cát rơi xuống và tích thành đống nón có mái dốc khoảng 45°; nước chảy loang nhanh trên mặt phẳng còn dầu loang ngắn hơn và nổi lên trên nước vì nước chìm xuyên qua dầu. Khi lửa gặp dầu hoặc cây, nó lây lan ngọn lửa rồi cháy dần đến khi tắt thành ô trống; nếu lửa chạm nước, lửa tắt và bốc hơi thành hơi nước xám nhạt bay lên theo chiều gió rồi ngưng tụ lại thành giọt nước. Cây cối mọc rất chậm sang các ô nước lân cận, còn tường/đá đứng yên làm khung chứa.

Màu sắc có nhiễu hạt nhẹ (±8 theo hàm băm ô lưới): cát vàng, nước xanh lam, dầu nâu sẫm, hơi nước xanh xám nhạt, cây xanh lá. Màu lửa chuyển từ cam vàng sáng khi còn nhiều thời gian sống (`life ≥ 12`) sang đỏ sẫm khi sắp tàn. Giữ chuột trái để vẽ vật liệu đang chọn, giữ chuột phải để xóa về ô trống, cuộn chuột để tăng/giảm bán kính cọ (1–20 ô).

## 2. Cơ chế vật lý / toán học theo code

Mô hình là tự động ô bào 2 chiều trên lưới rời rạc, kích thước lưới logic tối đa `140 × 100` ô (`scale = max(1, ceil(max(w, h) / 140))`, kẹp `gw ∈ [32, 140]`, `gh ∈ [32, 100]`). Mỗi lần gọi `step()` bỏ qua `dt` thực và chạy `subs = clamp(round(steps_per_frame · time_scale), 1, 8)` bước con (`substep`). Mỗi bước con xóa mảng `moved`, chia làm hai lượt quét và đảo chiều quét ngang theo tính chẵn lẻ của bước để giảm thiên lệch trái/phải:

- **Lượt 1 (dưới lên trên, `y` giảm dần):** xử lý Cát, Nước, Dầu. Mỗi ô chỉ được dịch chuyển hoặc hoán đổi một lần trong bước con (`moved[from] = moved[to] = true`).
  - **Cát:** chỉ rơi nếu `gravity_pass()` đúng (`gravity ≤ 0` luôn sai; `gravity ≥ 1` luôn đúng; ngược lại đúng với xác suất `gravity`). Ưu tiên rơi thẳng xuống `(x, y+1)`, nếu bị chặn thì thử chéo xuống trái/phải theo thứ tự ngẫu nhiên. Cát chỉ đi vào ô Trống, Nước, Dầu hoặc Hơi nước nên chìm qua chất lỏng và hơi.
  - **Nước và Dầu:** rơi thẳng, rồi chéo xuống trái/phải; nếu vẫn kẹt thì loang ngang tối đa `spread = 4` ô (Nước) hoặc `spread = 2` ô (Dầu), thử hai hướng ngẫu nhiên và dịch tới ô xa nhất có thể trong một lần quét. Nước đi vào được Trống, Dầu, Hơi nước (không vào Cát); Dầu chỉ đi vào Trống và Hơi nước (không vào Nước). Khi `wind > 0,25` hướng loang ưu tiên sang phải (`+1`), khi `wind < −0,25` ưu tiên sang trái (`−1`). Lưu ý: chất lỏng không bị chặn bởi tham số `gravity`.
- **Lượt 2 (trên xuống dưới, `y` tăng dần):** xử lý Lửa, Hơi nước, Cây.
  - **Lửa:** kiểm tra 4 ô kề trực giao. Mỗi ô Dầu kề bén thành Lửa với xác suất `0,28 · temperature` (thời gian sống `clamp(round(10 · temperature), 3, 30)`); ô Cây kề bén với xác suất `0,22 · temperature` (sống `clamp(round(6 · temperature), 2, 20)`). Nếu có ô Nước kề, ô lửa biến thành Hơi nước (`life = 50`) và ô nước kề bốc hơi thành Hơi nước (`life = 60`) với xác suất `0,6 · temperature`. Nếu không gặp nước, `life` giảm 1 mỗi bước con và ô biến thành Trống khi `life ≤ 1`.
  - **Hơi nước:** khi `life ≤ 1` thì ngưng tụ thành Nước; ngược lại `life` giảm 1 và bay lên ô Trống theo thứ tự ưu tiên: chéo trên theo chiều gió (`wind_dx = ±1` nếu `|wind| > 0,15`), thẳng lên, chéo trên ngược gió, rồi mới sang ngang ngẫu nhiên. Hơi nước chỉ đi vào ô Trống.
  - **Cây:** mỗi bước con, với xác suất `0,004 · temperature`, chọn ngẫu nhiên 1 trong 4 hướng kề; nếu ô đó là Nước thì biến ô nước thành Cây. Cây không tự dịch chuyển và không chết đói.

## 3. Bảng điều khiển và cấu hình mẫu

### Bảng điều khiển

| Khóa | Nhãn (VI) | Ý nghĩa | Miền giá trị | Mặc định |
|---|---|---|---|---|
| `material` | Vật liệu | Vật liệu được vẽ bằng chuột trái (`sand`, `water`, `wall`, `oil`, `fire`, `steam`, `plant`, `empty`) | 8 lựa chọn | `sand` |
| `brush_radius` | Bán kính cọ vẽ | Bán kính hình tròn cọ vẽ trên lưới logic (ô) | 1–20 (bước 1) | 5 |
| `gravity` | Trọng lực | Xác suất rơi mỗi bước con của Cát (`≤ 0` không rơi, `≥ 1` luôn rơi) | 0,0–2,0 (bước 0,1) | 1,0 |
| `steps_per_frame` | Bước mô phỏng mỗi khung hình | Số bước con cơ bản mỗi khung hình (nhân với `time_scale`) | 1–4 (bước 1) | 2 |
| `wind` | Gió | Thiên lệch ngang cho chất lỏng (`±0,25`) và hơi nước (`±0,15`) | −1,0–1,0 (bước 0,05) | 0,0 |
| `temperature` | Nhiệt độ / Thời gian cháy | Hệ số nhân tốc độ bén lửa, thời gian sống của lửa, xác suất bốc hơi và tốc độ mọc cây | 0,2–2,0 (bước 0,1) | 1,0 |
| `time_scale` | Tốc độ thời gian | Hệ số nhân số bước con (`subs` bị kẹp tối đa 8) | 0,25–4,0 (bước 0,25) | 1,0 |
| `seed` | Hạt giống | Hạt giống bộ sinh số giả ngẫu nhiên SplitMix64 (đặt lại trạng thái RNG) | 1–9999 (bước 1) | 1337 |
| `clear` | Xóa lưới (nút) | Xóa sạch toàn bộ ô và đưa `Active Cells` về 0 | nút bấm | — |

### Cấu hình mẫu (presets)

| ID | Tên (VI) | Cách khởi tạo |
|---|---|---|
| `hourglass` | Đồng hồ cát | Hai vách chéo có cổ hẹp ở giữa và đáy chứa; đổ đầy cát ở buồng trên (x 18–82%, y 8–44%); cũng là mặc định khi khởi tạo/reset |
| `waterfall` | Thác nước | Biên tường trái/phải/đáy, bệ đỡ và trụ tường bên trái; hai bể nước trên trái và trên phải, máng tường nghiêng ở giữa phía dưới |
| `terrarium` | Bể tiểu cảnh | Đáy cát lượn sóng `14%·gh + 3·sin(0,17x)`, bể nước giữa hai bờ tường nghiêng, 7 thân cây cao thấp khác nhau, hồ dầu bên phải |
| `volcano` | Núi lửa | Hai sườn núi tường dày 4 nghiêng về miệng núi lửa giữa khung, dầu trong miệng núi, lớp lửa châm ngòi phía trên, hai hồ nước dưới chân trái/phải |
| `oil_fire` | Dầu và lửa | Biên tường, lớp dầu nằm trên lớp nước ở đáy (y 76–95%), hai đám lửa phía trên bên trái/giữa và cụm cây bên phải |
| `sandbox` | Hộp cát tự do | Vách ngăn giữa, đống cát bên trái, bể nước bên phải, hồ dầu giữa dưới và cụm cây phía trên trung tâm |

## 4. Chỉ số đo lường và cách đọc

- **Sand, Water, Fire, Steam:** số ô hiện có của từng loại vật liệu trên lưới; theo dõi cân bằng khối lượng (ví dụ cát và nước chỉ bảo toàn khi không tương tác hóa học, còn lửa/nước biến đổi qua lại với hơi nước).
- **Active Cells (chỉ số chính):** số cập nhật/dịch chuyển/hoán đổi xảy ra trong **bước con cuối cùng** của khung hình hiện tại (`active_cells` được ghi đè ở mỗi `substep`, không cộng dồn qua các bước con). Giá trị lớn nghĩa là lưới đang chuyển động mạnh hoặc cháy lan rộng; về gần 0 khi hệ đã lắng đọng.
- **Steps:** tổng số bước con đã chạy từ lúc bắt đầu (`steps += subs` mỗi khung hình), dùng để đo tiến trình thời gian mô phỏng.
- **Mean Fill:** tỷ lệ phần trăm ô không trống trên toàn lưới (`filled / (gw·gh) · 100%`), cho biết mức lấp đầy chung của hộp cát.

## 5. Thí nghiệm gợi ý

1. **Kiểm chứng trọng lực hóa rắn:** chọn preset `hourglass`, đặt `steps_per_frame = 1`, `time_scale = 1,0`, rồi lần lượt đặt `gravity = 0,0`, `0,3`, `1,0`, `2,0`. Quan sát tốc độ tụt của dòng cát qua cổ đồng hồ và biến đổi của `Active Cells`, `Sand`, `Steps`. *Câu hỏi:* Vì sao kết quả ở `gravity = 1,0` và `2,0` giống hệt nhau, và khi `gravity = 0,0` thì chỉ riêng cát đứng yên còn nước/dầu vẫn chảy?
2. **Tương tác lửa – nước – hơi và ảnh hưởng của `temperature`:** chọn preset `oil_fire`, chạy ở `temperature = 0,5` rồi reset và chạy lại ở `temperature = 2,0`. Quan sát tốc độ lan lửa sang lớp dầu và cụm cây, lượng `Steam` sinh ra khi lửa gặp lớp nước bên dưới, sau đó theo dõi `Water` tăng lại khi hơi nước ngưng tụ. *Câu hỏi:* Ở `temperature = 2,0` quá trình ngưng tụ có kịp xảy ra trước khi hơi nước bay hết ra khỏi biên trên không?
3. **Gió và dòng chảy chất lỏng:** chọn preset `waterfall` (hoặc `terrarium`), đặt `wind = 0,0`, quan sát dòng nước rơi; sau đó tăng dần `wind` lên `0,3`, `0,6`, `1,0` rồi đảo dấu `−1,0`. Kết hợp vẽ thêm dầu bằng chuột trái (bán kính 5) vào bể nước và châm lửa phía trên. *Câu hỏi:* Ngưỡng `|wind| > 0,25` làm đổi hướng loang của nước/dầu thế nào so với ngưỡng `|wind| > 0,15` tác động lên đường bay của hơi nước?

## 6. Hạn chế mô hình

- Lưới logic bị giới hạn tối đa `140 × 100` ô và mỗi khung hình kẹp tối đa `8` bước con, nên không mô phỏng được chuyển động hạt mịn hay miền không gian lớn; `dt` thực tế không được sử dụng.
- Mô hình rời rạc thuần túy theo ô lưới, không có vận tốc/quán tính, áp suất chất lỏng hay bảo toàn năng lượng: `gravity` chỉ là xác suất rơi của Cát (và bị bão hòa ở `1,0`), còn nước/dầu/hơi luôn dịch chuyển tối đa một lần mỗi bước con bất kể trọng lực.
- Lửa chỉ lan qua 4 hàng xóm trực giao và không phụ thuộc hướng gió; nhiệt độ chỉ là hệ số nhân xác suất chứ không có trường nhiệt khuếch tán. Cây mọc với xác suất cố định `0,004 · temperature` cho mỗi ô cây mỗi bước con, không cần ánh sáng hay chất dinh dưỡng.
- `render_field` bỏ qua tham số colormap và dùng bảng màu cố định theo từng phần tử; vẽ đè lên lưới sẽ ghi đè trực tiếp ô vật liệu mà không tạo hiệu ứng bắn hạt hay xung lực.
