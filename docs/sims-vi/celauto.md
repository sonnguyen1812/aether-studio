# Vườn tự động ô bào (Cellular Automata Zoo)

- **Mã mô phỏng:** `celauto`
- **Danh mục:** Hệ phức hợp (Complex Systems)
- **Phương trình hiển thị trong META:** `s(t+1) = F(N(s(t), r), s(t))`
- **Bảng màu mặc định:** `copper` (trong `render_field`, màu ô được tô riêng theo từng luật)

## 1. Hiện tượng quan sát được trên màn hình

Một lưới điểm ảnh 2D gồm `140 × 100 = 14.000` ô chuyển động đồng loạt qua từng thế hệ. Tùy luật được chọn, màn hình hiển thị những cấu trúc khác nhau:

- **Conway Life / HighLife:** các ô sống màu xanh ngọc (`[90, 240, 170]`) trên nền tối `[8, 12, 18]`, xuất hiện từ môi trường hỗn loạn những mẫu bất động, dao động tuần hoàn, tàu lượn (glider) trượt chéo hoặc súng tàu lượn bắn đều đặn.
- **Brian's Brain:** ba trạng thái — ô phát màu xanh lam (`[70, 220, 255]`), ô nghỉ màu đỏ cam (`[255, 90, 60]`), tạo các sóng lan tỏa rồi tan rã.
- **Rule 110:** tự động 1D cuộn xuống dưới từng hàng (hàng mới sinh nằm ở `y = 0`), ô sống màu vàng nhạt (`[250, 225, 120]`), để lại lịch sử các tam giác, dải tuần hoàn và hạt di chuyển.
- **Wireworld:** dây dẫn màu đồng (`[170, 140, 70]`), đầu electron màu vàng sáng (`[255, 220, 90]`), đuôi electron màu xanh lam (`[70, 120, 190]`).
- **Kiến Langton (Langton's Ant):** ô sống màu trắng xám (`[235, 235, 245]`); con kiến lật trạng thái ô rồi rẽ 90° và bò tiếp, ban đầu đi lang thang hỗn loạn trước khi có thể tạo “đường cao tốc” lặp lại.

Kéo chuột trái trên lưới để vẽ các ô sống (`1`); cuộn chuột chỉnh tốc độ thêm/bớt `0,5 bước/s`. Khi `wrap` bật, biên lưới nối vòng (hình xuyến); khi tắt, ô vượt biên được coi là chết (hoặc kiến bị kẹp ở mép).

## 2. Cơ chế vật lý / toán học theo code

Mô hình thực hiện đồng bộ hóa rời rạc theo phương trình `s(t+1) = F(N(s(t), r), s(t))`: trạng thái mỗi ô ở thế hệ kế tiếp là hàm `F` của trạng thái hiện tại `s(t)` và lân cận `N(s(t), r)` trong bán kính `r = 1` (8 ô xung quanh cho luật 2D; 2 ô trái/phải cho Rule 110).

- **Tích lũy bước (bộ đếm tốc độ):** `dt` được kẹp trong `[0; 0,1]` giây (mặc định `1/60` nếu không hợp lệ). Mỗi khung hình cộng `acc += speed · dt`, thực thi `steps = min(floor(acc), 32)` bước `step_once()` rồi trừ lại phần lẻ khỏi `acc`.
- **Lân cận và biên (`count_neighbors`):** với luật 2D, quét 8 ô trong `dx, dy ∈ [-1, 1]` (bỏ tâm); nếu `wrap = true` lấy modulo `(140, 100)`, ngược lại bỏ qua ô ngoài biên.
- **Conway Life:** ô sống (`1`) sống sót nếu có 2 hoặc 3 láng giềng sống; ô chết sinh ra nếu đúng 3 láng giềng sống (`B3/S23`).
- **HighLife:** giống Life nhưng ô chết còn sinh ra khi có đúng 6 láng giềng sống (`B36/S23`).
- **Brian's Brain:** 3 trạng thái — ô phát (`1`) luôn chuyển sang nghỉ (`2`), ô nghỉ (`2`) luôn về chết (`0`), ô chết (`0`) bật thành `1` nếu đếm đúng 2 láng giềng đang ở trạng thái `1`.
- **Rule 110:** luật 1D 8 bit (`110 = 0b01101110`); mỗi ô hàng `0` mới tính từ bộ ba `(trái, giữa, phải)` theo chỉ số `(l << 2) | (c << 1) | r`, sau đó toàn bộ lưới dịch xuống 1 hàng (`grid[gw..]` chép từ `grid[..(gh-1)·gw]`). Nếu `wrap = false`, hai mép hàng 0 nhận bit `0`.
- **Wireworld:** 4 trạng thái — đầu electron (`2`) → đuôi (`3`), đuôi (`3`) → dây dẫn (`1`), dây dẫn (`1`) → đầu (`2`) nếu có 1 hoặc 2 láng giềng là đầu electron, còn lại giữ nguyên; ô trống (`0`) luôn là `0`.
- **Kiến Langton:** một bước thực hiện trên 1 ô — nếu ô `0` thì ghi `1` và rẽ phải (`dir + 1 mod 4`), nếu ô `≠ 0` thì ghi `0` và rẽ trái (`dir + 3 mod 4`); sau đó di chuyển 1 ô theo hướng mới (`0: lên, 1: phải, 2: xuống, 3: trái`), cuộn vòng nếu `wrap` hoặc kẹp `[0, 139] × [0, 99]` nếu tắt.
- **Cọ vẽ (`paint`):** ánh xạ tọa độ con trỏ về ô lưới, tô hình tròn bán kính `r = clamp(floor(cell_size / 2), 0, 6)` ô với giá trị `1`.
- **Khởi tạo (`reset`):** RNG xorshift64* hạt giống `seed ^ 0x9E3779B97F4A7C15`. Life/HighLife gieo mỗi ô sống với xác suất `density`; Brian's Brain dùng `0,4 · density`; Rule 110 chỉ gieo hàng 0 với xác suất `max(density, 0,35)`; Wireworld đặt dây dẫn với xác suất `density + 0,3` trên các hàng `y = 4, 12, 20, …, 92`; Kiến Langton xóa lưới và đặt kiến tại tâm `(70, 50)`, hướng lên.

## 3. Bảng điều khiển và cấu hình mẫu

### Bảng điều khiển

| Khóa | Nhãn (VI) | Ý nghĩa | Miền giá trị | Mặc định |
|---|---|---|---|---|
| `rule` | Luật tự động | Chọn luật (`life`, `highlife`, `brians`, `rule110`, `wireworld`, `ant`); đổi luật sẽ gọi `reset()` | 6 lựa chọn | `life` |
| `cell_size` | Kích thước ô | Chỉ dùng để tính bán kính cọ vẽ `clamp(floor(cell_size/2), 0, 6)` ô (không đổi lưới 140×100) | 1–12 px (bước 1) | 4 px |
| `speed` | Tốc độ | Tốc độ thế hệ mô phỏng (nhận thêm alias `time_scale`; cuộn chuột ±0,5) | 0,5–60 bước/s (bước 0,5) | 12 bước/s |
| `density` | Mật độ ban đầu | Xác suất gieo ô ban đầu, chỉ áp dụng khi `reset()` | 0,02–0,9 (bước 0,01) | 0,28 |
| `seed` | Hạt giống | Hạt giống RNG cho `reset()` | 1–9999 (bước 1) | 1337 |
| `wrap` | Biên tuần hoàn | Bật nối vòng biên (hình xuyến); tắt dùng biên chết / kẹp biên | bật / tắt | bật |
| `clear` | Xóa lưới | Nút bấm: xóa mọi ô, đặt `generation = 0`, `activity = 0` | nút bấm | — |
| `step` | Bước 1 thế hệ | Nút bấm: chạy một lần `step_once()` | nút bấm | — |

### Cấu hình mẫu (presets)

| ID | Tên (VI) | Thiết lập luật | Cách khởi tạo |
|---|---|---|---|
| `glider_gun` | Súng tàu lượn Gosper | `life` | Xóa lưới, đóng dấu mẫu `GUN` (9×36) ở giữa lưới |
| `pulsar` | Mạch dao động Pulsar | `life` | Xóa lưới, đóng dấu mẫu `PULSAR` (13×13) ở giữa lưới |
| `soup` | Môi trường ngẫu nhiên (Soup) | `life` | Gọi `reset()` với `density` và `seed` hiện tại |
| `diode` | Đi-ốt Wireworld | `wireworld` | Xóa lưới, đóng dấu mẫu `DIODE` (5×24, toàn dây dẫn trạng thái `1`) ở giữa lưới |
| `ether` | Nền Ether luật 110 | `rule110` | Xóa lưới, điền hàng 0 lặp chu kỳ 14 bit `00010011011111` (10 lần) |

## 4. Chỉ số đo lường và cách đọc

- **Live Cells (chỉ số chính):** số ô “sống” theo từng luật — Life/HighLife/Ant đếm ô có giá trị `1`; Brian's Brain chỉ đếm ô đang phát (`1`, không tính ô nghỉ `2`); Rule 110 chỉ đếm ô `1` ở hàng mới nhất `y = 0`; Wireworld đếm ô `>= 2` (tổng đầu + đuôi electron).
- **Generation:** số thế hệ đã chạy kể từ lần `clear`/`reset` gần nhất; tăng 1 sau mỗi `step_once()`.
- **Rule:** nhãn luật hiện hành (`Conway Life`, `HighLife`, `Brian's Brain`, `Rule 110`, `Wireworld`, `Langton's Ant`).
- **Activity:** tỉ lệ phần trăm ô đổi giá trị ở bước vừa rồi, `changed / 14.000 × 100%`. Với Langton's Ant `changed = 1` cố định nên Activity luôn hiển thị `0.0%`; với Rule 110 chỉ tính hàng mới nên tối đa `1.0%`.
- **Entropy:** entropy Shannon (bit) trên 4 trạng thái `0..3` của toàn lưới, `H = −Σ p_i log₂ p_i ∈ [0; 2]` bit. Luật nhị phân (Life, HighLife, Rule 110, Ant) có trần `1,0 bit`; luật nhiều trạng thái (Brian's Brain, Wireworld) có trần `2,0 bit`. Entropy gần `0` nghĩa là lưới đơn điệu/gần như toàn chết hoặc toàn sống; tăng dần thể hiện cấu trúc phân bố đa dạng hơn.

## 5. Thí nghiệm gợi ý

1. **Súng tàu lượn Gosper và biên tuần hoàn:** chọn preset `glider_gun`, đặt `speed = 12`, `wrap = bật`. Quan sát các tàu lượn phát ra đều đặn bay chéo xuống phải, `Live Cells` tăng theo bậc thang và `Activity` nhấp nhô theo chu kỳ phát. Sau đó tắt `wrap` và quan sát tàu lượn biến mất khi chạm mép phải/dưới. *Câu hỏi:* Chu kỳ phát tàu lượn là bao nhiêu thế hệ, và khi tắt `wrap` thì vì sao `Live Cells` ngừng tăng sau một thời gian?
2. **Dao động Pulsar và nhiễu loạn cục bộ:** chọn preset `pulsar`, `speed = 6`, `wrap = bật`. Ghi lại `Live Cells`, `Activity`, `Entropy` qua vài thế hệ để thấy mẫu lặp lại theo chu kỳ 3 thế hệ với 48 ô sống. Kéo chuột trái vẽ 1–2 ô ngay cạnh mẫu để phá đối xứng, quan sát mẫu có thể vỡ thành mảnh vụn hoặc sinh tàu lượn. *Câu hỏi:* Vì sao `Live Cells` đứng yên nhưng `Activity` vẫn dao động, và một nhiễu nhỏ đủ làm sụp cấu trúc tuần hoàn không?
3. **Nền Ether Rule 110 và khiếm khuyết:** chọn preset `ether` (`rule = rule110`), `speed = 12–30`, `wrap = bật`. Quan sát nền 14 bit cuộn xuống dưới từng hàng; `Live Cells` chỉ đếm hàng trên cùng, còn `Entropy` tăng dần khi các hàng cũ đông cứng lại. Kéo chuột trái vẽ vài ô vào hàng gần đỉnh để tạo khiếm khuyết, thử bật/tắt `wrap`. *Câu hỏi:* Khiếm khuyết lan sang trái hay sang phải ở mỗi thế hệ, và vì sao `wrap` chỉ ảnh hưởng hàng mới sinh ở `y = 0`?

## 6. Hạn chế mô hình

- Kích thước lưới cố định `140 × 100` ô; `cell_size` không thay đổi cỡ ô hiển thị mà chỉ đổi bán kính cọ vẽ, còn `render_field` bỏ qua bảng màu mặc định `copper` để dùng màu riêng theo từng luật.
- Trong code hiện tại, Wireworld chưa có nguồn sinh trạng thái `2` (đầu electron): `reset()`, preset `diode` và thao tác vẽ chuột đều chỉ ghi trạng thái `1` (dây dẫn), nên mạch Wireworld sẽ đứng yên nếu không có đầu electron ban đầu.
- `density` và `seed` không tự khởi tạo lại khi kéo thanh trượt; chúng chỉ có hiệu lực sau `reset()` (hoặc khi chọn lại `rule`/preset `soup`). Nút `clear` cũng không đặt lại vị trí/hướng của kiến Langton hay RNG.
- Mỗi khung hình chạy tối đa `32` bước con (`dt` kẹp `[0; 0,1]`), nên ở tốc độ cao `activity` chỉ phản ánh bước con cuối cùng; với Langton's Ant và Rule 110, thang `Activity` theo toàn lưới `14.000` ô nên gần như luôn hiển thị `0.0%` hoặc rất nhỏ.
