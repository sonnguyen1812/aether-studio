# Hướng dẫn thí nghiệm có chỉ dẫn trong Aether (bản tiếng Việt)

> Tài liệu đồng hành với `docs/experiments.md` (bản tiếng Anh) và `docs/slime-mold-lab-vi.md`.
> Mỗi thí nghiệm ghi rõ mô phỏng, preset, nút điều khiển thực có trong giao diện, chỉ số cần đọc,
> kết quả quan sát kỳ vọng và câu hỏi mở rộng. Không có tham số nào ngoài các nút/preset của bản dựng.

---

## PHẦN A — 5 thí nghiệm *Physarum polycephalum* (`slime_mold`)

Hướng dẫn chi tiết từng bước, bảng dữ liệu và lý thuyết nằm trong [`docs/slime-mold-lab-vi.md`](slime-mold-lab-vi.md).
Nút điều khiển chung: `Behavior Mode` (`foraging`/`maze`/`streaming`/`memory`), `Agents`, `Sensor Angle`,
`Sensor Offset`, `Turn Angle`, `Trail Decay`, `Trail Diffusion`, `Flow Nonlinearity γ`, `Tube Mortality μ`,
`Stimulus Period`, `Time Scale`, `Seed`. Năm preset: `Foraging Network`, `Chemotaxis & Aversion`,
`Maze Shortest Path`, `Shuttle Streaming`, `Habituation & Memory`. Chuột trái/kéo đóng dấu `food`,
chuột phải/kéo đóng dấu `repel` (bán kính 8 ô; không tác động được ở `maze`/`streaming`).

### A1 — Mạng kiếm ăn và khuyếch tán–phân rã (Jones 2010)
- **Liên kết chi tiết:** [Bài 1 trong slime-mold-lab-vi.md](slime-mold-lab-vi.md#bài-1--mạng-kiếm-ăn-và-hiệu-ứng-khuếch-tán--phân-rã-jones-2010).
- **Mục tiêu:** Quan sát mạng mạch tự tổ chức nối tâm tới 3 nguồn thức ăn; đo ảnh hưởng của `Trail Decay` và `Trail Diffusion`.
- **Thao tác chính:** Preset `Foraging Network` (mặc định Agents 3500, Decay 0.04, Diffusion 0.35, Seed 1337); ghi số tại Steps 300, 900; quét Decay 0.01 / 0.08 / 0.15 và Diffusion 0.05 / 0.50 / 0.85 ở Steps 600.
- **Chỉ số:** `Trail Mass`, `Food Reached`, `Active Veins`, `Steps`.
- **Quan sát kỳ vọng:** Trail Mass tăng rồi bão hòa; Food Reached → ~1.00 khi cả 3 nguồn có vết; Decay thấp cho nhiều mạch, Decay 0.15 cho mạch mảnh.
- **Câu hỏi:** Vì sao Trail Mass bão hòa? `Food Reached` và `Trail Mass` có luôn cùng chiều?

### A2 — Hóa hướng âm và rào cản trung tâm
- **Liên kết chi tiết:** [Bài 2 trong slime-mold-lab-vi.md](slime-mold-lab-vi.md#bài-2--hóa-hướng-âm-và-rào-cản-trung-tâm-chemotaxis--aversion).
- **Mục tiêu:** So sánh kiếm ăn có tường `repel` chia đôi lưới với `Foraging Network` không tường.
- **Thao tác chính:** Preset `Chemotaxis & Aversion`; chạy Steps 300, 900; kéo chuột phải thêm một đoạn `repel` ngắn gần nguồn thức ăn rồi chạy thêm 300 bước.
- **Chỉ số:** `Trail Mass`, `Food Reached`, `Active Veins`.
- **Quan sát kỳ vọng:** Mạng phát triển hai phía tường, vùng tường tối hơn (`-3·repel`); Food Reached tăng chậm hơn đối chứng; lối vòng quanh hai đầu lưới.
- **Câu hỏi:** Vì sao trọng số phạt `repel` (3.0) lớn hơn trọng số `food` (2.0)? Nếu tường chỉ phủ một đoạn, tác nhân có tìm lối vòng không?

### A3 — Giải mê cung Tero–Nakagaki
- **Liên kết chi tiết:** [Bài 3 trong slime-mold-lab-vi.md](slime-mold-lab-vi.md#bài-3--giải-mê-cung-tero-nakagaki-maze-shortest-path).
- **Mục tiêu:** Quan sát mạng độ dẫn $D_{ij}$ tự khu trú về đường ngắn nhất giữa `src` và `sink`.
- **Thao tác chính:** Preset `Maze Shortest Path` (Mode `maze`, γ = 1.8, μ = 0.35, Seed 1337); ghi tại Steps 30/120/300/600; thử γ = 1.0, γ = 2.5; thử μ = 0.05, μ = 0.80 ở Steps 300.
- **Chỉ số:** `Trail Mass`, `Active Veins`, `Path Length`, `Mean Flow`.
- **Quan sát kỳ vọng:** Active Veins giảm còn vài nhánh chính; Path Length giảm về gần đường ngắn nhất; γ = 2.5 khu trú mạnh hơn γ = 1.0.
- **Câu hỏi:** Vì sao `flow_gamma` quyết định hiện tượng phân nhánh hơn là `mortality`? Mạng có giữ vòng dự phòng như mạng tàu Tokyo (Tero 2010) không?

### A4 — Dòng chảy con thoi và đồng bộ pha Kuramoto
- **Liên kết chi tiết:** [Bài 4 trong slime-mold-lab-vi.md](slime-mold-lab-vi.md#bài-4--dòng-chảy-con-thoi-và-đồng-bộ-pha-kuramoto-shuttle-streaming).
- **Mục tiêu:** Quan sát dao động co bóp, khóa pha giữa các đoạn mạch và thích nghi bán kính mạch theo ứng suất cắt.
- **Thao tác chính:** Preset `Shuttle Streaming` (Mode `streaming`); ghi tại Steps 30/120/300/600; đổi Time Scale 0.2 và 2.0 (Steps 300); thử Seed 42.
- **Chỉ số:** `Trail Mass`, `Mean Flow`, `Sync Order`.
- **Quan sát kỳ vọng:** Sync Order tăng khi các pha khóa nhau; Trail Mass (bán kính mạch, khởi đầu 0.8) tăng nhẹ và phân hóa; Time Scale lớn đồng bộ nhanh hơn theo số bước.
- **Câu hỏi:** Vì sao Sync Order ≤ 1? Dải sáng có đảo chiều theo chu kỳ giống shuttle streaming ~90 giây ngoài tự nhiên không?

### A5 — Quen (habituation), phục hồi và dự đoán định kỳ
- **Liên kết chi tiết:** [Bài 5 trong slime-mold-lab-vi.md](slime-mold-lab-vi.md#bài-5--quen-habituation-phục-hồi-và-dự-đoán-định-kỳ-habituation--memory).
- **Mục tiêu:** Đo sự quen với dải `repel` lặp lại, phục hồi tự phát khi ngừng kích thích và anticipation ở cửa sổ bị rút.
- **Thao tác chính:** Preset `Habituation & Memory` (Mode `memory`, Stimulus Period 30); ghi tại Steps 30/60/90/105/120/180/300/600; thử Period 60 (Steps 180, 240) và Time Scale 2.0 (Steps 90).
- **Chỉ số:** `Trail Mass`, `Food Reached`, `Habituation`, `Anticipation`.
- **Quan sát kỳ vọng:** Habituation tăng dần rồi giảm nhẹ trong 2 chu kỳ tắt; Anticipation đạt 1.00 tại cửa sổ rút chu kỳ 3 rồi tắt dần ×0.9 mỗi bước.
- **Câu hỏi:** Vì sao Habituation tiệm cận chậm theo $(1-h)$? Reset đưa Habituation về 0 tương ứng phục hồi tự phát hay mất trí nhớ?

---

## PHẦN B — 26 thí nghiệm tiêu biểu cho các mô phỏng khác

### Nhóm 1 — Cơ học & hỗn loạn

#### B1 — N-body: vỡ choreography dưới bước thời gian thô (`nbody`)
- **Mục tiêu:** Kiểm tra độ bền quỹ đạo figure-8 khi tăng `dt` và giảm `softening`.
- **Preset/tham số:** `figure_eight` (dt 0.004, softening 0.1); thử `dt` 0.02, 0.04; `softening` 0.01; thử `galaxy_collision` với `theta` 0.1 / 0.55 / 1.2.
- **Quan sát kỳ vọng:** `Energy Drift`, `Total E`, `Virial Ratio`; quỹ đạo đóng ở dt nhỏ, lệch/pha sai ở dt lớn; theta lớn làm `Energy Drift` tăng.
- **Câu hỏi:** Giảm nửa `dt` hay tăng `softening` giảm drift khác nhau ở sai số pha thế nào?

#### B2 — Lorenz: điểm cố định, chu trình giới hạn và hấp dẫn lạ (`lorenz`)
- **Mục tiêu:** Phân biệt các chế độ theo `rho` (ρ) và kiểm tra `Lyapunov λ`, `Divergence`.
- **Preset/tham số:** `lorenz_classic` (σ 10, ρ 28, β 8/3, dt 0.004); ρ = 0.5; ρ = 10; dt 0.02; thử `rossler_spiral` quét ρ (c) 2.5 → 5.7; preset `lorenz_wide` (ρ 45.92, β 4).
- **Quan sát kỳ vọng:** ρ < 1 về gốc; 1 < ρ < 24.74 về điểm cố định; ρ = 28 hỗn loạn với λ ≈ 0.906 và Divergence âm; Rössler có cửa sổ nhân đôi chu kỳ.
- **Câu hỏi:** Vì sao hấp dẫn hỗn loạn (λ > 0) vẫn có divergence âm?

#### B3 — Con lắc kép: vùng hỗn loạn gần separatrix (`double_pendulum`)
- **Mục tiêu:** So sánh bốn chế độ và đo độ nhạy năng lượng với `damping`.
- **Preset/tham số:** `periodic_small` (θ1 0.25, θ2 −0.1); `near_separatrix` (2.4, 0); `high_energy` (3.05, 0); `chaotic` (2.094, 0); thử `flip` (2.8, 0.2); đổi `damping` 0 → 0.2 → 0.8; click chuột trái giữa chạy (w1 += 1.5, w2 −= 1.0).
- **Quan sát kỳ vọng:** `Energy` (chuẩn hóa), `Max Angle`, `Tip Speed`; trail đóng ở periodic_small, rối/space-filling ở chaotic; damping làm Energy về 0.
- **Câu hỏi:** Nudge `theta1` thêm 1° so với 5° thay đổi thời điểm lần lật đầu thế nào?

### Nhóm 2 — Sóng & vật lý

#### B4 — Sóng: giao thoa khe đôi và chế độ riêng của hộp (`wave`)
- **Mục tiêu:** Liên hệ `Wavelength = c/f` với khoảng cách vân và kiểm tra phản xạ biên.
- **Preset/tham số:** `double_slit` (c 150, f 1.4, γ 0.22, absorbing); quét `frequency` 0.6–3.0 Hz và `wave_speed` 80–240; `standing_modes` (γ 0.02, source none, reflective) với `time_scale` 0.25; `corner_reflection` click chuột trái tạo xung.
- **Quan sát kỳ vọng:** `Wavelength`, `Peak |u|`, `Wave Energy`; tăng f làm vân hẹp lại; γ = 0 giữ năng lượng; xung phản xạ hội tụ ở ảnh gương.
- **Câu hỏi:** Nhân đôi f tại c = 150 thay đổi số bó vân theo tỉ lệ c/f ra sao?

#### B5 — Soliton KdV: dạng xung, tốc độ và va chạm đàn hồi (`soliton`)
- **Mục tiêu:** Kiểm tra cân bằng phi tuyến–tán sắc và va chạm hai soliton.
- **Preset/tham số:** `single_soliton` (amp1 1.2, amp2 0); `two_soliton` (amp1 1.4, amp2 0.7, dispersion 1.0, nonlinearity 1.0); `soliton_train`; `kdv_turbulence`; `wave_breaking` (1.6/0.8); tăng `damping` 0.02; click chuột để chèn xung.
- **Quan sát kỳ vọng:** `Max Amplitude`, `L2 Norm`, `Mass`, `Peaks`; xung cao đi nhanh và hẹp hơn; va chạm giữ nguyên biên độ, chỉ lệch pha.
- **Câu hỏi:** Tốc độ soliton tỉ lệ với biên độ thế nào? Xung lớn có sống sót sau va chạm đầu đối đầu?

#### B6 — EM 1D: xung, tấm điện môi và khoang Fabry–Perot (`em_wave`)
- **Mục tiêu:** Đo phản xạ/truyền qua tại bước nhảy trở kháng và cộng hưởng khoang.
- **Preset/tham số:** `vacuum_pulse` (n 1, slab 0); `dielectric_slab` (n 2, slab 60); `fabry_perot` (n 2.5, slab 90, continuous, freq 0.035); `standing_wave` (reflective, damping 0); `impedance_mismatch` (n 3.5, slab 30).
- **Quan sát kỳ vọng:** `E Energy`, `B Energy`, `Total Energy`, `Reflection`, `Transmission`; E và B cùng pha vuông góc; tấm n lớn phản xạ mạnh; khoang Fabry–Perot có đỉnh truyền cộng hưởng.
- **Câu hỏi:** Hệ số phản xạ có khớp `(Z2 − Z1)/(Z2 + Z1)` với `n = sqrt(ε_r)` không?

#### B7 — Hydro: nút xuyên tâm, nút góc và mật độ xác suất (`hydrogen`)
- **Mục tiêu:** Quan sát cấu trúc orbital và kiểm tra `Nodes = n − 1`, `Mean Radius`, `Energy Eₙ`.
- **Preset/tham số:** `1s` (n 1, l 0, m 0, zoom 12); `2s`; `2p`; `3d`; `4f`; `hybrid` (superposition 2p); đổi `slice` xz/xy/yz (chuột phải xoay mặt cắt), `zoom`, `phase_mix`.
- **Quan sát kỳ vọng:** `Energy Eₙ` = −13.6/n² eV; `Max Density |ψ|²`, `Mean Radius ⟨r⟩` (a₀); 3d có 2 nút xuyên tâm và 1 nút góc; hybrid có mẫu giao thoa theo thời gian.
- **Câu hỏi:** Khi n tăng ở l cố định, số nút và bán kính trung bình thay đổi thế nào?

#### B8 — Bloch: dao động Bloch và thang Wannier–Stark (`bloch`)
- **Mục tiêu:** Đo chu kỳ dao động theo lực F và độ sâu mạng V₀.
- **Preset/tham số:** `bloch_oscillation` (F 0.35, V₀ 2.0, a 8, dt 0.01); `wannier_stark` (0.8, 3.5, 6); `band_transport` (0.15, 0.8, 12); `breathing_packet` (F 0, 2.5, 8); `landau_zener` (0.6, 1.5, 10, dt 0.008); click chuột để dời xung lượng.
- **Quan sát kỳ vọng:** `Position`, `Group Velocity`, `Norm` (giữ ≈ 1), `Energy`; F lớn làm chu kỳ ngắn, biên độ nhỏ; F = 0 cho gói lan tự do.
- **Câu hỏi:** Chu kỳ Bloch có tỉ lệ nghịch với F và a không? Tăng V₀ thay đổi biên độ ra sao?

### Nhóm 3 — Chất lỏng & khí động học

#### B9 — Lattice Boltzmann: đường vortex Kármán và vệt nhiệt (`fluid`)
- **Mục tiêu:** Tìm ngưỡng chuyển tiếp dòng tầng → tuần hoàn theo độ nhớt `ν = (1/ω − 1/2)/3`.
- **Preset/tham số:** `karman` (ω 1.72, barrier on, view curl); hạ `omega` xuống 1.0, 0.6; tắt `barrier`; `plume` (ω 1.80, buoyancy 0.02, view dye) với buoyancy 0.005 / 0.04; thử `dam_break`, `jet`, `cavity`, `rayleigh_taylor`.
- **Quan sát kỳ vọng:** `Viscosity ν`, `Reynolds Re`, `Max Speed`, `Mean Speed`, `Total Dye`; giảm ω tăng ν, Re giảm và xoáy tắt; plume mạnh phình đầu nấm.
- **Câu hỏi:** Re nào bắt đầu có vortex street trên lưới này? Bỏ vật cản thay đổi gì?

#### B10 — SPH: đập vỡ đập và va chạm giọt (`sph`)
- **Mục tiêu:** Quan sát dòng hạt, bất biến mật độ và ảnh hưởng độ cứng/nhớt.
- **Preset/tham số:** `dam_break` (500 hạt, h 16, stiffness 450, viscosity 8, gravity 300, dt 0.003); `droplet_impact` (520, g 420, vis 6); `fountain` (360); `wave_pool` (600); `two_cluster` (460, g 120); kéo chuột để khuấy; lăn chuột chỉnh gravity.
- **Quan sát kỳ vọng:** `Particles`, `Kinetic E`, `Mean Speed`, `Density Min/Max`; stiffness cao giữ mật độ sát 1; viscosity cao làm tắt sóng bắn tóe.
- **Câu hỏi:** Tăng `smoothing_radius` h hay `dt` gây mất ổn định ở đâu? Năng lượng tiêu hao qua kênh nào?

#### B11 — Rayleigh–Bénard: ngưỡng đối lưu và cuộn nhiệt (`rayleigh_benard`)
- **Mục tiêu:** Đo `Nusselt Number` và động năng qua các chế độ Ra.
- **Preset/tham số:** `conduction` (Ra 1000, buoyancy 0.5); `onset` (Ra 1800); `rolls` (Ra 8000, vis 0.1, diff 0.1); `plumes` (Ra 15000, vis 0.08); `turbulent` (Ra 40000, vis 0.05, diff 0.08); đổi `view_mode` temp/vorticity/speed; click chuột phải làm nguội cục bộ.
- **Quan sát kỳ vọng:** `Nusselt Number`, `Max Speed`, `Kinetic Energy`; dưới ngưỡng Ra ~ 1708 dẫn nhiệt thuần (Nu ≈ 1); trên ngưỡng cuộn đối lưu; Ra rất lớn Nu và KE tăng mạnh.
- **Câu hỏi:** Nu tăng theo Ra thế nào trong chế độ turbulent? Vai trò của Prandtl?

#### B12 — Kelvin–Helmholtz: cuộn xoáy và điểm kỳ dị vortex (`kelvin_helmholtz`)
- **Mục tiêu:** Quan sát cuộn lớp cắt theo `shear`, `perturbation` và `viscosity`.
- **Preset/tham số:** `low_noise` (shear 1.0, pert 0.02); `classic` (pert 0.08, vis 0.02); `strong_shear` (2.0, 0.12); `turbulent` (1.2, 0.25, vis 0.01); `double_shear`; đặt pert = 0; click chuột trái chèn cặp xoáy ±0.05·shear.
- **Quan sát kỳ vọng:** `Enstrophy`, `Circulation`, `Max Vorticity`, `Vortex Count`; shear lớn cuộn nhanh hơn; viscosity làm lõi xoáy mềm (`ε² = 0.002 + 0.02·vis`); Enstrophy đổi khi click thêm xoáy.
- **Câu hỏi:** Vì sao `Enstrophy` gần như không đổi khi không click? Viscosity thay đổi hình ảnh cuộn thế nào dù Γ_i cố định?

#### B13 — Cánh Joukowski: góc tấn, camber và lực nâng (`airfoil`)
- **Mục tiêu:** Đo `Lift Coefficient Cl`, `Min Cp`, `Stagnation Angle` theo góc tấn α.
- **Preset/tham số:** `symmetric_airfoil` (α 6°, camber 0, thickness 0.12, boost 1.0); `cambered_wing` (4°, 0.08); `high_aoa` (15°, 0.03); `high_circulation` (8°, 0.05, boost 1.8); `flat_plate` (6°, 0, 0.02); kéo chuột đổi α; đổi `view_mode` pressure/speed/streamfunction.
- **Quan sát kỳ vọng:** Cl tăng gần tuyến tính với α (độ dốc ~2π/rad); camber tạo lực nâng ở α = 0; boost tăng tuần hoàn và lực nâng; điểm dừng dịch chuyển xuống mặt dưới.
- **Câu hỏi:** Camber dịch góc nâng bằng 0 thế nào? Khi nào mô hình thế lưu không còn mô tả được stall thực?

### Nhóm 4 — Mẫu hình & sinh học

#### B14 — Gray-Scott: chọn mẫu hình trên mặt phẳng F–k (`reaction`)
- **Mục tiêu:** Phân biệt coral, maze, spots, mitosis, solitons và spiral theo (F, k) và model.
- **Preset/tham số:** `coral` (F 0.0545, k 0.062); `maze` (0.029, 0.057); `spots` (0.03, 0.062); `mitosis` (0.0367, 0.0649); `solitons` (0.014, 0.045); `spiral` (FitzHugh-Nagumo); `scroll_pair` (Barkley); đổi `model` gray_scott/fitzhugh_nagumo/brusselator/barkley; vẽ `brush_radius` 1–20.
- **Quan sát kỳ vọng:** `V mass`, `Peak V`, `Coverage`; k thấp cho dải labyrinth, k cao cho chấm cô lập; thay đổi `diffusion_u/v` đổi bước sóng.
- **Câu hỏi:** Giữ F = 0.03, k trong khoảng nào chuyển từ stripes sang spots?

#### B15 — BZ Oregonator: sóng xoắn, pacemaker và nhiễu động (`bz_reaction`)
- **Mục tiêu:** Quan sát sóng kích thích, hủy khi gặp nhau và xoắn từ đầu sóng gãy.
- **Preset/tham số:** `spiral_wave` (feed 0.08, ε 0.02, q 0.002, Du 0.2, Dv 0.08); `pacemaker`; `target_waves`; `broken_wave`; `turbulence`; tăng `diff_u` 0.4, giảm `feed_rate` 0.04; click trái u = 1.0, click phải v = 0.8; `view_mode` both/u/v.
- **Quan sát kỳ vọng:** `Excited Fraction`, `Mean Inhibitor`, `Wave Speed`; hai mặt sóng gặp nhau triệt tiêu; vẽ `v = 0.8` tạo khoảng trống và xoắn; `diff_u` lớn tăng tốc sóng.
- **Câu hỏi:** Vì sao sóng vòng triệt tiêu khi gặp nhau? `feed_rate` quá thấp thì xoắn có tắt không?

#### B16 — Turing: nút, sọc, mê lộ và tự nhân bản (`turing`)
- **Mục tiêu:** Quan sát mẫu hình morphogenesis từ bất ổn Turing (inhibitor khuếch tán nhanh hơn activator).
- **Preset/tham số:** `spots` (feed 0.08, decay 0.03, Da 0.15, Dh 0.8); `stripes` (0.06, 0.025, 0.12, 0.6); `labyrinth` (0.08, 0.03, 0.15, 0.9); `holes` (0.10, 0.04, 0.18, 1.0); `self_rep` (0.14, 0.035, 0.25, 1.2); click trái a = 3, click phải h = 4.
- **Quan sát kỳ vọng:** `Pattern Contrast`, `Activator Mass`; contrast tăng rồi bão hòa; `diff_h/diff_a` quyết định bước sóng; `saturation` ổn định biên độ.
- **Câu hỏi:** Giảm `diff_h` về gần `diff_a` thì mẫu hình biến mất thế nào?

#### B17 — Boids: trọng số căn chỉnh, bán kính tầm nhìn và trật tự φ (`boids`)
- **Mục tiêu:** Đo `Order φ = |mean(unit v)|` theo `alignment`, `cohesion`, `vision_radius`.
- **Preset/tham số:** `murmuration` (300, sep 1.4, ali 1.5, coh 1.0, Rv 75, vmax 150); `vortex`; `predator`; `split`; `swarm` (200, ali 0.7, coh 1.6, Rv 55); giảm `alignment` 0; quét `vision_radius` 20–160; tắt `wrap`.
- **Quan sát kỳ vọng:** `Boids`, `Order φ`, `Mean Speed`, `Avg Neighbors`; alignment = 0 làm φ sụp; Rv quá nhỏ phân mảnh, quá lớn làm mượt cục bộ; predator dùng kéo chuột trái hút / phải đẩy.
- **Câu hỏi:** Rv nào cho φ cực đại với trọng số mặc định? Tắt `wrap` ảnh hưởng φ dài hạn thế nào?

#### B18 — Physarum: mạng vết nhầy và entropy hướng (`physarum`)
- **Mục tiêu:** Quan sát tự tổ chức mạng trail từ tác nhân cảm biến 3 điểm; so sánh với `slime_mold`.
- **Preset/tham số:** `network` (mặc định 4000, sensor 22.5°, offset 9, turn 30°, decay 0.04, diffusion 0.5); `aggregation` (5000, 18°, 8, 28°); `maze` (4500, 35°, 14); `swirl` (4000, 42°); `two_blobs` (4000, 24°, 10); chỉnh `deposit_amount`, `decay_rate`, `move_speed`.
- **Quan sát kỳ vọng:** `Total Trail Mass`, `Mean Speed`, `Heading Entropy`; entropy giảm khi mạng hình thành; decay cao làm mạch mảnh; deposit cao tăng khối vết.
- **Câu hỏi:** `sensor_offset` nhỏ hay lớn tạo bước sóng mạng khác nhau thế nào? So sánh mô hình `physarum` agent-based với `slime_mold` có flow.

### Nhóm 5 — Vật liệu & thống kê

#### B19 — Ising 2D: từ hóa tự phát quanh Tc (`ising`)
- **Mục tiêu:** Quan sát chuyển pha tại `Tc = 2.269 J/k_B` và các đại lượng tới hạn.
- **Preset/tham số:** `ferromagnetic` (T 1.2, h 0.05); `critical` (T 2.269, random); `paramagnetic` (T 4.5); `quench` (T 0.5, Metropolis); `domain_wall`; `wolff_critical`; `spin_glass` (disorder 0.7); `nucleation` (T 2.0, h 0.35); đổi `dynamics_mode` metropolis/checkerboard/kawasaki/wolff; lăn chuột chỉnh T; vẽ đảo spin bằng chuột.
- **Quan sát kỳ vọng:** `Magnetization`, `|Magnetization|`, `Energy / spin`, `Domain walls`, `Specific Heat Cv`, `Susceptibility chi`, `Binder U4`, `Acceptance`; T < Tc cho |m| → 1; tại Tc Cv và chi đạt đỉnh; Wolff giảm critical slowing down.
- **Câu hỏi:** Tăng `coupling` J lên 1.5 dịch Tc theo đơn vị Temperature thế nào? Có khớp Tc ∝ J?

#### B20 — Ising 3D: từ hóa và nhiệt dung trong mạng 3 chiều (`ising_3d`)
- **Mục tiêu:** So sánh chuyển pha 3D (Tc ≈ 4.51 J/k_B) với 2D; quan sát ảnh chiếu 3D.
- **Preset/tham số:** `ferromagnetic`; `critical` (Near Critical Point); `paramagnetic`; `domain_wall`; `quench`; đổi `temperature` 0.5–8.0, `coupling` 0.2–3.0, `field` −2..2, `sweeps` 1–10; click chuột lật cột spin.
- **Quan sát kỳ vọng:** `Magnetization`, `Energy per Spin`, `Susceptibility`, `Heat Capacity`; đỉnh nhiệt dung gần Tc 3D; quench tạo miền coarsen dần.
- **Câu hỏi:** Vì sao Tc 3D lớn hơn 2D? Đỉnh susceptibility dịch thế nào khi đổi J?

#### B21 — Percolation: ngưỡng 0.5927 và cụm thấm (`percolation`)
- **Mục tiêu:** Tìm xác suất thấm `p_c` và quan sát phân bố cụm.
- **Preset/tham số:** `random_site`/`threshold` (p = PC, mode site); `spanning` (p 0.68); `invasion` (p 0.55, growth 4); `lattice` (p 0.5, mode bond); quét `occupancy` quanh 0.59; đổi `seed`; `mode` site/bond/invasion/sweep.
- **Quan sát kỳ vọng:** `Occupied Fraction`, `Cluster Count`, `Largest Cluster`, `Spanning`, `Order Parameter`; dưới p_c cụm nhỏ rời rạc; trên p_c xuất hiện cụm xuyên biên; bond p_c = 0.5.
- **Câu hỏi:** Vì sao p_c site (0.5927) khác bond (0.5)? Tăng `seed` khác nhau cho thấy biến thiên gì?

#### B22 — Hopfield: gợi nhớ mẫu, nhiễu và nhiễu loạn chéo (`hopfield`)
- **Mục tiêu:** Đo `Overlap` với mẫu lưu và `Energy` trong quá trình hạ năng lượng.
- **Preset/tham số:** `letter_A` (3 mẫu, noise 0.2, T 0.1); `letter_X`; `noisy_recall` (noise 0.35); `crosstalk` (8 mẫu, noise 0.25, T 0.4); `energy_descent` (T 0.01); đổi `neurons` (k×k), `patterns` 1–10, `temperature`; click ô để lật spin.
- **Quan sát kỳ vọng:** `Overlap`, `Energy`; mạng hồi phục chữ cái đã lưu khi noise thấp; tăng patterns gây crosstalk giảm overlap; T cao làm trạng thái dao động.
- **Câu hỏi:** Dung lượng lưu trữ `patterns` tối đa trước khi recall sụp là bao nhiêu với k = 8?

### Nhóm 6 — Thiên văn & tương đối

#### B23 — Hố đen: thấu kính hấp dẫn, vành Einstein và đĩa bồi tụ (`blackhole`)
- **Mục tiêu:** Quan sát đường cong ánh sáng và bóng hố đen theo khối lượng, tilt và photon ring.
- **Preset/tham số:** `starfield_lens` (starfield 0.7, disk 0.35); `einstein_ring` (mass 1.6, starfield 0.85, disk 0); `accretion_disk` (mass 1.1, disk 1.5, tilt 0.35, color_shift 0.45); `binary_blackhole` (mass 0.85, binary); `extreme_shadow` (mass 2.2, zoom 1.35); bật/tắt `photon_ring`; kéo chuột pan, lăn zoom.
- **Quan sát kỳ vọng:** `Lensing Deflection` (°), `Shadow Radius` (px), `Disk Flux`; mass tăng làm bóng và deflection tăng; Doppler shift làm bất đối xứng sáng tối đĩa.
- **Câu hỏi:** Bán kính bóng tỉ lệ với khối lượng thế nào? Photon ring xuất hiện ở điều kiện nào?

#### B24 — Tiến động quỹ đạo: Mercury, S2 và đối chứng Newton (`precession`)
- **Mục tiêu:** Đo `Perihelion Advance` theo `gr_strength`, `eccentricity`, `semi_major`, `mass`.
- **Preset/tham số:** `mercury` (gr 0.015, e 0.2056, a 1.0, m 1.0); `s2_star` (gr 0.008, e 0.884, ts 1.4); `binary_pulsar` (gr 0.012, e 0.617, m 1.3); `eccentric_comet` (0.01, 0.8, 1.3); `newtonian_control` (gr 0, e 0.5); click chuột truyền vận tốc.
- **Quan sát kỳ vọng:** `Perihelion Advance` (°/quỹ đạo), `Orbital Period`, `Eccentricity`, `Energy`; gr = 0 cho advance ≈ 0; e cao và a nhỏ làm advance lớn; quỹ đạo tiến theo chiều kim.
- **Câu hỏi:** Advance tỉ lệ `1/(a(1−e²))` thế nào? Vì sao Newtonian control cần thiết để loại sai số số học?

#### B25 — Thiên hà xoắn: sóng mật độ, thanh trung tâm và tương tác (`spiral_galaxy`)
- **Mục tiêu:** Quan sát tốc độ mẫu hình, độ tương phản nhánh và ảnh hưởng nhiễu loạn.
- **Preset/tham số:** `grand_design` (2 nhánh, pitch 18°, pert 0.35, pattern 0.30); `flocculent` (6 nhánh, 32°, 0.45, 0.20); `barred` (2, 22°, 0.30, bar); `m51_interaction` (2, 25°, 0.40, satellite); `ring` (3, 12°, 0.15, ring); đổi `star_count` 200–4000, `trail_length`, `time_scale`; click chuột khuấy.
- **Quan sát kỳ vọng:** `Pattern Speed`, `Arm Contrast`, `Mean Radius`, `Energy`; pattern speed cố định trong khi sao quay vi sai; perturbation cao tăng tương phản; barred có thanh trung tâm.
- **Câu hỏi:** Tăng `pitch_angle` thay đổi độ mở và `Arm Contrast` thế nào? Vai trò của `perturbation` so với swing amplification?

#### B26 — Sóng hấp dẫn: chirp, ringdown và khối lượng bất đối xứng (`grav_wave`)
- **Mục tiêu:** Đo `GW Frequency`, `Chirp Rate`, `Strain Amplitude`, `Separation` khi hệ siết quỹ đạo.
- **Preset/tham số:** `chirp` (m1 0.8, m2 0.7, e 0, D 0.8, f_scale 1.5, ts 2.0, view chirp); `binary_inspiral`; `ringdown` (m1 0.7, m2 0.6, a 0.32, view ringdown); `circular_orbit` (0.6, 0.5, f_scale 0.7, ts 0.25); `extreme_mass_ratio` (1.8, 0.2, e 0.2); thử e = 0.7; click chuột đặt pha và `a` 0.25–2.0.
- **Quan sát kỳ vọng:** Tần số tăng nhanh (chirp) khi `Separation` giảm tới ngưỡng sáp nhập; ringdown tắt theo `exp(-2.5·t_rd)`; strain ∝ 1/D; e cao làm siết nhanh do `(1−e²)^{-7/2}`.
- **Câu hỏi:** Tần số GW có tỉ lệ `a^{-3/2}` không? Halving `distance` có nhân đôi strain chính xác không?

---

## Ghi chú chung

- Các chỉ số nêu trên trùng tên metric thực trong giao diện từng mô phỏng; preset trùng `id` trong `crates/aether-core/src/sims/`.
- Với các mô phỏng chưa hoàn thiện (`kuramoto`, `rayoptics`, `dla`, `orbital3d`), xem ghi chú trạng thái trong `docs/experiments.md`.
- Quy trình mẫu: Reset → chọn preset → ghi số tại các mốc Steps cố định → chỉ đổi một tham số mỗi lần → so sánh và ghi câu trả lời vào bảng.


---

## Thí nghiệm cho các mô phỏng Wave 21-24

> Các thí nghiệm dưới đây dùng đúng preset, nút điều khiển và chỉ số trong `crates/aether-core/src/sims/`.
> Với mỗi mô phỏng: 2–3 thí nghiệm có chỉ dẫn; ghi số tại các mốc Steps cố định và chỉ đổi một tham số mỗi lần.

### W1 — `double_pendulum` (Con lắc kép)
- **Điều khiển:** `Mass 1/2`, `Length 1/2`, `Gravity`, `Damping` (0–1), `Theta 1/2` (−180°..180°), `Trail Length`, `Time Scale`, `Seed`. **Chỉ số:** `Energy` (chuẩn hóa), `Max Angle`, `Tip Speed`, `Lyapunov Estimate`, `Steps`. **Chuột:** trái cộng `w1 += 1.5, w2 -= 1.05`; phải trừ ngược lại.
- **TN1 — Phân biệt chế độ tuần hoàn và hỗn loạn:** Chạy lần lượt `periodic_small` (θ1 0.25, θ2 −0.1), `near_separatrix` (2.4, −0.2), `chaotic` (2.094, 0). Ghi `Energy`, `Max Angle`, `Lyapunov Estimate` tại Steps 300/900. Quan sát vết trail đóng (tuần hoàn) so với rối (hỗn loạn); `Lyapunov Estimate` tăng ở `chaotic` và `near_separatrix`.
- **TN2 — Tiêu tán theo `Damping`:** Chọn `flip` (2.8, 0.2), chạy `Damping` = 0, 0.05, 0.2. Quan sát `Energy` giảm dần về 0, `Max Angle` thu nhỏ; `Tip Speed` đạt đỉnh rồi tắt.
- **TN3 — Nhiễu xung và độ nhạy separatrix:** Chọn `near_separatrix`, click trái giữa chừng để bơm vận tốc, so sánh `Lyapunov Estimate` trước/sau. Reset với `Theta 1` lệch 1° so với preset và ghi thời điểm lật đầu tiên (qua `Max Angle` / trail).

### W2 — `bz_reaction` (Oregonator Belousov–Zhabotinsky)
- **Điều khiển:** `Feed Rate ε` (0.02–0.20), `Time Scale ε` (0.005–0.08), `Oregonator q` (0.0005–0.01), `Diffusion u` (0.05–0.5), `Diffusion v` (0–0.2), `Time Scale`, `View Mode` (Both Fields / Activator u / Inhibitor v), `Seed`. **Chỉ số:** `Excited Fraction`, `Mean Inhibitor`, `Wave Speed`, `Steps`. **Chuột:** trái đặt `u = 1.0` (3×3), phải đặt `v = 0.8` (3×3), hỗ trợ kéo.
- **TN1 — Xoắn, sóng đích và pacemaker:** Chạy `spiral_wave`, `broken_wave`, `pacemaker` tại cùng Steps. Ghi `Excited Fraction`, `Wave Speed`. Dùng chuột phải (v = 0.8) tạo vùng trơ cắt ngang sóng để tạo đầu sóng xoắn mới; quan sát hai mặt sóng gặp nhau triệt tiêu.
- **TN2 — Tốc độ sóng theo khuếch tán và feed rate:** Trên `spiral_wave`, quét `Diffusion u` = 0.1 / 0.2 / 0.4 và `Feed Rate ε` = 0.04 / 0.08 / 0.14. Ghi `Wave Speed`, `Excited Fraction`; chuyển `View Mode` u/v để thấy lớp inhibitor theo sau activator.
- **TN3 — Nhiễu động và tham số q:** Chọn `turbulence`, đổi `Oregonator q` = 0.001 / 0.002 / 0.006 và `Time Scale ε` = 0.01 / 0.02 / 0.04. Theo dõi `Mean Inhibitor`, `Excited Fraction`; thử đặt chướng ngại bằng chuột phải và xem sóng vòng quanh.

### W3 — `kelvin_helmholtz` (Lớp cắt xoáy Kelvin–Helmholtz)
- **Điều khiển:** `Vortex Count` (64–600, mặc định 240), `Shear Strength` (0.2–3.0), `Perturbation` (0–0.5), `Viscosity` (0–0.2), `Time Scale`, `View Mode` (Vorticity / Particles), `Seed`. **Chỉ số:** `Enstrophy`, `Circulation`, `Max Vorticity`, `Vortex Count`, `Steps`. **Chuột:** click trái chèn cặp xoáy ±`0.05·shear` cách nhau 0.04.
- **TN1 — Cuộn theo lực cắt:** So sánh `low_noise` (shear 1.0, pert 0.02), `classic` (1.0, 0.08), `strong_shear` (2.0, 0.12). Ghi `Enstrophy`, `Max Vorticity` tại Steps 100/300/600; lực cắt lớn cuộn nhanh và `Max Vorticity` cao hơn.
- **TN2 — Ngưỡng nhiễu loạn:** Chọn `classic`, đặt `Perturbation` = 0 rồi 0.08; thử thêm `Seed` khác nhau khi pert nhỏ. Quan sát thời điểm bắt đầu cuộn, `Enstrophy` và `Vortex Count`.
- **TN3 — Nhớt và tiêm xoáy:** Trên `classic`, quét `Viscosity` = 0 / 0.02 / 0.1; click trái thêm cặp xoáy rồi ghi `Enstrophy`, `Circulation`, `Max Vorticity`. Đổi sang `View Mode` Particles để xem tracer cuộn; thử `double_shear` (hai lớp cắt ở y = 0 và y = 0.7).

### W4 — `turing` (Gierer–Meinhardt Turing)
- **Điều khiển:** `Production rate` (0.01–0.2), `Decay rate` (0.005–0.1), `Activator diffusion` (0.02–0.5), `Inhibitor diffusion` (0.2–2.0), `Saturation` (0–0.2), `Time Scale`, `View Mode` (Both Fields / Activator a / Inhibitor h), `Seed`. **Chỉ số:** `Pattern Contrast`, `Activator Mass`, `Dominant Wavelength`, `Steps`. **Chuột:** trái cộng `a += 3`, phải cộng `h += 4` (bán kính 4 ô).
- **TN1 — So sánh 5 kiểu mẫu:** Chạy `spots` (feed 0.08, decay 0.03, Da 0.08, Dh 0.8, sat 0.05), `stripes` (0.05, 0.025, 0.05, 0.85, 0.0), `labyrinth` (0.07, 0.03, 0.06, 0.9, 0.02), `holes` (0.10, 0.04, 0.07, 1.0, 0.04), `self_rep` (0.14, 0.035, 0.12, 1.2, 0.08). Ghi `Pattern Contrast`, `Activator Mass`, `Dominant Wavelength` tại Steps 300/900.
- **TN2 — Bước sóng theo tỉ lệ khuếch tán:** Trên `spots`, quét `Inhibitor diffusion` = 0.3 / 0.8 / 1.5; ghi `Dominant Wavelength` và `Pattern Contrast`. Thử hạ `Inhibitor diffusion` về gần `Activator diffusion` (0.15) để xem mẫu hình suy giảm/biến mất.
- **TN3 — Kích tạo cục bộ và bão hòa:** Chọn `holes` hoặc `self_rep`, click trái (a + 3) và phải (h + 4) lên vài điểm rồi chạy tiếp; đổi `Saturation` = 0 / 0.05 / 0.15. Theo dõi `Pattern Contrast`, `Activator Mass` và sự nhân bản chồi mới.

### W5 — `hopfield` (Bộ nhớ liên tưởng Hopfield)
- **Điều khiển:** `Neurons (k×k)` (25–100, mặc định 64 → 8×8), `Stored Patterns` (1–10, mặc định 3), `Input Noise` (0–0.6), `Temperature` (0.001–2.0), `Time Scale`, `Seed`. Glyph 5×5: A, X, T, H, O, C, L, U, Z, E. **Chỉ số:** `Overlap`, `Recall Accuracy`, `Energy`, `Steps`. **Chuột:** click trái lật một ô spin.
- **TN1 — Gợi nhớ chữ A và nhiễu:** Chạy `letter_A` (3 mẫu, noise 0.2, T 0.1) và `noisy_recall` (noise 0.35). Ghi `Overlap`, `Recall Accuracy`, `Energy` tại Steps 50/150; tăng `Input Noise` 0.1 → 0.3 → 0.5 và ghi mức sụp của recall.
- **TN2 — Crosstalk theo số mẫu lưu:** Chạy `crosstalk` (8 mẫu, noise 0.25, T 0.4) rồi quét `Stored Patterns` = 3 / 6 / 8 / 10 ở k = 8 (Neurons 64). Ghi `Overlap`, `Recall Accuracy`; tìm số mẫu mà gợi nhớ bắt đầu hỏng.
- **TN3 — Hạ năng lượng và nhiệt độ:** Chọn `energy_descent` (T 0.01, noise 0.3) rồi tăng `Temperature` 0.1 / 0.5 / 1.0. Ghi `Energy` theo Steps (giảm đơn điệu ở T thấp, dao động ở T cao); click vài ô lật spin rồi quan sát mạng tự hồi phục.

### W6 — `rayleigh_benard` (Đối lưu Rayleigh–Bénard)
- **Điều khiển:** `Rayleigh Number` (500–50000), `Prandtl Number` (0.1–20), `Buoyancy`, `Viscosity`, `Thermal Diffusion`, `Time Scale`, `View Mode` (Temperature / Vorticity / Speed), `Seed`. **Chỉ số:** `Nusselt Number`, `Max Speed`, `Kinetic Energy`, `Steps`. **Chuột:** trái làm nóng cục bộ (`temp = 1`, `vort ±3`), phải làm nguội (`temp = 0`).
- **TN1 — Ngưỡng đối lưu:** Chạy `conduction` (Ra 1000, buoy 0.5), `onset` (Ra 1800), `rolls` (Ra 8000). Ghi `Nusselt Number`, `Kinetic Energy`, `Max Speed` tại Steps 300/600; dưới Ra ~ 1708 `Nusselt Number` ≈ 1 (dẫn nhiệt thuần), trên ngưỡng xuất hiện cuộn.
- **TN2 — Từ cuộn đến plume và turbulent:** Chạy `plumes` (Ra 15000, vis 0.08) và `turbulent` (Ra 40000, vis 0.05, diff 0.08). So sánh `Nusselt Number`, `Kinetic Energy`; đổi `View Mode` temp/vorticity/speed để thấy cấu trúc dòng.
- **TN3 — Prandtl và nhiễu biên:** Trên `rolls`, quét `Prandtl Number` = 0.5 / 1 / 5 / 10; click trái/phải để phun điểm nóng/lạnh. Ghi `Nusselt Number`, `Max Speed` trước/sau kích thích.

### W7 — `ising_3d` (Ising 3D)
- **Điều khiển:** `Temperature` (0.5–8.0), `Coupling J` (0.2–3.0, mặc định 1.0), `External Field` (−2..2), `Sweeps / Frame` (1–10, mặc định 4), `Time Scale`, `Seed`. **Chỉ số:** `Magnetization`, `Energy per Spin`, `Susceptibility`, `Heat Capacity`, `Steps`. **Chuột:** click lật cột spin 3×3 xuyên suốt trục z.
- **TN1 — Ba pha quanh Tc ≈ 4.51:** Chạy `ferromagnetic` (T 2.0, spin +1), `critical` (T 4.5, ngẫu nhiên), `paramagnetic` (T 7.0, ngẫu nhiên). Ghi `Magnetization`, `Energy per Spin`, `Susceptibility`, `Heat Capacity` tại Steps 100/300; |M| gần 1 ở T thấp, đỉnh susceptibility/nhiệt dung gần Tc.
- **TN2 — Vách miền và từ trường ngoài:** Chọn `domain_wall` (T 2.5, nửa trái +1 / nửa phải −1); chạy và quan sát vách miền co lại/ổn định. Đặt `External Field` = +0.5 rồi −0.5 và ghi `Magnetization`, `Energy per Spin`.
- **TN3 — Thermal Quench:** Chọn `quench` (T tự giảm từ 7.0 xuống 1.5 trong 240 frame theo smoothstep). Ghi `Temperature` (suy ra từ chỉ số/đồ thị), `Magnetization`, `Susceptibility`, `Heat Capacity` ở các mốc; so sánh với `critical` và thử `Coupling J` 0.5 / 1.5 để thấy Tc dịch theo J.

### W8 — `lotka_volterra` (Mồi–thú Lotka–Volterra)
- **Điều khiển:** `Prey Growth α` (0.1–3), `Predation β` (0.05–2), `Predator Death γ` (0.05–2), `Predator Growth δ` (0.02–1.5), `Initial Prey`, `Initial Predators` (0.5–30), `Time Scale`, `Seed`. **Chỉ số:** `Prey`, `Predators`, `Mean Prey (window)`, `Mean Predators (window)`, `Steps`. **Chuột:** click trong mặt phẳng pha đặt `(prey, pred)` theo tọa độ chuẩn hóa 0–30.
- **TN1 — Chu trình kín và cân bằng:** So sánh `classic` (α 1.0, β 0.4, γ 0.5, δ 0.2; prey0 10, pred0 5) với `stable` (prey0 = γ/δ = 2.5, pred0 = α/β = 2.5, lệch nhẹ ×1.002/×0.998). Ghi `Prey`, `Predators`, `Mean Prey (window)`, `Mean Predators (window)`; quan sát quỹ đạo đóng quanh điểm (2.5, 2.5) so với xoáy nhỏ ở `stable`.
- **TN2 — Tắt dần, bùng phát và thu hoạch:** Chạy `damped` (thêm hãm `0.08·x`), `outbreak` (α 1.2, prey0 24, pred0 1, hiệu ứng Allee `0.03·x²/(x+1)`), `harvest` (thu hoạch cố định 0.55). Ghi `Mean Prey (window)`, `Mean Predators (window)` tại Steps 200/600; so sánh biên độ và mức cân bằng mới.
- **TN3 — Quét β và đặt lại điều kiện đầu:** Trên `classic`, đổi `Predation β` = 0.2 / 0.4 / 0.8; click trong mặt phẳng pha để đặt lại `(prey, pred)` rồi ghi chu kỳ/biên độ qua `Prey`, `Predators`.

### W9 — `chua_circuit` (Mạch Chua)
- **Điều khiển:** `Alpha` (5–20), `Beta` (10–40), `Slope m0` (−2..−0.2), `Slope m1` (−1..−0.01), `Time Scale`, `Trail Length` (50–2000), `Seed`. **Chỉ số:** `x`, `y`, `z`, `Speed`, `Steps`. **Chuột:** click/kéo dời trạng thái `(x, y, z)`.
- **TN1 — Double scroll, periodic và funnel:** Chạy `double_scroll` (α 15.6, β 28, m0 −1.143, m1 −0.714), `periodic` (α 12, β 20, m0 −1.0, m1 −0.5, state (0.87, −2.28, −16.42)), `funnel` (α 15.6, β 36). Ghi `x`, `y`, `z`, `Speed`; tăng `Trail Length` lên 2000 để thấy rõ hình học hấp dẫn.
- **TN2 — Quét tham số Beta/Alpha:** Trên `double_scroll`, quét `Beta` = 20 / 28 / 36 và `Alpha` = 10 / 15.6; ghi biên độ `(x, y, z)` và `Speed` để thấy chuyển từ cuộn kép sang phễu/tuần hoàn.
- **TN3 — Nhiễu trạng thái và độ bền quỹ đạo tuần hoàn:** Trên `periodic`, đổi `Slope m1` −0.5 → −0.7 rồi click/kéo làm lệch trạng thái; so sánh quỹ đạo trở về chu trình tuần hoàn hay rơi sang hỗn loạn (đọc `x, y, z`, `Speed`).

### W10 — `coupled_pendulums` (Chuỗi con lắc ghép)
- **Điều khiển:** `Pendulum Count` (8–48, mặc định 24), `Coupling κ` (0–1, mặc định 0.2), `Gravity` (1–15), `Damping` (0–0.3), `Initial Amplitude` (1–60°), `Initial Mode` (Fundamental Mode / Second Mode / Beat / Localized Wavepacket / Random), `Time Scale`, `Seed`. **Chỉ số:** `Total Energy`, `Max Angle`, `Mean Angle`, `Steps`. **Chuột:** click lên con lắc i cộng `omega[i] += 2.0`.
- **TN1 — Truyền năng lượng và mode dao động:** Chạy `beat` (nửa trái lệch biên độ, nửa phải 0) rồi `localized` (gói Gauss quanh n/4). Quan sát dải màu dưới cùng (biên độ góc / tốc độ) chuyển năng lượng sang nửa còn lại; ghi `Total Energy`, `Max Angle`.
- **TN2 — Mode cơ bản và mode bậc hai:** Chạy `fundamental` (sin πf) và `second` (sin 2πf) với `Initial Mode` tương ứng; so sánh số bụng sóng và `Mean Angle`. Đổi `Pendulum Count` = 12 / 24 / 48 và `Coupling κ` = 0.05 / 0.2 / 0.6.
- **TN3 — Tắt dần và kích xung:** Trên `beat`, quét `Damping` = 0 / 0.02 / 0.1; click một con lắc giữa chuỗi để bơm xung `omega += 2.0`. Ghi `Total Energy`, `Max Angle` theo Steps và so sánh tốc độ tắt.

### W11 — `izhikevich_network` (Mạng thần kinh Izhikevich)
- **Bản cài đặt đầy đủ Wave 35:** các preset tạo đúng chế độ mạng riêng biệt (xung đều, bùng nổ đồng bộ, bất đồng bộ, rung nhịp, xung nhanh).
- **Điều khiển:** `Excitatory Ratio` (0.5–0.95, mặc định 0.8), `Input Current` (0–15, mặc định 5.0), `Noise` (0–5, mặc định 1.0), `Synaptic Coupling` (0–2, mặc định 0.5), `Time Scale`, `Seed`. **Chỉ số:** `Firing Rate`, `Sync Index`, `Mean Voltage`, `Steps`. **Chuột:** click đặt `v[i] = 30` gây spike tức thời.
- **TN1 — Đáp ứng theo dòng vào:** Chọn `tonic_spiking`; quét `Input Current` = 0 / 2 / 5 / 10; ghi `Firing Rate`, `Mean Voltage` tại Steps 100/300.
- **TN2 — Đồng bộ theo ghép synapse và nhiễu:** Chọn `synchronized_burst`, quét `Synaptic Coupling` = 0 / 0.5 / 1.5 và `Noise` = 0 / 1 / 3. Ghi `Sync Index`, `Firing Rate`; ghép mạnh làm spike đồng loạt, nhiễu cao phá đồng bộ.
- **TN3 — Tỉ lệ excitatory và kích thích cục bộ:** Thử `Excitatory Ratio` = 0.5 / 0.8 / 0.95 (với `Noise` 1.0, `Coupling` 0.5); click vài nơ-ron để tạo spike lan truyền; so sánh `Firing Rate`, `Sync Index`, `Mean Voltage`.

### W12 — `three_body` (Bài toán 3 vật)
- **Điều khiển:** `Gravity G` (0.1–5), `Mass 1/2/3` (0.1–5; preset reset khối lượng về [1,1,1], riêng `burrau` dùng [3,4,5]), `Softening` (0.01–0.3, mặc định 0.05), `Time Scale`, `Trail Length` (20–1200, mặc định 400), `Seed`. **Chỉ số:** `Energy` (chuẩn hóa), `Steps`. **Chuột:** click truyền xung vận tốc cho vật 1: `vel[0] += (−wy·0.2, wx·0.2)`.
- **TN1 — Quỹ đạo tuần hoàn và vai trò softening:** Chạy `figure_eight` và `lagrange` (tam giác đều, vận tốc tiếp tuyến 0.5). Ghi `Energy` tại Steps 200/600/1200 (≈ 1.000 khi bảo toàn tốt); tăng `Softening` 0.05 → 0.2 và quan sát sai lệch/trôi `Energy`.
- **TN2 — Hỗn loạn và bài toán Pitago:** Chạy `chaotic`, `hierarchical` và `burrau` (m [3,4,5], đứng yên ban đầu). So sánh hình dạng vết, các lần gần nhau (close encounter) và `Energy`; đổi `Trail Length` 200 / 400 / 1200.
- **TN3 — Nhiễu quỹ đạo figure-8:** Trên `figure_eight`, click để truyền xung cho vật 1 hoặc đổi `Mass 1` 1.0 → 1.1; theo dõi `Energy` và quỹ đạo vỡ dần thành chuyển động hỗn loạn.

### W13 — `fitzhugh_nagumo` (Môi trường kích thích FitzHugh–Nagumo)
- **Điều khiển:** `Stimulus Current I` (0–1, mặc định 0.3), `Recovery ε` (0.01–0.3, mặc định 0.08), `Threshold β` (0–1.5, mặc định 0.7), `Recovery γ` (0.2–2.0, mặc định 0.8), `Diffusion D` (0.05–1.0, mặc định 0.3), `Time Scale`, `View Mode` (Membrane v / Recovery w / Both), `Seed`. **Chỉ số:** `Excited Fraction`, `Mean Recovery`, `Steps`. **Chuột:** trái đặt `v = 1.5`, phải đặt `w = 1.5` (bàn 4×4).
- **TN1 — Xung lan truyền và vùng trơ:** Chạy `traveling_pulse` (cột trái v = 1.5) và `spiral_wave` (đường cắt dọc ở giữa). Ghi `Excited Fraction`, `Mean Recovery`; click phải phía trước mặt sóng (w = 1.5) để tạo vùng trơ chặn/ngắt sóng.
- **TN2 — Dao động định kỳ theo dòng kích thích:** So sánh `periodic` (reset đặt `stimulus = 0.45` kèm xung sin `0.25·sin(0.4·steps)`) với `quiescent`. Quét `Stimulus Current I` 0.1 / 0.3 / 0.6 và `Recovery ε` 0.04 / 0.08 / 0.2; ghi `Excited Fraction`, `Mean Recovery`.
- **TN3 — Trạng thái trầm và khuếch tán:** Chạy `depressed` (v −1.2, w 0.6) rồi `traveling_pulse`; quét `Diffusion D` = 0.1 / 0.3 / 0.8 và `Threshold β` = 0.5 / 0.7 / 1.0. Theo dõi `Excited Fraction`, `Mean Recovery`; đổi `View Mode` w/both để tách pha phục hồi.

### W14 — `mandelbulb` (Fractal 3D Mandelbulb)
- **Điều khiển:** `Mandelbulb Power` (2–12, mặc định 8), `Iterations` (3–14, mặc định 8), `Zoom` (0.5–4, mặc định 1.6), `Rotation Speed` (0–1), `Light Angle` (0–360°, mặc định 45°), `Time Scale`, `View Mode` (Shaded / Orbit Trap / Iteration Depth), `Seed`. **Chỉ số:** `Power`, `Mean Iterations`, `Surface Fraction`, `Steps`. **Chuột:** kéo xoay yaw/pitch; lăn chuột chỉnh zoom (×0.9 / ×1.1, kẹp 0.5–4.0).
- **TN1 — So sánh preset hình học:** Chạy `classic` (p 8, iter 8, zoom 1.6), `power3` (p 3, iter 9, zoom 1.8), `detail` (p 8, iter 12, zoom 1.7). Ghi `Power`, `Mean Iterations`, `Surface Fraction`; đổi `View Mode` shaded/orbit/depth để so sánh bề mặt, màu orbit trap và độ sâu lặp.
- **TN2 — Zoom, xoay và chiếu sáng:** Chạy `zoom` (p 8, iter 10, zoom 3.0) và `satellite` (p 9, iter 10, zoom 2.2). Kéo chuột xoay góc nhìn, lăn chuột đổi zoom; quét `Iterations` 6 → 12 và `Light Angle` 45° / 135° / 225°, ghi `Mean Iterations`, `Surface Fraction`.
- **TN3 — Quét số mũ Power:** Ở zoom 1.6, iter 8, quét `Mandelbulb Power` = 2 / 3 / 8 / 9 / 12. Quan sát hình thái thay đổi và ghi `Mean Iterations`, `Surface Fraction` để thấy độ phức tạp tăng theo p.

---

## Thí nghiệm cho các mô phỏng Wave 35

> Các thí nghiệm dưới đây dùng đúng preset, nút điều khiển và chỉ số trong `crates/aether-core/src/sims/`.
> Với mỗi mô phỏng: 2–3 thí nghiệm có chỉ dẫn; ghi số tại các mốc Steps cố định và chỉ đổi một tham số mỗi lần.

### W15 — `rayleigh_taylor` (Bất ổn định Rayleigh–Taylor — bản cài đặt đầy đủ Wave 35)
- **Điều khiển:** `Atwood Number` (0.1–0.95, mặc định 0.6), `Gravity` (0.1–3.0, mặc định 1.0), `Viscosity` (0.005–0.2), `Diffusion` (0.001–0.05), `Perturbation` (0–0.3), `Time Scale`, `View Mode` (Density / Vorticity / Speed), `Seed`. **Chỉ số:** `Mixing Fraction`, `Steps`. **Chuột:** trái lật mật độ 5×5 ô và cộng xoáy +3.0.
- **TN1 — Số Atwood và tốc độ nổi:** Chạy `single_mode` (atwood 0.6, gravity 1.0) rồi `bubble_spike`; quét `Atwood Number` = 0.1 / 0.6 / 0.95 và `Gravity` = 0.2 / 1.0 / 3.0. Ghi `Mixing Fraction` tại cùng Steps; tăng tích `g·A` làm bong bóng nấm và ngón tay chìm nhanh hơn.
- **TN2 — Nhớt, khuếch tán và giao diện:** Trên `single_mode`, quét `Viscosity` = 0.005 / 0.02 / 0.2 và `Diffusion` = 0.001 / 0.005 / 0.05; chuyển `View Mode` density/vorticity/speed để quan sát độ sắc nét của ngón tay và dải xoáy.
- **TN3 — Nhiều ngón tay và kích tạo cục bộ:** So sánh `single_mode`, `multi_mode`, `turbulent` và `weak_gravity`; đặt `Perturbation` = 0 rồi click chuột trái để tạo bong bóng/ngón tay cục bộ; ghi `Mixing Fraction`.

### W16 — `fpu_chain` (Chuỗi phi tuyến FPU)
- **Điều khiển:** `Quadratic Nonlinearity α` (0–1, mặc định 0.25), `Quartic Nonlinearity β` (0–1, mặc định 0.0), `Damping` (0–0.05), `Time Scale`, `View Mode` (Displacement / Velocity / Energy Density), `Seed`. **Chỉ số:** `Recurrence`, `Total Energy`, `Kinetic Energy`, `Potential Energy`, `Energy Drift`, `Max Displacement`, `Steps`. **Chuột:** click trái truyền xung vận tốc cục bộ cho 5 khối lượng quanh vị trí click.
- **TN1 — Tái hiện Fermi:** Chạy `recurrence` (α 0.25, β 0.15, damping 0) và theo dõi `Recurrence` giảm rồi trở lại gần 1.0; ghi `Recurrence`, `Max Displacement`, `Energy Drift` tại các mốc Steps.
- **TN2 — Alpha so với Beta:** So sánh `alpha_chain` (α 0.25, β 0) và `beta_chain` (α 0, β 0.3); quan sát bất đối xứng đỉnh/đáy ở α và đối xứng ở β; đặt α = β = 0 để kiểm chứng mode chuẩn không trao đổi năng lượng.
- **TN3 — Gói xung, tắm nhiệt và tắt dần:** Chạy `localized_packet` rồi `thermal`; tăng `Damping` lên 0.02 và ghi `Total Energy`, `Energy Drift` suy giảm theo thời gian; click chuột trái để bơm xung cục bộ.

### W17 — `quantum_walk` (Bước đi lượng tử rời rạc)
- **Điều khiển:** `Coin Angle θ` (0–1.57 rad, mặc định 0.785), `Decoherence` (0–0.3), `Initial Width` (0–20), `Time Scale`, `View Mode` (Probability / Phase), `Seed`. **Chỉ số:** `Spread (σ)`, `Mean Position`, `Norm`, `Peak Probability`, `Inverse IPR`, `Entropy`, `Steps`. **Chuột:** click trái di chuyển tâm gói sóng ban đầu rồi đặt lại.
- **TN1 — Lan truyền ballistic so với khuếch tán:** Chạy `hadamard_ballistic` (θ = π/4, decoherence 0) và ghi `Spread (σ)` theo Steps (σ ∝ t); chuyển sang `decoherent` (decoherence 0.12) để thấy chuyển sang khuếch tán σ ∝ √t và `Norm` giữ ≈ 1.
- **TN2 — Góc coin và định xứ kiểu Zeno:** So sánh `hadamard_ballistic`, `grover_coin` và `localized` (θ = 0.001); quét `Coin Angle` 0 → 1.57 và ghi `Spread (σ)`, `Peak Probability`, `Inverse IPR`; đổi `View Mode` probability/phase.
- **TN3 — Độ rộng gói ban đầu và entropy:** So sánh `wide_packet` (initial_width 8) với `hadamard_ballistic`; theo dõi `Spread (σ)`, `Entropy`, `Mean Position`; click chuột trái ở các vị trí khác nhau để đổi tâm gói và tăng `Time Scale` 0.25 → 4.0.
