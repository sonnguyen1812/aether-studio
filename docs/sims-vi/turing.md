# Hoa văn Turing (`turing`)

> Danh mục: Sinh học (Biology) · Phương trình: `∂a/∂t = D_a∇²a + ρ(a²/h − μ_a a),  ∂h/∂t = D_h∇²h + ρ(a² − μ_h h)`

## 1. Hiện tượng quan sát được trên màn hình

Trên lưới tuần hoàn 128×128 (biên nối vòng toroidal), màn hình hiển thị hai trường hóa chất bằng bảng màu `viridis` (giá trị chuẩn hóa động từ 0 tới cực đại của khung hình):

- Ban đầu lưới gần như đồng nhất (chỉ có nhiễu nhỏ quanh trạng thái nền), rồi sau vài chục bước xuất hiện các mảng sáng–tối li ti và nhanh chóng tự tổ chức thành hoa văn ổn định: chấm tròn đều, vân sọc ngang song song, mê lộ uốn lượn hoặc mạng lỗ đảo ngược.
- Chế độ hiển thị (`view_mode`):
  - `both` (mặc định): trộn `0,85·a + 0,15·h` để thấy tổng thể hình thái.
  - `a`: chỉ riêng trường chất hoạt hóa (vùng sáng là nơi `a` cao).
  - `h`: chỉ riêng trường chất ức chế (vùng sáng là nơi `h` cao, thường bao quanh hoặc đối kháng với `a`).
- Tương tác con trỏ trên vùng mô phỏng (nhấn hoặc kéo chuột):
  - Chuột trái: gieo một đĩa bán kính 4 ô chất hoạt hóa `a` (cộng tối đa `+3,0·w`, kẹp `[0, 20]`).
  - Chuột phải: bơm một đĩa bán kính 4 ô chất ức chế `h` (cộng tối đa `+4,0·w`, kẹp `[0,05, 40]`).
  - Có thể dùng chuột để gieo mầm chấm mới, khoét lỗ trên hoa văn hoặc cắt đứt vân sọc.

## 2. Cơ chế vật lý / toán học (theo code)

Mô hình là hệ phản ứng–khuếch tán Gierer–Meinhardt hai trường trên lưới `N = 128` với biên tuần hoàn:

- Phương trình trong `META`:
  - `∂a/∂t = D_a∇²a + ρ(a²/h − μ_a a)`
  - `∂h/∂t = D_h∇²h + ρ(a² − μ_h h)`
- Trong `step()`, các hệ số phản ứng được nhân tỉ lệ `×30` so với tham số giao diện: `ρ = 30·feed_rate`, `μ_a = 30·decay_rate`, `μ_h = 30·(1,2·decay_rate)`.
- Nguồn tự xúc tác của `a` có thêm hệ số bão hòa: `prod = ρ·(a²/h) / (1 + sat·a²)` (khi `saturation = 0` khớp đúng `ρ·a²/h`); phương trình `h` giữ `ρ·a² − μ_h·h`.
- Rời rạc hóa:
  - Laplacian 5 điểm tuần hoàn: `∇²f(x,y) = f(x−1,y) + f(x+1,y) + f(x,y−1) + f(x,y+1) − 4f(x,y)`, chỉ số vòng qua biên (`0 ↔ 127`).
  - Cập nhật Euler hiện (explicit Euler) với bộ đệm kép `an, hn` (Jacobi), sau mỗi bước con đổi chỗ hai mảng.
  - Mỗi ô kẹp cứng `a ∈ [0, 20]`, `h ∈ [0,05, 40]`; trước khi tính dùng `av = max(a, 0)`, `hv = max(h, 0,05)`.
- Bước thời gian thích nghi:
  - `dt_target = min(dt · time_scale · 18, 2,0)` (với `dt` mặc định ≈ 1/60 s).
  - Bước con tối đa `max_h = min(0,2 / max(D_a, D_h, 1e-4), 0,03 / max(30·feed_rate, 0,1), 0,1)`.
  - `substeps = clamp(ceil(dt_target / max_h), 1, 32)`, `h_dt = dt_target / substeps`.
  - Mỗi lần gọi `step()` chạy `substeps` bước Euler rồi tăng `steps` thêm 1.
- Khởi tạo (`reset()`):
  - Trạng thái nền: `a* = (1,2·decay_rate) / max(decay_rate, 1e-4)` (bằng `1,2` với mọi `decay_rate > 0`), `h* = clamp(feed_rate·1,2·decay_rate / max(decay_rate², 1e-5), 0,2, 20)` (tức `clamp(1,2·feed_rate/decay_rate, 0,2, 20)`).
  - Nhiễu đều nhỏ `n1, n2 ∈ [−0,03, 0,03]` từ RNG LCG khởi tạo bằng `seed`.
  - Ngoài ra tùy preset có nhiễu định hướng/gieo mầm riêng:
    - `spots` và `labyrinth`: `a = clamp(a*(1+n1), 0, 20)`, `h = clamp(h*(1+n2), 0,05, 40)`.
    - `stripes`: thêm sóng dọc trục y `band = 0,03·sin(0,45·y + 1,5·(rnd−0,5))` vào `a` (`+band`) và `h` (`+0,5·band`) để khuyến khích vân ngang song song.
    - `holes`: nền `a` cao hơn (`1,15·a*`), `h` thấp hơn (`0,75·h*`) cộng đỉnh ức chế thưa (`+2,8` với xác suất 12%).
    - `self_rep`: nền thấp (`0,7·a*`, `0,7·h*`) cộng mầm hoạt hóa thưa (`+2,0` với xác suất 4%).
- Cơ chế hình thành hoa văn: vì `D_h > D_a` (chất ức chế khuếch tán nhanh hơn chất hoạt hóa), `a` tự khuếch đại tại chỗ còn `h` lan xa hơn và kìm hãm lân cận, phá vỡ đối xứng của trạng thái đồng nhất thành các cấu trúc tuần hoàn ổn định.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Nhãn (VI) | Miền giá trị (bước) | Mặc định | Ý nghĩa |
|---|---|---|---|---|
| `feed_rate` | Tốc độ sản xuất ρ | 0,01–0,2 (0,005) | 0,08 | Tốc độ sản xuất `ρ` (code nhân 30); tăng làm phản ứng mạnh hơn, thay đổi mật độ/bước sóng hoa văn |
| `decay_rate` | Tốc độ suy giảm | 0,005–0,1 (0,005) | 0,03 | Tốc độ suy giảm `μ_a` (và `μ_h = 1,2·decay_rate`, nhân 30); quyết định trạng thái nền `h*` và độ ổn định |
| `diff_a` | Khuếch tán chất hoạt hóa | 0,02–0,5 (0,01) | 0,15 | Hệ số khuếch tán `D_a` (`new()` và preset `spots` khởi tạo 0,08); càng nhỏ hoa văn càng mịn, bước sóng ngắn |
| `diff_h` | Khuếch tán chất ức chế | 0,2–2,0 (0,05) | 0,8 | Hệ số khuếch tán `D_h`; cần lớn hơn `D_a` để ức chế tầm xa hoạt động |
| `saturation` | Độ bão hòa | 0,0–0,2 (0,01) | 0,05 | Thêm mẫu số `(1 + sat·a²)` vào nguồn tự xúc tác của `a`, hạn chế bùng nổ khi `a` lớn |
| `time_scale` | Tốc độ thời gian | 0,1–3,0 (0,1) | 1,0 | Hệ số nhân tốc độ tiến hóa (`dt_target`) |
| `view_mode` | Chế độ hiển thị | `both` / `a` / `h` | `both` | Chọn trường hiển thị: trộn `0,85a+0,15h`, riêng `a`, hoặc riêng `h` |
| `seed` | Hạt giống | 1–9999 (1) | 1337 | Hạt giống RNG; đổi giá trị sẽ gọi `reset()` để tạo bố cục nhiễu ban đầu mới |

Các preset (`apply_preset` gán tham số rồi gọi `reset()`):

| id | Tên (VI) | Tham số đặc trưng |
|---|---|---|
| `spots` | Chấm tròn | `feed_rate=0,08`, `decay_rate=0,03`, `diff_a=0,08`, `diff_h=0,8`, `saturation=0,05` (nhiễu đều nhỏ) |
| `stripes` | Vân sọc | `feed_rate=0,05`, `decay_rate=0,025`, `diff_a=0,05`, `diff_h=0,85`, `saturation=0,0` (nhiễu dạng sóng dọc y tạo vân ngang song song) |
| `labyrinth` | Mê lộ | `feed_rate=0,07`, `decay_rate=0,03`, `diff_a=0,06`, `diff_h=0,9`, `saturation=0,02` |
| `holes` | Lỗ đảo ngược | `feed_rate=0,1`, `decay_rate=0,04`, `diff_a=0,07`, `diff_h=1,0`, `saturation=0,04` (nền `a` cao, gieo đỉnh `h` thưa) |
| `self_rep` | Tự nhân bản | `feed_rate=0,14`, `decay_rate=0,035`, `diff_a=0,12`, `diff_h=1,2`, `saturation=0,08` (nền thấp, gieo mầm `a` thưa) |

## 4. Chỉ số đo lường (metrics) và cách đọc

| Chỉ số | Công thức trong code | Cách đọc |
|---|---|---|
| `Pattern Contrast` (chỉ số chính) | `max((a_max − a_min) / (a_max + a_min + 1e-6), 0)` trên toàn lưới `a` | Ban đầu ≈ 0 (gần đồng nhất); tăng nhanh khi bất ổn định Turing phá vỡ đối xứng rồi bão hòa ở mức độ tương phản đỉnh–đáy của hoa văn |
| `Activator Mass` | Trung bình cộng `a` trên `128×128` (`mean_a`) | Mức nền/tổng lượng chất hoạt hóa; thay đổi theo `feed_rate`, `decay_rate` hoặc khi gieo chuột |
| `Dominant Wavelength` | Đếm số lần dấu `a − mean_a` đổi giữa hai ô kề nhau theo x và y trên vòng tuần hoàn (`cx + cy`); `crossings = (cx + cy)/(2·128)`, `λ = 128 / crossings` (0 nếu `crossings ≤ 1e-6`) | Bước sóng trung bình theo số ô lưới: hoa văn càng dày đặc (nhiều chấm/vân) thì `λ` càng nhỏ; `λ = 0` khi lưới còn đồng nhất hoặc chưa có điểm cắt mức trung bình |
| `Steps` | Số lần gọi `step()` (mỗi lần gồm nhiều bước con Euler) | Thời gian tiến hóa mô phỏng |

## 5. Thí nghiệm gợi ý

**Thí nghiệm 1 — Phá vỡ đối xứng từ trạng thái gần đồng nhất.**
Chọn preset `spots` (`feed_rate=0,08`, `decay_rate=0,03`, `diff_a=0,08`, `diff_h=0,8`, `saturation=0,05`), `seed=1337`, `time_scale=1.0`. Theo dõi `Pattern Contrast` và `Dominant Wavelength` ở những bước đầu rồi đổi `seed` sang 42 và 999.
*Quan sát*: `Pattern Contrast` xuất phát rất nhỏ rồi tăng mạnh sau vài chục bước; `Dominant Wavelength` chuyển từ 0 sang giá trị hữu hạn ổn định. Đổi `seed` làm vị trí các chấm xếp khác nhau nhưng mật độ/bước sóng thống kê tương tự.
*Câu hỏi*: Vì sao cùng tham số nhưng hạt giống khác cho bố cục khác, và điều gì khiến hệ không quay lại trạng thái đồng nhất?

**Thí nghiệm 2 — Vai trò của `D_h > D_a` và chuyển đổi hình thái.**
Từ preset `spots` (`diff_a=0,08`, `diff_h=0,8`), chạy tới khi hoa văn ổn định rồi thử giảm `diff_h` xuống `0,25` hoặc tăng `diff_a` lên `0,35`. Sau đó so sánh preset `stripes` (`saturation=0,0`, `feed_rate=0,05`) với `labyrinth` (`saturation=0,02`, `feed_rate=0,07`) và `holes`.
*Quan sát*: khi đảo ngược tỉ lệ khuếch tán (`D_h` không còn lớn hơn nhiều so với `D_a`), hoa văn Turing suy yếu, thô đi hoặc biến mất; giữa các preset, mật độ chấm và bước sóng (`Dominant Wavelength`) thay đổi rõ rệt.
*Câu hỏi*: Vì sao chất ức chế phải khuếch tán nhanh hơn chất hoạt hóa thì bất ổn định Turing mới hình thành, và `saturation` ảnh hưởng thế nào tới biên độ hoa văn?

**Thí nghiệm 3 — Can thiệp cục bộ bằng chuột trái/phải và đối chiếu hai trường.**
Chọn preset `holes` hoặc `self_rep`, chạy đến khi có hoa văn ổn định. Nhấn giữ chuột trái gieo mầm `a` vào vùng tối, rồi nhấn giữ chuột phải bơm `h` vào giữa một chấm sáng. Lần lượt chuyển `view_mode` sang `a` và `h`.
*Quan sát*: mầm `a` phát triển thành chấm sáng mới; vùng bơm `h` bị xóa/khoét lỗ hoặc đảo màu cục bộ rồi dần ổn định lại; ở chế độ `h` thấy rõ vùng `h` cao bao quanh/đối kháng với cụm `a`.
*Câu hỏi*: Tại sao gieo `a` tạo chấm mới còn gieo `h` tạo lỗ, và kích thước đĩa gieo (bán kính 4 ô) liên quan gì tới bước sóng hoa văn?

## 6. Hạn chế của mô hình

- **Lưới cố định và biên tuần hoàn**: chỉ `128×128` ô với biên nối vòng toroidal, không có hiệu ứng biên thật.
- **Euler hiện có giới hạn**: tối đa 32 bước con mỗi khung hình và kẹp cứng `a ∈ [0, 20]`, `h ∈ [0,05, 40]`; khi tham số cực đoan (`diff_h` hoặc `feed_rate` lớn), bước con có thể không đủ nhỏ hoặc giá trị bị kẹp làm lệch nghiệm so với phương trình liên tục.
- **Khác biệt phương trình `META` và code**: `META` không ghi số hạng bão hòa `1/(1 + sat·a²)` trong phương trình `a`, và các hệ số phản ứng trong code được nhân `×30` so với giá trị tham số giao diện.
- **Hiển thị chuẩn hóa động**: lấy mẫu lân cận gần nhất và chuẩn hóa `0..max` theo từng khung hình nên màu sắc thay đổi theo mức lớn nhất của trường đang xem.
- **Mô hình lý tưởng hóa**: chỉ có hai trường phản ứng–khuếch tán liên tục, không mô tả tế bào, dòng chảy hay lực cơ học; thao tác chuột chỉ là ngoại lực minh họa.
