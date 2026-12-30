# Sóng và Giao thoa (`wave`)

Mô phỏng phương trình sóng 2D có tắt dần trên lưới sai phân hữu hạn, dùng để khảo sát giao thoa khe đôi Young, bể sóng gợn, mode dừng cộng hưởng, phản xạ ở góc tường và nguồn mặt sóng phẳng nhanh. Colormap mặc định: `cyanotype`.

## 1. Hiện tượng quan sát được trên màn hình

Bản đồ nhiệt thể hiện giá trị trường `u(x, y)` (độ lệch mặt nước / biên độ sóng) tại mỗi ô lưới: vùng sáng và vùng tối đối xứng quanh 0 (thang hiển thị `[-vmax, +vmax]`). Sóng phát ra từ nguồn điều hòa hoặc xung gõ ban đầu lan truyền với tốc độ `c`, phản xạ trên tường cứng hoặc rào chắn, bị hấp thụ dần ở lớp đệm sponge hoặc tắt dần theo `γ`. Với khe đôi, phía sau rào chắn xuất hiện các vân giao thoa: tia cực đại (cùng pha) và cực tiểu (ngược pha) xếp xen kẽ. Với biên phản xạ, sóng dội lại tạo hoa văn giao thoa giữa sóng tới và sóng phản xạ.

## 2. Cơ chế vật lý / toán học

Phương trình (từ `META`):

```
∂²u/∂t² + 2γ ∂u/∂t = c² ∇²u + S(x, y, t)
```

- **Rời rạc hóa** (`step_sub`): Laplacian 5 điểm `∇²u = u_l + u_r + u_u + u_d − 4u_center`. Cập nhật hiện theo:
  `u^{n+1} = [2u^n − (1 − γΔt) u^{n−1} + c²Δt² ∇²u^n] / (1 + γΔt)`.
- **Bước thời gian con**: `total_dt = clamp(dt, 0, 0.05) × time_scale`; số bước con `n_sub = clamp(ceil(c·total_dt / 0.45), 1, 64)`; `sub_dt = total_dt / n_sub`. Nhờ đó số Courant `c·sub_dt ≤ 0.45`, an toàn so với giới hạn ổn định 2D `1/√2 ≈ 0.707`.
- **Biên hấp thụ (`absorbing`)**: khung ngoài cùng là `WALL_SOLID` (Dirichlet `u = 0`); một dải đệm bề rộng `margin = clamp(min(w,h)/28, 10, 28)` ô là `WALL_SPONGE`, mỗi bước con nhân giá trị với `0.94` để hấp thụ sóng.
- **Biên phản xạ (`reflective`)**: không có sponge; khung ngoài sao chép đối xứng Neumann từ ô kề bên (`next[biên] = next[kề]`).
- **Rào chắn có khe (`barrier`)**: tường đứng tại `x ≈ 0.32w`, bề dày `max(round(min(w,h)/180), 2)` ô, chạy từ `y = 0.10h` đến `0.90h`. Hai khe (chế độ khe đôi) tại `y = 0.5h ± 0.17h`, mỗi khe nửa cao `0.045h`; chế độ khe đơn đặt một khe tại `y = 0.5h`. Điều kiện chọn khe đôi: `source_mode == "double" || preset == "double_slit"`.
- **Nguồn điều hòa** (cộng vào `next` sau mỗi bước con): `drive = source_amp × 1.9 × sub_dt × sin(2π f t)`.
  - `double`: hai đĩa tại `(0.16w, 0.36h)` và `(0.16w, 0.64h)`, bán kính `max(0.045h, 4)`, biên dạng parabol `1 − d²/r²`.
  - `single`: một đĩa tại `(0.18w, 0.50h)`, cùng bán kính.
  - `plane`: dải đứng tại `x = 0.10w`, nửa bề rộng `max(0.012h, 2)`, phủ `y ∈ [0.08h, 0.92h]`, biên độ `drive × 0.55`.
  - `none`: không có nguồn điều hòa.
- **Gõ tay / xung ban đầu**: `inject_gaussian` cộng Gaussian vào `curr` và `0.5×` vào `prev`, bỏ qua ô `WALL_SOLID`.
- **Hiển thị**: `vmax = max(display_peak, 0.25) × 1.25`; `display_peak` làm trơn hàm mũ `0.92·display_peak + 0.08·max(peak, 0.35)`.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Nhãn | Kiểu / miền giá trị | Mặc định |
|---|---|---|---|
| `preset` | Kịch bản | `double_slit`, `ripple_tank`, `standing_modes`, `corner_reflection`, `sonic_boom` | `double_slit` |
| `wave_speed` | Tốc độ sóng c | 50 – 260 cell/s, bước 5 | 150 |
| `damping` | Hệ số tắt dần γ | 0.0 – 1.2 1/s, bước 0.02 | 0.22 |
| `frequency` | Tần số nguồn f | 0.4 – 4.0 Hz, bước 0.05 | 1.4 |
| `source_amp` | Biên độ nguồn | 0.1 – 2.5, bước 0.05 | 1.0 |
| `source_mode` | Kiểu nguồn | `double` (Hai nguồn kết hợp), `single` (Một điểm), `plane` (Mặt sóng phẳng), `none` (Chỉ thủ công) | `double` |
| `barrier` | Rào chắn có khe | Bật/tắt | bật (`true`) |
| `boundary` | Kiểu biên | `absorbing` (Hấp thụ / biển mở), `reflective` (Tường phản xạ) | `absorbing` |
| `time_scale` | Tỷ lệ thời gian | 0.1 – 3.0, bước 0.05 | 1.0 |

Tương tác chuột: **nhấn** gõ một Gaussian biên độ `source_amp × 1.8`, bán kính `max(0.025h, 6)`; **kéo** rải các Gaussian dọc đoạn kéo (biên độ `source_amp × 1.2`); **cuộn** tăng/giảm `frequency` ±0.15 Hz (trong miền 0.4 – 4.0 Hz).

Đổi `source_mode`, `barrier`, `boundary` sẽ dựng lại `mask` nhưng giữ trạng thái trường hiện tại; đổi `preset` sẽ đặt lại toàn bộ tham số và gọi `reset()`.

| Preset id | Tham số | Trạng thái ban đầu |
|---|---|---|
| `double_slit` | c=150, γ=0.22, f=1.4, amp=1.0, double, barrier bật, absorbing | Không gõ xung; chỉ nguồn kép điều hòa sau hai khe |
| `ripple_tank` | c=135, γ=0.08, f=1.6, amp=1.1, single, không rào, reflective | Gaussian tại `(0.18w + seed_shift, 0.5h)`, r=14, biên độ `amp×1.6` |
| `standing_modes` | c=175, γ=0.02, f=1.8, amp=0.6, none, không rào, reflective | 25 Gaussian dọc `y=0.5h`, `x` từ `0.08w` đến `0.92w`, bao hình `sin²(πt)`, r=12, biên độ `amp×1.2×env` |
| `corner_reflection` | c=160, γ=0.04, f=1.2, amp=1.0, none, không rào, reflective | Gaussian tại `(0.22w + seed_shift, 0.28h)`, r=12, biên độ `amp×2.0` |
| `sonic_boom` | c=230, γ=0.14, f=2.2, amp=1.4, plane, không rào, absorbing | Gaussian tại `(0.14w, 0.5h)`, r=10, biên độ `amp×2.0`, sau đó nguồn mặt phẳng tại `x=0.10w` |

(`seed_shift = ((seed % 17)/17 − 0.5) × 0.04` là độ lệch ngang nhỏ phụ thuộc seed.)

## 4. Chỉ số đo lường và cách đọc

| Chỉ số | Công thức trong code | Cách đọc |
|---|---|---|
| Frequency | `frequency` | Tần số nguồn hiện tại (Hz) |
| Wavelength | `wave_speed / frequency` | Bước sóng lý thuyết λ = c/f tính theo ô lưới |
| Peak \|u\| | `max(|curr|)` | Biên độ đỉnh tuyệt đối tức thời; giảm dần khi tắt dần hoặc hấp thụ |
| Wave Energy | `0.5 × (1/N) Σ u²` | Năng lượng trung bình trên mỗi ô (chỉ số chính) |
| Obstacle Cells | số ô `WALL_SOLID` | Gồm khung biên ngoài (chế độ absorbing) cộng các ô rào chắn |
| Steps | `step_count` | Tổng số bước thời gian con đã thực hiện (tăng theo `time_scale` và `c`) |

## 5. Thí nghiệm gợi ý

1. **Giao thoa khe đôi Young**: chọn preset `double_slit` (mặc định, λ ≈ 107 ô). Quan sát các tia cực đại/cực tiểu tỏa ra sau rào chắn. Sau đó tăng `frequency` lên 2.4 Hz (λ ≈ 62.5 ô) hoặc cuộn chuột, quan sát khoảng cách vân hẹp lại. Câu hỏi: với hai khe cách nhau `0.34h`, góc của vân bậc m thỏa mãn `d·sinθ = mλ` như thế nào khi λ giảm? Thử tắt `barrier` để thấy mất vân nhiễu xạ.
2. **Mode dừng cộng hưởng**: chọn `standing_modes` (biên phản xạ, γ = 0.02). Quan sát đường xung ngang tách thành các bó sóng đứng nhiều nút trong hộp. Đặt `damping` về 0 rồi đổi `wave_speed` từ 175 lên 260 để xem tần số dao động tăng. Câu hỏi: những bước sóng nào "vừa khít" với kích thước hộp? So sánh với preset `ripple_tank` (nguồn đơn + tường phản xạ) để thấy giao thoa giữa nguồn và ảnh phản xạ.
3. **Phản xạ góc và tốc độ sóng**: chọn `corner_reflection` (c = 160, γ = 0.04, biên phản xạ). Quan sát xung ban đầu ở góc trên trái dội vào tường phải/trên rồi quay lại. Giảm `wave_speed` xuống 80 (nửa tốc độ) và đối chiếu thời gian xung đi-về gấp đôi. Với preset `sonic_boom`, kiểm tra `Wavelength` hiển thị 230/2.2 ≈ 104.5 ô và quan sát các mặt sóng phẳng tiến từ trái sang phải; thử giảm `wave_speed` để thấy bước sóng co lại.

## 6. Hạn chế mô hình

- Phương trình sóng tuyến tính, không tán sắc, môi trường đồng nhất (`c` không đổi theo vị trí); không có sóng phi tuyến hay sốc.
- Lưới sai phân hiện có sai số tán sắc số khi λ quá nhỏ so với ô lưới (vài ô/bước sóng); số bước con tối đa 64 giới hạn độ chính xác khi `time_scale` lớn.
- Biên hấp thụ chỉ là lớp sponge nhân `0.94` + Dirichlet 0, không phải PML, nên vẫn còn phản xạ nhỏ ở góc xiên hoặc bước sóng dài.
- Preset `sonic_boom` không có nguồn di chuyển siêu âm: code chỉ dùng nguồn mặt phẳng đứng cố định ở `x = 0.10w` với `c = 230`, `f = 2.2`; do đó không tạo nón Mach thật từ vật thể chuyển động.
- Trong preset `double_slit`, rào chắn vẫn giữ hai khe kể cả khi đổi `source_mode`, vì điều kiện dùng `preset == "double_slit"`.
