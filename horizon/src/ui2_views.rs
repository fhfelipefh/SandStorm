use crate::ui2_canvas::Canvas;
use mod_api::{ClientHost, Screen};

pub trait View: Sync {
    fn screen(&self) -> Screen;
    fn draw(&self, host: &dyn ClientHost, canvas: &mut Canvas<'_>, data: &[i32]);
    fn click(&self, data: &[i32], at: [f32; 2]) -> Option<i32>;
    fn tooltip(&self, host: &dyn ClientHost, data: &[i32], at: [f32; 2]) -> Vec<String>;
}

pub fn view(name: &str) -> Option<&'static dyn View> {
    Some(match name {
        "atmospheric_terraformer" => &crate::ui2_terraformer::TerraformerView,
        "kinetic_shield_generator" => &crate::ui2_shield::ShieldView,
        "cryo_revival_vat" => &crate::ui2_cryo::CryoView,
        "spectral_survey_telescope" => &crate::ui2_telescope::TelescopeView,
        "autonomous_sonic_turret" => &crate::ui2_turret::TurretView,
        "orbital_mass_driver" => &crate::ui2_driver::DriverView,
        "bio_regeneration_pod" => &crate::gap3_cyber::PodView,
        "cyborg_incubator_vat" => &crate::gap3_cyber::VatView,
        "cyborg_docking_station" => &crate::gap3_cyber::DockView,
        "grid_monitor_console" => &crate::gap3_grid::GridView,
        "kinetic_railgun" => &crate::gap3_weapons::RailgunView,
        "electric_fence_pylon" => &crate::gap3_weapons::PylonView,
        "cryogenic_atmospheric_chiller" => &crate::ui2_devices::ChillerView,
        "plasma_shield_generator" => &crate::ui2_devices::PlasmaView,
        "holo_tactical_spire" => &crate::ui2_devices::SpireView,
        "quantum_sleeper_pod" => &crate::ui2_sleeper::SleeperView,
        "quantum_disk_drive" => &crate::ui2_drive::DriveView,
        _ => return None,
    })
}
