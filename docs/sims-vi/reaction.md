# Phản ứng – Khuếch tán (Reaction-Diffusion)

Mô phỏng hai trường vật chất `u` và `v` vừa khuếch tán qua nhau (toán tử Laplace) vừa phản ứng phi tuyến cục bộ trên lưới 2D tuần hoàn (tối đa 180 ô mỗi cạnh, giữ tỉ lệ khung hình). Gồm 4 mô hình kinh điển: **Gray-Scott**, **FitzHugh-Nagumo**, **Brusselator** và **Barkley Excitable**.

## 1. Hiện tượng quan sát được trên màn hình

- Với **Gray-Scott** và **Brusselator**: từ vài hạt nhân ban đầu, trường `v` lan rộng tạo các hoa văn tự tổ chức như đốm chấm (`spots`), mạng mê cung (`maze`), nhánh san hô (`coral`), các giai đoạn phân bào (`mitosis`) hay các đốm cô lập di chuyển chậm (`solitons`).
- Với **FitzHugh-Nagumo** và **Barkley**: môi trường kích thích truyền xung như mô cơ tim/thần kinh; vết cắt gãy sóng uốn thành sóng xoắn ốc (`spiral`, `scroll_pair`) hoặc vài dải tự quét.
- Hai trường `u` và `v` hiển thị theo bảng màu đồng (`copper`); kéo chuột trái để tiêm hạt nhân/kích thích, kéo chuột phải để vẽ rào chắn làm gãy hoặc chặn sóng, lăn chuột để tăng/giảm bán kính cọ.

## 2. Cơ chế vật lý – toán học theo code

Mỗi bước thời gian tính **Euler hiện** trực tiếp (không phụ thuộc giá trị `dt` đầu vào, mỗi lần gọi chạy thêm `steps_per_frame` lần lặp) với Laplacian 5 điểm rời rạc trên lưới tuần hoàn:

$$\nabla^2 f_{x,y} = f_{x+1,y} + f_{x-1,y} + f_{x,y+1} + f_{x,y-1} - 4f_{x,y}$$

Sau mỗi bước, trường hoạt động cục bộ được ghi lại là `activity = |u_mới − u_cũ| + |v_mới − v_cũ|`. Các mô hình cụ thể (đều kẹp biên sau mỗi bước):

- **Gray-Scott** (kẹp `[0, 1.2]`, trạng thái nghỉ `(1, 0)`):
  `u_t = Du·∇²u − u·v² + F(1 − u)`, `v_t = Dv·∇²v + u·v² − (F + k)v`.
- **FitzHugh-Nagumo** (kẹp `[-2.5, 2.5]`, nghỉ `(-1.2, -0.6)`): `a = 0.12 + (F − 0.005)·1.2`, `ε = 0.08 + (k − 0.03)·2`, `I_ext = 0.35`:
  `u_t = Du·∇²u + u − u³/3 − v + I_ext`, `v_t = 0.25·Dv·∇²v + ε(u + a − 0.7v)`.
- **Brusselator** (kẹp `[0, 4.0]`, nghỉ `(1, 1)`): `a = clamp(20F, 0.6, 2.2)`, `b = clamp(45k, 1.5, 3.4)`:
  `u_t = Du·∇²u + a − (b+1)u + u²v`, `v_t = Dv·∇²v + bu − u²v`.
- **Barkley** (kẹp `[0, 1.2]`, nghỉ `(0, 0)`): `a = 0.75`, `b = 0.02 + (k − 0.03)·0.5`, `ε = 0.08`:
  `u_t = Du·∇²u + (1/ε)u(1−u)(u − (v+b)/a)`, `v_t = 0.25·Dv·∇²v + u − v`.

**Khởi tạo & tương tác**: Gray-Scott/Brusselator đặt 7 chấm tròn giả ngẫu nhiên (hạt giữa cố định, 6 hạt quanh theo `seed`), kích thước lõi `clamp(round(0.055·min(gw,gh)), 3, 9)`. FHN/Barkley khởi tạo sóng gãy. Kéo chuột trái tiêm `(u, v)`: GS/Brusselator `(0.25, 0.95)`, FHN `(1.5, -0.2)`, Barkley `(1, 0)`. Kéo chuột phải chèn rào chắn: GS `(1, 0)`, Brusselator `(1, 1)`, FHN `(-2, 1.5)`, Barkley `(0, 1)`.

## 3. Bảng điều khiển và cấu hình mẫu

| Khóa | Ý nghĩa | Miền / Bước | Mặc định |
|---|---|---|---|
| `model` | Mô hình phản ứng | `gray_scott`, `fitzhugh_nagumo`, `brusselator`, `barkley` (đổi mô hình sẽ reset) | `gray_scott` |
| `viz` | Kiểu hiển thị | `b` (nồng độ V), `u` (U), `diff` (U−V), `activity` (độ hoạt động) | `b` |
| `feed` | Tốc độ nuôi `F` / tham số `a` | 0.005 – 0.12, bước 0.001 | 0.0545 |
| `kill` | Tốc độ tiêu diệt `k` / tham số `b` | 0.03 – 0.075, bước 0.0005 | 0.062 |
| `diffusion_u` | Hệ số khuếch tán `Du` | 0.05 – 0.35, bước 0.005 | 0.16 |
| `diffusion_v` | Hệ số khuếch tán `Dv` | 0.02 – 0.2, bước 0.002 | 0.08 |
| `steps_per_frame` | Số bước con mỗi khung hình | 1 – 12 | 4 |
| `brush_radius` | Bán kính cọ vẽ (ô lưới; cuộn chuột ±1) | 1 – 20 | 5 |
| `seed` | Hạt giống tạo 7 chấm ban đầu (đổi sẽ reset) | 0 – 9999, bước 1 | 1337 |

**Cấu hình mẫu (7 preset)**:
- `spiral` – **Sóng xoắn ốc**: FitzHugh-Nagumo, `F=0.05, k=0.055, Du=0.18, Dv=0.04`, khởi tạo góc phần tư kích thích.
- `scroll_pair` – **Cặp sóng cuộn**: Barkley, `F=0.0545, k=0.062, Du=0.22, Dv=0.02`, hai dải kích thích kèm hai rào chắn tạo hai tâm xoắn.
- `coral` – **San hô**: Gray-Scott, `F=0.0545, k=0.062, Du=0.16, Dv=0.08`.
- `mitosis` – **Phân bào**: Gray-Scott, `F=0.0367, k=0.0649, Du=0.16, Dv=0.08`.
- `maze` – **Mê cung**: Gray-Scott, `F=0.029, k=0.057, Du=0.16, Dv=0.08`.
- `spots` – **Đốm chấm**: Gray-Scott, `F=0.03, k=0.062, Du=0.16, Dv=0.08`.
- `solitons` – **Soliton**: Gray-Scott, `F=0.014, k=0.045, Du=0.16, Dv=0.08`.

## 4. Chỉ số đo lường (metrics)

- **Model**: tên mô hình đang chạy.
- **V mass** (chỉ số chính): tổng `∑v` trên toàn lưới — cho biết lượng “chất phản ứng” tích lũy.
- **Peak V**: giá trị `v` cực đại — đo cường độ đỉnh sóng/hoa văn.
- **Coverage**: tỉ lệ phần trăm ô có `v` vượt ngưỡng — ngưỡng `0.15` (Gray-Scott/Barkley), `0.1` (FHN), `1.4` (Brusselator).
- **Feed F / Kill k**: giá trị tham số nuôi và tiêu diệt hiện tại.
- **Steps**: tổng số bước con đã thực thi kể từ lần reset gần nhất.

## 5. Thí nghiệm gợi ý

1. **Bản đồ tham số Gray-Scott**: Chọn `coral`, giữ `Du=0.16, Dv=0.08`, sau đó đổi lần lượt sang `mitosis` (`F=0.0367, k=0.0649`), `maze` (`F=0.029, k=0.057`), `spots` (`F=0.03, k=0.062`). Quan sát sự chuyển pha hình thái của `V mass` và `Coverage`; câu hỏi: vùng `F–k` nào cho nhiều nhánh rẽ so với đốm tĩnh và tại sao?
2. **Gãy sóng & tạo sóng xoắn**: Chạy `spiral` (FitzHugh-Nagumo) hoặc `scroll_pair` (Barkley), bật `viz = activity` để nhìn rõ mặt sóng. Dùng chuột phải vẽ rào chắn chéo cắt ngang một mặt sóng đang lan, rồi quan sát xem đầu tự do có cuộn thành xoắn ốc mới không. Thử lăn chuột đổi `brush_radius` xem rào chắn dày/mỏng tác động khác nhau thế nào.
3. **Vai trò khuếch tán nhiên liệu**: Trên `solitons`, tăng dần `diffusion_u` từ 0.16 lên 0.35 hoặc giảm `diffusion_v` xuống 0.02. Quan sát `Peak V` và `V mass`; câu hỏi: tỉ số `Du/Dv` ảnh hưởng ra sao đến kích thước đốm và tính ổn định của hoa văn?

## 6. Hạn chế mô hình

- Tích phân Euler hiện với `dt = 1` và Laplacian rời rạc nên độ ổn định phụ thuộc lưới (tối đa 180×180, biên tuần hoàn); không có chiều sâu 3D hay biên hình học tùy ý.
- Tham số `F`, `k` trong FitzHugh-Nagumo, Brusselator và Barkley được ánh xạ lại theo công thức riêng thay vì dùng trực tiếp ý nghĩa hóa học.
- Không mô phỏng nhiễu nhiệt, thời gian chờ trễ phức tạp hay tương tác nhiều hơn hai loài hóa chất.
