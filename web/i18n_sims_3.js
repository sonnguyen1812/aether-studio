export const SIM_TRANSLATIONS_3 = {
  galton: {
    name_vi: "Bàn Galton & Monte Carlo",
    category_vi: "Thống kê",
    desc_vi: "Bi rơi qua lưới chốt tam giác với xác suất lệch trái/phải, tích tụ thành biểu đồ nhị thức kèm đường cong chuẩn lý thuyết; có thêm chế độ Monte Carlo ước lượng Pi và bước nhảy ngẫu nhiên 2D.",
    explain_vi: "Những viên bi rơi qua từng hàng chốt rồi tách ngẫu nhiên sang trái hoặc phải, sau nhiều hàng sẽ tích thành cột biểu đồ cao nhất ở giữa. Về mặt toán học, mỗi viên bi thực hiện các phép thử Bernoulli độc lập với xác suất lệch phải bằng tham số độ lệch, nên phân bố cuối cùng tuân theo phân bố nhị thức B(k) = C(n,k) p^k (1-p)^(n-k) và tiến gần đường cong Gauss khi số hàng và số bi đủ lớn. Chế độ Monte Carlo Pi rải điểm ngẫu nhiên trong hình vuông [-1, 1]² rồi ước lượng Pi = 4 × (số điểm trong đường tròn / tổng số điểm), còn chế độ 2D Random Walk cho 8 hạt bước ngẫu nhiên theo hướng bất kỳ. Hãy thử tăng độ lệch phải lên khoảng 0,68 để thấy đỉnh dịch sang phải, hoặc chuyển sang preset Monte Carlo Pi và nhấn giữ chuột để bơm thêm điểm vào vùng chọn.",
    explain_en: "Balls cascade through a triangular peg grid with Bernoulli left/right deflections, forming a binomial histogram that converges to the theoretical normal curve. Alternate modes estimate Pi via Monte Carlo sampling inside a unit circle or simulate 2D random walks. Increase right bias to shift the peak, or switch to the Monte Carlo Pi preset and click to inject sampled points.",
    controls_vi: {
      rows: "Số hàng chốt",
      balls_per_frame: "Bi mỗi khung hình",
      bias: "Thiên vị sang phải",
      speed: "Tốc độ rơi",
      show_curve: "Hiện đường cong chuẩn",
      mode: "Chế độ",
      seed: "Hạt giống (Seed)"
    },
    options_vi: {
      mode: {
        galton: "Bàn Galton",
        monte_carlo_pi: "Monte Carlo tính Pi",
        random_walk: "Bước nhảy ngẫu nhiên 2D"
      }
    },
    presets_vi: {
      fair: "Bàn Galton cân bằng",
      biased: "Bàn lệch phải",
      wide: "Bàn rộng nhiều hàng",
      gaussian: "Khớp phân bố Gauss",
      monte_carlo_pi: "Monte Carlo ước lượng Pi"
    }
  },

  hard_disks: {
    name_vi: "Động lực học phân tử đĩa cứng",
    category_vi: "Thống kê",
    desc_vi: "Khí đĩa cứng 2D với va chạm đàn hồi giữa các đĩa và thành hộp, điều nhiệt bằng co giãn vận tốc, kèm biểu đồ phân bố tốc độ đối chiếu phân bố Maxwell-Boltzmann 2D.",
    explain_vi: "Các đĩa cứng chuyển động va chạm đàn hồi với nhau và với thành hộp, màu sắc biểu thị tốc độ từ xanh (chậm) sang đồng (nhanh). Khi hai đĩa cùng khối lượng va chạm, xung lực theo pháp tuyến trao đổi thành phần vận tốc vuông góc nên động lượng và động năng được bảo toàn, còn nhiệt độ được định nghĩa T = ⟨v²⟩/2 và biểu đồ tốc độ tiến tới đường lý thuyết f(v) = (v/T) e^(-v²/2T). Ở preset Khí Lorentz, các đĩa cố định đóng vai trò tâm tán xạ làm quỹ đạo rối loạn hơn. Hãy thử kéo chuột để khuấy các hạt, thay đổi nhiệt độ hoặc chuyển sang preset Nén bằng pít-tông để thấy mật độ và áp suất thay đổi.",
    explain_en: "A 2D hard-disk gas undergoes equal-mass elastic collisions that conserve momentum and kinetic energy while a thermostat rescales velocities to the target temperature T = ⟨v²⟩/2. The inset histogram compares measured speeds against the 2D Maxwell-Boltzmann distribution f(v) = (v/T)exp(-v²/2T). Drag to stir particles, change temperature, or try the piston compression and Lorentz gas presets.",
    controls_vi: {
      particle_count: "Số hạt",
      radius: "Bán kính đĩa",
      temperature: "Nhiệt độ",
      show_mb_curve: "Hiện đường Maxwell-Boltzmann",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống (Seed)"
    },
    options_vi: {},
    presets_vi: {
      gas_equilibrium: "Khí cân bằng",
      heating: "Đun nóng khí",
      cooling: "Làm lạnh khí",
      piston: "Nén bằng pít-tông",
      lorentz: "Khí Lorentz"
    }
  },

  erosion: {
    name_vi: "Xói mòn địa hình thủy lực",
    category_vi: "Địa vật lý",
    desc_vi: "Bản đồ độ cao fractal thủ tục bị hàng nghìn giọt nước chảy xuống dốc bào mòn trầm tích, bồi lắng vào thung lũng và bay hơi dần.",
    explain_vi: "Địa hình fractal ban đầu bị hàng nghìn giọt nước rơi ngẫu nhiên bào mòn, để lại các mạng lưới khe rãnh và thung lũng có sắc nét đổ bóng, vùng nước tích tụ hiện màu xanh. Mỗi giọt nước tính gradient độ cao để chọn hướng chảy kết hợp quán tính, dung tích mang trầm tích tỉ lệ với độ dốc và tốc độ dòng chảy: nơi dốc xuống thì xói đất, nơi chậm lại hoặc đi lên thì bồi lắng, đồng thời lượng nước giảm dần theo tốc độ bay hơi. Hãy thử nhấn giữ chuột trái để tự tạo dòng nước xói mòn tại vị trí chọn, dùng cuộn chuột để chỉnh số giọt mỗi khung hình, hoặc đổi giữa các preset Đỉnh núi Alps, Hẻm núi có sông và Đảo núi lửa.",
    explain_en: "A procedural fractal heightmap is sculpted by water droplets that follow the local gradient with inertia, eroding terrain where sediment exceeds capacity and depositing it in valleys while evaporating. Hillshading and blue water tinting highlight carved river networks. Hold left mouse to carve with droplets, scroll to change droplet rate, and compare the canyon, volcanic island, and badlands presets.",
    controls_vi: {
      droplets_per_frame: "Giọt nước mỗi khung hình",
      erosion_rate: "Tốc độ xói mòn",
      deposition_rate: "Tốc độ bồi tụ",
      evaporation: "Tốc độ bay hơi",
      inertia: "Quán tính dòng chảy",
      terrain_roughness: "Độ gồ ghề địa hình",
      seed: "Hạt giống (Seed)"
    },
    options_vi: {},
    presets_vi: {
      alpine_peaks: "Đỉnh núi Alps",
      canyon_river: "Hẻm núi có sông",
      volcanic_island: "Đảo núi lửa",
      sand_dunes: "Đồi cát",
      badlands: "Đồi xói mòn Badlands"
    }
  },

  billiards: {
    name_vi: "Bi-a hỗn loạn",
    category_vi: "Hỗn loạn",
    desc_vi: "Bi-a 2D hỗn loạn trên các bàn Vuông Sinai, Sân vận động Bunimovich, Hình tròn, Hình nấm và Tam giác Sinai; phản xạ đàn hồi bảo toàn tốc độ trong khi hai quỹ đạo lân cận tách xa theo hàm mũ.",
    explain_vi: "Quả bóng phản xạ đàn hồi không mất tốc độ qua các bức tường và chướng ngại, vẽ lại vệt quỹ đạo và tập điểm cắt Poincaré ở góc dưới bên phải. Phép phản xạ v' = v - 2(v·n)n giữ nguyên độ lớn vận tốc, nhưng ở các bàn có độ cong hoặc chướng ngại như Sinai hay Sân vận động Bunimovich, hai quỹ đạo lệch nhau ban đầu chỉ 10^-5 sẽ tách nhau theo hàm mũ với số mũ Lyapunov λ > 0, tạo hỗn loạn; ngược lại bàn Hình tròn là hệ khả tích nên λ gần bằng 0. Hãy thử so sánh số mũ Lyapunov và độ phân kỳ giữa preset Hình tròn và Vuông Sinai, hoặc nhấn giữ và kéo chuột để đặt lại vị trí và hướng bay của bóng.",
    explain_en: "A particle reflects elastically with conserved speed on five 2D billiard geometries while a second trajectory starts only 1e-5 away. Chaotic tables like Sinai and Bunimovich stadium amplify separation exponentially (positive Lyapunov exponent λ), whereas the circular table is integrable with λ ≈ 0. Drag to reposition and aim the ball, adjust obstacle radius, and compare the Poincaré section and divergence.",
    controls_vi: {
      table: "Kiểu bàn bi-a",
      ball_speed: "Tốc độ bóng",
      obstacle_radius: "Bán kính chướng ngại",
      trail_length: "Độ dài vệt quỹ đạo",
      show_pair: "Hiện cặp quỹ đạo Lyapunov",
      show_section: "Hiện lát cắt Poincaré",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống (Seed)"
    },
    options_vi: {
      table: {
        sinai: "Vuông Sinai",
        stadium: "Sân vận động Bunimovich",
        circular: "Hình tròn",
        mushroom: "Hình nấm",
        triangle: "Tam giác Sinai"
      }
    },
    presets_vi: {
      sinai: "Bi-a Sinai",
      stadium: "Sân vận động Bunimovich",
      circular: "Hình tròn (khả tích)",
      mushroom: "Hình nấm",
      lyapunov_pair: "Cặp quỹ đạo Lyapunov"
    }
  },

  chladni: {
    name_vi: "Hình Chladni trên bản rung",
    category_vi: "Âm học",
    desc_vi: "Các mode riêng của bản rung 2D dạng sin(mπx)sin(nπy) cho bản chữ nhật và dạng Bessel cho bản tròn, kết hợp chồng chập mode và hạt cát lắng tụ dọc theo đường nút.",
    explain_vi: "Bề mặt bản rung hiện lên các vùng dao động mạnh và yên tĩnh, còn các hạt cát trắng từ từ kéo lại tạo thành những hoa văn đối xứng đặc trưng. Trường dao động của bản chữ nhật tuân theo mode riêng ψ = sin(mπx)sin(nπy), của bản tròn dùng hàm Bessel J_m(kr)cos(mθ), và có thể cộng thêm một mode bậc cao hơn qua tham số chồng chập; lực đẩy cát tỉ lệ với -u·∇u kéo hạt rời khỏi bụng sóng và lắng dọc theo các đường nút nơi biên độ bằng 0. Hãy thử thay đổi cặp bậc mode m và n, chuyển giữa bản chữ nhật và bản tròn, hoặc nhấn giữ chuột để khuấy cát và tăng biên độ kích thích, cuộn chuột để đổi tần số.",
    explain_en: "A 2D vibrating plate displays eigenmodes sin(mπx)sin(nπy) for rectangular plates and Bessel-like J_m(kr)cos(mθ) modes for circular plates, with optional modal superposition. Sand particles drift along the negative amplitude-gradient direction (-u·∇u) and settle onto nodal lines of zero vibration. Change m and n, try the superposition or circular presets, click to scatter sand, or scroll to adjust drive frequency.",
    controls_vi: {
      mode_m: "Bậc mode m",
      mode_n: "Bậc mode n",
      shape: "Hình dạng bản",
      frequency: "Tần số kích thích",
      damping: "Độ tắt dần",
      superposition: "Chồng chập mode",
      sand_particles: "Số hạt cát",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống (Seed)"
    },
    options_vi: {
      shape: {
        rect: "Chữ nhật",
        circle: "Hình tròn"
      }
    },
    presets_vi: {
      rectangular: "Mode bản chữ nhật",
      square: "Đối xứng hình vuông",
      circular: "Bản tròn",
      superposition: "Chồng chập mode",
      high_freq: "Tần số cao nhiều cát"
    }
  },

  raymarch3d: {
    name_vi: "Fractal 3D dò tia hình cầu",
    category_vi: "Fractal",
    desc_vi: "Phòng trưng bày SDF 3D dò tia hình cầu gồm Mandelbulb, Mandelbox, Bọt biển Menger, Gyroid và Nút xuyến, có bóng mềm, che khuất môi trường và camera quỹ đạo.",
    explain_vi: "Màn hình hiển thị các khối fractal ba chiều có chiều sâu, bóng đổ mềm và vùng tối trong hốc, có thể xoay tròn bằng cách kéo chuột. Thuật toán sphere tracing dò tia từ camera qua trường khoảng cách có dấu (SDF), bước nhảy an toàn bằng chính khoảng cách tới bề mặt gần nhất; với Mandelbulb, khoảng cách xấp xỉ bằng công thức 0.5·ln(r)·r/dr sau khi lặp z ← z^n + c, còn bề mặt được tô bằng pháp tuyến bốn điểm, ánh sáng khuếch tán, bóng mềm, specular và ambient occlusion. Hãy thử tăng số mũ lũy thừa hoặc tỉ lệ gấp, tăng số bước chi tiết để nét hơn, kéo chuột để xoay góc nhìn và cuộn chuột để thu phóng.",
    explain_en: "A 3D signed-distance-field raymarcher renders Mandelbulb, Mandelbox, Menger sponge, Gyroid, and Torus Knot with soft shadows, ambient occlusion, and diffuse/specular lighting. Rays sphere-trace the SDF (using the analytic distance estimator 0.5·ln(r)·r/dr for the Mandelbulb) up to the configured step count. Drag to orbit the camera, scroll to zoom, and adjust power, scale, or detail steps to explore the geometry.",
    controls_vi: {
      shape: "Hình khối",
      power: "Số mũ lũy thừa",
      scale: "Tỉ lệ / Gấp",
      detail_steps: "Số bước chi tiết",
      camera_yaw: "Góc xoay ngang camera",
      camera_pitch: "Góc nghiêng dọc camera",
      zoom: "Thu phóng",
      light_intensity: "Cường độ ánh sáng",
      time_scale: "Tốc độ thời gian",
      auto_rotate: "Tự động xoay",
      seed: "Hạt giống (Seed)"
    },
    options_vi: {
      shape: {
        mandelbulb: "Mandelbulb",
        mandelbox: "Mandelbox",
        menger: "Bọt biển Menger",
        gyroid: "Gyroid",
        torusknot: "Nút xuyến (Torus Knot)",
        sphere: "Hình cầu"
      }
    },
    presets_vi: {
      mandelbulb: "Mandelbulb",
      mandelbox: "Mandelbox",
      menger: "Bọt biển Menger",
      gyroid: "Gyroid",
      torusknot: "Nút xuyến (Torus Knot)"
    }
  },

  falling_sand: {
    name_vi: "Cát rơi tự động ô bào",
    category_vi: "Hệ phức hợp",
    desc_vi: "Hộp cát vật liệu dạng tự động ô bào với cát tích đống, nước chảy, lửa bén dầu/cây, hơi nước ngưng tụ và cây phát triển hút nước.",
    explain_vi: "Các hạt cát rơi xuống tạo đống hình nón, nước và dầu chảy loang ngang còn lửa bốc cháy, bốc hơi thành hơi nước khi gặp nước và hơi nước bay lên rồi ngưng tụ lại thành nước. Trên lưới ô bào, mỗi ô chỉ kiểm tra hàng xóm theo lượt từ dưới lên trên: cát rơi thẳng hoặc trượt chéo, nước chảy xa hơn dầu và chìm qua dầu, lửa đốt cháy dầu và cây xung quanh đồng thời giảm thời gian sống tới khi tàn, cây mọc chậm sang ô nước kế bên. Hãy chọn vật liệu rồi giữ chuột trái để vẽ, chuột phải để xóa, cuộn chuột để đổi cỡ cọ, và thử các preset Đồng hồ cát, Thác nước, Núi lửa hay Dầu và lửa.",
    explain_en: "A grid cellular automaton simulates interacting materials: sand falls and piles diagonally, water and oil flow sideways (with water denser than oil), fire ignites oil and plants or turns to steam on contact with water, steam rises and condenses, and plants grow into adjacent water. Left-click paints the selected material, right-click erases, and scrolling changes brush radius. Try presets like hourglass, waterfall, volcano, and oil & fire, or adjust gravity, wind, and temperature.",
    controls_vi: {
      material: "Vật liệu",
      brush_radius: "Bán kính cọ vẽ",
      gravity: "Trọng lực",
      steps_per_frame: "Bước mô phỏng mỗi khung hình",
      wind: "Gió",
      temperature: "Nhiệt độ / Thời gian cháy",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống (Seed)"
    },
    options_vi: {
      material: {
        sand: "Cát",
        water: "Nước",
        wall: "Tường / Đá",
        oil: "Dầu",
        fire: "Lửa",
        steam: "Hơi nước",
        plant: "Cây cối",
        empty: "Cục tẩy"
      }
    },
    presets_vi: {
      hourglass: "Đồng hồ cát",
      waterfall: "Thác nước",
      terrarium: "Bể tiểu cảnh",
      volcano: "Núi lửa",
      oil_fire: "Dầu và lửa",
      sandbox: "Hộp cát tự do"
    }
  },

  wildfire: {
    name_vi: "Lan truyền cháy rừng tự động ô bào",
    category_vi: "Hệ phức hợp",
    desc_vi: "Cháy rừng tự động ô bào trên bản đồ độ cao gồ ghề với nhiên liệu, ngọn lửa, tàn lửa bay theo gió, tro và dải nước chặn lửa; chuột trái châm lửa, chuột phải vẽ đường cắt lửa.",
    explain_vi: "Đám cháy lan từ tâm ra xung quanh theo hướng gió, để lại vùng tro tối màu và thỉnh thoảng bắn tàn lửa nhảy cóc qua khoảng trống về phía hạ gió. Xác suất một ô nhiên liệu bắt lửa tỉ lệ với mật độ nhiên liệu, nghịch với độ ẩm, được tăng cường theo hướng gió và độ dốc địa hình (lửa cháy ngược dốc nhanh hơn), còn khi tốc độ gió đủ lớn thì sinh tàn lửa bay xa 2–7 ô. Hãy thử kéo chuột phải vẽ dải nước xanh để cắt ngang ngọn lửa, kéo chuột trái để châm thêm điểm cháy, cuộn chuột để xoay hướng gió và thử preset Cháy theo chiều gió hoặc Cháy tán.",
    explain_en: "A cellular-automaton wildfire spreads across a noisy heightmap with fuel, burning, ember, ash, and water states, driven by wind and terrain slope while wind-blown embers jump ahead of the front. Burn probability scales with fuel, dryness, wind alignment, and uphill slope, with burning cells decaying into ash. Left-drag ignites new fires, right-drag paints water firebreaks, scroll changes wind direction, and presets test firebreak containment and wind-driven crown fires.",
    controls_vi: {
      wind_dir: "Hướng gió",
      wind_speed: "Tốc độ gió",
      moisture: "Độ ẩm",
      fuel_density: "Mật độ nhiên liệu",
      slope_effect: "Ảnh hưởng độ dốc",
      ignition_rate: "Tỷ lệ châm ngòi tự phát",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống (Seed)"
    },
    options_vi: {},
    presets_vi: {
      forest_fire: "Cháy rừng",
      wind_driven: "Cháy theo chiều gió",
      firebreak: "Chặn lửa bằng đường cắt",
      crown_fire: "Cháy tán (Crown Fire)",
      island_volcano: "Núi lửa trên đảo"
    }
  },

  celauto: {
    name_vi: "Vườn tự động ô bào",
    category_vi: "Hệ phức hợp",
    desc_vi: "Bộ sưu tập tự động ô bào trên lưới tuần hoàn gồm Conway Life, HighLife, Brian's Brain, Rule 110, Wireworld và Kiến Langton với cọ vẽ, mẫu sẵn và thống kê trực tiếp.",
    explain_vi: "Mỗi thế hệ ô sống hoặc chết đồng loạt theo luật hàng xóm, từ các cấu hình bất động và dao động tuần hoàn cho tới tàu lượn di chuyển hay dòng electron trong mạch dây dẫn. Tùy luật được chọn, lưới cập nhật theo quy tắc 23/3 của Conway Life, B36/S23 của HighLife, ba trạng thái của Brian's Brain, bảng chân trị 8 bit của Rule 110 cuộn xuống từng dòng, bốn trạng thái dây dẫn của Wireworld hoặc con kiến lật ô đổi hướng 90° ở Kiến Langton. Hãy thử nạp preset Súng tàu lượn Gosper hoặc Mạch Pulsar, kéo chuột để vẽ thêm ô sống, bật/tắt biên tuần hoàn và cuộn chuột để chỉnh tốc độ thế hệ.",
    explain_en: "A toroidal cellular-automaton grid updates synchronously under six selectable rules: Conway Life, HighLife, Brian's Brain, Rule 110 (scrolling 1D), Wireworld, and Langton's Ant. Presets stamp classic structures such as the Gosper glider gun, pulsar, Wireworld diode, and Rule 110 ether. Left-drag to paint live cells, toggle toroidal wrapping, adjust initial density or speed, or scroll the mouse wheel to step faster or slower.",
    controls_vi: {
      rule: "Luật tự động",
      cell_size: "Kích thước ô",
      speed: "Tốc độ (thế hệ/giây)",
      density: "Mật độ ban đầu",
      seed: "Hạt giống (Seed)",
      wrap: "Biên tuần hoàn"
    },
    options_vi: {
      rule: {
        life: "Conway Life",
        highlife: "HighLife (B36/S23)",
        brians: "Brian's Brain",
        rule110: "Rule 110",
        wireworld: "Wireworld",
        ant: "Kiến Langton"
      }
    },
    presets_vi: {
      glider_gun: "Súng tàu lượn Gosper",
      pulsar: "Mạch dao động Pulsar",
      soup: "Môi trường ngẫu nhiên (Soup)",
      diode: "Đi-ốt Wireworld",
      ether: "Nền Ether luật 110"
    }
  },

  chaos_map: {
    name_vi: "Ánh xạ hỗn loạn & phân nhánh",
    category_vi: "Hỗn loạn",
    desc_vi: "Các ánh xạ rời rạc Logistic, Hénon, Standard và Tent với giản đồ phân nhánh, đường số mũ Lyapunov và biểu đồ mạng nhện.",
    explain_vi: "Từ một giá trị đầu duy nhất, dãy lặp nhanh chóng ổn định thành chu kỳ 1, chu kỳ 2 rồi nhân đôi liên tiếp để bước vào vùng hỗn loạn khi tham số điều khiển tăng. Ở chế độ xem giản đồ phân nhánh, mỗi cột tham số được lặp qua giai đoạn quá độ rồi vẽ các điểm giới hạn; chế độ Lyapunov tính số mũ λ của hai quỹ đạo lân cận (λ > 0 là hỗn loạn), còn chế độ mạng nhện vẽ đường bậc thang giữa parabol hoặc đường chéo y = x để thấy quỹ đạo hội tụ hay rối loạn. Hãy thử kéo chuột ngang để quét tham số r / a / K (hoặc x0 ở chế độ mạng nhện), cuộn chuột để tinh chỉnh và so sánh preset Nhân đôi chu kỳ với Hấp dẫn Hénon.",
    explain_en: "Discrete maps (Logistic, Hénon, Standard, and Tent) are explored in bifurcation, cobweb, and Lyapunov views. The bifurcation view plots attractor samples across parameter ranges showing period-doubling routes to chaos, the cobweb view traces an orbit against y = f(x), and the Lyapunov view plots λ where positive values indicate chaos. Drag horizontally to sweep r/a/K (or x0 in cobweb view), scroll to nudge the parameter, and compare presets like period doubling and the Hénon attractor.",
    controls_vi: {
      map: "Ánh xạ",
      r: "Tham số r / a / K",
      x0: "Giá trị đầu x0",
      iterations: "Số vòng lặp",
      transient: "Bước quá độ bỏ qua",
      view: "Chế độ xem",
      resolution: "Độ phân giải",
      seed: "Hạt giống (Seed)"
    },
    options_vi: {
      map: {
        logistic: "Logistic",
        henon: "Hénon",
        standard: "Standard",
        tent: "Ánh xạ lều (Tent)"
      },
      view: {
        bifurcation: "Giản đồ phân nhánh",
        cobweb: "Biểu đồ mạng nhện (Cobweb)",
        lyapunov: "Số mũ Lyapunov"
      }
    },
    presets_vi: {
      logistic_bifurcation: "Phân nhánh Logistic",
      period_doubling: "Nhân đôi chu kỳ",
      chaos_windows: "Hỗn loạn & cửa sổ ổn định",
      henon_attractor: "Hấp dẫn Hénon",
      cobweb_plot: "Biểu đồ mạng nhện"
    }
  },

  vortex: {
    name_vi: "Động lực học xoáy điểm",
    category_vi: "Chất lưu",
    desc_vi: "Các xoáy điểm lý tưởng 2D theo cơ học Hamilton với lõi làm mềm, màu theo dấu lưu số, kèm các mẫu lưỡng cực xoáy và đường xoáy Karman.",
    explain_vi: "Các điểm xoáy màu đồng (dương) và xanh lam (âm) di chuyển vòng quanh nhau để lại những vệt cong mượt, tạo thành cặp lưỡng cực tự đẩy đi hoặc vòng xoáy co giãn. Chuyển động tuân theo phương trình Hamilton của xoáy điểm 2D: mỗi xoáy bị cuốn bởi trường vận tốc do tất cả xoáy khác gây ra với mẫu số làm mềm r² + ε², được tích phân bằng phương pháp trung điểm RK2. Khi kéo chuột trái, một xoáy dương mới được thêm vào; kéo chuột phải thêm xoáy âm, còn di chuyển chuột khuấy động các xoáy trong bán kính vùng tác động. Hãy thử preset Lưỡng cực xoáy, Đường xoáy Karman, Vòng xoáy co sập và giảm lõi làm mềm để thấy tốc độ xoáy nhanh hơn.",
    explain_en: "Ideal 2D point vortices interact via the Hamiltonian velocity field dx/dt = Σ Γ_j(y−y_j)/r², dy/dt = −Σ Γ_j(x−x_j)/r² with softened cores and RK2 integration. Opposite-sign pairs form self-propelling dipoles or a Kármán vortex street, while same-sign rings evolve collectively. Left-click adds a positive vortex, right-click adds a negative vortex, drag stirs nearby vortices, and presets switch between dipole, Kármán, ring, merger, and turbulence configurations.",
    controls_vi: {
      vortex_count: "Số xoáy",
      circulation: "Lưu số xoáy Γ",
      softening: "Làm mềm lõi xoáy",
      dt: "Bước thời gian dt",
      trail_length: "Độ dài vệt",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống (Seed)"
    },
    options_vi: {},
    presets_vi: {
      dipole: "Lưỡng cực xoáy",
      karman: "Đường xoáy Karman",
      ring: "Vòng xoáy co sập",
      turbulence: "Nhiễu động hỗn loạn",
      merger: "Cặp xoáy sáp nhập"
    }
  },

  soliton: {
    name_vi: "Soliton KdV",
    category_vi: "Sóng",
    desc_vi: "Phương trình Korteweg-de Vries 1D u_t + 6·nl·u u_x + disp·u_xxx = 0 giải bằng Fourier tách bước kết hợp RK4; soliton va chạm đàn hồi và giữ nguyên hình dạng, hiển thị dưới dạng đồ thị không-thời gian cuộn lên.",
    explain_vi: "Biểu đồ cuộn lên trên theo thời gian cho thấy các vệt sóng sáng màu di chuyển chéo qua màn hình; khi hai soliton gặp nhau chúng chồng lên rồi tách ra và giữ nguyên hình dạng cùng biên độ ban đầu. Phương trình KdV cân bằng giữa hiệu ứng tán sắc bậc ba (xử lý chính xác trong không gian Fourier) và phi tuyến khuếch tán (tích phân RK4), khiến các xung dạng sech² lan truyền ổn định với tốc độ tỉ lệ với biên độ: soliton cao hơn chạy nhanh hơn và vượt qua soliton thấp. Hãy thử preset Va chạm hai soliton, Chuỗi soliton hoặc Nhiễu động KdV, nhấn chuột lên đồ thị để tiêm một gói sóng Gaussian mới và điều chỉnh độ tán sắc/phi tuyến.",
    explain_en: "The 1D Korteweg-de Vries equation u_t + 6·nl·u u_x + disp·u_xxx = 0 is integrated with split-step Fourier dispersion and RK4 nonlinear advection, rendered as a scrolling space-time kymograph. Solitons collide elastically, retaining their sech² shape and amplitude, while taller solitons travel faster. Click or drag on the kymograph to inject a Gaussian pulse, and adjust dispersion, nonlinearity, or presets such as two-soliton collision and KdV turbulence.",
    controls_vi: {
      amplitude1: "Biên độ xung 1",
      amplitude2: "Biên độ xung 2",
      dispersion: "Độ tán sắc",
      nonlinearity: "Độ phi tuyến",
      damping: "Độ tắt dần",
      dt: "Bước thời gian dt",
      time_scale: "Tốc độ thời gian",
      seed: "Hạt giống (Seed)"
    },
    options_vi: {},
    presets_vi: {
      two_soliton: "Va chạm hai soliton",
      single_soliton: "Một soliton đơn",
      soliton_train: "Chuỗi soliton",
      kdv_turbulence: "Nhiễu động KdV",
      wave_breaking: "Sóng vỡ"
    }
  }
};
