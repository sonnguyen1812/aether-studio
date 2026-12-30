# Trực giác Vật lý qua Aether — 28 khoảnh khắc "à ra thế"

Tài liệu này không phải sách giáo trình. Mỗi mục là một hiện tượng đời thường, gắn với một preset có thật trong Aether và **một chỉ số cụ thể** để anh xem ngay bằng mắt. Mở đúng simulation, chọn preset, nhìn bảng metric là thấy lý thuyết thành hình.

---

## Hỗn mang & Nhạy cảm (Chaos)

### 1. Vì sao dự báo thời tiết chỉ xa được vài ngày?
Không phải vì máy tính kém, mà vì sai số tăng theo hàm mũ. Hai con lắc gần như giống nhau sẽ tách xa nhau theo cấp số nhân \(e^{\lambda t}\).
- **Sim / Preset**: `pendulum` → `Coupled Pair / Sensitivity` (`sensitivity`) hoặc `double_pendulum` → `Chaotic` (`chaotic`).
- **Quan sát**: Hai vệt nằm trùng khít lúc đầu rồi đột ngột rẽ đôi. Theo dõi `Max Divergence` / `Lyapunov Estimate` — khi λ > 0, sai số 1e-4 sẽ thành sai số lớn chỉ sau vài giây.

### 2. Hỗn mang nằm trong "hệ tất định" nhưng trông vẫn có trật tự
Cánh bướm Lorenz không bao giờ tự cắt mình và luôn bị hút về hai quỹ đạo xoắn, nhưng không bao giờ lặp lại y hệt.
- **Sim / Preset**: `lorenz` → `Lorenz Butterfly` (`lorenz_classic`).
- **Quan sát**: `Lyapunov λ` dương ổn định, trong khi `Divergence` âm — thể tích pha co lại nhưng quỹ đạo vẫn rối chỉ vì bị gấp khúc trong 3 chiều.

### 3. Một chút khác biệt nhỏ ở đâu ra "pha trộn"?
Với con lắc kép, chỉ cần lệch 1 phần triệu radian gần điểm cân bằng không bền, quỹ đạo lập tức đổi phe.
- **Sim / Preset**: `double_pendulum` → `Near Separatrix` (`near_separatrix`), rồi thử `Full Flip` (`flip`).
- **Quan sát**: `Energy` vẫn giữ nguyên ~1.000 (không mất năng lượng), nhưng `Lyapunov Estimate` nhảy vọt và `Max Angle` đổi hoàn toàn.

### 4. Rạp xiếc quay rất nhanh nhưng không "hỗn mang" hẳn
Khi hệ có đủ năng lượng, quán tính áp đảo, chuyển động tưởng rối nhưng lại tuân theo nhịp ổn định.
- **Sim / Preset**: `pendulum` → `High Energy` (`high_energy`) đối chiếu với `double_pendulum` → `Small Oscillation` (`periodic_small`).
- **Quan sát**: Ở `periodic_small`, `Lyapunov Estimate` gần 0 và `Max Divergence` đứng yên; ở `high_energy`, `Swarm of 5` (`swarm`) tản ra như bầy đàn.

---

## Sóng & Giao thoa

### 5. Giao thoa không phải là "hạt đụng nhau"
Hai sóng nước gặp nhau tạo vân vì biên độ cộng/trừ theo pha, chứ không có hòn bi nào bắn vào nhau.
- **Sim / Preset**: `wave` → `Double Slit` (`double_slit`).
- **Quan sát**: Vân sáng/tối xuất hiện theo hình học thuần túy. Chỉnh `frequency` bằng con lăn chuột và xem `Wavelength` đổi → khoảng vân co lại.

### 6. Sóng âm/chết khi gặp tường và sống lại nhờ gương
Khi không có hấp thụ, năng lượng sóng không biến mất, nó chỉ phản xạ và chồng chập với chính bản thân mình.
- **Sim / Preset**: `wave` → `Standing Modes` (`standing_modes`) hoặc `Corner Reflection` (`corner_reflection`).
- **Quan sát**: Đặt `boundary` = `reflective`, `damping` thấp; xem `Wave Energy` dao động quanh mức cao thay vì tắt dần như ở `absorbing`.

### 7. Điện từ cũng khúc xạ và hội tụ như thủy tinh
Lưỡng chất điện môi làm chậm pha sóng, bẻ cong mặt sóng đúng như thấu kính thủy tinh.
- **Sim / Preset**: `maxwell_2d` → `Dielectric Lens` (`lens`).
- **Quan sát**: Giữ chuột phải vẽ một thấu kính lồi với `epsilon_obs` = 4–6; nhìn `Field Energy` tập trung thành điểm sáng phía sau. Chuyển `view_mode` sang `hy` để thấy từ trường chảy vòng quanh.

### 8. Khe đôi của Maxwell FDTD
Không cần công thức cầu vồng, phương trình Maxwell curl cũng tự sinh vân giao thoa khi sóng đi qua hai khe hẹp.
- **Sim / Preset**: `maxwell_2d` → `Double Slit Interference` (`double_slit`).
- **Quan sát**: Quét `frequency` từ 8 lên 30 — vân càng dày khi bước sóng ngắn lại; `Max |Ez|` cho biết cường độ đỉnh của trường.

---

## Cơ học lượng tử & Không tưởng trực giác

### 9. Hạt "xuyên tường" không phải vì mạnh mà vì bản chất sóng
Rào thế cao hơn năng lượng vẫn có xác suất để xuyên qua — hiện tượng tunnel không có tương đương cổ điển.
- **Sim / Preset**: `quantum` → `Barrier Tunneling` (`barrier`).
- **Quan sát**: So sánh `Energy ⟨H⟩` với `barrier_height` (`V₀`); tăng `V₀` lên 8–12 và xem `Transmitted` giảm dần nhưng không bao giờ bằng 0 hoàn toàn.

### 10. Gói sóng tự loang rộng dù không gặp lực nào
Một gói sóng lượng tử tự do không giữ nguyên hình dạng: nó không rõ vị trí lúc đầu thì bắt buộc phải loang ra.
- **Sim / Preset**: `quantum` → `Free Packet` (`free_packet`).
- **Quan sát**: `Centroid` di chuyển đều, nhưng `Width σ` tăng dần. Giảm `packet_width` hoặc giảm `mass` sẽ làm gói loang nhanh hơn rõ rệt.

### 11. Nguyên lý bất định thấy được bằng mắt
Gói càng hẹp trong không gian thì phổ bước sóng càng rộng, nên nhiễu xạ càng mạnh.
- **Sim / Preset**: `quantum` → `Double Slit` (`double_slit`), bật `color_mode` = `phase`.
- **Quan sát**: Quan sát các vân pha uốn lượn quanh mỗi khe; thay đổi `packet_width` và theo dõi `Width σ` sau rào. Chuyển `Vortex Pair` (`vortex_pair`) để thấy cuộn xoắn 2π quanh tâm xoáy.

### 12. Vì sao bước đi lượng tử lan nhanh hơn bước đi ngẫu nhiên?
Người say bước ngẫu nhiên đi được quãng \(\sqrt{t}\); còn đồng xu lượng tử giao thoa nên lan theo \(t\).
- **Sim / Preset**: `quantum_walk` → `Hadamard Ballistic` (`hadamard_ballistic`).
- **Quan sát**: `Spread (σ)` tăng gần như tuyến tính theo thời gian và có hai đỉnh mép nhọn hoắt. Chuyển sang `Dephased / Classical-like` (`decoherent`), `Spread (σ)` chậm lại kiểu khuếch tán.

### 13. Mất pha thì lượng tử hóa thành cổ điển
Chỉ cần nhiễu pha ngẫu nhiên nhỏ ở từng điểm là các nhánh sóng không còn đồng bộ để giao thoa.
- **Sim / Preset**: `quantum_walk` → `Localized (Zeno-like)` (`localized`) hoặc tăng `decoherence` trên `Hadamard Ballistic`.
- **Quan sát**: Tăng `decoherence` từ 0 lên 0.15; `Peak Probability` và `Inverse IPR` thay đổi, phân bố chuyển từ hai mép sắc sang dạng chuông mờ.

---

## Dòng chảy & Bất ổn định

### 14. Nước chảy êm rồi đột nhiên "rít" tạo xoáy Kármán
Ở vận tốc thấp, dòng chảy bám sát vật cản; vượt một ngưỡng Reynolds, lớp biên tách và xoáy luân phiên hai bên.
- **Sim / Preset**: `fluid` → `Karman Vortex Street` (`karman`).
- **Quan sát**: Tăng `omega` (độ nhớt ít đi) → `Reynolds Re` tăng và vệt xoáy hiện rõ. Giảm `omega` về 0.6, xem `Mean Speed` giảm và xoáy biến mất.

### 15. Khói thuốc lá ban đầu bốc thẳng rồi mới cuộn "nấm"
Không khí nóng nhẹ hơn bay lên; khi vận tốc đủ lớn thì bất ổn định cắt lớp xé dòng thành xoáy và nấm.
- **Sim / Preset**: `fluid` → `Thermal Plume` (`plume`), `view` = `dye`.
- **Quan sát**: Tăng `buoyancy` từ 0.005 lên 0.03; `Max Speed` tăng và thân khói chuyển từ ngọn lửa mảnh sang mũ nấm cuộn xoáy.

### 16. Vết trượt ngang chẻ đôi dòng tia
Một dòng nước phun giữa dòng tĩnh sẽ bị bất ổn định Kelvin–Helmholtz xé thành các cuộn xoáy so le.
- **Sim / Preset**: `fluid` → `Jet` (`jet`), `view` = `curl`.
- **Quan sát**: Theo dõi `Reynolds Re` và hai hàng xoáy đan xen; tăng độ nhớt bằng cách hạ `omega` để chúng dính lại thành dòng phẳng.

### 17. Vì sao nước nóng nổi lên thành ô lục giác/cuộn tròn (Rayleigh–Bénard)?
Một lớp chất lỏng giữa đáy nóng và đỉnh lạnh ở dưới ngưỡng Ra chỉ dẫn nhiệt âm thầm. Vượt ngưỡng, đối lưu mang nhiệt nhanh hơn cả dẫn nhiệt.
- **Sim / Preset**: `rayleigh_benard` → `Conduction` (`conduction`) so với `Convection Rolls` (`rolls`).
- **Quan sát**: Ở `Conduction`, `Nusselt Number` ≈ 1 và `Kinetic Energy` gần 0. Ở `rolls`, `Nusselt Number` vọt lên > 1 và các cuộn đối lưu xoay đều.

### 18. Lớp nước nặng đè trên dầu nhẹ mọc "nấm" vì sao?
Đó là bất ổn định Rayleigh–Taylor: bất kỳ nhấp nhô nhỏ nào cũng bị lực đẩy Archimedes khuếch đại, nhẹ trồi lên (bong bóng), nặng rơi xuống (vòi).
- **Sim / Preset**: `rayleigh_taylor` → `Single-Mode Mushroom` (`single_mode`), `view_mode` = `density`.
- **Quan sát**: Tăng `atwood` từ 0.1 lên 0.9, quan sát `Mixing Fraction` tăng nhanh hơn nhiều và vòi nấm sắc nét hơn. Chuyển `view_mode` sang `vorticity` thấy cuộn xoáy hai bên mũ nấm.

### 19. Đổ bể nước (Dam Break) cũng xoáy cuộn ở chân sóng
Cột nước đổ sang phải bị chân không phía sau hút và lăn đầu trước thành cuộn.
- **Sim / Preset**: `fluid` → `Dam Break` (`dam_break`), `view` = `dye` (hoặc `rayleigh_taylor` → `Multi-Mode Fingers`).
- **Quan sát**: Xem `Total Dye` bảo toàn (gần như không đổi) trong khi hình dạng cuộn xoáy vẫn liền mạch — chất lỏng không trộn lẫn về mặt số học nếu không khuếch tán.

---

## Nhiệt động lực, Thống kê & Tự tổ chức

### 20. Vì sao vật nóng nguội đi và hệ luôn "trật tự kém hơn"?
Có vô số cách xếp các spin lộn xộn so với một trật tự hoàn hảo; ở nhiệt độ cao, entropi thắng năng lượng.
- **Sim / Preset**: `ising` → `Ferromagnetic` (`ferromagnetic`) rồi kéo `temperature` lên qua `Critical Point (Tc=2.269)` (`critical`) đến `Paramagnet` (`paramagnetic`).
- **Quan sát**: `|Magnetization|` sụp từ ~1 về ~0; tại `critical`, `Susceptibility chi` và `Specific Heat Cv` đạt đỉnh nhọn, còn `Domain walls` bùng nổ.

### 21. Từ tính biến mất không phải đột ngột mà là chuyển pha
Ngay tại \(T_c \approx 2.269\), các đám spin cùng pha mọc ở mọi kích thước (tự đồng dạng), làm nhiễu loạn tăng vọt.
- **Sim / Preset**: `ising` → `Critical Point (Tc=2.269)` (`critical`), so với `Wolff Critical` (`wolff_critical`).
- **Quan sát**: `Binder U4` và `|Magnetization|` dao động mạnh; bật `Domain walls` thấy các đảo đỏ/xanh liên tục tan rồi mọc lại.

### 22. Làm nguội đột ngột tạo các mảng cùng hướng tự lớn lên
Khi hạ nhiệt độ nhanh từ trạng thái lộn xộn, các mảng spin cùng chiều thô hóa dần để giảm diện tích tường vách.
- **Sim / Preset**: `ising` → `First-Order Quench` (`quench`) hoặc `Nucleation` (`nucleation`).
- **Quan sát**: `Domain walls` (%) giảm dần theo thời gian, trong khi `|Magnetization|` tăng lên; với `nucleation` và `field` > 0, giọt tròn lớn dần.

### 23. Vì sao năng lượng trong mạng dao động không mất đi mà "quay về"?
Fermi từng tưởng mạng phi tuyến sẽ nhiệt hóa hẳn, nhưng với phi tuyến yếu năng lượng lan ra nhiều mode rồi quay lại như cũ (tái hiện FPU).
- **Sim / Preset**: `fpu_chain` → `Fermi Recurrence` (`recurrence`) hoặc `Alpha FPU` (`alpha_chain`).
- **Quan sát**: Theo dõi `Recurrence` rớt xuống gần 0 rồi leo lại gần 1, trong khi `Mode Energy Spread` tăng vọt rồi thu hẹp về lại.

### 24. Bầy đàn, đám đông và đám cháy trong đời thực: tự tổ chức không cần chỉ huy
Mỗi cá thể chỉ nhìn vài hàng xóm, nhưng cả hệ sinh ra trật tự vĩ mô.
- **Sim / Preset**: `boids` → `Murmuration` (`murmuration`); `sandpile` → `Random Rain` (`random_rain`).
- **Quan sát**: Ở `boids`, `Order φ` giữ cao dù không có con nào làm thủ lĩnh; giảm `alignment` về 0, `Order φ` sụp. Ở `sandpile`, `Last Avalanche` thường nhỏ nhưng thỉnh thoảng nhảy vọt cả hệ (tự tổ chức tới hạn).

### 25. Vì sao báo chí không xé đôi thành hai nửa đồng đều?
Khi mỗi con báo chỉ thấy hàng xóm gần, đồng thuận lan ra chậm và bị chặn bởi nhiễu địa phương.
- **Sim / Preset**: `boids` → `Split Flock` (`split`), sau đó bật `wrap` hoặc đổi `vision_radius`.
- **Quan sát**: Ở `Order φ` thấp, hai bầy ngược chiều cắt nhau qua biên; khi tăng `vision_radius` quá lớn, cả đàn lại khóa pha về một hướng.

---

## Sinh học, Tối ưu & Vòng lặp tự nhiên

### 26. Nấm nhầy tìm đường ngắn nhất mà không có não
Không bản đồ, không thuật toán tìm kiếm nào trong đầu nó. Nó chỉ tăng độ dẫn ống theo lưu lượng nước chảy qua (quy luật Tero–Nakagaki), ống dùng nhiều thì to, ống ế thì teo.
- **Sim / Preset**: `slime_mold` → `Maze Shortest Path` (`maze`) hoặc `Foraging Network` (`foraging_network`).
- **Quan sát**: Theo dõi `Active Veins` co lại còn vài ống chính, `Path Length` bám sát đường ngắn nhất, và `Mean Flow` tăng khi mạng tối ưu hóa. Tăng `flow_gamma` (γ) để mạng chọn lọc gắt hơn.

### 27. Nấm nhầy cũng biết "chán" tín hiệu lặp lại và biết đoán nhịp
Cơ thể không có neuron vẫn lưu ký ức bằng cách giảm nhạy bén với tác nhân lặp đi lặp lại, rồi chờ đúng nhịp mà co rúm trước.
- **Sim / Preset**: `slime_mold` → `Habituation & Memory` (`habituation`).
- **Quan sát**: `Habituation` tăng dần qua các chu kỳ `stimulus_period`; khi chu kỳ thứ 4 khựng lại (pha bị giữ kín), `Anticipation` bật lên như dự báo trước cú sốc.

### 28. Vành đai tiểu hành tinh có "vạch trống" Kirkwood vì cộng hưởng quỹ đạo
Không có hành tinh nào quét sạch từng viên đá; chỉ cần chu kỳ quay là bội hữu tỉ của hành tinh (2:1, 3:1, 3:2), những cú đá đều nhịp mỗi vòng sẽ đẩy tiểu hành tinh ra khỏi rãnh.
- **Sim / Preset**: `orbital_resonance` → `Kirkwood Gaps` (`kirkwood`), đối chiếu `Trojan Clouds` (`trojan`) và `Plutinos (3:2)` (`plutinos`).
- **Quan sát**: Các rãnh trống xuất hiện trên vành đai; tăng `planet_mass` làm rãnh rộng ra và `Escaped Fraction` tăng. Ở `Trojan Clouds`, `Resonant Fraction` cao do tiểu hành tinh bị khóa quanh điểm L4/L5.

---

*Mẹo đọc nhanh mọi preset: chọn preset trước, sau đó chỉ vặn **một** tham số duy nhất và nhìn **chỉ số chính** ở đầu bảng metric để tách nguyên nhân — khỏi phải nhớ công thức.*
