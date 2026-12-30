# Sóng đàn hồi địa chấn 2D (`seismic`)

**Danh mục:** Địa vật lý  
**Mô tả mã:** Truyền sóng đàn hồi P-SV trên lưới FDTD vận tốc–ứng suất lệch nửa ô với mặt tự do, vỏ phân tầng, khuếch đại bồn địa, đứt gãy và bài toán Lamb.  
**Phương trình chi phối:**  
$$\rho\frac{\partial\mathbf{v}}{\partial t}=\nabla\cdot\boldsymbol{\sigma},\qquad\frac{\partial\boldsymbol{\sigma}}{\partial t}=\lambda(\nabla\cdot\mathbf{v})\mathbf{I}+\mu(\nabla\mathbf{v}+\nabla\mathbf{v}^{\top})$$

---

## 1. Hiện tượng quan sát được trên màn hình

Bản đồ nhiệt (colormap mặc định `copper`) vẽ độ lớn vận tốc hạt $|\mathbf{v}|=\sqrt{v_x^2+v_y^2}$ của đất đá khi sóng địa chấn lan tỏa từ nguồn kích.

- Ngay sau khi kích nguồn xuất hiện **hai mặt sóng đồng tâm tách nhau**: vòng ngoài đi nhanh là **sóng dọc P** (tốc độ $v_p$), vòng trong chậm hơn là **sóng ngang S** (tốc độ $v_s$).
- Cạnh trên là **mặt tự do**: sóng tới va vào mặt tự do bị phản xạ mạnh trở lại lòng đất; ở preset Bài toán Lamb còn quan sát rõ sóng bề mặt lan dọc theo biên trên.
- Khi có ranh giới phân tầng hoặc vùng bồn địa mềm, sóng tách thành **nhánh phản xạ** dội lên và **nhánh khúc xạ** đổi hướng/tốc độ; trong lòng bồn địa, sóng bị bẫy lưu lại lâu hơn và giao thoa khuếch đại biên độ.
- Tương tác: nhấp chuột kích một xung mới tại vị trí con trỏ, giữ và kéo chuột kích liên tục, cuộn con lăn chỉnh cường độ nguồn ($\pm 0.1$).

---

## 2. Cơ chế vật lý và thuật toán

- **Hệ P-SV lệch nửa ô (staggered-grid FDTD):** Trạng thái gồm các mảng vận tốc $(v_x,v_y)$ và ứng suất $(s_{xx},s_{yy},s_{xy})$. Trong code ngầm định mật độ khối $\rho=1$, nên các bước cập nhật vận tốc rút gọn thành:
  - $v_x \leftarrow \bigl[v_x + \Delta t(\Delta_x s_{xx} + \Delta_y s_{xy})\bigr]/(1+\gamma\Delta t)$
  - $v_y \leftarrow \bigl[v_y + \Delta t(\Delta_x s_{xy} + \Delta_y s_{yy})\bigr]/(1+\gamma\Delta t)$
  với $\gamma$ là hệ số `damping`.
- **Định luật cấu thành đàn hồi:** Từ $v_p$ và $v_s$, mỗi ô gán $\mu = v_s^2$ và $\lambda = \max(v_p^2 - 2v_s^2, 0)$ (ứng với $\rho=1$), đảm bảo tốc độ sóng dọc $\sqrt{(\lambda+2\mu)/\rho}=v_p$ và sóng ngang $\sqrt{\mu/\rho}=v_s$:
  - $s_{xx} \leftarrow s_{xx} + \Delta t\bigl[(\lambda+2\mu)\Delta_x v_x + \lambda\Delta_y v_y\bigr]$
  - $s_{yy} \leftarrow s_{yy} + \Delta t\bigl[\lambda\Delta_x v_x + (\lambda+2\mu)\Delta_y v_y\bigr]$
  - $s_{xy} \leftarrow s_{xy} + \Delta t\,\bar{\mu}(\Delta_x v_y + \Delta_y v_x)$ với $\bar{\mu}$ là trung bình $2\times 2$ của $\mu$ quanh nút ứng suất tiếp.
- **Ràng buộc vật lý của $v_s$:** Khi dựng vật liệu, `vs` luôn bị kẹp trong $[0.35\,v_p,\;0.68\,v_p]$ để giữ tính ổn định của hệ đàn hồi.
- **Mặt tự do và lớp hấp thụ sponge:** Tại hàng trên cùng $j=0$, áp đặt $s_{xy}=0$ và gương ứng suất pháp $\Delta_y s_{yy}=2s_{yy}$ để mô phỏng biên tự do không ứng suất tiếp. Dọc hai cạnh bên, đáy và hai góc trên có đới sponge dày $\text{margin}=\operatorname{clamp}(\min(W,H)/10,\,10,\,24)$ ô, tắt dần bình phương $f=1/(1+s\Delta t)$ nhằm triệt phản xạ giả.
- **Nguồn kích:** Vòng tròn Gauss đặt lên $s_{xx}, s_{yy}$ và $s_{xy}$ (thành phần cắt theo hệ số `shear`), bán kính $r=\max(0.025\min(W,H),5)$ ô, biên độ $1.2\times\text{source\_strength}$. Preset Đứt gãy chồng 21 xung nhỏ dọc theo một đoạn nghiêng dài $0.42H$ cộng một xung chính.
- **Tích phân và CFL:** Mỗi frame có tổng $\Delta t_{\text{req}}=\text{frame\_dt}\cdot\text{time\_scale}$. Bước con $\Delta t_{\text{sub}}=\min(\text{dt},\;\text{CFL})$ với $\text{CFL}=0.55/(\sqrt{2}\,v_{p,\max})$, $v_{p,\max}=\max(v_p\max(\text{contrast},1),\,v_{p,\text{eff}})$. Số bước con mỗi frame bị kẹp trong $[1,8]$.
- **Hiển thị:** `render_field` lấy $|\mathbf{v}|$, chuẩn hóa theo giá trị cực đại tức thời và nén căn bậc hai $\sqrt{|\mathbf{v}|/v_{\max}}$ để làm rõ cả đuôi sóng yếu.

---

## 3. Bảng điều khiển và cấu hình mẫu

### Tham số điều khiển

| Khóa (`key`) | Ý nghĩa | Miền giá trị | Mặc định khởi tạo |
|---|---|---|---|
| `preset` | Kịch bản nguồn và cấu hình vật liệu | `earthquake`, `layered`, `basin`, `fault`, `lamb` | `earthquake` |
| `source_strength` | Cường độ nguồn kích | $0.2$ – $5.0$ (bước $0.1$) | $1.5$ |
| `vp` | Tốc độ sóng P của lớp trên | $60$ – $240$ cell/s (bước $5$) | $140.0$ |
| `vs` | Tốc độ sóng S của lớp trên (tự kẹp $[0.35v_p, 0.68v_p]$) | $35$ – $150$ cell/s (bước $5$) | $80.0$ |
| `layer_depth` | Độ sâu tương đối của ranh giới lớp (từ mặt trên) | $0.15$ – $0.85$ (bước $0.02$) | $0.45$ |
| `layer_contrast` | Hệ số nhân $(v_p,v_s)$ cho lớp dưới | $0.4$ – $2.2$ (bước $0.05$) | $1.7$ |
| `damping` | Hệ số tắt dần nhớt $\gamma$ | $0.0$ – $1.5$ 1/s (bước $0.02$) | $0.08$ |
| `dt` | Bước thời gian con đề xuất (luôn bị chặn bởi CFL) | $0.0005$ – $0.005$ s (bước $0.0005$) | $0.002$ |
| `time_scale` | Hệ số co giãn thời gian mô phỏng | $0.1$ – $3.0$ (bước $0.05$) | $1.0$ |
| `seed` | Hạt giống tạo độ lệch ngang nhỏ cho nguồn | $1$ – $9999$ (bước $1$) | $1337$ |
| `reset` | Nút đặt lại lưới sóng và kích lại nguồn | nút bấm | — |

### Cấu hình mẫu (`preset`)

| ID | Tên hiển thị | Cấu trúc vật liệu & nguồn | Tham số đặc trưng khi chọn preset |
|---|---|---|---|
| `earthquake` | Nguồn điểm động đất | Đồng nhất; nguồn đơn gần giữa lòng đất $(0.5W,\,0.48H)$ | `strength=1.5`, `vp=140`, `vs=80`, `damping=0.08` |
| `layered` | Vỏ phân tầng | 2 lớp ngang: lớp dưới ($y \ge d_{\text{layer}}H$) nhân tốc độ với `layer_contrast`; nguồn tại $(0.5W,\,0.28H)$ | `strength=1.5`, `vp=140`, `vs=80`, `layer_depth=0.45`, `contrast=1.7`, `damping=0.06` |
| `basin` | Khuếch đại bồn địa | Lớp dưới + bồn elip mềm bán trục $(0.23W, 0.22H)$ tâm $(0.5W, 0.24H)$ có tốc độ $0.42\times$; nguồn ngoài bồn tại $(0.18W,\,0.24H)$ | `strength=1.8`, `vp=150`, `vs=86`, `layer_depth=0.6`, `contrast=1.8`, `damping=0.04` |
| `fault` | Đứt gãy | Lớp phân tầng + chuỗi 21 xung nghiêng dọc đoạn đứt gãy; xung chính tại tâm mặt đứt | `strength=1.7`, `vp=140`, `vs=80`, `layer_depth=0.5`, `contrast=1.6`, `damping=0.05` |
| `lamb` | Bài toán Lamb | Đồng nhất; nguồn sát mặt tự do $(0.5W,\,3\text{ ô})$ | `strength=1.6`, `vp=140`, `vs=80`, `damping=0.02` |

---

## 4. Chỉ số đo lường (metrics) và cách đọc

- **Max Amplitude:** vận tốc hạt cực đại $\max_i|\mathbf{v}_i|$ trên toàn miền; tăng mạnh khi sóng hội tụ hoặc giao thoa ở bồn địa/mặt tự do.
- **Energy** *(chỉ số chính)*: mật độ năng lượng cơ học trung bình trên ô, $\frac{1}{N}\sum_i\bigl[0.5|\mathbf{v}_i|^2 + 0.005(s_{xx,i}^2+s_{yy,i}^2+2s_{xy,i}^2)\bigr]$; phản ánh tổng năng lượng sóng còn lưu trong miền (suy giảm do `damping` và hấp thụ ở sponge biên).
- **P Front Radius** / **S Front Radius:** bán kính mặt đầu sóng P/S ước lượng theo thời gian tích lũy $\min(v_{p,\text{eff}}\,t,\;\text{diag})$ và $\min(v_{s,\text{eff}}\,t,\;\text{diag})$ (đơn vị `cell`), với $\text{diag}=\tfrac{1}{2}\sqrt{W^2+H^2}$ và $v_{p,\text{eff}},v_{s,\text{eff}}$ là tốc độ trung bình của toàn miền.
- **Layers:** số lớp vật liệu được kích hoạt ($1$ đồng nhất, $+1$ nếu có lớp dưới, $+1$ nếu có bồn; tối đa $3$).
- **Steps:** tổng số bước con FDTD đã thực hiện kể từ lần đặt lại gần nhất.

---

## 5. Thí nghiệm gợi ý

1. **Tách mặt sóng P và S, kiểm tra ràng buộc $v_s/v_p$:**
   Chọn preset `lamb`, đặt `damping = 0.0`, `vp = 160`, `vs = 70`, `time_scale = 0.5` rồi quan sát vòng sóng ngoài (P) chạy trước vòng sóng trong (S). So sánh độ tăng của `P Front Radius` và `S Front Radius` theo thời gian; sau đó tăng `vs = 150` và quan sát vòng S không vượt quá $0.68\,v_p$ (vì $v_s$ bị kẹp trong `build_material`). *Câu hỏi:* Vì sao khoảng cách giữa hai mặt sóng tỉ lệ với $(v_{p,\text{eff}}-v_{s,\text{eff}})\,t$?
2. **Phản xạ và khúc xạ qua ranh giới vỏ phân tầng:**
   Chọn `layered`, đặt `damping = 0.0`, `layer_depth = 0.5`. Chạy lần lượt với `layer_contrast = 1.7` và `layer_contrast = 0.6`, quan sát nhánh phản xạ dội ngược về phía mặt tự do và sự thay đổi bước sóng/tốc độ tia khúc xạ ở lớp dưới. *Câu hỏi:* Đổi `layer_contrast` từ $>1$ xuống $<1$ làm đảo pha phản xạ ra sao, và vì sao hai chỉ số `P/S Front Radius` không đổi ngay khi thay đổi `layer_depth`?
3. **Bẫy sóng và khuếch đại ở bồn địa:**
   Chọn `basin`, chạy so sánh hai trường hợp `damping = 0.04` (mặc định) và `damping = 0.5`. Theo dõi `Max Amplitude` và `Energy`: khi sóng chính đi qua, sóng bị khúc xạ nhiều lần trong vùng elip tốc độ thấp ($0.42\times$) và giao thoa kéo dài thời gian lưu năng lượng lâu hơn hẳn so với tắt dần thuần túy. *Câu hỏi:* Làm sao tách biệt vai trò của bẫy hình học (tương phản tốc độ) với tắt dần nhớt (`damping`)?

---

## 6. Hạn chế của mô hình

- Chỉ mô phỏng bài toán **2D P-SV**, chưa bao gồm sóng phân cực ngang SH và hình học địa chất bất đồng nhất 3D.
- Giả định mật độ khối $\rho=1$ đồng nhất toàn miền (chỉ $\lambda,\mu$ thay đổi), bỏ qua trọng lực và biến dạng phi tuyến.
- Nguồn kích là các xung Gauss ứng suất đặt trực tiếp lên lưới; đứt gãy được mô phỏng bằng chồng xung dọc đoạn nghiêng chứ không phải tensor mô-men động đất đầy đủ.
- `P/S Front Radius` là đại lượng suy ra từ tốc độ trung bình và thời gian tích lũy, không theo dõi trực tiếp vị trí biên sóng; độ sáng hiển thị tự chuẩn hóa theo `|v|_max` từng frame nên không biểu thị trực tiếp năng lượng tuyệt đối.
