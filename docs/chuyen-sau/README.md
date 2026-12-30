# Chuyên đề chuyên sâu Vật lý Tính toán

Bộ chuyên đề đi sâu vào nền tảng lý thuyết, thuật toán số và thực nghiệm tái tạo được trong Aether — studio vật lý tính toán viết bằng Rust và biên dịch sang WebAssembly. Mỗi bài kết nối phương trình nền tảng với các mô phỏng cụ thể, preset, thanh điều khiển và chỉ số đo trong ứng dụng.

## Các bài chuyên đề hiện có

### 1. [Hỗn loạn và Hấp dẫn: Từ Điểm Bất Động đến Hấp Dẫn Kỳ Lạ](./hon-loan-va-hap-dan-vi.md)

Từ tiêu chuẩn ổn định tuyến tính, số mũ Lyapunov, cơ chế kéo giãn–gấp nếp và mặt cắt Poincaré đến nhân đôi chu kỳ, hằng số Feigenbaum và lưu vực hấp dẫn phân dạng. Lý giải vì sao hệ tất định phi tuyến lại sinh ra hành vi hỗn loạn có thể quan sát và đo lường được.

- **Mô phỏng liên quan:** Strange Attractors (Lorenz, Rössler, Chua), Chaos Maps & Bifurcation (logistic, Hénon, Tent, Standard map), Double Pendulum Chaos, Magnetic Pendulum Chaos.

### 2. [Chất lỏng và Bất ổn định vị](./chat-long-va-bat-on-dinh-vi.md)

Trình bày dòng chảy không nén được và phương trình Navier–Stokes, số Reynolds, xoáy và chuyển tiếp, đối lưu Rayleigh–Bénard, bất ổn định Kelvin–Helmholtz, Rayleigh–Taylor, sóng xung kích theo quan hệ Rankine–Hugoniot và phương pháp hạt SPH.

- **Mô phỏng liên quan:** `fluid` (Lattice Boltzmann D2Q9), `rayleigh_benard`, `kelvin_helmholtz`, `rayleigh_taylor`, `shock_tube`, `sph`.

### 3. [Lượng tử và sóng vi mô trong Aether](./luong-tu-va-song-vi.md)

Đi từ gói sóng lượng tử 2D, xuyên hầm và cộng hưởng Fabry–Pérot qua ngưng tụ Bose–Einstein (Gross–Pitaevskii), orbital nguyên tử Hydro, dao động Bloch trong mạng tuần hoàn, sóng spin LLG đến soliton KdV và Sine–Gordon.

- **Mô phỏng liên quan:** `quantum`, `gpe`, `hydrogen`, `bloch`, `spin_wave`, `soliton`, `sine_gordon`.

### 4. [Vật lý Thống kê & Vật liệu trong Aether](./vat-ly-thong-ke-va-vat-lieu-vi.md)

Khám phá mô hình Ising 2D/3D, chuyển pha liên tục và chậm tới hạn, trí nhớ liên tưởng Hopfield, tới hạn tự tổ chức với đống cát Abelian, thấm (percolation), phân tách pha Cahn–Hilliard, bán tinh thể (quasicrystal) cùng khí đĩa cứng và động lực học phân tử Lennard-Jones.

- **Mô phỏng liên quan:** `ising`, `ising_3d`, `hopfield`, `sandpile`, `percolation`, `cahn_hilliard`, `quasicrystal`, `hard_disks`, `molecular_dynamics`.

## Các chuyên đề tiếp theo trong bộ

- **Thiên văn và Trọng lực** (`thien-van-va-trong-luc-vi.md`) — chuyên đề về hệ hấp dẫn, quỹ đạo và thiên văn tính toán, thuộc bộ chuyên sâu đang được biên soạn.
- **Sinh học và Hệ phức hợp** (`sinh-hoc-va-he-phuc-hop-vi.md`) — chuyên đề về mô hình sinh học và hệ phức hợp, thuộc bộ chuyên sâu đang được biên soạn.

## Cách sử dụng bộ chuyên đề

- Bắt đầu từ bài tổng quan về hiện tượng, sau đó chạy các preset tương ứng trong Aether để đối chiếu trực tiếp với phương trình và chỉ số đo.
- Kết hợp đọc chuyên đề với bài tập thực hành và tutorial để củng cố trực giác vật lý lẫn kỹ năng thao tác mô phỏng.
- Khi các chuyên đề tiếp theo trong bộ được phát hành, chúng sẽ được bổ sung liên kết và mô tả tại đây.

## Tài liệu liên quan

- [Hướng dẫn sử dụng Aether](../huong-dan-vi.md) — cài đặt, giao diện, điều khiển chuột/bàn phím và quy trình làm việc.
- [Hướng dẫn từng bước (Tutorials)](../tutorials-vi/README.md) — các bài thực hành có lộ trình từ cơ bản đến nâng cao.
- [Bài tập thực hành](../bai-tap-vi/README.md) — bộ bài tập củng cố lý thuyết và kỹ năng thí nghiệm số.
- [Tài liệu tham khảo](../tai-lieu-tham-khao.md) — danh mục sách, bài báo khoa học và nguồn học thuật nền tảng.
