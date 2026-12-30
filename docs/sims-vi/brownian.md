# Chuyển động Brown & Langevin (`brownian`)

> Danh mục: Thống kê (Statistical) · Phương trình: `dx = (v_drift - (k/γ)x + v_active) dt + √(2kT/γ) dW ; MSD(t) = 4Dt, D = kT/γ`

## 1. Hiện tượng quan sát được trên màn hình

Trên nền tối, hàng chục đến hàng trăm hạt nhỏ (chấm sáng màu đồng, hoặc màu xanh lam khi bật tự đẩy) thực hiện chuyển động ngẫu nhiên hỗn loạn quanh tâm màn hình. Mỗi hạt để lại một vệt mờ dần về phía đuôi, cho thấy quỹ đạo khuếch tán không trơn mà gấp khúc liên tục ở mọi tỉ lệ. Ban đầu các hạt được rải ngẫu nhiên trong một đĩa bán kính `0,08 · min(rộng, cao)` quanh tâm.

- Khi bật bẫy quang học (`k > 0`), xuất hiện một vòng tròn xanh mờ quanh tâm (bán kính hiển thị `max(18√(T/k), 14) px`) và các hạt bị giam, dao động quanh tâm thay vì tản ra xa.
- Khi có dòng trôi (`drift_x`, `drift_y`), cả đám hạt dịch chuyển theo hướng đó nhưng vẫn giữ chuyển động ngẫu nhiên chồng lên trên.
- Khi bật tự đẩy (`active_speed > 0`), hạt chuyển sang màu xanh lam, di chuyển có hướng ổn định hơn trong thời gian ngắn rồi đổi hướng dần do khuếch tán góc.
- Giữ và kéo chuột trên vùng mô phỏng tạo một xoáy hút hạt về phía con trỏ (lực hướng tâm cộng thành phần tiếp tuyến).
- Góc trên bên phải là đồ thị nhỏ MSD(t): đường cam là MSD đo được, đường xanh lam là đường lý thuyết `4Dt` tính tại thời điểm hiện tại; hai trục tự co giãn theo `max(4D·t, MSD_max) · 1,15`.

## 2. Cơ chế vật lý / toán học (theo code)

Mô hình là phương trình Langevin quá tải (overdamped) 2 chiều, rời rạc hóa bằng sơ đồ Euler–Maruyama. Với mỗi hạt `i`, tại bước thời gian `dt`:

1. **Lực cản & nhiệt**: `g = max(γ, 0,05)`, biên độ nhiễu `noise_s = √(2T·dt / g)`. Hai thành phần nhiễu Gauss độc lập `noise_s · N(0,1)` được cộng vào `x` và `y` (số ngẫu nhiên sinh bởi SplitMix64 + Box–Muller). Điều này tương đương `√(2kT/γ) dW` với `k_B = 1`.
2. **Dòng trôi**: cộng hằng số vận tốc `(drift_x, drift_y)` vào lực suy ra vận tốc.
3. **Bẫy điều hòa**: lực kéo về tâm màn hình `(cx, cy)`: `- (k/γ)·(x - cx)` và `- (k/γ)·(y - cy)`.
4. **Tự đẩy (hạt chủ động)**: nếu `v_active = v0 > 0`, hướng `θ` của hạt khuếch tán góc `θ += √(2·D_r·dt)·N(0,1)` với `D_r = 0,4 + 0,015·v0`, rồi cộng vận tốc `v0·(cos θ, sin θ)`. Hạt có màu xanh lam khi `v0 > 0`.
5. **Con trỏ** (khi nhấn giữ chuột): với `(px, py) = (pointer − hạt)`, cộng `(2,2·px − 1,1·py, 2,2·py + 1,1·px)` — hút về con trỏ kèm xoáy tiếp tuyến.
6. **Cập nhật**: `x ← clamp(x + fx·dt + nhiễu, 4, rộng − 4)` (tương tự cho `y`). `dt` lấy từ tham số `dt` của mô phỏng (mặc định 0,016 ≈ 1/60 s), không phụ thuộc `dt` truyền vào `step()`.
7. **Đo lường**: mỗi bước tính `MSD = (1/N) Σ |r_i(t) − r_i(0)|²` so với vị trí sinh ban đầu `(x0, y0)`; tốc độ trung bình làm mượt theo `mean_speed = 0,9·cũ + 0,1·mới`. Cứ 12 bước ghi `(t, MSD)` vào lịch sử (giữ tối đa 240 điểm). Vệt đường đi lưu tối đa `trail_length` điểm gần nhất (`0` = tắt vệt).

Kết quả lý thuyết khớp với META: với khuếch tán tự do trong 2D, `MSD(t) = 4Dt` với `D = kT/γ` (ở đây `k_B = 1`). Với bẫy điều hòa không biên, phân bố dừng là Boltzmann `∝ exp(-k r²/(2T))`, cho `⟨r²⟩ = 2T/k` và `Trap energy = ½k⟨r²⟩ → T`.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Nhãn (VI) | Miền giá trị (bước) | Mặc định | Ý nghĩa |
|---|---|---|---|---|
| `particle_count` | Số hạt | 10–300 (1) | 120 | Số hạt Langevin (làm tròn, kẹp 10–300) |
| `temperature` | Nhiệt độ T | 0–20 (0,1) | 6,0 | Nhiệt độ nhiễu; `T = 0` tắt nhiễu nhiệt |
| `drag` | Hệ số cản γ | 0,1–4,0 (0,05) | 0,6 | Hệ số cản; `D = T/γ`, γ lớn làm hạt chậm và khuếch tán yếu |
| `drift_x` | Dòng trôi X | −80–80 (1) | 0,0 | Vận tốc trôi theo trục x (px/s) |
| `drift_y` | Dòng trôi Y | −80–80 (1) | 0,0 | Vận tốc trôi theo trục y (px/s) |
| `trap_strength` | Độ mạnh bẫy quang k | 0–6 (0,05) | 0,0 | Độ cứng bẫy điều hòa quanh tâm; `0` = tắt bẫy |
| `active_speed` | Tốc độ tự đẩy | 0–120 (1) | 0,0 | Tốc độ tự đẩy `v0`; `> 0` bật hạt chủ động (màu xanh lam) |
| `trail_length` | Độ dài vệt | 0–80 (1) | 40 | Số điểm vệt giữ lại; `0` xóa vệt |
| `dt` | Bước thời gian | 0,002–0,05 (0,001) | 0,016 | Bước thời gian mỗi khung hình (code kẹp 0,001–0,05) |
| `seed` | Hạt giống | 1–99999 (1) | 1337 | Hạt giống RNG; thay đổi sẽ reset mô phỏng (tái lập được) |

Các preset (`apply_preset` đặt lại tham số mặc định rồi ghi đè và gọi `reset()`):

| id | Tên (VI) | Tham số đặc trưng |
|---|---|---|
| `free_diffusion` | Khuếch tán tự do | Mặc định: 120 hạt, `T=6`, `γ=0,6`, không bẫy/trôi/tự đẩy, vệt 40 |
| `optical_trap` | Bẫy quang học | `k=3,5`, `T=4`, `γ=0,8`, 100 hạt |
| `drift_flow` | Dòng trôi | `drift_x=30`, `T=4`, `γ=0,7`, 120 hạt |
| `active_matter` | Vật chất chủ động | `active_speed=55`, `T=3`, `γ=0,8`, 160 hạt |
| `colloid_mix` | Hỗn hợp keo | `T=5`, `γ=0,9`, `active_speed=14`, `k=0,35`, 200 hạt, vệt 50 |

## 4. Chỉ số đo lường (metrics) và cách đọc

| Chỉ số | Công thức trong code | Cách đọc |
|---|---|---|
| `MSD` (px²) | Trung bình `|r_i(t) − r_i(0)|²` trên mọi hạt | Tăng tuyến tính theo thời gian với khuếch tán tự do; bão hòa khi có bẫy; cong lên khi có trôi/tự đẩy |
| `Diffusion D` (px²/s) | `T / max(γ, 0,05)` | Hệ số khuếch tán lý thuyết dùng cho đường xanh `4Dt`; so độ dốc đường cam với `4D` |
| `Mean speed` (px/s) | Trung bình `|Δr|/dt`, làm mượt EMA `0,9/0,1` | Tốc độ dịch chuyển thực tế trung bình; tăng theo `√T` và `v0` |
| `Trap energy` | `½·k·⟨r²⟩` (r tính từ tâm màn hình) | Bằng 0 khi `k=0`; có bẫy thì tiến dần tới `T` (theo phân bố Boltzmann 2D) |
| `Steps` | Số bước đã thực hiện | Thời gian mô phỏng `t = Steps · dt` |

Đồ thị nhỏ góc trên phải vẽ đường lý thuyết `4Dt` màu xanh lam và đường `MSD` đo được màu cam. Chỉ số chính (`primary_metric`) là `MSD`.

## 5. Thí nghiệm gợi ý

**Thí nghiệm 1 — Kiểm chứng `MSD = 4Dt` và vai trò của T, γ.**
Chọn preset `free_diffusion` (T=6, γ=0,6 → D=10 px²/s). Chạy vài giây, so độ dốc đường cam với đường xanh lam `4Dt`. Sau đó tăng `temperature` lên 12 hoặc tăng `drag` lên 1,2 rồi quan sát lại độ dốc và chỉ số `Diffusion D`.
*Quan sát*: MSD vẫn gần tuyến tính nhưng độ dốc thay đổi tỉ lệ thuận với `D = T/γ` (khi T gấp đôi, D gấp đôi).
*Câu hỏi*: Tại sao `γ` ở mẫu số (cản lớn làm khuếch tán chậm) trong khi nhiễu nhiệt lại có `√(1/γ)`?

**Thí nghiệm 2 — Giam hạt bằng bẫy quang học.**
Chuyển sang preset `optical_trap` (`k=3,5`, `T=4`, `γ=0,8`). Theo dõi vòng tròn bẫy quanh tâm, đường MSD cam và chỉ số `Trap energy`. Sau đó hạ `trap_strength` xuống 0,5 rồi 0 rồi so sánh; thử tăng `T` lên 12.
*Quan sát*: khi `k > 0`, MSD bão hòa thay vì tăng mãi, `Trap energy` tiến gần giá trị `T` (≈ 4 với preset); vòng bẫy to ra khi `T/k` lớn; hạ `k → 0` thì quay lại khuếch tán tự do.
*Câu hỏi*: Vì sao `Trap energy` ở cân bằng xấp xỉ `T` mà không phụ thuộc `k`?

**Thí nghiệm 3 — Hạt chủ động vs dòng trôi.**
So sánh preset `active_matter` (`v0=55`, `T=3`, `γ=0,8`, hạt màu xanh lam) với `drift_flow` (`drift_x=30`, `T=4`, `γ=0,7`, hạt màu đồng). Thử tăng/giảm `active_speed` (ví dụ 14 trong `colloid_mix` so với 55) và quan sát vệt đường đi, `Mean speed` và độ lệch của MSD cam so với đường xanh `4Dt`.
*Quan sát*: ở `active_matter`, hạt bơi có hướng trong thời gian ngắn nên MSD vượt xa đường `4Dt` (chế độ siêu khuếch tán/ballistic ở thời gian ngắn); ở `drift_flow`, cả đám trôi đều một hướng và MSD cũng cong lên do thành phần `(v_drift·t)²`.
*Câu hỏi*: Làm sao phân biệt chuyển động tự đẩy với dòng trôi đồng nhất chỉ bằng đồ thị MSD và hình dạng vệt?

## 6. Hạn chế của mô hình

- **Quá tải (overdamped)**: bỏ qua quán tính `m·dv/dt`, chỉ đúng khi lực cản chi phối.
- **Euler–Maruyama bậc 1**: cần `dt` đủ nhỏ so với thang `γ/k` và `1/D_r`; `dt` lớn gây sai lệch phân bố và bước nhảy thô.
- **Biên kẹp cứng** `[4, rộng−4] × [4, cao−4]`: hạt chạm biên bị giữ lại, làm MSD bão hòa giả tạo khi chạy lâu, `T` cao hoặc `drift`/`v0` lớn.
- **Hạt không tương tác**: không va chạm cứng hay lực đẩy loại trừ giữa các hạt; preset `colloid_mix` chỉ trộn tham số, không phải hệ keo va chạm.
- **MSD một gốc thời gian** (`t = 0`) với `N` hữu hạn nên dao động thống kê rõ; không lấy trung bình trượt theo thời gian.
- `k_B = 1`, đơn vị là pixel và giây; lực con trỏ chỉ là hiệu ứng minh họa, không thuộc mô hình vật lý.
