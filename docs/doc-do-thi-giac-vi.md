# Đọc hình ảnh trong Aether

Aether vẽ mỗi mô phỏng qua một trong hai đường dựng hình, và mỗi đường mã hoá những thông tin khác nhau. Tài liệu này giải thích bảng màu, chế độ trường RGBA so với DrawList, cách đọc dấu mốc, vệt, vòng tròn và những cạm bẫy thường gặp trong studio.

## Hai đường dựng hình

`AetherEngine::render(colormap)` trong `crates/aether-core/src/engine/mod.rs` gọi `Simulation::render_field` trước. Nếu hàm trả về `true`, khung hình là bộ đệm điểm ảnh RGBA kích thước w×h (`render_mode = 0`, alpha luôn bằng 255) và bộ chọn bảng màu có tác dụng. Ngược lại, engine xoá một `DrawList` về nền `[0.043, 0.055, 0.067]`, gọi `render_drawlist` (`render_mode = 1`), và **bỏ qua bộ chọn bảng màu**.

| Đường | Dữ liệu | Dùng bảng màu? | Mô phỏng được nhắc tới |
| --- | --- | --- | --- |
| Trường RGBA | `w*h*4` byte qua `write_field` | Có | `fluid`, `maxwell_2d`, `slime_mold`, `lenia` |
| DrawList | đoạn thẳng: 8 f32 `(x1,y1,x2,y2,r,g,b,a)`; hình tròn: 7 f32 `(x,y,radius,r,g,b,a)`; nền RGB | Không | `lorenz`, `double_pendulum`, `ising_3d`, `quantum_walk`, `fpu_chain`, `orbital_resonance`, `nbody` |

Màu và alpha của DrawList nằm trong `[0,1]`; toạ độ tính theo pixel canvas. Một mô phỏng có thể cài cả hai hàm, nhưng hàm nào trả về `true` trước sẽ được dùng.

## Bảng tra nhanh tín hiệu thị giác

| Tín hiệu | Xuất hiện ở | Ý nghĩa |
| --- | --- | --- |
| Độ sáng điểm ảnh | Các mô phỏng trường RGBA | Vị trí trong cửa sổ `[min, max]` của góc nhìn hiện tại; sáng là "nhiều hơn", tối là "ít hơn" |
| Sắc xanh ↔ đỏ | `coolwarm` với cửa sổ đối xứng | Dấu quanh 0; xám trung tính chính là 0 |
| Chiều cao cột | `quantum_walk` | `sqrt(p / pmax)`, xác suất chuẩn hoá theo từng khung (không tuyến tính, không tuyệt đối) |
| Màu cột | `quantum_walk` chế độ phase | `arg(ψ)` ánh xạ lên toàn vòng sắc; chiều cao vẫn là xác suất |
| Độ sáng vệt | `lorenz`, `nbody` | Độ mới — đoạn mới nhất sáng nhất, không phải nhanh nhất |
| Màu vệt | `lorenz` | Chuyển theo tuổi: xanh lam-teal → copper → giấy da |
| Bán kính hình tròn | `double_pendulum`, preset `nbody`, nút `fpu_chain` | Khối lượng (quả lắc, thiên thể trong preset) hoặc năng lượng cục bộ (nút FPU) |
| Quầng mờ | `nbody`, đầu vệt `lorenz`, `ising_3d` | Hiệu ứng phát sáng hoặc gợi chiều sâu; không mang thêm giá trị trường |
| Vòng đồng tâm mờ | `orbital_resonance` | Bán kính cộng hưởng 3:1, 5:2, 7:3 và 2:1; vòng xám là quỹ đạo hành tinh |
| Đường Gauss màu cam | `quantum_walk` | Đường bao tham chiếu của random walk cổ điển |
| Đường cyan từ thiên thể | `nbody` khi bật `show_vectors` | Vector vận tốc, tỉ lệ `0.18 * scale` |
| Cam ấm so với cyan lạnh | `ising_3d` | Spin `+1` so với spin `−1` |

## Quy ước bảng màu

`crates/aether-core/src/engine/colormaps.rs` định nghĩa 12 bảng màu dưới dạng các điểm dừng RGB nội suy tuyến tính. `write_field_rgba` chuẩn hoá từng mẫu theo `t = clamp((giá trị - min) / (max - min), 0, 1)` rồi nội suy giữa hai điểm dừng kề nhau. Tên không hợp lệ tự động rơi về `viridis`.

| Tên | Đặc tính | Cách dùng điển hình |
| --- | --- | --- |
| `coolwarm` | Phân kỳ: xanh `[59,76,192]` → xám trung tính `[221,221,221]` tại 0.5 → đỏ `[180,4,38]` | Trường có dấu với min/max đối xứng quanh 0: `curl`/`pressure` của chất lưu, `ez`/`hy` của Maxwell |
| `viridis`, `inferno`, `plasma`, `magma` | Tuần tự có thứ tự tri giác, tối → sáng | Mật độ, xác suất, năng lượng, các đại lượng không âm |
| `ocean`, `fire`, `copper`, `cyanotype` | Tuần tự tối → sáng kèm sắc chất liệu | Bảng mặc định của nhiều mô phỏng (`copper` cho chất lưu, slime mold, lenia) |
| `grayscale` | Đen → trắng tuyến tính | Kiểm tra cường độ thô |
| `turbo` | Giống cầu vồng, 6 điểm dừng, kết thúc bằng đỏ sẫm `[122,4,3]` | Chỉ nên dùng để phân biệt định tính; độ sáng không đơn điệu |

Quy tắc nhanh:

- **Bảng phân kỳ cần cửa sổ đối xứng.** Màu xám trung tính của `coolwarm` chỉ ứng với 0 khi `min = -max`. Chất lưu đảm bảo điều này cho `curl` và `pressure` (`m = max(|lo|,|hi|,1e-3)`, cửa sổ `[-m, m]`); Maxwell dùng cửa sổ cố định `[-2,2]` cho `ez` và `[-1,1]` cho `hy`.
- **Bảng tuần tự cần cửa sổ bắt đầu từ 0 hoặc có biên rõ ràng.** Nếu áp `coolwarm` lên trường không âm (năng lượng, tốc độ, thuốc nhuộm), số 0 sẽ thành xanh và cực đại thành đỏ, tạo ra một "điểm giữa" không có ý nghĩa vật lý. Ngược lại, `copper` trên trường có dấu đặt số 0 ở sắc nâu giữa, không phải màu trung tính, nên rất khó đọc dấu; hãy chuyển sang `coolwarm` cho các góc nhìn có dấu.
- **Bảng mặc định nằm trong metadata từng mô phỏng.** `default_colormap` là `coolwarm` cho `maxwell_2d`, `inferno` cho `fpu_chain`, `viridis` cho `quantum_walk`, và `copper` cho phần còn lại — nhưng các mô phỏng DrawList không dùng giá trị này.

## Đọc các góc nhìn trường (RGBA)

### Chất lưu Lattice Boltzmann (`fluid`)

Năm chế độ `view` dùng chung một lưới nội bộ (`nx` tối đa 200, `ny` tối đa 160):

- **`curl`** (mặc định): `0.5 * ((u_y(x+1) - u_y(x-1)) - (u_x(y+1) - u_x(y-1)))`. Dấu tách hai chiều xoáy ngược nhau; tự chuẩn hoá đối xứng quanh 0. Nên đọc bằng `coolwarm`.
- **`speed`**: `|u|`, chuẩn hoá `0 .. max(tốc độ, 0.05)`. Vùng sáng là tia phun, vệt đuôi và rìa xoáy; tối là vùng gần như đứng yên.
- **`density`**: `rho = Σ f_i`, cửa sổ bị kẹp quanh mật độ nghỉ 1.0 (khoảng `[0.5, 1.5]`). Chất lưu nghỉ nằm gần tông giữa; sóng âm hiện thành các dải mảnh.
- **`pressure`**: `(rho - 1) / 3`, đối xứng quanh 0. Cấu trúc giống `density` nhưng căn giữa tại 0 để dùng với bảng phân kỳ.
- **`dye`**: đại lượng thụ động được dòng chảy cuốn đi và nhân `0.999` mỗi bước. Chỉ nhận giá trị không âm; ô vật cản rắn bị ép về 0 ở mọi chế độ.

### Maxwell 2D FDTD (`maxwell_2d`)

Lưới cố định 128×96. `ez` bị kẹp trong `[-2, 2]`, `hy` trong `[-1, 1]` (đều có dấu). `energy` là `Ez² + Hx² + Hy²` kẹp trong `[0, 4]` — không âm, nên chọn bảng tuần tự thay vì `coolwarm`. Sáu ô ngoài cùng là lớp hấp thụ sponge; vùng tối sát biên là điều kiện biên chứ không phải mất trường.

### Slime mold (`slime_mold`)

Trường hiển thị thay đổi theo `behavior_mode`:

- **Foraging / memory**: `max(0, 0.45*trail + 1.6*food - 0.7*repel)`, chuẩn hoá tối đa 4.0. Mồi sáng rõ, vệt ở mức vừa, chất xua đuổi bị trừ (tối).
- **Maze**: mỗi ô hành lang có giá trị `ln(1 + độ dẫn lớn nhất kề bên) / ln(1 + độ dẫn lớn nhất)`; tường 0.04, nguồn 1.25, đích 1.15. Hành lang sáng là mạch được củng cố; hành lang tối là nhánh bị cắt tỉa.
- **Streaming**: đồ thị 16×12 nút được vẽ thành nét trong bộ đệm 160×120. Độ sáng là `r * (0.85 + 0.65*active) * (0.55 + 0.45*tanh(6q))`, kẹp tối đa 2.5 — các dải sáng tối nhấp nhô phụ thuộc cả bán kính lẫn chiều dòng chảy (xuôi sáng hơn, ngược tối đi).

### Lenia (`lenia`)

Trường sống `A` luôn nằm trong `[0, 1]`, ghi với cửa sổ cố định `0..1` và phóng to bằng láng giềng gần nhất từ lưới có cạnh dài nhất không quá 150 ô.

### Tóm tắt cửa sổ chuẩn hoá theo góc nhìn

| Mô phỏng / góc nhìn | Cửa sổ `[min, max]` | Có dấu? |
| --- | --- | --- |
| `fluid` `curl`, `pressure` | `[-m, m]`, `m = max(|lo|, |hi|, 1e-3)` | Có, đối xứng |
| `fluid` `speed`, `dye` | `[0, max(hi, 0.05)]` | Không |
| `fluid` `density` | `lo = max(min(lo,1)-0.05, 0.5)`, `hi = min(max(hi,1)+0.05, 1.5)` | Không, quanh 1.0 |
| `maxwell_2d` `ez` | `[-2, 2]`, kẹp | Có, cố định |
| `maxwell_2d` `hy` | `[-1, 1]`, kẹp | Có, cố định |
| `maxwell_2d` `energy` | `[0, 4]`, kẹp | Không, cố định |
| `slime_mold` foraging / memory | `[0, min(mx, 4.0)]` | Không |
| `slime_mold` maze | `[0, max(mx, 1.0)]` (nguồn 1.25, đích 1.15, tường 0.04) | Không |
| `slime_mold` streaming | `[0, max(mx, 0.5)]`, giá trị thô kẹp `[0, 2.5]` | Không |
| `lenia` | `[0, 1]`, cố định | Không |

## Đọc cảnh DrawList: dấu mốc, vệt và vòng

- **Lorenz / attractor lạ**: ba trục mờ đánh dấu x (xanh lá sage), y (cyanotype) và z (copper). Vệt mã hoá **tuổi, không phải tốc độ**: đoạn cũ nhất chuyển từ xanh lam-teal qua copper rồi tới màu giấy da ở đầu mới nhất, alpha tăng theo `age²`; đầu vệt là chấm giấy da kèm hai quầng copper.
- **Con lắc kép**: thanh copper, hai quả nặng màu ấm có bán kính mã hoá `m1`/`m2`, vệt đầu con lắc màu xanh nhạt. Ô chèn bên phải vẽ θ1 (gập về `[-π, π]`) theo trục ngang và ω1 (kẹp ±6 rad/s) theo trục dọc — đó là dấu thập tức thời, không phải chân dung pha đầy đủ.
- **Ising 3D**: 1000 hình cầu 10×10×10 sắp xếp theo chiều sâu. Cam ấm là spin `+1`, xanh cyan lạnh là spin `−1`; cầu gần hơn thì lớn, sáng và đặc hơn. Biên màu chính là vách miền. Do đối xứng đảo toàn cục, toàn cam và toàn cyan tương đương nhau.
- **Quantum walk**: 256 cột. Chiều cao là `sqrt(p / pmax)` — căn bậc hai chuẩn hoá theo từng khung, làm nổi rõ các đuôi xác suất nhỏ. Chế độ probability dùng thang xanh→vàng cố định; chế độ phase tô màu theo `arg(ψ)` trên toàn vòng sắc. Đường Gauss màu cam là tham chiếu random walk cổ điển, chấm tròn đánh dấu cột vượt `0.30 * pmax`, còn đường và chấm trắng chỉ vị trí trung bình.
- **Chuỗi FPU**: 128 khối lượng thành đường gấp khúc. Biên độ dọc tự co giãn theo độ dời lớn nhất. Chế độ displacement và velocity tô màu nút bằng thang phân kỳ có dấu theo biên độ khung hoặc `vmax`; chế độ energy dùng thang nhiệt của `strain²·35 + v²·1.8` và tăng bán kính nút. Dải dưới là phổ năng lượng 32 mode; thanh cuối chia động năng (cam) và thế năng (xanh lam).
- **Cộng hưởng quỹ đạo**: Mặt Trời vàng, hành tinh cam, bốn vòng mờ tại cộng hưởng 3:1, 5:2, 7:3 và 2:1, các tiểu hành tinh xanh nhạt kèm vệt ngắn (trục y lật lên). Tiểu hành tinh thoát ra ngoài `r > 12` sẽ hồi sinh tại bán kính ban đầu và xoá vệt cũ.
- **N-body**: bảng màu sáu sắc cho các sao; trong preset, bán kính hình tròn mã hoá khối lượng kèm quầng mờ. Vệt mờ dần từ alpha 0.06 đến 0.28 về phía hiện tại. Đường cyan tuỳ chọn là vector vận tốc; kéo để dịch camera, cuộn để thu phóng.

## Cạm bẫy thường gặp

1. **Bão hoà.** `write_field_rgba` kẹp `t` trong `[0,1]`, nên giá trị vượt cửa sổ bị làm phẳng thành màu cuối. Chú ý các cửa sổ cố định (`maxwell_2d`), cửa sổ có trần (`slime_mold` 4.0 / 2.5, thuốc nhuộm và tốc độ của chất lưu) và cửa sổ mật độ `[0.5, 1.5]`.
2. **Tự chuẩn hoá theo khung.** `curl`/`pressure`/`speed` của chất lưu, slime mold và quantum walk đều co giãn theo giá trị cực trị của khung hiện tại; FPU co giãn theo `max_disp` và `vmax`. Điểm sáng nghĩa là "gần cực đại hiện tại", không phải giá trị vật lý cố định; hãy đối chiếu bảng chỉ số thay vì so sánh giữa các thời điểm.
3. **Lưới nội bộ cố định so với canvas.** Các mô phỏng trường raster hoá một lưới mô phỏng nhỏ rồi kéo giãn bằng láng giềng gần nhất. Maxwell luôn là 128×96 (tỉ lệ bị kéo giãn), slime mold là 160×120 (maze 48×32, streaming 16×12), Lenia tối đa 150 ô, còn chất lưu suy ra `nx, ny` từ kích thước canvas và reset khi đổi kích thước. Các ô vuông thấy được là ô mô phỏng, không phải lỗi vẽ.
4. **Quá độ và trạng thái dừng.** Vệt xoáy Karman, quá trình nạp sóng CW của Maxwell, tỉa mạch trong mê cung slime mold, cân bằng Ising và giai đoạn làm nguội 240 khung đều cần thời gian. Chạm con trỏ tạo gợn sóng âm quá độ trong `density`/`pressure` của chất lưu. Chỉ đánh giá hành vi ổn định sau khi các chỉ số đã dịu.
5. **Lệch bảng màu.** Đừng đọc dấu trên bảng tuần tự hay đọc năng lượng trên bảng phân kỳ. Mô phỏng DrawList bỏ qua hoàn toàn bộ chọn bảng màu; tên không hợp lệ sẽ âm thầm rơi về `viridis`.
6. **Hướng và dấu.** Trục y màn hình hướng xuống trong các lưới trường; `orbital_resonance` và `nbody` lật y để hướng lên theo toán học. Chiều spin và dấu curl là quy ước, nên hãy đọc hình mẫu tương đối thay vì chiều tuyệt đối.

## Ví dụ đọc nhanh một khung hình

1. **Xác định đường dựng hình.** Nếu màn hình có các ô vuông lưới và bảng màu chuyển sắc liên tục, đó là trường RGBA. Nếu thấy nét, chấm tròn, vệt mờ hoặc quầng sáng trên nền tối, đó là DrawList.
2. **Chọn góc nhìn trước khi chọn bảng màu.** Với chất lưu, xem `view` đang là `curl`, `speed`, `density`, `pressure` hay `dye`; với Maxwell là `ez`, `hy` hay `energy`; với slime mold là `behavior_mode`. Cùng một pixel sáng mang nghĩa hoàn toàn khác nhau giữa các góc nhìn này.
3. **Kiểm tra tính đối xứng của cửa sổ.** Chỉ khi cửa sổ đối xứng quanh 0 (bảng tóm tắt ở trên) thì màu giữa của `coolwarm` mới là 0. Nếu trường không âm, hãy chọn bảng tuần tự như `inferno`, `viridis` hoặc `magma`.
4. **Đối chiếu với bảng chỉ số.** Các chỉ số như Max Speed, Field Energy, Mean Flow, Trail Mass hay Recurrence cho biết giá trị tuyệt đối; màu chỉ cho biết vị trí tương đối trong khung hiện tại.
5. **Chờ trạng thái ổn định nếu cần kết luận.** Quan sát xu hướng của chỉ số chính và đồ thị telemetry trước khi kết luận về vệt xoáy, mê cung hay pha Ising; giai đoạn đầu thường chỉ là quá độ.
6. **Đọc DrawList theo tuổi và kích thước.** Trong Lorenz và N-body, độ sáng vệt là độ mới; bán kính chấm là khối lượng hoặc năng lượng; màu cam/cyan trong Ising là hai trạng thái spin đối xứng.

## Liên hệ với telemetry và chỉ số

- **Chỉ số chính (`primary_metric`)** là đại lượng được vẽ trên biểu đồ telemetry: ví dụ Mean Speed với chất lưu, Field Energy với Maxwell, Trail Mass/Active Veins/Mean Flow/Habituation theo chế độ slime mold, Spread (σ) với quantum walk, Recurrence với FPU, Magnetization với Ising, Lyapunov λ với Lorenz, Energy với con lắc kép, Energy Drift % với N-body và Biomass với Lenia.
- **Đồ thị telemetry** hiển thị chuỗi thời gian của chỉ số chính, còn bảng metrics liệt kê các đại lượng phụ. Khi một chỉ số không hữu hạn, engine ghi `null` thay vì vẽ điểm.
- **Đơn vị và tỉ lệ.** Một số chỉ số là tỉ lệ không thứ nguyên (Food Reached, Flow Reversal, Recurrence, Magnetization, Energy Drift %), một số khác phụ thuộc lưới hoặc thang thời gian (Steps, Max Speed, Reynolds Re). Đừng so sánh chúng với độ sáng điểm ảnh như thể cùng một thang đo.
- **Chỉ số không thay thế màu.** Màu cho biết cấu trúc không gian (vị trí xoáy, vách miền, vệt sóng), còn chỉ số cho biết độ lớn tổng hợp. Đọc cả hai cùng lúc sẽ tránh kết luận sai do bão hoà hoặc tự chuẩn hoá theo khung.
