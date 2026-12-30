export const SIM_TRANSLATIONS_4 = {
  em_wave: {
    name_vi: "Sóng điện từ Maxwell 1D",
    category_vi: "Điện từ học",
    desc_vi: "Bộ giải Maxwell FDTD 1D trên lưới Yee cho E_y và B_z với biên hấp thụ Mur, bản điện môi phản xạ/truyền qua, khoang Fabry-Perot và sóng dừng.",
    explain_vi: "Trên màn hình là đồ thị không gian–thời gian của xung điện trường E_y và từ trường B_z lan truyền dọc trục x, kèm dải sáng ở giữa đánh dấu vị trí bản điện môi. Thuật toán FDTD lưới Yee cập nhật lệch pha thời gian cho E_y và B_z theo ∂B_z/∂t = -∂E_y/∂x và ∂E_y/∂t = -(1/ε)∂B_z/∂x với ε = n², nên khi sóng vào bản điện môi có chiết suất n > 1 thì bước sóng co lại và xuất hiện xung phản xạ bên trái cùng xung truyền qua bên phải. Các chỉ số Reflection và Transmission đo tỉ phần năng lượng điện từ hai phía bản, còn biên Mur hấp thụ sóng thoát ra ở hai đầu. Hãy thử kéo chuột để bơm xung Gauss tại vị trí bất kỳ, đổi sang chế độ sóng liên tục hoặc chọn các preset Khoang Fabry-Perot và Sóng dừng để quan sát cộng hưởng và giao thoa nhiều lần phản xạ.",
    explain_en: "A 1D Yee-grid FDTD solver propagates E_y and B_z along x with Mur absorbing boundaries and a central dielectric slab where ε = n². The space-time history at top shows wavelength compression inside the slab along with reflected and transmitted pulses whose energy split is reported by Reflection and Transmission. Try dragging on the canvas to inject a Gaussian pulse, switching to continuous wave mode, or loading fabry_perot and standing_wave presets.",
    controls_vi: {
      source_mode: "Chế độ nguồn",
      pulse_freq: "Tần số xung",
      pulse_width: "Độ rộng xung",
      n_dielectric: "Chiết suất n",
      slab_width: "Độ rộng bản điện môi",
      damping: "Tắt dần",
      dt: "Bước CFL dt",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống"
    },
    options_vi: {
      source_mode: {
        pulse: "Xung Gauss",
        continuous: "Sóng liên tục"
      }
    },
    presets_vi: {
      vacuum_pulse: "Xung trong chân không",
      dielectric_slab: "Bản điện môi",
      fabry_perot: "Khoang Fabry-Perot",
      standing_wave: "Sóng dừng",
      impedance_mismatch: "Lệch trở kháng"
    }
  },

  hydrogen: {
    name_vi: "Quỹ đạo nguyên tử Hydro",
    category_vi: "Lượng tử",
    desc_vi: "Mặt cắt 2D của hàm sóng Hydro |ψ_nlm|² với cầu điều hòa thực, đa thức Laguerre bán kính, tô màu pha và đường nút.",
    explain_vi: "Hình ảnh là mặt cắt 2D của hàm sóng ψ_nlm(r,θ,φ) = R_nl(r)Y_lm(θ,φ), tô màu theo mật độ xác suất |ψ|² và pha dương/âm (đỏ/xanh) kèm đường viền nút trắng. Số lượng tử chính n quyết định mức năng lượng E_n = -13.6/n² eV và bán kính trung bình ⟨r⟩, còn l và m tạo ra các mặt nút góc và dạng lá (s, p, d, f). Khi bật chế độ chồng chập lai, hệ cộng thêm một trạng thái đối tác (n, l±1) tạo vân giao thoa bất đối xứng thể hiện sự phá vỡ đối xứng gương. Hãy kéo chuột để dịch chuyển khung nhìn, cuộn con lăn để phóng to/thu nhỏ, bấm chuột phải để xoay mặt cắt XZ/XY/YZ và thử các preset từ 1s đến 4f.",
    explain_en: "This renders 2D cross-sections of hydrogenic wavefunctions |ψ_nlm|² using radial Laguerre polynomials and real spherical harmonics, with red/blue phase tinting and bright nodal contours. Changing n, l, and m reveals energy levels E_n = -13.6/n² eV, radial/angular nodes, and orbital shapes, while enabling superposition mixes a partner orbital to break symmetry. Drag to pan, scroll to zoom, and right-click to cycle between XZ, XY, and YZ slices.",
    controls_vi: {
      n: "Số lượng tử chính n",
      l: "Số lượng tử quỹ đạo l",
      m: "Số lượng tử từ m",
      slice: "Mặt cắt",
      superposition: "Chồng chập lai",
      phase_mix: "Pha màu / đường nút",
      zoom: "Tỉ lệ / thu phóng (a₀)",
      resolution: "Độ phân giải",
      seed: "Hạt giống"
    },
    options_vi: {
      slice: {
        xz: "Mặt phẳng XZ",
        xy: "Mặt phẳng XY",
        yz: "Mặt phẳng YZ"
      }
    },
    presets_vi: {
      "1s": "Trạng thái cơ bản 1s",
      "2s": "Quỹ đạo 2s",
      "2p": "Quỹ đạo 2p",
      "3d": "Quỹ đạo 3d",
      "4f": "Quỹ đạo 4f",
      hybrid: "Chồng chập lai"
    }
  },

  brownian: {
    name_vi: "Chuyển động Brown & Langevin",
    category_vi: "Thống kê",
    desc_vi: "Hạt Langevin quá tải trong 2D với lực cản, nhiễu nhiệt, bẫy quang học, dòng trôi và tự đẩy, kèm vệt đường đi và đồ thị MSD(t) so với 4Dt.",
    explain_vi: "Các chấm chuyển động là hàng trăm hạt Langevin quá tải thực hiện bước ngẫu nhiên theo phương trình dx = (v_drift - (k/γ)x + v_active)dt + √(2kT/γ)dW. Đường vệt cho thấy chuyển động khuếch tán hỗn loạn với bình phương dịch chuyển trung bình MSD(t) = 4Dt tỉ lệ tuyến tính theo thời gian, trong đó hệ số khuếch tán D = kT/γ. Góc trên bên phải hiển thị đồ thị MSD màu cam so với đường lý thuyết 4Dt màu xanh lam; khi bật bẫy quang học (trap_strength > 0) hạt bị giam quanh tâm và MSD bão hòa thay vì tăng mãi. Hãy thử giữ chuột để tạo xoáy hút hạt về con trỏ, tăng nhiệt độ hoặc thử preset Vật chất chủ động và Bẫy quang học.",
    explain_en: "Particles obey an overdamped 2D Langevin equation balancing drift, harmonic trapping, self-propulsion, and thermal noise √(2kT/γ)dW. Their trails visualize random walks while the inset plots measured MSD(t) in copper against the theoretical 4Dt line in cyan, with D = kT/γ. Hold and drag the pointer to create a swirling attraction, raise temperature or drag, and try the optical_trap and active_matter presets.",
    controls_vi: {
      particle_count: "Số hạt",
      temperature: "Nhiệt độ T",
      drag: "Hệ số cản γ",
      drift_x: "Dòng trôi X",
      drift_y: "Dòng trôi Y",
      trap_strength: "Độ mạnh bẫy quang k",
      active_speed: "Tốc độ tự đẩy",
      trail_length: "Độ dài vệt",
      dt: "Bước thời gian",
      seed: "Hạt giống"
    },
    options_vi: {},
    presets_vi: {
      free_diffusion: "Khuếch tán tự do",
      optical_trap: "Bẫy quang học",
      drift_flow: "Dòng trôi",
      active_matter: "Vật chất chủ động",
      colloid_mix: "Hỗn hợp keo"
    }
  },

  crystal_growth: {
    name_vi: "Mọc tinh thể nhánh cây",
    category_vi: "Hoa văn",
    desc_vi: "Mọc tinh thể nhánh cây giới hạn khuếch tán có dị hướng, suy giảm độ siêu lạnh, sức căng bề mặt và đối xứng 6, 4 hoặc đẳng hướng. Nhấp chuột để gieo tinh thể mới.",
    explain_vi: "Từ một hạt mầm ở giữa, tinh thể phát triển thành cấu trúc nhánh cây (dendrite) lục giác hoặc vuông tùy chế độ đối xứng. Nhiệt độ trường T khuếch tán theo dT/dt = D∇²T và bị hút về giá trị thấp tại bề mặt tinh thể, tạo gradient siêu lạnh quyết định xác suất gắn kết P_attach ~ p(1 + A cos(nθ))·(T_supercool/T_ambient). Khi tăng dị hướng (anisotropy) hoặc giảm khuếch tán, các mũi nhọn phát triển nhanh hơn tạo nhiều nhánh và bông tuyết rõ nét; chế độ xem Tuổi và Độ siêu lạnh cho thấy lịch sử mọc và trường nhiệt. Hãy nhấp chuột vào bất kỳ đâu để gieo thêm mầm tinh thể và thử các preset Bông tuyết, Nhánh cây tinh thể, Băng biển.",
    explain_en: "A seeded crystal grows via stochastic attachment on a 140×140 lattice coupled to a diffusing supercooling field dT/dt = D∇²T, with angular anisotropy (1 + A cos(nθ)) and depletion at the crystal surface. Increasing anisotropy and supercooling produces sharper branched dendrites and snowflakes, while the view selector shows mass, birth age, or the temperature field. Click anywhere to plant additional crystal seeds and compare presets such as snowflake, dendrite, hoarfrost, sea_ice, and coral.",
    controls_vi: {
      anisotropy: "Độ dị hướng",
      supercooling: "Độ siêu lạnh",
      attachment_prob: "Xác suất gắn kết",
      diffusion: "Khuếch tán",
      symmetry: "Đối xứng",
      growth_rate: "Tốc độ mọc",
      time_scale: "Tốc độ thời gian",
      view: "Chế độ xem",
      seed: "Hạt giống"
    },
    options_vi: {
      symmetry: {
        "6": "Lục giác (6 đối xứng)",
        "4": "Vuông (4 đối xứng)",
        none: "Đẳng hướng (Không đối xứng)"
      },
      view: {
        mass: "Khối lượng tinh thể",
        age: "Tuổi tinh thể",
        temperature: "Độ siêu lạnh"
      }
    },
    presets_vi: {
      snowflake: "Bông tuyết",
      dendrite: "Nhánh cây tinh thể",
      hoarfrost: "Sương muối",
      sea_ice: "Băng biển",
      coral: "San hô tinh thể"
    }
  },

  seismic: {
    name_vi: "Sóng đàn hồi địa chấn 2D",
    category_vi: "Địa vật lý",
    desc_vi: "Truyền sóng đàn hồi P-SV trên lưới FDTD vận tốc–ứng suất lệch nửa ô với mặt tự do, vỏ phân tầng, khuếch đại bồn địa, đứt gãy và bài toán Lamb.",
    explain_vi: "Bản đồ nhiệt thể hiện tốc độ chuyển động của đất đá khi sóng địa chấn lan tỏa từ nguồn kích trong môi trường đàn hồi. Bộ giải tích phân hệ phương trình ρ∂v/∂t = ∇·σ và ∂σ/∂t = λ(∇·v)I + μ(∇v + ∇vᵀ) trên lưới so le, tạo ra hai sóng phân biệt: sóng dọc P nhanh hơn (tốc độ vp) và sóng ngang S chậm hơn (tốc độ vs), cùng hiện tượng phản xạ/khúc xạ khi gặp ranh giới lớp có độ tương phản cao. Trong preset basin, vùng đất yếu ở lòng chảo bẫy và khuếch đại biên độ sóng, còn mặt tự do phía trên phản xạ sóng thành dao động mạnh hơn. Hãy nhấp hoặc kéo chuột để kích nguồn sóng mới, cuộn con lăn để chỉnh cường độ và thử các preset layered, basin, fault và lamb.",
    explain_en: "A 2D P-SV staggered-grid velocity-stress FDTD solver integrates ρ∂v/∂t = ∇·σ and the elastic constitutive law to propagate fast compressional P-waves (vp) and slower shear S-waves (vs). The bright field maps wave speed amplitude across a free top surface, absorbing sponge margins, and optional layered crust or low-velocity sedimentary basins that trap and amplify waves. Click or drag to inject pulses, scroll to change source strength, and explore the layered, basin, fault, and lamb presets.",
    controls_vi: {
      preset: "Kịch bản nguồn",
      source_strength: "Cường độ nguồn",
      vp: "Tốc độ sóng P",
      vs: "Tốc độ sóng S",
      layer_depth: "Độ sâu ranh giới lớp",
      layer_contrast: "Tương phản lớp",
      damping: "Tắt dần",
      dt: "Bước thời gian con",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống"
    },
    options_vi: {
      preset: {
        earthquake: "Nguồn điểm động đất",
        layered: "Vỏ phân tầng",
        basin: "Khuếch đại bồn địa",
        fault: "Đứt gãy",
        lamb: "Bài toán Lamb"
      }
    },
    presets_vi: {
      earthquake: "Nguồn điểm động đất",
      layered: "Vỏ phân tầng",
      basin: "Khuếch đại bồn địa",
      fault: "Đứt gãy",
      lamb: "Bài toán Lamb"
    }
  },

  rigid_body: {
    name_vi: "Động lực học vật rắn",
    category_vi: "Cơ học",
    desc_vi: "Phương trình Euler 3D không mô-men ngoài với hướng quaternion, hiệu ứng lật Dzhanibekov, trục quán tính chính và chẩn đoán năng lượng/mô-men động lượng.",
    explain_vi: "Hộp 3D màu đồng quay quanh trọng tâm theo nghiệm tích phân RK4 của phương trình Euler I₁ω̇₁ = (I₂−I₃)ω₂ω₃ + τ₁ và cập nhật hướng bằng quaternion q̇ = ½q ⊗ (0,ω). Ba trục xanh lam là các trục quán tính chính, còn mũi tên trắng là vectơ vận tốc góc ω; khi quay quanh trục có mô-men quán tính trung gian I₂, bất ổn định nhỏ làm vật lật đột ngột 180° (hiệu ứng lật Dzhanibekov) trong khi năng lượng quay và |L| gần như bảo toàn. Tăng mô-men trọng trường tạo mô-men ngoài làm con quay tiến động, còn damping làm tắt dần chuyển động. Hãy kéo chuột trái để xoay góc nhìn, cuộn chuột để thu phóng, giữ chuột phải và kéo để đẩy trực tiếp vectơ ω, hoặc thử các preset.",
    explain_en: "A 3D rigid box evolves via RK4 integration of the torque-free Euler equations and quaternion kinematics, with blue lines marking principal axes and the white arrow showing the angular velocity vector ω. Spinning near the intermediate inertia axis triggers the Dzhanibekov flip while rotational energy and angular momentum magnitude remain conserved. Drag to orbit the camera, scroll to zoom, right-drag to kick ω, or test presets like stable_spin, tumbling_box, and precessing_gyro.",
    controls_vi: {
      inertia1: "Mô-men quán tính I₁",
      inertia2: "Mô-men quán tính I₂",
      inertia3: "Mô-men quán tính I₃",
      spin1: "Tốc độ góc ω₁",
      spin2: "Tốc độ góc ω₂",
      spin3: "Tốc độ góc ω₃",
      damping: "Tắt dần",
      gravity_torque: "Mô-men trọng trường",
      time_scale: "Tốc độ thời gian",
      auto_rotate: "Tự động xoay góc nhìn",
      seed: "Hạt giống"
    },
    options_vi: {},
    presets_vi: {
      dzhanibekov: "Lật Dzhanibekov",
      stable_spin: "Quay ổn định",
      tumbling_box: "Hộp nhào lộn",
      asymmetric_top: "Con quay bất đối xứng",
      precessing_gyro: "Con quay tiến động"
    }
  },

  percolation: {
    name_vi: "Thấm & cụm liên kết",
    category_vi: "Thống kê",
    desc_vi: "Thấm nút/cạnh 2D trên mạng tinh thể với gán nhãn cụm union-find, phát hiện cụm xuyên mạng và ngưỡng tới hạn p_c ~ 0.5927.",
    explain_vi: "Các chấm màu trên lưới 96×96 biểu diễn các nút mạng hoặc cạnh được chiếm giữ với xác suất p, và mỗi cụm liên thông được gán một màu riêng qua thuật toán union-find. Thanh ngang phía dưới đánh dấu vị trí p hiện tại (xanh lá) so với ngưỡng thấm tới hạn p_c ≈ 0.5927 của mạng vuông (vạch đỏ); dưới p_c các cụm nhỏ rời rạc chiếm ưu thế, còn vượt p_c xuất hiện cụm xuyên mạng (tô vàng) nối các biên đối diện. Chế độ invasion mọc cụm theo trọng số ngẫu nhiên thấp nhất kiểu xâm lấn chất lưu, còn chế độ sweep tự động quét p qua lại quanh ngưỡng. Hãy nhấp hoặc kéo chuột trên lưới để bật/tắt ô mạng, kéo thanh Mật độ chiếm giữ p và thử preset Gần ngưỡng tới hạn hoặc Mọc xâm lấn.",
    explain_en: "This simulates 2D site or bond percolation on a 96×96 lattice and labels connected clusters with union-find, highlighting spanning clusters in yellow and the largest cluster in cyan. The bar below compares occupancy p (green tick) against the square-lattice critical threshold p_c ≈ 0.5927 (red tick), where cluster sizes diverge and a spanning cluster emerges. Click or drag on the lattice to toggle sites, adjust Occupancy p, or run invasion growth and continuous p-sweep modes.",
    controls_vi: {
      occupancy: "Mật độ chiếm giữ p",
      seed: "Hạt giống",
      cell_size: "Kích thước ô",
      show_spanning: "Hiển thị cụm xuyên mạng",
      mode: "Chế độ",
      growth_rate: "Tốc độ mọc",
      highlight_largest: "Làm nổi cụm lớn nhất",
      time_scale: "Tốc độ thời gian"
    },
    options_vi: {
      mode: {
        site: "Nút mạng (Site)",
        bond: "Cạnh mạng (Bond)",
        invasion: "Xâm lấn",
        sweep: "Quét p"
      }
    },
    presets_vi: {
      random_site: "Nút ngẫu nhiên",
      spanning: "Cụm xuyên mạng",
      threshold: "Gần ngưỡng tới hạn",
      invasion: "Mọc xâm lấn",
      lattice: "Các cụm mạng tinh thể"
    }
  },

  gpe: {
    name_vi: "Ngưng tụ Bose–Einstein",
    category_vi: "Lượng tử",
    desc_vi: "Phương trình Gross–Pitaevskii 2D giải bằng split-step Fourier. Cấy xoáy lượng tử, soliton tối, mode thở, dao động lưỡng cực và rối lượng tử.",
    explain_vi: "Mật độ màu thể hiện hàm sóng vĩ mô ψ(x,y) của ngưng tụ Bose–Einstein thỏa phương trình phi tuyến i∂ψ/∂t = [-½∇² + g|ψ|² + V(r)]ψ, giải bằng tách bước Fourier (split-step). Thế bẫy điều hòa V(r) giam đám mây nguyên tử ở giữa, tương tác đẩy g|ψ|² làm biên dạng mây, còn các xoáy lượng tử xuất hiện dưới dạng lỗ hổng mật độ tròn kèm xoắn pha 2π quan sát rõ khi chuyển sang chế độ xem Pha. Tiêu tán γ làm giảm năng lượng hệ về trạng thái tĩnh, trong khi soliton tối là vệt tối chạy qua đám mây. Hãy giữ chuột trái để đặt rào thế cục bộ đẩy ngưng tụ, bấm chuột phải để cấy cặp xoáy lưỡng cực (+1/−1) và thử preset Mạng xoáy lượng tử, Soliton tối hay Rối lượng tử.",
    explain_en: "A 2D Gross-Pitaevskii condensate i∂ψ/∂t = [-½∇² + g|ψ|² + V(r)]ψ is integrated via split-step Fourier on a 64×64 periodic domain. Density mode shows quantum vortices as dark phase-winding cores, while Phase mode reveals their 2π phase singularities and soliton/dispersion wavefronts. Left-drag to place a repulsive Gaussian barrier, right-click to imprint a vortex–antivortex dipole, and compare presets like vortex_lattice, dark_soliton, and quantum_turbulence.",
    controls_vi: {
      nonlinearity: "Phi tuyến g",
      harmonic_trap: "Độ mạnh bẫy điều hòa",
      trap_radius: "Bán kính bẫy",
      vortex_count: "Số xoáy",
      dissipation: "Tiêu tán γ",
      dt: "Bước thời gian dt",
      time_scale: "Tốc độ thời gian",
      view_mode: "Chế độ xem",
      seed: "Hạt giống"
    },
    options_vi: {
      view_mode: {
        density: "Mật độ |ψ|²",
        phase: "Pha arg(ψ)"
      }
    },
    presets_vi: {
      vortex_lattice: "Mạng xoáy lượng tử",
      dark_soliton: "Soliton tối",
      breathing_condensate: "Ngưng tụ thở",
      dipole_oscillation: "Dao động lưỡng cực",
      quantum_turbulence: "Rối lượng tử"
    }
  },

  elastic_beam: {
    name_vi: "Oằn dầm đàn hồi",
    category_vi: "Cơ học",
    desc_vi: "Thanh đàn hồi rời rạc biến dạng lớn (elastica) với độ cứng uốn, ràng buộc không giãn, trọng lực, nén đầu, kích đáy và kéo chuột. Mô phỏng võng công-xôn, oằn Euler, dầm cầu và vòm bật.",
    explain_vi: "Thanh đàn hồi gồm các nút rời rạc nối với chiều dài nghỉ cố định, chịu lực uốn đàn hồi theo độ cong bậc hai cùng trọng lực rơi tự do và các ràng buộc chiều dài không giãn. Màu sắc từng đoạn đổi từ xanh lam (thẳng) sang đỏ (cong mạnh) theo độ cong cục bộ, cho thấy rõ điểm tập trung ứng suất. Khi tăng độ nén vượt tải tới hạn Euler trong preset Cột oằn Euler, thanh thẳng đột ngột oằn sang một bên thành mode uốn bậc cao; còn preset Vòm bật cho phép vòm cong bật qua trạng thái lõm khi chịu tải. Hãy kéo trực tiếp một nút của thanh để bẻ cong hoặc thả tay quan sát dao động tắt dần, thử điều chỉnh stiffness, drive_amp và drive_freq để kích cộng hưởng.",
    explain_en: "A discrete inextensible elastica models large-deflection bending with stiffness EI, gravity, end compression, base drive, and pointer dragging. Segment color maps local curvature from blue (straight) to red (high bend), revealing stress concentration and buckling modes past the Euler load. Grab any beam node to bend it manually, vary stiffness, compression, gravity, or harmonic drive amplitude/frequency, and test presets such as cantilever_sag, buckling_column, bridge_span, driven_oscillator, and snap_arch.",
    controls_vi: {
      stiffness: "Độ cứng uốn",
      compression: "Độ nén",
      damping: "Tắt dần",
      gravity: "Trọng lực",
      drive_amp: "Biên độ kích",
      drive_freq: "Tần số kích",
      node_count: "Số nút",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống"
    },
    options_vi: {},
    presets_vi: {
      cantilever_sag: "Võng dầm công-xôn",
      buckling_column: "Cột oằn Euler",
      bridge_span: "Nhịp cầu",
      driven_oscillator: "Dao động cưỡng bức",
      snap_arch: "Vòm bật"
    }
  },

  magnetic_pendulum: {
    name_vi: "Hỗn loạn con lắc từ",
    category_vi: "Hỗn loạn",
    desc_vi: "Quả lắc từ tính 2D chịu lực hút của các nam châm cùng lò xo trọng trường, tắt dần, kích tuần hoàn, vệt quỹ đạo và bản đồ lưu vực phân dạng.",
    explain_vi: "Quả lắc màu kem chuyển động trong trường hút 1/r³ của 2 hoặc 3 nam châm đặt đối xứng quanh tâm, chịu thêm lực kéo đàn hồi về gốc và lực cản nhớt. Phương trình a = -k·pull·r - c·v + Σ s(m_i - r)/(|m_i - r|² + ε²)^(3/2) được tích phân RK4, khiến quả lắc dao động hỗn loạn giữa các nam châm và rất nhạy với điều kiện đầu. Bật Hiển thị lưu vực sẽ tính lưới 24×18 điểm xuất phát tô màu theo nam châm hút cuối cùng, lộ ra đường biên lưu vực phân dạng fractal đặc trưng của hệ hỗn loạn. Hãy nhấp và kéo chuột để thả quả lắc từ vị trí mới với vận tốc ban đầu, thử thay đổi initial_x/initial_y rất nhỏ để thấy phân kỳ nhanh, hoặc thử preset Xoáy cưỡng bức.",
    explain_en: "A damped magnetic pendulum bob experiences an attractive 1/r³ force from three (or two) magnets, a harmonic restoring pull toward the origin, and an optional periodic swirl drive, integrated with RK4. Small changes in initial position or velocity lead to wildly divergent trajectories that eventually settle near different magnets. Enable Show Basins to color the 24×18 grid of initial conditions by final attractor and expose fractal basin boundaries, or drag directly on the canvas to launch the bob.",
    controls_vi: {
      magnet_strength: "Độ mạnh nam châm",
      magnet_radius: "Bán kính đặt nam châm",
      damping: "Tắt dần",
      gravity_pull: "Lực kéo về tâm",
      initial_x: "Vị trí đầu X",
      initial_y: "Vị trí đầu Y",
      trail_length: "Độ dài vệt",
      time_scale: "Tốc độ thời gian",
      show_basins: "Hiển thị lưu vực",
      seed: "Hạt giống"
    },
    options_vi: {},
    presets_vi: {
      three_magnets: "Ba nam châm",
      fractal_basins: "Lưu vực phân dạng",
      two_magnets: "Hai nam châm",
      driven_swirl: "Xoáy cưỡng bức",
      chaotic_swarm: "Hỗn loạn mạnh"
    }
  },

  spin_wave: {
    name_vi: "Sóng spin & magnon",
    category_vi: "Từ học",
    desc_vi: "Chuỗi spin Heisenberg cổ điển 1D tiến hóa theo phương trình Landau–Lifshitz–Gilbert dưới trao đổi, từ trường Zeeman, dị hướng, tắt dần và kích dao động.",
    explain_vi: "Hàng mũi tên từ trục ngang biểu diễn 56 spin đơn vị s_i trong chuỗi 1D, nghiêng theo phương trình Landau–Lifshitz–Gilbert ds_i/dt = -s_i × H_eff - α s_i × (s_i × H_eff). Tương tác trao đổi J giữa các spin lân cận truyền chấn động dưới dạng gói sóng spin (magnon), còn từ trường ngoài B và dị hướng K xác định tần số tiến động Larmor quanh trục z. Thanh chỉ báo phía trên hiển thị từ độ trung bình Mz; trong trạng thái cân bằng hoặc cộng hưởng sắt từ FMR (preset Cộng hưởng sắt từ) các spin tiến động đồng pha, còn damping α kéo chúng thẳng hàng theo từ trường. Hãy kéo chuột dọc chuỗi để xoắn cục bộ các spin, thả ra để xem sóng lan truyền hoặc lật domain wall, cuộn con lăn để tăng/giảm từ trường B và thử preset Thủy tinh spin, Chuỗi phản sắt từ.",
    explain_en: "A 1D Heisenberg chain of 56 unit spins evolves under the Landau-Lifshitz-Gilbert equation with exchange J, Zeeman field B, anisotropy K, damping α, and optional sinusoidal drive. Spin tilts propagate as magnons along the chain while the top bar tracks net magnetization Mz, and domain walls form smooth 180° twist boundaries. Drag along the chain to twist spins locally (release to flip a region), scroll to adjust field B, and try presets like packet, domain_wall, ferromagnetic_resonance, antiferromagnetic, and spin_glass.",
    controls_vi: {
      exchange_j: "Tương tác trao đổi J",
      field_b: "Từ trường B",
      anisotropy: "Dị hướng K",
      damping: "Tắt dần Gilbert α",
      twist_angle: "Góc xoắn cọ chuột",
      drive_freq: "Tần số kích ω",
      drive_amp: "Biên độ kích h",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống"
    },
    options_vi: {},
    presets_vi: {
      packet: "Gói sóng spin",
      domain_wall: "Vách miền từ",
      ferromagnetic_resonance: "Cộng hưởng sắt từ (FMR)",
      antiferromagnetic: "Chuỗi phản sắt từ",
      spin_glass: "Thủy tinh spin"
    }
  },

  mhd: {
    name_vi: "Thủy động lực học từ (MHD)",
    category_vi: "Plasma",
    desc_vi: "MHD không nén được 2D dạng xoáy–từ thông (ω, A) với bộ giải Poisson phổ, khuếch tán nhớt/điện trở và các bài toán plasma cổ điển.",
    explain_vi: "Hình ảnh hiển thị trường plasma 2D tuần hoàn trên lưới 64×64 được tiến hóa từ dạng xoáy–từ thông ω_t + {ψ,ω} = {A,j} + ν∇²ω và A_t + {ψ,A} = η∇²A, với ψ và j giải bằng Poisson phổ FFT. Chế độ xem mặc định là mật độ dòng điện j, còn có thể chuyển sang xoáy động học ω hoặc độ lớn từ trường |B| để theo dõi dòng plasma uốn cong các đường sức từ và tạo dòng điện mỏng. Sự cân bằng giữa nhớt ν, điện trở η và tốc độ Alfvén điều khiển quá trình tái liên kết từ trường và chuyển hóa năng lượng giữa động năng và năng lượng từ, trong khi bảo toàn div B gần như tuyệt đối. Hãy nhấp chuột trái để bơm xoáy và thế từ cùng dấu, bấm chuột phải để bơm ngược dấu, và thử các preset Xoáy Orszag–Tang, Lớp dòng điện mỏng, Bất ổn Kelvin–Helmholtz.",
    explain_en: "A 2D periodic incompressible MHD plasma evolves vorticity ω and magnetic flux A via ω_t + {ψ,ω} = {A,j} + ν∇²ω and A_t + {ψ,A} = η∇²A with a spectral FFT Poisson solver. View modes switch between current density j, vorticity ω, and magnetic field magnitude |B|, showing current sheets, reconnection, and vortex–field coupling. Click left to inject aligned vorticity and flux, right-click for opposite sign, and try presets such as orszag_tang, current_sheet, kelvin_helmholtz, magnetosonic, and taylor_green.",
    controls_vi: {
      resistivity: "Điện trở suất η",
      viscosity: "Độ nhớt ν",
      alfven_speed: "Tốc độ Alfvén",
      dt: "Bước thời gian",
      time_scale: "Tốc độ thời gian",
      view_mode: "Chế độ xem",
      seed: "Hạt giống"
    },
    options_vi: {
      view_mode: {
        current: "Dòng điện j",
        vorticity: "Xoáy ω",
        bmag: "Từ trường |B|"
      }
    },
    presets_vi: {
      orszag_tang: "Xoáy Orszag–Tang",
      current_sheet: "Lớp dòng điện mỏng",
      kelvin_helmholtz: "Bất ổn Kelvin–Helmholtz",
      magnetosonic: "Xung từ âm",
      taylor_green: "Taylor–Green MHD"
    }
  }
};
