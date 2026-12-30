# Hướng dẫn thực hành: Nấm nhầy *Physarum polycephalum* (`slime_mold` & `physarum`)

> **Cấp độ:** từ cơ bản đến nâng cao (5 cấp) · **Thời gian:** 30–60 phút · **Mô phỏng chính:** `slime_mold` (4 chế độ hành vi, 5 preset); mô phỏng phụ: `physarum` (5 preset mạng đa tác nhân).

---

## 1. Giới thiệu & mục tiêu học tập

*Physarum polycephalum* là một khối nguyên sinh chất đa nhân không có hệ thần kinh, nhưng biết **tự tổ chức mạng kiếm ăn**, **giải mê cung**, **bơm dòng chảy con thoi** và **quen/dự đoán kích thích**. Trong Aether, mô phỏng `slime_mold` mô phỏng đủ 4 cơ chế này trên lưới tuần hoàn `160 × 120` (bảng màu mặc định `copper`), còn `physarum` là phiên bản mạng đa tác nhân nhẹ hơn với 5 preset cảnh tượng.

**Sau bài thực hành, bạn sẽ có thể:**
- Thao tác 4 chế độ `foraging`, `maze`, `streaming`, `memory` và nhận biết hiện tượng tương ứng trên màn hình.
- Đọc và đối chiếu các chỉ số `Trail Mass`, `Food Reached`, `Active Veins`, `Path Length`, `Mean Flow`, `Flow Reversal`, `Sync Order`, `Habituation`, `Anticipation`.
- Giải thích cơ chế bằng phương trình chủ đạo và tự thiết kế thí nghiệm quan sát nhỏ.

---

## 2. Chuẩn bị & giao diện tiếng Việt

1. Mở Aether (giao diện tiếng Việt mặc định; nhấn `L` nếu cần đổi VI/EN). Tìm mô phỏng `slime_mold` bằng ô tìm kiếm (`/`), hoặc mô phỏng `physarum` ở nhóm **Nổi lên**.
2. Làm quen bố cục: **Cấu hình mẫu** (chuyển nhanh bằng `[` / `]`), **Tham số** (thanh trượt), **Bảng màu** (`P`), **Đo lường** (đồ thị chỉ số chính + bảng chỉ số), **Xuất & Dữ liệu**, **Sổ thí nghiệm**, **Mô tả** và panel **Hiện tượng & Giải thích** ở cuối cột phải.
3. Phím tắt cần nhớ: `Space` chạy/tạm dừng, `R` đặt lại, `.` tiến một khung, `F` toàn màn hình.
4. **Tương tác chuột (`slime_mold`)**: giữ **chuột trái và kéo** để thả **thức ăn** (`food`, bán kính 8 ô, biên độ 1.0); giữ **chuột phải và kéo** để rải **muối/chất xua** (`repel`, bán kính 8 ô, biên độ 1.0). Chuột chỉ có tác dụng ở `foraging` và `memory`, bị tắt ở `maze`/`streaming`.

**5 preset của `slime_mold`:** `Foraging Network` (`foraging_network`), `Chemotaxis & Aversion` (`chemotaxis`), `Maze Shortest Path` (`maze`), `Shuttle Streaming` (`shuttle`), `Habituation & Memory` (`habituation`).

**5 preset của `physarum`:** `network` (Mạng lưới), `aggregation` (Kết tụ), `maze` (Giải mê cung), `swirl` (Xoáy lốc), `two_blobs` (Hai cụm khuẩn lạc). Ở `physarum`, chuột trái rải chất dẫn dụ, chuột phải đẩy tác nhân, cuộn chuột chỉnh bán kính ảnh hưởng.

---

## 3. Các bài hướng dẫn từng bước

### Cấp 1 (Cơ bản) — Mạng kiếm ăn & hiệu ứng phân rã/khuếch tán (`foraging_network`)

1. **Chọn mô phỏng/preset:** `slime_mold` → preset `Foraging Network` (Mode = `foraging`).
2. **Tham số:** giữ mặc định `agents = 3500`, `sensor_angle_deg = 22.5°`, `sensor_offset = 9`, `turn_angle_deg = 45°`, `decay = 0.04`, `diffusion = 0.35`, `time_scale = 1.0`, `seed = 1337`. Chạy tới khoảng **300 bước**, ghi `Trail Mass`, `Food Reached`, `Active Veins`. Sau đó đổi `decay = 0.01`, chạy lại 600 bước; rồi `decay = 0.15`, `diffusion = 0.05` và `diffusion = 0.85`.
3. **Quan sát:** 3 đốm thức ăn sáng nằm tại `(0.22W, 0.28H)`, `(0.78W, 0.30H)`, `(0.50W, 0.78H)`; đàn tác nhân tỏa xoắn ốc từ tâm rồi kết thành các mạch đồng sáng nối 3 nguồn. `decay` thấp cho mạng dày; `decay` cao làm mạch mảnh và dễ đứt; `diffusion` cao làm nhòe vết.
4. **Cơ chế:** Mỗi tác nhân cảm nhận 3 điểm (trước, trái, phải) tại `sensor_offset` với giá trị `trail·(1 + 2·food) − 3·repel·(1 − 0.9·hab)`, rẽ theo hướng mạnh nhất rồi lắng đọng `(1 + 0.5·food)·scale`; trường vết làm mờ 5 điểm rồi suy giảm `(1 − decay·scale)`.
5. **Câu hỏi:** Vì sao `Trail Mass` tăng rồi bão hòa thay vì tăng mãi? Mạng "đậm" có luôn phủ thức ăn tốt hơn (`Food Reached` cao hơn) không?

### Cấp 2 (Cơ bản–Trung cấp) — Hóa hướng âm & kéo chuột thả thức ăn/muối (`chemotaxis`)

1. **Chọn mô phỏng/preset:** `slime_mold` → preset `Chemotaxis & Aversion` (Mode = `foraging`, có tường `repel = 1.0` dọc 6 cột giữa lưới `gx ∈ [W/2 − 3, W/2 + 3)`).
2. **Tham số:** giữ mặc định như Cấp 1, chạy **300** rồi **900 bước**; sau đó dùng **chuột phải** kéo một đoạn muối ngắn cắt ngang gần một nguồn thức ăn, rồi dùng **chuột trái** kéo thả một đốm thức ăn mới ở vùng trống và quan sát mạng mọc tới đó.
3. **Quan sát:** Vùng tường muối hiển thị tối (`−0.7·repel` trong hiển thị); đàn tác nhân vòng qua hai đầu lưới hoặc dừng trước tường, `Food Reached` tăng chậm hơn `Foraging Network`. Khi bạn kéo chuột trái nhiều lần tại một điểm, đốm thức ăn tích lũy tới 2.0 và tạo mạch hút mạnh.
4. **Cơ chế:** `repel` bị trừ với hệ số phạt `−3.0`, mạnh hơn trọng số ưu tiên `food` (`+2.0`), nên hóa hướng âm lấn át hóa hướng dương khi hai trường chồng nhau.
5. **Câu hỏi:** Vì sao nấm nhầy sẵn sàng đi vòng xa hơn thay vì băng thẳng qua vùng muối? Kéo chuột phải cắt ngang một mạch đang hình thành thì mạch có tự mọc lại đường vòng không?

### Cấp 3 (Trung cấp) — Giải mê cung Tero–Nakagaki (`maze`)

1. **Chọn mô phỏng/preset:** `slime_mold` → preset `Maze Shortest Path` (Mode = `maze`, mê cung `48 × 32` sinh theo `seed`).
2. **Tham số:** giữ `flow_gamma = 1.8`, `mortality = 0.35`, `time_scale = 1.0`; ghi chỉ số ở **30, 120, 300, 600 bước**. Reset và thử `flow_gamma = 1.0` rồi `2.5`; sau đó cố định `flow_gamma = 1.8`, thử `mortality = 0.05` và `0.80` (mỗi lần 300 bước).
3. **Quan sát:** Mê cung hiện các hành lang xám/tối, nguồn ở góc trên-trái `(1,1)` và đích ở góc dưới-phải `(45,29)` sáng rõ. Các nhánh thừa teo dần, chỉ còn mạng sáng nối nguồn–đích; `Active Veins` giảm, `Path Length` giảm về gần đường ngắn nhất. `flow_gamma` cao + `mortality` thấp khu trú mạnh; `flow_gamma` gần 1 giữ nhiều nhánh đều.
4. **Cơ chế:** 30 vòng SOR giải áp suất Kirchhoff với độ dẫn Poiseuille `Q = (D/L)Δp`, rồi cập nhật `dD/dt = |Q|^γ − μD` (trong mã: `D ← D + 0.08·scale·(min(q_n^γ, 50) − μD)`). Lưu lượng lớn củng cố cạnh, lưu lượng nhỏ bị hấp thụ.
5. **Câu hỏi:** Vì sao `flow_gamma > 1` tạo hiện tượng phân nhánh chọn lọc (bifurcation), còn `mortality` chỉ điều khiển tốc độ teo? Nếu đặt `mortality = 1.0` và `flow_gamma = 1.0`, `Path Length` còn giữ được đường ngắn nhất không?

### Cấp 4 (Trung cấp–Nâng cao) — Dòng chảy con thoi & đồng bộ Kuramoto (`shuttle`)

1. **Chọn mô phỏng/preset:** `slime_mold` → preset `Shuttle Streaming` (Mode = `streaming`, lưới `16 × 12` gồm 192 nút, 356 cạnh).
2. **Tham số:** giữ `time_scale = 1.0`, `seed = 1337`; ghi `Mean Flow`, `Flow Reversal`, `Sync Order`, `Trail Mass` ở **30, 120, 300, 600 bước**. Reset và thử `time_scale = 0.2` rồi `2.0` (300 bước), sau đó `seed = 42`.
3. **Quan sát:** Mạng mạch phồng–xẹp và sáng–tối theo chu kỳ; các cạnh sáng đậm thể hiện lưu lượng lớn (`r·(0.85 + 0.65·active)·(0.55 + 0.45·tanh(6Q))`). `Flow Reversal` đổi dấu dương/âm qua các bước (đảo chiều con thoi); `Sync Order` tăng từ thấp lên cao dần khi các đoạn mạch khóa pha.
4. **Cơ chế:** Nguồn áp dao động `s_i = −0.6·ω_i·cos(φ_i)·(0.4 + 0.6·x)` với `ω_i ≈ 2π/60`; độ dẫn Poiseuille `c = r^4`; bán kính thích nghi theo ứng suất cắt `τ = |Q|/(r^3 + 0.05)` (`r ∈ [0.15, 2.2]`); ghép pha Kuramoto `dφ/dt = ω + 0.8·Σsin(φ_j − φ_i)/deg`.
5. **Câu hỏi:** Vì sao lúc đầu `Sync Order` thấp rồi mới tăng? `Flow Reversal` dao động quanh 0 hay giữ một dấu? Tăng `time_scale` làm đồng bộ nhanh hơn theo số bước như thế nào?

### Cấp 5 (Nâng cao) — Quen hóa, phục hồi & dự đoán định kỳ (`habituation`), kèm mở rộng với `physarum`

1. **Chọn mô phỏng/preset:** `slime_mold` → preset `Habituation & Memory` (Mode = `memory`: thức ăn tại `(0.85W, 0.5H)` bán kính 8; dải muối giữa `gx ∈ [W/2 − 4, W/2 + 4]`; đàn xuất phát tại `(0.34W, 0.5H)`).
2. **Tham số:** giữ `agents = 3500`, `stimulus_period = 30`, `time_scale = 1.0`; ghi chỉ số tại **30, 60, 90, 105, 120, 180, 300, 600 bước**. Reset; đổi `stimulus_period = 60` (ghi ở 180, 240 bước) và `time_scale = 2.0` (ghi ở 90 bước).
3. **Quan sát:** Trong 3 chu kỳ đầu (sốc khô 4 bước đầu mỗi chu kỳ: tốc độ giảm còn 0.4, không lắng đọng vết), `Habituation` tăng từ 0.000; tại **4 bước cuối chu kỳ thứ 4** (chu kỳ 3, cửa sổ bỏ sốc), `Anticipation` nhảy lên **1.00** rồi tắt dần `×0.9` mỗi bước. Khi dải muối tắt trong 2 chu kỳ cuối của mỗi 8 chu kỳ, `Habituation` giảm nhẹ (phục hồi tự phát).
4. **Cơ chế:** Trong dải tiếp xúc `|gx − W/2| ≤ 14` và khi dải bật (`(steps/period) % 8 < 6`), `hab ← hab + 0.006·scale·(1 − hab)`; khi tắt, `hab ← hab − 0.002·scale·hab`; trọng số `repel` hiệu dụng giảm còn `1 − 0.9·hab`.
5. **Câu hỏi:** Vì sao `Habituation` tiệm cận chậm theo `(1 − hab)` thay vì nhảy vọt? Nhấn `R` sau khi đã quen tương ứng với phục hồi tự phát hay mất trí nhớ khi phân mảnh plasmodium?
6. **Mở rộng (`physarum`):** Mở mô phỏng `physarum`, chạy lần lượt `network` và `swirl`, theo dõi `Total Trail Mass` và `Heading Entropy`; rồi chọn `two_blobs` và kéo chuột trái nối hai cụm, sau đó kéo chuột phải cắt ngang. So sánh `physarum` (chỉ có trường vệt, không có `food`/`repel` tĩnh hay `maze` đồ thị) với `slime_mold`.

---

## 4. Mẹo & lỗi thường gặp

- **Kéo chuột đúng nút:** chuột trái = thức ăn (`food`), chuột phải = muối/chất xua (`repel`); nếu nhấn cả hai cùng lúc trong `slime_mold`, nút phải được ưu tiên. Ở `maze` và `streaming`, kéo chuột không có tác dụng.
- **Đừng đổi tham số làm reset giữa chừng:** `behavior_mode`, `agents`, `seed` sẽ đặt lại mô phỏng; muốn so sánh công bằng hãy giữ cố định `seed` và ghi lại số bước.
- **Quan sát đúng chỉ số theo chế độ:** `foraging` → `Trail Mass` & `Food Reached`; `maze` → `Active Veins` & `Path Length`; `streaming` → `Mean Flow`, `Flow Reversal`, `Sync Order`; `memory` → `Habituation` & `Anticipation`.
- **`decay` quá cao / `diffusion` quá thấp** làm mạch không kịp nối tới nguồn xa; `diffusion` quá cao làm nhòe vết và mất nét mạng.
- **`time_scale` quá lớn** có thể làm giảm độ ổn định số học ở bước Euler; hãy bắt đầu từ `1.0` rồi tăng dần tới `2.0–4.0`.
- **Mê cung khác nhau theo `seed`:** cấu trúc mê cung sinh từ `seed`, nên khi so sánh tham số hãy giữ nguyên `seed`.
- **Dùng Sổ thí nghiệm / Xuất CSV – PNG** để lưu ảnh và số liệu từng cấp độ; xem panel **Hiện tượng & Giải thích** ở cuối cột phải để đối chiếu lý thuyết ngay trên giao diện.

---

## 5. Liên kết tài liệu liên quan

- [docs/slime-mold-vi.md](slime-mold-vi.md) — cơ sở sinh học, 3 mô hình toán học (Jones 2010, Tero–Nakagaki, shuttle streaming), bảng tham số, chỉ số và tài liệu tham khảo.
- [docs/slime-mold-lab-vi.md](slime-mold-lab-vi.md) — 5 bài thực hành chi tiết kèm mẫu bảng dữ liệu và câu hỏi thảo luận.
- [docs/sims-vi/slime_mold.md](sims-vi/slime_mold.md) — tham chiếu nhanh tham số, preset, chỉ số và hạn chế của `slime_mold`.
- [docs/sims-vi/physarum.md](sims-vi/physarum.md) — tham chiếu mô phỏng `physarum` (5 preset mạng đa tác nhân).
- [docs/slime-mold-faq-vi.md](slime-mold-faq-vi.md) — câu hỏi thường gặp riêng về nấm nhầy trong Aether.
- [docs/huong-dan-vi.md](huong-dan-vi.md) — hướng dẫn giao diện, phím tắt và tương tác chuột của Aether.
