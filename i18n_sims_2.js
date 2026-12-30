export const SIM_TRANSLATIONS_2 = {
  boids: {
    name_vi: "Đàn chim Boids (Flocking)",
    category_vi: "Nổi lên (Emergence)",
    desc_vi: "Mô phỏng đàn chim theo mô hình Reynolds với tách đàn, đồng hướng, kết tụ và điểm hút/đẩy tương tác.",
    explain_vi: "Mỗi con chim (boid) chỉ nhìn thấy các cá thể lân cận trong bán kính tầm nhìn, nhưng cả đàn vẫn tự tổ chức thành các luồng bay uốn lượn không có thủ lĩnh. Lực điều khiển gồm ba thành phần: tách đàn khi quá gần (dưới 45% tầm nhìn), đồng hướng theo hướng bay trung bình của hàng xóm, và kết tụ về tâm cụm lân cận; tốc độ bị kẹp trong khoảng 35%–100% tốc độ tối đa. Chỉ số trật tự φ đo độ đồng hướng toàn đàn, tăng lên khi tăng Alignment hoặc tầm nhìn và giảm khi tăng Separation. Hãy thử kéo chuột để tạo lực hút (chuột trái) hoặc lực đẩy (chuột phải), cuộn chuột đổi cường độ, và chuyển kịch bản Xoáy lốc hay Đàn tách đôi để xem cấu trúc đàn thay đổi rõ rệt.",
    explain_en: "Each boid only senses neighbors within its vision radius yet the flock self-organizes through separation, alignment, and cohesion without a leader. Speed is clamped between 35% and 100% of max speed, and the global order parameter φ tracks how aligned the whole flock is. Drag left to attract or right to repel boids, scroll to adjust strength, and try the Vortex or Split Flock presets.",
    controls_vi: {
      count: "Số lượng boids",
      separation: "Tách đàn",
      alignment: "Đồng hướng",
      cohesion: "Kết tụ",
      vision_radius: "Bán kính tầm nhìn",
      max_speed: "Tốc độ tối đa",
      trail_length: "Độ dài vệt bay",
      wrap: "Gói biên (vòng tuần hoàn)"
    },
    options_vi: {},
    presets_vi: {
      murmuration: "Đàn chim vỗ cánh",
      vortex: "Xoáy lốc",
      predator: "Kẻ săn mồi / Điểm hút",
      split: "Đàn tách đôi",
      swarm: "Bầy dày đặc"
    }
  },
  kuramoto: {
    name_vi: "Đồng bộ hóa Kuramoto",
    category_vi: "Nổi lên (Emergence)",
    desc_vi: "Các bộ dao động pha ghép nối trên vòng tròn; tự đồng bộ và động lực của tham số trật tự.",
    explain_vi: "Mỗi bộ dao động có tần số riêng ω_i và pha θ_i chạy trên vòng tròn; chúng ảnh hưởng nhau qua lực sin(θ_j − θ_i) tỉ lệ với hệ số ghép K. Khi K đủ lớn vượt ngưỡng tới hạn so với độ lệch tần số, các pha khóa vào nhau và tham số trật tự r = |Σ e^{iθ_j}|/N tiến gần 1, thể hiện bằng mũi tên vàng ở tâm. Khi K nhỏ, r dao động quanh 0 và mỗi điểm giữ màu pha riêng của mình. Thử tăng K dần qua kịch bản Chuyển pha tới hạn, đổi cấu trúc ghép nối sang Vòng tròn để thấy sóng lan truyền hoặc trạng thái chimera, và kéo chuột trên vòng tròn để đẩy pha các dao động gần đó.",
    explain_en: "Phase oscillators with spread natural frequencies couple through sin(θ_j − θ_i); above a critical coupling K they lock in phase and the order parameter r rises toward 1. Switching topology to Ring produces traveling waves and chimera-like coexistence of synchronized and drifting groups. Drag on the ring to perturb nearby oscillator phases and compare the Desynchronized, Critical, and Synchronized presets.",
    controls_vi: {
      count: "Số dao động",
      coupling: "Hệ số ghép K",
      freq_spread: "Độ lệch tần số",
      topology: "Cấu trúc ghép nối",
      dt: "Bước thời gian",
      trail: "Hiện dải băng pha",
      show_phase: "Hiện kim chỉ pha",
      seed: "Hạt giống ngẫu nhiên"
    },
    options_vi: {
      topology: {
        all: "Mọi cặp (All-to-All)",
        ring: "Vòng tròn (Ring)",
        random: "Đồ thị ngẫu nhiên"
      }
    },
    presets_vi: {
      desync: "Mất đồng bộ",
      critical: "Chuyển pha tới hạn",
      sync: "Đồng bộ hoàn toàn",
      traveling: "Sóng lan truyền",
      chimera: "Trạng thái chimera"
    }
  },
  rayoptics: {
    name_vi: "Phòng thí nghiệm quang hình học",
    category_vi: "Quang học",
    desc_vi: "Truy vết tia sáng 2D: gương cầu, thấu kính mỏng, khúc xạ Snell và tán sắc lăng kính.",
    explain_vi: "Chương trình truy vết từng tia hình học qua thấu kính mỏng (dùng công thức 1/f = 1/do + 1/di), gương lõm parabol theo định luật phản xạ, và lăng kính theo định luật Snell n1 sin θ1 = n2 sin θ2. Trong chế độ lăng kính, chiết suất phụ thuộc bước sóng theo tham số độ tán sắc nên các tia màu bị bẻ lệch khác nhau tạo dải quang phổ. Ở chế độ phản xạ toàn phần, tia đi từ môi trường chiết suất 1,50 sang không khí và bị phản xạ hoàn toàn khi góc tới vượt góc tới hạn khoảng 41,8°. Hãy kéo điểm vàng của thấu kính/gương hoặc nhấp vào nền để di chuyển nguồn sáng, rồi điều chỉnh tiêu cự thấu kính, độ cong gương và độ tán sắc để quan sát tiêu điểm và độ tách màu.",
    explain_en: "Rays are traced geometrically through a thin lens using 1/f = 1/do + 1/di, off a parabolic concave mirror via reflection, and through a prism using Snell's law with wavelength-dependent index for dispersion. Total internal reflection occurs past the critical angle (about 41.8° for n = 1.5). Drag the lens/mirror marker or click the canvas to move the light source and adjust focal length, curvature, or dispersion.",
    controls_vi: {
      scene: "Cảnh mô phỏng",
      ray_count: "Số tia sáng",
      dispersion: "Độ tán sắc",
      lens_focal: "Tiêu cự thấu kính",
      mirror_curvature: "Độ cong gương",
      bounces: "Số lần phản xạ tối đa",
      show_normals: "Hiện pháp tuyến"
    },
    options_vi: {
      scene: {
        convex_lens: "Hội tụ qua thấu kính lồi",
        concave_mirror: "Gương cầu lõm",
        prism: "Tán sắc cầu vồng qua lăng kính",
        tir: "Phản xạ toàn phần",
        bench: "Bàn thí nghiệm thấu kính"
      }
    },
    presets_vi: {
      convex_lens: "Hội tụ qua thấu kính lồi",
      concave_mirror: "Gương cầu lõm",
      prism: "Tán sắc cầu vồng qua lăng kính",
      tir: "Phản xạ toàn phần",
      bench: "Bàn thí nghiệm thấu kính"
    }
  },
  dla: {
    name_vi: "Kết tụ giới hạn khuếch tán (DLA)",
    category_vi: "Tăng trưởng",
    desc_vi: "Các hạt bước ngẫu nhiên dính vào cụm khi chạm, tạo cấu trúc phân dạng; gồm DLA hướng tâm, dạng cây, Eden, thấm ngẫu nhiên và DLA có định hướng.",
    explain_vi: "Các hạt đi bộ ngẫu nhiên từ ngoài vào và dính lại khi chạm lân cận 4 phía với xác suất p, tạo nên cụm phân dạng có số chiều fractal Df xấp xỉ 1.7 trong DLA 2D. Chế độ Tăng trưởng Eden bồi thêm vào biên với xác suất dính, Thấm ô ngẫu nhiên thêm ô ngẫu nhiên kề cụm, còn DLA có định hướng thiên lệch bước đi về phía hạt giống để tạo cấu trúc thẳng hơn. Có thể đổi chế độ hiển thị giữa thời gian sinh trưởng, mật độ cục bộ và mã nhánh, đồng thời nhấp chuột trái để đặt hạt giống mới hoặc kéo giữ chuột trái để tự vẽ cụm.",
    explain_en: "Random-walk particles stick upon touching a 4-neighbor occupied cell with probability p, growing fractal aggregates with characteristic fractal dimension. Other modes include Eden boundary growth, site percolation, and biased directed DLA. Click to relocate the seed, drag with left mouse to paint occupied cells, and switch View Mode between growth time, local density, and branch ID.",
    controls_vi: {
      mode: "Chế độ tăng trưởng",
      walkers_per_frame: "Số hạt bước mỗi khung hình",
      stick_probability: "Xác suất dính",
      view: "Chế độ hiển thị",
      seed: "Hạt giống ngẫu nhiên"
    },
    options_vi: {
      mode: {
        radial: "DLA hướng tâm",
        tree: "DLA dạng cây",
        eden: "Tăng trưởng Eden",
        percolation: "Thấm ô ngẫu nhiên",
        directed: "DLA có định hướng"
      },
      view: {
        time: "Thời gian tăng trưởng",
        density: "Mật độ cục bộ",
        id: "Mã cụm / nhánh"
      }
    },
    presets_vi: {
      dla_radial: "DLA hướng tâm",
      dla_tree: "DLA dạng cây",
      eden_growth: "Tăng trưởng Eden",
      percolation: "Thấm ngẫu nhiên",
      directed_dla: "DLA có định hướng"
    }
  },
  orbital3d: {
    name_vi: "Cơ học quỹ đạo 3D",
    category_vi: "Hấp dẫn",
    desc_vi: "Phòng thí nghiệm quỹ đạo 3D tương tác với camera phối cảnh, tích phân leapfrog bảo toàn năng lượng và vệt quỹ đạo 3D. Kéo để xoay góc nhìn, cuộn để thu phóng.",
    explain_vi: "Hệ N thiên thể tương tác qua lực hấp dẫn Newton có làm mềm khoảng cách ε để tránh kỳ dị khi va chạm sát nhau. Bộ tích phân leapfrog đối xứng (kick–drift–kick) giữ tổng năng lượng ổn định lâu dài, thể hiện qua chỉ số trôi năng lượng rất nhỏ khi bước thời gian đủ nhỏ. Các preset minh họa nhiều cấu hình nổi tiếng: hệ Mặt Trời, sao đôi, nghiệm ba vật hình số 8, tiểu hành tinh Trojan ở điểm Lagrange L4/L5, và các hành tinh quỹ đạo nghiêng 3D. Hãy kéo chuột để xoay yaw/pitch, cuộn chuột để thu phóng, và thử thay đổi hằng số hấp dẫn G, độ làm mềm ε hoặc bước thời gian dt để xem ổn định quỹ đạo thay đổi thế nào.",
    explain_en: "An N-body symplectic leapfrog integrator advances softened Newtonian gravity, keeping total energy drift small over long orbits. Presets include the Solar System, binary stars, the figure-eight three-body choreography, L4/L5 Trojan asteroids, and inclined planetary orbits. Drag to rotate the 3D camera, scroll to zoom, and tune gravity, softening, or timestep to see how orbital stability responds.",
    controls_vi: {
      preset: "Kịch bản",
      count: "Số hành tinh / thiên thể",
      gravity: "Hằng số hấp dẫn G",
      softening: "Độ làm mềm ε",
      dt: "Bước thời gian",
      time_scale: "Tốc độ mô phỏng",
      trail_length: "Độ dài vệt quỹ đạo",
      yaw: "Góc xoay camera (Yaw)",
      pitch: "Góc ngẩng camera (Pitch)",
      zoom: "Thu phóng camera",
      auto_rotate: "Tự động xoay"
    },
    options_vi: {
      preset: {
        solar_system_3d: "Hệ Mặt Trời 3D",
        binary_stars: "Sao đôi",
        figure_eight_3d: "Quỹ đạo hình số 8 3D",
        trojan_asteroids: "Tiểu hành tinh Trojan L4/L5",
        inclined_planets: "Các hành tinh nghiêng quỹ đạo"
      }
    },
    presets_vi: {
      solar_system_3d: "Hệ Mặt Trời 3D",
      binary_stars: "Sao đôi",
      figure_eight_3d: "Quỹ đạo hình số 8 3D",
      trojan_asteroids: "Tiểu hành tinh Trojan L4/L5",
      inclined_planets: "Các hành tinh nghiêng quỹ đạo"
    }
  },
  electrostatic: {
    name_vi: "Tĩnh điện 2D",
    category_vi: "Điện từ học",
    desc_vi: "Bộ giải Poisson/Laplace 2D bằng phương pháp lặp SOR. Nhấp trái để đặt hoặc kéo điện tích, nhấp phải để bật/tắt ô dẫn điện nối đất.",
    explain_vi: "Lưới 128×96 giải phương trình Poisson ∇²φ = −ρ/ε₀ bằng phương pháp giãn liên tiếp (SOR) với hệ số ω = 1.85, rồi suy ra điện trường E = −∇φ và năng lượng trường U = ½∫|E|² dA. Các ô dẫn điện giữ thế cố định nên biên kim loại tự phân bố lại đường sức, ví dụ lồng Faraday che chắn hoàn toàn điện tích bên trong. Nhấp trái để thêm hoặc kéo điện tích dương, giữ chuột phải để tạo/xóa ô dẫn điện nối đất, và chuyển chế độ hiển thị giữa thế năng, độ lớn điện trường và các dải đẳng thế; bật đối xứng gương để phản chiếu điện tích qua trục giữa.",
    explain_en: "A 128×96 grid relaxes ∇²φ = −ρ/ε₀ via SOR sweeps, then derives E = −∇φ and field energy U = ½∫|E|² dA. Grounded conductor cells lock the potential, demonstrating capacitor field concentration and Faraday-cage shielding. Left-drag to place or move charges, right-drag to toggle grounded conductors, and switch between potential, field magnitude, and equipotential band views.",
    controls_vi: {
      preset: "Cấu hình mẫu",
      charge_strength: "Cường độ điện tích",
      potential_mode: "Chế độ hiển thị",
      solver_iterations: "Số vòng lặp SOR mỗi bước",
      show_vectors: "Hiện vector điện trường",
      symmetry: "Đối xứng gương",
      seed: "Hạt giống ngẫu nhiên"
    },
    options_vi: {
      preset: {
        dipole: "Lưỡng cực",
        capacitor: "Tụ điện",
        quadrupole: "Tứ cực",
        faraday_cage: "Lồng Faraday",
        point_pair: "Cặp điện tích điểm"
      },
      potential_mode: {
        potential: "Thế năng",
        field: "Độ lớn điện trường",
        equipotential: "Dải đẳng thế"
      }
    },
    presets_vi: {
      dipole: "Lưỡng cực",
      capacitor: "Tụ điện",
      quadrupole: "Tứ cực",
      faraday_cage: "Lồng Faraday",
      point_pair: "Cặp điện tích điểm"
    }
  },
  sph: {
    name_vi: "Hạt lỏng SPH",
    category_vi: "Chất lưu",
    desc_vi: "Thủy động lực học hạt mịn 2D (SPH) với hạt nhân Poly6 cho mật độ, Spiky cho áp suất và độ nhớt trên lưới băm không gian.",
    explain_vi: "Chất lỏng được rời rạc hóa thành các hạt tương tác trong bán kính làm mịn h: mật độ tính bằng hạt nhân Poly6, áp suất sinh từ độ chênh mật độ so với mật độ nghỉ, còn lực đẩy áp suất dùng gradient hạt nhân Spiky và lực ma sát nhớt làm tắt chuyển động tương đối. Các hạt va chạm đàn hồi nhẹ với thành hộp và chịu trọng lực, tạo ra hiện tượng sóng, bắn tóe và dòng chảy. Hãy kéo chuột để khuấy chất lỏng, cuộn chuột để tăng/giảm trọng lực, và thử các kịch bản Vỡ đập, Giọt nước va chạm, Đài phun nước hay Va chạm hai cụm nước; tăng độ nhớt để thấy dòng chảy sánh hơn hoặc tăng độ cứng để chất lỏng khó nén hơn.",
    explain_en: "Particles compute density with a Poly6 kernel and pressure forces from a Spiky gradient over a spatial hash grid, plus pairwise viscosity and gravity. The free surface naturally breaks, splashes, and sloshes inside the box. Drag to stir the fluid, scroll to change gravity, and try Dam Break, Droplet Impact, Fountain, or Two Cluster Collision presets.",
    controls_vi: {
      preset: "Kịch bản",
      particle_count: "Số hạt",
      smoothing_radius: "Bán kính làm mịn h",
      stiffness: "Độ cứng (Stiffness)",
      viscosity: "Độ nhớt",
      gravity: "Trọng lực",
      dt: "Bước thời gian",
      time_scale: "Tốc độ mô phỏng",
      damping: "Hệ số cản"
    },
    options_vi: {
      preset: {
        dam_break: "Vỡ đập",
        droplet_impact: "Giọt nước va chạm",
        fountain: "Đài phun nước",
        wave_pool: "Bể sóng",
        two_cluster: "Va chạm hai cụm nước"
      }
    },
    presets_vi: {
      dam_break: "Vỡ đập",
      droplet_impact: "Giọt nước va chạm",
      fountain: "Đài phun nước",
      wave_pool: "Bể sóng",
      two_cluster: "Va chạm hai cụm nước"
    }
  },
  physarum: {
    name_vi: "Nấm nhầy Physarum",
    category_vi: "Nổi lên (Emergence)",
    desc_vi: "Hàng nghìn tác nhân nấm nhầy cảm nhận chất dẫn dụ ở ba hướng, rẽ về phía vệt mạnh nhất, tiết pheromone và khuếch tán trên lưới tuần hoàn.",
    explain_vi: "Mỗi tác nhân cảm nhận nồng độ vệt hóa chất ở phía trước, bên trái và bên phải (cách góc sensor_angle, lệch khoảng sensor_offset) rồi rẽ theo hướng có vệt mạnh hơn. Sau khi di chuyển, tác nhân tiết thêm pheromone; trường vệt liên tục được làm mờ theo hạt nhân 3×3 và suy giảm theo thời gian, tạo vòng phản hồi dương khuếch đại các đường mòn tối ưu. Kết quả là mạng lưới mạch giao thông tự tổ chức, cụm kết tụ hoặc các vòng xoáy tùy tham số. Hãy giữ chuột trái để rải chất dẫn dụ, giữ chuột phải để xua đuổi tác nhân, cuộn chuột đổi bán kính cường độ, và thử kịch bản Giải mê cung hay Xoáy lốc.",
    explain_en: "Agents sample the pheromone trail at forward, left, and right sensors and steer by a fixed turn angle toward the strongest reading, then deposit more trail. Diffusion and decay on a toroidal grid sharpen positive feedback into transport networks, aggregates, or vortices. Hold left mouse to add attractant, right mouse to repel, scroll to adjust strength, and try the Maze Solver or Swirl presets.",
    controls_vi: {
      agent_count: "Số tác nhân",
      sensor_angle_deg: "Góc cảm biến",
      sensor_offset: "Khoảng cách cảm biến",
      turn_angle_deg: "Góc rẽ",
      move_speed: "Tốc độ di chuyển",
      deposit_amount: "Lượng pheromone tiết ra",
      decay_rate: "Tốc độ suy giảm",
      diffusion_rate: "Tốc độ khuếch tán"
    },
    options_vi: {},
    presets_vi: {
      network: "Mạng lưới",
      aggregation: "Kết tụ",
      maze: "Giải mê cung",
      swirl: "Xoáy lốc",
      two_blobs: "Hai cụm khuẩn lạc"
    }
  },
  lenia: {
    name_vi: "Tự động thể liên tục Lenia",
    category_vi: "Hoa văn",
    desc_vi: "Tự động thể di động liên tục Lenia 2D. Hạt nhân vòng bán kính chuẩn hóa được tích chập với trường sự sống trên biên tuần hoàn, hàm tăng trưởng Gauss tạo hoa văn tự tổ chức mượt mà. Vẽ sự sống bằng con trỏ.",
    explain_vi: "Trường sự sống A(x,y) trong [0,1] được cập nhật mỗi bước bằng cách tích chập với hạt nhân vòng tròn có đỉnh tại R/2 và độ rộng 0.15R, sau đó đưa qua hàm tăng trưởng Gauss 2·exp(−((u−μ)/σ)²)−1. Tham số μ là ngưỡng tiềm năng trung bình mà sinh vật hướng tới, còn σ điều khiển độ dung sai; khi u gần μ vùng đó tăng trưởng, xa μ thì thoái hóa. Đây là phiên bản liên tục của Game of Life tạo ra các sinh vật bơi như Orbium, Tàu lượn hay hoa văn mê cung. Hãy giữ chuột trái để vẽ thêm sự sống, cuộn chuột để đổi bán kính cọ, và thử thay đổi μ, σ, bán kính hạt nhân R hoặc các kịch bản Các vòng tròn, Bong bóng, Mê cung.",
    explain_en: "Lenia updates a continuous life field by convolving it with a normalized radial ring kernel peaked at R/2 and applying the Gaussian growth rule 2·exp(−((u−μ)/σ)²)−1. Tuning μ and σ selects which local densities grow, yielding self-propelled Orbium-like creatures, gliders, rings, or maze textures. Paint directly with left-drag, scroll to resize the brush, and experiment with kernel radius and growth parameters.",
    controls_vi: {
      mu: "Tâm tăng trưởng μ",
      sigma: "Độ rộng tăng trưởng σ",
      kernel_radius: "Bán kính hạt nhân R",
      dt: "Bước thời gian dt",
      time_scale: "Tốc độ thời gian",
      init_mode: "Mẫu gieo ban đầu",
      seed: "Hạt giống ngẫu nhiên",
      brush_radius: "Bán kính cọ vẽ"
    },
    options_vi: {
      init_mode: {
        orbium: "Orbium",
        glider: "Tàu lượn (Glider)",
        multi: "Nhiều Orbium",
        rings: "Các vòng tròn",
        bubbles: "Bong bóng",
        maze: "Mê cung",
        blobs: "Cụm ngẫu nhiên"
      }
    },
    presets_vi: {
      orbium: "Orbium",
      glider: "Tàu lượn (Glider)",
      multi_orbium: "Nhiều Orbium",
      rings: "Các vòng tròn",
      bubbles: "Bong bóng",
      maze: "Mê cung"
    }
  },
  blackhole: {
    name_vi: "Thấu kính hấp dẫn lỗ đen",
    category_vi: "Hấp dẫn",
    desc_vi: "Bẻ cong tia sáng Schwarzschild từng pixel: bóng tối, vòng photon, vòng Einstein, thấu kính nền sao và đĩa bồi tụ có hiệu ứng Doppler.",
    explain_vi: "Mỗi pixel truy ngược tia sáng về vô cực theo xấp xỉ thấu kính Schwarzschild: tia có tham số va chạm nhỏ hơn bán kính tới hạn b_crit = (3√3/2)Rs ≈ 2.598 Rs bị hút vào bóng tối, còn bên ngoài bị lệch góc α ≈ 4Rs/b làm ảnh nền sao biến dạng thành vòng Einstein. Vòng photon sáng rực xuất hiện sát mép bóng tối, còn đĩa bồi tụ nghiêng theo tham số độ nghiêng đĩa với hiệu ứng tăng sáng Doppler (phía tiến về người xem sáng hơn) và dịch màu. Kéo chuột để dịch khung hình, cuộn chuột để thu phóng, và thử các kịch bản Vòng Einstein, Đĩa bồi tụ hay Lỗ đen đôi để thấy hai lỗ đen bẻ cong nền sao lẫn nhau.",
    explain_en: "Each pixel bends a background ray using a Schwarzschild lensing approximation: rays inside b_crit = (3√3/2)Rs fall into the shadow, while outer rays deflect by α ≈ 4Rs/b to form Einstein rings and distorted starfields. A photon ring hugs the shadow edge, and the tilted accretion disk shows Doppler beaming and color shift between approaching and receding sides. Drag to pan, scroll to zoom, and try the Einstein Ring, Accretion Disk, or Binary Black Hole presets.",
    controls_vi: {
      mass: "Khối lượng (Rs)",
      disk_intensity: "Độ sáng đĩa bồi tụ",
      disk_tilt: "Độ nghiêng đĩa",
      starfield_density: "Mật độ nền sao",
      camera_zoom: "Thu phóng camera",
      color_shift: "Dịch chuyển Doppler",
      photon_ring: "Vòng photon",
      seed: "Hạt giống ngẫu nhiên"
    },
    options_vi: {},
    presets_vi: {
      starfield_lens: "Thấu kính nền sao",
      einstein_ring: "Vòng Einstein",
      accretion_disk: "Đĩa bồi tụ",
      binary_blackhole: "Lỗ đen đôi",
      extreme_shadow: "Bóng tối cực đoan"
    }
  },
  traffic: {
    name_vi: "Giao thông ô tô (CA Nagel–Schreckenberg)",
    category_vi: "Hệ phức hợp",
    desc_vi: "Tự động thể giao thông đa làn trên đường vành đai theo mô hình Nagel–Schreckenberg với xe tự lái, chuyển làn và tắc nghẽn ma.",
    explain_vi: "Mỗi bước thời gian, xe tăng tốc tối đa thêm 1 đơn vị nhưng bị giới hạn bởi khoảng trống phía trước, rồi ngẫu nhiên giảm tốc với xác suất brake_prob (xe tự lái chỉ giảm 30% xác suất này). Trên đường vành đai dài 160 ô mỗi làn, khi mật độ vượt ngưỡng tới hạn, dòng xe đột ngột sụp thành các đợt tắc nghẽn lan ngược chiều xe chạy dù không có chướng ngại thật. Kịch bản Tắc nghẽn ma đặt một xe tai nạn đứng yên (màu đỏ) giữa đường để minh họa cách sóng kẹt xe hình thành phía sau nó. Hãy nhấp chuột để thêm hoặc xóa xe, kéo thanh mật độ và xác suất phanh để xem biểu đồ cơ bản của dòng giao thông, hoặc bật hỗn hợp xe tự lái để thấy chúng giảm tắc nghẽn.",
    explain_en: "A multi-lane ring-road Nagel–Schreckenberg cellular automaton accelerates cars up to v_max, limits speed to the gap ahead, and applies stochastic braking (only 30% as often for autonomous vehicles). Beyond a critical density, stop-and-go phantom jams emerge and propagate backward around the ring even without bottlenecks. Click to add or remove cars, sweep density and brake probability, and compare the Free Flow, Critical Density, Traffic Jam, and Phantom Jam presets.",
    controls_vi: {
      density: "Mật độ xe",
      v_max: "Tốc độ tối đa",
      brake_prob: "Xác suất phanh ngẫu nhiên",
      lanes: "Số làn đường",
      autonomous_fraction: "Tỉ lệ xe tự lái",
      lane_change: "Cho phép chuyển làn",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống ngẫu nhiên"
    },
    options_vi: {},
    presets_vi: {
      free_flow: "Dòng thông thoáng",
      critical_density: "Mật độ tới hạn",
      traffic_jam: "Ùn tắc giao thông",
      autonomous_mix: "Hỗn hợp xe tự lái",
      phantom_jam: "Tắc nghẽn ma"
    }
  },
  epidemic: {
    name_vi: "Mô phỏng dịch bệnh SIR không gian",
    category_vi: "Hệ phức hợp",
    desc_vi: "Tự động thể dịch bệnh SIR/SEIR không gian (S/I/R/V). Kéo chuột trái để lây nhiễm; kéo chuột phải để cách ly (hồi phục).",
    explain_vi: "Mỗi ô trên lưới tuần hoàn ở trạng thái nhạy cảm (S), nhiễm (I), hồi phục (R) hoặc đã tiêm chủng (V); ô S lân cận 4 phía của I bị lây với xác suất 1 − (1 − β)^k tùy theo số hàng xóm nhiễm. Người nhiễm sẽ hồi phục sau recovery_steps bước, còn mức độ di chuyển thực hiện các lần hoán đổi ngẫu nhiên sang ô lân cận để mô phỏng đi lại, làm bệnh lan nhanh hơn. Hệ thống hiển thị R0, Reff và ngưỡng miễn dịch cộng đồng 1 − 1/R0; bật tái nhiễm cho phép người hồi phục trở lại nhạy cảm và tạo đợt sóng thứ hai. Hãy kéo chuột trái để gieo ổ dịch, kéo chuột phải để cách ly vùng nhiễm, cuộn chuột đổi kích thước cọ, và so sánh kịch bản Tiêm chủng cao với Tâm siêu lây nhiễm.",
    explain_en: "A toroidal lattice models S, I, R, and vaccinated V cells, where susceptible neighbors of infected cells contract the disease with probability 1 − (1 − β)^k and recover after a fixed number of steps. Random mobility swaps between adjacent cells mix the population and accelerate spatial spread, while Reinfection allows recovered cells to become susceptible again for a second wave. Left-drag to infect, right-drag to isolate (recover), scroll to resize the brush, and compare High Vaccination with Superspreader Hub.",
    controls_vi: {
      transmission: "Xác suất lây truyền",
      recovery_steps: "Thời gian hồi phục",
      mobility: "Mức độ di chuyển",
      vaccination: "Tỉ lệ tiêm chủng",
      initial_infected: "Số ca nhiễm ban đầu",
      reinfection: "Tái nhiễm",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống ngẫu nhiên"
    },
    options_vi: {},
    presets_vi: {
      covid_wave: "Đợt dịch kiểu COVID",
      fast_flu: "Cúm lây nhanh",
      high_vaccination: "Tiêm chủng cao",
      superspreader: "Tâm siêu lây nhiễm",
      second_wave: "Đợt sóng thứ hai / Tái nhiễm"
    }
  }
};
