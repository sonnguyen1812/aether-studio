# Câu hỏi thường gặp (FAQ) — Nấm nhầy *Physarum polycephalum* trong Aether

> Tài liệu hỏi–đáp bổ trợ cho [slime-mold-vi.md](slime-mold-vi.md), bám sát mã nguồn `crates/aether-core/src/sims/slime_mold.rs` (`slime_mold`, lưới toroidal `160 × 120`, bảng màu `copper`).

---

## Sinh học & trực giác mô hình

### 1. Nấm nhầy có phải nấm thật không?
Không. *Physarum polycephalum* là **nấm nhầy thật (myxomycete)** thuộc họ Physaraceae, nhưng về phân loại hiện đại không thuộc giới Nấm (Fungi) mà thuộc nhóm amip/sinh vật đơn bào (Amoebozoa). Tên "nấm nhầy" chỉ mang tính lịch sử từ thời còn xếp vào nấm. Giai đoạn sinh dưỡng của nó là **plasmodium** — một khối nguyên sinh chất đa nhân không vách ngăn (coenocytic/syncytium), lan thành mạng ống anastomosing gồm vùng đầu dàn mỏng và các mạch dẫn liên tục tái cấu trúc.

### 2. Vì sao không có não mà giải được mê cung?
Vì "tính toán" của plasmodium nằm trong **mạng vận chuyển và động lực dòng chảy**, không nằm trong hệ thần kinh: các mạch ống nối vòng theo bảo toàn khối lượng kiểu Kirchhoff, còn dòng nguyên sinh chất (shuttle streaming) làm củng cố các tuyến dẫn nhiều và tiêu biến các nhánh ít dùng. Trong Aether, cơ chế này được biểu diễn bằng mạng độ dẫn thích nghi Tero–Nakagaki (`maze`) thay vì một tác tử trung tâm.

### 3. Aether mô phỏng 4 chế độ thế nào?
Chọn qua tham số `behavior_mode` (hoặc 5 preset: `foraging_network`, `chemotaxis`, `maze`, `shuttle`, `habituation`):
- **`foraging` (Foraging Network):** đa tác nhân Jones (2010), mặc định 3500 tác nhân (500–8000), 3 cảm biến (`sensor_offset = 9`, `sensor_angle_deg = 22.5°`, `turn_angle_deg = 45°`), lắng đọng vết, khuyếch tán 5 điểm và phân rã. Có 3 nguồn thức ăn bán kính 7 ở `(0.22W, 0.28H)`, `(0.78W, 0.30H)`, `(0.50W, 0.78H)`.
- **`maze` (Maze Solver — Tero):** mạng độ dẫn thích nghi trên mê cung `48 × 32` sinh bằng DFS backtracker, braid ~35% tường để có vòng và đường thay thế; nguồn `(1, 1)` và điểm hút `(45, 29)`.
- **`streaming` (Shuttle Streaming):** lưới `16 × 12` (192 nút, 356 cạnh), bán kính ống `r`, áp suất Kirchhoff/Poiseuille, sóng áp dao động, ghép pha Kuramoto (`K = 0.8`) và thích nghi bán kính theo ứng suất cắt.
- **`memory` (Memory & Habituation):** lõi PTS như `foraging` với một nguồn thức ăn tại `(0.85W, 0.5H)` và dải `repel` 9 cột ở giữa, kèm lịch kích thích chu kỳ, quen và phục hồi tự phát.

### 4. Các chế độ `foraging` và `memory` dùng chung cơ chế nào?
Cùng lõi `step_pts` trên lưới toroidal `160 × 120` (`scale = clamp(dt * 60, 0.25, 2.0) * time_scale`):
- **Cảm biến:** giá trị tại từng trong 3 điểm là `trail*(1 + 2*food) - 3*repel*(1 - 0.9*hab)`.
- **Đánh lái:** trước lớn nhất → đi thẳng; cả hai bên lớn hơn trước → quay ngẫu nhiên `±turn_angle_deg`; còn lại quay về phía cảm biến lớn hơn.
- **Lắng đọng:** cộng `(1 + 0.5*food) * scale` vào ô đích (kẹp tối đa `40.0`); không lắng đọng khi đang phòng vệ.
- **Trường vết:** làm mờ 5 điểm `(4c + l + r + u + d)/8` theo `diffusion` (mặc định `0.35`), rồi nhân `clamp(1 - decay*scale, 0, 1)` (mặc định `decay = 0.04`).

### 5. Chế độ `foraging` khác preset `chemotaxis` ở đâu?
Preset `chemotaxis` chạy cùng chế độ `foraging` nhưng thêm một tường xua đuổi `repel = 1.0` thẳng đứng gồm 6 cột `gx ∈ [W/2 − 3, W/2 + 2]` chia đôi lưới. Nhờ vậy có thể quan sát hóa hướng âm (tác nhân vòng qua hoặc né tường) so với mạng kiếm ăn cơ bản.

---

## Cơ chế từng chế độ

### 6. Vì sao mê cung hội tụ về đường ngắn nhất?
Ban đầu mọi cạnh đều có độ dẫn `d = 1.0` và độ dài ngẫu nhiên `len ∈ [1.0, 1.15)`. Mỗi bước, 30 vòng SOR (`ω = 1.5`) giải áp suất với `p[src] → 1`, `p[sink] = 0`, cho lưu lượng `Q = (d/len) Δp`. Sau đó độ dẫn cập nhật theo:
`dD/dt = |Q|^γ − μD` (rời rạc hóa: `d ← clamp(d + 0.08*scale*(gain − μd), 1e-4, 200)`, với `gain = min((|Q|/q_ref)^γ, 50)`).
Vì `γ = 1.8 > 1` là phản hồi dương phi tuyến, cạnh có lưu lượng chuẩn hóa cao được củng cố nhanh hơn, hút thêm dòng và thắng thế (bifurcation); các nhánh vòng thừa bị teo do `−μD` (`μ = 0.35`). Kết quả là mạng active (cạnh `d ≥ 0.15 * max_d`) co về tuyến ngắn nhất nối nguồn–hút. Nếu giảm `flow_gamma` về `1.0`, mạng phân tán nhiều nhánh hơn; tăng `mortality` làm mạch teo nhanh hơn.

### 7. Chế độ `streaming` tạo dòng chảy con thoi và lan sóng bằng cách nào?
Mỗi nút `i` có pha `φ_i` và tần số riêng `ω_i ≈ 2π/60` (±5%). Nguồn áp dao động hình sin `src_i = -0.6 * ω_i * cos(φ_i) * (0.4 + 0.6*x)` với `x = (i % 16) / 15` (tăng dần từ trái sang phải). Độ dẫn Poiseuille `c = r^4` dùng 20 vòng SOR (hệ số giãn `1.4`, neo `p[0] = 0`) để tính `Q = c(p_u − p_v)`. Bán kính ống thích nghi theo ứng suất cắt `τ = |Q|/(r^3 + 0.05)`: `r ← clamp(r + 0.02*scale*(τ − 0.4r), 0.15, 2.2)`. Pha đồng bộ theo Kuramoto `dφ_i = ω_i + 0.8 * Σ sin(φ_j − φ_i) / deg(i)`.

### 8. Các chỉ số Flow Reversal, Sync Order, Habituation, Anticipation nghĩa là gì?
- **`Flow Reversal`** (chế độ `streaming`): `clamp(h_net / h_abs, -1.0, 1.0)` trên các cạnh ngang của lưới `16 × 12`, với `h_net = Σ q_e`, `h_abs = Σ |q_e|` (`0.0` nếu `h_abs ≤ 1e-12`). Giá trị dương/âm cho biết chiều dòng ngang tổng đang chảy trái→phải hay phải→trái; đổi dấu qua lại mô tả dòng chảy con thoi.
- **`Sync Order`** (chế độ `streaming`): tham số trật tự Kuramoto `|Σ e^{iφ_i}| / 192 ∈ [0, 1]`. Càng gần `1` thì 192 bộ dao động co bóp càng cùng pha, tạo sóng dòng chảy toàn mạng.
- **`Habituation`** (chế độ `memory`): trung bình mảng `hab ∈ [0, 1]` của các tác nhân; càng cao thì trọng số xua đuổi của dải muối càng giảm theo `1 - 0.9*hab` (tối đa giảm 90%).
- **`Anticipation`** (chế độ `memory`): `1.0` trong cửa sổ `withheld_window` (4 bước cuối chu kỳ 4), `0.0` khi `cycle < 3`, sau đó suy giảm `×0.9` mỗi bước. Đây là chỉ báo cửa sổ dự đoán định kỳ cố định, chưa phải quá trình học pha thích nghi.

### 9. Chế độ `memory` mô phỏng quen và dự đoán định kỳ thế nào?
Thời gian chia theo `period = max(round(stimulus_period), 5)` (mặc định `30` bước), `cycle = steps / period`, `pos = steps % period`:
- `pulse` (3 chu kỳ đầu, 4 bước đầu mỗi chu kỳ) và `withheld_window` (4 bước cuối chu kỳ 4) là pha phòng vệ: tốc độ giảm còn `0.4`, ngừng lắng đọng vết.
- Dải muối bật ở 6 chu kỳ đầu và tắt ở 2 chu kỳ kế tiếp trong mỗi chu kỳ 8 (`(steps/period) % 8 < 6`).
- Khi ở trong vùng `|x − W/2| ≤ 14` và dải đang bật: `hab += 0.006*scale*(1 − hab)`; khi dải tắt (giai đoạn nghỉ): `hab -= 0.002*scale*hab` — chính là **phục hồi tự phát**.

---

## Tương tác & giới hạn

### 10. Cách thêm thức ăn hoặc muối (chất xua đuổi) bằng chuột?
Trên cửa sổ mô phỏng, chỉ xử lý sự kiện `Down` và `Move` (hỗ trợ giữ chuột và kéo để vẽ):
- **Chuột trái (`buttons & 1`):** đóng dấu `food` bán kính `8.0` ô lưới, biên độ `+1.0` (trường kẹp `[0, 2]`).
- **Chuột phải (`buttons & 2`):** đóng dấu `repel` bán kính `8.0` ô lưới, biên độ `+1.0` — dùng làm "muối" xua đuổi. Nếu bấm cả hai phím, chuột phải được ưu tiên.
Tọa độ chuột được ánh xạ `gx = x / width * 160`, `gy = y / height * 120`. Tương tác chuột bị **vô hiệu hóa** trong `maze` và `streaming`.

### 11. Mô hình Aether có những hạn chế nào?
- **Kích thước cố định & biên tuần hoàn:** `foraging`/`memory` cố định `160 × 120` toroidal (bò vòng biên); `maze` cố định `48 × 32`; `streaming` cố định `16 × 12`, không co giãn theo cửa sổ.
- **Rời rạc hóa đơn giản:** khuyếch tán dùng khuôn 5 điểm `(4c+l+r+u+d)/8` thay vì Laplacian đầy đủ; áp suất giải bằng SOR số vòng cố định (30 vòng ở `maze`, 20 vòng ở `streaming`) chứ không hội tụ chính xác.
- **Mê cung rút gọn:** chỉ một cặp nguồn–hút cố định `(1,1) → (45,29)`, `d` kẹp `[1e-4, 200]`, `gain` kẹp `50.0`, chuẩn hóa theo `q_ref` trung bình mỗi bước; không hỗ trợ nhiều nguồn, vật cản tùy ý hay chuột.
- **Streaming hiện tượng học:** nguồn áp hình sin giả định sẵn; chưa mô phỏng sóng co bóp lan truyền trong không gian hay đàn hồi thành ống.
- **Trí nhớ đơn giản hóa:** `hab` lưu riêng theo từng tác nhân (không lưu trong mạng mạch), chỉ cập nhật trong dải `|x − W/2| ≤ 14`; `anticipation` là cửa sổ cố định `cycle == 3`.
- **Chuột:** chỉ đóng dấu `food`/`repel`, không thêm/xóa cạnh mạng trực tiếp.

---

## Nghiên cứu gốc & đọc thêm

### 12. Nghiên cứu gốc nào làm nền tảng và đọc thêm ở đâu?
- **Nghiên cứu gốc:**
  - Nakagaki, Yamada & Tóth (2000, *Nature*) — giải mê cung không thần kinh.
  - Tero, Kobayashi & Nakagaki (2007, *J. Theor. Biol.*) — mô hình mạng dòng thích nghi; Tero et al. (2010, *Science*) — mạng tối ưu kiểu tàu Tokyo.
  - Jones (2010, *Artificial Life*) — mô hình đa tác nhân PTS.
  - Boisseau et al. (2016, *Proc. R. Soc. B*) & Boussard et al. (2019, *Phil. Trans. R. Soc. B*) — habituation; Saigusa et al. (2008, *PRL*) & Reid et al. (2012, *Proc. R. Soc. B*) — dự đoán định kỳ và trí nhớ ngoại hóa.
  - Kuramoto (1984); Kamiya (1950) — đồng bộ pha và dòng nguyên sinh chất.
- **Đọc thêm trong repo:** [slime-mold-vi.md](slime-mold-vi.md) (tổng quan sinh học, toán học và bảng tham số đầy đủ), `crates/aether-core/src/sims/slime_mold.rs` (mã nguồn chuẩn) và `docs/simulations-extended.md`.
