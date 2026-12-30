pub mod blackhole;
pub mod boids;
pub mod cloth;
pub mod dla;
pub mod electrostatic;
pub mod epidemic;
pub mod fluid;
pub mod fractal;
pub mod galton;
pub mod ising;
pub mod kuramoto;
pub mod lenia;
pub mod lorenz;
pub mod nbody;
pub mod orbital3d;
pub mod pendulum;
pub mod physarum;
pub mod plasma;
pub mod quantum;
pub mod rayoptics;
pub mod reaction;
pub mod sandpile;
pub mod sph;
pub mod traffic;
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
        "kuramoto" => Some(Box::new(kuramoto::KuramotoSim::new(width, height, seed))),
        "rayoptics" => Some(Box::new(rayoptics::RayOpticsSim::new(width, height, seed))),
        "dla" => Some(Box::new(dla::DlaSim::new(width, height, seed))),
        "orbital3d" => Some(Box::new(orbital3d::Orbital3dSim::new(width, height, seed))),
        "electrostatic" => Some(Box::new(electrostatic::ElectrostaticSim::new(width, height, seed))),
        "sph" => Some(Box::new(sph::SphSim::new(width, height, seed))),
        "physarum" => Some(Box::new(physarum::PhysarumSim::new(width, height, seed))),
        "lenia" => Some(Box::new(lenia::LeniaSim::new(width, height, seed))),
        "blackhole" => Some(Box::new(blackhole::BlackHoleSim::new(width, height, seed))),
        "traffic" => Some(Box::new(traffic::TrafficSim::new(width, height, seed))),
        "epidemic" => Some(Box::new(epidemic::EpidemicSim::new(width, height, seed))),
        "galton" => Some(Box::new(galton::GaltonSim::new(width, height, seed))),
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
        &kuramoto::KuramotoSim::META,
        &rayoptics::RayOpticsSim::META,
        &dla::DlaSim::META,
        &orbital3d::Orbital3dSim::META,
        &electrostatic::ElectrostaticSim::META,
        &sph::SphSim::META,
        &physarum::PhysarumSim::META,
        &lenia::LeniaSim::META,
        &blackhole::BlackHoleSim::META,
        &traffic::TrafficSim::META,
        &epidemic::EpidemicSim::META,
        &galton::GaltonSim::META,
    ]
}
