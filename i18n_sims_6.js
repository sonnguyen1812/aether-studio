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
    explain_vi: "Chương trình giải phương trình div(K ∇p) = 0 bằng lặp Gauss–Seidel với hệ số dẫn truyền điều hòa tại mặt tiếp xúc, áp suất biên trái bằng tốc độ dòng chảy và biên phải bằng 0. Từ phân bố áp suất thu được, vận tốc Darcy được tính theo v = −(K/μ)∇p, nên vùng có độ thấm cao dẫn chất lỏng nhanh còn các vùng cản gần như đứng yên và dòng chảy uốn quanh chúng. Thuốc nhuộm được bơm liên tục từ cạnh trái và kéo trôi theo trường vận tốc bằng sơ đồ bán Lagrange, để lộ các đường dòng và vùng bị bỏ trống phía sau vật cản. Anh hãy đổi chế độ xem sang Áp suất hoặc Độ thấm để thấy trường áp suất và bản đồ độ thấm, kéo chuột trái để vẽ thuốc nhuộm hoặc chuột phải để tô thêm vách chắn độ thấm thấp.",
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
    explain_vi: "Đây là chu trình khí lý tưởng bốn bước (γ = 1,4) vẽ trực tiếp trên giản đồ P–V, với công W = Q_in − Q_out và hiệu suất η = W / Q_in. Với chu trình Carnot, hiệu suất đạt giới hạn lý thuyết 1 − T_cold / T_hot; các chu trình Stirling, Otto, Diesel và Rankine dùng các đường đoạn nhiệt/đẳng tích/đẳng áp tương ứng nên cho hiệu suất thấp hơn giới hạn Carnot ở cùng nhiệt độ. Các chấm màu trong xi lanh là phân tử khí chuyển động nhanh chậm theo nhiệt độ tức thời, còn thanh màu đỏ/xanh cho biết giai đoạn nhận nhiệt hay thải nhiệt. Anh có thể kéo chuột ngang trên vùng giản đồ để tua thủ công pha của chu trình, hoặc giảm nhiệt độ nguồn lạnh và tăng tỉ số nén để xem hiệu suất thay đổi ra sao.",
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
    explain_vi: "Nguồn sáng di chuyển với vận tốc β = v/c phát ra các mặt sóng tròn lan truyền với tốc độ ánh sáng c, và mỗi mặt sóng được tô màu theo hệ số Doppler D = 1 / (γ(1 − β·cosθ)) với γ = 1/√(1 − β²). Khi β lớn, các mặt sóng bị nén sít phía trước theo hướng chuyển động (dịch xanh) và giãn xa phía sau (dịch đỏ), tạo nên chùm sáng mạnh về phía trước. Chế độ Quang sai cho thấy các tia sáng bị dồn về phía trước trong hệ phòng thí nghiệm, còn chế độ Hai đồng hồ hiển thị đồng hồ phòng thí nghiệm và đồng hồ riêng chạy chậm hơn đúng 1/γ. Anh hãy kéo chuột trên màn hình để đổi hướng và tốc độ nguồn, dùng con lăn để tăng β, và thử preset Tia phun tương đối tính với β = 0,92 để thấy mặt sóng bó sát về phía trước.",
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
    explain_vi: "Các ngôi sao chuyển động trên đường cong quay phẳng v_c = 1 sinh ra từ thế năng Φ = ln r, chịu thêm nhiễu loạn sóng xoắn ốc A·cos(m(θ − Ω_p·t) − k·ln r) quay với tốc độ mẫu Ω_p. Các nhánh xoắn ốc ở đây không phải vật chất cố định mà là sóng mật độ: sao chạy xuyên qua nhánh, chỉ bị nén lại khi đi qua rồi tiếp tục quỹ đạo của mình, nên hình xoắn ốc giữ nguyên dạng khi quay. Tham số góc nghiêng (pitch angle) quyết định độ mở của nhánh, số nhánh m quyết định số cánh, còn nhiễu loạn càng mạnh thì tương phản mật độ càng rõ; preset Thiên hà xoắn ốc có thanh và Thiên hà vòng thêm thế năng thanh trung tâm hoặc vòng, còn preset Tương tác M51 thêm một thiên hà vệ tinh. Anh hãy nhấn chuột vào vùng đĩa thiên hà để truyền xung vận tốc đẩy các sao gần đó, hoặc tăng độ dài vệt để nhìn rõ quỹ đạo từng sao.",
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
    explain_vi: "Con lắc kép gồm hai thanh cứng nối tiếp với hai khối lượng m1, m2, được tích phân bằng phương pháp điểm giữa 8 bước phụ mỗi khung hình theo đúng phương trình Lagrange nên năng lượng toàn phần gần như được bảo toàn khi không có tắt dần. Vì hệ là hỗn loạn, chỉ cần lệch góc thả ban đầu một chút là hai quỹ đạo tách xa nhau rất nhanh, khiến đầu con lắc lật vòng thất thường và vệt chuyển động màu xanh nhạt vẽ nên những hình rối rắm. Khi tăng tắt dần, con lắc tắt dần về vị trí treo thẳng đứng, còn khi giảm trọng lực về 0 thì chuyển động trở nên gần như quán tính. Anh hãy thử các preset Dao động nhỏ, Lật vòng và Gần đường phân ly để so sánh chuyển động tuần hoàn với hỗn loạn, hoặc nhấn chuột vào màn hình để truyền xung vận tốc làm đổi quỹ đạo.",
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
    explain_vi: "Mạng gồm các nơ-ron pixel k×k trạng thái ±1, lưu một số mẫu chữ cái bằng trọng số Hebb w_ij = (1/N)·Σ ξ_i·ξ_j với đường chéo bằng 0, sau đó trạng thái khởi đầu bị lật ngẫu nhiên theo tỉ lệ nhiễu đầu vào. Ở mỗi bước, một nơ-ron được chọn ngẫu nhiên và cập nhật theo trường cục bộ h = Σ w_ij·s_j: khi nhiệt độ gần 0, nơ-ron quyết định dấu theo sign(h) nên mạng trượt xuống đáy năng lượng E = −½ Σ w_ij·s_i·s_j và khôi phục mẫu gốc; khi nhiệt độ cao, luật Glauber ngẫu nhiên p = 1/(1 + exp(−2h/T)) giúp mạng thoát khỏi cực tiểu giả nhưng dễ dao động nhiệt. Nếu lưu quá nhiều mẫu, các cực tiểu giao thoa (crosstalk) xuất hiện làm trạng thái hội tụ về ảnh lai hoặc trạng thái rác, thể hiện qua chỉ số độ trùng lặp (Overlap) và năng lượng. Anh hãy bấm chuột vào từng ô để lật trạng thái một nơ-ron, hoặc thử tăng nhiễu và số mẫu lưu để so sánh preset Gợi nhớ nhiễu với Giao thoa.",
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
    explain_vi: "Trong khoang chữ nhật 96×64 với đáy cố định nóng T = 1 và đỉnh cố định lạnh T = 0, trường nhiệt khuếch tán theo κ∇²T còn độ xoáy chịu hiệu ứng nổi tỉ lệ với số Rayleigh nhân đạo hàm ngang ∂T/∂x. Khi số Rayleigh thấp, nhiệt truyền dẫn ổn định theo chiều dọc; vượt quá ngưỡng tới hạn, nhiễu sin ban đầu bị khuếch đại thành các cuộn đối lưu xoay ngược chiều nhau, và ở số Rayleigh lớn các cột nhiệt nóng bốc lên sôi động hơn, thể hiện qua chỉ số Nusselt, tốc độ cực đại và động năng. Lưu ý trường vận tốc được dựng xấp xỉ từ độ xoáy qua hàm dòng, còn số Prandtl đóng vai trò tham số điều khiển bên cạnh độ nhớt ν và khuếch tán nhiệt κ. Anh hãy kéo chuột trái để thả một cột chất lỏng nóng kèm xoáy dương hoặc chuột phải để làm nguội cục bộ, đổi chế độ hiển thị sang Độ xoáy hay Tốc độ, và thử lần lượt các preset Dẫn nhiệt, Chớp đối lưu và Rối loạn.",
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
  },
  lotka_volterra: {
    name_vi: "Mô Hình Săn Mồi–Con Mồi Lotka–Volterra",
    category_vi: "Hệ phức hợp",
    desc_vi: "Động lực học quần thể săn mồi–con mồi với quỹ đạo khép kín trên mặt phẳng pha và dao động lệch pha theo thời gian.",
    explain_vi: "Chương trình mô phỏng hệ hai quần thể với phương trình dx/dt = αx − βxy và dy/dt = δxy − γy, được tích phân bằng RK4 tám bước phụ mỗi khung hình nên quỹ đạo trong mặt phẳng pha (con mồi theo trục ngang, thú săn mồi theo trục dọc) gần như khép kín. Con mồi tăng theo cấp số mũ khi ít kẻ săn mồi, đến lượt thú săn mồi bùng nổ nhờ nguồn thức ăn dồi dào rồi lại làm con mồi suy giảm, khiến hai đường cong dao động tuần hoàn lệch pha nhau và xoay quanh điểm cân bằng (γ/δ, α/β). Thay đổi các hệ số α, β, γ, δ làm biên độ và chu kỳ dao động thay đổi rõ rệt, còn tăng hoặc giảm quần thể ban đầu sẽ đẩy quỹ đạo sang các vòng khác nhau trong mặt phẳng pha. Anh hãy nhấn chuột vào mặt phẳng pha để đặt thẳng trạng thái quần thể ban đầu, hoặc thử các preset Chu trình cổ điển, Bùng phát con mồi và Khai thác để so sánh biên độ và độ ổn định.",
    explain_en: "Two coupled populations evolve via dx/dt = alpha*x - beta*x*y and dy/dt = delta*x*y - gamma*y, integrated with eight RK4 substeps per frame so the phase-space trajectory traces closed copper loops around the fixed point (gamma/delta, alpha/beta). Predator peaks lag prey peaks, and changing alpha, beta, gamma, or delta reshapes amplitude and period while the initial populations pick the orbit. Click on the phase plane to set new initial populations, and compare the Classic Cycles, Stable Equilibrium, Damped Spiral, Prey Outbreak, and Harvesting presets.",
    controls_vi: {
      alpha: "Tốc độ tăng con mồi α",
      beta: "Tốc độ săn mồi β",
      gamma: "Tốc độ chết thú săn mồi γ",
      delta: "Tốc độ tăng thú săn mồi δ",
      prey0: "Số con mồi ban đầu",
      pred0: "Số thú săn mồi ban đầu",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống"
    },
    options_vi: {},
    presets_vi: {
      classic: "Chu trình cổ điển",
      stable: "Cân bằng ổn định",
      damped: "Xoắn ốc tắt dần",
      outbreak: "Bùng phát con mồi",
      harvest: "Khai thác"
    }
  },
  chua_circuit: {
    name_vi: "Mạch Chua",
    category_vi: "Hỗn loạn",
    desc_vi: "Mạch hỗn loạn tự trị với điốt Chua phi tuyến từng đoạn tạo hấp dẫn hai cuộn xoáy (double scroll) trong không gian pha 3D.",
    explain_vi: "Hệ ba phương trình vi phân x' = α(y − x − f(x)), y' = x − y + z, z' = −βy được tích phân bằng RK4 mười hai bước phụ mỗi khung hình, trong đó f(x) = m1·x + ½(m0 − m1)(|x + 1| − |x − 1|) mô tả điốt Chua phi tuyến từng đoạn. Chuyển động trong không gian pha xoắn quanh hai điểm cân bằng bất ổn định ở hai phía trái và phải, thỉnh thoảng nhảy qua lại giữa hai cuộn xoáy tạo nên hấp dẫn kỳ dị có vệt màu đồng tự quay chậm trên màn hình. Các tham số α, β và hai độ dốc m0, m1 quyết định hình dạng hấp dẫn: tăng mức khuếch đại hoặc đổi độ dốc có thể chuyển từ hai cuộn xoáy sang một cuộn, quỹ đạo tuần hoàn hoặc phễu hỗn loạn. Anh hãy nhấn chuột vào màn hình để cộng thêm nhiễu nhỏ vào tọa độ (x, z), tăng độ dài vệt để thấy rõ cấu trúc hấp dẫn hơn, hoặc thử lần lượt các preset Hai cuộn xoáy, Một cuộn xoáy, Quỹ đạo tuần hoàn, Phễu và Hỗn loạn thay thế.",
    explain_en: "Three coupled ODEs x' = alpha(y - x - f(x)), y' = x - y + z, z' = -beta*y with the piecewise-linear Chua diode f(x) = m1*x + 0.5*(m0 - m1)*(|x + 1| - |x - 1|) are integrated by 12 RK4 substeps per frame and projected in slowly rotating 3D. The trajectory orbits two unstable lobes and jumps unpredictably between them to form the copper double-scroll attractor, controlled by alpha, beta, m0, and m1. Click to perturb (x, z), adjust trail length, and compare the Double Scroll, Single Scroll, Periodic Orbit, Funnel, and Alternate Chaos presets.",
    controls_vi: {
      alpha: "Tham số α",
      beta: "Tham số β",
      m0: "Độ dốc m0 của điốt Chua",
      m1: "Độ dốc m1 của điốt Chua",
      time_scale: "Tốc độ thời gian",
      trail_length: "Độ dài vệt quỹ đạo",
      seed: "Hạt giống"
    },
    options_vi: {},
    presets_vi: {
      double_scroll: "Hai cuộn xoáy",
      single_scroll: "Một cuộn xoáy",
      periodic: "Quỹ đạo tuần hoàn",
      funnel: "Phễu hấp dẫn",
      chaos_2: "Hỗn loạn thay thế"
    }
  },
  coupled_pendulums: {
    name_vi: "Chuỗi Con Lắc Liên Kết",
    category_vi: "Cơ học",
    desc_vi: "Dãy con lắc nối với nhau bằng lò xo yếu: mode chuẩn, truyền năng lượng dạng phách và gói sóng tán sắc dọc theo mạng.",
    explain_vi: "Chuỗi gồm từ 8 đến 48 con lắc treo trên cùng một thanh ngang và liên kết với nhau bằng lò xo yếu theo phương trình θ_i'' = −g·sin θ_i + κ(θ_{i+1} − 2θ_i + θ_{i−1}) − γ·θ_i', tích phân bốn bước phụ mỗi khung hình. Các quả cầu màu đồng nối với nhau bằng đường màu xanh lam, bán kính quả cầu phình to theo tốc độ góc tức thời để anh thấy rõ chỗ đang dao động mạnh nhất. Ở mode cơ bản cả chuỗi dao động cùng pha với biên độ hình sin, mode bậc hai xen kẽ hai bụng sóng ngược pha, còn mode phách bắt đầu với nửa trái lệch góc còn nửa phải đứng yên rồi năng lượng chuyển qua lại tuần hoàn giữa hai nửa chuỗi. Anh hãy bấm chuột vào từng vị trí trên chuỗi để truyền thêm xung vận tốc cho con lắc đó, thay đổi độ liên kết κ hoặc tắt dần γ, và thử các preset Mode cơ bản, Mode bậc hai, Phách năng lượng, Gói sóng khu trú cùng Pha ngẫu nhiên.",
    explain_en: "A chain of 8 to 48 pendulums coupled by weak springs follows theta_i'' = -g sin(theta_i) + kappa(theta_{i-1} - 2 theta_i + theta_{i+1}) - gamma theta_i' with four substeps per frame, drawn as copper bobs linked by a cyan line whose size scales with angular speed. Sinusoidal fundamental and second normal modes stay standing, while the beat mode starts with the left half deflected and sloshes energy periodically across the chain, and the localized mode sends a dispersive wavepacket outward. Click any pendulum to add a velocity kick, adjust coupling or damping, and compare the Fundamental, Second, Beat, Localized, and Random presets.",
    controls_vi: {
      count: "Số con lắc",
      coupling: "Độ liên kết κ",
      gravity: "Trọng lực g",
      damping: "Độ tắt dần γ",
      amplitude: "Biên độ ban đầu",
      initial_mode: "Mode ban đầu",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống"
    },
    options_vi: {
      initial_mode: {
        fundamental: "Mode cơ bản",
        second: "Mode bậc hai",
        beat: "Phách",
        localized: "Gói sóng khu trú",
        random: "Ngẫu nhiên"
      }
    },
    presets_vi: {
      fundamental: "Mode cơ bản",
      second: "Mode bậc hai",
      beat: "Phách năng lượng",
      localized: "Gói sóng khu trú",
      random: "Pha ngẫu nhiên"
    }
  },
  izhikevich_network: {
    name_vi: "Mạng Nơ-ron Tăng Vọt Izhikevich",
    category_vi: "Thần kinh học",
    desc_vi: "Mạng 100 nơ-ron Izhikevich với synapse hưng phấn/ức chế: điện thế màng, pháo hiệu tăng vọt và nhịp đồng bộ tập thể.",
    explain_vi: "Mạng lưới 100 nơ-ron xếp thành lưới 10×10 tiến hóa theo mô hình Izhikevich hai biến v' = 0,04v² + 5v + 140 − u + I(t) và u' = a(bv − u); mỗi khi v chạm 30 mV, nơ-ron phát xung rồi đặt lại v = c và tăng u thêm d. Nơ-ron hưng phấn tô màu cam đồng và nơ-ron ức chế tô màu xanh lam, còn lúc phát xung sẽ lóe sáng vàng nhạt; mỗi xung gửi tín hiệu cộng hoặc trừ tỉ lệ với độ liên kết synapse tới toàn bộ nơ-ron còn lại. Dòng kích thích ngoài và nhiễu quyết định mức phát xung nền, còn tỉ lệ hưng phấn/ức chế và độ liên kết điều khiển sự chuyển đổi giữa nhịp đồng bộ từng đợt và hoạt động bất đồng bộ, thể hiện qua Tốc độ phát xung và Chỉ số đồng bộ. Anh hãy nhấn chuột vào một ô nơ-ron để kích thích trực tiếp làm nó phát xung ngay lập tức, thử tăng độ liên kết và giảm nhiễu để thấy cả mạng đồng bộ hơn, hoặc so sánh các preset Phát xung đều, Bùng nổ đồng bộ, Bất đồng bộ, Ríu rít và Phát xung nhanh.",
    explain_en: "A 10x10 network of 100 Izhikevich neurons evolves under v' = 0.04 v^2 + 5v + 140 - u + I(t) and u' = a(bv - u), resetting to v = c and u += d whenever v reaches 30 mV. Excitatory neurons appear warm copper and inhibitory neurons cool blue, flashing pale yellow on a spike while broadcasting excitatory or inhibitory coupling kicks to all other cells. Click any cell to force an immediate spike, vary input current, noise, coupling, or excitatory ratio, and compare the Tonic Spiking, Synchronized Burst, Asynchronous, Chattering, and Fast Spiking presets.",
    controls_vi: {
      excitatory_ratio: "Tỉ lệ nơ-ron hưng phấn",
      input_current: "Dòng kích thích đầu vào",
      noise: "Nhiễu",
      coupling: "Độ liên kết synapse",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống"
    },
    options_vi: {},
    presets_vi: {
      tonic_spiking: "Phát xung đều",
      synchronized_burst: "Bùng nổ đồng bộ",
      asynchronous: "Bất đồng bộ",
      chattering: "Ríu rít",
      fast_spiking: "Phát xung nhanh"
    }
  },
  three_body: {
    name_vi: "Bài Toán Ba Vật Thể",
    category_vi: "Hấp dẫn",
    desc_vi: "Ba khối điểm hút nhau theo định luật vạn vật hấp dẫn: quỹ đạo hình số tám tuần hoàn, cấu hình tam giác Lagrange và tán xạ hỗn loạn khi gặp nhau gần.",
    explain_vi: "Ba vật điểm khối lượng m1, m2, m3 tương tác đôi một bằng lực hấp dẫn Newton với gia tốc r_i'' = G·Σ m_j(r_j − r_i)/(|r_j − r_i|² + ε²)^{3/2}, được tích phân tám bước phụ mỗi khung hình để vẽ vệt quỹ đạo ba màu. Vì hệ ba vật thể không có nghiệm giải tích tổng quát, chỉ một số điều kiện đầu đặc biệt mới cho quỹ đạo tuần hoàn khép kín như vũ đạo hình số tám hay tam giác đều Lagrange quay đều, trong khi hầu hết điều kiện khác dẫn tới chuyển động hỗn loạn, va chạm gần hoặc phóng văng một vật ra xa. Tham số làm mềm ε ngăn lực phân kỳ khi hai vật tiến sát nhau, còn chỉ số Năng lượng chuẩn hóa theo năng lượng ban đầu giúp theo dõi độ bảo toàn năng lượng và độ dài vệt điều khiển độ rõ của quỹ đạo. Anh hãy nhấn chuột lên màn hình để truyền xung vận tốc cho vật thứ nhất, rồi so sánh preset Hình số tám, Tam giác Lagrange với bài toán Pythagoras 3–4–5 để thấy trật tự tuần hoàn chuyển thành tán xạ hỗn loạn.",
    explain_en: "Three point masses interact pairwise through softened Newtonian gravity, integrated with eight substeps per frame while color-coded trails trace their 2D orbits. The Figure-Eight Choreography and Lagrange Triangle are special periodic solutions, whereas generic configurations like Chaotic Scattering, Hierarchical Binary, and the Pythagorean 3-4-5 problem exhibit sensitive dependence and close encounters. Click to kick body 1, adjust softening or trail length, and watch the normalized Energy metric track numerical conservation.",
    controls_vi: {
      g: "Hằng số hấp dẫn G",
      m1: "Khối lượng 1",
      m2: "Khối lượng 2",
      m3: "Khối lượng 3",
      softening: "Tham số làm mềm ε",
      time_scale: "Tốc độ thời gian",
      trail_length: "Độ dài vệt quỹ đạo",
      seed: "Hạt giống"
    },
    options_vi: {},
    presets_vi: {
      figure_eight: "Vũ đạo hình số tám",
      lagrange: "Tam giác Lagrange",
      chaotic: "Tán xạ hỗn loạn",
      hierarchical: "Hệ đôi phân cấp",
      burrau: "Bài toán Pythagoras"
    }
  },
  fitzhugh_nagumo: {
    name_vi: "Môi Trường Kích Thích FitzHugh–Nagumo",
    category_vi: "Thần kinh học",
    desc_vi: "Mô hình nơ-ron hai biến FitzHugh–Nagumo trên mô mô 2D: xung điện thế hoạt động lan truyền, vệt trơ và sóng xoắn ốc tự quay.",
    explain_vi: "Trên lưới mô phỏng 2D tuần hoàn 96×96, điện thế màng v tiến hóa theo ∂v/∂t = v − v³/3 − w + D∇²v + I còn biến hồi phục chậm w tuân theo ∂w/∂t = ε(v + β − γw). Khi vượt ngưỡng kích thích, màng bùng lên thành ngọn xung điện thế hoạt động lan truyền với tốc độ phụ thuộc hệ số khuếch tán D, trong khi w tăng theo sau để lại vệt trơ khiến vùng vừa kích thích tạm thời không thể phát lại và làm đầu sóng bị đứt gãy cuộn thành sóng xoắn ốc quay đều. Dòng kích thích I quyết định môi trường đứng yên hay tự dao động tuần hoàn (preset Dao động tuần hoàn thêm kích thích hình sin), còn ε điều khiển tốc độ hồi phục và β, γ điều chỉnh ngưỡng kích hoạt cùng cân bằng nghỉ. Anh hãy nhấn hoặc kéo chuột trái để gieo xung kích thích v = 1,5 và chuột phải để phủ trạng thái hồi phục w = 1,5 chặn sóng, đồng thời đổi chế độ hiển thị giữa Màng v, Hồi phục w và Cả hai để quan sát chuyển động sóng trong các preset Xung lan truyền, Sóng xoắn ốc và Suy giảm.",
    explain_en: "The 96x96 periodic excitable tissue integrates the two-variable FitzHugh-Nagumo equations dv/dt = v - v^3/3 - w + D grad^2 v + I and dw/dt = epsilon (v + beta - gamma w). Suprathreshold excitation launches traveling action potentials whose slow recovery tail w creates a refractory wake and allows broken fronts to curl into rotating spiral waves. Left-click or drag to inject excitation (v = 1.5), right-click to deposit recovery (w = 1.5), switch View Mode between Membrane v, Recovery w, and Both, and compare the Traveling Action Potential, Spiral Wave, Periodic Oscillation, Quiescent, and Depressed presets.",
    controls_vi: {
      stimulus: "Dòng kích thích I",
      epsilon: "Tốc độ hồi phục ε",
      beta: "Ngưỡng kích thích β",
      gamma: "Hệ số hồi phục γ",
      diffusion: "Hệ số khuếch tán D",
      time_scale: "Tốc độ thời gian",
      view_mode: "Chế độ hiển thị",
      seed: "Hạt giống"
    },
    options_vi: {
      view_mode: {
        v: "Điện thế màng v",
        w: "Biến hồi phục w",
        both: "Cả hai trường"
      }
    },
    presets_vi: {
      traveling_pulse: "Xung điện thế lan truyền",
      spiral_wave: "Sóng xoắn ốc",
      periodic: "Dao động tuần hoàn",
      quiescent: "Trạng thái nghỉ",
      depressed: "Suy giảm / Vệt trơ"
    }
  },
  mandelbulb: {
    name_vi: "Phân Dạng Mandelbulb 3D",
    category_vi: "Phân dạng",
    desc_vi: "Mandelbulb 3D dò tia bằng ước lượng khoảng cách: lặp tọa độ cầu z ← z^p + c với ánh sáng bóng và tô màu bẫy quỹ đạo.",
    explain_vi: "Mandelbulb là phiên bản ba chiều của tập Mandelbrot, thu được bằng cách lặp z ← z^p + c trong tọa độ cầu (bán kính r, góc θ và φ) với bậc lũy thừa p thường đặt bằng 8 để sinh ra bề mặt gồ ghề tự đồng dạng giàu chi tiết. Thuật toán dò tia dùng ước lượng khoảng cách DE = ½·|z|·ln|z| / |dz| để bước an toàn dọc theo tia nhìn mà không xuyên qua bề mặt fractal, đồng thời tính pháp tuyến từ gradient của hàm khoảng cách để chiếu sáng theo góc nguồn sáng. Tham số lũy thừa p thay đổi đối xứng và hình dạng khối cầu (như p = 3 cho Cubic Bulb), số vòng lặp điều khiển lượng chi tiết nhỏ, còn chế độ hiển thị cho phép xem bề mặt tô bóng, màu bẫy quỹ đạo hoặc độ sâu vòng lặp. Anh hãy kéo chuột ngang trên màn hình để xoay góc nhìn thủ công hoặc tăng tốc độ quay, điều chỉnh góc sáng và mức thu phóng, rồi thử các preset Mandelbulb cổ điển, Cubic Bulb, Chi tiết cao, Thu phóng cận cảnh và Vệ tinh để khám phá các thang tự đồng dạng khác nhau.",
    explain_en: "The Mandelbulb is a 3D analogue of the Mandelbrot set generated by iterating z <- z^p + c in spherical coordinates (radius, polar, and azimuthal angles) and raymarching the resulting surface with the distance estimator DE = 0.5 * |z| ln|z| / |dz|. Varying power, iterations, zoom, and light angle reshapes the lobes and surface relief, while View Mode switches between Shaded, Orbit Trap, and Iteration Depth rendering. Drag horizontally to turn the bulb, adjust rotation speed or zoom, and compare the Classic Mandelbulb, Cubic Bulb, High Detail, Close-Up Zoom, and Satellite Bulb presets.",
    controls_vi: {
      power: "Bậc lũy thừa p",
      iterations: "Số vòng lặp",
      zoom: "Mức thu phóng",
      rotation_speed: "Tốc độ quay",
      light_angle: "Góc nguồn sáng",
      time_scale: "Tốc độ thời gian",
      view_mode: "Chế độ hiển thị",
      seed: "Hạt giống"
    },
    options_vi: {
      view_mode: {
        shaded: "Tô bóng bề mặt",
        orbit: "Bẫy quỹ đạo",
        depth: "Độ sâu vòng lặp"
      }
    },
    presets_vi: {
      classic: "Mandelbulb cổ điển",
      power3: "Khối cầu bậc ba",
      detail: "Chi tiết cao",
      zoom: "Thu phóng cận cảnh",
      satellite: "Quả cầu vệ tinh"
    }
  },
  rossler_attractor: {
    name_vi: "Hấp Dẫn Rössler",
    category_vi: "Hỗn loạn",
    desc_vi: "Hệ Rössler ba chiều: động lực học giãn–gập quanh một tiêu điểm bất ổn định duy nhất tạo nên hấp dẫn hỗn loạn dạng dải băng.",
    explain_vi: "Hệ Rössler gồm ba phương trình vi phân x' = −y − z, y' = x + a·y, z' = b + z(x − c) được tích phân bằng RK4 mười hai bước phụ mỗi khung hình, xuất phát gần gốc tọa độ và được chiếu xoay chậm trong không gian 3D với vệt màu đồng. Khi tham số c đủ lớn, tiêu điểm xoắn ốc bất ổn định quanh gốc làm quỹ đạo giãn ra trong mặt phẳng (x, y) rồi bị số hạng phi tuyến z(x − c) gập ngược lại, tạo thành hấp dẫn dải băng uốn lượn đặc trưng. Tham số a điều khiển độ xoắn quanh trục z, b quyết định độ cao của nếp gập, còn thay đổi c làm dải hấp dẫn mở rộng hoặc thu hẹp và có thể chuyển qua các chế độ gần tuần hoàn như Tăng chu kỳ hay Dải Möbius. Chỉ số z tức thời được theo dõi cùng tọa độ x, y, z và số bước tích phân. Anh hãy nhấn chuột vào màn hình để cộng thêm nhiễu vào x và z làm đổi quỹ đạo, tăng độ dài vệt để thấy rõ cấu trúc dải, hoặc thử lần lượt các preset Cổ điển, Tăng chu kỳ, Phễu hỗn loạn, Dải Möbius và Hỗn loạn thưa.",
    explain_en: "Three coupled ODEs x' = -y - z, y' = x + a*y, z' = b + z(x - c) are integrated by 12 RK4 substeps per frame and projected in slowly rotating 3D with a copper trail. For large c the unstable spiral around the origin stretches trajectories in the (x, y) plane and folds them via z(x - c) into a band-like chaotic attractor, while a sets the spiral winding and b sets the fold height. Click to perturb (x, z), adjust trail length, and compare the Classic, Period Doubling, Funnel Chaos, Möbius Band, and Sparse Chaos presets.",
    controls_vi: {
      a: "Tham số a",
      b: "Tham số b",
      c: "Tham số c",
      time_scale: "Tốc độ thời gian",
      trail_length: "Độ dài vệt quỹ đạo",
      seed: "Hạt giống"
    },
    options_vi: {},
    presets_vi: {
      classic: "Rössler cổ điển",
      period_doubling: "Tăng chu kỳ",
      funnel: "Phễu hỗn loạn",
      "möbius": "Dải Möbius",
      sparse: "Hỗn loạn thưa"
    }
  },
  rayleigh_taylor: {
    name_vi: "Bất Ổn Định Rayleigh–Taylor",
    category_vi: "Chất lưu",
    desc_vi: "Chất lưu nặng nằm trên chất lưu nhẹ trong trọng trường: mặt phân cách nhiễu loạn cuộn thành bong bóng nhẹ bốc lên và mũi nặng rơi xuống, hòa trộn dần hai chất lưu.",
    explain_vi: "Trên lưới tuần hoàn 96×64, chất lưu nặng (ρ = 1) nằm phía trên chất lưu nhẹ (ρ = 0) với mặt phân cách ban đầu uốn dạng cosin theo biên độ nhiễu loạn, còn độ xoáy tiến hóa theo ∂ω/∂t + u·∇ω = ν∇²ω − g·A·∂ρ/∂x và mật độ khuếch tán theo κ∇²ρ. Số Atwood A đo độ chênh mật độ tương đối giữa hai lớp: A càng lớn thì lực nổi kéo bong bóng nhẹ lên và mũi nặng rơi xuống càng nhanh, làm bong bóng loe rộng thành hình nấm rồi cuộn xoáy ở rìa. Tăng độ nhớt ν hoặc khuếch tán κ làm mờ vùng trộn và làm chậm bất ổn định, còn nhiễu loạn nhiều mode tách mặt phân cách thành nhiều ngón tay xen kẽ thay vì một bong bóng đơn. Chỉ số Tỉ lệ hòa trộn (Mixing Fraction) đo phần diện tích có mật độ nằm trong khoảng chuyển tiếp 0,2–0,8 để theo dõi mức trộn của hai chất lưu. Anh hãy đổi chế độ hiển thị giữa Mật độ, Độ xoáy và Tốc độ, nhấn chuột lên lưới để đảo mật độ và cộng thêm xoáy trong một vùng 5×5, hoặc thử các preset Bong bóng hình nấm đơn mode, Nhiều ngón tay đa mode, Bong bóng và Mũi nhọn, Trọng lực yếu cùng Trộn rối loạn.",
    explain_en: "A 96x64 periodic box holds heavy fluid (rho = 1) above light fluid (rho = 0) with a sinusoidal interface perturbed by the Perturbation amplitude, evolving vorticity via dw/dt + u grad w = nu grad^2 w - g A drho/dx and diffusing density by kappa grad^2 rho. The Atwood number A controls the density contrast: larger A accelerates rising light bubbles and falling heavy spikes, which roll up into mushroom heads and vortices. Viscosity and diffusion damp the mixing, while multi-mode perturbations break the interface into many fingers. Switch View Mode between Density, Vorticity, and Speed, click the field to flip a 5x5 patch and inject vorticity, and compare the Single-Mode Mushroom, Multi-Mode Fingers, Bubble & Spike, Weak Gravity, and Turbulent Mixing presets.",
    controls_vi: {
      atwood: "Số Atwood",
      gravity: "Trọng lực",
      viscosity: "Độ nhớt",
      diffusion: "Khuếch tán",
      perturbation: "Biên độ nhiễu loạn",
      time_scale: "Tốc độ thời gian",
      view_mode: "Chế độ hiển thị",
      seed: "Hạt giống"
    },
    options_vi: {
      view_mode: {
        density: "Mật độ",
        vorticity: "Độ xoáy",
        speed: "Tốc độ"
      }
    },
    presets_vi: {
      single_mode: "Bong bóng hình nấm đơn mode",
      multi_mode: "Nhiều ngón tay đa mode",
      bubble_spike: "Bong bóng và Mũi nhọn",
      weak_gravity: "Trọng lực yếu",
      turbulent: "Trộn rối loạn"
    }
  },
  maxwell_2d: {
    name_vi: "Maxwell FDTD 2D",
    category_vi: "Điện từ học",
    desc_vi: "Bộ giải Maxwell miền thời gian hữu hạn 2D (TMz): sóng phẳng tán xạ qua khe, thấu kính và khoang cộng hưởng, tạo nên giao thoa và mode dẫn sóng.",
    explain_vi: "Lưới 128×96 giải hệ phương trình Maxwell TMz với ba trường Ez, Hx, Hy theo sơ đồ sai phân hữu hạn miền thời gian (FDTD), trong đó các thành phần từ trường cập nhật từ gradient của Ez còn điện trường Ez cập nhật từ curl của từ trường chia cho hằng số điện môi ε. Nguồn đặt tại vị trí (source_x, giữa chiều cao lưới) phát sóng liên tục hình sin hoặc xung Gauss điều biên ở chế độ tương ứng, còn lớp đệm tắt dần ở sát biên giúp hấp thụ sóng đi ra ngoài. Tùy theo preset, một vách chắn điện môi cao (ε = 20) được dựng tại x ≈ 0,55W với hai khe giao thoa, thành ống dẫn sóng, khoang cộng hưởng có khe giữa hoặc không có vật cản, làm sóng bị nhiễu xạ, khúc xạ và cộng hưởng rõ rệt. Anh hãy đổi chế độ hiển thị giữa Ez, Hy và Mật độ năng lượng, nhấn hoặc kéo chuột trái để phát xung điện trường Ez = 2,0 còn chuột phải để tô thêm vật cản có độ điện môi ε_obs, hoặc thử các preset Giao thoa hai khe, Thấu kính điện môi và Khoang cộng hưởng.",
    explain_en: "A 128x96 TMz grid integrates Maxwell's equations in time domain for Ez, Hx, and Hy, updating magnetic fields from spatial gradients of Ez and Ez from the curl of H divided by local permittivity. A source at (source_x, center) launches either a continuous sine wave or a Gaussian-modulated pulse, while damping layers near the borders absorb outgoing waves. Presets place a high-permittivity barrier (epsilon = 20) around x = 0.55W with double slits, waveguide walls, a resonant cavity aperture, or no barrier, producing interference, refraction, and guided modes. Switch View Mode among Ez, Hy, and Energy Density, left-click or drag to inject an Ez pulse, right-click to paint obstacles with epsilon_obs, and compare the Double Slit Interference, Dielectric Lens, Waveguide, Scattering, and Resonant Cavity presets.",
    controls_vi: {
      frequency: "Tần số nguồn",
      epsilon_bg: "Hằng số điện môi nền εr",
      epsilon_obs: "Hằng số điện môi vật cản εr",
      source_x: "Vị trí nguồn X",
      time_scale: "Tốc độ thời gian",
      source_mode: "Chế độ nguồn",
      view_mode: "Chế độ hiển thị",
      seed: "Hạt giống"
    },
    options_vi: {
      source_mode: {
        cw: "Sóng liên tục",
        pulse: "Xung Gauss"
      },
      view_mode: {
        ez: "Điện trường Ez",
        hy: "Từ trường Hy",
        energy: "Mật độ năng lượng"
      }
    },
    presets_vi: {
      double_slit: "Giao thoa hai khe",
      lens: "Thấu kính điện môi",
      waveguide: "Ống dẫn sóng",
      scattering: "Tán xạ",
      cavity: "Khoang cộng hưởng"
    }
  },
  orbital_resonance: {
    name_vi: "Cộng Hưởng Quỹ Đạo (Bài Toán Ba Vật Thể Hạn Chế)",
    category_vi: "Hấp dẫn",
    desc_vi: "Vành đai tiểu hành tinh dưới lực hấp dẫn của Mặt Trời và một hành tinh kiểu Mộc Tinh: cộng hưởng chuyển động trung bình tạo các lỗ hổng Kirkwood, giam giữ Trojan tại L4/L5 và làm tán xạ quỹ đạo hỗn loạn.",
    explain_vi: "Mặt Trời nằm cố định tại tâm còn một hành tinh khối lượng nhỏ chuyển động tròn đều với bán kính planet_radius, trong khi hàng trăm tiểu hành tinh chịu lực hấp dẫn Mặt Trời cộng thêm số hạng nhiễu loạn trực tiếp và gián tiếp từ hành tinh được tích phân bằng sơ đồ kick-drift bốn bước phụ mỗi khung hình. Tại các tỉ số cộng hưởng chuyển động trung bình (như 2:1, 3:1 hoặc 3:2 giữa chu kỳ hành tinh và tiểu hành tinh), nhiễu loạn hành tinh cộng dồn theo chu kỳ làm quỹ đạo tiểu hành tinh bị kích thích mạnh và quét sạch thành các lỗ hổng Kirkwood, trong khi các tiểu hành tinh ở gần góc 60° phía trước hành tinh có thể ổn định thành đám mây Trojan tại điểm L4. Mỗi preset phân bố bán kính và góc ban đầu khác nhau cho đám tiểu hành tinh, từ vành đai Kirkwood, đám mây Trojan, nhóm Plutino cộng hưởng 3:2, vành đai trong đến đĩa tán xạ rộng, còn chỉ số Resonant Fraction đo phần trăm tiểu hành tinh đang nằm gần các tỉ số cộng hưởng. Anh hãy nhấn chuột lên màn hình để đặt bán kính quỹ đạo hành tinh theo khoảng cách từ tâm rồi khởi động lại hệ, tăng khối lượng hành tinh để thấy lỗ hổng cộng hưởng mở rộng, và điều chỉnh độ dài vệt để theo dõi quỹ đạo tiểu hành tinh.",
    explain_en: "A central Sun and a planet of mass planet_mass orbiting circularly at planet_radius govern hundreds of asteroids under solar gravity plus direct and indirect planetary perturbations, integrated with four kick-drift substeps per frame. Near mean-motion resonances (such as 2:1, 3:1, and 3:2 period ratios), repeated planetary kicks pump eccentricities and carve empty Kirkwood gaps, while bodies near the 60-degree L4 point remain trapped as Trojan clouds. Presets vary the initial radial and angular distribution from Kirkwood Gaps and Trojan Clouds to Plutinos (3:2), Inner Belt, and Scattered Disk, with the Resonant Fraction metric tracking the share near key resonance ratios. Click on the canvas to move the planet's orbit radius and reset the belt, adjust planet mass to widen the gaps, and tune trail length to inspect orbital motion.",
    controls_vi: {
      asteroids: "Số tiểu hành tinh",
      planet_mass: "Khối lượng hành tinh",
      planet_radius: "Bán kính quỹ đạo hành tinh",
      eccentricity: "Độ phân tán tiểu hành tinh",
      time_scale: "Tốc độ thời gian",
      trail_length: "Độ dài vệt quỹ đạo",
      seed: "Hạt giống"
    },
    options_vi: {},
    presets_vi: {
      kirkwood: "Lỗ hổng Kirkwood",
      trojan: "Đám mây Trojan",
      plutinos: "Plutino (cộng hưởng 3:2)",
      inner_belt: "Vành đai trong",
      scattered: "Đĩa tán xạ"
    }
  },
  fpu_chain: {
    name_vi: "Chuỗi Phi Tuyến FPU",
    category_vi: "Cơ học",
    desc_vi: "Mạng Fermi–Pasta–Ulam–Tsingou gồm 128 khối lượng với lò xo phi tuyến bậc hai và bậc bốn: năng lượng bơm vào một mode lan tỏa rồi gần như hồi phục về ban đầu (hồi phục Fermi).",
    explain_vi: "Chuỗi gồm 128 khối lượng nối với nhau bằng lò xo phi tuyến với hai đầu cố định, được tích phân bằng thuật toán Verlet vận tốc nhiều bước phụ mỗi khung hình theo phương trình q̈ᵢ = (qᵢ₊₁ − 2qᵢ + qᵢ₋₁) + α[(qᵢ₊₁−qᵢ)² − (qᵢ−qᵢ₋₁)²] + β[(qᵢ₊₁−qᵢ)³ − (qᵢ−qᵢ₋₁)³]. Khi thí nghiệm ban đầu tưởng hệ phi tuyến sẽ nhiệt hóa nhanh, Fermi–Pasta–Ulam–Tsingou lại phát hiện năng lượng từ mode sin ban đầu phân tán sang các mode khác rồi gần như quay trở lại mode gốc sau một chu kỳ hồi phục, thể hiện qua chỉ số Recurrence tiến gần 1. Số hạng bậc hai α mô tả bất đối xứng lò xo còn số hạng bậc bốn β mô tả độ cứng phi tuyến đối xứng, trong khi tắt dần làm tiêu hao năng lượng và thanh dưới cùng hiển thị tỉ lệ động năng (cam) và thế năng (xanh). Anh hãy nhấn chuột lên màn hình để truyền xung vận tốc vào một cụm khối lượng, đổi chế độ hiển thị giữa Chuyển vị, Vận tốc và Mật độ năng lượng, hoặc thử các preset Chuỗi Alpha, Chuỗi Beta, Gói sóng khu trú, Bể nhiệt hóa và Hồi phục Fermi để so sánh mức lan tỏa và hồi phục năng lượng.",
    explain_en: "A fixed-end chain of 128 masses follows q_i'' = (q_{i+1} - 2q_i + q_{i-1}) + alpha[(q_{i+1}-q_i)^2 - (q_i-q_{i-1})^2] + beta[(q_{i+1}-q_i)^3 - (q_i-q_{i-1})^3], integrated with velocity Verlet substeps. Energy injected into a single sine mode disperses into other normal modes and, for weak nonlinearity, nearly returns to the initial state (Fermi's recurrence), tracked by the Recurrence overlap metric and the bottom kinetic/potential energy bar. Alpha and beta control quadratic and quartic nonlinearities, damping dissipates energy, and View Mode switches between Displacement, Velocity, and Energy Density. Click anywhere on the chain to inject a velocity kick and compare the Alpha FPU, Beta FPU, Localized Wavepacket, Thermalized Bath, and Fermi Recurrence presets.",
    controls_vi: {
      alpha: "Độ phi tuyến bậc hai α",
      beta: "Độ phi tuyến bậc bốn β",
      damping: "Độ tắt dần",
      time_scale: "Tốc độ thời gian",
      view_mode: "Chế độ hiển thị",
      seed: "Hạt giống"
    },
    options_vi: {
      view_mode: {
        displacement: "Chuyển vị",
        velocity: "Vận tốc",
        energy: "Mật độ năng lượng"
      }
    },
    presets_vi: {
      alpha_chain: "Chuỗi Alpha FPU",
      beta_chain: "Chuỗi Beta FPU",
      localized_packet: "Gói sóng khu trú",
      thermal: "Bể nhiệt hóa",
      recurrence: "Hồi phục Fermi"
    }
  },
  quantum_walk: {
    name_vi: "Bước Ngẫu Nhiên Lượng Tử Rời Rạc",
    category_vi: "Lượng tử",
    desc_vi: "Bước ngẫu nhiên lượng tử rời rạc 1D với đồng xu điều chỉnh được: giao thoa cho lan tỏa đạn đạo (σ ∝ t) thay vì khuếch tán cổ điển (σ ∝ √t), còn mất kết hợp khôi phục hành vi khuếch tán.",
    explain_vi: "Trên chuỗi 256 vị trí rời rạc, hàm sóng lượng tử hai thành phần |L⟩ và |R⟩ biến đổi mỗi bước theo |ψ(t+1)⟩ = S·(I ⊗ C(θ))|ψ(t)⟩, trong đó đồng xu C(θ) trộn hai trạng thái theo ma trận [[cosθ, sinθ], [sinθ, −cosθ]] rồi toán tử dịch chuyển S đưa |L⟩ sang trái và |R⟩ sang phải một ô. Do tính chồng chập lượng tử, các đường biên độ giao thoa triệt tiêu lẫn nhau ở giữa và cộng hưởng ở hai rìa trước, khiến độ lệch chuẩn σ tăng tuyến tính theo số bước (lan tỏa đạn đạo) thay vì căn bậc hai như bước ngẫu nhiên cổ điển. Góc đồng xu θ quyết định độ bất đối xứng và tốc độ lan (θ ≈ π/4 cho Hadamard cân xứng còn θ ≈ π/2 cho đồng xu Grover dồn về một phía, còn θ ≈ 0 giữ gói sóng khu trú gần như hiệu ứng Zeno). Khi bật mất kết hợp, mỗi ô bị xoay pha ngẫu nhiên và sự giao thoa bị phá vỡ dần để quay về lan tỏa khuếch tán kiểu cổ điển. Anh hãy đổi chế độ hiển thị giữa Xác suất và Pha để xem phân bố xác suất hay cấu trúc pha, nhấn chuột lên màn hình để dời tâm gói sóng khởi đầu, và thử các preset Hadamard đạn đạo, Đồng xu Grover, Khu trú, Mất kết hợp và Gói Gauss rộng.",
    explain_en: "On a 256-site discrete line, a two-component coin state |L>, |R> evolves each step via |psi(t+1)> = S (I x C(theta)) |psi(t)>, where the coin C(theta) mixes left/right amplitudes and the shift S moves |L> left and |R> right by one site. Quantum interference cancels the center and amplifies the two ballistic fronts so the standard deviation sigma grows linearly in time instead of sqrt(t) as in a classical random walk. Varying coin angle theta controls symmetry and spread, decoherence applies random site phase kicks that restore diffusive classical-like spreading, and initial width launches a Gaussian wavepacket. Switch View Mode between Probability and Phase, click the canvas to relocate the starting center, and compare the Hadamard Ballistic, Grover Coin, Localized (Zeno-like), Dephased / Classical-like, and Wide Gaussian Packet presets.",
    controls_vi: {
      coin_angle: "Góc đồng xu θ",
      decoherence: "Độ mất kết hợp",
      initial_width: "Độ rộng ban đầu",
      time_scale: "Tốc độ thời gian",
      view_mode: "Chế độ hiển thị",
      seed: "Hạt giống"
    },
    options_vi: {
      view_mode: {
        probability: "Xác suất",
        phase: "Pha"
      }
    },
    presets_vi: {
      hadamard_ballistic: "Hadamard đạn đạo",
      grover_coin: "Đồng xu Grover",
      localized: "Khu trú (kiểu Zeno)",
      decoherent: "Mất kết hợp / Kiểu cổ điển",
      wide_packet: "Gói Gauss rộng"
    }
  }
};
