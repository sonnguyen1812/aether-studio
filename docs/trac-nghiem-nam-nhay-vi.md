# Trắc nghiệm Nấm nhầy *Physarum polycephalum* và mô hình `slime_mold` trong Aether

Bộ 20 câu hỏi (14 trắc nghiệm A–D và 6 câu tự luận ngắn) về sinh học *Physarum polycephalum* và mô hình 4 chế độ của Aether trong `crates/aether-core/src/sims/slime_mold.rs`, bám sát [slime-mold-vi.md](slime-mold-vi.md). Đáp án và giải thích ngắn ở cuối tài liệu.

---

## Phần I. Sinh học *Physarum polycephalum*

**Câu 1.** Giai đoạn sinh dưỡng của *Physarum polycephalum* có đặc điểm cấu trúc nào?
A. Tập hợp các tế bào đơn nhân có vách ngăn · B. Khối nguyên sinh chất đa nhân không vách ngăn (plasmodium / syncytium) · C. Sợi nấm đa bào có vách chitin · D. Khuẩn lạc vi khuẩn cộng sinh

**Câu 2.** Hiện tượng "shuttle streaming" trong ống mạch của plasmodium do cơ chế nào tạo ra và có đặc trưng điển hình gì?
A. Khuếch tán thụ động của nước, chu kỳ ~1 giây · B. Sóng co bóp của bộ khung actin–myosin ở thành ống tạo chênh áp, tốc độ đỉnh ~1 mm/s và chu kỳ đảo chiều ~90 giây · C. Dòng đối lưu nhiệt, chu kỳ ~10 phút · D. Bơm ion Na⁺/K⁺, chu kỳ ~24 giờ

**Câu 3.** Khi gặp ánh sáng xanh lam hoặc NaCl ở nồng độ gây hại, plasmodium phản ứng thế nào?
A. Hóa hướng dương và hướng quang dương · B. Hóa hướng âm / tránh ánh sáng xanh (photoavoidance) · C. Tăng tốc độ phân bào bào tử ngay lập tức · D. Đóng băng chuyển động vĩnh viễn

**Câu 4.** Thí nghiệm mê cung năm 2000 của Nakagaki, Yamada & Tóth (*Nature*) chứng minh điều gì?
A. Plasmodium có hệ thần kinh trung tâm · B. Plasmodium lan khắp mê cung rồi rút nhánh thừa, giữ lại đường ngắn nhất nối hai nguồn thức ăn · C. Plasmodium luôn chọn đường dài nhất · D. Plasmodium chỉ sống được trong môi trường có ánh sáng

**Câu 5.** Hiện tượng "quen" (habituation) ở *Physarum* (Boisseau et al. 2016) biểu hiện thế nào và có đặc trưng gì khi ngừng kích thích?
A. Plasmodium tăng mãi phản ứng né tránh; không bao giờ phục hồi · B. Sau nhiều lần tiếp xúc với kích thích vô hại lặp lại, plasmodium băng qua nhanh hơn; ngừng kích thích một thời gian thì phản ứng né tránh ban đầu quay lại (phục hồi tự phát) · C. Plasmodium chết sau lần tiếp xúc đầu · D. Plasmodium học bằng cách tạo synapse thần kinh

**Câu 6.** Saigusa et al. (2008) và Reid et al. (2012) phát hiện khả năng "dự đoán" nào ở *Physarum*?
A. Dự đoán vị trí mê cung trước khi nhìn thấy · B. Hướng về phía nguồn thức ăn trước giờ cho ăn nếu thức ăn xuất hiện theo chu kỳ đều đặn · C. Dự đoán nhiệt độ môi trường · D. Đếm số bào tử

## Phần II. Mô hình Jones 2010 (chế độ `foraging`)

**Câu 7.** Trong mô hình đa tác nhân Jones 2010, mỗi tác nhân lấy mẫu trường vết $\Phi$ tại ba cảm biến nào?
A. Trái, phải, sau · B. Trước ($\theta$), trái ($\theta-\alpha$) và phải ($\theta+\alpha$) cách vị trí hiện tại `sensor_offset` ô · C. Trên, dưới, giữa · D. Chỉ một cảm biến phía trước

**Câu 8.** Trong `step_pts` của Aether, giá trị cảm nhận tại một ô được tính theo công thức nào?
A. `trail + food - repel` · B. `trail*(1 + 2*food) - 3*repel*(1 - 0.9*hab)` · C. `trail*food/repel` · D. `food - 0.5*trail`

**Câu 9.** Quy tắc đánh lái nào được dùng khi cả hai cảm biến trái và phải đều lớn hơn cảm biến trước?
A. Giữ nguyên hướng · B. Quay ngẫu nhiên $\pm\Delta\theta$ (xác suất 50/50) · C. Quay ngược 180° · D. Dừng lại một bước

**Câu 10.** Trường vết `trail` trên lưới toroidal 160 × 120 được làm mờ và phân rã mỗi bước theo cách nào?
A. Blur 5 điểm `(4c + l + r + u + d)/8` trộn theo `diffusion`, rồi nhân `clamp(1 - decay*scale, 0, 1)` · B. Blur Gaussian 9×9 rồi nhân `decay` · C. Không bao giờ phân rã · D. Xóa sạch toàn bộ trường sau mỗi bước

## Phần III. Bộ giải mê cung Tero–Nakagaki (chế độ `maze`)

**Câu 11.** Phương trình cập nhật độ dẫn trong mô hình Tero–Nakagaki (2007) là gì, và khi $\gamma > 1$ gây ra hiện tượng gì?
A. $dD/dt = \mu D - |Q|^\gamma$; mạng giữ đều mọi nhánh · B. $dD/dt = |Q|^\gamma - \mu D$; phản hồi dương phi tuyến làm một mạch thắng thế, các mạch yếu teo về 0 (bifurcation) · C. $D = \text{const}$; không có chọn lọc mạch · D. $dD/dt = Q^2$; mọi mạch tăng vô hạn

**Câu 12.** Trong `step_maze` của Aether, lưới mê cung `48 × 32` được sinh thế nào và nguồn–hút đặt ở đâu?
A. Mê cung hoàn hảo không có vòng; nguồn (0,0), hút (47,31) · B. DFS quay lui rồi braid phá ~35% tường nội bộ (`rand < 0.35`) tạo vòng; nguồn `src = (1,1)` và hút `sink = (45,29)` · C. Lưới ngẫu nhiên 50%; nguồn giữa lưới · D. Mê cung cố định viết sẵn trong mã

**Câu 13.** Trong `step_maze`, áp suất được giải bằng phương pháp số nào và dòng `Q` tính ra sao?
A. Giải chính xác Gauss; $Q = d \cdot \Delta p$ · B. 30 vòng SOR (`omega = 1.5`), Dirichlet `p[src] → 1`, `p[sink] = 0`; $Q_e = (d_e/len_e)(p_u - p_v)$ · C. 1 vòng lặp đơn; $Q = p_u + p_v$ · D. Mô phỏng Monte Carlo

## Phần IV. Shuttle Streaming (chế độ `streaming`)

**Câu 14.** Trong `step_stream`, độ dẫn thủy lực của mỗi cạnh và nguồn áp dao động được tính theo công thức nào?
A. $c_e = r_e^2$; nguồn hằng số · B. $c_e = r_e^4$ (Poiseuille); `src_i = -0.6 * omega_i * cos(phi_i) * (0.4 + 0.6*x)` · C. $c_e = r_e$; nguồn tuyến tính theo thời gian · D. $c_e = 1/r_e^4$; nguồn bằng 0

**Câu 15.** (Tự luận ngắn) Trình bày mô hình Kuramoto trong `step_stream`: công thức cập nhật pha, hằng số liên kết $K$, chỉ số `sync_order` và chỉ số `flow_reversal`.

**Câu 16.** (Tự luận ngắn) Nêu quy tắc thích nghi bán kính mạch `r_e` theo ứng suất cắt trong `step_stream` (công thức $\tau$, phương trình cập nhật, khoảng kẹp).

## Phần V. Trí nhớ, quen và dự đoán (chế độ `memory`)

**Câu 17.** Trong `step_pts(scale, true)` của chế độ `memory`, lịch kích thích gồm `pulse`, `withheld_window` và `strip_on` được định nghĩa ra sao?
A. `pulse`: `cycle < 3 && pos < 4`; `withheld_window`: `cycle == 3 && pos >= period - 4`; `strip_on`: `(steps/period) % 8 < 6` · B. Mọi chu kỳ đều bật · C. `pulse` chỉ ở chu kỳ 0; không có cửa sổ thiếu · D. `strip_on` luôn bằng false

**Câu 18.** Quen từng tác nhân `hab` trong chế độ `memory` tăng/giảm thế nào, và ảnh hưởng gì tới lực đẩy `repel`?
A. Không bao giờ thay đổi; `repel` giữ nguyên · B. Trong vùng `|gx - W/2| ≤ 14` và `strip_on`: `hab += 0.006*scale*(1 - hab)`; khi `!strip_on`: `hab -= 0.002*scale*hab` (phục hồi tự phát); trọng số repel hiệu dụng `1 - 0.9*hab` · C. `hab` tăng tuyến tính vô hạn không kẹp · D. `hab` chỉ phụ thuộc `seed`

**Câu 19.** (Tự luận ngắn) Giải thích phản ứng phòng vệ `defensive = pulse || withheld_window` trong `step_pts`: tốc độ, lắng đọng vết, và cách chỉ số `anticipation` được tính.

**Câu 20.** (Tự luận ngắn) Liệt kê 4 chế độ `behavior_mode` cùng chỉ số chính (`primary_metric`) tương ứng của mô phỏng `slime_mold`.

---

## Đáp án và giải thích

**Câu 1 – B.** Plasmodium là khối nguyên sinh chất đa nhân không vách ngăn (coenocytic/syncytium), lan thành mạng ống anastomosing với vùng đầu tăng trưởng và mạng mạch tái cấu trúc liên tục.

**Câu 2 – B.** Shuttle streaming do sóng co bóp actomyosin ở thành ống gây chênh áp dọc mạch; tốc độ đỉnh điển hình ~1 mm/s (khoảng 0.5–1.5 mm/s), chu kỳ đảo chiều cỡ ~90 giây (1–3 phút tùy mẫu).

**Câu 3 – B.** Plasmodium có hóa hướng âm với muối/chất độc và tính hướng quang âm (photoavoidance) với ánh sáng xanh lam/UV; trong Aether biểu diễn bằng trường `repel`.

**Câu 4 – B.** Nakagaki et al. (2000) cho thấy plasmodium rút lại các nhánh thừa và giữ đường ngắn nhất nối hai nguồn thức ăn — "tính toán" không thần kinh trong mạng sinh học.

**Câu 5 – B.** Boisseau, Vogel & Dussutour (2016) chứng minh habituation ở nấm nhầy; Boussard et al. (2019) liên hệ với thay đổi cấu trúc mạng; phục hồi tự phát khi ngừng kích thích và mất trí nhớ khi phân mảnh plasmodium cho thấy trí nhớ phân tán trong mạng.

**Câu 6 – B.** Saigusa et al. (2008, *Phys. Rev. Lett.*) và Reid et al. (2012) cho thấy plasmodium chủ động hướng về nguồn thức ăn trước giờ cho ăn theo chu kỳ; Aether mô phỏng bằng `stimulus_period` và `anticipation`.

**Câu 7 – B.** Ba cảm biến tại `sensor_offset` theo hướng $\theta$, $\theta-\alpha$ (`sensor_angle_deg`) và $\theta+\alpha$; mặc định $\alpha = 22.5°$, $s = 9$ ô, $\Delta\theta = 45°$.

**Câu 8 – B.** `sense = trail*(1 + 2*food) - 3*repel*(1 - 0.9*hab)`; lắng đọng `(1 + 0.5*food)*scale` (kẹp `40.0`), `hab` chỉ dùng trong chế độ `memory`.

**Câu 9 – B.** Khi `f < l && f < r`, tác nhân quay ngẫu nhiên `-ta` hoặc `+ta` với xác suất 50/50 (`rands[i] < 0.5`) để thoát bế tắc; còn lại quay về phía cảm biến lớn hơn.

**Câu 10 – A.** `blur = (4c + l + r + u + d)/8` (5 điểm trên lưới toroidal); `trail_next = (trail*(1 - diff) + blur*diff) * clamp(1 - decay*scale, 0, 1)` với `diff = clamp(diffusion, 0, 1)`.

**Câu 11 – B.** Tero, Kobayashi & Nakagaki (2007): $Q_{ij} = (D_{ij}/L_{ij})\Delta p_{ij}$ (Poiseuille), Kirchhoff $\sum Q_{ij}=0$ tại nút, $dD/dt = |Q|^\gamma - \mu D$; $\gamma > 1$ tạo bifurcation chọn lọc mạch (tham số `flow_gamma`, `mortality`).

**Câu 12 – B.** `build_maze` sinh DFS quay lui trên ô logic `23 × 15` rồi braid phá ~35% tường (`rand < 0.35`); `src = MW + 1 = (1,1)` và `sink = (MH-3)*MW + (MW-3) = (45,29)`; độ dài cạnh `len_e = 1.0 + 0.15*rand`.

**Câu 13 – B.** 30 vòng SOR với `omega = 1.5`, `b = 1.0` tại `src` và `0` ở nút khác (bỏ qua tường và `sink`); `Q_e = (d_e/len_e)*(p_u - p_v)`; cập nhật `d_e += 0.08*scale*(min(|Q_e|/q_ref)^γ, 50) - μ*d_e`, kẹp `[1e-4, 200]`.

**Câu 14 – B.** `c_e = r_e^4` (Poiseuille); lưới `16 × 12` (192 nút, 356 cạnh), `r_e` khởi tạo `0.8`, `omega_i ≈ 2π/60`, `src_i = -0.6 * omega_i * cos(phi_i) * (0.4 + 0.6*x)`; 20 vòng SOR giãn `1.4`, neo `p[0] = 0`.

**Câu 15 (tự luận).** `dphi_u = omega_u + 0.8 * Σ sin(phi_v - phi_u) / deg(u)` với hằng số liên kết $K = 0.8$ (trung bình theo bậc nút), cập nhật `new_phi = (phi + scale*dphi) mod 2π`; `sync_order = |Σ e^{iφ_i}| / SN ∈ [0,1]`; `flow_reversal = clamp(h_net/h_abs, -1, 1)` trên các cạnh ngang (`v == u+1` và `u % 16 + 1 < 16`), bằng `0.0` nếu `h_abs ≤ 1e-12`.

**Câu 16 (tự luận).** Ứng suất cắt $\tau = |Q_e| / (r^3 + 0.05)$; bán kính cập nhật `r_e ← clamp(r + 0.02*scale*(τ - 0.4*r), 0.15, 2.2)` — mạch dẫn nhiều nở ra, mạch ít dẫn co lại.

**Câu 17 – A.** `period = max(round(stimulus_period), 5)`, `cycle = steps/period`, `pos = steps % period`; `pulse = memory && cycle < 3 && pos < 4`; `withheld_window = memory && cycle == 3 && pos >= period - 4`; `strip_on = (steps/period) % 8 < 6`.

**Câu 18 – B.** Vùng tiếp xúc `in_strip = |gx - W/2| ≤ 14`; khi `strip_on` quen tăng bão hòa `hab += 0.006*scale*(1 - hab)`; khi `!strip_on` (2 chu kỳ nghỉ) phục hồi tự phát `hab -= 0.002*scale*hab`, kẹp `[0, 1]`; `repel_eff = 1 - 0.9*hab`; `habituation` là trung bình mảng `hab`.

**Câu 19 (tự luận).** Khi `defensive = pulse || withheld_window` bật, tốc độ giảm còn `0.4` (thay vì `1.0`) và tác nhân **không lắng đọng** vết vào `trail`; `anticipation = 1.0` trong `withheld_window`, `0.0` khi `cycle < 3`, còn lại suy giảm `×0.9` mỗi bước.

**Câu 20 (tự luận).** Bốn chế độ: `foraging` → `Trail Mass`; `maze` → `Active Veins`; `streaming` → `Mean Flow`; `memory` → `Habituation`. Cả bốn đều có preset tương ứng (`foraging_network`, `maze`, `shuttle`, `habituation`, thêm `chemotaxis`) và chỉ số phụ `Food Reached`, `Path Length`, `Flow Reversal`, `Sync Order`, `Anticipation`.
