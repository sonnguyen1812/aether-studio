# Hiệu Ứng Doppler Tương Đối (`relativity`)

- **Mô phỏng:** Special Relativity Doppler — Hiệu ứng Doppler Tương đối
- **Nhóm:** Thuyết tương đối (`Relativity`)
- **Phương trình chính:** `D = 1 / (γ (1 − β cos θ))`, `γ = 1 / √(1 − β²)`
- **Bảng màu mặc định:** `copper`

## 1. Hiện tượng quan sát được trên màn hình

Một nguồn sáng chuyển động với vận tốc `β = v/c` liên tục phát ra các mặt sóng tròn lan đều với tốc độ `C = 0.85` (đơn vị màn hình/giây mô phỏng) và dịch chuyển với tốc độ `β·C` theo hướng mũi tên màu vàng. Khi nguồn chạy, các mặt sóng phía trước bị dồn sít lại theo hướng chuyển động (tạo chùm sáng mạnh về phía trước), còn phía sau các vòng giãn cách rộng ra. Mỗi mặt sóng được tô màu theo hệ số Doppler `D` tại từng hướng: xanh lam khi `D > 1` (dịch xanh phía trước) và đỏ cam khi `D < 1` (dịch đỏ phía sau/ngang). Nguồn là một chấm trắng viền vàng có nhịp đập theo `frequency`; khi chạm biên `|x|, |y| = 0.82`, nguồn phản xạ và đổi hướng khứ hồi. Thanh chú giải Doppler ở cạnh dưới biểu diễn thang `D` từ `0.25` đến `4.0`.

## 2. Cơ chế vật lý và toán học

- **Hệ số Lorentz:** `γ(β) = 1 / √(1 − β²)`, với `β` được kẹp trong `[0, 0.999999]` khi tính toán.
- **Hệ số Doppler tương đối tính:** `D(β, cos θ) = 1 / [γ (1 − β cos θ)]`, với `cos θ` kẹp trong `[−1, 1]`.
  - Phía trước (`cos θ = 1`): `D_trước = √((1 + β)/(1 − β))` (nén sóng, dịch xanh mạnh).
  - Phía sau (`cos θ = −1`): `D_sau = √((1 − β)/(1 + β)) = 1 / D_trước` (giãn sóng, dịch đỏ mạnh).
  - Vuông góc (`cos θ = 0`): `D = 1/γ` (dịch đỏ ngang do giãn nở thời gian).
- **Lan truyền mặt sóng:** mỗi lần phát, mặt sóng được ghi lại tại `(ex, ey, t_emit, angle)`. Sau thời gian `age = t − t_emit`, bán kính là `r = age · C` (không phụ thuộc vận tốc nguồn). Vì nguồn luôn đi chậm hơn `C` (`β ≤ 0.95`), các vòng không bao giờ giao nhau.
- **Cập nhật theo bước:** với `d = dt · time_scale`:
  - `t += d`, `lab_clock += d`, `proper_clock += d / γ`, `steps += 1`.
  - Nguồn dịch chuyển `ex += vx · β · C · d`, `ey += vy · β · C · d` với `(vx, vy) = (cos angle, sin angle)`.
  - Phát sóng theo bộ tích lũy `emit_acc += d · emit_rate`; mỗi khi `emit_acc ≥ 1` thì phát một mặt sóng và trừ `1`.
  - Xóa mặt sóng khi tuổi vượt `keep = min(1 / (0.02 + damping), 3.0)` (đơn vị thời gian mô phỏng) và giới hạn tối đa `512` mặt sóng (xóa cũ nhất nếu vượt).
- **Quang sai tia sáng:** với `n_rays` hướng trong hệ nguồn `φ' = 2πk / n_rays`, góc trong hệ phòng thí nghiệm được tính bởi
  `cos θ_lab = (cos φ' + β) / (1 + β cos φ')`, `sin θ_lab = sin φ' / [γ (1 + β cos φ')]`,
  rồi cộng hướng chuyển động `angle + atan2(sin θ_lab, cos θ_lab)`. Các tia bị dồn về phía trước tạo nón quang sai.
- **Màu sắc Doppler:** `u = clamp((0.9 · ln D + 1)/2, 0, 1)`, cho `r = 1 − u`, `b = u`, `g = 0.3 + 0.5(1 − |2u − 1|)`, xuất `[0.1 + 0.9r, g, 0.1 + 0.9b]`.
- **Tương tác chuột:** nhấn/kéo chuột đặt nguồn tại vị trí con trỏ (kẹp trong `[−0.82, 0.82]`), đặt `angle = atan2(wy, wx)` nếu bán kính `r > 0.02`, và `β = clamp(r / 0.75, 0.05, 0.95)`; lăn con lăn tăng `β` thêm `0.03` (kẹp `[0, 0.95]`).

## 3. Bảng điều khiển và cấu hình mẫu

### Khóa điều khiển

| Khóa | Tên hiển thị | Kiểu / Miền giá trị | Bước | Mặc định | Ý nghĩa |
|---|---|---|---|---|---|
| `beta` | Vận tốc β = v/c | range `0.0`–`0.95` | `0.01` | `0.6` | Tốc độ nguồn theo đơn vị `c` |
| `emit_rate` | Tốc độ phát sóng | range `0.5`–`8.0` | `0.1` | `2.5` | Số mặt sóng phát ra mỗi đơn vị thời gian |
| `frequency` | Tần số | range `0.2`–`4.0` | `0.1` | `1.0` | Nhịp đập của nguồn và tốc độ quay kim đồng hồ |
| `damping` | Độ tắt dần | range `0.0`–`1.0` | `0.01` | `0.25` | Rút ngắn thời gian sống `keep` của mặt sóng |
| `time_scale` | Tốc độ thời gian | range `0.1`–`3.0` | `0.1` | `1.0` | Hệ số nhân bước thời gian `dt` |
| `view_mode` | Chế độ hiển thị | select: `wavefronts`, `doppler`, `aberration`, `clocks` | — | `wavefronts` | Chế độ trực quan hóa |
| `seed` | Hạt giống | range `1.0`–`9999.0` | `1.0` | `42.0` | Được lưu nhưng không ảnh hưởng tính toán (mô hình tất định) |

Các chế độ `view_mode`: `wavefronts` (Mặt sóng — vòng 12 đoạn tô màu Doppler + 12 tia dài `0.38`); `doppler` (Bản đồ Doppler — vòng 20 đoạn + 12 tia); `aberration` (Quang sai — 24 tia dài `0.55`); `clocks` (Hai đồng hồ — vòng sáng xanh nhạt, không vẽ tia, thêm đồng hồ phòng thí nghiệm góc trái dưới và đồng hồ riêng góc phải dưới).

### Cấu hình mẫu (preset)

| ID | Tên tiếng Việt | Tham số đặt lại (sau khi reset mặc định) |
|---|---|---|
| `doppler_shift` | Dịch chuyển Doppler | Giữ mặc định: `β = 0.6`, `emit_rate = 2.5`, `frequency = 1.0`, `damping = 0.25`, `time_scale = 1.0`, `wavefronts` |
| `relativistic_jet` | Tia phun tương đối tính | `β = 0.92`, `emit_rate = 4.0`, `frequency = 1.5`, `damping = 0.15`, `time_scale = 0.8`, `doppler` |
| `twin_clock` | Đồng hồ song sinh | `β = 0.8`, `emit_rate = 1.5`, `damping = 0.3`, `clocks` |
| `aberration_cone` | Nón quang sai | `β = 0.75`, `emit_rate = 2.0`, `aberration` |
| `light_cone` | Nón ánh sáng | `β = 0.4`, `emit_rate = 3.5`, `frequency = 1.2`, `damping = 0.1`, `wavefronts` |

## 4. Chỉ số đo lường và cách đọc

- **`Doppler Factor`** (chỉ số chính): `D_trước = √((1 + β)/(1 − β))` — hệ số dịch chuyển phía trước. Ví dụ `β = 0.6` cho `D ≈ 2.0000`; `β = 0.92` cho `D ≈ 4.8990`.
- **`Gamma`**: `γ = 1 / √(1 − β²)` — hệ số giãn nở thời gian. `β = 0.6` cho `γ = 1.2500`; `β = 0.92` cho `γ ≈ 2.5516`.
- **`Time Dilation`**: tỉ số `lab_clock / max(proper_clock, 1e-9)`. Khi chưa chạy bước nào giá trị là `0.0000`; sau khi chạy, giá trị tiến tới `γ` (chính xác bằng `γ` ngay từ bước đầu nếu không bị ngắt).
- **`Wavefront Count`**: số mặt sóng đang được lưu trên màn hình (tối đa `512`).
- **`Steps`**: số bước cập nhật đã thực hiện kể từ lần reset gần nhất.

## 5. Thí nghiệm gợi ý

1. **Bó mặt sóng và dịch chuyển Doppler mạnh**
   - Chọn preset `relativistic_jet` (`β = 0.92`, `emit_rate = 4.0`, chế độ `doppler`) hoặc `doppler_shift` rồi tăng `beta` lên `0.92`.
   - Quan sát: các vòng phía trước nén sít và ngả xanh lam đậm, phía sau giãn rộng và ngả đỏ; đọc `Doppler Factor ≈ 4.8990` và `Gamma ≈ 2.5516`.
   - Câu hỏi: Vì sao `D` phía trước và `D` phía sau chênh nhau tới `D²` lần, trong khi `Wavefront Count` vẫn bị chặn ở `512` khi tăng `emit_rate`?

2. **Giãn nở thời gian ở hai đồng hồ**
   - Chọn preset `twin_clock` (`β = 0.8`, `clocks`), sau đó tăng `beta` lên `0.95` và `time_scale` lên `3.0`.
   - Quan sát: kim đồng hồ phòng thí nghiệm (trái, xanh nhạt) quay nhanh hơn kim đồng hồ riêng của nguồn (phải, cam); `Time Dilation` và `Gamma` bằng nhau và tăng khi `β` tăng.
   - Câu hỏi: Tại sao tỉ số đồng hồ chỉ phụ thuộc `β` mà không phụ thuộc `time_scale` hay việc nguồn phản xạ đổi hướng ở biên?

3. **Quang sai tia sáng và nón ánh sáng**
   - Chọn preset `aberration_cone` (`β = 0.75`, chế độ `aberration`), quan sát 24 tia bị dồn về phía trước; sau đó kéo chuột đổi hướng hoặc lăn chuột tăng `β` lên `0.95`.
   - So sánh với preset `light_cone` (`β = 0.4`, `emit_rate = 3.5`, `damping = 0.1`): ở `β` thấp các vòng gần tròn đồng tâm hơn.
   - Câu hỏi: Khi `β → 1`, nửa góc mở của nón quang sai thu về bao nhiêu, và hướng nào giữ màu gần trung tính nhất?

## 6. Hạn chế mô hình

- Mô hình là biểu diễn hình học 2D với tốc độ ánh sáng quy ước `C = 0.85`; nguồn bị phản xạ tại biên `±0.82` nên không phải chuyển động quán tính thẳng vô hạn, và đồng hồ riêng vẫn tích lũy `dt/γ` ở cả hai chiều khứ hồi (không mô phỏng đầy đủ nghịch lý song sinh có lượt quay đầu thực).
- Không có cường độ bức xạ, phân cực, phổ tần số liên tục hay hiệu ứng trường gần; màu chỉ là ánh xạ thẩm mỹ theo `ln D` trong dải `0.25`–`4.0`.
- Mặt sóng cũ bị xóa theo `keep` phụ thuộc `damping` và giới hạn `512` vòng, nên lịch sử nón ánh sáng chỉ hiển thị trong cửa sổ thời gian gần.
- `frequency` không làm thay đổi bước sóng hay `D` (chỉ điều khiển nhịp đập nguồn và kim đồng hồ); `seed` không được dùng trong mô phỏng.
