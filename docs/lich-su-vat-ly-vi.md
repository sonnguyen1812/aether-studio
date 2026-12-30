# Lịch sử vật lý qua lăng kính Aether

Vật lý học là câu chuyện về cách con người học được ngôn ngữ của tự nhiên — từ những quan sát bằng mắt trần về bầu trời đêm đến các phương trình trường, lý thuyết xác suất và thuật toán mô phỏng chạy trong trình duyệt. Aether (Rust + WebAssembly) không chỉ là bộ sưu tập mô phỏng mà còn là một bảo tàng tương tác của lịch sử vật lý: mỗi mô phỏng ứng với một bước ngoặt trong hành trình đó.

Tài liệu này kể lại những chương quan trọng nhất — từ Kepler, Newton, Fourier, Maxwell, Boltzmann đến Fermi–Pasta–Ulam, Lorenz, Turing, Kuramoto, *Physarum* và Feynman — kèm theo liên kết trực tiếp tới các mô phỏng và preset tương ứng để bạn tự tay khám phá.

> Danh mục kỹ thuật đầy đủ nằm tại [`simulations.md`](simulations.md) (13 mô phỏng lõi), [`simulations-extended.md`](simulations-extended.md) (mô phỏng mở rộng), [`physics-catalog.md`](physics-catalog.md) (89 mô phỏng) và [`tai-lieu-tham-khao.md`](tai-lieu-tham-khao.md) (nguồn gốc kinh điển).

---

## 1. Kepler, Newton và giấc mơ cơ giới hóa vũ trụ (thế kỷ XVII)

Johannes Kepler (1609, 1619) khép lại kỷ nguyên thiên văn hình học thuần túy khi rút ra ba định luật chuyển động của hành tinh từ dữ liệu quan sát của Tycho Brahe: quỹ đạo là elip với Mặt Trời tại một tiêu điểm, đường nối Mặt Trời–hành tinh quét diện tích đều, và chu kỳ bình phương tỉ lệ với lập phương bán trục lớn ($T^2 \propto a^3$).

Năm 1687, Isaac Newton trong *Principia* gom trời và đất vào một định luật duy nhất — lực hấp dẫn vạn vật tỉ lệ nghịch với bình phương khoảng cách $F = G m_1 m_2 / r^2$ — đồng thời đặt ra bài toán N vật, mở ra câu hỏi vẫn còn nóng bỏng sau hơn ba thế kỷ: hệ nhiều thiên thể có thực sự ổn định không? Henri Poincaré (1890) chỉ ra rằng ngay với ba vật, chuyển động đã có thể cực kỳ phức tạp và nhạy cảm. Mãi đến năm 2000, Chenciner và Montgomery mới xác nhận lại một vũ điệu tuần hoàn hoàn hảo cho ba vật khối lượng bằng nhau: quỹ đạo hình số 8.

**Khám phá trong Aether:**
- [`nbody`](sims-vi/nbody.md) — preset `solar_system` (quỹ đạo Kepler quanh sao trung tâm), `figure_eight` (vũ điệu ba vật), `galaxy_collision` (cây Barnes–Hut kết hợp leapfrog symplectic).
- [`three_body`](sims-vi/three_body.md) — preset `lagrange` (tam giác đều Lagrange), `burrau` (bài toán Pytago 3–4–5 của Burrau 1913), `figure_eight`.
- [`orbital_resonance`](sims-vi/orbital_resonance.md) — preset `kirkwood` (lỗ hổng cộng hưởng), `trojan` (điểm Lagrange L4/L5), `plutinos` (cộng hưởng 3:2).
- [`precession`](sims-vi/precession.md) — preset `mercury` (tiến động điểm cận nhật 43″/thế kỷ — bằng chứng đầu tiên cho thuyết tương đối rộng) và `newtonian_limit`.

## 2. Euler, Lagrange và cơ học giải tích (thế kỷ XVIII)

Leonhard Euler (1736) và Joseph-Louis Lagrange (1788) đã đưa cơ học từ các hình vẽ lực vector sang ngôn ngữ trừu tượng của tọa độ suy rộng và nguyên lý tác dụng. Hàm Lagrange $L = T - V$ cho phép xử lý con lắc, thanh đàn hồi và hệ ràng buộc phức tạp bằng một quy trình thống nhất. Chính từ đây nảy sinh những bài toán "vô hại" nhưng lại chứa mầm mống hỗn loạn.

Con lắc kép là ví dụ kinh điển: chỉ cần hai thanh và hai quả nặng, phương trình Lagrangian bậc bốn đã đủ để hai quỹ đạo ban đầu lệch nhau $10^{-4}$ tách rời hoàn toàn sau vài giây. Trong khi đó, chuỗi con lắc ghép lại thể hiện mặt trời sáng của cơ học cổ điển: các mode chuẩn dao động độc lập và hiện tượng đập năng lượng (beating) lan truyền có trật tự giữa các phần tử.

**Khám phá trong Aether:**
- [`pendulum`](sims-vi/pendulum.md) — preset `classic`, `near_periodic`, `sensitivity` (bóng ma với sai số $10^{-4}$ phân kỳ theo thời gian), `swarm`.
- [`coupled_pendulums`](sims-vi/coupled_pendulums.md) — preset `fundamental`, `second` (có nút ở giữa), `beat` (năng lượng chảy qua lại giữa hai nửa chuỗi), `localized`.

## 3. Fourier, dẫn nhiệt và bài toán tần số (đầu thế kỷ XIX)

Joseph Fourier (1807, 1822) đặt ra một ý tưởng táo bạo: mọi hàm tuần hoàn hay phân bố nhiệt đều có thể phân rã thành tổng các sóng sin và cos. Phương trình dẫn nhiệt $\partial_t T = \nabla \cdot (k \nabla T)$ trở thành phép nhân đơn giản trong miền tần số, nơi các chi tiết không gian nhỏ (số sóng cao) bị làm nhòe nhanh hơn.

Cùng thời kỳ, Ernst Chladni (1787) dùng cát trên bản rung để "vẽ" các mode riêng, còn Thomas Young (1801) chứng minh bản chất sóng của ánh sáng qua thí nghiệm hai khe. Phân tích Fourier sau này trở thành nền tảng của quang học Fourier, phép biến đổi FFT và cả phương pháp split-step Fourier trong cơ học lượng tử.

**Khám phá trong Aether:**
- [`heat_flow`](sims-vi/heat_flow.md) — preset `hot_spot`, `hot_plate` (gradient nhiệt tuyến tính dừng), `insulated`.
- [`wave`](sims-vi/wave.md) — preset `standing_modes` (mode riêng trong hốc cộng hưởng), `double_slit` (giao thoa Young), `ripple_tank`.
- [`fourier_optics`](sims-vi/fourier_optics.md) — preset `single_slit`, `double_slit` (Fraunhofer/Fresnel qua FFT), `airy_disk`, `grating`.
- [`heat_engine`](sims-vi/heat_engine.md) — preset `carnot` ($\eta = 1 - T_C/T_H$), `otto`, `stirling`, `irreversible` (bước tiến từ dẫn nhiệt đến nhiệt động lực học Carnot–Clausius).

## 4. Faraday, Maxwell và ánh sáng điện từ (thế kỷ XIX)

Michael Faraday (1831) mang đến hình ảnh trực giác về đường sức và cảm ứng điện từ. James Clerk Maxwell (1861–1865) dịch trực giác đó thành hệ phương trình liên kết điện trường và từ trường, bổ sung dòng dịch chuyển để dự đoán sóng điện từ lan truyền với vận tốc $c = 1/\sqrt{\varepsilon_0 \mu_0}$ — qua đó thống nhất quang học với điện từ học. Heinrich Hertz xác nhận bằng thực nghiệm năm 1887.

Một thế kỷ sau, kỹ thuật mô phỏng số tiếp tục kế thừa Maxwell: lưới so le Yee (1966) cho FDTD, bộ tích phân Boris (1970) giữ năng lượng chuyển động gần như chính xác cho hạt tích điện trong từ trường, và phương pháp SOR giải bài toán tĩnh điện. Cũng từ cơ học cổ điển này, Einstein (1915) mở rộng hấp dẫn thành hình học không–thời gian, dẫn tới tiên đoán hố đen và sóng hấp dẫn.

**Khám phá trong Aether:**
- [`maxwell_2d`](sims-vi/maxwell_2d.md) — preset `double_slit`, `lens` (thấu kính điện môi), `waveguide`, `cavity` (lưới Yee 2D TMz).
- [`em_wave`](sims-vi/em_wave.md) — preset `dielectric_slab`, `fabry_perot` (cộng hưởng khoang Fabry–Pérot), `standing_wave`, `impedance_mismatch`.
- [`plasma`](sims-vi/plasma.md) — preset `exb` (trôi $E \times B$), `mirror` (gương từ), `penning` (bẫy Penning), `coulomb`.
- [`electrostatic`](sims-vi/electrostatic.md) — preset `dipole`, `capacitor`, `faraday_cage` (lồng Faraday).
- [`blackhole`](sims-vi/blackhole.md) / [`grav_wave`](sims-vi/grav_wave.md) — preset `einstein_ring` và `gw150914` (sóng hấp dẫn kiểu sự kiện LIGO 2015).

## 5. Boltzmann, Gibbs và cuộc cách mạng thống kê (nửa sau thế kỷ XIX)

Làm sao mô tả một chất khí với hàng tỉ tỉ phân tử? Ludwig Boltzmann (1872) đưa ra phương trình vận chuyển và định lý $H$, đặt nền tảng cho mũi tên thời gian và phân bố vận tốc Maxwell–Boltzmann. J. Willard Gibbs (1902) hoàn thiện hệ tập thống kê, nối nhiệt động lực học với xác suất vi mô.

Đầu thế kỷ XX, Albert Einstein (1905) giải thích chuyển động Brown của hạt lơ lửng bằng thăng giáng nhiệt, cho phép quan sát hằng số Boltzmann ngay trên kính hiển vi. Từ đó mọc lên cả một rừng mô hình: mô hình Ising (1925) với nghiệm chính xác của Lars Onsager (1944) ở $T_c \approx 2.269\,J/k_B$, thuật toán Metropolis (1953) mở đường cho mô phỏng Monte Carlo, và khái niệm tự tổ chức tới hạn của Bak–Tang–Wiesenfeld (1987) nơi hệ tự trôi về trạng thái mà một hạt cát nhỏ có thể gây lở lớn theo phân bố lũy thừa.

**Khám phá trong Aether:**
- [`hard_disks`](sims-vi/hard_disks.md) — preset `gas_equilibrium`, `heating`, `lorentz` (kiểm chứng histogram Maxwell–Boltzmann).
- [`brownian`](sims-vi/brownian.md) — preset `free_diffusion` ($\text{MSD} \propto 4Dt$), `optical_trap` (Langevin trong bẫy quang), `active_matter`.
- [`ising`](sims-vi/ising.md) — preset `ferromagnetic`, `critical` ($T_c \approx 2.269$), `paramagnetic`, `domain_wall`.
- [`sandpile`](sims-vi/sandpile.md) — preset `central_point`, `random_rain`, `avalanche` (tự tổ chức tới hạn).

## 6. Fermi–Pasta–Ulam và cú sốc tái diễn (1955)

Năm 1955, Enrico Fermi, John Pasta, Stanislaw Ulam cùng nữ lập trình viên Mary Tsingou dùng máy tính MANIAC I mô phỏng chuỗi lò xo phi tuyến nhằm kiểm chứng giả thuyết ergodic: liệu năng lượng sẽ nhanh chóng chia đều cho mọi mode chuẩn? Kết quả gây bất ngờ: sau một thời gian hữu hạn, năng lượng **tái tập trung gần như hoàn toàn** về mode ban đầu — hiện tượng tái diễn Fermi.

Nghịch lý này khai sinh vật lý phi tuyến tính toán hiện đại. Lý thuyết KAM (Kolmogorov–Arnold–Moser) giải thích vì sao các xuyến bất biến vẫn tồn tại ở phi tuyến nhỏ; còn Norman Zabusky và Martin Kruskal (1965) khi xét giới hạn liên tục Korteweg–de Vries đã phát hiện các xung khu trú va chạm đàn hồi như hạt — họ đặt tên là **soliton**.

**Khám phá trong Aether:**
- [`fpu_chain`](sims-vi/fpu_chain.md) — preset `recurrence` (tái diễn Fermi), `alpha_chain`, `beta_chain`, `localized_packet`.
- [`soliton`](sims-vi/soliton.md) — preset `two_soliton` (hai soliton vượt qua nhau và giữ nguyên hình dạng), `soliton_train`.
- [`sine_gordon`](sims-vi/sine_gordon.md) — preset `kink_antikink`, `breather` (trạng thái liên kết dao động khu trú).
- Ghi chú toán học chi tiết: [`fpu-chain-vi.md`](fpu-chain-vi.md).

## 7. Lorenz và vẻ đẹp của hỗn loạn tất định (1963)

Khi mô phỏng đối lưu khí quyển bằng ba phương trình rút gọn, Edward Lorenz (1963) nhận ra rằng hệ hoàn toàn tất định vẫn có thể cho quỹ đạo không tuần hoàn và nhạy cảm tột độ với điều kiện đầu — "hiệu ứng cánh bướm". Tập hút kỳ lạ của Lorenz có thể tích bằng không nhưng chứa vô số quỹ đạo không bao giờ tự cắt, minh họa rõ khái niệm stretch-and-fold.

Otto Rössler (1976) tìm ra một tập hút một dải đơn giản hơn, Mitchell Feigenbaum (1978) phát hiện hằng số phổ quát $\delta \approx 4.669$ trong chuỗi nhân đôi chu kỳ. Hỗn loạn tất định không còn là sự cố máy tính mà là một lớp hiện tượng phổ biến của phương trình phi tuyến.

**Khám phá trong Aether:**
- [`lorenz`](sims-vi/lorenz.md) — preset `lorenz_classic` ($\sigma = 10, \rho = 28, \beta = 8/3$), `rossler_spiral`, `thomas_cyclone` (số mũ Lyapunov $\lambda > 0$, phân kỳ pha âm).
- [`rossler_attractor`](sims-vi/rossler_attractor.md) — preset `classic`, `period_doubling`, `funnel`.
- [`pendulum`](sims-vi/pendulum.md) — preset `sensitivity` để quan sát trực tiếp sự phân kỳ mũ của hai quỹ đạo gần nhau.

## 8. Turing, phản ứng–khuếch tán và mẫu hình sống (1952)

Alan Turing (1952) đặt câu hỏi làm thế nào một phôi thai đồng nhất ban đầu lại tự tạo ra hoa văn. Ông chứng minh một nghịch lý tinh tế: nếu chất kích thích (activator) khuếch tán chậm hơn chất ức chế (inhibitor), trạng thái đồng nhất trở nên mất ổn định và tự nứt thành đốm, sọc hay mê cung. Gierer và Meinhardt (1972) cụ thể hóa cơ chế này; mô hình Gray–Scott mở rộng cho các tiền chất phản ứng tạo san hô và phân bào giả.

Song song, hóa học và sinh lý học khám phá các môi trường kích hoạt (excitable medium): phản ứng Belousov–Zhabotinsky (thập niên 1950, mô hình Oregonator của Field–Noyes 1974) tạo sóng xoắn hóa học; mô hình Hodgkin–Huxley (1952) và rút gọn FitzHugh–Nagumo (1961) mô tả điện thế hoạt động và sóng xoắn trong mô thần kinh.

**Khám phá trong Aether:**
- [`turing`](sims-vi/turing.md) — preset `spots`, `stripes`, `labyrinth`, `self_rep` (Gierer–Meinhardt).
- [`reaction`](sims-vi/reaction.md) — preset `coral`, `mitosis`, `maze`, `spots` (Gray–Scott).
- [`bz_reaction`](sims-vi/bz_reaction.md) — preset `spiral_wave`, `target_waves`, `turbulence`.
- [`fitzhugh_nagumo`](sims-vi/fitzhugh_nagumo.md) — preset `traveling_pulse`, `spiral_wave`.

## 9. Kuramoto, *Physarum* và trí tuệ phi tập trung (1967–2010)

Từ đồng hồ sinh học đến đom đóm, nhiều hệ dao động phi tuyến tự đồng bộ mà không cần "nhạc trưởng". Yoshiki Kuramoto (1975) mô tả hiện tượng bằng phương trình pha $d\theta_i/dt = \omega_i + (K/N)\sum_j \sin(\theta_j - \theta_i)$: khi độ ghép $K$ vượt ngưỡng tới hạn, tham số trật tự $r = |\langle e^{i\theta}\rangle|$ chuyển từ $0$ sang gần $1$.

Bước sang sinh học, Toshiyuki Nakagaki cùng cộng sự (2000) gây chấn động khi chứng minh loài nấm nhầy *Physarum polycephalum* — một khối nguyên sinh chất không có não hay neuron — giải được mê cung bằng cách rút teo các nhánh vô ích. Tero, Kobayashi và Nakagaki (2007) mô hình hóa mạng mạch máu thích nghi theo dòng chảy Poiseuille; Tero và cộng sự (2010) cho thấy *Physarum* tái tạo mạng lưới đường sắt Tokyo; Saigusa cùng Kuramoto (2008) chứng kiến nó dự đoán sự kiện tuần hoàn. Mô hình agent của Jeff Jones (2010) và mô phỏng dòng chảy con thoi ghép Kuramoto giải thích cách tập thể đơn giản tạo ra mạng lưới và bộ nhớ quen hóa (Boisseau và cộng sự 2016).

**Khám phá trong Aether:**
- [`kuramoto`](sims-vi/kuramoto.md) — preset `desync`, `critical`, `sync`, `chimera` (trạng thái dị thể đồng bộ–không đồng bộ trên vòng).
- [`slime_mold`](sims-vi/slime_mold.md) — preset `foraging_network`, `maze` (mạng thích nghi Tero–Nakagaki), `shuttle` (dòng chảy con thoi ghép Kuramoto), `habituation`. Xem thêm [`slime-mold.md`](slime-mold.md).
- [`physarum`](sims-vi/physarum.md) — preset `network`, `aggregation`, `maze`.
- [`boids`](sims-vi/boids.md) — preset `murmuration`, `vortex`, `predator` (mô hình đàn chim của Craig Reynolds 1987).

## 10. Feynman, tích phân đường và bước đi lượng tử (1948–1993)

Erwin Schrödinger (1926) viết cơ học lượng tử thành phương trình sóng cho hàm $\psi$, nhưng ý nghĩa sâu sắc hơn được Richard Feynman khai sáng năm 1948: biên độ chuyển trạng thái là tổng pha trên **mọi đường đi** khả dĩ giữa điểm đầu và điểm cuối. Giao thoa lượng tử chính là hệ quả của sự cộng pha và triệt tiêu giữa vô số lịch sử khả dĩ.

Tư duy đó soi sáng cả thí nghiệm hai khe với electron (Jönsson 1961, Tonomura 1989), ngưng tụ Bose–Einstein (Gross–Pitaevskii 1961), lẫn **bước đi ngẫu nhiên lượng tử** mà Aharonov, Davidovich và Zagury đề xuất năm 1993. Khác với bước đi ngẫu nhiên cổ điển lan theo $\sigma \propto \sqrt{t}$, bước đi lượng tử không khử kết hợp lan **ballistic** với $\sigma \propto t$ nhờ giao thoa pha; khi môi trường gây khử kết hợp, nó chuyển dần về khuếch tán cổ điển.

**Khám phá trong Aether:**
- [`quantum`](sims-vi/quantum.md) — preset `double_slit` (giao thoa vật chất), `barrier` (xuyên hầm lượng tử), `harmonic`, `vortex_pair` (tích phân đơn nhất bằng split-step Fourier).
- [`quantum_walk`](sims-vi/quantum_walk.md) — preset `hadamard_ballistic` ($\sigma \propto t$), `decoherent` (khử kết hợp chuyển sang $\sqrt{t}$), `grover_coin`, `localized` (hiệu ứng Zeno). Xem thêm [`quantum-walk-vi.md`](quantum-walk-vi.md).

---

## Lời kết: một phòng thí nghiệm mở

Từ định luật elip của Kepler đến tổng đường đi của Feynman, mỗi chương trong lịch sử vật lý đều bắt đầu bằng một câu hỏi ngây thơ trước tự nhiên và kết thúc bằng một ngôn ngữ mới để mô tả thực tại. Điều kỳ diệu là những ngôn ngữ ấy không tách rời nhau: Fourier nằm trong split-step lượng tử, cơ học Lagrangian nuôi dưỡng hỗn loạn, xác suất Boltzmann gặp đồng bộ Kuramoto trong chính dòng nguyên sinh chất của *Physarum*.

Mỗi preset trong Aether là một trang sách có thể chạm vào được. Hãy thử thay một tham số, quan sát đường năng lượng trôi hay số mũ Lyapunov tăng vọt — và bạn sẽ trải nghiệm lại đúng cảm giác bất ngờ mà các nhà vật lý từng có khi đối diện với tự nhiên.

- Danh mục đầy đủ 89 mô phỏng: [`physics-catalog.md`](physics-catalog.md)
- Tài liệu phương trình và preset: [`simulations.md`](simulations.md) và [`simulations-extended.md`](simulations-extended.md)
- Thư mục nguồn gốc học thuật: [`tai-lieu-tham-khao.md`](tai-lieu-tham-khao.md)
