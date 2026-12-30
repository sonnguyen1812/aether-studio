# Đồng bộ hóa Kuramoto (`kuramoto`)

Mô phỏng hiện tượng tự đồng bộ của các bộ dao động pha ghép nối trên vòng tròn, thuộc danh mục **Nổi lên (Emergence)**, colormap mặc định `copper`.

## 1. Hiện tượng quan sát được trên màn hình

- **Các dao động trên vòng tròn**: `N` điểm xếp đều trên vòng ngoài (bán kính `R = 0.36 × min(w, h)`), mỗi điểm mang màu pha `θ_i` theo bảng màu cosine.
- **Kim chỉ pha (`Show Phase Pointers`)**: đoạn thẳng nối vị trí cố định của dao động trên vòng ngoài tới điểm có góc `θ_i` trên vòng tròn trong bán kính `0.72R`.
- **Dải băng pha (`Show Phase Ribbon`)**: đường nối các dao động kề nhau qua các điểm có bán kính `R × (0.55 + 0.4 × (θ_i + π)/(2π))` tại góc xếp chỗ, tạo dải băng uốn lượn theo pha.
- **Vector tham số trật tự (mũi tên vàng)**: đi từ tâm theo hướng `ψ` với độ dài `r × R`. Khi đồng bộ, mũi tên vươn dài gần bán kính vòng tròn; khi mất đồng bộ, mũi tên co ngắn và xoay quanh tâm.
- **Histogram tần số riêng**: 24 cột ở góc dưới phải, biểu diễn phân bố `ω_i` trên `[-1.2 × freq_spread, +1.2 × freq_spread]` (tối thiểu `±0.1`), chuẩn hóa theo cột cao nhất.
- **Tương tác chuột**: kéo/nhấn trên vòng tròn sẽ cộng trực tiếp một lượng pha dương vào các dao động gần góc con trỏ (cường độ `0.8` khi nhấn, `0.25` khi kéo), giảm dần theo khoảng cách góc và khoảng cách tới bán kính vòng.

## 2. Cơ chế vật lý / toán học

Phương trình trong `META`:

```
dθ_i/dt = ω_i + (K/N) Σ_j sin(θ_j - θ_i)
```

Cài đặt thực tế trong `crates/aether-core/src/sims/kuramoto.rs`:

- **Khởi tạo**: pha `θ_i` ngẫu nhiên đều trong `[-π, π)`; tần số riêng `ω_i` ngẫu nhiên đều trong `[-freq_spread, +freq_spread]` bằng bộ sinh `splitmix64` khởi từ `seed`.
- **Lực ghép nối**: mỗi bước tính `Δθ_i = ω_i + (K / deg_i) Σ_{j∈N(i)} sin(θ_j - θ_i)`, với `deg_i = max(|N(i)|, 1)` là bậc láng giềng (do đó với `All-to-All`, mẫu số thực tế là `N - 1` thay vì `N` như ký hiệu trong `META`).
- **Tích phân**: Euler hiện, cập nhật đồng thời `θ_i ← wrap_angle(θ_i + h × Δθ_i)` với `h = self.dt` (clamp `0.0005..0.1`); tham số `dt` truyền vào `step()` bị bỏ qua. `wrap_angle` đưa góc về `[-π, π)` bằng `rem_euclid`.
- **Cấu trúc ghép nối**:
  - `all` (**All-to-All**): mọi cặp `i ≠ j`, bậc `N - 1`.
  - `ring` (**Ring**): chỉ láng giềng trước và sau, bậc `2` khi `N > 2`.
  - `random` (**Random Graph**): mỗi nút chọn tối đa `min(4, N - 1)` láng giềng ngẫu nhiên không trùng (có hướng, dựng một lần).
- **Ảnh hưởng khi đổi tham số**: `freq_spread` vẽ lại `ω_i` tỉ lệ thuận từ cùng chuỗi RNG (không reset pha/bước); `topology` dựng lại danh sách láng giềng; `count` khởi tạo lại dao động; `seed` gọi `reset()` (về bước 0).

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Nhãn (VI) | Miền / tùy chọn | Mặc định | Ý nghĩa |
|---|---|---|---|---|
| `count` | Số dao động | 4–200, bước 1 | 80 | Số bộ dao động `N`; đổi giá trị sẽ khởi tạo lại pha và tần số. |
| `coupling` | Hệ số ghép K | 0–12, bước 0.05 | 2.0 | Cường độ ghép nối `K`. |
| `freq_spread` | Độ lệch tần số | 0–3, bước 0.01 | 1.0 | Biên độ phân bố đều của `ω_i` trong `[-freq_spread, +freq_spread]`. |
| `topology` | Cấu trúc ghép nối | `all` (All-to-All), `ring` (Ring), `random` (Random Graph) | `all` | Kiểu đồ thị láng giềng. |
| `dt` | Bước thời gian | 0.001–0.1, bước 0.001 | 0.02 | Bước tích phân Euler hiện. |
| `trail` | Hiện dải băng pha | bật/tắt | bật (`true`) | Bật/tắt dải băng nối các dao động kề. |
| `show_phase` | Hiện kim chỉ pha | bật/tắt | bật (`true`) | Bật/tắt đoạn kim chỉ hướng pha `θ_i`. |
| `seed` | Hạt giống ngẫu nhiên | 1–9999, bước 1 | 1337 | Khóa RNG `splitmix64`; đổi sẽ reset mô phỏng. |

**Cấu hình mẫu (presets)** — đổi preset luôn đặt `steps = 0` và khởi tạo lại, nhưng giữ nguyên `seed`, `trail`, `show_phase`:

| ID | Tên (VI) | `count` | `coupling` | `freq_spread` | `topology` | `dt` | Ghi chú khởi tạo |
|---|---|---|---|---|---|---|---|
| `desync` | Mất đồng bộ | 100 | 0.2 | 1.5 | `all` | 0.02 | Ngẫu nhiên; ghép yếu, tần số trải rộng. |
| `critical` | Chuyển pha tới hạn | 120 | 2.0 | 1.0 | `all` | 0.02 | Ngẫu nhiên; gần ngưỡng chuyển pha. |
| `sync` | Đồng bộ hoàn toàn | 80 | 8.0 | 0.5 | `all` | 0.02 | Ngẫu nhiên; ghép mạnh, tần số gần nhau. |
| `traveling` | Sóng lan truyền | 100 | 4.0 | 0.4 | `ring` | 0.02 | Pha xếp `θ_i = 2π i/N`, mọi `ω_i = 0.5`. |
| `chimera` | Trạng thái chimera | 140 | 3.5 | 1.0 | `ring` | 0.02 | Nửa đầu `i < N/2`: `θ_i = 0.15 sin(0.05 i)`, `ω_i = 0`; nửa sau: `θ_i = 0.7 i`, `ω_i` ngẫu nhiên trong `[-1.2, 1.2]`. |

## 4. Chỉ số đo lường và cách đọc

- **Order Parameter r**: `r = |(1/N) Σ_j e^{iθ_j}| = sqrt(S_x² + S_y²)`, hiển thị 4 chữ số thập phân, thuộc `[0, 1]` và là `primary_metric` (`order_r`). `r ≈ 1`: các pha khóa chặt (đồng bộ); `r ≈ 0`: pha trải đều khắp vòng tròn (mất đồng bộ); `0 < r < 1`: đồng bộ một phần hoặc đang chuyển pha.
- **Mean Phase ψ**: `ψ = atan2(S_y, S_x)` (rad, 3 chữ số). Hướng của vector trật tự trung bình; có thể nhảy giữa `−π` và `π` tại nhánh cắt.
- **Phase Spread**: `sqrt((1/N) Σ wrap_angle(θ_i − ψ)²)` (rad, 3 chữ số). Độ lệch chuẩn góc quanh pha trung bình; càng nhỏ càng đồng bộ.
- **Oscillators**: số dao động hiện tại `N`.
- **Steps**: số bước tích phân đã thực hiện kể từ lần reset gần nhất.

## 5. Thí nghiệm gợi ý

1. **Chuyển pha theo K**: chọn `critical` (`N = 120`, `K = 2.0`, `freq_spread = 1.0`, `all`), chạy tới khi ổn định và ghi `r`; sau đó lần lượt hạ `K` xuống `1.0`, `0.5` rồi tăng lên `4.0`, `8.0` (hoặc thử `sync`). Quan sát độ dài mũi tên vàng và `Phase Spread`. Câu hỏi: ngưỡng `K` tới hạn nằm quanh đâu? Với phân bố đều trên `[-Δ, Δ]`, lý thuyết mean-field cho `K_c ≈ 4Δ/π ≈ 1.27` (theo chuẩn hóa `K/N`; cài đặt dùng `K/(N-1)` nên lệch nhẹ ở `N` hữu hạn).
2. **Sóng lan truyền và chimera trên vòng tròn**: chọn `traveling` (`ring`, `K = 4.0`, `θ_i = 2π i/N`, `ω = 0.5`) và quan sát dải băng pha cùng kim chỉ pha quay đồng loạt; mũi tên vàng gần như biến mất (`r ≈ 0`) vì pha trải đều 360° dù các dao động chuyển động cùng vận tốc góc. Sau đó chọn `chimera` (`ring`, `N = 140`, `K = 3.5`): nửa đầu giữ pha gần 0 (cụm đồng bộ), nửa sau trôi tự do (cụm hỗn loạn). Câu hỏi: vì sao `traveling` đồng bộ về chuyển động mà `r` vẫn thấp?
3. **Ảnh hưởng của `dt` và cấu trúc ghép nối**: ở `sync` (`K = 8.0`, `freq_spread = 0.5`), tăng `dt` từ `0.02` lên `0.1` rồi giảm về `0.001`; so sánh tốc độ hội tụ và độ ổn định của `r`. Đổi `topology` giữa `all`, `ring`, `random` với cùng `K = 4.0`, `freq_spread = 1.0`, `N = 100`; kéo chuột trên vòng tròn để tác động cục bộ. Câu hỏi: mạng thưa hoặc ngẫu nhiên cần `K` lớn hơn hay nhỏ hơn để đạt cùng `r`, và nhiễu cục bộ lan truyền ra sao?

## 6. Hạn chế mô hình

- Tích phân Euler hiện với bước cố định, không dùng RK4; `dt` lớn (gần `0.1`) hoặc `K` cao có thể gây sai lệch hoặc dao động số.
- Tần số riêng lấy phân bố đều trong `[-freq_spread, +freq_spread]`, không phải Gauss hay Lorentz; kết quả phụ thuộc `seed` và cỡ mẫu `N`.
- Chuẩn hóa thực tế theo bậc láng giềng `deg` (`All-to-All`: `N - 1`; `Ring`: `2`; `Random`: `≤ 4`) khác với ký hiệu `K/N` trong phương trình `META`.
- Đồ thị `random` có hướng và cố định sau khi dựng, không đối xứng hay có trọng số.
- Tương tác chuột chỉ cộng trực tiếp một lượng pha dương vào các dao động gần con trỏ, không mô phỏng trường ngoài vật lý.
- Preset `chimera` chỉ khởi tạo thủ công hai nửa (một nửa khóa `ω = 0`, một nửa ngẫu nhiên), không đảm bảo trạng thái chimera tự duy trì lâu dài.
- Histogram tần số bị kẹp vào miền `±max(1.2 × freq_spread, 0.1)`, nên các `ω_i` ngoài miền bị dồn vào cột biên.
- `sync_param_fields()` để trống; đổi `count`, `freq_spread`, `topology` không reset bộ đếm `Steps` (chỉ đổi `seed` hoặc áp dụng preset mới reset).
