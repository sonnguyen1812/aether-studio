export const SIM_TRANSLATIONS_6 = {
  ocean_wave: {
    name_vi: "Sóng Biển Phi Tuyến",
    category_vi: "Chất lưu",
    desc_vi: "Phổ sóng biển Gerstner/Stokes có hướng với tán sắc trọng lực–mao dẫn, phao trôi theo quỹ đạo và xung kích từ chuột.",
    explain_vi: "Mặt biển được tạo bởi 12 thành phần sóng có hướng ngẫu nhiên chồng lên nhau, mỗi thành phần tuân theo hệ thức tán sắc ω² = g·k + σ·k³ nên sóng dài do trọng lực chi phối còn sóng ngắn do mao dẫn chi phối. Biên độ các thành phần được chuẩn hóa theo chiều cao sóng và tốc độ gió, còn độ dốc lớn làm đỉnh sóng nhọn hơn (hiệu ứng Stokes/Gerstner) và tạo bọt trắng ở vùng dốc đứng. Các phao nhỏ màu trắng trôi theo vận tốc quỹ đạo của tổng các sóng, nên anh thấy chúng nhấp nhô và xoay vòng thay vì trôi thẳng. Hãy kéo hoặc nhấn chuột lên mặt biển để tạo gợn sóng tròn lan tỏa như vết đuôi tàu, hoặc thử preset Biển bão và Gợn mao dẫn để so sánh khi tăng gió và hệ số mao dẫn.",
    explain_en: "The surface is a superposition of 12 directional Stokes/Gerstner wave components following the gravity-capillary dispersion relation omega^2 = g*k + sigma*k^3, with steeper crests at higher steepness. White buoys advect along the summed orbital velocity, and clicking or dragging injects expanding circular impulse ripples. Try the Storm Sea and Capillary Ripples presets to see how wind, wavelength, and capillary coefficient reshape the spectrum.",
    controls_vi: {
      wave_height: "Chiều cao sóng",
      wavelength: "Bước sóng",
      wind_speed: "Tốc độ gió",
      spectrum_width: "Độ rộng phổ",
      gravity: "Trọng lực",
      capillary: "Hệ số mao dẫn",
      time_scale: "Tốc độ thời gian",
      resolution: "Độ phân giải lưới",
      seed: "Hạt giống"
    },
    options_vi: {},
    presets_vi: {
      swell: "Sóng lừng",
      storm_sea: "Biển bão",
      rogue_wave: "Sóng hung thần",
      capillary_ripples: "Gợn mao dẫn",
      ship_wake: "Đuôi tàu"
    }
  },
  porous_flow: {
    name_vi: "Dòng Darcy Trong Môi Trường Xốp",
    category_vi: "Chất lưu",
    desc_vi: "Dòng chảy Darcy 2D qua môi trường xốp không đồng nhất kèm vận chuyển thuốc nhuộm thụ động.",
    explain_vi: "Chương trình giải phương trình div(K ∇p) = 0 bằng lặp Gauss–Seidel với hệ số dẫn truyền điều hòa tại mặt tiếp xúc, áp suất biên trái bằng tốc độ dòng chảy và biên phải bằng 0. Từ trường áp suất thu được, vận tốc Darcy được tính theo v = −(K/μ)∇p, nên vùng có độ thấm cao dẫn chất lỏng nhanh còn các vùng chặn gần như đứng yên và dòng chảy uốn quanh chúng. Thuốc nhuộm được bơm liên tục từ cạnh trái và kéo trôi theo trường vận tốc bằng sơ đồ bán Lagrange, để lộ các đường dòng và vùng bị bỏ trống phía sau vật cản. Anh hãy đổi chế độ xem sang Áp suất hoặc Độ thấm để thấy trường áp suất và bản đồ độ thấm, kéo chuột trái để vẽ thuốc nhuộm hoặc chuột phải để tô thêm vách chắn độ thấm thấp.",
    explain_en: "The solver relaxes div(K grad p) = 0 with harmonic-mean face conductivities and fixed left/right pressures, then computes Darcy velocity v = -(K/mu) grad p. Passive dye is injected at the left edge and advected semi-Lagrangian along the flow, revealing channels, stagnation zones, and obstacles. Switch View Mode to Pressure or Permeability to inspect the fields, left-drag to paint dye, and right-drag to paint low-permeability barriers.",
    controls_vi: {
      permeability: "Độ thấm",
      viscosity: "Độ nhớt",
      flow_rate: "Tốc độ dòng chảy",
      dye_rate: "Tốc độ bơm thuốc nhuộm",
      dt: "Bước thời gian",
      time_scale: "Tốc độ thời gian",
      view_mode: "Chế độ hiển thị",
      seed: "Hạt giống"
    },
    options_vi: {
      view_mode: {
        pressure: "Áp suất",
        permeability: "Độ thấm",
        dye: "Thuốc nhuộm + Vận tốc",
        velocity: "Tốc độ"
      }
    },
    presets_vi: {
      layered: "Phân lớp",
      channel: "Kênh dẫn",
      obstacle: "Vật cản",
      random_field: "Trường ngẫu nhiên",
      injection: "Bơm phun"
    }
  },
  heat_engine: {
    name_vi: "Động Cơ Nhiệt",
    category_vi: "Nhiệt động học",
    desc_vi: "Động cơ piston khí lý tưởng với giản đồ P–V và hai nguồn nhiệt nóng/lạnh.",
    explain_vi: "Đây là chu trình khí lý tưởng bốn kỳ (γ = 1,4) vẽ trực tiếp trên giản đồ P–V, với công W = Q_in − Q_out và hiệu suất η = W / Q_in. Với chu trình Carnot, hiệu suất đạt giới hạn lý thuyết 1 − T_cold / T_hot; các chu trình Stirling, Otto, Diesel và Rankine dùng các đường đoạn nhiệt/đẳng tích/đẳng áp tương ứng nên cho hiệu suất thấp hơn giới hạn Carnot ở cùng nhiệt độ. Các chấm màu trong xi lanh là phân tử khí chuyển động nhanh chậm theo nhiệt độ tức thời, còn thanh màu đỏ/xanh cho biết giai đoạn nhận nhiệt hay thải nhiệt. Anh có thể kéo chuột ngang trên vùng giản đồ để tua thủ công pha của chu trình, hoặc giảm nhiệt độ nguồn lạnh và tăng tỉ số nén để xem hiệu suất thay đổi ra sao.",
    explain_en: "An ideal gamma = 1.4 gas runs a four-stroke cycle displayed live on a P–V diagram, computing W = Q_in - Q_out and efficiency eta = W / Q_in. Carnot reaches the theoretical limit 1 - T_cold / T_hot, while Stirling, Otto, Diesel, and Rankine follow their own isochoric, isobaric, and adiabatic paths with lower efficiency. Drag horizontally to scrub the cycle phase and adjust the reservoir temperatures or compression ratio to watch efficiency respond.",
    controls_vi: {
      t_hot: "Nhiệt độ nóng",
      t_cold: "Nhiệt độ lạnh",
      compression_ratio: "Tỉ số nén",
      load: "Tải",
      speed: "Tốc độ",
      molecule_count: "Số phân tử",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống"
    },
    options_vi: {},
    presets_vi: {
      carnot: "Carnot",
      stirling: "Stirling",
      otto: "Otto",
      diesel: "Diesel",
      rankine: "Rankine"
    }
  },
  relativity: {
    name_vi: "Hiệu Ứng Doppler Tương Đối",
    category_vi: "Thuyết tương đối",
    desc_vi: "Mặt sóng ánh sáng do nguồn chuyển động tương đối phát ra: chùm mặt sóng phía trước, dịch Doppler, quang sai và giãn nở thời gian.",
    explain_vi: "Nguồn sáng di chuyển với vận tốc β = v/c phát ra các mặt sóng tròn lan với tốc độ ánh sáng c, và mỗi mặt sóng được tô màu theo hệ số Doppler D = 1 / (γ(1 − β·cosθ)) với γ = 1/√(1 − β²). Khi β lớn, các mặt sóng bị nén sít phía trước theo hướng chuyển động (dịch xanh) và giãn xa phía sau (dịch đỏ), tạo nên chùm sáng mạnh về phía trước. Chế độ Quang sai cho thấy các tia sáng bị dồn về phía trước trong hệ phòng thí nghiệm, còn chế độ Hai đồng hồ hiển thị đồng hồ phòng thí nghiệm và đồng hồ riêng chạy chậm hơn đúng 1/γ. Anh hãy kéo chuột trên màn hình để đổi hướng và tốc độ nguồn, dùng con lăn để tăng β, và thử preset Tia phun tương đối tính với β = 0,92 để thấy mặt sóng bó sát về phía trước.",
    explain_en: "A light source moving at beta = v/c emits circular wavefronts expanding at speed c, colored by the relativistic Doppler factor D = 1 / (gamma * (1 - beta cos theta)). At high beta the wavefronts bunch tightly ahead and stretch behind, producing forward beaming, ray aberration, and a proper clock that ticks slower by 1/gamma in Twin Clocks mode. Drag the pointer to steer position and speed, scroll the wheel to raise beta, and try the Relativistic Jet preset at beta = 0.92.",
    controls_vi: {
      beta: "Vận tốc β = v/c",
      emit_rate: "Tốc độ phát sóng",
      frequency: "Tần số",
      damping: "Độ tắt dần",
      time_scale: "Tốc độ thời gian",
      view_mode: "Chế độ hiển thị",
      seed: "Hạt giống"
    },
    options_vi: {
      view_mode: {
        wavefronts: "Mặt sóng",
        doppler: "Bản đồ Doppler",
        aberration: "Quang sai",
        clocks: "Hai đồng hồ"
      }
    },
    presets_vi: {
      doppler_shift: "Dịch chuyển Doppler",
      relativistic_jet: "Tia phun tương đối tính",
      twin_clock: "Đồng hồ song sinh",
      aberration_cone: "Nón quang sai",
      light_cone: "Nón ánh sáng"
    }
  },
  spiral_galaxy: {
    name_vi: "Sóng Mật Độ Thiên Hà Xoắn Ốc",
    category_vi: "Hấp dẫn",
    desc_vi: "Mô hình sóng mật độ Lin–Shu 2D trong thế năng lôgarit với đường cong quay phẳng.",
    explain_vi: "Các ngôi sao chuyển động trên đường cong quay phẳng v_c = 1 sinh ra từ thế năng Φ = ln r, chịu thêm nhiễu loạn sóng xoắn ốc A·cos(m(θ − Ω_p·t) − k·ln r) quay với tốc độ mẫu Ω_p. Các nhánh xoắn ốc ở đây không phải vật chất cố định mà là sóng mật độ: sao chạy xuyên qua nhánh, chỉ bị nén lại khi đi qua rồi tiếp tục quỹ đạo của mình, nên hình xoắn ốc giữ nguyên dạng khi quay. Tham số góc nghiêng (pitch angle) quyết định độ mở của nhánh, số nhánh m quyết định số cánh, còn nhiễu loạn càng mạnh thì tương phản mật độ càng rõ; preset Thiên hà xoắn ốc có thanh và Thiên hà vòng thêm thế năng thanh trung tâm hoặc vòng, còn preset Tương tác M51 thêm một thiên hà vệ tinh. Anh hãy nhấn chuột vào vùng đĩa thiên hà để truyền xung vận tốc đẩy các sao gần đó, hoặc tăng trail_length để nhìn rõ quỹ đạo từng sao.",
    explain_en: "Stars follow a flat rotation curve from the logarithmic potential Phi = ln r, perturbed by a rotating Lin–Shu spiral density wave A cos(m(theta - Omega_p t) - k ln r). The arms are density waves rather than material structures, so stars pass through them and the pattern persists with pattern speed Omega_p. Click on the disk to kick nearby stars, and try the Barred, Ring, and M51 Interaction presets for extra central bar, ring, or satellite potentials.",
    controls_vi: {
      arm_count: "Số nhánh",
      pitch_angle: "Góc nghiêng nhánh",
      pattern_speed: "Tốc độ mẫu",
      perturbation: "Độ nhiễu loạn",
      star_count: "Số sao",
      trail_length: "Độ dài vệt",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống"
    },
    options_vi: {},
    presets_vi: {
      grand_design: "Thiết kế lớn",
      flocculent: "Xoắn ốc bông",
      barred: "Thiên hà xoắn ốc có thanh",
      m51_interaction: "Tương tác M51",
      ring: "Thiên hà vòng"
    }
  },
  phyllotaxis: {
    name_vi: "Sắp Xếp Lá Góc Vàng",
    category_vi: "Hoa văn",
    desc_vi: "Các mầm mô phân sinh phát ra theo góc phân kỳ với lực kéo xoắn ốc.",
    explain_vi: "Mỗi mầm hoa mới được phát ra tại góc quay thêm α so với mầm trước, với bán kính tăng theo r_n = √(n/N) nên các mầm non nằm sát tâm và mầm già đẩy ra ngoài. Khi góc phân kỳ đúng bằng góc vàng α ≈ 137,5078°, các hạt xếp kín đĩa mà không để lại khe hở, để lộ các đường xoắn (parastichy) với số đếm là các số Fibonacci liên tiếp. Lệch khỏi góc vàng dù chỉ vài độ sẽ tạo ra các tia xoắn ốc thưa hoặc dồn cục rõ rệt, đúng như cách mô phân sinh thực vật tối ưu hóa việc đón ánh sáng. Anh hãy kéo chuột ngang trên màn hình để thay đổi góc phân kỳ liên tục, thử tăng lực kéo xoắn ốc để uốn cong mẫu, và thử preset Fibonacci 610 hay Hoa xoáy.",
    explain_en: "New primordia are emitted at a fixed divergence angle alpha while radius grows as sqrt(n/N), so younger buds stay near the center and older ones move outward. At the golden angle 137.5078 degrees the florets pack without gaps and reveal Fibonacci parastichy spirals, whereas small deviations produce sparse rays or clumps. Drag horizontally to sweep the divergence angle continuously, adjust spiral pull to warp the pattern, and try the Fibonacci 610 or Vortex Flower presets.",
    controls_vi: {
      divergence_angle: "Góc phân kỳ",
      growth_rate: "Tốc độ sinh trưởng",
      particle_count: "Số mầm",
      spiral_pull: "Lực kéo xoắn ốc",
      color_mode: "Chế độ màu",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống"
    },
    options_vi: {
      color_mode: {
        age: "Tuổi: Đồng / Lam ngọc",
        spiral: "Phổ xoắn ốc",
        mono: "Đồng mặt trời"
      }
    },
    presets_vi: {
      sunflower: "Hoa hướng dương",
      fibonacci: "Fibonacci 610",
      vortex_flower: "Hoa xoáy",
      cactus: "Xương rồng",
      alternate_spiral: "Xoắn ốc thay thế"
    }
  },
  phonon_lattice: {
    name_vi: "Mạng Phonon 2D",
    category_vi: "Thống kê",
    desc_vi: "Mạng vuông 2D gồm các khối lượng và lò xo: mode chuẩn, đường tán sắc và dao động nhiệt.",
    explain_vi: "Lưới 12×12 khối lượng nối với nhau bằng lò xo có độ cứng k được tích phân bằng thuật toán Verlet vận tốc, với phương trình m·u'' = k·Σ(u_láng_giềng − u_i) và hệ thức tán sắc ω(k) = 2√(k/m)·|sin(ka/2)| vẽ ở góc dưới bên phải. Mode âm học cho các khối lượng lân cận dao động cùng pha, còn mode quang học xen kẽ dấu ± nên các ô lân cận dao động ngược pha nhau và tần số nằm gần đỉnh nhánh tán sắc. Preset Mode khuyết tật giảm khối lượng tại ô giữa xuống 0,35 lần để tạo một mode khu trú, còn preset Dao động nhiệt cấp vận tốc ngẫu nhiên Gauss theo nhiệt độ; khi không có tắt dần, năng lượng toàn phần gần như được bảo toàn. Anh hãy nhấn chuột lên một nút mạng để truyền xung kích và xem gói sóng lan ra, hoặc đổi số sóng mode kx/ky để chọn mode chuẩn khác.",
    explain_en: "A 12x12 square lattice of masses and springs evolves under velocity Verlet with equation m u'' = k sum(u_nn - u_i) and dispersion omega(k) = 2 sqrt(k/m) |sin(ka/2)| plotted at bottom right. Acoustic modes oscillate in phase, optical modes alternate sign between neighbors, and the Defect preset lightens the central mass to localize a mode; with zero damping, total energy is nearly conserved. Click any node to inject a velocity kick and watch the wavepacket spread, or vary mode_kx and mode_ky to select different normal modes.",
    controls_vi: {
      stiffness: "Độ cứng lò xo k",
      coupling: "Hệ số liên kết",
      mass: "Khối lượng m",
      mode_kx: "Số sóng mode kx",
      mode_ky: "Số sóng mode ky",
      temperature: "Nhiệt độ",
      damping: "Độ tắt dần",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống"
    },
    options_vi: {},
    presets_vi: {
      acoustic_mode: "Mode âm học",
      optical_mode: "Mode quang học",
      wavepacket: "Gói sóng",
      defect: "Mode khuyết tật",
      thermal_vibrations: "Dao động nhiệt"
    }
  },
  precession: {
    name_vi: "Tiến Động Quỹ Đạo",
    category_vi: "Hấp dẫn",
    desc_vi: "Tiến động điểm cận nhật tương đối tính: quỹ đạo hoa thị dưới hiệu chỉnh 1/r⁴ (Sao Thủy / sao S2).",
    explain_vi: "Quỹ đạo được tích phân bằng RK4 với gia tốc Newton −GM·r/r³ cộng thêm số hạng hiệu chỉnh tương đối tính −g·GM·h²·r/r⁵ (h là mô men động lượng riêng), nên quỹ đạo elip không khép kín mà quay dần thành hình hoa thị. Mỗi lần vật đi qua điểm cận nhật (chỗ bán kính nhỏ nhất), chương trình đo độ lệch góc so với lần trước và cộng dồn thành góc tiến động, đồng thời đánh dấu các điểm cận nhật bằng vòng tròn cam. Khi đặt Độ mạnh hiệu chỉnh tương đối bằng 0 (preset Đối chứng Newton), quỹ đạo khép kín hoàn toàn và góc tiến động bằng 0, cho thấy hiệu ứng hoàn toàn đến từ hiệu chỉnh 1/r⁴. Anh hãy thử preset Sao Thủy với độ lệch tâm 0,2056, Sao S2 với độ lệch tâm 0,884, hoặc nhấn chuột để truyền xung vận tốc làm thay đổi quỹ đạo.",
    explain_en: "The orbit is integrated with RK4 under Newtonian gravity plus a relativistic 1/r^4 correction -g GM h^2 r / r^5, so the ellipse fails to close and precesses into a rosette. Each perihelion crossing is tracked to accumulate the perihelion advance angle, shown by orange markers. Setting GR Strength to zero (Newtonian Control) closes the orbit with zero advance, while clicking injects a velocity kick.",
    controls_vi: {
      gr_strength: "Độ mạnh hiệu chỉnh tương đối",
      eccentricity: "Độ lệch tâm",
      semi_major: "Bán trục lớn",
      mass: "Khối lượng trung tâm",
      time_scale: "Tốc độ thời gian",
      trail_length: "Độ dài vệt quỹ đạo",
      seed: "Hạt giống"
    },
    options_vi: {},
    presets_vi: {
      mercury: "Sao Thủy",
      s2_star: "Sao S2",
      binary_pulsar: "Pulsar đôi",
      eccentric_comet: "Sao chổi lệch tâm",
      newtonian_control: "Đối chứng Newton"
    }
  },
  double_pendulum: {
    name_vi: "Con Lắc Kép Hỗn Loạn",
    category_vi: "Cơ học",
    desc_vi: "Hai thanh cứng và hai khối lượng dao động theo phương trình Lagrange chính xác, bộc lộ nhạy cảm điều kiện đầu, lật vòng và vệt pha mờ dần.",
    explain_vi: "Con lắc kép gồm hai thanh cứng nối tiếp với hai khối lượng m1, m2, được tích phân bằng phương pháp điểm giữa 8 bước con mỗi khung hình theo đúng phương trình Lagrange nên năng lượng toàn phần gần như được bảo toàn khi không có tắt dần. Vì hệ là hỗn loạn, chỉ cần lệch góc thả ban đầu một chút là hai quỹ đạo tách xa nhau rất nhanh, khiến đầu con lắc lật vòng thất thường và vệt chuyển động màu xanh nhạt vẽ nên những hình rối rắm. Khi tăng tắt dần, con lắc tắt dần về vị trí treo thẳng đứng, còn khi giảm trọng lực về 0 thì chuyển động trở nên gần như quán tính. Anh hãy thử các preset Dao động nhỏ, Lật vòng và Gần đường phân ly để so sánh chuyển động tuần hoàn với hỗn loạn, hoặc nhấn chuột vào màn hình để truyền xung vận tốc làm đổi quỹ đạo.",
    explain_en: "Two coupled rigid rods with masses m1 and m2 follow the exact Lagrangian equations, integrated with eight midpoint substeps per frame so total energy is nearly conserved without damping. Because the system is chaotic, tiny differences in release angle grow rapidly into unpredictable flips and a tangled tip trail. Try the Small Oscillation, Full Flip, and Near Separatrix presets to contrast periodic motion with chaos, or click to kick the angular velocities.",
    controls_vi: {
      m1: "Khối lượng 1",
      m2: "Khối lượng 2",
      l1: "Chiều dài thanh 1",
      l2: "Chiều dài thanh 2",
      gravity: "Trọng lực",
      damping: "Độ tắt dần",
      theta1: "Góc thanh 1",
      theta2: "Góc thanh 2",
      trail_length: "Độ dài vệt quỹ đạo",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống"
    },
    options_vi: {},
    presets_vi: {
      chaotic: "Hỗn loạn",
      periodic_small: "Dao động nhỏ",
      flip: "Lật vòng",
      high_energy: "Năng lượng cao",
      near_separatrix: "Gần đường phân ly"
    }
  },
  bz_reaction: {
    name_vi: "Phản Ứng Belousov–Zhabotinsky",
    category_vi: "Hóa học",
    desc_vi: "Môi trường phản ứng–khuếch tán Oregonator dễ kích thích: sóng chất hoạt hóa tự xúc tác, vệt trơ và sóng xoắn ốc quay trong phản ứng Belousov–Zhabotinsky.",
    explain_vi: "Mô hình Oregonator mô tả hai trường hóa chất trên lưới 128×128 tuần hoàn: chất hoạt hóa u khuếch tán nhanh và tự xúc tác, còn chất ức chế v khuếch tán chậm hơn và hồi phục theo u − v. Vùng u bùng lên nhanh tạo thành ngọn sóng đỏ–cam lan truyền, phía sau nó v tăng cao để lại vệt trơ màu tối khiến sóng không quay ngược lại ngay, và ở chỗ đầu sóng bị đứt gãy sẽ xuất hiện các sóng xoắn ốc quay đều. Hệ số bơm f, thang thời gian ε và hằng số q quyết định độ dễ kích thích cùng chu kỳ hồi phục, nên tăng f hoặc giảm ε làm môi trường dễ tự dao động hơn. Anh hãy nhấn chuột trái lên lưới để gieo vùng hoạt hóa, nhấn chuột phải để phủ chất ức chế chặn sóng, hoặc đổi chế độ hiển thị sang riêng u hay v để tách hai trường.",
    explain_en: "The Oregonator model evolves two chemical fields on a 128x128 periodic grid: autocatalytic activator u diffuses faster while inhibitor v diffuses slower and recovers via u - v. Excited fronts spread as bright waves, leaving a dark refractory wake behind them, and broken fronts curl into rotating spiral waves. Left-click to seed activator, right-click to deposit inhibitor, and switch View Mode to isolate u or v.",
    controls_vi: {
      feed_rate: "Tốc độ bơm f",
      epsilon: "Thang thời gian ε",
      q_param: "Hằng số Oregonator q",
      diff_u: "Khuếch tán u",
      diff_v: "Khuếch tán v",
      time_scale: "Tốc độ thời gian",
      view_mode: "Chế độ hiển thị",
      seed: "Hạt giống"
    },
    options_vi: {
      view_mode: {
        both: "Cả hai trường",
        u: "Chất hoạt hóa u",
        v: "Chất ức chế v"
      }
    },
    presets_vi: {
      spiral_wave: "Sóng xoắn ốc",
      target_waves: "Sóng mục tiêu",
      turbulence: "Nhiễu loạn",
      broken_wave: "Sóng đứt gãy",
      pacemaker: "Điểm tạo nhịp"
    }
  },
  kelvin_helmholtz: {
    name_vi: "Bất Ổn Định Kelvin–Helmholtz",
    category_vi: "Chất lưu",
    desc_vi: "Lớp cắt 2D gồm các xoáy điểm rời rạc: bất ổn định Kelvin–Helmholtz cuộn tấm xoáy thành các cuộn xoáy và sáp nhập xoáy.",
    explain_vi: "Hàng trăm xoáy điểm mang lưu số dương (cam đỏ) và âm (xanh lam) xếp xen kẽ dọc một lớp cắt ngang, mỗi xoáy chuyển động theo tổng vận tốc Biot–Savart từ tất cả các xoáy còn lại với lõi được làm mịn theo độ nhớt. Ban đầu lớp xoáy được làm nhiễu điều hòa theo biên độ perturbation nên những nơi dồn cục phình lên thành các cuộn xoáy cuốn hai dòng trượt vào nhau, rồi các xoáy cùng dấu hút và nhập lại thành xoáy lớn hơn. Tăng cường độ cắt làm quá trình cuộn và trộn diễn ra nhanh, còn biên độ nhiễu loạn cao đẩy nhanh chuyển tiếp sang trạng thái rối với nhiều xoáy nhỏ đan xen. Anh hãy nhấn chuột vào màn hình để thêm một xoáy mới, đổi chế độ hiển thị giữa Độ xoáy và Hạt xoáy, hoặc thử preset Cắt kép với hai lớp cắt song song và Rối loạn để thấy chế độ rối.",
    explain_en: "Positive (orange-red) and negative (blue) point vortices alternate along a horizontal shear layer, advected by the Biot–Savart velocity of all other vortices with viscous core regularization. The sinusoidal perturbation seeds roll-up of the sheet into billows and vortex mergers, while stronger shear or higher perturbation accelerates the transition to turbulence. Click to inject an extra vortex, and try the Double Shear or Turbulent presets.",
    controls_vi: {
      vortex_count: "Số xoáy",
      shear: "Cường độ cắt",
      perturbation: "Biên độ nhiễu loạn",
      viscosity: "Độ nhớt",
      time_scale: "Tốc độ thời gian",
      view_mode: "Chế độ hiển thị",
      seed: "Hạt giống"
    },
    options_vi: {
      view_mode: {
        vorticity: "Độ xoáy",
        particles: "Hạt xoáy"
      }
    },
    presets_vi: {
      classic: "Cuộn cổ điển",
      double_shear: "Cắt kép",
      strong_shear: "Cắt mạnh",
      low_noise: "Nhiễu thấp",
      turbulent: "Rối loạn"
    }
  },
  turing: {
    name_vi: "Hoa Văn Turing (Phát Sinh Hình Thái)",
    category_vi: "Sinh học",
    desc_vi: "Phản ứng–khuếch tán Gierer–Meinhardt giữa chất hoạt hóa tầm ngắn và chất ức chế tầm xa, phá vỡ đối xứng để hình thành chấm, vân sọc và mê lộ.",
    explain_vi: "Trên lưới tuần hoàn 128×128, hai trường hóa chất a và h bắt đầu từ nhiễu nhỏ quanh 1,0 rồi tiến hóa theo mô hình Gierer–Meinhardt với nguồn tự xúc tác ρ·a²/h (có bão hòa) và độ suy giảm μ_a, μ_h. Vì chất hoạt hóa a khuếch tán chậm hơn nhiều so với chất ức chế h, các cụm a tự khuếch đại tại chỗ trong khi vùng h lân cận bị ức chế và ức chế ngược lại khoảng cách xa, nhờ đó vỡ đối xứng thành các hoa văn ổn định thay vì đồng nhất. Tham số sản xuất, suy giảm, hệ số khuếch tán và bão hòa quyết định bước sóng cùng hình dạng chấm tròn, sọc, mê lộ hay lỗ đảo ngược. Anh hãy nhấn giữ chuột trái để gieo thêm chất hoạt hóa hoặc chuột phải để bơm chất ức chế vào lưới, đồng thời đổi chế độ hiển thị sang riêng a hoặc h để quan sát tương tác của hai trường.",
    explain_en: "On a 128x128 periodic grid, Gierer–Meinhardt reaction–diffusion evolves an autocatalytic activator a and a faster-diffusing inhibitor h from tiny random perturbations around 1.0. The short-range activator and long-range inhibitor break symmetry into spots, stripes, labyrinths, and inverted holes depending on production, decay, diffusion, and saturation rates. Left-drag to paint activator, right-drag to deposit inhibitor, or isolate a and h in View Mode.",
    controls_vi: {
      feed_rate: "Tốc độ sản xuất ρ",
      decay_rate: "Tốc độ suy giảm",
      diff_a: "Khuếch tán chất hoạt hóa",
      diff_h: "Khuếch tán chất ức chế",
      saturation: "Độ bão hòa",
      time_scale: "Tốc độ thời gian",
      view_mode: "Chế độ hiển thị",
      seed: "Hạt giống"
    },
    options_vi: {
      view_mode: {
        both: "Cả hai trường",
        a: "Chất hoạt hóa a",
        h: "Chất ức chế h"
      }
    },
    presets_vi: {
      spots: "Chấm tròn",
      stripes: "Vân sọc",
      labyrinth: "Mê lộ",
      holes: "Lỗ đảo ngược",
      self_rep: "Tự nhân bản"
    }
  },
  hopfield: {
    name_vi: "Trí Nhớ Mạng Hopfield",
    category_vi: "Hệ phức hợp",
    desc_vi: "Mạng nơ-ron hồi quy Hopfield lưu mẫu chữ cái bằng trọng số Hebb và hạ năng lượng để khôi phục mẫu từ trạng thái nhiễu.",
    explain_vi: "Mạng gồm các nơ-ron pixel k×k trạng thái ±1, lưu một số mẫu chữ cái bằng trọng số Hebb w_ij = (1/N)·Σ ξ_i·ξ_j với đường chéo bằng 0, sau đó trạng thái khởi đầu bị lật ngẫu nhiên theo tỉ lệ nhiễu đầu vào. Ở mỗi bước, một nơ-ron được chọn ngẫu nhiên và cập nhật theo trường cục bộ h = Σ w_ij·s_j: khi nhiệt độ gần 0, nơ-ron quyết định dấu theo sign(h) nên mạng trượt xuống đáy năng lượng E = −½ Σ w_ij·s_i·s_j và khôi phục mẫu gốc; khi nhiệt độ cao, luật Glauber ngẫu nhiên p = 1/(1 + exp(−2h/T)) giúp mạng thoát khỏi cực tiểu giả nhưng dễ dao động nhiệt. Nếu lưu quá nhiều mẫu, các cực tiểu giao thoa (crosstalk) xuất hiện làm trạng thái hội tụ về ảnh lai hoặc trạng thái rác, thể hiện qua chỉ số độ trùng lặp (Overlap) và năng lượng. Anh hãy bấm chuột vào từng ô để lật tay một nơ-ron, hoặc thử tăng nhiễu và số mẫu lưu để so sánh preset Gợi nhớ nhiễu với Giao thoa.",
    explain_en: "A k×k spin-±1 Hopfield network stores letter patterns via zero-diagonal Hebbian weights w_ij = (1/N) sum xi_i xi_j and starts from a noisy version of a target pattern. Asynchronous updates descend the energy E = -1/2 sum w_ij s_i s_j toward stored attractors at low temperature, while higher temperature uses stochastic Glauber updates that can escape spurious minima. Click cells to flip spins and compare Noisy Recall with Crosstalk and Energy Descent.",
    controls_vi: {
      neurons: "Số nơ-ron (k×k)",
      patterns: "Số mẫu lưu",
      noise: "Nhiễu đầu vào",
      temperature: "Nhiệt độ",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống"
    },
    options_vi: {},
    presets_vi: {
      letter_A: "Gợi nhớ chữ A",
      letter_X: "Gợi nhớ chữ X",
      noisy_recall: "Gợi nhớ nhiễu",
      crosstalk: "Giao thoa mẫu",
      energy_descent: "Hạ năng lượng"
    }
  },
  rayleigh_benard: {
    name_vi: "Đối Lưu Rayleigh–Bénard",
    category_vi: "Chất lưu",
    desc_vi: "Đối lưu nhiệt Boussinesq 2D giữa bản nóng phía dưới và bản lạnh phía trên: từ dẫn nhiệt chuyển sang cuộn đối lưu và cột nhiệt khi vượt ngưỡng Rayleigh.",
    explain_vi: "Trong khoang chữ nhật 96×64 với đáy cố định nóng T = 1 và đỉnh cố định lạnh T = 0, trường nhiệt khuếch tán theo κ∇²T còn độ xoáy chịu hiệu ứng nổi tỉ lệ với số Rayleigh nhân đạo hàm ngang ∂T/∂x. Khi số Rayleigh thấp, nhiệt truyền dẫn ổn định theo chiều dọc; vượt quá ngưỡng tới hạn, nhiễu sin ban đầu bị khuếch đại thành các cuộn đối lưu xoay ngược chiều nhau, và ở số Rayleigh lớn các cột nhiệt nóng bốc lên sôi động hơn, thể hiện qua chỉ số Nusselt, tốc độ cực đại và động năng. Lưu ý trong bản mô phỏng hiện tại trường vận tốc dùng xấp xỉ từ độ xoáy và hệ số Prandtl được giữ làm tham số điều khiển bên cạnh độ nhớt ν và khuếch tán nhiệt κ. Anh hãy kéo chuột trái để thả một cột chất lỏng nóng kèm xoáy dương hoặc chuột phải để làm nguội cục bộ, đổi chế độ hiển thị sang Độ xoáy hay Tốc độ, và thử lần lượt các preset Dẫn nhiệt, Chớp đối lưu và Rối loạn.",
    explain_en: "A 2D 96x64 Boussinesq box is held hot (T = 1) at the bottom and cold (T = 0) at the top, evolving thermal diffusion kappa grad^2 T alongside buoyancy-driven vorticity proportional to Ra dT/dx. Below the critical Rayleigh number heat conducts vertically, while above it perturbations grow into counter-rotating convection rolls and rising thermal plumes tracked by Nusselt number and kinetic energy. Left-drag to inject a hot buoyant plume, right-drag to cool locally, and compare the Conduction, Onset, Rolls, Plumes, and Turbulent presets.",
    controls_vi: {
      rayleigh: "Số Rayleigh",
      prandtl: "Số Prandtl",
      buoyancy: "Độ nổi",
      viscosity: "Độ nhớt",
      diffusion: "Khuếch tán nhiệt",
      time_scale: "Tốc độ thời gian",
      view_mode: "Chế độ hiển thị",
      seed: "Hạt giống"
    },
    options_vi: {
      view_mode: {
        temp: "Nhiệt độ",
        vorticity: "Độ xoáy",
        speed: "Tốc độ"
      }
    },
    presets_vi: {
      conduction: "Dẫn nhiệt",
      onset: "Chớp đối lưu",
      rolls: "Cuộn đối lưu",
      plumes: "Cột nhiệt",
      turbulent: "Đối lưu rối"
    }
  },
  ising_3d: {
    name_vi: "Mô Hình Ising 3D",
    category_vi: "Thống kê",
    desc_vi: "Mô hình Ising trên mạng lập phương 3D cập nhật bằng Monte Carlo Metropolis: từ hóa tự phát, vách đô-men và chuyển pha sắt từ quanh Tc ≈ 4,51 J.",
    explain_vi: "Lưới lập phương 10×10×10 tuần hoàn gồm 1000 spin s_i = ±1 tương tác với 6 láng giềng gần nhất theo Hamiltonian H = −J·Σ s_i·s_j − h·Σ s_i, được vẽ xoay 3D với màu đồng cho spin hướng lên và xanh cho spin hướng xuống. Mỗi khung hình thực hiện vài lượt quét Metropolis: chọn ngẫu nhiên một ô, tính độ biến thiên năng lượng ΔE = 2s_i(J·Σ_nn s_j + h) khi lật spin và chấp nhận nếu ΔE ≤ 0 hoặc với xác suất exp(−ΔE / (k_B·T)). Ở nhiệt độ thấp hơn nhiệt độ tới hạn Tc ≈ 4,51·J, các đô-men cùng chiều chiếm ưu thế và từ hóa tự phát gần ±1; gần Tc các đám spin nhảy múa trên mọi thang đo, còn ở nhiệt độ cao mạng trở nên thuận từ với từ hóa gần 0. Anh hãy bấm chuột vào khối 3D để lật một cụm 2×2×2 spin, thử đặt từ trường ngoài khác 0 hoặc tăng số lượt quét mỗi khung hình, và so sánh preset Sắt từ, Gần điểm tới hạn, Vách đô-men cùng Quench nhiệt.",
    explain_en: "A 10x10x10 periodic cubic lattice of 1000 spins s_i = ±1 follows H = -J sum s_i s_j - h sum s_i and renders as a rotating 3D projection with copper spins up and blue spins down. Each frame runs Metropolis Monte Carlo sweeps: random sites flip with probability 1 if Delta E <= 0 or exp(-Delta E / (k_B T)) otherwise, where Delta E = 2 s_i (J sum_nn s_j + h). Below Tc ≈ 4.51 J ferromagnetic order emerges, near Tc clusters fluctuate across scales, and above it the lattice becomes paramagnetic. Click to flip a 2x2x2 spin block and try the Ferromagnetic, Critical, Paramagnetic, Domain Wall, and Quench presets.",
    controls_vi: {
      temperature: "Nhiệt độ",
      coupling: "Hằng số liên kết J",
      field: "Từ trường ngoài",
      sweeps: "Số lượt quét mỗi khung",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống"
    },
    options_vi: {},
    presets_vi: {
      ferromagnetic: "Trật tự sắt từ",
      critical: "Gần điểm tới hạn",
      paramagnetic: "Thuận từ",
      domain_wall: "Vách đô-men",
      quench: "Quench nhiệt"
    }
  }
};
