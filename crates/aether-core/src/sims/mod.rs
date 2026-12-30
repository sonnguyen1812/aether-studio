pub mod boids;
pub mod cloth;
pub mod fluid;
pub mod fractal;
pub mod ising;
pub mod lorenz;
pub mod nbody;
pub mod pendulum;
pub mod plasma;
pub mod quantum;
pub mod reaction;
pub mod sandpile;
pub mod wave;

use crate::engine::{SimMeta, Simulation};

pub fn create_sim(id: &str, width: u32, height: u32, seed: u64) -> Option<Box<dyn Simulation>> {
    match id {
        "nbody" => Some(Box::new(nbody::NBodySim::new(width, height, seed))),
        "fluid" => Some(Box::new(fluid::FluidSim::new(width, height, seed))),
        "wave" => Some(Box::new(wave::WaveSim::new(width, height, seed))),
        "pendulum" => Some(Box::new(pendulum::PendulumSim::new(width, height, seed))),
        "lorenz" => Some(Box::new(lorenz::LorenzSim::new(width, height, seed))),
        "reaction" => Some(Box::new(reaction::ReactionSim::new(width, height, seed))),
        "plasma" => Some(Box::new(plasma::PlasmaSim::new(width, height, seed))),
        "fractal" => Some(Box::new(fractal::FractalSim::new(width, height, seed))),
        "quantum" => Some(Box::new(quantum::QuantumSim::new(width, height, seed))),
        "ising" => Some(Box::new(ising::IsingSim::new(width, height, seed))),
        "sandpile" => Some(Box::new(sandpile::SandpileSim::new(width, height, seed))),
        "cloth" => Some(Box::new(cloth::ClothSim::new(width, height, seed))),
        "boids" => Some(Box::new(boids::BoidsSim::new(width, height, seed))),
        _ => None,
    }
}

pub fn all_meta() -> Vec<&'static SimMeta> {
    vec![
        &nbody::NBodySim::META,
        &fluid::FluidSim::META,
        &wave::WaveSim::META,
        &pendulum::PendulumSim::META,
        &lorenz::LorenzSim::META,
        &reaction::ReactionSim::META,
        &plasma::PlasmaSim::META,
        &fractal::FractalSim::META,
        &quantum::QuantumSim::META,
        &ising::IsingSim::META,
        &sandpile::SandpileSim::META,
        &cloth::ClothSim::META,
        &boids::BoidsSim::META,
    ]
}
