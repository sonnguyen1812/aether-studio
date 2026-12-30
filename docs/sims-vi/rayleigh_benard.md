# Đối lưu Rayleigh–Bénard (Rayleigh–Bénard Convection)

- **ID:** `rayleigh_benard` — **Danh mục:** Chất lưu — **Bảng màu mặc định:** `inferno`
- **Cài đặt:** lưới 64×40 ô, `DX = 1/GY = 0,025` (hộp vật lý 1,6 × 1,0), tuần hoàn theo trục x, hai bản đáy/đỉnh trượt tự do (`ψ = 0`).

## 1. Hiện tượng quan sát được trên màn hình

Một lớp chất lưu nằm giữa bản nóng phía dưới (T = 1, hiển thị sáng vàng/trắng theo bảng màu `inferno`) và bản lạnh phía trên (T = 0, hiển thị tối sẫm). Khi số Rayleigh thấp, màu nhiệt độ chuyển mượt theo phương đứng — chất lưu chỉ dẫn nhiệt, gần như đứng yên. Vượt ngưỡng tới hạn, nhiễu nhiệt ban đầu bị khuếch đại thành các **cuộn đối lưu xoay ngược chiều nhau**: chất nóng trồi lên thành cột, chất lạnh chìm xuống xen kẽ, đường đẳng nhiệt uốn lượn. Ở số Rayleigh lớn, dòng chảy vỡ thành các **cột nhiệt (plume)** bốc lên hỗn loạn, liên tục đổi hình. Chế độ hiển thị có thể chuyển sang **Độ xoáy** (các dải xoáy dương/âm xen kẽ ở hai bên cột nhiệt) hoặc **Tốc độ** (vùng dòng chảy mạnh nhất nằm giữa các cuộn).

## 2. Cơ chế vật lý và toán học (đúng theo code)

Phương trình trong `META`:

```
∂ω/∂t + u·∇ω = ν∇²ω + Ra·∂T/∂x,   ∂T/∂t + u·∇T = κ∇²T,   u = ∇×ψ,   ∇²ψ = −ω
```

**Trường được giải:** nhiệt độ `T` (đáy cố định 1, đỉnh cố định 0), độ xoáy `ω`, hàm dòng `ψ` (mỗi bước con cập nhật 10 vòng lặp SOR hệ số 1,7 để giải `∇²ψ = −ω`). Vận tốc suy từ `ψ`: `u = ∂ψ/∂y`, `v = −∂ψ/∂x`; `ψ = 0` trên hai bản nên biên đáy/đỉnh không thấm và trượt tự do.

**Rời rạc hóa:**
- Laplace 5 điểm cho `∇²ω` và `∇²T` (tuần hoàn theo x, một phía theo y tại biên).
- Advection dùng **upwind bậc 1** cho cả `ω` và `T`; nguồn nổi là sai phân trung tâm `∂T/∂x` (trong code hệ số là 1, không nhân thêm `Ra`).
- Cập nhật: `ω ← ω + h(ν∇²ω − u·∇ω + ∂T/∂x)`, `T ← T + h(κ∇²T − u·∇T)`; kẹp `ω ∈ [−200, 200]`, `T ∈ [−0,2, 1,2]`.
- **Tham số hiệu dụng:** `Ra_eff = max(Ra·buoyancy, 100)`, `Pr_eff = max(Pr, 0,05)`, sau đó
  `ν = √(Pr_eff / Ra_eff) · max(10·viscosity, 0,1)`, `κ = √(1 / (Pr_eff·Ra_eff)) · max(10·diffusion, 0,1)`.
  Như vậy `Ra_eff` đi vào qua `ν, κ`; tỷ số `ν/κ = Pr` (khi `viscosity = diffusion`). Tăng `viscosity` hoặc `diffusion` làm tăng tiêu tán và đẩy hệ về phía dẫn nhiệt.
- **Bước thời gian:** mỗi lần gọi `step(dt)` tính `total = dt · time_scale · 0,4`, chọn `h_max = min(0,18·DX²/ν, 0,02)`, chia thành `substeps = clamp(ceil(total/h_max), 1, 64)` bước con.
- **Khởi tạo (`reset`):** `T(x,y) = 1 − y/(GY−1) + pert + noise` (nhiễu ngẫu nhiên ±0,005), với `pert = amp·cos(2πk·x/GX)·sin(πy/(GY−1))`; `amp = 0,15` cho preset `turbulent`, ngược lại `0,04`; `k = 1` cho preset `rolls` (một cặp cuộn), `k = 2` cho các preset khác. `ω = ψ = 0`, `Nu = 1`.
- **Tương tác chuột:** kéo chuột trái đặt `T = 1` và cộng xoáy `±3` xen kẽ theo cột (`px` chẵn/lẻ) trên khối 4×4 ô (thả cột nóng); kéo chuột phải đặt `T = 0` (làm lạnh cục bộ).

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Nhãn | Miền / Bước | Mặc định | Ý nghĩa |
|---|---|---|---|---|
| `rayleigh` | Số Rayleigh | 500 – 50000 / 500 | 8000 | Số Rayleigh danh nghĩa; kết hợp `buoyancy` tạo `Ra_eff` điều khiển `ν, κ` |
| `prandtl` | Số Prandtl | 0,1 – 20 / 0,1 | 1,0 | Tỷ số khuếch tán động học / khuếch tán nhiệt `ν/κ` |
| `buoyancy` | Độ nổi | 0,1 – 5,0 / 0,1 | 1,0 | Nhân vào `Ra` (`Ra_eff = Ra·buoyancy`) |
| `viscosity` | Độ nhớt | 0,01 – 0,5 / 0,01 | 0,1 | Hệ số nhân độ nhớt `max(10·viscosity, 0,1)` trong `ν` |
| `diffusion` | Khuếch tán nhiệt | 0,01 – 0,5 / 0,01 | 0,1 | Hệ số nhân khuếch tán `max(10·diffusion, 0,1)` trong `κ` |
| `time_scale` | Tốc độ thời gian | 0,1 – 3,0 / 0,1 | 1,0 | Nhân thời gian mô phỏng mỗi bước (`total = dt·time_scale·0,4`) |
| `view_mode` | Chế độ hiển thị | `temp`, `vorticity`, `speed` | `temp` | Trường vẽ lên màn hình: Nhiệt độ, Độ xoáy (`0,25ω+0,5`), Tốc độ (`|u|`) |
| `seed` | Hạt giống | 1 – 9999 / 1 | 1337 | Hạt RNG; đổi giá trị sẽ gọi `reset()` |

| Preset ID | Tên | Ra | buoyancy | viscosity | diffusion | Đặc điểm khởi tạo |
|---|---|---|---|---|---|---|
| `conduction` | Dẫn nhiệt | 1000 | 0,5 | 0,1 | 0,1 | `Ra_eff = 500`, `k = 2`, `amp = 0,04` — dưới ngưỡng, truyền dẫn ổn định |
| `onset` | Chớp đối lưu | 1800 | 1,0 | 0,1 | 0,1 | `Ra_eff = 1800` — ngay trên ngưỡng tới hạn cổ điển (~1708), cuộn mọc chậm |
| `rolls` | Cuộn đối lưu | 8000 | 1,0 | 0,1 | 0,1 | `k = 1`, `amp = 0,04` — một cặp cuộn xoay ngược chiều ổn định |
| `plumes` | Cột nhiệt | 15000 | 1,0 | 0,08 | 0,1 | `k = 2`, `amp = 0,04` — cột nhiệt nóng bốc lên, dao động rõ |
| `turbulent` | Đối lưu rối | 40000 | 1,0 | 0,05 | 0,08 | `k = 2`, `amp = 0,15` — nhiễu lớn, đối lưu rối mạnh |

Lưu ý: `apply_preset` chỉ đặt 4 tham số (`rayleigh`, `buoyancy`, `viscosity`, `diffusion`) rồi gọi `reset()`; `prandtl` và `time_scale` giữ nguyên giá trị hiện tại. Preset không xác định sẽ rơi về `rolls`.

## 4. Chỉ số đo lường và cách đọc

| Chỉ số | Công thức trong code | Cách đọc |
|---|---|---|
| **Nusselt Number** (chỉ số chính) | Trung bình theo x của `(T(x,0) − T(x,1))/DX`, kẹp `[0, 50]` | Tỷ số thông lượng nhiệt thực / thông lượng dẫn thuần (`1/H`). `≈ 1` là dẫn nhiệt; càng lớn đối lưu tải nhiệt càng mạnh |
| **Max Speed** | `max √(u²+v²)` trên lưới (bước con cuối) | Tốc độ dòng chảy cực đại; `≈ 0` khi đứng yên, tăng khi cuộn/cột nhiệt hình thành |
| **Kinetic Energy** | `(1/N) Σ ½(u²+v²)` | Động năng trung bình mỗi ô; tăng khi chuyển sang đối lưu, dao động mạnh ở chế độ rối |
| **Steps** | Số lần gọi `step()` | Số bước mô phỏng đã chạy (không phải số bước con) |

## 5. Thí nghiệm gợi ý

1. **Dẫn nhiệt vs Cuộn đối lưu:** chạy preset `conduction` (Ra = 1000, buoyancy = 0,5 → `Ra_eff = 500`), quan sát vài giây rồi chuyển sang `rolls` (Ra = 8000, `k = 1`). Ghi lại `Nusselt Number`, `Max Speed`, `Kinetic Energy` ở hai trạng thái và chuyển `view_mode` sang `vorticity` để thấy hai dải xoáy đối xứng. Câu hỏi: vì sao ở `conduction` `Nu` vẫn xấp xỉ 1 dù đã có nhiễu sin ban đầu, còn ở `rolls` `Nu` vượt 1 rõ rệt?
2. **Tìm ngưỡng chớp đối lưu:** chọn `onset` (Ra = 1800), so sánh với `conduction` và `rolls`. Sau đó giữ nguyên `rayleigh` và thay đổi lần lượt `viscosity` (0,05 → 0,2), `diffusion` (0,05 → 0,2) và `buoyancy` (0,5 → 2,0), hoặc đổi `seed` (1, 1337, 4242) để xem thời điểm cuộn xuất hiện thay đổi ra sao. Câu hỏi: tham số nào làm hệ vượt ngưỡng dẫn → đối lưu nhanh nhất, và hạt giống ảnh hưởng thế nào đến hướng cuộn?
3. **Cột nhiệt, đối lưu rối và nhiễu do người dùng:** lần lượt chạy `plumes` (Ra = 15000) và `turbulent` (Ra = 40000), bật `view_mode = speed` rồi `vorticity`; sau đó kéo chuột trái thả cột nóng kèm xoáy và kéo chuột phải làm lạnh cục bộ trong preset `rolls`. Thử tăng `prandtl` từ 1 lên 10 rồi giảm về 0,2 để xem dòng chảy đổi tính chất. Câu hỏi: cột nhiệt nóng sinh ra ở đâu và vì sao xoáy `±3` xen kẽ theo cột giúp kích thích đối lưu?

## 6. Hạn chế mô hình

- Lưới 2D thô 64×40, advection upwind bậc 1 gây khuếch tán số đáng kể; `∇²ψ = −ω` chỉ giải 10 vòng SOR mỗi bước con nên không hội tụ chính xác.
- Phương trình là dạng Boussinesq chuẩn hóa: hệ số nguồn nổi trong code là `+∂T/∂x` (không nhân `Ra`), còn `Ra` chỉ tác động gián tiếp qua `ν` và `κ`; `viscosity`/`diffusion` là hệ số nhân, không phải độ nhớt vật lý tuyệt đối.
- Biên đáy/đỉnh trượt tự do (`ψ = 0`) và không thấm, theo x tuần hoàn; không có ma sát bản, không có nén được, không có phụ thuộc nhiệt độ của `ν, κ`, không mô phỏng 3D.
- Các trường bị kẹp cứng (`ω ∈ [−200, 200]`, `T ∈ [−0,2, 1,2]`, `Nu ∈ [0, 50]`) và số bước con tối đa 64 nên ở `time_scale` lớn hoặc tham số cực đoan kết quả có thể bão hòa/sai lệch so với phương trình liên tục.
