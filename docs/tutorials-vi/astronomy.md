# Hướng dẫn thực hành: Thiên văn & Tương đối tính

> **Bộ mô phỏng liên quan:** `orbital3d`, `three_body`, `orbital_resonance`, `nbody`, `spiral_galaxy`, `blackhole`, `precession`, `grav_wave`, `relativity`.
> Mỗi mục dưới đây hoạt động trực tiếp trong Aether (chạy trong trình duyệt qua WebAssembly); bạn có thể đổi sang tiếng Việt ở góc trên bên phải hoặc thêm `?lang=vi` vào URL.

## 1. Giới thiệu & mục tiêu học tập

Thiên văn học hiện đại là sân chơi của **lực hấp dẫn**: từ quỹ đạo hành tinh, cộng hưởng lực của tiểu hành tinh, cấu trúc sóng mật độ của thiên hà xoắn ốc, cho tới lỗ đen bẻ cong ánh sáng và sóng hấp dẫn lan ra từ hai sao neutron/ lỗ đen đang siết quỹ đạo. Chương thực hành này giúp bạn:

- Phân biệt **quỹ đạo Newton** (ellipse, parabol, hyperbol) với **hiệu chỉnh tương đối tính** (tiến động điểm cận nhật).
- Hiểu và nhận ra trên màn hình các **cộng hưởng chuyển động trung bình** (Kirkwood gaps, thiên thạch Trojan L4/L5, cộng hưởng 3:2 của plutino).
- Giải thích **sóng mật độ** (density wave) và vì sao các nhánh thiên hà xoắn ốc không quấn chặt mãi dù các ngôi sao quay nhanh hơn vận tốc mẫu (pattern speed).
- Quan sát **thấu kính hấp dẫn**, bóng tối lỗ đen, vòng photon và dịch chuyển Doppler của đĩa bồi tụ.
- Đọc **biểu đồ chirp** của sóng hấp dẫn và hiệu ứng Doppler tương đối tính + giãn nở thời gian.

## 2. Chuẩn bị & giao diện tiếng Việt

1. **Chọn mô phỏng**: dùng ô tìm kiếm hoặc danh sách theo lĩnh vực. Nhóm **Hấp dẫn (Gravity)** gồm `orbital3d`, `three_body`, `orbital_resonance`, `nbody`, `spiral_galaxy`, `blackhole`, `precession`; nhóm **Vật lý thiên văn / Tương đối (Astrophysics / Relativity)** gồm `grav_wave`, `relativity`.
2. **Cột phải**: mục **Tham số** chứa thanh trượt, hộp chọn kịch bản (Scenario) và công tắc; mục **Đo lường** chứa bảng chỉ số và **Đồ thị đo lường**; cuối cột là panel **Hiện tượng & Giải thích** — phần này tự cập nhật theo mô phỏng và ngôn ngữ, giải thích cơ chế vật lý cùng ý nghĩa các chỉ số bạn đang xem.
3. **Dải dưới khung mô phỏng**: hiển thị phương trình chủ đạo và các thẻ chỉ số trực tiếp (`metric-strip`).
4. **Thao tác chuột**: ở `orbital3d` kéo để xoay camera 3D và lăn chuột để thu phóng; ở `blackhole` kéo để dịch khung nhìn; ở `relativity` kéo nguồn sáng để thay đổi hướng và tốc độ; ở `nbody` kéo chuột phải để pan khung và lăn chuột để zoom.
5. **Công cụ ghi chép**: dùng **Sổ thí nghiệm** (lưu ảnh chụp), **Xuất trạng thái JSON** để lưu cấu hình tham số và **Ghi lại** để xuất CSV chỉ số khi cần làm báo cáo.

## 3. Các bài hướng dẫn từng bước

### Bài 1 — Quỹ đạo 3D & Bài toán ba vật (`orbital3d`, `three_body`)

1. Mở `orbital3d`, chọn kịch bản **Solar System 3D** (`solar_system_3d`). Bật **Auto Rotate**, quan sát các hành tinh chuyển động trên những mặt phẳng nghiêng rất nhỏ (`incl = 0.04 + i·0.025`) bao quanh Mặt Trời.
2. Đổi sang kịch bản **L4/L5 Trojan Asteroids** (`trojan_asteroids`), giảm **Planets / Bodies** còn khoảng `20–40`, bật **Trail Length** lên `200–300`. Quan sát hai cụm tiểu hành tinh bám phía trước và phía sau hành tinh lớn một góc `±60°` (điểm Lagrange L4/L5), dao động quanh điểm cân bằng thay vì trôi đi.
3. Chọn **Inclined Planets**, tăng **Camera Pitch** và giảm **Auto Rotate** để nhìn rõ các mặt phẳng quỹ đạo nghiêng khác nhau. Kiểm tra nguyên tắc bảo toàn năng lượng ở bảng chỉ số: **Total E / Energy Drift** của tích phân leapfrog symplectic.
4. Chuyển sang `three_body`, chạy lần lượt các preset **Figure-Eight Choreography** (`figure_eight`), **Lagrange Triangle** (`lagrange`) và **Pythagorean Problem** (`burrau`, khối lượng 3–4–5). Tăng **Trail Length** lên `900–1200` để thấy rõ quỹ đạo kín (figure-eight), tam giác đều quay (Lagrange) và các lần tán xạ hỗn loạn (chaotic).
5. Thử **Chaotic Scattering** (`chaotic`), sau đó nhấp chuột vào khung để cú hích nhẹ vật 1 — quỹ đạo về sau thay đổi hoàn toàn.

**Quan sát & cơ chế:** `orbital3d` dùng bước nhảy symplectic (leapfrog) nên năng lượng gần như bảo toàn lâu dài; `three_body` dùng velocity Verlet với 8 bước con mỗi khung. Hệ ba vật không có nghiệm tổng quát: chỉ vài cấu hình đặc biệt (figure-eight, Lagrange) là tuần hoàn; phần lớn quỹ đạo hỗn loạn và nhạy cảm với điều kiện đầu.

**Câu hỏi:** Vì sao khối lượng ở preset `burrau` (3, 4, 5) lại tạo ra những lần va chạm gần liên tiếp? Bạn thử tăng **Softening ε** lên `0.2–0.3` — kết quả hỗn loạn thay đổi ra sao và vì sao?

### Bài 2 — Cộng hưởng quỹ đạo & vành đai tiểu hành tinh (`orbital_resonance`)

1. Mở `orbital_resonance`, chọn preset **Kirkwood Gaps** (`kirkwood`). Đặt **Asteroids** = `300`, **Planet Mass** = `0.001`, **Planet Orbit Radius** = `2.5` (bán kính tính theo đơn vị AU chuẩn hóa với chu kỳ hành tinh quay quanh Mặt Trời).
2. Cho chạy đủ lâu (vài chục nghìn bước, có thể tăng **Time Scale** lên `2–3`) và quan sát các **khoảng trống vành đai** hình thành ở những tỉ số chu kỳ nhỏ (cộng hưởng 2:1, 3:1, 3:2...). Ghi lại **Resonant Fraction** hiển thị trong bảng chỉ số.
3. Đổi sang **Trojan Clouds** (`trojan`) để thấy đám tiểu hành tinh tụ tại L4 (phía trước hành tinh `+60°`). Đổi **Seed** vài lần để kiểm tra cụm có ổn định không.
4. Chọn **Plutinos (3:2)** (`plutinos`) và **Scattered Disk** (`scattered`) để so sánh nhóm cộng hưởng ổn định và nhóm bị hành tinh khuấy động ra xa. Nhấp chuột lệch vị trí trên khung để thay đổi bán kính quỹ đạo hành tinh rồi quan sát các khe dịch chuyển.

**Quan sát & cơ chế:** Hệ là bài toán ba vật hạn chế (Mặt Trời + hành tinh khối lượng nhỏ + hàng trăm tiểu hành tinh không tương tác với nhau). Tại tỉ số chu kỳ là số hữu tỉ nhỏ (`p:q`), mỗi lần hai thiên thể gặp nhau đến đúng pha lặp lại, các cú đẩy hấp dẫn **cộng hưởng** cùng chiều làm quỹ đạo tiểu hành tinh bị khuếch đại độ lệch tâm cho tới khi bị hất khỏi vành đai — tạo khe Kirkwood.

**Câu hỏi:** Vì sao đặt **Planet Mass** lên `0.01` làm khe xuất hiện nhanh hơn nhiều? **Resonant Fraction** phụ thuộc vào **Planet Orbit Radius** thế nào?

### Bài 3 — Thiên hà xoắn ốc & Va chạm thiên hà (`spiral_galaxy`, `nbody`)

1. Mở `spiral_galaxy`, chọn **Grand Design** (`grand_design`). Quan sát hai nhánh xoắn ốc sắc nét. Để ý **trail** ngắn (`Trail Length` = `8`): các ngôi sao đi qua nhánh chứ không bị "cuốn theo" nhánh.
2. Tăng **Pitch Angle** từ `20°` lên `40°`, rồi giảm về `10°` — so sánh độ "mở" của nhánh xoắn. Tăng **Arm Count** từ `2` lên `4–6` để xem thiên hà nhiều nhánh. Đổi **Pattern Speed** từ `0.35` về `0.05` để thấy nhánh quay chậm hơn hẳn các ngôi sao bên trong (vận tốc quay phẳng `v_c = 1` ở mọi bán kính theo thế logarit `Φ = v_c² ln r`).
3. Chọn **Barred Spiral** (`barred`) — xuất hiện thanh trung tâm (bar); chọn **M51 Interaction** (`m51_interaction`) — vệ tinh kéo uốn nhánh; chọn **Ring Galaxy** (`ring`) — vòng sao do sóng mật độ dạng vòng.
4. Chuyển sang `nbody`, chọn preset **Galaxy Collision** (`galaxy_collision`) hoặc **Galactic Merger** (`galactic_merger`). Giữ **Bodies** = `240`, theo dõi hai đĩa sao tiến lại gần, dựng lên các đuôi thủy triều (tidal tails) và trộn lẫn. Bật **Velocity Vectors** và theo dõi **Virial Ratio** cùng **Energy Drift** trong bảng chỉ số.
5. Chọn preset **Solar System** (`solar_system`), tăng **Barnes-Hut θ** từ `0.55` lên `1.2` rồi quan sát **Energy Drift** và độ chính xác quỹ đạo thay đổi.

**Quan sát & cơ chế:** `spiral_galaxy` không mô phỏng từng va chạm hấp dẫn giữa hàng nghìn sao mà dùng lý thuyết **sóng mật độ Lin–Shu**: các sao chuyển động trong thế nền cộng thêm một thế nhiễu tuần hoàn quay với tốc độ mẫu `Ω_p`. Nhánh xoắn ốc là một *mẫu sóng* (pattern) chứ không phải vật chất cố định. `nbody` thì giải trực tiếp N vật bằng cây Barnes–Hut (quadtree) và bước leapfrog, nên cho thấy tương tác thủy triều thực sự khi hai thiên hà va chạm.

**Câu hỏi:** Ở `spiral_galaxy`, vì sao khi tăng **Perturbation** lên `0.8–1.0` nhánh xoắn ốc trở nên khuấy động mạnh và mất dần cấu trúc rõ ràng? Ở `nbody`, tham số **Softening ε** và **Barnes-Hut θ** ảnh hưởng gì tới **Energy Drift**?

### Bài 4 — Lỗ đen & Thấu kính hấp dẫn (`blackhole`)

1. Mở `blackhole`, chọn preset **Starfield Lens** (`starfield_lens`) — thiên thể trung tâm làm cong nền sao hình vòng cung đồng tâm. Quan sát bóng tối tròn ở giữa và **vòng photon** sát mép.
2. Chọn **Accretion Disk** (`accretion_disk`). Kéo **Camera Zoom** lên `1.5–2.0`, tăng **Disk Intensity** lên `1.5–2.0`, quan sát đĩa bồi tụ elip nghiêng với phía tiến về phía người xem sáng và rộng hơn. Kéo **Doppler Shift** từ `0.0` qua `0.5` tới `1.0` để thấy độ bất đối xứng hai phía đĩa thay đổi. Đọc **Shadow Radius** và **Disk Flux** trên bảng chỉ số.
3. Chọn **Einstein Ring** (`einstein_ring`): tắt đĩa (`Disk Intensity` về `0`), tăng **Mass (Rs)** từ `1.0` lên `2.2` và quan sát vòng sáng Einstein nở rộng ra xa mép bóng tối (bán kính ảnh `r_ein = 2√rs` so với bán kính bóng tối `b_crit = (3√3/2)·rs ≈ 2.598·rs`).
4. Chọn **Extreme Shadow** (`extreme_shadow`), rồi thử **Binary Black Hole** (`binary_blackhole`) — hai bóng tối làm méo nền sao lân cận; kéo chuột đưa lỗ đen phụ vào giữa khung và đổi **Seed** vài lần (`42`, `128`, `777`).
5. Tắt/bật công tắc **Photon Ring** để phân biệt vòng photon với vòng Einstein.

**Quan sát & cơ chế:** `blackhole` dùng xấp xỉ thấu kính mỏng Schwarzschild từng pixel: tia có khoảng cách va chạm `b < b_crit = (3√3/2)Rs` bị hút vào bóng tối; tia ngoài bị lệch góc `α = 4GM/(c²b)` và đảo ảnh nền sao qua bán kính Einstein `θ_E = √(4Rs/D)`. Đĩa bồi tụ là mô hình 2D cộng thêm bất đối xứng Doppler và dịch màu.

**Câu hỏi:** Vì sao **Shadow Radius** tăng tuyến tính theo **Mass** còn vòng Einstein lại tăng chậm hơn (`∝ √mass`)? Hiệu ứng Doppler ở `color_shift = 0.5` khác gì ở `0.0` hoặc `1.0`?

### Bài 5 — Tương đối: Tiến động, Sóng hấp dẫn & Doppler (`precession`, `grav_wave`, `relativity`)

1. **Tiến động điểm cận nhật** — mở `precession`, chọn preset **Mercury** (`mercury`): `GR Strength = 0.015`, `Eccentricity = 0.2056`. Tăng **Time Scale** lên `3–5`, quan sát quỹ đạo hoa hồng (rosette) và đọc chỉ số **Perihelion Advance (°)**. So sánh với preset **Newtonian Control** (`newtonian_control`, `gr_strength = 0`): quỹ đạo elip đứng yên, tiến động bằng 0.
2. Thử **S2 Star** (`s2_star`, độ lệch tâm `0.884` cực lớn) và **Binary Pulsar** (`binary_pulsar`). Quét **GR Strength** từ `0.0` lên `0.2` để thấy tốc độ tiến động tăng tỉ lệ thuận.
3. **Sóng hấp dẫn** — mở `grav_wave`, chọn preset **Chirp** (`chirp`, `View Mode = Chirp Waveform`). Quan sát tần số sóng hấp dẫn tăng dần (`f_GW = 2 f_orb`) và biên độ tăng khi khoảng cách `a` co lại; theo dõi **GW Frequency**, **Strain Amplitude**, **Chirp Rate**, **Separation** trong bảng chỉ số. Chọn **Circular Orbit** (`circular_orbit`) để thấy tần số gần như không đổi, rồi **Ringdown** (`ringdown`) với dao động tắt dần sau sáp nhập. Thử **Extreme Mass Ratio** (`extreme_mass_ratio`) với `m1 = 1.8`, `m2 = 0.2`. Có thể kéo chuột trên khung để đặt lại tách `a` và pha `φ`.
4. **Tương đối hẹp** — mở `relativity`, chọn preset **Relativistic Jet** (`relativistic_jet`, `β = 0.92`, `View Mode = Doppler Map`): nguồn chuyển động nhanh phát sóng, các mặt sóng dồn về phía trước (bunching) và tán loãng phía sau do công thức `D = 1 / (γ(1 − β cosθ))`. Chuyển sang **Twin Clock** (`twin_clock`, `β = 0.8`, chế độ đồng hồ đôi) theo dõi **Time Dilation**; **Aberration Cone** (`aberration_cone`) để thấy tia sáng bị dồn thành nón phía trước; **Light Cone** (`light_cone`) và **Doppler Shift** (`doppler_shift`). Kéo nguồn sáng trong khung để đổi hướng bay, lăn chuột để tăng `β` từng bước `0.03`.

**Quan sát & cơ chế:** `precession` thêm số hạng hiệu chỉnh tương đối rộng `−g·GM·h² r/r⁵` (mô phỏng tiến động điểm cận nhật của sao Thủy do độ cong không–thời gian quanh Mặt Trời). `grav_wave` dùng mô hình tách quỹ đạo `da/dt ∝ −m1 m2 M / a³` và phát lưỡng cực tứ cực, nên khi `a` giảm, tần số tăng và biên độ tăng tạo "tiếng hót" (chirp). `relativity` vẽ các mặt sóng cầu phát ra từ nguồn chuyển động với hệ số Doppler tương đối tính và gamma `γ`, cho thấy giãn nở thời gian và hiệu ứng ánh sáng phía trước.

**Câu hỏi:** Tại sao chu kỳ quỹ đạo trong `precession` giảm khi **Central Mass** tăng? Ở `grav_wave`, tăng **Distance** gấp đôi thì **Strain Amplitude** giảm bao nhiêu lần và vì sao? Ở `relativity`, **Doppler Factor** khi `β → 0.95` tiến tới giá trị nào về phía trước (`cosθ = 1`)?

## 4. Mẹo & lỗi thường gặp

- **Không thấy gì thay đổi sau khi đổi tham số**: một số tham số chỉ có hiệu lực khi không bị tham số khác ghi đè. Nhấn nút **Đặt lại (Reset)** hoặc chọn lại preset sau khi thay đổi `Seed` / kịch bản. Ở `orbital_resonance`, việc đổi `planet_radius` tự động reset hệ; còn `eccentricity` ("Asteroid Spread") hiện được lưu nhưng không ảnh hưởng trực tiếp tới `step()` — hãy dựa vào presets và các tham số đã tác động rõ lên quỹ đạo (*Asteroids*, *Planet Mass*, *Planet Orbit Radius*).
- **`nbody` chậm với `Bodies` lớn**: cây Barnes–Hut có độ phức tạp `O(N log N)`; tăng **Barnes-Hut θ** (ví dụ `0.8–1.0`) để nhanh hơn nhưng đổi lại **Energy Drift** tăng. Lực đẩy giữa các vật quá gần được làm mượt bằng **Softening ε** — đừng đặt quá nhỏ (`0.01`) khi có nhiều vật vì có thể gây tăng tốc bất thường và sai quỹ đạo.
- **`orbital3d` nhìn như "dẹt"**: điều chỉnh **Camera Pitch** và **Yaw** (hoặc kéo chuột) để thấy chiều sâu 3D; giảm **Auto Rotate** khi cần chụp ảnh định vị.
- **`blackhole` bị răng cưa khi phóng to**: khung mô phỏng tính trên lưới nội bộ giới hạn, nên phóng quá mạnh (`Camera Zoom` tối đa `2.5`) sẽ thấy pixel bị giãn; giảm zoom và tăng **Mass** thay vì zoom cực đoan.
- **`relativity` nguồn bay mất khỏi khung**: nguồn nảy lại khi chạm biên (`|ex| > 0.82`); nếu muốn quan sát ổn định, giảm **Damping** và **Time Scale**, hoặc kéo nguồn về giữa rồi đặt **β** vừa phải (`0.4–0.7`).
- **`grav_wave` tự động reset sau ringdown**: sau pha sáp nhập, mô hình chuyển sang ringdown khoảng `3.0` đơn vị thời gian rồi tự đặt lại quỹ đạo ban đầu — hãy theo dõi ngay thời điểm tần số tăng vọt và chụp lại chỉ số trước khi reset.
- **Đừng bỏ qua panel Hiện tượng & Giải thích**: khi một hiện tượng khó hiểu, panel này giải thích đúng cơ chế vật lý của mô phỏng đang chạy và các chỉ số đang hiển thị, thay vì dựa vào suy đoán từ tên mô phỏng.

## 5. Liên kết tài liệu liên quan

- Tài liệu chi tiết từng mô phỏng (tiếng Việt):
  - [`docs/sims-vi/orbital3d.md`](sims-vi/orbital3d.md) · [`three_body.md`](sims-vi/three_body.md) · [`orbital_resonance.md`](sims-vi/orbital_resonance.md)
  - [`docs/sims-vi/nbody.md`](sims-vi/nbody.md) · [`spiral_galaxy.md`](sims-vi/spiral_galaxy.md)
  - [`docs/sims-vi/blackhole.md`](sims-vi/blackhole.md) · [`precession.md`](sims-vi/precession.md)
  - [`docs/sims-vi/grav_wave.md`](sims-vi/grav_wave.md) · [`relativity.md`](sims-vi/relativity.md)
- Hướng dẫn sử dụng giao diện tiếng Việt: [`docs/huong-dan-vi.md`](huong-dan-vi.md)
- Danh mục vật lý & thuật ngữ: [`docs/danh-muc-vat-ly-vi.md`](danh-muc-vat-ly-vi.md), [`docs/thuat-ngu-vi.md`](thuat-ngu-vi.md)
- Ý tưởng thí nghiệm mở rộng: [`docs/experiments-vi.md`](experiments-vi.md)
- Câu hỏi thường gặp: [`docs/faq-vi.md`](faq-vi.md)
