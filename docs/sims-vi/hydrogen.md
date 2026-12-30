# Nguyên tử Hydro — Quỹ đạo |ψ_nlm|² (`hydrogen`)

- **Tên hiển thị:** Hydrogen Atom Orbitals
- **Danh mục:** Lượng tử (Quantum)
- **Phương trình trong META:** `ψ_nlm(r,θ,φ) = R_nl(r) Y_lm(θ,φ),  E_n = -13.6 / n² eV`
- **Bảng màu mặc định:** `copper`

## 1. Hiện tượng quan sát được trên màn hình

Màn hình hiển thị **mặt cắt 2D** của hàm sóng Hydro ψ_nlm trên một trong ba mặt phẳng tọa độ (XZ, XY hoặc YZ). Tại mỗi điểm ảnh, giá trị biên độ ψ được tính trên lưới độ phân giải rồi nội suy song tuyến tính, sau đó tô màu theo mật độ xác suất chuẩn hóa `t = (ψ / |ψ|_max)²` bằng bảng màu `copper` (vùng tối → đồng → sáng gần trắng).

Khi `phase_mix > 0`, hình được phủ thêm hai lớp thông tin:
- **Pha dấu:** biên độ dương tô ánh đỏ cam `[255, 92, 72]`, biên độ âm tô ánh xanh lam `[72, 152, 255]`, hòa trộn theo cường độ `phase_mix × 0.55 × √t`.
- **Đường nút:** nơi ô lưới lân cận đổi dấu (ψ đổi dấu giữa hai đỉnh kề nhau), pixel được kéo sáng về gần trắng `[245, 245, 245]` với tỉ lệ `phase_mix × 0.75`, tạo các vạch sáng phân cách vùng dương/âm.

Về hình thái: `1s` là đốm tròn đối xứng; `2s` có một vòng nút bán kính tối bao quanh lõi sáng; `2p`, `3d`, `4f` xuất hiện các múi (lobes) và vòng đồng tâm; khi bật chồng chập lai, vân giao thoa lệch một bên, phá vỡ đối xứng gương.

## 2. Cơ chế vật lý và toán học

Code tách hàm sóng thành phần bán kính và phần góc trong hệ đơn vị nguyên tử (a₀ = 1):

- **Phần bán kính** `R_nl(r) = N · e^(−ρ/2) · ρ^l · L_k^(2l+1)(ρ)`, với `ρ = 2r / n`, `k = n − l − 1`, `α = 2l + 1` (xem `radial`). Đa thức Laguerre tổng quát `L_k^α(ρ)` được tính bằng hệ thức truy hồi: `L_0 = 1`, `L_1 = 1 + α − ρ`, `(i+1)L_{i+1} = (2i + 1 + α − ρ)L_i − (i + α)L_{i−1}`. Hệ số chuẩn hóa `N = √[(2/n)³ · k! / (2n · (n+l)!)]`.
- **Phần góc** là cầu điều hòa thực kiểu cosin: `Y_lm(θ,φ) = C_lm · P_l^m(cos θ) · cos(mφ)` (với `m = 0` thì `cos(mφ) = 1`), hệ số `C_lm = √[(2l+1)/(4π) · (l−m)!/(l+m)! · (2 nếu m>0 else 1)]` (xem `real_ylm`). Hàm liên kết Legendre `P_l^m` được tính bằng đệ quy lên (`assoc_legendre`), có pha Condon–Shortley `(−1)^m`.
- **Tọa độ cầu** từ điểm `(x, y, z)`: `r = √(x²+y²+z²)` (kẹp tối thiểu `1e−12`), `θ = arccos(clamp(z/r, −1, 1))`, `φ = atan2(y, x)`.
- **Ánh xạ mặt cắt** trong `amp_at(wx, wy)`: `xz → (wx, 0, wy)`, `xy → (wx, wy, 0)`, `yz → (0, wx, wy)`. Vùng nhìn là hình chữ nhật tâm `(pan_x, pan_y)`, nửa kích thước `rx = zoom · max(aspect, 1)`, `ry = zoom · max(1/aspect, 1)` với `aspect = width/height`; lưới có `gh = resolution` dòng và `gw = clamp(round(resolution · aspect), 16, 1024)` cột.
- **Chồng chập lai** (`superposition = true`): cộng thêm biên độ của một quỹ đạo đối tác `amp += w · ψ_partner`, với `w = +0.8` nếu `seed` chẵn và `w = −0.8` nếu `seed` lẻ. Quỹ đạo đối tác `partner()`: nếu `n = 1` là `(2, 1, 0)`; nếu `l + 1 < n` là `(n, l+1, 0)`; nếu `l > 0` là `(n, l−1, 0)`; còn lại `(n, 1, 0)`. Ví dụ preset `hybrid` (`n=2, l=1`) trộn `2p` với `2s` (cùng mức năng lượng `n=2`).
- **Tương tác chuột:** kéo chuột trái để dịch khung nhìn (`scale = 2·zoom/height`), cuộn con lăn để thu/phóng (`× 1.14` hoặc `× 0.88` khi giữ phím/nút phụ, kẹp `4–80 a₀`), bấm chuột phải để xoay vòng mặt cắt `xz → xy → yz → xz`. `reset()` đưa `pan_x = pan_y = 0`. Mô phỏng tĩnh: `step()` rỗng.

## 3. Bảng điều khiển và cấu hình mẫu

### Khóa điều khiển

| Khóa | Nhãn | Kiểu / miền | Bước | Mặc định | Ý nghĩa và ràng buộc |
|---|---|---|---|---|---|
| `n` | Principal n | 1 – 4 | 1 | 2 | Số lượng tử chính; kẹp `1..4`, tự kẹp `l ≤ n−1` và `m ≤ l` |
| `l` | Angular l | 0 – 3 | 1 | 1 | Số lượng tử quỹ đạo; kẹp `0..n−1`, tự kẹp `m ≤ l` |
| `m` | Magnetic m | 0 – 3 | 1 | 0 | Số lượng tử từ (chỉ dùng `m ≥ 0`), kẹp `0..l` |
| `slice` | Cross-Section | `xz` / `xy` / `yz` | — | `xz` | Mặt phẳng cắt `xz` (XZ Plane), `xy` (XY Plane), `yz` (YZ Plane) |
| `superposition` | Hybrid Superposition | bật / tắt | — | tắt | Bật trộn thêm quỹ đạo đối tác ±0.8 |
| `phase_mix` | Phase Hue / Contour | 0 – 1 | 0.05 | 0.35 | Cường độ tô màu pha đỏ/xanh và đường nút trắng (`0` = tắt cả hai) |
| `zoom` | Scale / Zoom (a₀) | 4 – 80 | 1 | 18 | Bán kính vùng nhìn theo đơn vị Bohr; cũng đổi bằng cuộn chuột |
| `resolution` | Resolution | 64 – 512 | 32 | 192 | Độ phân giải lưới dọc (khi đặt trực tiếp được kẹp `32..512`, khi render kẹp `16..512`) |
| `seed` | Seed | 0 – 9999 | 1 | 1337 | Chỉ điều khiển dấu đối tác chồng chập: chẵn → `+0.8`, lẻ → `−0.8` |

### Cấu hình mẫu (preset)

| ID | Tên | n | l | m | zoom | Chồng chập |
|---|---|---|---|---|---|---|
| `1s` | 1s Ground State | 1 | 0 | 0 | 12 | tắt |
| `2s` | 2s | 2 | 0 | 0 | 24 | tắt |
| `2p` | 2p | 2 | 1 | 0 | 24 | tắt (nhánh mặc định của `apply_preset`) |
| `3d` | 3d | 3 | 2 | 0 | 40 | tắt |
| `4f` | 4f | 4 | 3 | 0 | 60 | tắt |
| `hybrid` | Hybrid Superposition | 2 | 1 | 0 | 24 | bật |

Mọi preset đều đặt lại `pan_x = pan_y = 0` và mặc định tắt chồng chập (chỉ `hybrid` bật); `seed`, `slice`, `phase_mix`, `resolution` được giữ nguyên.

## 4. Chỉ số đo lường và cách đọc

- `n`, `l`, `m`: các số lượng tử hiện tại của quỹ đạo chính.
- `Energy Eₙ`: mức năng lượng Bohr `E_n = −13.6 / n²` (eV, 4 chữ số thập phân), cũng là chỉ số chính (`primary_metric`). Chỉ phụ thuộc `n`, không phụ thuộc `l, m` (suy biến Hydro lý tưởng).
- `Mean Radius ⟨r⟩`: bán kính trung bình lý thuyết `⟨r⟩ = ½[3n² − l(l+1)] a₀` (3 chữ số thập phân). Tăng theo `n`, giảm nhẹ khi `l` lớn.
- `Max Density |ψ|²`: mật độ xác suất cực đại `max |ψ|²` trên lưới khung nhìn hiện tại, định dạng khoa học (ví dụ `1.2345e-1`). Giá trị này phụ thuộc `zoom`, `slice`, `superposition` và chuẩn hóa cục bộ nên chỉ so sánh tương đối khi giữ cùng khung nhìn.
- `Nodes`: tổng số nút `n − 1` (bằng nút bán kính `n − l − 1` cộng nút góc `l`), không tách riêng hai loại.

## 5. Thí nghiệm gợi ý

1. **Nút bán kính và bán kính trung bình (1s → 2s):** Chọn preset `1s`, ghi lại `Energy Eₙ = −13.6000 eV` và `⟨r⟩ = 1.500 a₀`; chuyển sang preset `2s`. Quan sát vòng nút tối ở `r = 2 a₀` và mét `Energy = −3.4000 eV`, `⟨r⟩ = 6.000 a₀`, `Nodes = 1`. Câu hỏi: khi `n` tăng gấp đôi, năng lượng bằng mấy phần và bán kính trung bình tăng mấy lần? Vì sao `2s` có thêm một nút bán kính mà `1s` không có?
2. **Mặt cắt và hình dạng góc (`2p`, đổi `l`, `m`, `slice`):** Chọn preset `2p` (`n=2, l=1, m=0`) ở mặt cắt `xz`: thấy hai múi trên/dưới trục `z` ngăn bởi đường nút ngang `z = 0`. Bấm chuột phải sang `xy`: toàn mặt phẳng gần như tối vì `cos θ = 0` trên `z = 0`. Tăng `l = 1, m = 1`, quan sát ở `xy` xuất hiện hai múi trái/phải, còn ở `yz` gần như triệt tiêu do `cos φ = 0` tại `x = 0`. Câu hỏi: mặt cắt nào làm lộ rõ múi của `Y_11` và vì sao `m` thay đổi số nút góc?
3. **Chồng chập lai phá đối xứng:** Chọn preset `hybrid` (`2p + (−0.8)·2s` do `seed = 1337` lẻ), quan sát múi phía dưới sáng hơn phía trên. Đổi `seed` sang số chẵn (ví dụ `1338`) để đổi dấu thành `+0.8`: ưu thế đảo sang phía trên. Tắt/bật `phase_mix` để thấy rõ đường nút bị uốn cong và vùng dấu đỏ/xanh xen kẽ. Câu hỏi: vì sao hai trạng thái `2s` và `2p` cùng `n = 2` lại tạo được chồng chập có năng lượng xác định?

## 6. Hạn chế mô hình

- Dùng mô hình Hydro lý tưởng không spin, đơn vị a₀ = 1 và công thức Bohr `−13.6/n² eV`: bỏ qua cấu trúc tinh tế, tương tác spin–quỹ đạo, khối lượng hạt nhân hữu hạn và hiệu ứng tương đối tính.
- Chỉ hỗ trợ `m ≥ 0` với cầu điều hòa thực kiểu `cos(mφ)`; không có phần `sin(mφ)`, số lượng tử `m` âm hay pha phức.
- Chế độ chồng chập trộn cố định một quỹ đạo đối tác duy nhất với trọng số `±0.8` theo tính chẵn/lẻ của `seed`, không tối ưu năng lượng hay chuẩn hóa lại toàn phần sau khi cộng.
- Đây là mặt cắt 2D tĩnh (`step()` rỗng), không diễn hoạt tiến trình theo thời gian; trong mặt cắt `xz/xy/yz` với `m > 0`, `cos(mφ)` có thể nhảy dấu qua nửa mặt phẳng đối diện, và `Max Density` được chuẩn hóa theo đỉnh trong khung nhìn nên không so sánh tuyệt đối giữa các mức zoom khác nhau.
- Chỉ số `Nodes` gộp chung `n − 1` nút, không phân biệt nút bán kính (`n − l − 1`) và nút góc (`l`).
