# Thiên văn & Trọng lực — Bộ câu hỏi và bài tập trên Aether

Tài liệu gồm 12 bài tập chia 3 mức độ, gắn với các mô phỏng trọng lực trong Aether: `nbody`, `orbital3d`, `three_body`, `orbital_resonance`, `spiral_galaxy`, `blackhole`, `precession`, `grav_wave`, `relativity`. Mỗi bài nêu câu hỏi, thao tác trên giao diện (preset và chỉ số cần đọc), và gợi ý giải giải thích cơ chế vật lý.

---

## Mức 1 — Khái niệm

### Bài 1. Lực hấp dẫn N vật và vai trò của Softening ε
**Câu hỏi:** Vì sao mô phỏng N-body cần tham số làm mềm (softening) `ε`, và khi tăng `ε` thì điều gì xảy ra với các quỹ đạo gần nhau?
**Gợi ý thao tác:** Mở `nbody`, chọn preset **Solar System**, quan sát quỹ đạo ổn định. Sau đó tăng **Softening ε** từ `0.25` lên `2.0` và giảm `Time Step` nếu cần.
**Đáp án:** Gia tốc được tính với mẫu số `(|r_j − r_i|² + ε²)^{3/2}`. Khi hai vật tiến rất gần, lực `∝ 1/r²` phân kỳ gây bước nhảy số học lớn. `ε` làm trơn thế năng ở khoảng cách nhỏ, giữ tích phân ổn định nhưng làm lệch quỹ đạo (giảm lực hút ở gần, quỹ đạo bị nới rộng/không còn chính xác).

### Bài 2. Ba vật hình số 8 và các đại lượng bảo toàn
**Câu hỏi:** Ở nghiệm tuần hoàn figure-eight của bài toán 3 vật, động lượng tổng và năng lượng tổng biến đổi ra sao?
**Gợi ý thao tác:** Mở `three_body`, chọn preset **Figure-Eight Choreography**, quan sát chỉ số **Energy**, **Momentum**, **Min Distance**.
**Đáp án:** Ba vật khối lượng bằng nhau chạy theo một đường hình số 8 khép kín, mỗi vật lần lượt đi ở đỉnh ngoài và giữa. Do không có ngoại lực, tổng động lượng bảo toàn (ban đầu bằng 0, chỉ số **Momentum** ≈ 0); tích phân Verlet bảo toàn năng lượng tương đối nên **Energy** ≈ 1.0000, trong khi **Min Distance** dao động tuần hoàn theo chu kỳ.

### Bài 3. Cộng hưởng chuyển động trung bình và khoảng trống Kirkwood
**Câu hỏi:** Khoảng trống Kirkwood trong vành đai tiểu hành tinh được tạo ra bởi cơ chế nào?
**Gợi ý thao tác:** Mở `orbital_resonance`, chọn preset **Kirkwood Gaps**, bật hiển thị vòng cộng hưởng (3:1, 5:2, 7:3, 2:1), đọc **Resonant Fraction** và **Escaped Fraction**.
**Đáp án:** Là cộng hưởng chuyển động trung bình: khi chu kỳ quỹ đạo tiểu hành tinh là tỉ số nguyên nhỏ so với hành tinh (ví dụ 2:1, 3:1), hành tinh kéo tiểu hành tinh lặp lại đúng pha tại mỗi lần gặp gần. Các xung nhiễu cộng dồn làm tăng độ lệch tâm, tiểu hành tinh bị đẩy khỏi vùng đó (hoặc bị văng ra ngoài) → tạo khoảng trống.

### Bài 4. Hiệu ứng Doppler tương đối tính và giãn thời gian
**Câu hỏi:** Với nguồn chuyển động tốc độ `β = v/c`, công thức hệ số Doppler và hệ số Lorentz là gì?
**Gợi ý thao tác:** Mở `relativity`, chọn preset **Doppler Shift** (`β = 0.6`), đọc các chỉ số **Doppler Factor**, **Gamma**, **Time Dilation**.
**Đáp án:** `γ = 1/√(1 − β²)`, hệ số Doppler `D = 1/[γ(1 − β cosθ)]`. Tại `β = 0.6`: `γ = 1.25`; phía trước (`θ = 0`) `D = √((1+β)/(1−β)) = 2.0` (dịch xanh, sóng dồn), phía sau (`θ = π`) `D = 0.5` (dịch đỏ). Đồng hồ riêng chạy chậm hơn đồng hồ phòng thí nghiệm đúng `γ` lần (**Time Dilation** = `γ`).

---

## Mức 2 — Vận dụng trên Aether

### Bài 5. Va chạm thiên hà và tham số Barnes-Hut θ
**Câu hỏi:** Khi tăng tham số **Barnes-Hut θ** và giảm **Softening ε**, hình thái va chạm trong preset **Galaxy Collision** thay đổi thế nào?
**Gợi ý thao tác:** Mở `nbody`, chọn **Galaxy Collision**; chạy với `θ = 0.55`, `ε = 0.25` (mặc định), ghi nhận hình dạng đuôi thủy triều; sau đó tăng `θ` lên `1.2` và giảm `ε` về `0.01`.
**Đáp án:** Barnes-Hut gộp cụm vật thành khối tâm khi `w² < θ² r²`. `θ` lớn tính nhanh hơn nhưng xấp xỉ thô, lực không chính xác gây sai lệch cấu trúc đuôi và quỹ đạo hạt. `ε` nhỏ cho lực gần chính xác hơn, đuôi thủy triều sắc nét, nhưng dễ gây bước nhảy khi hạt tiến sát nhau (cần giảm `Time Step`).

### Bài 6. Sao đôi nghiêng và tiểu hành tinh Trojan trong 3D
**Câu hỏi:** Ở preset **Binary Stars** và **Trojan Asteroids**, mặt phẳng quỹ đạo và tính ổn định năng lượng thể hiện ra sao?
**Gợi ý thao tác:** Mở `orbital3d`, chọn **Binary Stars** (hai sao khối lượng 420 và 340, khoảng cách 60, nghiêng 0.5 rad) và **Trojan Asteroids** (Mặt Trời 1000, hành tinh 20, bán kính 85, nghiêng 0.12 rad). Kéo chuột xoay góc nhìn (`yaw`, `pitch`), đọc độ trôi năng lượng (`drift_pct`).
**Đáp án:** Hai sao quay quanh khối tâm chung với tốc độ góc `ω = √(G(m₁+m₂)/d³)` theo mặt phẳng nghiêng; đĩa sao bên ngoài bị nghiêng nhẹ (`±0.12 rad`). Ở **Trojan Asteroids**, các tiểu hành tinh tập trung tại điểm L4/L5 (lệch 60° trước/sau hành tinh trên cùng quỹ đạo). Tích phân leapfrog đối xứng (symplectic) giữ độ trôi năng lượng tương đối nhỏ; giảm `dt` sẽ giảm tiếp độ trôi.

### Bài 7. Phân bố cộng hưởng khi đổi khối lượng và bán kính hành tinh
**Câu hỏi:** Trong `orbital_resonance`, khi tăng **Planet Mass** hoặc tăng **Planet Orbit Radius** thì chỉ số **Resonant Fraction** và **Escaped Fraction** biến đổi thế nào?
**Gợi ý thao tác:** Mở `orbital_resonance`, lần lượt chạy **Kirkwood Gaps**, **Trojan Clouds**, **Plutinos (3:2)**. Ghi lại **Mean Radius**, **Resonant Fraction**, **Escaped Fraction**; sau đó tăng `planet_mass` từ `0.001` lên `0.01` và `planet_radius` từ `2.5` lên `4.0`.
**Đáp án:** `planet_mass` tăng → lực nhiễu của hành tinh mạnh hơn, cộng hưởng sâu hơn và nhiều tiểu hành tinh bị tán xạ/văng ra (**Escaped Fraction** tăng). `planet_radius` tăng → vòng cộng hưởng `r = R_p / k^{2/3}` dịch ra xa hơn (Mean Radius tăng) và tốc độ góc hành tinh `ω = 1/R_p^{3/2}` giảm. Ở **Trojan Clouds**, đám mây giữ gần điểm L4 (`60°`), tỉ lệ bị văng thấp nếu khối lượng hành tinh nhỏ.

### Bài 8. Sóng mật độ xoắn ốc: cánh tay, độ tương phản và tương tác
**Câu hỏi:** Vì sao các ngôi sao không quay cứng cùng cánh tay xoắn ốc, và tham số nào làm tăng **Arm Contrast**?
**Gợi ý thao tác:** Mở `spiral_galaxy`, so sánh **Grand Design** (`arm_count=2`, `pitch_angle=18°`, `perturbation=0.35`, `pattern_speed=0.30`), **Flocculent** (6 cánh, 32°, 0.45), **Barred Spiral** (có thanh trung tâm) và **M51 Interaction** (có vệ tinh). Đọc **Arm Contrast**, **Pattern Speed**, **Mean Radius**.
**Đáp án:** Trong thế năng logarit `Φ = v_c² ln r`, vận tốc quay phẳng `v_c = const`, tốc độ góc của sao `Ω(r) = v_c/r` phụ thuộc bán kính, còn hoa văn sóng mật độ quay với tốc độ hoa văn không đổi `Ω_p` (`pattern_speed`). Sao chuyển động nhanh/chậm hơn cánh tay và chỉ đi xuyên qua vùng nén. Tăng `perturbation` hoặc tăng `arm_count`/giảm `pitch_angle` (cánh ôm chặt) làm **Arm Contrast** cao hơn; **M51 Interaction** còn có lực thủy triều từ thiên hà vệ tinh làm biến dạng cánh tay.

### Bài 9. Thấu kính hấp dẫn, vòng Einstein và đĩa bồi tụ
**Câu hỏi:** Thay đổi **Mass (Rs)**, **Disk Tilt** và **Doppler Shift** ảnh hưởng thế nào tới ảnh hố đen?
**Gợi ý thao tác:** Mở `blackhole`, chạy **Einstein Ring** (`mass=1.6`, `disk_intensity=0`, `starfield_density=0.85`, `camera_zoom=0.9`), **Accretion Disk** (`mass=1.1`, `disk_intensity=1.5`, `disk_tilt=0.35`, `color_shift=0.45`), **Extreme Shadow** (`mass=2.2`, `disk_tilt=0.25`, `camera_zoom=1.35`, `color_shift=0.8`), và **Binary Black Hole** (`mass=0.85`, hai hố đen). Đọc **Lensing Deflection**, **Shadow Radius**, **Disk Flux**.
**Đáp án:** Bán kính Schwarzschild tỉ lệ thuận khối lượng; bán kính tới hạn của bóng hố đen `b_crit = (3√3/2)·Rs ≈ 2.598·Rs` tăng khi **Mass** tăng (Extreme Shadow cho bóng lớn nhất). Góc lệch tia sáng `α = 4Rs/b` tăng ở gần tâm; vòng Einstein `r_E = 2√Rs` xuất hiện khi nguồn nền sáng (**Einstein Ring**). **Disk Tilt** nhỏ làm đĩa gần tròn hơn theo phương nhìn; **Doppler Shift** điều khiển hiệu ứng chùm sáng Doppler (phía tiến lại gần sáng hơn, phía lùi xa tối hơn). **Binary Black Hole** tạo hai bóng lệch và vùng lệch tia cộng hưởng.

### Bài 10. Tiến động điểm cận nhật và đối chứng Newton
**Câu hỏi:** Vì sao quỹ đạo Sao Thủy tiến động khi bật hiệu chỉnh GR, và khác gì với **Newtonian Control**?
**Gợi ý thao tác:** Mở `precession`, chạy **Mercury** (`gr_strength=0.015`, `e=0.2056`), **S2 Star** (`gr_strength=0.008`, `e=0.884`), **Eccentric Comet** (`gr_strength=0.01`, `e=0.8`, `a=1.3`) và **Newtonian Control** (`gr_strength=0`, `e=0.5`). Đọc **Perihelion Advance**, **Orbital Period**, **Eccentricity**.
**Đáp án:** Số hạng bổ sung `−g·GM·h²·r/r⁵` tương tự lực hút thêm `∝ 1/r⁴` ở gần trung tâm, làm quỹ đạo không còn elip khép kín mà là hoa hồng (rosette) tiến động cùng chiều (advance > 0). Ở **Newtonian Control** (`gr_strength=0`), trường `1/r²` thuần túy cho quỹ đạo elip khép kín, **Perihelion Advance** ≈ 0. Với cùng `gr_strength`, độ lệch tâm lớn (S2 Star) làm tiến động mỗi chu kỳ lớn hơn rõ rệt vì điểm cận nhật đi sâu vào vùng trường mạnh.

---

## Mức 3 — Nâng cao và mở rộng suy luận

### Bài 11. Sóng hấp dẫn: chirp, tần số và biên độ biến dạng
**Câu hỏi:** Vì sao tần số sóng hấp dẫn tăng nhanh (chirp) trước khi sáp nhập, và tần số, biên độ phụ thuộc các tham số nào?
**Gợi ý thao tác:** Mở `grav_wave`, chạy **Chirp** (`m1=0.8`, `m2=0.7`, `distance=0.8`, `frequency_scale=1.5`, `time_scale=2.0`, `view_mode=chirp`), **Circular Orbit** (`time_scale=0.25`) và **Extreme Mass Ratio** (`m1=1.8`, `m2=0.2`, `e=0.2`, `distance=1.2`). Đọc **GW Frequency**, **Strain Amplitude**, **Chirp Rate**, **Separation**.
**Đáp án:** Tần số quỹ đạo `f_orb = √(GM/a³)` nên tần số sóng hấp dẫn lưỡng cực tứ cực `f_GW = 2 f_orb`. Tốc độ mất năng lượng `da/dt ∝ −m₁m₂M/[a³(1−e²)^{3.5}]` khiến `a` co lại → `f_GW` tăng, **Chirp Rate** dương và tăng dần cho tới sáp nhập (`a → 0.28`), sau đó chuyển sang **Ringdown** suy giảm theo `exp(−2.5t)`. Biên độ `h ∝ (M/a)/D`: giảm khi tăng **Distance**, tăng khi khối lượng lớn hơn (**Extreme Mass Ratio** có `m1=1.8`) hoặc độ lệch tâm lớn (hệ số `1/(1−e²)`).

### Bài 12. Chùm sáng tương đối tính, aberration và hai đồng hồ
**Câu hỏi:** Ở `β = 0.92` (**Relativistic Jet**) và `β = 0.8` (**Twin Clock**), hãy tính `γ`, hệ số Doppler phía trước và giải thích hiệu ứng chùm sáng.
**Gợi ý thao tác:** Mở `relativity`, chạy **Relativistic Jet** (`beta=0.92`, `view_mode=doppler`), **Twin Clock** (`beta=0.8`, `view_mode=clocks`), **Aberration Cone** (`beta=0.75`, `view_mode=aberration`). Đọc **Doppler Factor**, **Gamma**, **Time Dilation**.
**Đáp án:** Tại `β = 0.92`: `γ ≈ 2.552`, `D_trước = √(1.92/0.08) ≈ 4.90` → sóng phía trước bị nén mạnh, tần số/sáng tăng gần 5 lần, phía sau giảm tương ứng `1/D ≈ 0.20`. Tại `β = 0.8`: `γ = 5/3 ≈ 1.667`, `D_trước = √(1.8/0.2) = 3.0`; **Time Dilation** đúng bằng `1.667` (đồng hồ phòng thí nghiệm chạy nhanh hơn đồng hồ riêng `1.667` lần). **Aberration** làm các tia sáng nghiêng dồn về phía trước theo hình nón hẹp (hiệu ứng đèn pha), còn **Wavefronts** cho thấy các mặt sóng cầu bị lệch tâm và nén về phía đầu chuyển động.
