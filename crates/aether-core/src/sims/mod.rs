pub mod airfoil;
pub mod billiards;
pub mod blackhole;
pub mod bloch;
pub mod boids;
pub mod brownian;
pub mod bz_reaction;
pub mod cahn_hilliard;
pub mod celauto;
pub mod chaos_map;
pub mod chua_circuit;
pub mod chladni;
pub mod cloth;
pub mod coupled_pendulums;
pub mod crystal_growth;
pub mod dla;
pub mod double_pendulum;
pub mod elastic_beam;
pub mod electrostatic;
pub mod em_wave;
pub mod epidemic;
pub mod erosion;
pub mod falling_sand;
pub mod fluid;
pub mod fourier_optics;
pub mod fitzhugh_nagumo;
pub mod fractal;
pub mod fpu_chain;
pub mod galton;
pub mod gpe;
pub mod grav_wave;
pub mod hard_disks;
pub mod heat_engine;
pub mod heat_flow;
pub mod hopfield;
pub mod hydrogen;
pub mod ising;
pub mod izhikevich_network;
pub mod ising_3d;
pub mod kelvin_helmholtz;
pub mod kuramoto;
pub mod lenia;
pub mod lorenz;
pub mod lotka_volterra;
pub mod magnetic_pendulum;
pub mod maxwell_2d;
pub mod mandelbulb;
pub mod mhd;
pub mod molecular_dynamics;
pub mod nbody;
pub mod ocean_wave;
pub mod orbital3d;
pub mod orbital_resonance;
pub mod pendulum;
pub mod percolation;
pub mod phonon_lattice;
pub mod phyllotaxis;
pub mod physarum;
pub mod plasma;
pub mod plasma_pic;
pub mod porous_flow;
pub mod precession;
pub mod quantum;
pub mod quantum_walk;
pub mod rayleigh_benard;
pub mod quasicrystal;
pub mod raymarch3d;
pub mod rayoptics;
pub mod reaction;
pub mod relativity;
pub mod rayleigh_taylor;
pub mod rigid_body;
pub mod rossler_attractor;
pub mod sandpile;
pub mod seismic;
pub mod shock_tube;
pub mod sine_gordon;
pub mod slime_mold;
pub mod soliton;
pub mod sph;
pub mod spin_wave;
pub mod spiral_galaxy;
pub mod stochastic_resonance;
pub mod traffic;
pub mod three_body;
pub mod turing;
pub mod vortex;
pub mod wave;
pub mod wildfire;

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
        "hard_disks" => Some(Box::new(hard_disks::HardDisksSim::new(width, height, seed))),
        "erosion" => Some(Box::new(erosion::ErosionSim::new(width, height, seed))),
        "billiards" => Some(Box::new(billiards::BilliardsSim::new(width, height, seed))),
        "chladni" => Some(Box::new(chladni::ChladniSim::new(width, height, seed))),
        "raymarch3d" => Some(Box::new(raymarch3d::Raymarch3dSim::new(width, height, seed))),
        "falling_sand" => Some(Box::new(falling_sand::FallingSandSim::new(width, height, seed))),
        "wildfire" => Some(Box::new(wildfire::WildfireSim::new(width, height, seed))),
        "celauto" => Some(Box::new(celauto::CelautoSim::new(width, height, seed))),
        "chaos_map" => Some(Box::new(chaos_map::ChaosMapSim::new(width, height, seed))),
        "vortex" => Some(Box::new(vortex::VortexSim::new(width, height, seed))),
        "soliton" => Some(Box::new(soliton::SolitonSim::new(width, height, seed))),
        "em_wave" => Some(Box::new(em_wave::EmWaveSim::new(width, height, seed))),
        "hydrogen" => Some(Box::new(hydrogen::HydrogenSim::new(width, height, seed))),
        "brownian" => Some(Box::new(brownian::BrownianSim::new(width, height, seed))),
        "crystal_growth" => Some(Box::new(crystal_growth::CrystalGrowthSim::new(width, height, seed))),
        "seismic" => Some(Box::new(seismic::SeismicSim::new(width, height, seed))),
        "rigid_body" => Some(Box::new(rigid_body::RigidBodySim::new(width, height, seed))),
        "percolation" => Some(Box::new(percolation::PercolationSim::new(width, height, seed))),
        "gpe" => Some(Box::new(gpe::GpeSim::new(width, height, seed))),
        "elastic_beam" => Some(Box::new(elastic_beam::ElasticBeamSim::new(width, height, seed))),
        "magnetic_pendulum" => Some(Box::new(magnetic_pendulum::MagneticPendulumSim::new(width, height, seed))),
        "spin_wave" => Some(Box::new(spin_wave::SpinWaveSim::new(width, height, seed))),
        "mhd" => Some(Box::new(mhd::MhdSim::new(width, height, seed))),
        "fourier_optics" => Some(Box::new(fourier_optics::FourierOpticsSim::new(width, height, seed))),
        "molecular_dynamics" => Some(Box::new(molecular_dynamics::MolecularDynamicsSim::new(width, height, seed))),
        "plasma_pic" => Some(Box::new(plasma_pic::PlasmaPicSim::new(width, height, seed))),
        "quasicrystal" => Some(Box::new(quasicrystal::QuasicrystalSim::new(width, height, seed))),
        "airfoil" => Some(Box::new(airfoil::AirfoilSim::new(width, height, seed))),
        "shock_tube" => Some(Box::new(shock_tube::ShockTubeSim::new(width, height, seed))),
        "heat_flow" => Some(Box::new(heat_flow::HeatFlowSim::new(width, height, seed))),
        "stochastic_resonance" => Some(Box::new(stochastic_resonance::StochasticResonanceSim::new(width, height, seed))),
        "grav_wave" => Some(Box::new(grav_wave::GravWaveSim::new(width, height, seed))),
        "cahn_hilliard" => Some(Box::new(cahn_hilliard::CahnHilliardSim::new(width, height, seed))),
        "sine_gordon" => Some(Box::new(sine_gordon::SineGordonSim::new(width, height, seed))),
        "bloch" => Some(Box::new(bloch::BlochSim::new(width, height, seed))),
        "ocean_wave" => Some(Box::new(ocean_wave::OceanWaveSim::new(width, height, seed))),
        "porous_flow" => Some(Box::new(porous_flow::PorousFlowSim::new(width, height, seed))),
        "heat_engine" => Some(Box::new(heat_engine::HeatEngineSim::new(width, height, seed))),
        "relativity" => Some(Box::new(relativity::RelativitySim::new(width, height, seed))),
        "spiral_galaxy" => Some(Box::new(spiral_galaxy::SpiralGalaxySim::new(width, height, seed))),
        "phyllotaxis" => Some(Box::new(phyllotaxis::PhyllotaxisSim::new(width, height, seed))),
        "phonon_lattice" => Some(Box::new(phonon_lattice::PhononLatticeSim::new(width, height, seed))),
        "precession" => Some(Box::new(precession::PrecessionSim::new(width, height, seed))),
        "slime_mold" => Some(Box::new(slime_mold::SlimeMoldSim::new(width, height, seed))),
        "double_pendulum" => Some(Box::new(double_pendulum::DoublePendulumSim::new(width, height, seed))),
        "bz_reaction" => Some(Box::new(bz_reaction::BzReactionSim::new(width, height, seed))),
        "kelvin_helmholtz" => Some(Box::new(kelvin_helmholtz::KelvinHelmholtzSim::new(width, height, seed))),
        "turing" => Some(Box::new(turing::TuringSim::new(width, height, seed))),
        "hopfield" => Some(Box::new(hopfield::HopfieldSim::new(width, height, seed))),
        "rayleigh_benard" => Some(Box::new(rayleigh_benard::RayleighBenardSim::new(width, height, seed))),
        "ising_3d" => Some(Box::new(ising_3d::Ising3dSim::new(width, height, seed))),
        "lotka_volterra" => Some(Box::new(lotka_volterra::LotkaVolterraSim::new(width, height, seed))),
        "chua_circuit" => Some(Box::new(chua_circuit::ChuaCircuitSim::new(width, height, seed))),
        "coupled_pendulums" => Some(Box::new(coupled_pendulums::CoupledPendulumsSim::new(width, height, seed))),
        "izhikevich_network" => Some(Box::new(izhikevich_network::IzhikevichNetworkSim::new(width, height, seed))),
        "three_body" => Some(Box::new(three_body::ThreeBodySim::new(width, height, seed))),
        "fitzhugh_nagumo" => Some(Box::new(fitzhugh_nagumo::FitzhughNagumoSim::new(width, height, seed))),
        "mandelbulb" => Some(Box::new(mandelbulb::MandelbulbSim::new(width, height, seed))),
        "rossler_attractor" => Some(Box::new(rossler_attractor::RosslerAttractorSim::new(width, height, seed))),
        "rayleigh_taylor" => Some(Box::new(rayleigh_taylor::RayleighTaylorSim::new(width, height, seed))),
        "maxwell_2d" => Some(Box::new(maxwell_2d::Maxwell2dSim::new(width, height, seed))),
        "orbital_resonance" => Some(Box::new(orbital_resonance::OrbitalResonanceSim::new(width, height, seed))),
        "fpu_chain" => Some(Box::new(fpu_chain::FpuChainSim::new(width, height, seed))),
        "quantum_walk" => Some(Box::new(quantum_walk::QuantumWalkSim::new(width, height, seed))),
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
        &hard_disks::HardDisksSim::META,
        &erosion::ErosionSim::META,
        &billiards::BilliardsSim::META,
        &chladni::ChladniSim::META,
        &raymarch3d::Raymarch3dSim::META,
        &falling_sand::FallingSandSim::META,
        &wildfire::WildfireSim::META,
        &celauto::CelautoSim::META,
        &chaos_map::ChaosMapSim::META,
        &vortex::VortexSim::META,
        &soliton::SolitonSim::META,
        &em_wave::EmWaveSim::META,
        &hydrogen::HydrogenSim::META,
        &brownian::BrownianSim::META,
        &crystal_growth::CrystalGrowthSim::META,
        &seismic::SeismicSim::META,
        &rigid_body::RigidBodySim::META,
        &percolation::PercolationSim::META,
        &gpe::GpeSim::META,
        &elastic_beam::ElasticBeamSim::META,
        &magnetic_pendulum::MagneticPendulumSim::META,
        &spin_wave::SpinWaveSim::META,
        &mhd::MhdSim::META,
        &fourier_optics::FourierOpticsSim::META,
        &molecular_dynamics::MolecularDynamicsSim::META,
        &plasma_pic::PlasmaPicSim::META,
        &quasicrystal::QuasicrystalSim::META,
        &airfoil::AirfoilSim::META,
        &shock_tube::ShockTubeSim::META,
        &heat_flow::HeatFlowSim::META,
        &stochastic_resonance::StochasticResonanceSim::META,
        &grav_wave::GravWaveSim::META,
        &cahn_hilliard::CahnHilliardSim::META,
        &sine_gordon::SineGordonSim::META,
        &bloch::BlochSim::META,
        &ocean_wave::OceanWaveSim::META,
        &porous_flow::PorousFlowSim::META,
        &heat_engine::HeatEngineSim::META,
        &relativity::RelativitySim::META,
        &spiral_galaxy::SpiralGalaxySim::META,
        &phyllotaxis::PhyllotaxisSim::META,
        &phonon_lattice::PhononLatticeSim::META,
        &precession::PrecessionSim::META,
        &slime_mold::SlimeMoldSim::META,
        &double_pendulum::DoublePendulumSim::META,
        &bz_reaction::BzReactionSim::META,
        &kelvin_helmholtz::KelvinHelmholtzSim::META,
        &turing::TuringSim::META,
        &hopfield::HopfieldSim::META,
        &rayleigh_benard::RayleighBenardSim::META,
        &ising_3d::Ising3dSim::META,
        &lotka_volterra::LotkaVolterraSim::META,
        &chua_circuit::ChuaCircuitSim::META,
        &coupled_pendulums::CoupledPendulumsSim::META,
        &izhikevich_network::IzhikevichNetworkSim::META,
        &three_body::ThreeBodySim::META,
        &fitzhugh_nagumo::FitzhughNagumoSim::META,
        &mandelbulb::MandelbulbSim::META,
        &rossler_attractor::RosslerAttractorSim::META,
        &rayleigh_taylor::RayleighTaylorSim::META,
        &maxwell_2d::Maxwell2dSim::META,
        &orbital_resonance::OrbitalResonanceSim::META,
        &fpu_chain::FpuChainSim::META,
        &quantum_walk::QuantumWalkSim::META,
    ]
}
