# Poster một trang: *Physarum polycephalum* trong Aether

> Mô phỏng `slime_mold` (`crates/aether-core/src/sims/slime_mold.rs`) — 4 chế độ hành vi trên lưới toroidal `160 × 120` (`19 200` ô), bảng màu `copper`, RNG LCG 64-bit tất định theo `seed` (`mặc định 1337`), hệ số thời gian chung `scale = clamp(dt·60, 0.25, 2.0) · time_scale`.

---

## 1. Sinh học *Physarum polycephalum*

- **Syncytium (plasmodium):** khối nguyên sinh chất đa nhân không vách ngăn; lan rộng thành vùng đầu dạng quạt để thăm dò và mạng ống anastomosing tự tái cấu trúc (mạch hoạt động nở rộng, mạch ít dùng bị teo/hấp thụ).
- **Hóa hướng động:** hóa hướng dương với đường, peptone, yến mạch; hóa hướng âm với muối (NaCl), chất độc và ánh sáng xanh/UV.
- **Shuttle streaming:** dòng chảy con thoi tuần hoàn trong lòng ống do sóng co bóp actomyosin ở thành mạch; thực nghiệm ghi nhận tốc độ đỉnh ~1 mm/s và chu kỳ đảo chiều ~90 s (1–3 phút tùy mẫu), đường kính mạch tự thích nghi theo ứng suất cắt.
- **Trí nhớ & dự đoán:** quen (habituation) với kích thích vô hại lặp lại, phục hồi tự phát khi ngừng kích thích, mất trí nhớ một phần khi phân mảnh mạng (trí nhớ phân tán trong cấu trúc mạng), và dự đoán sự kiện dinh dưỡng định kỳ.

---

## 2. Bốn chế độ hành vi (`behavior_mode`)

| Chế độ | Mô hình lý thuyết | Thiết lập & cốt lõi trong mã |
|---|---|---|
| **Foraging Network** (`foraging`) | Jones (2010) PTS đa tác nhân + hóa hướng động/âm | `3500` tác nhân; 3 cảm biến (`sensor_angle = 22.5°`, `sensor_offset = 9`, `turn_angle = 45°`); cảm nhận `trail·(1 + 2·food) − 3·repel·(1 − 0.9·hab)`; lắng đọng `(1 + 0.5·food)·scale` kẹp `40.0`; blur 5 điểm `(4c+l+r+u+d)/8` trộn theo `diffusion` (`0.35`) rồi `× (1 − decay·scale)` (`decay = 0.04`). |
| **Maze Solver (Tero)** (`maze`) | Tero–Nakagaki (2007): Poiseuille + Kirchhoff + \(dD/dt = |Q|^\gamma - \mu D\) | Mê cung `48 × 32` (`23 × 15` ô logic, DFS + braid 35% tường), cạnh dài `len ∈ [1.0, 1.15)`, `src=(1,1)` → `sink=(45,29)`; 30 vòng SOR `ω = 1.5`; \(Q_e = (d_e/L_e)\Delta p\); chuẩn hóa `q_ref = max(Σ|Q|/E, 1e-9)`; `d ← clamp(d + 0.08·scale·(min((|Q|/q_ref)^γ, 50) − μd), 1e-4, 200)` với `γ = 1.8`, `μ = 0.35`. |
| **Shuttle Streaming** (`streaming`) | Peristalsis + Kirchhoff + Kuramoto | Đồ thị `16 × 12` (`192` nút, `356` cạnh), bán kính `r = 0.8`, pha `φ = 0.12x + 0.1(rand−0.5)`, `ω = (2π/60)(1 + 0.05(rand−0.5))`; nguồn áp `src = −0.6·ω·cos(φ)·(0.4 + 0.6x)`; độ dẫn Poiseuille `c = r⁴`, 20 vòng SOR giãn `1.4`, neo `p[0]=0`; ứng suất cắt `τ = |Q|/(r³+0.05)`, `r ← clamp(r + 0.02·scale·(τ − 0.4r), 0.15, 2.2)`; ghép Kuramoto `K = 0.8`. |
| **Memory & Habituation** (`memory`) | Quen (Boisseau 2016) + dự đoán định kỳ (Saigusa 2008 / Reid 2012) | Lõi PTS trên `160 × 120`; thức ăn bán kính 8 tại `(0.85W, 0.5H)`, dải `repel` 9 cột tại `gx ∈ [W/2−4, W/2+4]`, spawn `(0.34W, 0.5H)`; chu kỳ `period = stimulus_period` (`30`): `pulse` 3 chu kỳ đầu (4 bước đầu), `withheld_window` 4 bước cuối chu kỳ 4, `strip_on = (cycle % 8) < 6`; phòng vệ giảm tốc `0.4×` và ngừng lắng đọng; `hab` tăng `0.006·scale(1−h)` trong `|gx−W/2| ≤ 14`, giảm `0.002·scale·h` khi nghỉ (phục hồi tự phát). |

---

## 3. Preset, chỉ số đo lường & tương tác

- **5 preset (`PRESETS`):**
  - `foraging_network` — 3 nguồn thức ăn bán kính 7 tại `(0.22W, 0.28H)`, `(0.78W, 0.30H)`, `(0.50W, 0.78H)`; 3500 tác nhân phóng theo góc vàng `0.6180339` quanh tâm bán kính 12.
  - `chemotaxis` — như trên nhưng thêm tường đẩy `repel = 1.0` dày 6 cột `(W/2−3)..(W/2+3)` chia đôi lưới.
  - `maze` — Mê cung Tero–Nakagaki; `shuttle` — Shuttle Streaming; `habituation` — Habituation & Memory.
- **Chỉ số (`metrics`):**
  - `Trail Mass` (trung bình `trail` / độ dẫn `d` / bán kính `r`), `Food Reached` (tỉ lệ ô `food > 0.5` có `trail > 0.2`), `Active Veins` (ô `trail > 0.15` hoặc cạnh `d > 0.1·max_d && d > 1e-3`).
  - `Path Length` (BFS hop count qua cạnh `d ≥ 0.15·max_d`, fallback về đường ngắn nhất toàn mạng), `Mean Flow` (`q_ref` hoặc `Σ|Q|/E`), `Flow Reversal` (`clamp(h_net/h_abs, −1, 1)` trên cạnh ngang), `Sync Order` (`|Σe^{iφ}|/192`).
  - `Habituation` (trung bình `hab`), `Anticipation` (`1.0` trong `withheld_window`, `0.0` khi `cycle < 3`, sau đó `×0.9`/bước), `Steps`.
  - **Chỉ số chính:** `foraging → Trail Mass`, `maze → Active Veins`, `streaming → Mean Flow`, `memory → Habituation`.
- **Chuột (`pointer`):** chuột trái đóng dấu `food`, chuột phải đóng dấu `repel` (bán kính 8, biên độ 1.0, kẹp `[0, 2]`); bị vô hiệu hóa ở `maze` và `streaming`.

---

## 4. Mỗi chế độ minh họa gì?

- **Foraging / Chemotaxis:** tự tổ chức stigmergy — cạnh tranh lắng đọng và phân rã/khuyếch tán tạo dải băng mạch nối các nguồn thức ăn; tường `repel` minh họa vòng tránh và đánh đổi với `Food Reached`.
- **Maze:** với \(\gamma > 1\), hồi tiếp siêu tuyến \(d(|Q|^\gamma)/d|Q|\) tạo bifurcation chọn lọc: nhánh yếu bị \(-\mu d\) teo về sàn, mạng rút về đường tối ưu nối `src`–`sink` (tinh thần Nakagaki 2000) mà không cần hệ thần kinh.
- **Streaming:** dòng chảy đảo chiều con thoi (`Flow Reversal` đổi dấu), thích nghi bán kính theo ứng suất cắt, và đồng bộ pha toàn mạng qua `Sync Order` khi \(K = 0.8\) khóa các oscillator lệch tần ±2.5%.
- **Memory:** giảm phản ứng né tránh khi tiếp xúc lặp lại (`Habituation` tiệm cận 1), phục hồi trong 2 chu kỳ nghỉ, và cờ dự đoán trước cửa sổ thiếu kích thích (`Anticipation`).

---

## 5. Trung thành mô hình & hạn chế

| Khía cạnh | Điểm trung thành | Giới hạn chính |
|---|---|---|
| Lưới & thời gian | Rời rạc, tất định, chung `scale` | Cố định `160×120` / `48×32` / `16×12`; biên tuần hoàn ở chế độ lưới; không có đơn vị vật lý (ô ↔ mm, bước ↔ s). |
| `foraging` | 3 cảm biến, stigmergy, blur–decay đúng tinh thần Jones (2010) | Tác nhân là hạt điểm, không nội chất, không anastomosis hay tương tác cơ học; `food`/`repel` tĩnh, không tiêu thụ. |
| `maze` | Poiseuille, Kirchhoff, \(dD/dt = |Q|^\gamma - \mu D\) trung thành toán học cao | Chuẩn hóa `q_ref` mất thang tuyệt đối; SOR cố định 30 vòng không kiểm tra residual; chỉ 1 nguồn–hút, không tái tạo mạng đa nguồn Tokyo (Tero 2010); `Path Length` là hop count không khớp trọng số `len_e`. |
| `streaming` | \(c = r^4\), \(\tau \propto |Q|/r^3\), Kuramoto \(K = 0.8\) | Hiện tượng học: nguồn áp \(\cos(\phi)\) giả định sẵn, không có sóng lan truyền không gian hay đàn hồi thành ống; khóa pha mạnh xóa gradient pha; muộn chu kỳ cố định 60 bước. |
| `memory` | Quen + phục hồi tự phát định tính | `hab` lưu theo từng tác nhân thay vì cấu trúc mạng (không có mất trí nhớ phân mảnh như Boussard 2019); lịch cố định cứng; `anticipation` chỉ là cờ sự kiện cửa sổ, không học pha. |
| Tổng thể | Bốn kịch bản độc lập trong một mô phỏng | Bốn chế độ tách rời, reset khi đổi chế độ xóa toàn bộ trường; chưa có chuyển tiếp trạng thái giữa lõi PTS và đồ thị mạch. |

---

## 6. Thí nghiệm gợi ý

1. **Kiếm ăn cơ bản (`foraging_network`, 25–300 bước):** quan sát `Trail Mass > 0`, `Active Veins > 0` sau ~25 bước và `Food Reached` tăng về ~1.0 khi 3 nguồn được nối.
2. **Quét `decay` (0.01–0.15) & `diffusion` (0.05–0.8):** `decay` cao thu hẹp mạch (`Active Veins`, `Trail Mass` giảm); `diffusion` cao làm nhòe vết và giảm độ sắc nét mạng.
3. **Hóa hướng âm (`chemotaxis` vs `foraging_network`):** bật/tắt tường `repel` giữa lưới; so sánh vòng tránh và mức thay đổi `Food Reached`.
4. **Nhạy cảm biến (`sensor_angle_deg` 10°/22.5°/60°, `sensor_offset` 3/9/20):** quan sát chuyển đổi giữa mạng nhánh mịn và cụm vón cục.
5. **Bifurcation mê cung (`maze`, 120+ bước):** so sánh `flow_gamma` = 1.0 vs 1.8–2.2 và `mortality` 0.05–1.0; kiểm tra `Active Veins` rút giảm và `Path Length` hội tụ khi \(\gamma > 1\), mạng active vẫn nối `src`–`sink`.
6. **Shuttle streaming (`shuttle`, 60–120 bước):** theo dõi `Flow Reversal` đổi dấu, `Sync Order` tăng dần, `Mean Flow > 0`, `Trail Mass` (bán kính) ổn định trong `[0.15, 2.2]`.
7. **Quen & phục hồi (`habituation`):** chạy `stimulus_period = 30`, đo `Habituation` tăng trong 6 chu kỳ bật, giảm trong 2 chu kỳ nghỉ, và `Anticipation = 1.0` ở 4 bước cuối chu kỳ 4 rồi suy giảm `×0.9`.

---

## Tài liệu tham khảo chính

- Jones (2010), *Artificial Life* 16(2) · Nakagaki et al. (2000), *Nature* 407 · Tero et al. (2007), *J. Theor. Biol.* 244 · Tero et al. (2010), *Science* 327.
- Boisseau et al. (2016), *Proc. R. Soc. B* 283 · Boussard et al. (2019), *Phil. Trans. R. Soc. B* 374 · Saigusa et al. (2008), *PRL* 100 · Reid et al. (2012), *Proc. R. Soc. B* 279 · Kuramoto (1984).
- Tài liệu dự án: `docs/slime-mold-vi.md`, `docs/danh-gia-mo-hinh-nam-nhay-vi.md`.
