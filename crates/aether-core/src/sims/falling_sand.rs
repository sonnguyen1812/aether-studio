use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SelectOption, SimMeta, Simulation};

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Element { Empty = 0, Sand = 1, Water = 2, Wall = 3, Oil = 4, Fire = 5, Steam = 6, Plant = 7 }

impl Element {
    fn from_id(s: &str) -> Self {
        match s {
            "water" => Self::Water, "wall" => Self::Wall, "oil" => Self::Oil,
            "fire" => Self::Fire, "steam" => Self::Steam, "plant" => Self::Plant,
            "empty" => Self::Empty, _ => Self::Sand,
        }
    }
    fn id(self) -> &'static str {
        match self {
            Self::Empty => "empty", Self::Sand => "sand", Self::Water => "water", Self::Wall => "wall",
            Self::Oil => "oil", Self::Fire => "fire", Self::Steam => "steam", Self::Plant => "plant",
        }
    }
}

const MATERIAL_OPTIONS: &[SelectOption] = &[
    SelectOption { value: "sand", label: "Sand" }, SelectOption { value: "water", label: "Water" },
    SelectOption { value: "wall", label: "Wall / Stone" }, SelectOption { value: "oil", label: "Oil" },
    SelectOption { value: "fire", label: "Fire" }, SelectOption { value: "steam", label: "Steam" },
    SelectOption { value: "plant", label: "Plant" }, SelectOption { value: "empty", label: "Eraser" },
];
const CONTROLS: &[ParamSpec] = &[
    ParamSpec::select("material", "Material", "sand", MATERIAL_OPTIONS),
    ParamSpec::range("brush_radius", "Brush Radius", 1.0, 20.0, 1.0, 5.0),
    ParamSpec::range("gravity", "Gravity", 0.0, 2.0, 0.1, 1.0),
    ParamSpec::range("steps_per_frame", "Steps / Frame", 1.0, 4.0, 1.0, 2.0),
    ParamSpec::range("wind", "Wind", -1.0, 1.0, 0.05, 0.0),
    ParamSpec::range("temperature", "Temperature / Life", 0.2, 2.0, 0.1, 1.0),
    ParamSpec::range("time_scale", "Time Scale", 0.25, 4.0, 0.25, 1.0),
    ParamSpec::range("seed", "Seed", 1.0, 9999.0, 1.0, 1337.0),
    ParamSpec::button("clear", "Clear Grid"),
];
const PRESETS: &[PresetSpec] = &[
    PresetSpec { id: "hourglass", name: "Hourglass" }, PresetSpec { id: "waterfall", name: "Waterfall" },
    PresetSpec { id: "terrarium", name: "Terrarium" }, PresetSpec { id: "volcano", name: "Volcano" },
    PresetSpec { id: "oil_fire", name: "Oil & Fire" }, PresetSpec { id: "sandbox", name: "Sandbox" },
];

fn grid_dims(width: u32, height: u32) -> (usize, usize) {
    let scale = ((width.max(height) as f32) / 140.0).ceil().max(1.0);
    let gw = ((width as f32) / scale).round().clamp(32.0, 140.0) as usize;
    let gh = ((height as f32) / scale).round().clamp(32.0, 100.0) as usize;
    (gw, gh)
}

pub struct FallingSandSim {
    width: u32, height: u32, gw: usize, gh: usize,
    grid: Vec<u8>, life: Vec<u8>, moved: Vec<bool>,
    rng: u64, seed: u64,
    material: Element, brush_radius: i32, gravity: f64, steps_per_frame: usize,
    wind: f64, temperature: f64, time_scale: f64,
    steps: u64, active_cells: usize,
}

impl FallingSandSim {
    pub const META: SimMeta = SimMeta {
        id: "falling_sand",
        name: "Falling Sand Automaton",
        category: "Complex Systems",
        description: "Cellular-automaton powder and fluid sandbox with sand piles, water flow, fire combustion, evaporation, steam condensation, and plant growth.",
        equation: "x(t+1) = F(x(t), neighbors); sand/water/oil settle downward, fire/steam rise",
        controls: CONTROLS, presets: PRESETS, default_colormap: "copper",
    };

    pub fn new(width: u32, height: u32, seed: u64) -> Self {
        let (w, h) = (width.max(64), height.max(64));
        let (gw, gh) = grid_dims(w, h);
        let n = gw * gh;
        let mut sim = Self {
            width: w, height: h, gw, gh,
            grid: vec![0; n], life: vec![0; n], moved: vec![false; n],
            rng: if seed == 0 { 1337 } else { seed }, seed: if seed == 0 { 1337 } else { seed },
            material: Element::Sand, brush_radius: 5, gravity: 1.0, steps_per_frame: 2,
            wind: 0.0, temperature: 1.0, time_scale: 1.0, steps: 0, active_cells: 0,
        };
        sim.reset();
        sim
    }

    fn rand_u64(&mut self) -> u64 {
        self.rng = self.rng.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn rand_f64(&mut self) -> f64 { (self.rand_u64() >> 11) as f64 / (1u64 << 53) as f64 }

    fn idx(&self, x: usize, y: usize) -> usize { y * self.gw + x }

    fn set_cell(&mut self, x: isize, y: isize, e: Element, life: u8) {
        if x < 0 || y < 0 || x >= self.gw as isize || y >= self.gh as isize { return; }
        let i = y as usize * self.gw + x as usize;
        self.grid[i] = e as u8;
        self.life[i] = life;
    }

    fn fill_rect(&mut self, x0: isize, y0: isize, x1: isize, y1: isize, e: Element) {
        let l = match e { Element::Fire => (6.0 * self.temperature).round().clamp(2.0, 24.0) as u8,
            Element::Steam => 60, _ => 0 };
        for y in y0..=y1 { for x in x0..=x1 { self.set_cell(x, y, e, l); } }
    }

    fn draw_line(&mut self, x0: isize, y0: isize, x1: isize, y1: isize, thick: isize, e: Element) {
        let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for s in 0..=steps {
            let t = s as f64 / steps as f64;
            let x = (x0 as f64 + (x1 - x0) as f64 * t).round() as isize;
            let y = (y0 as f64 + (y1 - y0) as f64 * t).round() as isize;
            for dy in 0..thick { for dx in 0..thick { self.set_cell(x + dx, y + dy, e, 0); } }
        }
    }

    fn clear_grid(&mut self) {
        self.grid.fill(0);
        self.life.fill(0);
        self.moved.fill(false);
        self.active_cells = 0;
    }

    fn build_preset(&mut self, preset: &str) {
        self.clear_grid();
        let (gw, gh) = (self.gw as isize, self.gh as isize);
        let cx = gw / 2;
        match preset {
            "waterfall" => {
                self.fill_rect(0, gh - 3, gw - 1, gh - 1, Element::Wall);
                self.draw_line(0, 0, 0, gh - 1, 2, Element::Wall);
                self.draw_line(gw - 2, 0, gw - 2, gh - 1, 2, Element::Wall);
                self.fill_rect(4, gh * 26 / 100, gw * 34 / 100, gh * 34 / 100, Element::Wall);
                self.fill_rect(gw * 20 / 100, gh * 38 / 100, gw * 26 / 100, gh * 72 / 100, Element::Wall);
                self.fill_rect(4, gh * 6 / 100, gw * 38 / 100, gh * 24 / 100, Element::Water);
                self.fill_rect(gw * 55 / 100, 2, gw * 72 / 100, gh * 12 / 100, Element::Water);
                self.draw_line(gw * 48 / 100, gh * 55 / 100, gw * 54 / 100, gh * 74 / 100, 3, Element::Wall);
            }
            "terrarium" => {
                self.fill_rect(0, 0, 1, gh - 1, Element::Wall);
                self.fill_rect(gw - 2, 0, gw - 1, gh - 1, Element::Wall);
                self.fill_rect(0, gh - 1, gw - 1, gh - 1, Element::Wall);
                for x in 2..gw - 2 {
                    let h = (gh * 14 / 100) as isize + ((x as f64 * 0.17).sin() * 3.0) as isize;
                    self.fill_rect(x, gh - 1 - h, x, gh - 2, Element::Sand);
                }
                self.fill_rect(gw * 30 / 100, gh * 62 / 100, gw * 58 / 100, gh * 74 / 100, Element::Water);
                self.draw_line(gw * 22 / 100, gh * 78 / 100, gw * 30 / 100, gh * 60 / 100, 2, Element::Wall);
                self.draw_line(gw * 58 / 100, gh * 60 / 100, gw * 66 / 100, gh * 78 / 100, 2, Element::Wall);
                for k in 0..7 {
                    let px = gw * (12 + k * 11) / 100;
                    let py = gh * 80 / 100;
                    self.draw_line(px, py, px + (k % 3) - 1, py - gh * (14 + (k % 4) * 5) / 100, 2, Element::Plant);
                }
                self.fill_rect(gw * 75 / 100, gh * 68 / 100, gw * 90 / 100, gh * 78 / 100, Element::Oil);
            }
            "volcano" => {
                self.fill_rect(0, gh - 2, gw - 1, gh - 1, Element::Wall);
                self.draw_line(gw * 12 / 100, gh - 2, cx - 8, gh * 32 / 100, 4, Element::Wall);
                self.draw_line(gw * 88 / 100, gh - 2, cx + 8, gh * 32 / 100, 4, Element::Wall);
                self.fill_rect(cx - 8, gh * 32 / 100, cx + 8, gh * 34 / 100, Element::Wall);
                self.fill_rect(cx - 5, gh * 24 / 100, cx + 5, gh * 32 / 100, Element::Oil);
                self.fill_rect(cx - 3, gh * 22 / 100, cx + 3, gh * 24 / 100, Element::Fire);
                self.fill_rect(4, gh * 72 / 100, gw * 18 / 100, gh * 86 / 100, Element::Water);
                self.fill_rect(gw * 82 / 100, gh * 72 / 100, gw - 5, gh * 86 / 100, Element::Water);
            }
            "oil_fire" => {
                self.fill_rect(0, gh - 2, gw - 1, gh - 1, Element::Wall);
                self.fill_rect(0, 0, 1, gh - 1, Element::Wall);
                self.fill_rect(gw - 2, 0, gw - 1, gh - 1, Element::Wall);
                self.fill_rect(gw * 10 / 100, gh * 76 / 100, gw * 90 / 100, gh * 95 / 100, Element::Oil);
                self.fill_rect(gw * 10 / 100, gh * 86 / 100, gw * 90 / 100, gh * 95 / 100, Element::Water);
                self.fill_rect(gw * 20 / 100, gh * 68 / 100, gw * 28 / 100, gh * 74 / 100, Element::Fire);
                self.fill_rect(gw * 55 / 100, gh * 68 / 100, gw * 63 / 100, gh * 74 / 100, Element::Fire);
                self.fill_rect(gw * 76 / 100, gh * 55 / 100, gw * 84 / 100, gh * 62 / 100, Element::Plant);
                self.fill_rect(gw * 74 / 100, gh * 62 / 100, gw * 76 / 100, gh * 70 / 100, Element::Plant);
            }
            "sandbox" => {
                self.fill_rect(0, gh - 2, gw - 1, gh - 1, Element::Wall);
                self.fill_rect(0, 0, 1, gh - 1, Element::Wall);
                self.fill_rect(gw - 2, 0, gw - 1, gh - 1, Element::Wall);
                self.fill_rect(cx - 1, gh * 45 / 100, cx + 1, gh - 2, Element::Wall);
                self.fill_rect(gw * 8 / 100, gh * 60 / 100, gw * 32 / 100, gh * 85 / 100, Element::Sand);
                self.fill_rect(gw * 68 / 100, gh * 65 / 100, gw * 92 / 100, gh * 88 / 100, Element::Water);
                self.fill_rect(gw * 40 / 100, gh * 75 / 100, gw * 55 / 100, gh * 88 / 100, Element::Oil);
                self.fill_rect(gw * 44 / 100, gh * 30 / 100, gw * 50 / 100, gh * 42 / 100, Element::Plant);
            }
            _ => {
                // Hourglass
                self.draw_line(gw * 14 / 100, gh * 4 / 100, cx - 4, gh * 50 / 100, 2, Element::Wall);
                self.draw_line(gw * 86 / 100, gh * 4 / 100, cx + 4, gh * 50 / 100, 2, Element::Wall);
                self.fill_rect(cx - 4, gh * 49 / 100, cx - 3, gh * 53 / 100, Element::Wall);
                self.fill_rect(cx + 3, gh * 49 / 100, cx + 4, gh * 53 / 100, Element::Wall);
                self.draw_line(cx - 4, gh * 53 / 100, gw * 18 / 100, gh * 96 / 100, 2, Element::Wall);
                self.draw_line(cx + 4, gh * 53 / 100, gw * 82 / 100, gh * 96 / 100, 2, Element::Wall);
                self.fill_rect(gw * 18 / 100, gh * 95 / 100, gw * 82 / 100, gh - 1, Element::Wall);
                self.fill_rect(gw * 18 / 100, gh * 8 / 100, gw * 82 / 100, gh * 44 / 100, Element::Sand);
            }
        }
    }

    fn can_sand_move_into(e: u8) -> bool {
        matches!(e, 0 | 2 | 4 | 6)
    }
    fn can_water_move_into(e: u8) -> bool {
        matches!(e, 0 | 4 | 6)
    }
    fn can_oil_move_into(e: u8) -> bool {
        matches!(e, 0 | 6)
    }

    fn swap_cells(&mut self, from: usize, to: usize, active: &mut usize) {
        self.grid.swap(from, to);
        self.life.swap(from, to);
        self.moved[from] = true;
        self.moved[to] = true;
        *active += 1;
    }

    fn move_sand(&mut self, x: usize, y: usize, nx: usize, ny: usize, active: &mut usize) {
        let from = y * nx + x;
        if y + 1 >= ny { return; }
        if !self.gravity_pass() { return; }
        let below = (y + 1) * nx + x;
        if !self.moved[below] && Self::can_sand_move_into(self.grid[below]) {
            self.swap_cells(from, below, active);
            return;
        }
        let first_left = (self.rand_u64() & 1) == 0;
        for k in 0..2 {
            let go_left = if k == 0 { first_left } else { !first_left };
            let tx = if go_left { x.checked_sub(1) } else { (x + 1 < nx).then_some(x + 1) };
            if let Some(tx) = tx {
                let to = (y + 1) * nx + tx;
                if !self.moved[to] && Self::can_sand_move_into(self.grid[to]) {
                    self.swap_cells(from, to, active);
                    return;
                }
            }
        }
    }

    fn move_liquid(&mut self, x: usize, y: usize, nx: usize, ny: usize, oil: bool, active: &mut usize) {
        let from = y * nx + x;
        let can_enter = |e: u8| if oil { Self::can_oil_move_into(e) } else { Self::can_water_move_into(e) };
        if y + 1 < ny {
            let below = (y + 1) * nx + x;
            if !self.moved[below] && can_enter(self.grid[below]) {
                self.swap_cells(from, below, active);
                return;
            }
            let first_left = (self.rand_u64() & 1) == 0;
            for k in 0..2 {
                let go_left = if k == 0 { first_left } else { !first_left };
                let tx = if go_left { x.checked_sub(1) } else { (x + 1 < nx).then_some(x + 1) };
                if let Some(tx) = tx {
                    let to = (y + 1) * nx + tx;
                    if !self.moved[to] && can_enter(self.grid[to]) {
                        self.swap_cells(from, to, active);
                        return;
                    }
                }
            }
        }
        let spread = if oil { 2 } else { 4 };
        let mut dir = if (self.rand_u64() & 1) == 0 { -1isize } else { 1isize };
        if self.wind > 0.25 { dir = 1; } else if self.wind < -0.25 { dir = -1; }
        let mut dest: Option<usize> = None;
        for _ in 0..2 {
            let mut cx = x as isize;
            for _ in 0..spread {
                cx += dir;
                if cx < 0 || cx >= nx as isize { break; }
                let ti = y * nx + cx as usize;
                if self.moved[ti] || !can_enter(self.grid[ti]) { break; }
                dest = Some(ti);
            }
            if dest.is_some() { break; }
            dir = -dir;
        }
        if let Some(to) = dest { self.swap_cells(from, to, active); }
    }

    fn gravity_pass(&mut self) -> bool {
        if self.gravity <= 0.0 { return false; }
        if self.gravity >= 1.0 { return true; }
        self.rand_f64() < self.gravity
    }

    fn update_fire(&mut self, x: usize, y: usize, nx: usize, ny: usize, active: &mut usize) {
        let i = y * nx + x;
        if self.moved[i] || self.grid[i] != Element::Fire as u8 { return; }
        let neighbors = [
            (x as isize - 1, y as isize), (x as isize + 1, y as isize),
            (x as isize, y as isize - 1), (x as isize, y as isize + 1),
        ];
        let mut touching_water: Option<usize> = None;
        for &(nx_i, ny_i) in &neighbors {
            if nx_i < 0 || ny_i < 0 || nx_i >= nx as isize || ny_i >= ny as isize { continue; }
            let ni = ny_i as usize * nx + nx_i as usize;
            match self.grid[ni] {
                v if v == Element::Water as u8 => { if touching_water.is_none() { touching_water = Some(ni); } }
                v if v == Element::Oil as u8 => {
                    if self.rand_f64() < 0.28 * self.temperature {
                        self.grid[ni] = Element::Fire as u8;
                        self.life[ni] = (10.0 * self.temperature).round().clamp(3.0, 30.0) as u8;
                        self.moved[ni] = true;
                        *active += 1;
                    }
                }
                v if v == Element::Plant as u8 => {
                    if self.rand_f64() < 0.22 * self.temperature {
                        self.grid[ni] = Element::Fire as u8;
                        self.life[ni] = (6.0 * self.temperature).round().clamp(2.0, 20.0) as u8;
                        self.moved[ni] = true;
                        *active += 1;
                    }
                }
                _ => {}
            }
        }
        if let Some(wi) = touching_water {
            self.grid[i] = Element::Steam as u8;
            self.life[i] = 50;
            self.moved[i] = true;
            if self.rand_f64() < 0.6 * self.temperature {
                self.grid[wi] = Element::Steam as u8;
                self.life[wi] = 60;
                self.moved[wi] = true;
            }
            *active += 1;
            return;
        }
        if self.life[i] <= 1 {
            self.grid[i] = Element::Empty as u8;
            self.life[i] = 0;
            self.moved[i] = true;
            *active += 1;
        } else {
            self.life[i] -= 1;
            self.moved[i] = true;
            *active += 1;
        }
    }

    fn update_steam(&mut self, x: usize, y: usize, nx: usize, ny: usize, active: &mut usize) {
        let i = y * nx + x;
        if self.moved[i] || self.grid[i] != Element::Steam as u8 { return; }
        if self.life[i] <= 1 {
            self.grid[i] = Element::Water as u8;
            self.life[i] = 0;
            self.moved[i] = true;
            *active += 1;
            return;
        }
        self.life[i] -= 1;
        self.moved[i] = true;
        *active += 1;
        let mut candidates: Vec<(isize, isize)> = Vec::with_capacity(4);
        let wind_dx = if self.wind > 0.15 { 1isize } else if self.wind < -0.15 { -1isize } else { 0 };
        if y > 0 {
            candidates.push((x as isize + wind_dx, y as isize - 1));
            candidates.push((x as isize, y as isize - 1));
            candidates.push((x as isize - wind_dx, y as isize - 1));
        }
        candidates.push((x as isize + if (self.rand_u64() & 1) == 0 { 1 } else { -1 }, y as isize));
        for (tx, ty) in candidates {
            if tx < 0 || ty < 0 || tx >= nx as isize || ty >= ny as isize { continue; }
            let to = ty as usize * nx + tx as usize;
            if !self.moved[to] && self.grid[to] == Element::Empty as u8 {
                self.swap_cells(i, to, active);
                return;
            }
        }
    }

    fn grow_plants(&mut self, x: usize, y: usize, nx: usize, ny: usize, active: &mut usize) {
        let i = y * nx + x;
        if self.grid[i] != Element::Plant as u8 { return; }
        if self.rand_f64() > 0.004 * self.temperature { return; }
        let dirs = [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)];
        let (dx, dy) = dirs[(self.rand_u64() % 4) as usize];
        let tx = x as isize + dx;
        let ty = y as isize + dy;
        if tx < 0 || ty < 0 || tx >= nx as isize || ty >= ny as isize { return; }
        let to = ty as usize * nx + tx as usize;
        if self.grid[to] == Element::Water as u8 {
            self.grid[to] = Element::Plant as u8;
            *active += 1;
        }
    }

    fn substep(&mut self, parity: usize) {
        let (nx, ny) = (self.gw, self.gh);
        self.moved.fill(false);
        let mut active = 0usize;
        // Pass 1: falling powders and liquids, bottom-to-top.
        for y in (0..ny).rev() {
            for step_x in 0..nx {
                let x = if parity % 2 == 0 { step_x } else { nx - 1 - step_x };
                let i = y * nx + x;
                if self.moved[i] { continue; }
                match self.grid[i] {
                    v if v == Element::Sand as u8 => self.move_sand(x, y, nx, ny, &mut active),
                    v if v == Element::Water as u8 => self.move_liquid(x, y, nx, ny, false, &mut active),
                    v if v == Element::Oil as u8 => self.move_liquid(x, y, nx, ny, true, &mut active),
                    _ => {}
                }
            }
        }
        // Pass 2: fire, rising steam, and slow plant growth, top-to-bottom.
        for y in 0..ny {
            for step_x in 0..nx {
                let x = if parity % 2 == 0 { step_x } else { nx - 1 - step_x };
                let i = y * nx + x;
                match self.grid[i] {
                    v if v == Element::Fire as u8 => self.update_fire(x, y, nx, ny, &mut active),
                    v if v == Element::Steam as u8 => self.update_steam(x, y, nx, ny, &mut active),
                    v if v == Element::Plant as u8 => self.grow_plants(x, y, nx, ny, &mut active),
                    _ => {}
                }
            }
        }
        self.active_cells = active;
    }

    fn paint_brush(&mut self, px: f32, py: f32, elem: Element) {
        if !px.is_finite() || !py.is_finite() { return; }
        let cx = ((px / self.width as f32) * self.gw as f32).floor() as isize;
        let cy = ((py / self.height as f32) * self.gh as f32).floor() as isize;
        let r = self.brush_radius.max(1) as isize;
        let life = match elem {
            Element::Fire => (6.0 * self.temperature).round().clamp(2.0, 24.0) as u8,
            Element::Steam => 60, _ => 0,
        };
        let r2 = r * r;
        for y in (cy - r).max(0)..=(cy + r).min(self.gh as isize - 1) {
            for x in (cx - r).max(0)..=(cx + r).min(self.gw as isize - 1) {
                let dx = x - cx;
                let dy = y - cy;
                if dx * dx + dy * dy <= r2 {
                    let i = y as usize * self.gw + x as usize;
                    self.grid[i] = elem as u8;
                    self.life[i] = life;
                }
            }
        }
    }

    fn color_of(e: u8, life: u8, hash: u8) -> [u8; 4] {
        let j = (hash % 17) as i16 - 8;
        match e {
            1 => [(218 + j).clamp(0, 255) as u8, (180 + j).clamp(0, 255) as u8, (92 + j).clamp(0, 255) as u8, 255],
            2 => [(44 + j / 2).clamp(0, 255) as u8, (126 + j).clamp(0, 255) as u8, (218 + j).clamp(0, 255) as u8, 255],
            3 => [(116 + j).clamp(0, 255) as u8, (120 + j).clamp(0, 255) as u8, (128 + j).clamp(0, 255) as u8, 255],
            4 => [(62 + j / 2).clamp(0, 255) as u8, (46 + j / 2).clamp(0, 255) as u8, (32 + j / 2).clamp(0, 255) as u8, 255],
            5 => {
                let hot = (life.min(12) as f32 / 12.0);
                [255, (80.0 + 140.0 * hot) as u8, (20.0 + 50.0 * hot) as u8, 255]
            }
            6 => [(194 + j / 2).clamp(0, 255) as u8, (214 + j / 2).clamp(0, 255) as u8, (232 + j / 2).clamp(0, 255) as u8, 255],
            7 => [(54 + j / 2).clamp(0, 255) as u8, (166 + j).clamp(0, 255) as u8, (76 + j / 2).clamp(0, 255) as u8, 255],
            _ => [12, 16, 22, 255],
        }
    }
}

impl Simulation for FallingSandSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }

    fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64);
        self.height = height.max(64);
        let (gw, gh) = grid_dims(self.width, self.height);
        self.gw = gw;
        self.gh = gh;
        let n = gw * gh;
        self.grid = vec![0; n];
        self.life = vec![0; n];
        self.moved = vec![false; n];
        self.reset();
    }

    fn reset(&mut self) { self.build_preset("hourglass"); }

    fn step(&mut self, _dt: f32) {
        let subs = ((self.steps_per_frame as f64) * self.time_scale).round().clamp(1.0, 8.0) as usize;
        for k in 0..subs {
            self.substep((self.steps as usize).wrapping_add(k));
        }
        self.steps = self.steps.saturating_add(subs as u64);
    }

    fn set_param(&mut self, key: &str, value: ParamValue) {
        match key {
            "material" => if let Some(s) = value.as_str() { self.material = Element::from_id(s); },
            "brush_radius" => if let Some(v) = value.as_i64() { self.brush_radius = v.clamp(1, 20) as i32; },
            "gravity" => if let Some(v) = value.as_f64() { self.gravity = v.clamp(0.0, 2.0); },
            "steps_per_frame" => if let Some(v) = value.as_i64() { self.steps_per_frame = v.clamp(1, 4) as usize; },
            "wind" => if let Some(v) = value.as_f64() { self.wind = v.clamp(-1.0, 1.0); },
            "temperature" => if let Some(v) = value.as_f64() { self.temperature = v.clamp(0.2, 2.0); },
            "time_scale" => if let Some(v) = value.as_f64() { self.time_scale = v.clamp(0.25, 4.0); },
            "seed" => if let Some(v) = value.as_i64() {
                self.seed = v.clamp(1, 9999) as u64;
                self.rng = self.seed;
            },
            "clear" => self.clear_grid(),
            _ => {}
        }
    }

    fn param(&self, key: &str) -> Option<ParamValue> {
        Some(match key {
            "material" => ParamValue::Str(self.material.id().into()),
            "brush_radius" => ParamValue::Int(self.brush_radius as i64),
            "gravity" => ParamValue::Float(self.gravity),
            "steps_per_frame" => ParamValue::Int(self.steps_per_frame as i64),
            "wind" => ParamValue::Float(self.wind),
            "temperature" => ParamValue::Float(self.temperature),
            "time_scale" => ParamValue::Float(self.time_scale),
            "seed" => ParamValue::Int(self.seed as i64),
            _ => return None,
        })
    }

    fn apply_preset(&mut self, preset_id: &str) {
        let id = if PRESETS.iter().any(|p| p.id == preset_id) { preset_id } else { "hourglass" };
        self.build_preset(id);
    }

    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        match kind {
            PointerKind::Down | PointerKind::Move => {
                if buttons & 1 != 0 || buttons & 2 != 0 {
                    let elem = if buttons & 2 != 0 { Element::Empty } else { self.material };
                    self.paint_brush(x, y, elem);
                }
            }
            PointerKind::Wheel => {
                let delta = if buttons == 0 { 1 } else { -1 };
                self.brush_radius = (self.brush_radius + delta).clamp(1, 20);
            }
            PointerKind::Up => {}
        }
    }

    fn metrics(&self) -> Vec<(String, String)> {
        let (mut sand, mut water, mut fire, mut steam, mut filled) = (0usize, 0usize, 0usize, 0usize, 0usize);
        for &c in &self.grid {
            if c != 0 { filled += 1; }
            match c {
                1 => sand += 1,
                2 => water += 1,
                5 => fire += 1,
                6 => steam += 1,
                _ => {}
            }
        }
        let mean_fill = if self.grid.is_empty() { 0.0 } else { filled as f64 / self.grid.len() as f64 * 100.0 };
        vec![
            ("Sand".into(), format!("{sand}")),
            ("Water".into(), format!("{water}")),
            ("Fire".into(), format!("{fire}")),
            ("Steam".into(), format!("{steam}")),
            ("Active Cells".into(), format!("{}", self.active_cells)),
            ("Steps".into(), format!("{}", self.steps)),
            ("Mean Fill".into(), format!("{mean_fill:.1}%")),
        ]
    }

    fn primary_metric(&self) -> Option<(String, f64)> {
        Some(("Active Cells".into(), self.active_cells as f64))
    }

    fn render_field(&mut self, out: &mut [u8], width: u32, height: u32, _colormap: &str) -> bool {
        let (w, h) = (width as usize, height as usize);
        if w == 0 || h == 0 || self.gw == 0 || self.gh == 0 || out.len() < w * h * 4 { return false; }
        let (gw, gh) = (self.gw, self.gh);
        for y in 0..h {
            let gy = (y * gh / h).min(gh - 1);
            let row = gy * gw;
            let out_row = y * w * 4;
            for x in 0..w {
                let gx = (x * gw / w).min(gw - 1);
                let i = row + gx;
                let hash = ((i * 37 + gx * 13 + gy * 7) & 0xff) as u8;
                let px = Self::color_of(self.grid[i], self.life[i], hash);
                let o = out_row + x * 4;
                out[o] = px[0];
                out[o + 1] = px[1];
                out[o + 2] = px[2];
                out[o + 3] = px[3];
            }
        }
        true
    }

    fn render_drawlist(&mut self, _dl: &mut DrawList, _width: u32, _height: u32) -> bool { false }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(sim: &FallingSandSim, e: Element) -> usize {
        sim.grid.iter().filter(|&&c| c == e as u8).count()
    }

    #[test]
    fn sand_falls_and_piles() {
        let mut sim = FallingSandSim::new(140, 100, 42);
        sim.clear_grid();
        sim.fill_rect(65, 5, 74, 14, Element::Sand);
        let before = count(&sim, Element::Sand);
        assert!(before > 0);
        for _ in 0..60 { sim.step(1.0 / 60.0); }
        assert_eq!(count(&sim, Element::Sand), before, "sand must be conserved");
        let bottom: usize = (0..sim.gw).filter(|&x| sim.grid[(sim.gh - 1) * sim.gw + x] == Element::Sand as u8).count();
        let top_row_sand: usize = (0..sim.gh).filter(|&y| sim.grid[y * sim.gw + 65] == Element::Sand as u8).count();
        assert!(bottom >= 4, "sand should reach and spread on floor, got {bottom}");
        assert!(top_row_sand < before, "sand should fall from its initial block");
    }

    #[test]
    fn water_flows_and_spreads() {
        let mut sim = FallingSandSim::new(140, 100, 7);
        sim.clear_grid();
        sim.fill_rect(66, 10, 73, 25, Element::Water);
        let before = count(&sim, Element::Water);
        for _ in 0..50 { sim.step(1.0 / 60.0); }
        assert_eq!(count(&sim, Element::Water), before, "water must be conserved");
        let xs: Vec<usize> = (0..sim.gw).filter(|&x| sim.grid[(sim.gh - 1) * sim.gw + x] == Element::Water as u8).collect();
        let span = xs.last().copied().unwrap_or(0) - xs.first().copied().unwrap_or(0);
        assert!(span > 20, "water should spread along the floor, span={span}");
    }

    #[test]
    fn fire_extinguishes_spreads_and_burns_out() {
        // Fire spreads into oil and burns out in empty space.
        let mut sim = FallingSandSim::new(140, 100, 1);
        sim.clear_grid();
        sim.fill_rect(40, 40, 50, 50, Element::Oil);
        sim.set_cell(52, 45, Element::Fire, 8);
        for _ in 0..20 { sim.step(1.0 / 60.0); }
        assert!(count(&sim, Element::Oil) < 121, "fire should ignite oil");

        // Fire touching water extinguishes and creates steam.
        let mut sim = FallingSandSim::new(140, 100, 2);
        sim.clear_grid();
        sim.fill_rect(50, 50, 54, 54, Element::Water);
        sim.set_cell(55, 52, Element::Fire, 10);
        for _ in 0..3 { sim.step(1.0 / 60.0); }
        assert_eq!(count(&sim, Element::Fire), 0, "water should extinguish fire");
        assert!(count(&sim, Element::Steam) > 0, "evaporation should produce steam");

        // Single fire burns out when isolated.
        let mut sim = FallingSandSim::new(140, 100, 3);
        sim.clear_grid();
        sim.set_cell(70, 50, Element::Fire, 4);
        for _ in 0..10 { sim.step(1.0 / 60.0); }
        assert_eq!(count(&sim, Element::Fire), 0, "isolated fire should burn out");
    }

    #[test]
    fn steam_rises_and_condenses() {
        let mut sim = FallingSandSim::new(140, 100, 5);
        sim.clear_grid();
        sim.set_cell(70, 80, Element::Steam, 60);
        for _ in 0..5 { sim.step(1.0 / 60.0); }
        let row = sim.grid.iter().position(|&c| c == Element::Steam as u8).unwrap() / sim.gw;
        assert!(row < 80, "steam should rise, row={row}");
        for _ in 0..40 { sim.step(1.0 / 60.0); }
        assert_eq!(count(&sim, Element::Steam), 0, "steam should condense");
        assert_eq!(count(&sim, Element::Water), 1, "condensed steam becomes water");
    }

    #[test]
    fn presets_pointer_params_and_render() {
        for preset in ["hourglass", "waterfall", "terrarium", "volcano", "oil_fire", "sandbox"] {
            let mut sim = FallingSandSim::new(800, 600, 1337);
            sim.apply_preset(preset);
            for _ in 0..10 { sim.step(1.0 / 60.0); }
            assert!(sim.metrics().len() >= 5, "{preset} metrics");
            let pm = sim.primary_metric().unwrap();
            assert!(pm.1.is_finite() && pm.1 >= 0.0, "{preset} primary metric");
        }
        let mut sim = FallingSandSim::new(140, 100, 11);
        sim.set_param("clear", ParamValue::Bool(true));
        sim.set_param("material", ParamValue::Str("water".into()));
        sim.set_param("brush_radius", ParamValue::Int(4));
        sim.pointer(PointerKind::Down, 70.0, 50.0, 1);
        sim.pointer(PointerKind::Move, 72.0, 52.0, 1);
        assert!(count(&sim, Element::Water) > 0, "left pointer should paint water");
        sim.pointer(PointerKind::Down, 70.0, 50.0, 2);
        sim.pointer(PointerKind::Up, 70.0, 50.0, 0);
        assert!(count(&sim, Element::Water) < 50, "right pointer should clear");
        assert_eq!(sim.param("material"), Some(ParamValue::Str("water".into())));

        sim.apply_preset("terrarium");
        let mut buf = vec![0u8; 140 * 100 * 4];
        assert!(sim.render_field(&mut buf, 140, 100, "copper"));
        assert!(buf.chunks_exact(4).all(|px| px[3] == 255));
        let distinct: std::collections::HashSet<_> =
            buf.chunks_exact(4).map(|px| (px[0], px[1], px[2])).collect();
        assert!(distinct.len() >= 4, "render should have distinct palette colors, got {}", distinct.len());
        let mut big = vec![0u8; 800 * 600 * 4];
        assert!(sim.render_field(&mut big, 800, 600, "copper"));
        assert!(big.chunks_exact(4).all(|px| px[3] == 255));
    }
}
