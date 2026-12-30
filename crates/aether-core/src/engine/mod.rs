pub mod colormaps;
pub mod drawlist;

use colormaps::write_field_rgba;
pub use drawlist::DrawList;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamKind {
    Range,
    Select,
    Toggle,
    Button,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ParamValue {
    Float(f64),
    Int(i64),
    Bool(bool),
    Str(String),
}

impl ParamValue {
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            ParamValue::Float(v) => Some(*v),
            ParamValue::Int(v) => Some(*v as f64),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            ParamValue::Int(v) => Some(*v),
            ParamValue::Float(v) => Some(*v as i64),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            ParamValue::Bool(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            ParamValue::Str(v) => Some(v.as_str()),
            _ => None,
        }
    }

    pub fn to_json(&self) -> String {
        match self {
            ParamValue::Float(v) => format!("{v}"),
            ParamValue::Int(v) => format!("{v}"),
            ParamValue::Bool(v) => if *v { "true".into() } else { "false".into() },
            ParamValue::Str(v) => format!("\"{}\"", json_escape(v)),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SelectOption {
    pub value: &'static str,
    pub label: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct ParamSpec {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: ParamKind,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub default_f: f64,
    pub default_str: &'static str,
    pub options: &'static [SelectOption],
    pub unit: &'static str,
}

impl ParamSpec {
    pub const fn range(
        key: &'static str,
        label: &'static str,
        min: f64,
        max: f64,
        step: f64,
        default: f64,
    ) -> Self {
        Self {
            key,
            label,
            kind: ParamKind::Range,
            min,
            max,
            step,
            default_f: default,
            default_str: "",
            options: &[],
            unit: "",
        }
    }

    pub const fn range_unit(
        key: &'static str,
        label: &'static str,
        min: f64,
        max: f64,
        step: f64,
        default: f64,
        unit: &'static str,
    ) -> Self {
        Self {
            key,
            label,
            kind: ParamKind::Range,
            min,
            max,
            step,
            default_f: default,
            default_str: "",
            options: &[],
            unit,
        }
    }

    pub const fn select(
        key: &'static str,
        label: &'static str,
        default: &'static str,
        options: &'static [SelectOption],
    ) -> Self {
        Self {
            key,
            label,
            kind: ParamKind::Select,
            min: 0.0,
            max: 0.0,
            step: 0.0,
            default_f: 0.0,
            default_str: default,
            options,
            unit: "",
        }
    }

    pub const fn toggle(key: &'static str, label: &'static str, default: bool) -> Self {
        Self {
            key,
            label,
            kind: ParamKind::Toggle,
            min: 0.0,
            max: 1.0,
            step: 1.0,
            default_f: if default { 1.0 } else { 0.0 },
            default_str: "",
            options: &[],
            unit: "",
        }
    }

    pub const fn button(key: &'static str, label: &'static str) -> Self {
        Self {
            key,
            label,
            kind: ParamKind::Button,
            min: 0.0,
            max: 0.0,
            step: 0.0,
            default_f: 0.0,
            default_str: "",
            options: &[],
            unit: "",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PresetSpec {
    pub id: &'static str,
    pub name: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct SimMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub equation: &'static str,
    pub controls: &'static [ParamSpec],
    pub presets: &'static [PresetSpec],
    pub default_colormap: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointerKind {
    Down,
    Move,
    Up,
    Wheel,
}

pub trait Simulation: Send {
    fn meta(&self) -> &'static SimMeta;
    fn resize(&mut self, width: u32, height: u32);
    fn reset(&mut self);
    fn step(&mut self, dt: f32);
    fn set_param(&mut self, key: &str, value: ParamValue);
    fn param(&self, key: &str) -> Option<ParamValue>;
    fn apply_preset(&mut self, preset_id: &str);
    fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32);
    fn metrics(&self) -> Vec<(String, String)>;
    fn primary_metric(&self) -> Option<(String, f64)> {
        None
    }
    fn render_field(&mut self, _out: &mut [u8], _width: u32, _height: u32, _colormap: &str) -> bool {
        false
    }
    fn render_drawlist(&mut self, _dl: &mut DrawList, _width: u32, _height: u32) -> bool {
        false
    }
}

pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub struct AetherEngine {
    sim: Option<Box<dyn Simulation>>,
    width: u32,
    height: u32,
    seed: u64,
    pixel_buf: Vec<u8>,
    pixel_w: u32,
    pixel_h: u32,
    render_mode: u8,
    drawlist: DrawList,
    json_buf: Vec<u8>,
}

impl Default for AetherEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl AetherEngine {
    pub fn new() -> Self {
        Self {
            sim: None,
            width: 800,
            height: 600,
            seed: 1337,
            pixel_buf: Vec::new(),
            pixel_w: 0,
            pixel_h: 0,
            render_mode: 0,
            drawlist: DrawList::default(),
            json_buf: Vec::new(),
        }
    }

    pub fn create(&mut self, id: &str, width: u32, height: u32, seed: u64) -> bool {
        self.width = width.max(64);
        self.height = height.max(64);
        self.seed = seed;
        if let Some(sim) = crate::sims::create_sim(id, self.width, self.height, self.seed) {
            self.sim = Some(sim);
            true
        } else {
            false
        }
    }

    pub fn has_sim(&self) -> bool {
        self.sim.is_some()
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(64);
        self.height = height.max(64);
        if let Some(sim) = self.sim.as_mut() {
            sim.resize(self.width, self.height);
        }
    }

    pub fn reset(&mut self) {
        if let Some(sim) = self.sim.as_mut() {
            sim.reset();
        }
    }

    pub fn step(&mut self, dt: f32) {
        if let Some(sim) = self.sim.as_mut() {
            sim.step(dt);
        }
    }

    pub fn set_param(&mut self, key: &str, value: ParamValue) {
        if let Some(sim) = self.sim.as_mut() {
            sim.set_param(key, value);
        }
    }

    pub fn apply_preset(&mut self, preset_id: &str) {
        if let Some(sim) = self.sim.as_mut() {
            sim.apply_preset(preset_id);
        }
    }

    pub fn pointer(&mut self, kind: PointerKind, x: f32, y: f32, buttons: u32) {
        if let Some(sim) = self.sim.as_mut() {
            sim.pointer(kind, x, y, buttons);
        }
    }

    pub fn render(&mut self, colormap: &str) -> u8 {
        let Some(sim) = self.sim.as_mut() else {
            return 0;
        };
        let w = self.width;
        let h = self.height;
        let needed = (w as usize) * (h as usize) * 4;
        if self.pixel_buf.len() != needed {
            self.pixel_buf.resize(needed, 0);
        }
        if sim.render_field(&mut self.pixel_buf, w, h, colormap) {
            self.pixel_w = w;
            self.pixel_h = h;
            self.render_mode = 0;
        } else {
            self.drawlist.clear([0.043, 0.055, 0.067]);
            sim.render_drawlist(&mut self.drawlist, w, h);
            self.render_mode = 1;
        }
        self.render_mode
    }

    pub fn metrics_json(&mut self) -> &[u8] {
        let Some(sim) = self.sim.as_ref() else {
            self.json_buf.clear();
            self.json_buf.extend_from_slice(b"{\"metrics\":[],\"plotKey\":null,\"plotValue\":null}");
            return &self.json_buf;
        };
        let metrics = sim.metrics();
        let primary = sim.primary_metric();
        let mut s = String::from("{\"metrics\":[");
        for (i, (k, v)) in metrics.iter().enumerate() {
            if i > 0 {
                s.push(',');
            }
            s.push_str(&format!("[\"{}\",\"{}\"]", json_escape(k), json_escape(v)));
        }
        s.push(']');
        if let Some((pk, pv)) = primary {
            s.push_str(&format!(
                ",\"plotKey\":\"{}\",\"plotValue\":{}",
                json_escape(&pk),
                if pv.is_finite() { format!("{pv}") } else { "null".into() }
            ));
        } else {
            s.push_str(",\"plotKey\":null,\"plotValue\":null");
        }
        s.push('}');
        self.json_buf.clear();
        self.json_buf.extend_from_slice(s.as_bytes());
        &self.json_buf
    }

    pub fn pixel_ptr(&self) -> *const u8 {
        self.pixel_buf.as_ptr()
    }

    pub fn pixel_len(&self) -> usize {
        self.pixel_buf.len()
    }

    pub fn pixel_width(&self) -> u32 {
        self.pixel_w
    }

    pub fn pixel_height(&self) -> u32 {
        self.pixel_h
    }

    pub fn render_mode(&self) -> u8 {
        self.render_mode
    }

    pub fn segments_ptr(&self) -> *const f32 {
        self.drawlist.segments.as_ptr()
    }

    pub fn segments_len(&self) -> usize {
        self.drawlist.segments.len()
    }

    pub fn circles_ptr(&self) -> *const f32 {
        self.drawlist.circles.as_ptr()
    }

    pub fn circles_len(&self) -> usize {
        self.drawlist.circles.len()
    }

    pub fn background(&self) -> [f32; 3] {
        self.drawlist.background
    }

    pub fn json_ptr(&self) -> *const u8 {
        self.json_buf.as_ptr()
    }

    pub fn json_len(&self) -> usize {
        self.json_buf.len()
    }
}

pub fn list_meta_json() -> String {
    let metas = crate::sims::all_meta();
    let mut s = String::from("[");
    for (mi, m) in metas.iter().enumerate() {
        if mi > 0 {
            s.push(',');
        }
        s.push_str(&format!(
            "{{\"id\":\"{}\",\"name\":\"{}\",\"category\":\"{}\",\"description\":\"{}\",\"equation\":\"{}\",\"defaultColormap\":\"{}\",\"controls\":[",
            json_escape(m.id),
            json_escape(m.name),
            json_escape(m.category),
            json_escape(m.description),
            json_escape(m.equation),
            json_escape(m.default_colormap)
        ));
        for (ci, c) in m.controls.iter().enumerate() {
            if ci > 0 {
                s.push(',');
            }
            let kind = match c.kind {
                ParamKind::Range => "range",
                ParamKind::Select => "select",
                ParamKind::Toggle => "toggle",
                ParamKind::Button => "button",
            };
            s.push_str(&format!(
                "{{\"key\":\"{}\",\"label\":\"{}\",\"type\":\"{}\",\"min\":{},\"max\":{},\"step\":{},\"default\":{},",
                json_escape(c.key),
                json_escape(c.label),
                kind,
                c.min,
                c.max,
                c.step,
                if c.kind == ParamKind::Select {
                    format!("\"{}\"", json_escape(c.default_str))
                } else if c.kind == ParamKind::Toggle {
                    if c.default_f != 0.0 { "true".into() } else { "false".into() }
                } else {
                    format!("{}", c.default_f)
                }
            ));
            s.push_str(&format!("\"unit\":\"{}\",\"options\":[", json_escape(c.unit)));
            for (oi, opt) in c.options.iter().enumerate() {
                if oi > 0 {
                    s.push(',');
                }
                s.push_str(&format!(
                    "{{\"value\":\"{}\",\"label\":\"{}\"}}",
                    json_escape(opt.value),
                    json_escape(opt.label)
                ));
            }
            s.push_str("]}");
        }
        s.push_str("],\"presets\":[");
        for (pi, p) in m.presets.iter().enumerate() {
            if pi > 0 {
                s.push(',');
            }
            s.push_str(&format!(
                "{{\"id\":\"{}\",\"name\":\"{}\"}}",
                json_escape(p.id),
                json_escape(p.name)
            ));
        }
        s.push_str("]}");
    }
    s.push(']');
    s
}

pub fn write_field(field: &[f32], w: usize, h: usize, out: &mut [u8], colormap: &str, min: f32, max: f32) {
    write_field_rgba(field, w, h, out, colormap, min, max);
}
