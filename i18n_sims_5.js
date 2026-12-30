export const SIM_TRANSLATIONS_5 = {
  fourier_optics: {
    name_vi: "Quang học Fourier & Nhiễu xạ",
    category_vi: "Quang học",
    desc_vi: "Nhiễu xạ vô hướng 2D 64x64 bằng FFT: vân Fraunhofer và Fresnel từ các khẩu độ.",
    explain_vi: "Màn hình hiển thị cường độ ánh sáng nhiễu xạ qua một khẩu độ như khe đơn, khe đôi, lỗ tròn, lục giác hoặc cách tử với thang nén logarit để thấy rõ cả các vân yếu. Ở chế độ Fraunhofer, chương trình lấy biến đổi Fourier 2D của hàm truyền khẩu độ rồi tính bình phương biên độ, nên khe càng hẹp thì vân trung tâm càng rộng và khoảng cách hai khe quyết định tần số vân giao thoa. Ở chế độ Fresnel, sau biến đổi Fourier còn nhân thêm pha lan truyền bậc hai theo khoảng cách z rồi biến đổi ngược, nên bước sóng và khoảng truyền z làm biến dạng trường gần. Hãy thử kéo chuột để dịch khẩu độ, đổi chế độ Fraunhofer hoặc Fresnel, chỉnh bước sóng, bề rộng và khoảng cách khe, hoặc chọn preset Đĩa Airy và Cách tử nhiễu xạ để so sánh hình ảnh vân.",
    explain_en: "Shows 2D scalar diffraction from slits, circular/hexagonal apertures or a grating, computed via 64x64 FFT with log-compressed intensity. Fraunhofer mode plots |FFT(aperture)|^2, while Fresnel mode applies the quadratic propagation phase exp(-i pi lambda z (fx^2+fy^2)) and an inverse FFT. Try dragging to shift the aperture, switching modes, varying wavelength/slit geometry, or loading the Airy and grating presets.",
    controls_vi: {
      wavelength: "Bước sóng",
      slit_width: "Bề rộng khe",
      slit_separation: "Khoảng cách hai khe",
      propagate_z: "Khoảng truyền z",
      mode: "Chế độ",
      aperture: "Khẩu độ",
      log_gain: "Độ khuếch đại log",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống ngẫu nhiên"
    },
    options_vi: {
      mode: { fraunhofer: "Fraunhofer", fresnel: "Fresnel" },
      aperture: {
        single_slit: "Khe đơn",
        double_slit: "Khe đôi",
        circular: "Tròn (đĩa Airy)",
        hexagonal: "Lục giác",
        grating: "Cách tử"
      }
    },
    presets_vi: {
      single_slit: "Khe đơn",
      double_slit: "Khe đôi",
      airy_disk: "Đĩa Airy",
      hex_aperture: "Khẩu độ lục giác",
      grating: "Cách tử nhiễu xạ"
    }
  },
  molecular_dynamics: {
    name_vi: "Động lực học phân tử Lennard-Jones",
    category_vi: "Thống kê",
    desc_vi: "Chất lỏng Lennard-Jones 2D với tích phân Verlet vận tốc, bộ điều nhiệt và hàm phân bố xuyên tâm g(r).",
    explain_vi: "Bạn thấy các hạt tương tác qua thế Lennard-Jones U(r) = 4[(σ/r)¹² − (σ/r)⁶], có lõi đẩy mạnh ở khoảng cách ngắn và lực hút yếu ở xa, chuyển động trên hộp tuần hoàn bằng thuật toán Verlet vận tốc. Bộ điều nhiệt Berendsen co giãn vận tốc theo tỉ lệ nhiệt độ mong muốn so với nhiệt độ đo được, bộ điều nhiệt Langevin thêm nhiễu Gauss và lực cản, còn chế độ Không điều nhiệt bảo toàn năng lượng. Biểu đồ hàm phân bố xuyên tâm g(r) đếm cặp hạt theo khoảng cách, cho thấy các đỉnh sắc nét ở trạng thái lỏng hoặc tinh thể và gần phẳng ở mức 1 với trạng thái khí. Hãy thử đổi mật độ và nhiệt độ, chuyển giữa các preset Khí, Lỏng, Tinh thể, hoặc kéo một hạt để xem hệ phản ứng thế nào.",
    explain_en: "Simulates a 2D Lennard-Jones fluid on a periodic box with velocity-Verlet integration, Berendsen/Langevin thermostats, and a live radial distribution function g(r). The potential's repulsive core and attractive tail drive gas, liquid, crystal, and coexistence behavior as density and temperature change. Try switching presets, thermostats, or density/temperature to watch g(r) develop sharp peaks or flatten out.",
    controls_vi: {
      particle_count: "Số hạt",
      temperature: "Nhiệt độ",
      density: "Mật độ",
      thermostat: "Bộ điều nhiệt",
      cutoff: "Bán kính cắt",
      dt: "Bước thời gian",
      time_scale: "Tốc độ thời gian",
      show_gr: "Hiển thị g(r)",
      seed: "Hạt giống ngẫu nhiên"
    },
    options_vi: {
      thermostat: {
        berendsen: "Berendsen",
        langevin: "Langevin",
        none: "Không (bảo toàn năng lượng)"
      }
    },
    presets_vi: {
      gas: "Khí",
      liquid: "Lỏng",
      crystal: "Tinh thể",
      coexistence: "Đồng tồn tại pha",
      cluster_collapse: "Co cụm"
    }
  },
  plasma_pic: {
    name_vi: "Plasma PIC (1D)",
    category_vi: "Plasma",
    desc_vi: "Mô phỏng PIC tĩnh điện tuần hoàn 1D với phân bổ CIC, trường Poisson E và bước nhảy leapfrog.",
    explain_vi: "Mô phỏng theo dõi các hạt tích điện trên vòng tuần hoàn 1D: mật độ được phân bổ vào lưới bằng nội suy tuyến tính CIC, trường điện được giải từ phương trình Poisson rồi các hạt được đẩy bằng sơ đồ bước nhảy leapfrog. Hiện tượng tắt dần Landau xuất hiện khi sóng điện trường yếu dần dù không có va chạm, còn bất ổn hai dòng làm mật độ pha gấp nếp và hình thành các ổ xoáy. Hãy thử các preset Tắt dần Landau, Bất ổn hai dòng, Dao động plasma, Bướu trên đuôi phân bố, Lớp vỏ ion và thay đổi nhiệt độ, vận tốc trôi, tỉ lệ chùm hạt để quan sát các chế độ bất ổn.",
    explain_en: "A 1D periodic electrostatic particle-in-cell simulation: particles deposit charge with cloud-in-cell weighting, Poisson's equation gives E(x), and a leapfrog scheme advances x and v. Watch collisionless Landau damping, plasma oscillations, and two-stream/bump-on-tail instabilities form phase-space vortices. Try the presets and adjust temperature, drift, or beam fraction to explore instability regimes.",
    controls_vi: {
      particle_count: "Số hạt",
      temperature: "Nhiệt độ",
      drift: "Vận tốc trôi",
      beam_fraction: "Tỉ lệ chùm hạt",
      dt: "Bước thời gian",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống ngẫu nhiên"
    },
    options_vi: {},
    presets_vi: {
      landau: "Tắt dần Landau",
      two_stream: "Bất ổn hai dòng",
      plasma_osc: "Dao động plasma",
      bump_on_tail: "Bướu trên đuôi phân bố",
      ion_sheath: "Lớp vỏ ion"
    }
  },
  quasicrystal: {
    name_vi: "Quasicrystal & Nhiễu xạ",
    category_vi: "Mẫu hình",
    desc_vi: "Mẫu sóng phẳng bán tuần hoàn n tia và ảnh nhiễu xạ FFT của nó.",
    explain_vi: "Hình ảnh là tổng của n sóng phẳng có vector sóng phân bố đều trên vòng tròn, tạo hoa văn bán tuần hoàn với đối xứng 5, 7, 8 hoặc 10 tia mà tinh thể tuần hoàn thông thường không thể có. Khi chuyển sang chế độ Nhiễu xạ, chương trình tính biến đổi Fourier 2D và nén thang logarit, cho thấy các đỉnh nhiễu xạ sắc nét xếp theo đối xứng tương ứng. Tham số phason làm dịch pha các sóng thành phần, điều biến biên độ thay đổi độ mạnh của các sóng, còn thời gian làm hoa văn xoay dần. Hãy kéo chuột để thay đổi phason và vị trí, hoặc chọn preset Năm tia kết hợp chế độ Nhiễu xạ để xem các đỉnh Bragg.",
    explain_en: "Draws a quasiperiodic pattern as a sum of n plane waves whose wavevectors sit at evenly spaced angles, giving non-crystallographic 5-, 7-, 8- or 10-fold symmetry. Switching to diffraction mode takes the 2D FFT and shows sharp peaks obeying the same symmetry, while the phason shift slides the pattern's internal phase. Drag to move the center and advance the phason, or load the diffraction preset.",
    controls_vi: {
      fold: "Số tia đối xứng (n)",
      wave_number: "Số sóng",
      amplitude_mod: "Điều biến biên độ",
      phason: "Dịch pha phason",
      mode: "Chế độ",
      resolution: "Độ phân giải",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống ngẫu nhiên"
    },
    options_vi: {
      mode: { real: "Không gian thực", diffraction: "Nhiễu xạ (FFT)" },
      resolution: { "64": "64 x 64", "128": "128 x 128" }
    },
    presets_vi: {
      five_fold: "Năm tia",
      seven_fold: "Bảy tia",
      eight_fold: "Tám tia",
      ten_fold: "Mười tia",
      diffraction: "Đỉnh nhiễu xạ"
    }
  },
  airfoil: {
    name_vi: "Dòng chảy cánh Joukowski",
    category_vi: "Chất lưu",
    desc_vi: "Dòng thế lý tưởng 2D quanh cánh Joukowski qua ánh xạ bảo giác z = ζ + a²/ζ.",
    explain_vi: "Mô phỏng dòng chảy thế, không nhớt quanh cánh máy bay bằng ánh xạ bảo giác Joukowski biến hình tròn thành biên dạng cánh có độ cong và độ dày tùy chỉnh. Lưu số Γ tỉ lệ với sin của góc tấn cộng góc lệch được thêm vào để thỏa điều kiện Kutta ở mép sau, tạo lực nâng theo định luật Kutta–Joukowski, còn hệ số áp suất cho thấy vùng hút áp suất trên mặt trên cánh. Bạn có thể kéo chuột theo chiều dọc để thay đổi góc tấn, chuyển Chế độ xem sang Tốc độ |V|/U hoặc Hàm dòng ψ, tăng Hệ số tuần hoàn và chọn các preset để so sánh lực nâng.",
    explain_en: "Computes 2D ideal potential flow around a Joukowski airfoil via conformal mapping z = ζ + a²/ζ, with circulation set by the Kutta condition at the trailing edge. View Cp, speed ratio, or streamfunction, and drag vertically to change angle of attack. Presets compare symmetric, cambered, high-AoA, high-circulation, and flat-plate airfoils.",
    controls_vi: {
      angle_of_attack: "Góc tấn",
      camber: "Độ cong",
      thickness: "Độ dày",
      circulation_boost: "Hệ số tuần hoàn",
      flow_speed: "Tốc độ dòng",
      view_mode: "Chế độ xem",
      resolution: "Độ phân giải",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống ngẫu nhiên"
    },
    options_vi: {
      view_mode: {
        pressure: "Áp suất Cp",
        speed: "Tốc độ |V|/U",
        streamfunction: "Hàm dòng ψ"
      }
    },
    presets_vi: {
      symmetric_airfoil: "Cánh đối xứng",
      cambered_wing: "Cánh có độ cong",
      high_aoa: "Góc tấn cao",
      high_circulation: "Tuần hoàn cao",
      flat_plate: "Bản phẳng"
    }
  },
  shock_tube: {
    name_vi: "Ống sốc Euler 1D",
    category_vi: "Chất lưu",
    desc_vi: "Phương trình Euler nén được 1D (rho, rho*u, E) với thông lượng HLL và bước con CFL.",
    explain_vi: "Màn hình là biểu đồ không–thời gian của mật độ khí trong ống sốc: hai trạng thái trái và phải ban đầu tiến hóa theo phương trình Euler 1D nén được với thông lượng số HLL, tạo ra sóng xung kích, mặt tiếp xúc và sóng giãn nở lan ra từ vách ngăn giữa. Các dải sáng tối chéo cho thấy tốc độ của từng sóng, còn dải dưới là biên dạng mật độ tức thời. Hãy nhấp hoặc kéo chuột để bơm xung áp suất vào vị trí đó, thử các preset Ống sốc Sod, Sóng nổ, Shu-Osher, Sốc mạnh, Mặt tiếp xúc và đổi hệ số gamma để xem tốc độ sốc thay đổi.",
    explain_en: "Solves the 1D compressible Euler equations with an HLL finite-volume flux and CFL substepping, displaying density as a kymograph above a live density profile. The initial left/right states split into a rarefaction, contact discontinuity, and shock wave. Click or drag to inject a pressure pulse, and try the Sod, blast wave, Shu-Osher, strong-shock, and contact-discontinuity presets.",
    controls_vi: {
      left_rho: "Mật độ bên trái",
      left_p: "Áp suất bên trái",
      right_rho: "Mật độ bên phải",
      right_p: "Áp suất bên phải",
      gamma: "Hệ số gamma",
      dt: "Bước thời gian",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống ngẫu nhiên"
    },
    options_vi: {},
    presets_vi: {
      sod: "Ống sốc Sod",
      blast_wave: "Sóng nổ",
      shu_osher: "Shu-Osher",
      strong_shock: "Sốc mạnh",
      contact_discontinuity: "Mặt tiếp xúc"
    }
  },
  heat_flow: {
    name_vi: "Truyền nhiệt",
    category_vi: "Nhiệt động lực học",
    desc_vi: "Khuếch tán nhiệt 2D không đồng nhất với nguồn, điểm hút và cọ vẽ.",
    explain_vi: "Nhiệt độ tiến hóa theo phương trình khuếch tán nhiệt trên lưới 2D với hệ số dẫn biến thiên theo không gian, có thêm nguồn nhiệt và bước thời gian tự chia nhỏ để ổn định. Nhiệt chảy từ vùng nóng sang vùng lạnh, bị kênh dẫn nhiệt cao hút nhanh và bị giữ cố định tại vùng điểm hút; chế độ Thông lượng nhiệt hiển thị độ lớn dòng nhiệt chảy qua mỗi ô. Hãy kéo chuột trái để vẽ vùng nóng, kéo chuột phải để làm lạnh, chuyển Chế độ xem sang Độ dẫn nhiệt hoặc Thông lượng nhiệt và thử các preset như Tường nhiều lớp, Tản nhiệt, Nguồn di động hay Điểm lạnh.",
    explain_en: "Evolves temperature on a 2D grid with spatially varying conductivity k(x,y), heat sources, and a fixed-temperature sink via dT/dt = div(k grad T) + S. View temperature, conductivity, or heat flux magnitude, and paint hot (left drag) or cold (right drag) spots. Presets demonstrate composite walls, heat sinks, moving sources, and a cold spot diffusing into a warm medium.",
    controls_vi: {
      conductivity: "Độ dẫn nhiệt",
      diffusivity: "Hệ số khuếch tán",
      source_strength: "Cường độ nguồn nhiệt",
      sink_temp: "Nhiệt độ điểm hút",
      view_mode: "Chế độ xem",
      time_scale: "Tốc độ thời gian",
      resolution: "Độ phân giải",
      seed: "Hạt giống ngẫu nhiên"
    },
    options_vi: {
      view_mode: {
        temperature: "Nhiệt độ",
        conductivity: "Độ dẫn nhiệt",
        flux: "Thông lượng nhiệt"
      },
      resolution: { "64": "64 x 64", "96": "96 x 96" }
    },
    presets_vi: {
      uniform_rod: "Thanh đồng nhất",
      composite_wall: "Tường nhiều lớp",
      heat_sink: "Tản nhiệt",
      moving_source: "Nguồn di động",
      cold_spot: "Điểm lạnh"
    }
  },
  stochastic_resonance: {
    name_vi: "Cộng hưởng ngẫu nhiên",
    category_vi: "Vật lý thống kê",
    desc_vi: "Các hạt trong thế hai hố được kích thích tuần hoàn, có giảm chấn và nhiễu Gauss.",
    explain_vi: "Mỗi hạt chuyển động trong thế hai hố đối xứng chịu lực kích thích tuần hoàn, lực cản và nhiễu Gauss. Khi nhiễu quá nhỏ hạt bị kẹt trong một hố, khi nhiễu quá lớn chuyển động ngẫu nhiên lấn át tín hiệu, nhưng ở mức nhiễu trung bình việc chuyển hố đồng bộ với tín hiệu tuần hoàn đạt cực đại — đó chính là cộng hưởng ngẫu nhiên. Bạn có thể theo dõi đường cong vị trí trung bình so với tín hiệu cùng các chỉ số Đồng bộ hóa và Tốc độ chuyển hố, rồi thử các preset Thoát Kramers, Thoát tuần hoàn, Đồng bộ hóa hoặc nhấp chuột để đẩy hạt.",
    explain_en: "Particles hop between the two wells of V(x) = barrier(x²-1)² under a periodic drive, damping, and Gaussian noise. At an optimal noise level, well-switching locks onto the weak periodic signal — stochastic resonance — while too little noise traps particles and too much washes out the signal. Try presets like Kramers Escape, Periodic Escapes, and Synchronization, or click to kick the particles.",
    controls_vi: {
      drive_amp: "Biên độ kích thích",
      drive_freq: "Tần số kích thích",
      noise: "Độ mạnh nhiễu",
      barrier: "Độ cao rào thế",
      damping: "Giảm chấn",
      particle_count: "Số hạt",
      trail_length: "Độ dài vệt",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống ngẫu nhiên"
    },
    options_vi: {},
    presets_vi: {
      stochastic_resonance: "Cộng hưởng ngẫu nhiên",
      bistable_switch: "Chuyển mạch hai trạng thái",
      periodic_escapes: "Thoát tuần hoàn",
      kramers_escape: "Thoát Kramers",
      synchronization: "Đồng bộ hóa"
    }
  },
  grav_wave: {
    name_vi: "Sóng hấp dẫn Chirp",
    category_vi: "Thiên văn vật lý",
    desc_vi: "Hệ đôi sao/ lỗ đen co quỹ đạo phát sóng hấp dẫn tứ cực với tần số tăng dần.",
    explain_vi: "Hai vật thể khối lượng tương ứng quay quanh nhau ở khoảng cách ban đầu, mất năng lượng do phát sóng hấp dẫn tứ cực nên khoảng cách co dần theo thời gian. Khi khoảng cách thu nhỏ, tần số quỹ đạo và tần số sóng hấp dẫn (gấp đôi tần số quỹ đạo) tăng dần thành dạng chirp mà LIGO quan sát, đồng thời biên độ biến dạng tăng vọt cho đến khi sáp nhập rồi tắt dần sau sáp nhập. Hãy đổi Chế độ xem giữa Biến dạng tứ cực, Dạng sóng chirp và Tắt dần sau sáp nhập, kéo chuột để đặt khoảng cách cùng pha ban đầu, hoặc thử preset Tỉ số khối lượng cực lớn và Chirp.",
    explain_en: "Models a compact binary inspiral: gravitational-wave emission shrinks the separation a via da/dt ~ m1 m2 M / a³, raising the orbital and GW frequency as a chirp while strain amplitude grows until merger and ringdown. Switch between quadrupole strain, chirp waveform, and ringdown views; drag to reset phase/separation, or load presets like Chirp and Extreme Mass Ratio.",
    controls_vi: {
      mass1: "Khối lượng vật 1",
      mass2: "Khối lượng vật 2",
      eccentricity: "Độ lệch tâm",
      distance: "Khoảng cách",
      frequency_scale: "Thang tần số",
      time_scale: "Tốc độ thời gian",
      view_mode: "Chế độ xem",
      seed: "Hạt giống ngẫu nhiên"
    },
    options_vi: {
      view_mode: {
        strain: "Biến dạng tứ cực",
        chirp: "Dạng sóng chirp",
        ringdown: "Tắt dần sau sáp nhập"
      }
    },
    presets_vi: {
      binary_inspiral: "Hệ đôi co quỹ đạo",
      chirp: "Chirp",
      ringdown: "Ringdown",
      circular_orbit: "Quỹ đạo tròn",
      extreme_mass_ratio: "Tỉ số khối lượng cực lớn"
    }
  },
  cahn_hilliard: {
    name_vi: "Phân tách pha Cahn-Hilliard",
    category_vi: "Mẫu hình",
    desc_vi: "Phân tách spinodal và thô hóa của hỗn hợp nhị phân trên lưới tuần hoàn 64x64.",
    explain_vi: "Nồng độ hỗn hợp nhị phân tiến hóa theo phương trình Cahn–Hilliard với thế hóa học gồm số hạng phi tuyến và gradient nồng độ, được giải ổn định bằng sơ đồ bán ẩn trên miền Fourier. Vùng nằm trong giới hạn spinodal bất ổn nên nhiễu nhỏ phát triển thành các miền sáng tối xen kẽ, sau đó thô hóa dần để giảm năng lượng tự do và độ dài biên giới. Bạn có thể kéo chuột trái để thêm pha dương, kéo chuột phải để xóa, chuyển Chế độ xem sang Thế hóa học, chỉnh độ linh động, tham số biên giới, nồng độ trung bình, biên độ nhiễu và thử các preset Phân tách spinodal, Giọt phân tán, Cấu trúc liên tục đôi, Thô hóa hay Màng làm ướt.",
    explain_en: "Solves the Cahn-Hilliard equation dc/dt = M lap(mu), mu = c³ - c - kappa lap(c) on a periodic 64x64 grid using a Fourier semi-implicit scheme. A near-uniform mixture inside the spinodal region decomposes into alternating domains that coarsen over time, lowering free energy and interface length. Paint phase with left/right drag, view composition or chemical potential, and try the droplets, bicontinuous, coarsening, and wetting presets.",
    controls_vi: {
      mobility: "Độ linh động M",
      kappa: "Tham số biên giới kappa",
      mean_c: "Nồng độ trung bình",
      noise: "Biên độ nhiễu",
      dt: "Bước thời gian",
      time_scale: "Tốc độ thời gian",
      view_mode: "Chế độ xem",
      seed: "Hạt giống ngẫu nhiên"
    },
    options_vi: {
      view_mode: {
        c: "Thành phần c",
        mu: "Thế hóa học"
      }
    },
    presets_vi: {
      spinodal: "Phân tách spinodal",
      droplets: "Giọt phân tán",
      bicontinuous: "Cấu trúc liên tục đôi",
      coarsening: "Thô hóa",
      wetting: "Màng làm ướt"
    }
  },
  sine_gordon: {
    name_vi: "Soliton Sine-Gordon",
    category_vi: "Sóng",
    desc_vi: "Phương trình sine-Gordon 1D với kink, antikink, breather và gói phonon trên vòng tuần hoàn.",
    explain_vi: "Phương trình sine-Gordon 1D được tích phân bằng sơ đồ leapfrog velocity-Verlet trên vòng tuần hoàn, hiển thị dưới dạng biểu đồ không–thời gian kèm dạng sóng hiện tại. Các nghiệm soliton gồm kink (bước nhảy 2π) và phản kink chuyển động không tán sắc; khi kink gặp phản kink chúng hút nhau và có thể tạo thành trạng thái breather dao động hoặc triệt tiêu tùy vận tốc, còn gói phonon lan truyền với tốc độ nhóm. Hãy thử các preset Dao động breather, Va chạm kink–phản kink, Va chạm kink–kink, Gói sóng phonon, chỉnh tốc độ sóng, khối lượng m, vận tốc ban đầu và nhấp chuột để chèn thêm một kink.",
    explain_en: "Integrates the 1D sine-Gordon equation u_tt = c² u_xx - m sin(u) - gamma u_t with velocity-Verlet leapfrog on a periodic ring, rendered as a kymograph plus live waveform. Kinks, antikinks, breathers, and phonon packets propagate and collide: kink-antikink pairs can annihilate or form an oscillating breather. Try the presets, vary wave speed/mass/velocity, or click to inject a kink.",
    controls_vi: {
      wave_speed: "Tốc độ sóng",
      mass_term: "Khối lượng m",
      damping: "Giảm chấn",
      initial_velocity: "Vận tốc ban đầu",
      dt: "Bước thời gian",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống ngẫu nhiên"
    },
    options_vi: {},
    presets_vi: {
      kink_antikink: "Va chạm kink-antikink",
      breather: "Dao động breather",
      kink_collision: "Va chạm kink-kink",
      phonon_packet: "Gói sóng phonon",
      sine_gordon_chain: "Chuỗi sine-Gordon"
    }
  },
  bloch: {
    name_vi: "Dao động Bloch",
    category_vi: "Lượng tử",
    desc_vi: "Gói sóng lượng tử 1D trên vòng tuần hoàn trong thế mạng cosin và lực không đổi, giải bằng split-step Fourier.",
    explain_vi: "Gói sóng lượng tử một chiều tiến hóa theo phương trình Schrödinger với thế mạng cosin tuần hoàn cộng lực không đổi, được giải bằng phương pháp tách bước Fourier xen kẽ pha thế năng và pha động năng. Trong mạng tuần hoàn dưới lực không đổi, vận tốc nhóm dao động tuần hoàn (dao động Bloch) thay vì tăng vô hạn, và khi lực đủ mạnh gói sóng bị giam trong các giếng Wannier–Stark tạo thành các bậc thang năng lượng. Hãy thử các preset Dao động Bloch, Bậc thang Wannier–Stark, Vận chuyển trong dải, Gói sóng thở, Landau–Zener, chỉnh lực F, độ sâu mạng V₀, chu kỳ mạng a hoặc kéo chuột để dịch xung lượng của gói sóng.",
    explain_en: "Evolves a 1D quantum wave packet under i dpsi/dt = [-1/2 d²/dx² + V0 cos(2πx/a) - F x] psi with split-step Fourier propagation. A constant force on a periodic lattice makes the packet oscillate (Bloch oscillations) or localize into a Wannier-Stark ladder instead of accelerating freely. Try the presets, tune force, lattice depth and period, or drag to shift the packet's momentum.",
    controls_vi: {
      force: "Lực F",
      lattice_depth: "Độ sâu mạng V₀",
      lattice_period: "Chu kỳ mạng a",
      dt: "Bước thời gian dt",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống ngẫu nhiên"
    },
    options_vi: {},
    presets_vi: {
      bloch_oscillation: "Dao động Bloch",
      wannier_stark: "Bậc thang Wannier-Stark",
      band_transport: "Vận chuyển trong dải",
      breathing_packet: "Gói sóng thở",
      landau_zener: "Landau-Zener"
    }
  }
};
