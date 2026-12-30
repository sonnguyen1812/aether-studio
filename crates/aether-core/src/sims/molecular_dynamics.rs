use crate::engine::{DrawList, ParamSpec, ParamValue, PointerKind, PresetSpec, SimMeta, Simulation};

pub struct MolecularDynamicsSim;

const CONTROLS: &[ParamSpec] = &[];
const PRESETS: &[PresetSpec] = &[];

impl MolecularDynamicsSim {
    pub const META: SimMeta = SimMeta {
        id: "molecular_dynamics",
        name: "Lennard-Jones Molecular Dynamics",
        category: "Statistical",
        description: "Pending implementation.",
        equation: "",
        controls: CONTROLS,
        presets: PRESETS,
        default_colormap: "copper",
    };
    pub fn new(_width: u32, _height: u32, _seed: u64) -> Self { Self }
}

impl Simulation for MolecularDynamicsSim {
    fn meta(&self) -> &'static SimMeta { &Self::META }
    fn resize(&mut self, _width: u32, _height: u32) {}
    fn reset(&mut self) {}
    fn step(&mut self, _dt: f32) {}
    fn set_param(&mut self, _key: &str, _value: ParamValue) {}
    fn param(&self, _key: &str) -> Option<ParamValue> { None }
    fn apply_preset(&mut self, _preset_id: &str) {}
    fn pointer(&mut self, _kind: PointerKind, _x: f32, _y: f32, _buttons: u32) {}
    fn metrics(&self) -> Vec<(String, String)> { vec![] }
    fn render_drawlist(&mut self, _dl: &mut DrawList, _width: u32, _height: u32) -> bool { true }
}
