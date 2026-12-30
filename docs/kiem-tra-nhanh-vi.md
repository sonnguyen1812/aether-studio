# Kiểm tra nhanh bằng dự đoán rồi đối chiếu

Bộ 12 câu tự kiểm tra tốc độ cao cho Aether. Với mỗi mục: đọc câu hỏi, **dự đoán kết quả trước khi bấm**, rồi chạy preset và đối chiếu với chỉ số hiển thị. Sai lệch lớn là dấu hiệu đáng xem lại mô hình hoặc cách đọc chỉ số.

1. **Ising 2D: tăng nhiệt độ làm miền từ tính tan chảy**
   - Thao tác: `ising` / preset **Ferromagnetic** (`T = 1.2`), tăng `temperature` dần qua `2.269` lên `4.5`.
   - Dự đoán: dưới `T_c ≈ 2.269 J/k_B`, `|Magnetization|` giảm mạnh và vách miền lan rộng; trên `T_c`, trật tự sụp về gần `0`.
   - Chỉ số cần đọc: `|Magnetization|`, `Domain walls`, `Energy / spin`.
   - Đối chiếu: vách miền tăng mạnh quanh `T_c`, năng lượng/spin tiến gần `0` ở nhiệt độ cao.

2. **Ising 3D: chuyển pha điều khiển bởi tỉ số T/J**
   - Thao tác: `ising_3d` / preset **Ferromagnetic Order** (`T = 2.0`) rồi chuyển sang **Near Critical Point** (`T = 4.51`).
   - Dự đoán: `Magnetization` sụp từ `≈ +1` về dao động quanh `0`; `Domain Fraction` tăng từ `0` lên `≈ 0.5` khi `T/J` vượt `T_c ≈ 4.51`.
   - Chỉ số cần đọc: `Magnetization`, `Domain Fraction`, `Energy per Spin`.
   - Đối chiếu: hạ `coupling J` ở `T = 4.5` cho hiệu ứng tương đương tăng `T`.

3. **Rayleigh–Bénard: vượt Ra tới hạn thì xuất hiện cuộn đối lưu**
   - Thao tác: `rayleigh_benard` / preset **Conduction** (`Ra = 1000`) rồi **Onset** (`1800`) và **Rolls** (`8000`).
   - Dự đoán: dưới `Ra_c ≈ 1708`, dòng gần như đứng yên; trên ngưỡng, các cuộn đối lưu quay ngược chiều xuất hiện, `Kinetic Energy` và `Max Speed` tăng rõ.
   - Chỉ số cần đọc: `Kinetic Energy`, `Max Speed`, `Nusselt Number`.
   - Đối chiếu: ở **Plumes** (`Ra = 15000`) và **Turbulent** (`40000`), chuyển `view_mode = vorticity` thấy cặp xoáy bất đối xứng.

4. **Quantum Walk: tăng decoherence làm lan truyền chậm lại**
   - Thao tác: `quantum_walk` / preset **Hadamard Ballistic** (`decoherence = 0`) so với **Dephased / Classical-like** (`decoherence = 0.12`).
   - Dự đoán: khi tăng `decoherence`, giao thoa bị triệt tiêu nên tại cùng `Steps`, `Spread (σ)` nhỏ hơn chế độ ballistic (chuyển từ `σ ~ t` sang khuếch tán `σ ~ √t`).
   - Chỉ số cần đọc: `Spread (σ)`, `Norm`, `Peak Probability`.
   - Đối chiếu: `Norm` vẫn xấp xỉ `1.0` ở cả hai chế độ; `decoherence = 0` cho hai mặt sóng biên rõ rệt.

5. **FPU Chain: thay alpha/beta làm thay đổi truyền năng lượng giữa mode**
   - Thao tác: `fpu_chain` / preset **Alpha FPU** (`alpha = 0.25, beta = 0`) rồi **Beta FPU** (`alpha = 0, beta = 0.3`).
   - Dự đoán: năng lượng ban đầu ở mode cơ bản tản sang các mode khác nên `Recurrence` giảm khỏi `1.0`, sau đó hồi về gần `1.0` (tái diễn Fermi) khi phi tuyến yếu; `beta` lớn đẩy nhanh quá trình cân bằng mode.
   - Chỉ số cần đọc: `Recurrence`, `Kinetic Energy / Potential Energy`, `Energy Drift`.
   - Đối chiếu: với `damping = 0`, `Energy Drift` nhỏ hơn khoảng `5%`; đặt `damping = 0.02` làm năng lượng tắt dần.

6. **Slime Mold: nhiễu loạn maze làm nhánh cụt bị cắt tỉa**
   - Thao tác: `slime_mold` / preset **Maze Shortest Path** (`behavior_mode = maze`); tăng `mortality` (hoặc `flow_gamma`) hoặc chặn một hành lang bằng `repel` (chuột phải).
   - Dự đoán: lưu lượng `Q` thấp ở nhánh cụt khiến `dD/dt = |Q|^γ − μD < 0`, mạng nhánh teo lại, chỉ còn đường ngắn nhất.
   - Chỉ số cần đọc: `Active Veins`, `Trail Mass`, `Mode`.
   - Đối chiếu: ở chế độ `foraging` (**Foraging Network**), tăng `decay` làm mạng thưa và `Trail Mass` giảm.

7. **Percolation: hạ p dưới p_c thì cụm lớn vỡ vụn**
   - Thao tác: `percolation` / preset **Spanning Cluster** (`p = 0.68`) rồi **Random Site** (`p ≈ 0.5927`) và hạ dần về `p = 0.50`.
   - Dự đoán: trên `p_c = 0.592746`, `Spanning = 1`; dưới ngưỡng, cụm xuyên biên biến mất và `Largest Cluster` giảm mạnh trong khi `Cluster Count` tăng.
   - Chỉ số cần đọc: `Largest Cluster`, `Spanning`, `Order Parameter`.
   - Đối chiếu: đúng tại `p ≈ p_c`, `Largest Cluster` biến động mạnh giữa các seed.

8. **Hard-Disk MD: nhiệt độ quyết định vận tốc và áp suất**
   - Thao tác: `hard_disks` / preset **Gas Equilibrium** (`T = 1.0`) rồi **Heating** (`T = 2.8`) và **Cooling** (`T = 0.35`).
   - Dự đoán: `Mean Speed` tăng theo `√T`; histogram vận tốc dịch sang phải và rộng ra khi đốt nóng, co về gần gốc khi làm lạnh; `Pressure = N T / A` tăng theo `T`.
   - Chỉ số cần đọc: `Temperature`, `Mean Speed`, `Pressure`.
   - Đối chiếu: đường cong Maxwell–Boltzmann vẽ đè khớp histogram sau khi cân bằng; ở **Piston Compression**, `Pressure` và `Temperature` tăng khi thành nén.

9. **Chaos Map: tăng r qua điểm phân nhánh thì λ chuyển dương**
   - Thao tác: `chaos_map` / map `logistic`, preset **Period Doubling** (`r = 3.2`) rồi **Logistic Bifurcation** (`r = 3.7`) và `r = 4.0`.
   - Dự đoán: tại `r = 3.2`, `Regime` là `Period-2` và `Lyapunov λ < 0`; vượt vùng phân nhánh `r > 3.57`, `Lyapunov λ > 0` và `Regime` đổi thành `Chaotic`.
   - Chỉ số cần đọc: `Lyapunov λ`, `Regime`, `Orbit Mean`.
   - Đối chiếu: trong `view = lyapunov`, chỗ đường cong cắt `0` khớp với điểm rẽ nhánh của sơ đồ bifurcation.

10. **Hopfield: tăng nhiễu hoặc nhiệt độ làm mất khả năng gợi nhớ**
    - Thao tác: `hopfield` / preset **Recall Letter A** (`noise = 0.2, T = 0.1`) rồi **Noisy Recall** (`noise = 0.35`) hoặc tăng `temperature` lên `0.8`.
    - Dự đoán: ở nhiễu thấp, `Overlap` hồi về `+1` và `Energy` giảm; vượt ngưỡng nhiễu/nhiệt, `Overlap` rơi về gần `0` hoặc dao động quanh trạng thái giả.
    - Chỉ số cần đọc: `Overlap`, `Energy`.
    - Đối chiếu: ở **Crosstalk** (`patterns = 8`), tăng `patterns` làm `Overlap` suy giảm do nhiễu chéo giữa các mẫu lưu.

11. **KdV Solitons: va chạm đàn hồi bảo toàn khối lượng và dạng sóng**
    - Thao tác: `soliton` / preset **Two-Soliton Collision** (`amp1 = 1.4, amp2 = 0.7, damping = 0`).
    - Dự đoán: soliton lớn đuổi kịp và vượt soliton nhỏ, sau va chạm cả hai tách ra giữ nguyên biên độ và tốc độ (`2·disp·nl·A`); `Mass` và `L2 Norm` gần như không đổi.
    - Chỉ số cần đọc: `Mass`, `L2 Norm`, `Max Amplitude`, `Peaks`.
    - Đối chiếu: bật `damping > 0` làm biên độ giảm và `Mass` không còn bảo toàn; ở **Wave Breaking** thấy dao động sốc tán sắc.

12. **Galton Board: thiên lệch bias làm trung bình phân bố dịch chuyển**
    - Thao tác: `galton` / preset **Fair Galton** (`rows = 10, bias = 0.5`) rồi **Biased Board** (`bias = 0.68`).
    - Dự đoán: với `bias = 0.5`, `Mean Bin ≈ n·p = 5.0`; với `bias = 0.68`, `Mean Bin` dịch sang phải tới `≈ 6.8`, độ lệch chuẩn `√(n p (1−p))` hơi giảm.
    - Chỉ số cần đọc: `Mean Bin`, `Std Dev`, `Chi² Error`.
    - Đối chiếu: ở preset **Gaussian Fit**, `Chi² Error` giảm dần khi số quả bóng rơi tăng.

## Ghi chú sử dụng

- Mỗi câu nên dự đoán bằng lời hoặc con số trước khi quan sát chỉ số, sau đó ghi lại sai lệch.
- Khi kết quả trái dự đoán, kiểm tra theo thứ tự: đúng preset chưa, đúng đơn vị/thang đo chưa, rồi mới xét tới mô hình.
- Tham chiếu phương trình và dải tham số chi tiết tại `docs/simulations.md` và `docs/simulations-extended.md`.
