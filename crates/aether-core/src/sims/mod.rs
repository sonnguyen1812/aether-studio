pub mod nbody;

use crate::engine::{SimMeta, Simulation};

pub fn create_sim(id: &str, width: u32, height: u32, seed: u64) -> Option<Box<dyn Simulation>> {
    match id {
        "nbody" => Some(Box::new(nbody::NBodySim::new(width, height, seed))),
        _ => None,
    }
}

pub fn all_meta() -> Vec<&'static SimMeta> {
    vec![&nbody::NBodySim::META]
}
