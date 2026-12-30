export const SIM_TRANSLATIONS_1 = {
  nbody: {
    name_vi: "Trọng lực N vật thể",
    category_vi: "Trọng lực",
    desc_vi: "Mô phỏng hệ N thiên thể hấp dẫn dùng cây tứ phân Barnes-Hut và bước tích phân symplectic leapfrog, theo dõi năng lượng và động lượng.",
    explain_vi: "Trên màn hình là các thiên thể tương tác hấp dẫn qua lực Newton a_i = Σ G·m_j·(r_j−r_i)/(|r_j−r_i|²+ε²)^{3/2}, để lại vệt quỹ đạo phát sáng. Hệ dùng cây tứ phân Barnes-Hut gộp các cụm xa thành khối lượng tâm khi góc mở θ nhỏ hơn ngưỡng, kết hợp bước leapfrog nên năng lượng hệ gần như được bảo toàn. Nhờ vậy bạn thấy hai thiên hà xuyên qua rồi kéo nhau tạo đuôi thủy triều, hệ mặt trời quay ổn định, hoặc bài toán 3 vật hình số 8 chạy lặp khép kín. Hãy thử kéo chuột để dịch chuyển góc nhìn và cuộn để thu phóng, bật vectơ vận tốc để xem hướng bay, hoặc chọn kịch bản Ba vật hình số 8 / Ba vật hỗn loạn và giảm độ làm mềm ε để thấy va chạm sắc nét hơn.",
    explain_en: "Gravitational N-body interactions follow softened Newtonian attraction while a Barnes-Hut quadtree approximates distant clusters to keep large systems fast. Symplectic leapfrog integration preserves orbital motion, allowing you to watch galaxy collisions, stable planetary orbits, and choreographed three-body trajectories. Drag to pan, scroll to zoom, toggle velocity vectors, or try the figure_eight and three_body_chaos presets with smaller softening.",
    controls_vi: {
      preset: "Kịch bản",
      count: "Số thiên thể",
      gravity: "Hằng số hấp dẫn G",
      softening: "Làm mềm ε",
      theta: "Góc mở Barnes-Hut θ",
      dt: "Bước thời gian",
      time_scale: "Tốc độ",
      trail_length: "Độ dài vệt quỹ đạo",
      show_vectors: "Vectơ vận tốc",
      seed: "Hạt giống",
      zoom: "Thu phóng"
    },
    options_vi: {
      preset: {
        galaxy_collision: "Va chạm thiên hà",
        solar_system: "Hệ mặt trời",
        figure_eight: "Ba vật hình số 8",
        binary_planets: "Đĩa hành tinh sao đôi",
        cluster: "Sụp cụm sao",
        plummer_cluster: "Cụm Plummer",
        galactic_merger: "Sáp nhập thiên hà",
        three_body_chaos: "Ba vật hỗn loạn"
      }
    },
    presets_vi: {
      galaxy_collision: "Va chạm thiên hà",
      solar_system: "Hệ mặt trời",
      figure_eight: "Ba vật hình số 8",
      binary_planets: "Đĩa hành tinh sao đôi",
      cluster: "Sụp cụm sao",
      plummer_cluster: "Cụm Plummer",
      galactic_merger: "Sáp nhập thiên hà",
      three_body_chaos: "Ba vật hỗn loạn"
    }
  },

  fluid: {
    name_vi: "Chất lưu Boltzmann mạng",
    category_vi: "Chất lưu",
    desc_vi: "Dòng chảy 2D D2Q9 bằng phương pháp Boltzmann mạng với va chạm BGK, vật cản phản xạ ngược, vận chuyển thuốc nhuộm, lực nổi nhiệt và kéo chuột tương tác.",
    explain_vi: "Màn hình hiển thị trường vận tốc xoáy (curl), tốc độ hoặc thuốc nhuộm của chất lưu 2D mô phỏng bằng lưới D2Q9: mỗi ô lưu 9 hàm phân bố hạt f_i, va chạm theo mô hình BGK với tham số thư giãn ω cho độ nhớt ν = (1/ω − 1/2)/3. Bước stream kết hợp phản xạ ngược trên ô rắn tạo điều kiện không trượt quanh vật cản, nên trong kịch bản Karman bạn thấy dòng chảy tách thành hai hàng xoáy xen kẽ phía sau trụ tròn. Bật lực nổi để tạo cột khói nhiệt bốc lên, chọn chế độ hiển thị Thuốc nhuộm để xem mực lan tỏa, hoặc kéo chuột để đẩy dòng và bật cọ vẽ vật cản để thêm rào chắn (chuột phải để xóa).",
    explain_en: "The fluid evolves on a D2Q9 lattice using BGK collision with relaxation rate ω setting viscosity ν = (1/ω − 1/2)/3 and bounce-back streaming around solid obstacles. This reproduces phenomena such as the alternating vortices of a Karman vortex street, thermal plumes under buoyancy, and Rayleigh-Taylor instability. Switch Field View between vorticity, speed, pressure, density, and dye, drag to stir the fluid, or enable the obstacle brush to paint and erase solid barriers.",
    controls_vi: {
      preset: "Kịch bản",
      omega: "Tốc độ thư giãn ω (1/τ)",
      buoyancy: "Lực nổi",
      force: "Lực con trỏ",
      barrier: "Vật cản / Rào chắn",
      paint_solid: "Cọ vẽ vật cản (kéo chuột)",
      dye: "Phun thuốc nhuộm",
      view: "Chế độ hiển thị trường",
      time_scale: "Tỷ lệ thời gian"
    },
    options_vi: {
      preset: {
        karman: "Đường xoáy Karman",
        plume: "Cột khói nhiệt",
        dam_break: "Vỡ đập",
        jet: "Vòi phun",
        swirl: "Xoáy lốc",
        cavity: "Khoang nắp trượt",
        rayleigh_taylor: "Bất ổn định Rayleigh-Taylor"
      },
      view: {
        curl: "Độ xoáy (Curl)",
        speed: "Tốc độ",
        density: "Mật độ",
        dye: "Thuốc nhuộm",
        pressure: "Áp suất"
      }
    },
    presets_vi: {
      karman: "Đường xoáy Karman",
      plume: "Cột khói nhiệt",
      dam_break: "Vỡ đập",
      jet: "Vòi phun",
      swirl: "Xoáy lốc",
      cavity: "Khoang nắp trượt",
      rayleigh_taylor: "Bất ổn định Rayleigh-Taylor"
    }
  },

  wave: {
    name_vi: "Giao thoa sóng",
    category_vi: "Sóng",
    desc_vi: "Mô phỏng phương trình sóng 2D có tắt dần bằng sai phân hữu hạn: thí nghiệm khe đôi Young, bể sóng, mode dừng, phản xạ góc và nón Mach siêu âm.",
    explain_vi: "Bạn nhìn thấy bản đồ biên độ sóng lan truyền theo phương trình ∂²u/∂t² + 2γ∂u/∂t = c²∇²u + S(x,y,t), với vùng biên hấp thụ đệm sponge hoặc tường phản xạ hoàn toàn. Hai nguồn kết hợp đi qua hai khe tạo các vân giao thoa cực đại và cực tiểu khi hiệu đường đi bằng bội số của bước sóng λ = c/f. Khi tăng tốc độ nguồn trong kịch bản Nón Mach siêu âm vượt tốc độ truyền sóng, các đỉnh sóng chồng lên nhau tạo nón Mach hình chữ V sắc nét. Hãy thử kéo chuột để gõ xung sóng tại chỗ, tắt rào chắn có khe, đổi kiểu nguồn sang mặt sóng phẳng hoặc chỉ thủ công, hoặc chuyển biên sang tường phản xạ để xem sóng dội và tạo mode dừng.",
    explain_en: "A 2D damped wave equation is solved with finite differences using either sponge-absorbing boundaries or fully reflective walls. Double-slit sources interfere to form bright constructive and dark destructive fringes where path differences match the wavelength λ = c/f, while supersonic sources build a sharp Mach cone. Drag on the canvas to drop pulses, toggle the slit barrier, change the source mode, or switch boundaries to reflective to observe standing modes and corner reflections.",
    controls_vi: {
      preset: "Kịch bản",
      wave_speed: "Tốc độ sóng c",
      damping: "Hệ số tắt dần γ",
      frequency: "Tần số nguồn f",
      source_amp: "Biên độ nguồn",
      source_mode: "Kiểu nguồn",
      barrier: "Rào chắn có khe",
      boundary: "Kiểu biên",
      time_scale: "Tỷ lệ thời gian"
    },
    options_vi: {
      preset: {
        double_slit: "Khe đôi Young",
        ripple_tank: "Bể sóng gợn",
        standing_modes: "Mode dừng cộng hưởng",
        corner_reflection: "Phản xạ góc",
        sonic_boom: "Nón Mach siêu âm"
      },
      source_mode: {
        double: "Hai nguồn kết hợp",
        single: "Một điểm",
        plane: "Mặt sóng phẳng",
        none: "Chỉ thủ công"
      },
      boundary: {
        absorbing: "Hấp thụ (biển mở)",
        reflective: "Tường phản xạ"
      }
    },
    presets_vi: {
      double_slit: "Khe đôi Young",
      ripple_tank: "Bể sóng gợn",
      standing_modes: "Mode dừng cộng hưởng",
      corner_reflection: "Phản xạ góc",
      sonic_boom: "Nón Mach siêu âm"
    }
  },

  pendulum: {
    name_vi: "Con lắc kép hỗn loạn",
    category_vi: "Hỗn loạn",
    desc_vi: "Mô phỏng con lắc kép bằng Runge-Kutta bậc 4, vẽ vệt quỹ đạo phát sáng, tạo chùm con lắc bóng ma để quan sát phân kỳ hỗn loạn và bảo toàn năng lượng.",
    explain_vi: "Con lắc kép gồm hai thanh nối cứng với phương trình Euler-Lagrange liên kết, được tích phân bằng RK4 bậc 4 nên năng lượng được bảo toàn rất tốt khi damping bằng 0. Vì hệ phi tuyến và nhạy cảm với điều kiện đầu, hai con lắc lệch nhau chỉ 10⁻⁴ rad ban đầu sẽ tách xa nhau theo hàm mũ (số Lyapunov dương), các vệt quỹ đạo bóng ma tỏa ra hoàn toàn khác nhau dù trông gần giống lúc đầu. Bạn có thể thấy đầu con lắc vẽ những quỹ đạo kỳ ảo, có lúc gần tuần hoàn rồi đột ngột hỗn loạn; hãy thử tăng số con lắc bóng ma để nhìn rõ chùm phân kỳ, kéo trực tiếp quả nặng trên màn hình để thả từ vị trí mới, hoặc đổi kịch bản Gần tuần hoàn / Năng lượng cao.",
    explain_en: "A coupled double pendulum is integrated with fourth-order Runge-Kutta, tracking kinetic and potential energy as it swings. Tiny initial differences grow exponentially in chaotic regimes, so ghost pendulums with perturbations around 10⁻⁴ rad quickly diverge into different trajectories. Drag a bob to release from a new angle, add more ghost pendulums to visualize divergence, or compare the near_periodic and high_energy presets.",
    controls_vi: {
      preset: "Cấu hình sẵn",
      m1: "Khối lượng m₁",
      m2: "Khối lượng m₂",
      l1: "Chiều dài l₁",
      l2: "Chiều dài l₂",
      gravity: "Trọng lực g",
      damping: "Tắt dần",
      trail_length: "Độ dài vệt quỹ đạo",
      sensitivity_ghosts: "Số con lắc bóng ma"
    },
    options_vi: {
      preset: {
        classic: "Hỗn loạn cổ điển",
        near_periodic: "Gần tuần hoàn",
        high_energy: "Năng lượng cao",
        sensitivity: "Cặp ghép / Độ nhạy",
        swarm: "Bầy 5 con lắc"
      }
    },
    presets_vi: {
      classic: "Hỗn loạn cổ điển",
      near_periodic: "Gần tuần hoàn",
      high_energy: "Năng lượng cao",
      sensitivity: "Cặp ghép / Độ nhạy",
      swarm: "Bầy 5 con lắc"
    }
  },

  lorenz: {
    name_vi: "Hấp dẫn lạ",
    category_vi: "Hỗn loạn",
    desc_vi: "Bốn hấp dẫn lạ 3D cổ điển (Lorenz, Rössler, Aizawa, Thomas) tích phân bằng Runge-Kutta bậc 4, xoay góc nhìn 3D và theo dõi kéo giãn - gấp nếp quỹ đạo.",
    explain_vi: "Một quỹ đạo 3D chạy theo hệ ODE (ví dụ Lorenz với σ ≈ 10, ρ ≈ 28, β ≈ 8/3) không bao giờ tự cắt và không tuần hoàn, bị kẹp trong tập hút fractal gọi là hấp dẫn lạ. Cơ chế là dòng chảy liên tục kéo giãn theo hướng bất ổn định rồi gấp nếp trở lại, khiến quỹ đạo chuyển qua lại giữa hai cánh bướm một cách giả ngẫu nhiên dù phương trình hoàn toàn tất định. Bạn có thể thấy vệt đuôi – thân – đầu chuyển màu sáng dần, xoay góc nhìn để quan sát cấu trúc 3D; hãy kéo chuột để quay, cuộn để thu phóng, thử đổi kiểu hấp dẫn lạ sang Rössler, Aizawa hoặc Thomas, hoặc chỉnh ρ vượt ngưỡng phân nhánh để thấy quỹ đạo đổi hình dạng.",
    explain_en: "Four classical 3D strange attractors are integrated with fourth-order Runge-Kutta along with tangent vectors showing stretching and folding. Trajectories remain bounded on a fractal attractor yet never repeat, switching unpredictably between lobes such as the two Lorenz wings. Drag to orbit the 3D projection, scroll to zoom, switch attractors, or tune σ, ρ, β to watch bifurcations and structural changes in the attractor.",
    controls_vi: {
      attractor: "Hấp dẫn lạ",
      sigma: "σ / a",
      rho: "ρ / c / d",
      beta: "β / b",
      dt: "Bước thời gian",
      trail_length: "Độ dài vệt quỹ đạo",
      zoom: "Thu phóng",
      auto_rotate: "Tự động xoay"
    },
    options_vi: {
      attractor: {
        lorenz: "Lorenz",
        rossler: "Rössler",
        aizawa: "Aizawa",
        thomas: "Thomas"
      }
    },
    presets_vi: {
      lorenz_classic: "Cánh bướm Lorenz",
      rossler_spiral: "Xoắn ốc Rössler",
      aizawa_bubble: "Bong bóng Aizawa",
      thomas_cyclone: "Lốc xoáy Thomas",
      lorenz_wide: "Cánh rộng Lorenz"
    }
  },

  reaction: {
    name_vi: "Phản ứng - Khuếch tán",
    category_vi: "Hoa văn",
    desc_vi: "Các mô hình Gray-Scott, FitzHugh-Nagumo, Brusselator và Barkley tạo hoa văn san hô, phân bào, mê cung, soliton và sóng xoắn; kéo chuột để vẽ kích thích hoặc rào chắn.",
    explain_vi: "Hai hóa chất u và v vừa khuếch tán theo Laplacian vừa phản ứng cục bộ, tiêu biểu là Gray-Scott với u_t = Du∇²u − u·v² + F(1−u) và v_t = Dv∇²v + u·v² − (F+k)v. Sự cân bằng giữa tốc độ khuếch tán khác nhau của u và v cùng cặp tham số nuôi F / tiêu diệt k cảm ứng bất ổn định Turing, tự tổ chức thành đốm, vân mê cung, san hô phân nhánh hoặc phân bào. Với FitzHugh-Nagumo và Barkley, môi trường kích thích được truyền đi như xung điện tim, uốn thành sóng xoắn nếu chạm rào chắn. Hãy kéo chuột trái để tiêm hạt nhân phản ứng (hoặc kích thích xung), kéo chuột phải để vẽ rào chắn, thử đổi mô hình, kiểu hiển thị và tinh chỉnh tỷ lệ nuôi / tiêu diệt để chuyển giữa các kiểu hoa văn.",
    explain_en: "Two fields u and v diffuse through Laplacian coupling while undergoing nonlinear local reactions, notably the Gray-Scott system with feed rate F and kill rate k. Turing-type instabilities organize the mixture into spots, mazes, coral branches, mitosis, or propagating excitable spiral waves in FitzHugh-Nagumo, Brusselator, and Barkley models. Left-drag to paint reaction blobs, right-drag to stamp pacing barriers, and switch between presets or tune Feed, Kill, and diffusion to explore different pattern regimes.",
    controls_vi: {
      model: "Mô hình",
      viz: "Kiểu hiển thị",
      feed: "Tỷ lệ nuôi F / a",
      kill: "Tỷ lệ tiêu diệt k / b",
      diffusion_u: "Khuếch tán U",
      diffusion_v: "Khuếch tán V",
      steps_per_frame: "Bước mỗi khung hình",
      brush_radius: "Bán kính cọ",
      seed: "Hạt giống"
    },
    options_vi: {
      model: {
        gray_scott: "Gray-Scott",
        fitzhugh_nagumo: "FitzHugh-Nagumo",
        brusselator: "Brusselator",
        barkley: "Barkley kích thích"
      },
      viz: {
        b: "Nồng độ B",
        u: "Nồng độ U",
        diff: "Hiệu U − V",
        activity: "Độ hoạt động / Tốc độ"
      }
    },
    presets_vi: {
      spiral: "Sóng xoắn ốc",
      scroll_pair: "Cặp sóng cuộn",
      coral: "San hô",
      mitosis: "Phân bào",
      maze: "Mê cung",
      spots: "Đốm chấm",
      solitons: "Soliton"
    }
  },

  plasma: {
    name_vi: "Plasma hạt tích điện",
    category_vi: "Điện từ",
    desc_vi: "Hạt tích điện được đẩy bằng bộ tích phân Boris trong điện trường và từ trường: trôi ExB, bẫy từ, bẫy Penning, lưỡng cực dòng điện và quỹ đạo Coulomb.",
    explain_vi: "Các hạt mang điện tuân theo phương trình chuyển động Lorentz m·dv/dt = q(E + v×B) và được tích phân bằng bộ đẩy Boris bảo toàn năng lượng rất tốt trong từ trường tĩnh. Trong từ trường vuông góc với điện trường, hạt vừa quay cyclotron vừa trôi ngang với vận tốc E×B/B², còn trong từ trường không đều (gương từ, lưỡng cực) các đường lực hội tụ khiến hạt bị bật ngược lại tạo bẫy từ. Ở chế độ Bẫy Penning, điện trường tứ cực kết hợp từ trường dọc giữ hạt quay ổn định, còn Coulomb hai vật cho thấy quỹ đạo hút/đẩy cực gần giống chuyển động thiên thể. Hãy thử kéo chuột để tạo xung đẩy hạt, cuộn để thu phóng hoặc thay đổi lực, chỉnh B/E hoặc đổi dấu q/m để thấy chiều quay cyclotron đảo ngược.",
    explain_en: "Particles obey m·dv/dt = q(E + v×B) and are advanced with the Boris pusher, which preserves kinetic energy well in magnetic fields. Uniform crossed E and B fields produce cyclotron gyration plus an E×B drift, while inhomogeneous magnetic bottles and dipoles reflect particles via mirror forces, and Penning traps combine axial B with quadrupole E confinement. Drag to emit an impulse pulse, scroll to adjust strength, or change charge q/m and field strengths to reverse gyration and reshape orbits.",
    controls_vi: {
      field_mode: "Chế độ trường",
      b_strength: "Cường độ từ trường B",
      e_strength: "Cường độ điện trường E",
      charge: "Điện tích q/m",
      dt: "Bước thời gian dt",
      trail_length: "Độ dài vệt quỹ đạo",
      particle_count: "Số hạt",
      time_scale: "Tỷ lệ thời gian"
    },
    options_vi: {
      field_mode: {
        exb: "B đều + E (Trôi ExB)",
        mirror: "Bẫy từ gương từ",
        penning: "Bẫy Penning",
        dipole: "Lưỡng cực dây dẫn",
        coulomb: "Coulomb hai vật"
      }
    },
    presets_vi: {
      exb: "Trôi ExB",
      mirror: "Gương từ",
      penning: "Bẫy Penning",
      dipole: "Vòng lưỡng cực",
      coulomb: "Quỹ đạo Coulomb"
    }
  },

  fractal: {
    name_vi: "Khám phá Fractal",
    category_vi: "Fractal",
    desc_vi: "Khám phá Mandelbrot, Julia, Burning Ship, Newton, Tricorn, Celtic, Phoenix và Multibrot với tô màu thời gian thoát mượt.",
    explain_vi: "Với mỗi điểm trên mặt phẳng phức, thuật toán lặp z_{n+1} = z_n² + c (hoặc biến thể như |Re|/|Im| cho Burning Ship, bình phương liên hợp cho Tricorn, lũy thừa bậc p cho Multibrot) và đếm số bước trước khi |z| vượt quá 2. Vùng bên trong tập (không thoát) tô tối, còn vùng bên ngoài được tô màu theo thời gian thoát đã làm mượt bằng công thức logarit, tạo ra đường viền tự đồng dạng ở mọi mức phóng to. Với kiểu Newton, thuật toán tìm nghiệm của z³ − 1 = 0 và tô màu theo lưu vực hội tụ của 3 nghiệm, nên bạn thấy các cánh hoa fractal ở biên giữa các lưu vực. Hãy cuộn chuột để phóng to quanh vị trí con trỏ, kéo chuột để dịch chuyển trung tâm, tăng Max Iterations để thấy chi tiết sâu hơn, hoặc đổi dịch bảng màu và các tham số Julia hoặc bậc Multibrot.",
    explain_en: "Each pixel iterates a complex map such as z_{n+1} = z_n² + c until |z| exceeds 2, then colors it by a smoothed escape-time formula to reveal self-similar boundaries. Variants modify the iteration (Burning Ship, Tricorn, Celtic, Phoenix, Multibrot) while Newton colors the three basins of convergence for z³ − 1 = 0. Scroll to zoom at the pointer, drag to pan, increase Max Iterations for deeper detail, and adjust Palette Shift or Julia constants to explore new shapes.",
    controls_vi: {
      fractal: "Loại Fractal",
      max_iter: "Số lần lặp tối đa",
      zoom: "Thu phóng",
      center_x: "Tâm phần thực Re",
      center_y: "Tâm phần ảo Im",
      julia_cx: "Hằng số Julia c Re",
      julia_cy: "Hằng số Julia c Im",
      exponent: "Bậc Multibrot",
      palette_shift: "Dịch bảng màu"
    },
    options_vi: {
      fractal: {
        mandelbrot: "Mandelbrot",
        julia: "Julia",
        burning_ship: "Burning Ship",
        newton: "Newton",
        tricorn: "Tricorn",
        celtic: "Celtic",
        phoenix: "Phoenix",
        multibrot: "Multibrot"
      }
    },
    presets_vi: {
      mandelbrot_seashore: "Bờ biển Mandelbrot",
      seahorse_valley: "Thung lũng cá ngựa",
      julia_spiral: "Xoắn ốc Julia",
      burning_ship: "Burning Ship",
      newton: "Newton",
      tricorn: "Tricorn",
      multibrot_cubic: "Multibrot bậc ba"
    }
  },

  quantum: {
    name_vi: "Gói sóng lượng tử",
    category_vi: "Lượng tử",
    desc_vi: "Tiến hóa phương trình Schrödinger 2D bằng phân tách bước Fourier: gửi gói sóng Gauss qua khe đôi, xuyên hầm qua rào, dao động trong bẫy điều hòa hoặc vẽ gói sóng mới bằng con trỏ.",
    explain_vi: "Hàm sóng phức ψ(x,y) tiến hóa theo iℏ∂ψ/∂t = [−(ℏ²/2m)∇² + V(x,y)]ψ bằng phương pháp split-step Fourier: dịch pha bởi thế năng trong không gian thực rồi chuyển sang không gian động lượng để nhân pha động năng, bảo toàn chuẩn gần như tuyệt đối. Bạn thấy xác suất |ψ|² lan rộng theo thời gian, tạo vân giao thoa khi qua khe đôi/ba khe, hoặc xuất hiện phần xuyên hầm nhỏ truyền qua rào thế cao dù năng lượng thấp hơn V₀. Ở bẫy điều hòa, gói sóng bị giữ lại và dao động tịnh tiến – co giãn tuần hoàn; khi xem pha arg ψ bạn thấy các xoáy pha lượng tử tại nút sóng. Hãy chọn chế độ hiển thị giữa xác suất, pha và phần thực, kéo chuột để gieo gói sóng mới, điều chỉnh chiều cao, độ rộng rào thế hoặc xung pha Δk, rồi thử các kịch bản Bẫy điều hòa, Khe đôi, Xuyên hầm rào thế hay Cặp xoáy lượng tử.",
    explain_en: "A 2D complex wavefunction evolves under the Schrödinger equation via split-step Fourier propagation, applying the potential phase in real space and kinetic phase in momentum space. Probability density |ψ|² shows wave-packet spreading, interference fringes after slits, and partial tunneling through classically forbidden barriers whose height exceeds the packet energy. Switch Field View between probability, phase, and real part, drag to paint new packets, or try the harmonic trap, barrier tunneling, and vortex-pair presets.",
    controls_vi: {
      hbar: "Hằng số Planck ħ",
      mass: "Khối lượng m",
      potential_strength: "Thang thế năng",
      barrier_height: "Chiều cao rào V₀",
      barrier_width: "Độ rộng rào",
      phase_kick: "Xung pha Δk",
      packet_width: "Độ rộng gói sóng σ",
      dt: "Bước thời gian",
      time_scale: "Tốc độ",
      color_mode: "Chế độ hiển thị"
    },
    options_vi: {
      color_mode: {
        magnitude: "Xác suất |ψ|²",
        phase: "Pha arg ψ",
        real: "Phần thực Re ψ"
      }
    },
    presets_vi: {
      free_packet: "Gói sóng tự do",
      harmonic: "Bẫy điều hòa",
      double_slit: "Khe đôi",
      barrier: "Xuyên hầm rào thế",
      resonant_double_barrier: "Rào đôi cộng hưởng",
      triple_slit: "Ba khe",
      vortex_pair: "Cặp xoáy lượng tử"
    }
  },

  ising: {
    name_vi: "Mô hình Ising",
    category_vi: "Vật lý thống kê",
    desc_vi: "Mô phỏng Monte Carlo Ising 2D với Metropolis, checkerboard, Kawasaki và cụm Wolff, có nhiễu liên kết, đo Cv/χ/Binder trực tuyến và hiển thị vách domain.",
    explain_vi: "Ma trận spin ±1 trên lưới 96×96 tương tác lân cận với năng lượng E = −Σ J_ij s_i s_j − HΣ s_i; một lần lật spin được chấp nhận theo xác suất min(1, exp(−ΔE/T)). Ở nhiệt độ tới hạn Tc ≈ 2.269 (với J = 1) xảy ra chuyển pha bậc hai: phía dưới các miền từ hóa lớn xuất hiện, còn phía trên hệ mất trật tự và độ từ hóa trung bình về 0. Hiệu ứng này thể hiện rõ qua đường sáng vách domain (các cặp spin đối nhau), nhiệt dung Cv và độ cảm từ χ tăng vọt quanh Tc, cùng thuật toán Wolff lật cả cụm giúp giảm chậm trễ tới hạn. Hãy kéo chuột để lật thủ công một vùng spin, bật từ trường ngoài H để phá đối xứng, tăng nhiễu J để mô phỏng thủy tinh spin, hoặc đổi động lực học giữa Metropolis, Bàn cờ, Kawasaki (bảo toàn từ hóa) và Cụm Wolff.",
    explain_en: "Spins ±1 on a periodic 96×96 lattice minimize E = −Σ J_ij s_i s_j − HΣ s_i via Metropolis, checkerboard, Kawasaki, or Wolff cluster updates. Near the critical temperature Tc ≈ 2.269 for J = 1, large ordered domains emerge below Tc while susceptibility χ and specific heat Cv peak sharply as domain walls proliferate. Drag to flip a local brush of spins, apply an external field or bond disorder, and compare Kawasaki conserved-magnetization dynamics with Wolff cluster flips around criticality.",
    controls_vi: {
      temperature: "Nhiệt độ",
      field: "Từ trường ngoài",
      coupling: "Hằng số ghép J",
      disorder: "Nhiễu J",
      sweep_speed: "Tốc độ quét",
      seed: "Hạt giống",
      dynamics_mode: "Động lực học cập nhật",
      show_domain_walls: "Hiển thị vách domain"
    },
    options_vi: {
      dynamics_mode: {
        metropolis: "Metropolis",
        checkerboard: "Bàn cờ (Checkerboard)",
        kawasaki: "Kawasaki",
        wolff: "Cụm Wolff"
      }
    },
    presets_vi: {
      ferromagnetic: "Sắt từ",
      critical: "Điểm tới hạn (Tc=2.269)",
      quench: "Làm nguội bậc nhất",
      domain_wall: "Vách domain",
      wolff_critical: "Wolff tới hạn",
      spin_glass: "Thủy tinh spin (J ngẫu nhiên)",
      paramagnetic: "Thuận từ",
      nucleation: "Tạo mầm"
    }
  },

  sandpile: {
    name_vi: "Đống cát Abel",
    category_vi: "Vật lý thống kê",
    desc_vi: "Đống cát Abel 2D với ngưỡng đổ 4, hồi phục tổng thể, theo dõi sự kiện lở và tự tổ chức tới trạng thái tới hạn.",
    explain_vi: "Mỗi ô lưu số hạt; khi một ô đạt ngưỡng z ≥ 4 nó sẽ đổ 4 hạt sang 4 ô lân cận, lan truyền thành đợt lở cát cho tới khi mọi ô đều dưới ngưỡng. Quy luật này có tính Abel (kết quả cuối cùng không phụ thuộc thứ tự đổ) và tự tổ chức hệ về điểm tới hạn, nơi phân bố kích thước đợt lở tuân theo luật lũy thừa không có thang đo riêng. Trên màn hình bạn thấy các mẫu fractal đối xứng nổi lên quanh nguồn hạt, còn chế độ Số lần đổ hiển thị theo thang log tần suất các ô từng đổ. Hãy kéo chuột để thả hạt tại vị trí bất kỳ, cuộn chuột để đổi tốc độ thêm hạt, đổi nguồn hạt giữa tâm, mưa ngẫu nhiên, hai nguồn hay vòng đảo ngược, và thử chế độ đặt lại Điền ngẫu nhiên / Lỗ đảo ngược rồi tăng ngưỡng đổ để xem biến thể đống cát tổng quát.",
    explain_en: "Each cell holds grains and topples whenever z ≥ 4, sending one grain to each of its four neighbors until every cell falls below threshold. Because the relaxation is Abelian and dissipative only at boundaries, the pile self-organizes into a critical state with power-law avalanche sizes and striking scale-invariant patterns. Click and drag to drop grains anywhere, scroll to change the grain rate, switch sources or pattern mode between height and logarithmic topple count, and try pre-filled noise or inverted resets.",
    controls_vi: {
      source: "Nguồn hạt",
      add_rate: "Số hạt mỗi khung hình",
      threshold: "Ngưỡng đổ",
      pattern_mode: "Chế độ hiển thị mẫu",
      seed: "Hạt giống",
      reset_mode: "Chế độ đặt lại",
      avalanche_highlight: "Tô sáng đợt lở cát"
    },
    options_vi: {
      source: {
        center: "Điểm trung tâm",
        random: "Mưa ngẫu nhiên",
        two: "Hai nguồn",
        inverted: "Vòng đảo ngược"
      },
      pattern_mode: {
        height: "Chiều cao cuối cùng",
        topples: "Số lần đổ"
      },
      reset_mode: {
        empty: "Rỗng",
        noise: "Điền ngẫu nhiên",
        inverted: "Lỗ đảo ngược"
      }
    },
    presets_vi: {
      central_point: "Điểm trung tâm",
      random_rain: "Mưa ngẫu nhiên",
      two_sources: "Hai nguồn",
      inverted_hole: "Lỗ đảo ngược",
      avalanche: "Đợt lở cát"
    }
  },

  cloth: {
    name_vi: "Vải lò xo - khối lượng",
    category_vi: "Cơ học",
    desc_vi: "Mô phỏng vải bằng phương pháp Verlet với lò xo kết cấu, cắt và uốn, nhiễu gió, áp suất bơm phồng, xé rách, va chạm sàn/quả cầu/tự va chạm và công cụ con trỏ.",
    explain_vi: "Tấm vải là lưới các nút khối lượng nối với nhau bằng lò xo kết cấu (ngang/dọc), lò xo cắt (chéo) và lò xo uốn (cách 2 ô), cập nhật bằng tích phân Verlet x_{t+1} = 2x_t − x_{t−1} + a·Δt² rồi giải ràng buộc lò xo nhiều vòng lặp. Gió kết hợp dao động nhiễu turbulence tạo hiệu ứng vải phấp phới, áp suất dương đẩy các nút ra xa khối tâm theo pháp tuyến xấp xỉ để bơm phồng như bóng bay, và khi biến dạng vượt ngưỡng xé rách các lò xo bị đứt làm vải rách. Bạn có thể thấy các sợi lò xo đổi màu khi căng, nút ghim màu đồng giữ chặt tấm vải; hãy kéo chuột để kéo vải (hoặc đổi chế độ con trỏ sang xé, thổi gió hay bơm phồng), chuột phải để cắt trực tiếp, bật va chạm mặt sàn, vật cản hình cầu hoặc tự va chạm và thử các kịch bản như Cờ trong bão hay Bơm phồng bóng bay.",
    explain_en: "Cloth nodes are integrated with Verlet stepping and linked by structural, shear, and bend springs solved iteratively, with optional floor, sphere, and self-collision constraints. Parameters like wind turbulence, pressure inflation, and tear strain let the sheet billow, inflate into a balloon, or rip when springs exceed their tear threshold. Drag to grab and pull nodes, switch Pointer Mode to cut, gust, or inflate, right-click to sever springs, and test toggles for collisions or presets like flag_in_storm and balloon_inflate.",
    controls_vi: {
      cols: "Số cột",
      rows: "Số hàng",
      stiffness: "Độ cứng lò xo",
      gravity: "Trọng lực g",
      wind: "Gió",
      turbulence: "Nhiễu gió",
      damping: "Tắt dần",
      pressure: "Áp suất / Bơm phồng",
      tear_strength: "Ngưỡng xé rách",
      iterations: "Số vòng giải ràng buộc",
      floor: "Va chạm mặt sàn",
      obstacle: "Vật cản hình cầu",
      self_collide: "Tự va chạm",
      interaction: "Chế độ con trỏ"
    },
    options_vi: {
      interaction: {
        grab: "Nắm / Kéo",
        cut: "Xé / Cắt",
        gust: "Thổi gió",
        inflate: "Bơm phồng / Áp suất"
      }
    },
    presets_vi: {
      hanging_curtain: "Rèm treo",
      flag_in_wind: "Cờ trong gió",
      pinned_grid: "Lưới ghim góc",
      low_gravity: "Trọng lực thấp",
      stiff_sheet: "Tấm vải cứng",
      flag_in_storm: "Cờ trong bão",
      balloon_inflate: "Bơm phồng bóng bay",
      curtain_drop: "Rèm rơi",
      net_catch: "Lưới hứng",
      torn_strip: "Dải vải rách"
    }
  }
};
