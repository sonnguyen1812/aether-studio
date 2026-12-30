# Hạt lỏng SPH (SPH Fluid Particles)

- **Mã mô phỏng:** `sph` — Lĩnh vực: **Chất lưu (Fluid)** — Bảng màu mặc định: `copper`
- **Mô tả ngắn:** Thủy động lực học hạt mịn 2D (SPH) với hạt nhân Poly6 cho mật độ, Spiky cho áp suất và độ nhớt trên lưới băm không gian.
- **Phương trình chủ đạo:**
  $$\rho_i = \sum_j m\, W_{\text{poly6}}(r,h),\quad \mathbf{a}_i = -\sum_j m\left(\frac{P_i}{\rho_i^2}+\frac{P_j}{\rho_j^2}\right)\nabla W_{\text{spiky}} + \mu \sum_j m \frac{\mathbf{v}_j-\mathbf{v}_i}{\rho_j}\nabla^2 W$$

---

## 1. Hiện tượng quan sát được trên màn hình

- Chất lỏng được rời rạc hóa thành $N$ hạt tròn nằm trong hộp chữ nhật có viền xanh mảnh. Mỗi hạt có bán kính vẽ tỉ lệ với bán kính làm mịn: $r_{\text{vẽ}} = \max(0{,}42\,h\cdot\min(s_x,s_y),\,1{,}5)$.
- Hạt di chuyển và biến đổi màu liên tục theo vận tốc và mật độ cục bộ:
  - Kênh màu dựa trên tốc độ chuẩn hóa $s = \min(|\mathbf{v}|/350,\,1)$ và mật độ chuẩn hóa $d = \rho/\rho_{\max}$: `R = 0.15 + 0.75·s`, `G = 0.35 + 0.45·d`, `B = 0.85 - 0.55·s`.
  - Hạt chuyển động chậm có màu xanh lam; hạt bay nhanh ngả vàng/cam; vùng mật độ cao sáng hơn ở kênh xanh lá.
- Tùy kịch bản, bạn quan sát được các hiện tượng điển hình của chất lỏng 2D: khối nước đổ tràn và vỗ thành hộp, giọt rơi bắn tóe trên mặt bể, tia nước phụt lên rồi rơi xuống, sóng dềnh lên thành bờ, hoặc hai cụm nước bay ngược chiều va chạm giữa không trung rồi hòa vào nhau.

## 2. Cơ chế vật lý & toán học (theo code)

Mô hình là **SPH 2D** với khối lượng mỗi hạt cố định $m = 1$, tìm kiếm lân cận bằng lưới băm không gian (ô kích thước `cell = max(h, 4)`), quét 9 ô lân cận 3×3 và xét cặp hạt có $10^{-9} \le r^2 < h^2$.

1. **Mật độ bằng hạt nhân Poly6:**
   - Hằng số chuẩn hóa 2D: $C_{\text{poly6}} = \dfrac{4}{\pi h^8}$.
   - $W_{\text{poly6}}(r,h) = C_{\text{poly6}}(h^2 - r^2)^3$.
   - Mỗi cặp $(i,j)$ cộng $\rho_i \mathrel{+}= m W_{\text{poly6}}$ và $\rho_j \mathrel{+}= m W_{\text{poly6}}$.
2. **Mật độ nghỉ động & áp suất:**
   - Mỗi bước tính $\rho_0 = \max(0{,}6\cdot\overline{\rho},\,10^{-5})$, với $\overline{\rho}$ là mật độ trung bình của tất cả hạt.
   - Kẹp sàn mật độ: $\rho_i \leftarrow \max(\rho_i,\,0{,}25\,\rho_0)$.
   - Áp suất: $P_i = \max\big(250\,k\,(\rho_i - \rho_0),\,0\big)$, trong đó $k$ là `stiffness`. Áp suất không bao giờ âm nên không có lực hút căng mặt.
3. **Lực áp suất & độ nhớt theo cặp:**
   - Gradient hạt nhân Spiky: $C_{\text{spiky}} = \dfrac{30}{\pi h^5}$, $\left|\nabla W_{\text{spiky}}\right| = C_{\text{spiky}}\dfrac{(h-r)^2}{r}$.
   - Thành phần áp suất: $f = m\left(\dfrac{P_i}{\rho_i^2} + \dfrac{P_j}{\rho_j^2}\right)\left|\nabla W_{\text{spiky}}\right|$.
   - Hệ số nhớt: $v_{\text{visc}} = \mu\,m\,\min\left(\dfrac{h-r}{h\,r\cdot\frac{1}{2}(\rho_i+\rho_j)},\,4\right)\cdot 0{,}05$.
   - Lực cặp $\mathbf{F}_{ij} = f(\mathbf{x}_j-\mathbf{x}_i) - v_{\text{visc}}(\mathbf{v}_j-\mathbf{v}_i)$, tác động đối xứng: $\mathbf{a}_i \mathrel{-}= \mathbf{F}_{ij}$, $\mathbf{a}_j \mathrel{+}= \mathbf{F}_{ij}$ (bảo toàn động lượng theo cặp).
4. **Tích phân & biên hộp:**
   - Bước thời gian hiệu dụng: $\Delta t = \text{clamp}(\text{dt}\cdot\text{time\_scale},\,0{,}0001,\,0{,}02)$.
   - Tích phân bán ẩn Euler: $\mathbf{v} \leftarrow (\mathbf{v} + \mathbf{a}\Delta t)\cdot d_{\text{damp}}$ (cộng thêm trọng lực $g$ vào trục $y$ hướng xuống), với $d_{\text{damp}} = \text{clamp}(1 - \text{damping}\cdot 60\Delta t,\,0,\,1)$.
   - Tốc độ bị chặn ở $|\mathbf{v}| \le 900$; cập nhật $\mathbf{x} \leftarrow \mathbf{x} + \mathbf{v}\Delta t$.
   - Biên hộp có đệm `pad = 5`: chạm tường thì kẹp vị trí và phản xạ thành phần vận tốc pháp tuyến với hệ số đàn hồi $0{,}35$.
5. **Tương tác chuột:**
   - Giữ và kéo chuột trái để khuấy: hạt trong bán kính $2{,}5h$ quanh con trỏ nhận xung vận tốc $(\Delta x\cdot 18,\ \Delta y\cdot 18)$; trong bước vật lý, hạt trong $3h$ quanh điểm khuấy nhận thêm gia tốc $0{,}08\cdot\mathbf{v}_{\text{khuấy}}\cdot(1 - d/(3h))$.
   - Cuộn chuột lên (`buttons == 0`) tăng trọng lực 8% ($\times 1{,}08$, tối đa 900); cuộn xuống giảm 8% ($\times 0{,}92$, tối thiểu 0).

## 3. Bảng điều khiển & Cấu hình mẫu

### Tham số điều khiển

| Khóa | Nhãn (VI) | Miền giá trị | Bước | Mặc định | Ý nghĩa |
|---|---|---:|---:|---:|---|
| `preset` | Kịch bản | 5 lựa chọn | — | `dam_break` | Chọn kịch bản cấu hình ban đầu (gọi `reset()`). |
| `particle_count` | Số hạt | 80 – 1400 | 20 | 500 | Số hạt chất lỏng; đổi giá trị sẽ `reset()`. |
| `smoothing_radius` | Bán kính làm mịn $h$ | 8.0 – 40.0 | 0.5 | 16.0 | Bán kính tương tác kernel và kích thước ô lưới băm. |
| `stiffness` | Độ cứng ($k$) | 50.0 – 1200.0 | 10.0 | 450.0 | Hệ số đàn hồi nén; càng lớn áp suất đẩy càng mạnh. |
| `viscosity` | Độ nhớt ($\mu$) | 0.0 – 60.0 | 0.5 | 8.0 | Độ sánh của dòng chảy, làm tắt chênh lệch vận tốc cặp hạt. |
| `gravity` | Trọng lực ($g$) | 0.0 – 900.0 | 10.0 | 300.0 | Gia tốc trọng trường hướng xuống dưới. |
| `dt` | Bước thời gian | 0.0005 – 0.008 | 0.0005 | 0.003 | Bước thời gian mỗi vòng tích phân (nhân với `time_scale`). |
| `time_scale` | Tốc độ mô phỏng | 0.1 – 3.0 | 0.1 | 1.0 | Hệ số nhân thời gian; $\Delta t$ hiệu dụng kẹp trong $[0{,}0001;\,0{,}02]$. |
| `damping` | Hệ số cản | 0.0 – 0.1 | 0.001 | 0.004 | Suy giảm vận tốc toàn hệ mỗi bước theo $1 - \text{damping}\cdot 60\Delta t$. |

### Cấu hình mẫu (Preset)

| ID | Tên (VI) | Tham số đặt khi chọn preset | Bố trí ban đầu & chuyển động |
|---|---|---|---|
| `dam_break` | Vỡ đập | `count=500`, `gravity=300`, `viscosity=8`, `stiffness=450` | Khối chữ nhật sát đáy góc trái, vận tốc 0; tự xệ xuống và tràn sang phải. |
| `droplet_impact` | Giọt nước va chạm | `count=520`, `gravity=420`, `viscosity=6`, `stiffness=520` | Giọt tròn ở $(0{,}5w,\,0{,}25h)$ rơi xuống với $v_y=+180$; đáy trái có bể nhỏ $(\max(N/3,8)\times 5)$ hạt đứng yên. |
| `fountain` | Đài phun nước | `count=360`, `gravity=480`, `viscosity=4`, `stiffness=420` | Khối vuông giữa đáy phóng lên trên với $v_y=-220$, rồi rơi trở lại. |
| `wave_pool` | Bể sóng | `count=600`, `gravity=280`, `viscosity=10`, `stiffness=380` | Khối nước từ độ cao $0{,}45h$ chuyển động ngang sang phải $v_x=+80$, dâng thành sóng. |
| `two_cluster` | Va chạm hai cụm nước | `count=460`, `gravity=120`, `viscosity=8`, `stiffness=460` | Hai cụm nửa số hạt tại $(0{,}12w,\,0{,}35h)$ ($v_x=+140$) và $(0{,}68w,\,0{,}35h)$ ($v_x=-140$), va chạm trực diện. |

> Lưu ý: Bước lưới khởi tạo là $dx = \max(0{,}55\,h,\,6)$ kèm nhiễu ngẫu nhiên $\pm 0{,}5$ pixel, sau đó chạy trước một bước tính mật độ/áp suất với $\Delta t = 0$. Khi đổi `preset` từ thanh trượt, code chỉ đặt lại kịch bản và `reset()` mà không ghi đè 4 tham số vật lý; bấm trực tiếp nút preset (`apply_preset`) mới nạp lại chúng.

## 4. Chỉ số đo lường (Metrics) và cách đọc

| Chỉ số | Công thức / nguồn | Cách đọc |
|---|---|---|
| `Particles` | `self.particles.len()` | Số hạt hiện đang mô phỏng. |
| `Kinetic E` | $\sum_i \tfrac{1}{2}(v_{ix}^2 + v_{iy}^2)$ | Tổng động năng (do $m=1$). Lưu ý đường đồ thị chính (`primary_metric`) hiển thị **động năng trung bình mỗi hạt** $KE/N$ dưới cùng nhãn. |
| `Mean Speed` | $\dfrac{1}{N}\sum_i \sqrt{v_{ix}^2+v_{iy}^2}$ | Tốc độ trung bình toàn đàn hạt; tăng khi chất lỏng đang rơi/tràn, giảm dần khi lắng hoặc ma sát nhớt tắt dòng chảy. |
| `Density Min` | $\min_i \rho_i$ | Mật độ thấp nhất (thường ở mép ngoài hoặc giọt văng tóe); nếu giảm sâu cho thấy hạt bị tách rời. |
| `Density Max` | $\max_i \rho_i$ | Mật độ nén cao nhất (vùng đáy va đập hoặc lõi cụm); càng lớn so với `Density Min` thì độ nén cục bộ càng mạnh. |
| `Steps` | `self.steps` | Số bước tích phân đã thực hiện kể từ lần `reset()` gần nhất. |

## 5. Gợi ý thí nghiệm

### Thí nghiệm 1 — Ảnh hưởng của độ nhớt (`viscosity`) trong Vỡ đập
- **Thiết lập:** Chọn `dam_break` (mặc định), giữ `particle_count = 500`, `gravity = 300`. Chạy tới khi nước vỗ thành phải, bấm Reset và lần lượt đặt `viscosity = 0`, `viscosity = 30`, `viscosity = 60`.
- **Quan sát:** Ở `viscosity = 0`, nước bắn tóe mạnh, dâng thành phải cao và dao động qua lại lâu, `Mean Speed` và `Kinetic E` giảm chậm. Ở `viscosity = 60`, dòng chảy sánh đặc, sóng bị dập nhanh, hệ sớm dừng thành lớp phẳng.
- **Câu hỏi:** Vì sao thay đổi độ nhớt làm thay đổi tốc độ tắt của `Kinetic E` nhưng hình dạng tĩnh cuối cùng vẫn gần như nhau?

### Thí nghiệm 2 — Ổn định khi tăng bước thời gian hiệu dụng (`dt`, `time_scale`, `stiffness`)
- **Thiết lập:** Chọn `droplet_impact`. Đặt `stiffness = 80`, `dt = 0.007`, `time_scale = 2.0` (cho $\Delta t_{\text{hiệu dụng}} = 0{,}014$). Quan sát vài giây, sau đó đưa về `stiffness = 520`, `dt = 0.001`, `time_scale = 1.0` rồi Reset so sánh.
- **Quan sát:** Ở $\Delta t$ lớn và độ cứng thấp, giọt nén sâu hơn, hạt có thể văng bất thường hoặc bị đẩy rời rạc; ở $\Delta t$ nhỏ, mặt nước va đập mượt và liền khối hơn.
- **Câu hỏi:** Vì sao `dt` hiệu dụng lớn kết hợp `stiffness` thấp dễ gây mất ổn định số học?

### Thí nghiệm 3 — Khuấy chất lỏng khi tắt trọng lực
- **Thiết lập:** Chọn `two_cluster`, đặt `gravity = 0` (hoặc cuộn chuột xuống để giảm dần 8%/nấc). Dùng chuột trái kéo ngang qua một cụm hạt, sau đó thả ra.
- **Quan sát:** Dù không có trọng lực, hai cụm vẫn tự nở rộng do mật độ lõi lớn hơn $\rho_0 = 0{,}6\,\overline{\rho}$ tạo áp suất dương; khi kéo chuột tạo vệt xoáy cục bộ, sau đó dao động tắt dần nhờ `viscosity` và `damping`.
- **Câu hỏi:** Nếu muốn giữ cụm nước ổn định khi $g = 0$, cần điều chỉnh `rho0` hoặc `stiffness`/`viscosity` như thế nào?

## 6. Hạn chế của mô hình

- **Áp suất một chiều & không có sức căng mặt ngoài:** $P_i = \max(250\,k(\rho_i-\rho_0), 0)$ không bao giờ âm, nên chất lỏng không tạo lực hút liên kết bề mặt; các tia/giọt bắn dễ vỡ vụn thành hạt rời thay vì đông lại thành giọt tròn.
- **Mật độ nghỉ xấp xỉ động:** $\rho_0 = 0{,}6\,\overline{\rho}$ phụ thuộc vào trạng thái tức thời, số hạt $N$ và bán kính $h$, không phải hằng số vật liệu cố định.
- **Biên hộp đơn giản:** Tường chỉ phản xạ vận tốc pháp tuyến với hệ số $0{,}35$ và kẹp vị trí tại `pad = 5`, thiếu hạt ma (ghost particles) hoặc lực phạt biên nên vùng sát thành có thể bị nén lệch hoặc rò rỉ hạt khi tốc độ cao.
- **Xấp xỉ nhớt & lưới băm thô:** Hệ số nhớt dùng công thức xấp xỉ có kẹp trên $4{,}0\times 0{,}05$; lưới băm dùng ô bằng $h$ và quét 3×3 không đổi theo `smoothing_radius` cho tới bước kế tiếp, nên thay đổi $h$ đột ngột giữa chừng sẽ làm sai lệch tạm thời tương tác cặp hạt.
