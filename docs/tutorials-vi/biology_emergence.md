# Sinh học & Tự tổ chức: Từ nấm nhầy đến đàn chim và mẫu hình Turing

## 1. Giới thiệu & mục tiêu học tập

Trong tự nhiên, vô số hệ thống không hề có "tổng chỉ huy" trung tâm nhưng vẫn tạo ra trật tự tinh xảo: mạch mạng của nấm nhầy *Physarum polycephalum*, đàn chim bay lượn đồng bộ, hoa văn da báo hay vân vằn vện trên vỏ ốc, nhánh tuyết sáu cánh và đám cháy lan theo địa hình. Hiện tượng đó gọi là **tự tổ chức (self-organization)** — trật tự vĩ mô nảy sinh từ những quy tắc tương tác **cục bộ** đơn giản giữa các phần tử.

Sau khi hoàn thành bài thực hành này, anh sẽ:
- Hiểu cơ chế **hóa hướng động (chemotaxis)**, phản hồi dương trên vết hóa chất và mạng dẫn truyền thích nghi của nấm nhầy.
- Phân tích **chuyển pha trật tự** trong mô hình bầy đàn Boids (Reynolds) qua chỉ số `Order φ`.
- Nắm nguyên lý **bất ổn định Turing** và truyền sóng kích thích (Reaction-Diffusion, Belousov–Zhabotinsky).
- Quan sát quá trình tự tổ chức trên lưới trong tăng trưởng tinh thể, lan truyền đám cháy/dịch bệnh, máy tự động tế bào và hộp cát vật chất.

## 2. Chuẩn bị & giao diện tiếng Việt

- **Mở ứng dụng:** Khởi chạy bản web/wasm của Aether Studio trên trình duyệt (không cần cài đặt phụ thuộc ngoài).
- **Chọn mô phỏng:** Từ danh mục (Biology, Emergence, Patterns, Chemistry, Complex Systems), chọn mô phỏng theo mã như `slime_mold`, `boids`, `turing`, `reaction`, `bz_reaction`, `crystal_growth`, `wildfire`, `epidemic`, `celauto`, `falling_sand`, `physarum`.
- **Thanh điều khiển & Preset:** Chọn nhanh kịch bản mẫu ở hàng nút preset (tên preset hiển thị song ngữ / tiếng Anh chuẩn theo mã), kéo thanh trượt để tinh chỉnh tham số, dùng nút Phát/Tạm dừng/Đặt lại và phím cách/chuột tương tác trên canvas.
- **Panel Hiện tượng & Giải thích:** Hiển thị phương trình toán học cốt lõi, mô tả hiện tượng, bảng chỉ số đo lường trực tiếp (metrics) và gợi ý quan sát để anh đối chiếu giữa thao tác và kết quả.
- **Tương tác chuột chuẩn:** Chuột trái thường thêm tác nhân/thức ăn/kích thích hoặc đặt mầm; chuột phải thường tạo chất xua đuổi/rào cản/ngắt cách ly (xem từng bài). Cuộn chuột đôi khi điều chỉnh bán kính cọ hoặc hướng gió.

## 3. Các bài hướng dẫn từng bước

### Bài 1: Hóa hướng động & mạng tối ưu — Nấm nhầy (`slime_mold` và `physarum`)

1. **Chọn mô phỏng & preset:** Mở `slime_mold` và chọn preset `foraging_network` (3 đốm thức ăn, 3500 tác nhân phát ra từ tâm). Sau đó thử chuyển sang `chemotaxis` (có dải xua đuổi thẳng đứng ở giữa).
2. **Điều chỉnh tham số:** Ở `foraging_network`, giữ `sensor_angle_deg = 22.5`, `sensor_offset = 9.0`, `turn_angle_deg = 45.0`. Lần lượt tăng `decay` (Trail Decay) từ `0.04` lên `0.12` và hạ `diffusion` (Trail Diffusion) từ `0.35` xuống `0.05`. Dùng chuột trái kéo thêm thức ăn ở góc xa, chuột phải vẽ dải chất xua đuổi.
3. **Quan sát hiện tượng:** Các tác nhân để lại vệt pheromone sáng dần, tự nối thành mạng mạch tới 3 đốm thức ăn. Theo dõi `Trail Mass`, `Food Reached` và `Active Veins` trong panel Hiện tượng & Giải thích.
4. **Giải thích cơ chế:** Mỗi tác nhân cảm biến 3 hướng (trước, trái, phải) theo công thức `S = trail·(1 + 2·food) − 3·repel·(1 − 0.9h)` và rẽ về phía vệt mạnh hơn. Phản hồi dương khiến đường nào có nhiều tác nhân đi qua thì vệt càng dày, còn `decay` làm mờ các nhánh thừa.
5. **Mở rộng nâng cao:** Thử preset `maze` (mạng thích nghi Tero–Nakagaki trên lưới 48×32: `flow_gamma = 1.8`, `mortality = 0.35`; thử `flow_gamma = 2.3`, `mortality = 0.6` để thấy `Path Length` tiến sát đường ngắn nhất) và `shuttle` (dòng chảy con thoi Kuramoto 16×12, theo dõi `Flow Reversal` đổi dấu và `Sync Order`). Hoặc mở `physarum` với preset `aggregation` (`agent_count = 5000`, `deposit_amount = 1.4`, `decay_rate = 0.025`) và `swirl` để thấy sự tụ đám và xoáy vòng; theo dõi `Heading Entropy` giảm khi hướng di chuyển đồng nhất.
6. **Câu hỏi gợi mở:** Khi tăng `decay` quá mức, vì sao các mạch nối tới thức ăn xa dễ bị đứt trước khi kịp ổn định? Tại sao `chemotaxis` cần vượt dải xua đuổi ở giữa mới đến được các đốm thức ăn phía sau?

### Bài 2: Đàn chim Boids & chuyển pha đồng hướng (`boids`)

1. **Chọn mô phỏng & preset:** Mở `boids`, chọn `murmuration` (300 boid; `separation = 1.4`, `alignment = 1.5`, `cohesion = 1.0`, `vision_radius = 75 px`).
2. **Điều chỉnh tham số:** Đặt `separation = 0`, `cohesion = 0`, `vision_radius = 140`, `count = 200`. Quan sát `Order φ` lúc đầu thấp (< 0.35) rồi tăng `alignment` từ `0` lên `2.0`. Sau đó nạp lại `swarm` (`separation = 1.8`, `cohesion = 1.6`, `vision_radius = 55`) và `split` (`separation = 1.8`, `cohesion = 0.25`) để so sánh.
3. **Quan sát hiện tượng:** Với chỉ lực đồng hướng mạnh và tầm nhìn rộng, đàn hỗn loạn nhanh chóng khóa thành luồng bay đồng nhất (`Order φ → 1`). Ở `swarm` bầy co cụm dày đặc; ở `split` hai nhóm tách hẳn nhau. Đổi preset `predator` (điểm đẩy sẵn ở tâm) rồi kéo chuột trái/phải quét qua đàn và cuộn chuột đổi cường độ.
4. **Giải thích cơ chế:** Mỗi boid chỉ nhìn các láng giềng trong `vision_radius`, kết hợp ba lực: **tách đàn** (`separation`, bán kính `max(0.45·vision_radius, 12 px)`), **đồng hướng** (`alignment`) và **kết tụ** (`cohesion`). `Order φ = |Σ v̂_i| / N` đo mức đồng bộ hướng toàn đàn; `Avg Neighbors` cho biết mật độ láng giềng cục bộ.
5. **Câu hỏi gợi mở:** Ngưỡng `alignment` nào giúp đàn chuyển pha từ hỗn loạn sang đồng hướng, và vì sao tăng `vision_radius` làm hạ ngưỡng đó? Khi tăng `separation` lên `2.8` và giảm `cohesion` về `0.5`, bầy chuyển thành nhiều nhóm tách rời như thế nào?

### Bài 3: Mẫu hình Turing & sóng kích thích (`turing`, `reaction`, `bz_reaction`)

1. **Chọn mô phỏng & preset:** Mở `turing` (Gierer–Meinhardt) và chạy lần lượt các preset `spots` (`feed_rate = 0.08`, `decay_rate = 0.03`, `diff_a = 0.08`, `diff_h = 0.8`, `saturation = 0.05`), `stripes` (`diff_a = 0.05`, `diff_h = 0.85`, `saturation = 0.0`), `labyrinth` và `self_rep`.
2. **Điều chỉnh tham số:** Trên `spots`, thử giảm tỷ số khuếch tán `diff_h / diff_a` (ví dụ tăng `diff_a` lên `0.25` hoặc giảm `diff_h` về `0.35`) và quan sát `Dominant Wavelength`, `Pattern Contrast`. Dùng chuột trái rải chất hoạt hóa `a`, chuột phải rải chất ức chế `h`.
3. **Quan sát hiện tượng:** Từ trạng thái gần đồng nhất kèm nhiễu nhỏ, hệ tự phá vỡ đối xứng thành đốm tròn đều, vằn song song, mê lộ uốn khúc hoặc chấm trắng đảo ngược (`holes`). Nếu khuếch tán ức chế không đủ nhanh hơn hoạt hóa, mẫu hình sụp đổ về đồng nhất.
4. **Mở rộng với `reaction` và `bz_reaction`:** Mở `reaction`, chọn `coral` (Gray-Scott `feed = 0.0545`, `kill = 0.062`), `mitosis` (`0.0367`, `0.0649`), `maze` (`0.029`, `0.057`), `spots` (`0.03`, `0.062`), `solitons` (`0.014`, `0.045`), cùng `spiral` (FitzHugh-Nagumo) và `scroll_pair` (Barkley). Chuột trái vẽ kích thích/ngòi nổ, chuột phải vẽ rào cản. Sang `bz_reaction` (Oregonator), chạy `spiral_wave`, `target_waves`, `pacemaker` (`epsilon = 0.02`, `feed_rate = 0.08`, `diff_u = 0.2`) và `turbulence`; theo dõi `Excited Fraction` và `Wave Speed`.
5. **Giải thích cơ chế:** Turing chứng minh hai hóa chất khuếch tán khác tốc độ có thể phá vỡ đối xứng: chất hoạt hóa khuếch tán chậm tự khuếch đại cục bộ, trong khi chất ức chế khuếch tán nhanh ức chế vùng lân cận, tạo bước sóng đặc trưng. Ở BZ/Reaction-Diffusion dạng kích thích, vùng vừa bùng phát chuyển sang trạng thái trơ (refractory) nhờ biến ức chế `v`, tạo xung sóng lan ra hoặc đầu sóng xoắn ốc quay.
6. **Câu hỏi gợi mở:** Vì sao bắt buộc phải có `diff_h > diff_a` (khuếch tán chất ức chế nhanh hơn nhiều lần chất hoạt hóa) mới sinh mẫu hình Turing? Khi kéo chuột phải vẽ rào cản cắt đứt một sóng xoắn ốc trong `reaction` hoặc `bz_reaction`, đầu sóng bị gãy sẽ tạo ra cặp xoắn ốc mới hay tắt lụi?

### Bài 4: Tăng trưởng tinh thể & lan truyền trên lưới (`crystal_growth`, `wildfire`, `epidemic`)

1. **Chọn mô phỏng & preset:** Mở `crystal_growth`, chọn `snowflake` (`anisotropy = 0.65`, `supercooling = 1.0`, `attachment_prob = 0.55`, `diffusion = 0.12`, `symmetry = 6`). Thử đổi sang `dendrite` (`symmetry = 4`, `anisotropy = 0.9`, `supercooling = 1.2`), `hoarfrost` và `sea_ice` (`symmetry = none`, `diffusion = 0.2`).
2. **Điều chỉnh tham số:** Trên `snowflake`, so sánh `anisotropy = 0.0` với `anisotropy = 0.95`; chuyển chế độ hiển thị `view` giữa `mass`, `age` và `temperature` (độ siêu lạnh). Nhấp chuột trái để gieo thêm hạt tinh thể mới.
3. **Quan sát & giải thích:** Độ siêu lạnh tại đầu nhánh cao hơn khe lõm khiến đầu nhánh mọc nhanh hơn (bất ổn định Mullins–Sekerka); `anisotropy` tạo ưu tiên 6 hướng (lục giác) hoặc 4 hướng (vuông), làm tăng số nhánh (`Branches / Tips`) và giữ `Mean Symmetry` cao. Đổi sang `wildfire` (preset `firebreak` có sẵn sông/dải nước giữa màn hình, hoặc `crown_fire` với `wind_speed = 26 m/s`, `moisture = 0.08`, `fuel_density = 0.92`), kéo chuột phải vẽ dải nước chặn lửa, cuộn chuột xoay `wind_dir`. Cuối cùng mở `epidemic`, so sánh `covid_wave` (`transmission = 0.22`, `vaccination = 0.10`) với `high_vaccination` (`vaccination = 0.70`) và `second_wave` (bật `reinfection`), theo dõi `R0`, `Reff`, `Peak` và `Herd immunity`.
4. **Câu hỏi gỡ mở:** Trong `crystal_growth`, vì sao tăng `diffusion` làm tinh thể phân nhánh rậm rạp hơn còn `diffusion = 0` cho cụm đặc hơn? Trong `wildfire` và `epidemic`, vì sao giảm `moisture` hoặc tăng `mobility` làm ngưỡng lan truyền thay đổi mạnh?

### Bài 5: Máy tự động tế bào & hộp cát vật chất (`celauto`, `falling_sand`)

1. **Chọn mô phỏng & preset:** Mở `celauto`, chọn `glider_gun` (Súng tàu lượn Gosper trong luật Conway Life) hoặc `pulsar`, `diode` (Wireworld), `ether` (Rule 110).
2. **Điều chỉnh tham số:** Đổi `rule` sang `life`, `highlife`, `brians`, `wireworld` hoặc `ant` (Kiến Langton); chỉnh `speed` (`12 steps/s`) và `density` (`0.28`), bật/tắt `wrap`, dùng chuột trái vẽ tế bào sống rồi bấm `Step`.
3. **Quan sát & giải thích:** Từ 3 luật cục bộ đơn giản (sống nếu 2–3 hàng xóm, chết vì cô lập/quá tải), Conway Life sinh ra cấu trúc tự duy trì và tàu lượn di chuyển ổn định. Ở `wireworld`, 3 trạng thái (dây dẫn, đầu điện, đuôi điện) mô phỏng dòng xung điện; ở `ant`, quy tắc lật ô + rẽ trái/phải tạo đường cao tốc sau vài trăm bước. Theo dõi `Live Cells`, `Activity` và `Entropy`.
4. **Mở rộng `falling_sand`:** Chọn `terrarium` hoặc `oil_fire`, chọn `material` (`sand`, `water`, `oil`, `fire`, `steam`, `plant`), vẽ bằng chuột trái và xóa bằng chuột phải. Quan sát nước chảy vào `plant` làm cây mọc lan, lửa gặp `water` tạo `steam` bốc lên rồi ngưng tụ lại thành nước, `oil` cháy mạnh hơn cây; thử đổi `wind` và `temperature`.
5. **Câu hỏi gợi mở:** Vì sao `glider_gun` duy trì chu kỳ phát tàu lượn vô hạn dù mỗi tế bào chỉ thấy 8 hàng xóm xung quanh? Trong `terrarium`, quá trình bay hơi – ngưng tụ (vòng tuần hoàn nước) tự hình thành như thế nào mà không có script điều khiển?

## 4. Mẹo & lỗi thường gặp

- **Bị reset ngoài ý muốn:** Ở `slime_mold`, `physarum`, `boids` (`count`), `epidemic` (`vaccination`, `initial_infected`) và `celauto` (`rule`), nhiều tham số khởi tạo lại toàn bộ mô phỏng khi kéo. Hãy chạy ổn định rồi mới chỉnh các tham số động như `decay`, `alignment`, `feed`, `kill`, `transmission`.
- **Không thấy mẫu hình Turing:** Nếu giảm `diff_h` quá thấp hoặc tăng `diff_a` quá cao khiến hai hệ số khuếch tán gần nhau, mẫu hình sẽ biến mất; giữ `diff_h` lớn hơn `diff_a` đáng kể và chờ đủ bước mô phỏng.
- **Nấm nhầy không nối mạng:** Tăng `decay` quá cao hoặc `sensor_offset` quá lớn khiến vệt bay hơi trước khi tác nhân bắt được tín hiệu; giảm `decay` về `0.02–0.04` và giữ `diffusion` khoảng `0.35–0.5`.
- **Đàn Boids tản mát hoặc kẹt cứng:** Nếu `cohesion` quá lớn và `separation` nhỏ, đàn dồn thành cục; nếu `alignment = 0`, đàn phân tán hỗn loạn. Hãy giữ tỷ lệ cân bằng giữa `separation`, `alignment` và `cohesion` (ví dụ `1.4 : 1.5 : 1.0`).
- **Tinh thể chậm hoặc bão hòa:** Nếu `growth_rate` cao nhưng `diffusion` thấp, tinh thể chỉ loang cục bộ; tăng `time_scale` hoặc `growth_rate` để quan sát rõ nhánh.
- **Thao tác chuột không ăn:** Một số mô phỏng chỉ nhận chuột trái/phải khi đang giữ nút kéo liên tục hoặc đang ở chế độ phù hợp (ví dụ `slime_mold` chế độ `maze`/`streaming` không nhận vẽ thức ăn; `celauto` cần nút phát/dừng đúng trạng thái).

## 5. Liên kết tài liệu liên quan

- [Nấm nhầy Physarum polycephalum (`slime_mold`)](../sims-vi/slime_mold.md)
- [Đàn chim Boids (Flocking)](../sims-vi/boids.md)
- [Mẫu hình Turing (Morphogenesis)](../sims-vi/turing.md)
- [Reaction-Diffusion](../sims-vi/reaction.md)
- [Phản ứng Belousov–Zhabotinsky](../sims-vi/bz_reaction.md)
- [Physarum Slime Mold](../sims-vi/physarum.md)
- [Tăng trưởng tinh thể nhánh cây](../sims-vi/crystal_growth.md)
- [Lan truyền cháy rừng trên lưới](../sims-vi/wildfire.md)
- [Dịch bệnh không gian SIR](../sims-vi/epidemic.md)
- [Vườn máy tự động tế bào](../sims-vi/celauto.md)
- [Hộp cát hạt rơi (Falling Sand)](../sims-vi/falling_sand.md)
