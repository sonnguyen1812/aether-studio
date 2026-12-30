# Con lắc kép hỗn loạn (Double Pendulum Chaos)

> **Danh mục:** Hỗn loạn (`Chaos`) · **Bộ tích phân:** Runge–Kutta bậc 4 (RK4) · **Bảng màu mặc định:** `copper`

Mô phỏng con lắc kép hai bậc tự do nối cứng, vẽ vệt quỹ đạo phát sáng của quả nặng thứ hai, đồng thời chạy một chùm con lắc "bóng ma" (ghost) với điều kiện đầu lệch cực nhỏ để trực quan hóa tính nhạy cảm hỗn loạn và độ bảo toàn năng lượng.

---

## 1. Hiện tượng quan sát được trên màn hình

- **Con lắc chính:** hai thanh nối cứng màu vàng kem gắn vào trục giữa màn hình; quả nặng 1 (bán kính 6.5 px, màu đồng) và quả nặng 2 (bán kính 8.0 px, màu vàng sáng có quầng phát sáng). Quả nặng 2 để lại vệt quỹ đạo cong phức tạp màu hổ phách, sáng dần về phía vị trí hiện tại.
- **Đường tròn tham chiếu và trục:** các vòng mờ ở bán kính `l₁` và `l₁ + l₂` cùng hai trục tọa độ giúp ước lượng biên độ góc.
- **Chùm con lắc bóng ma:** từ 1 đến 7 con lắc mờ hơn (màu phân biệt theo từng con) chạy song song từ điều kiện đầu gần như trùng khớp. Ban đầu chúng gần như chồng lên nhau, sau vài giây các vệt tách nhánh hoàn toàn thành những quỹ đạo khác biệt.
- **Góc dưới bên phải — chân dung pha `(θ₂, ω₂)`:** đồ thị nhỏ theo dõi góc `θ₂` (đã cuộn vào `[-π, π]`) theo trục ngang và vận tốc góc `ω₂` theo trục dọc (tự co giãn tối thiểu `±6 rad/s`), vẽ cả quỹ đạo của con lắc chính và các bóng ma.
- **Tương tác chuột:** nhấp–kéo trực tiếp vào quả nặng gần con trỏ nhất (di chuyển > 4 px) để đặt lại góc và thả từ vị trí mới với vận tốc góc bằng 0; nhấp đơn không kéo để đặt lại về trạng thái đầu của preset hiện tại.

---

## 2. Cơ chế vật lý và toán học

Trạng thái của mỗi con lắc gồm 4 biến: `y = [θ₁, θ₂, ω₁, ω₂]`, với `θ = 0` hướng thẳng đứng xuống dưới (`x₁ = l₁ sin θ₁`, `y₁ = −l₁ cos θ₁`, `x₂ = x₁ + l₂ sin θ₂`, `y₂ = y₁ − l₂ cos θ₂`).

Phương trình Euler–Lagrange ghi trong `META` cho bậc 1:

```
(m₁ + m₂) l₁² θ̈₁ + m₂ l₁ l₂ cos(θ₁ − θ₂) θ̈₂
  = −m₂ l₁ l₂ ω₂² sin(θ₁ − θ₂) − (m₁ + m₂) g l₁ sin θ₁
```

Code hiện thực đầy đủ hệ 2×2 trong hàm `deriv` (đặt `Δ = θ₁ − θ₂`):

- `a₁₁ = (m₁ + m₂) l₁²`, `a₁₂ = m₂ l₁ l₂ cos Δ`, `a₂₂ = m₂ l₂²`
- `b₁ = −m₂ l₁ l₂ ω₂² sin Δ − (m₁ + m₂) g l₁ sin θ₁ − γ a₁₁ ω₁`
- `b₂ = m₂ l₁ l₂ ω₁² sin Δ − m₂ g l₂ sin θ₂ − γ a₂₂ ω₂`
- Giải bằng định thức `det = a₁₁ a₂₂ − a₁₂²`: `α₁ = (b₁ a₂₂ − b₂ a₁₂) / det`, `α₂ = (a₁₁ b₂ − a₁₂ b₁) / det`

trong đó `γ` là hệ số `damping` (đơn vị `1/s`), nhân theo đường chéo ma trận quán tính `a₁₁`, `a₂₂`.

- **Tích phân số:** mỗi khung hình, `dt` được giới hạn trong `[0, 0.05] s`; chia thành `substeps = clamp(ceil(dt / 0.004), 1, 16)` bước con `h = dt / substeps`, áp dụng RK4 cho con lắc chính và toàn bộ bóng ma.
- **Năng lượng:**
  - Động năng: `T = ½(m₁+m₂)l₁²ω₁² + ½m₂l₂²ω₂² + m₂l₁l₂ω₁ω₂ cos(θ₁−θ₂)`
  - Thế năng (gốc 0 tại vị trí nằm ngang): `U = −(m₁+m₂)g l₁ cos θ₁ − m₂ g l₂ cos θ₂`
  - Tổng năng lượng `E = T + U` (J).
- **Nhiễu bóng ma:** khi khởi tạo, mỗi bóng ma `i` nhận nhiễu cỡ `ε = perturbation` (mặc định `10⁻⁴ rad`, riêng preset `swarm` là `10⁻³ rad`) nhân hệ số ngẫu nhiên có dấu xen kẽ `±1` theo `Rng(seed)`:
  `θ₁ ± ε·s₁` (`s₁ ∈ [0.6, 1.0]`), `θ₂ ∓ ε·s₂` (`s₂ ∈ [0.5, 1.0]`), `ω₁ ± ε·v₁` (`v₁ ∈ [0, 0.4]`), `ω₂ ∓ ε·v₂` (`v₂ ∈ [0, 0.3]`).

---

## 3. Bảng điều khiển và cấu hình mẫu

### Khóa điều khiển

| Khóa | Ý nghĩa | Miền giá trị | Bước | Mặc định |
|---|---|---|---|---|
| `preset` | Cấu hình sẵn | `classic`, `near_periodic`, `high_energy`, `sensitivity`, `swarm` | — | `classic` |
| `m1` | Khối lượng m₁ (kg) | 0.2 – 5.0 | 0.1 | 1.0 |
| `m2` | Khối lượng m₂ (kg) | 0.2 – 5.0 | 0.1 | 1.0 |
| `l1` | Chiều dài l₁ (m) | 0.3 – 2.0 | 0.05 | 1.0 |
| `l2` | Chiều dài l₂ (m) | 0.3 – 2.0 | 0.05 | 1.0 |
| `gravity` | Gia tốc trọng trường g (m/s²) | 0.5 – 20.0 | 0.1 | 9.81 |
| `damping` | Hệ số tắt dần γ (1/s) | 0.0 – 2.0 | 0.01 | 0.0 |
| `trail_length` | Độ dài vệt quỹ đạo (số điểm) | 0 – 600 | 10 | 260 |
| `sensitivity_ghosts` | Số con lắc bóng ma | 0 – 7 | 1 | 1 |

*Lưu ý:* đổi `m1`, `m2`, `l1`, `l2`, `gravity` sẽ làm mới mốc năng lượng ban đầu (`E₀`) mà không xóa vệt hay thời gian; đổi `sensitivity_ghosts` sẽ gọi `reset()`. Đổi `damping` không làm mới `E₀`, nên tắt dần dương sẽ hiện độ trôi năng lượng âm.

### Cấu hình mẫu (Preset)

| Preset ID | Tên hiển thị | Tham số chính | Mô tả |
|---|---|---|---|
| `classic` | Hỗn loạn cổ điển | `m₁=m₂=1.0`, `l₁=l₂=1.0`, `g=9.81`, `γ=0`, `trail=260`, `ghosts=1`, `ε=10⁻⁴`, `y₀=[2.0, 2.5, 0, 0]` | Góc thả lớn (~115°, 143°), trạng thái hỗn loạn điển hình |
| `near_periodic` | Gần tuần hoàn | `m₁=1.2`, `m₂=0.8`, `l₁=1.0`, `l₂=0.85`, `g=9.81`, `γ=0`, `trail=360`, `ghosts=1`, `ε=10⁻⁴`, `y₀=[0.28, 0.34, 0, 0]` | Góc nhỏ (~16°, 19.5°), gần chế độ tuần hoàn/quasi-tuần hoàn |
| `high_energy` | Năng lượng cao | `m₁=1.0`, `m₂=1.3`, `l₁=0.95`, `l₂=0.85`, `g=9.81`, `γ=0`, `trail=300`, `ghosts=2`, `ε=10⁻⁴`, `y₀=[2.7, 2.3, 3.2, −2.8]` | Có vận tốc góc đầu lớn, nhiều pha lật vòng nhanh |
| `sensitivity` | Cặp ghép / Độ nhạy | `m₁=m₂=1.0`, `l₁=l₂=1.0`, `g=9.81`, `γ=0`, `trail=240`, `ghosts=4`, `ε=10⁻⁴`, `y₀=[2.0, 2.5, 0, 0]` | 4 bóng ma lệch `10⁻⁴` quanh cùng điều kiện đầu hỗn loạn |
| `swarm` | Bầy 5 con lắc | `m₁=m₂=1.0`, `l₁=l₂=1.0`, `g=9.81`, `γ=0`, `trail=200`, `ghosts=4`, `ε=10⁻³`, `y₀=[2.0, 2.5, 0, 0]` | 1 con lắc chính + 4 bóng ma với nhiễu lớn hơn (`10⁻³`), phân kỳ sớm và rõ |

---

## 4. Chỉ số đo lường và cách đọc

| Chỉ số | Định dạng | Cách đọc |
|---|---|---|
| `Total Energy` | `x.xxx J` | Năng lượng toàn phần `T + U` của con lắc chính; khi `γ = 0` phải gần như không đổi |
| `Energy Drift` | `±x.xxxx%` | `(E − E₀) / max(|E₀|, (m₁+m₂) g l₁·10⁻³, 10⁻⁹) × 100%`; gần `0%` chứng tỏ RK4 bảo toàn năng lượng tốt, âm dần khi có `damping` |
| `Max Divergence` | `x.xxx e±y m` | Khoảng cách Euclid lớn nhất (mét) giữa quả nặng 2 của con lắc chính và bất kỳ bóng ma nào (hiện `—` khi không có bóng ma). Đây cũng là chỉ số chính |
| `Lyapunov λ` | `x.xx s⁻¹` | Ước lượng hữu hạn `ln((d_max + 10⁻¹²)/(d₀ + 10⁻¹²)) / t` khi `t > 0.05 s`; dương lớn ban đầu là dấu hiệu phân kỳ theo hàm mũ, sau khi bão hòa `d_max` sẽ giảm dần theo `1/t` |
| `Pendulums` | Số nguyên | Tổng số con lắc đang chạy: `1 + số bóng ma` (từ 1 đến 8) |
| `Time` | `x.xx s` | Thời gian mô phỏng kể từ lúc reset hoặc thả mới |

---

## 5. Gợi ý thí nghiệm

1. **Đo độ phân kỳ theo nhiễu ban đầu (`sensitivity` vs `swarm`)**
   - Chạy preset `sensitivity` (`ghosts = 4`, `ε = 10⁻⁴`), ghi lại thời điểm 5 quỹ đạo tách hẳn nhau và giá trị `Max Divergence`, `Lyapunov λ`.
   - Chuyển sang `swarm` (`ε = 10⁻³`): quan sát bóng ma tách nhánh sớm hơn nhiều lần; kiểm tra xem `d_max` cuối cùng có cùng ngưỡng bão hòa (~kích thước vòng quét) không.
   - *Câu hỏi:* Khi tăng `ε` lên 10 lần, thời gian phân kỳ rút ngắn bao nhiêu, và giá trị `λ` ước lượng thay đổi thế nào?

2. **So sánh chế độ gần tuần hoàn và hỗn loạn (`near_periodic` vs `classic`)**
   - Chạy `near_periodic` trong ~20 s với `sensitivity_ghosts = 4` (và `trail_length = 400`): quan sát vệt quỹ đạo gần khép kín, `Max Divergence` tăng chậm và `λ` nhỏ.
   - Đổi sang `classic`, rồi thử kéo quả nặng 2 gần vị trí nằm ngang để tăng biên độ dần dần.
   - *Câu hỏi:* Ở biên độ nào thì quỹ đạo chuyển từ gần tuần hoàn sang hỗn loạn rõ rệt?

3. **Kiểm chứng bảo toàn năng lượng và tắt dần**
   - Ở preset `classic` (`damping = 0`), theo dõi `Energy Drift` sau 60–120 s: phải duy trì ở mức rất nhỏ (`~10⁻⁴%` trở xuống).
   - Tăng `damping` lên `0.3` rồi `1.0` và quan sát `Energy Drift` âm dần, biên độ thu nhỏ về vị trí cân bằng dưới; thử giảm `gravity` về `2.0 m/s²` để thấy chu kỳ giãn dài.
   - *Câu hỏi:* Với `damping = 0.3`, năng lượng giảm nhanh hay chậm hơn so với dự đoán suy giảm theo `exp(−γt)`?

---

## 6. Hạn chế của mô hình

- **Mô hình lý tưởng hóa:** hai thanh không khối lượng, nối khớp lý tưởng không ma sát khô, quả nặng coi là chất điểm; bỏ qua độ đàn hồi thanh, ma sát trục và lực cản không khí phụ thuộc vận tốc phi tuyến.
- **Tắt dần tuyến tính:** `damping` chỉ là lực cản nhớt tuyến tính tỉ lệ với ma trận quán tính, không mô hình hóa ma sát Coulomb hay cản bậc hai `∝ v²`.
- **Số mũ Lyapunov ước lượng thô:** `Lyapunov λ` được tính từ một lần đo `d_max(t) / d₀` trên khoảng cách quả nặng 2 (không tái chuẩn hóa định kỳ), nên chỉ đáng tin trong giai đoạn phân kỳ ban đầu trước khi bão hòa, không phải giá trị tiệm cận chính xác.
- **Bước con tối đa 16 và `dt ≤ 0.05 s`:** nếu `l` rất nhỏ (`0.3 m`) kết hợp `g` lớn (`20 m/s²`), bước `h` vẫn nhỏ nhưng với `dt` rất lớn có thể bị kẹp 16 bước con; sai số tích lũy của hệ hỗn loạn khiến hai lần chạy khác `seed` hoặc khác tốc độ khung hình không bao giờ trùng khít hoàn toàn sau thời gian dài.
- **Nhiễu bóng ma theo preset:** biên độ `perturbation` (`10⁻⁴` hoặc `10⁻³`) cố định theo preset, không có thanh trượt riêng trên giao diện để tùy chỉnh trực tiếp.
