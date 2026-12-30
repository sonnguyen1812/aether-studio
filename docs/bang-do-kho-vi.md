# Bảng độ khó mô phỏng (Aether)

Tài liệu tóm tắt phân loại một số mô phỏng tiêu biểu theo độ khó thao tác và phân tích, kèm preset gợi ý để bắt đầu và một chỉ số chính cần theo dõi (theo [simulations.md](simulations.md)).

## Cách đọc bảng

- **Nhập môn**: thao tác trực quan (kéo chuột, cuộn zoom), quan sát hoa văn hoặc chuyển động ngay mà không cần tinh chỉnh nhiều tham số.
- **Trung cấp**: cần hiểu ý nghĩa vật lý của 2–3 tham số chính và biết kiểm tra tính ổn định nghiệm số.
- **Nâng cao**: đòi hỏi nắm rõ lược đồ số trị (FFT, FDTD, BGK, Boussinesq, cộng hưởng quỹ đạo) và điều chỉnh bước thời gian/độ nhớt cẩn thận.

## Phân loại theo độ khó

| Độ khó | Mô phỏng | Preset nên bắt đầu | Chỉ số nên theo dõi |
|---|---|---|---|
| Nhập môn | Fractal Explorer (`fractal`) | `mandelbrot_seashore` (Mandelbrot Seashore) | `Mean Escape` |
| Nhập môn | Boids Flocking (`boids`) | `murmuration` (Murmuration) | `Order φ` |
| Nhập môn | Reaction-Diffusion (`reaction`) | `coral` (Coral) | `B mass` |
| Nhập môn | Strange Attractors (`lorenz`) | `lorenz_classic` (Lorenz Butterfly) | `Lyapunov λ` |
| Nhập môn | Wave Interference (`wave`) | `double_slit` (Double Slit) | `Wave Energy` |
| Nhập môn | Mass-Spring Cloth (`cloth`) | `hanging_curtain` (Hanging Curtain) | `Kinetic E` |
| Nhập môn | Mandelbulb Fractal (`mandelbulb`) | `classic` (Classic Mandelbulb) | `Mean Iterations` |
| Trung cấp | N-Body Gravity (`nbody`) | `solar_system` (Solar System) | `Energy Drift` |
| Trung cấp | Double Pendulum Chaos (`pendulum`) | `sensitivity` (Coupled Pair / Sensitivity) | `Max Divergence` |
| Trung cấp | Charged Particle Plasma (`plasma`) | `exb` (ExB Drift) | `Cyclotron r_c` |
| Trung cấp | Ising Model (`ising`) | `ferromagnetic` (Ferromagnetic) | `\|Magnetization\|` |
| Trung cấp | Abelian Sandpile (`sandpile`) | `central_point` (Central Point) | `Mean Avalanche` |
| Trung cấp | FitzHugh–Nagumo (`fitzhugh_nagumo`) | `traveling_pulse` (Traveling Action Potential) | `Excited Fraction` |
| Trung cấp | Rayleigh–Taylor Instability (`rayleigh_taylor`) | `single_mode` (Single-Mode Mushroom) | `Mixing Fraction` |
| Nâng cao | Three-Body Problem (`three_body`) | `burrau` (Pythagorean Problem) | `Energy` |
| Nâng cao | Quantum Wave Packet (`quantum`) | `barrier` (Barrier Tunneling) | `Norm ⟨ψ\|ψ⟩` |
| Nâng cao | Orbital Resonances (`orbital_resonance`) | `kirkwood` (Kirkwood Gaps) | `Mean Radius` |
| Nâng cao | 2D Maxwell FDTD (`maxwell_2d`) | `double_slit` (Double Slit Interference) | `Field Energy` |
| Nâng cao | Lattice Boltzmann Fluid (`fluid`) | `karman` (Karman Vortex Street) | `Reynolds Re` |

## Ghi chú nhanh khi thực hành

- `nbody`: giữ `dt` nhỏ và `softening` đủ lớn (hoặc `theta ≤ 0.55`) để `Energy Drift` không tăng vọt.
- `pendulum`: tăng số ghost (`sensitivity_ghosts`) để thấy rõ `Max Divergence` bùng nổ từ sai lệch `1e-4`.
- `plasma`: `Cyclotron r_c = v_avg / (|q/m| · |B|)`; cần `|q/m| · B · dt < 2` để quỹ đạo không méo.
- `ising`: tăng nhiệt độ quanh `T_c ≈ 2.269` sẽ thấy `\|Magnetization\|` sụp nhanh và vách miền lan rộng.
- `sandpile`: quan sát `Mean Avalanche` để thấy phân bố đuôi nặng đặc trưng của tới hạn tự tổ chức.
- `quantum`: `Norm ⟨ψ|ψ⟩` giữ xấp xỉ `1.0` nhờ tiến hóa unita, chỉ tăng khi click chuột bơm gói sóng.
- `fluid`: tăng `omega` làm giảm độ nhớt `ν` và tăng `Reynolds Re`; quá gần `1.9` dễ mất ổn định.
- `maxwell_2d` và `orbital_resonance`: theo dõi `Field Energy` và `Mean Radius` khi quét tần số nguồn hoặc khối lượng hành tinh.

> Lưu ý: Tên preset ghi theo đúng khóa trong `aether-core`; một số mô phỏng có thêm preset khó hơn (ví dụ `nbody` → `figure_eight`, `plasma` → `penning`, `fitzhugh_nagumo` → `spiral_wave`) để luyện tập sau khi đã quen preset cơ bản.
