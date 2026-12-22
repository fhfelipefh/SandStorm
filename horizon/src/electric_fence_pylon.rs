pub const MAX_ENERGY: i32 = 20000;
pub const REDSTONE_FUEL: i32 = 400;
pub const REDSTONE_BLOCK_FUEL: i32 = 3600;

pub fn fuel_energy(item: &str) -> i32 {
    match item {
        "minecraft:redstone" => REDSTONE_FUEL,
        "minecraft:redstone_block" => REDSTONE_BLOCK_FUEL,
        _ => 0,
    }
}

#[derive(Default)]
pub struct Pylon {
    energy: i32,
    mode: i32,
    redstone_powered: bool,
    connected: bool,
    connected_count: i32,
}

impl Pylon {
    pub fn energy(&self) -> i32 {
        self.energy
    }

    pub fn mode(&self) -> i32 {
        self.mode
    }

    pub fn set_energy(&mut self, energy: i32) {
        self.energy = energy.clamp(0, MAX_ENERGY);
    }

    pub fn set_mode(&mut self, mode: i32) {
        self.mode = mode.rem_euclid(3);
    }

    pub fn set_redstone_powered(&mut self, powered: bool) {
        self.redstone_powered = powered;
    }

    pub fn cycle_mode(&mut self) {
        self.mode = (self.mode + 1) % 3;
    }

    pub fn is_armed(&self) -> bool {
        if self.mode == 2 || self.energy <= 0 {
            return false;
        }
        self.mode == 1 || self.redstone_powered
    }

    pub fn is_connected(&self) -> bool {
        self.connected
    }

    pub fn data(&self, index: usize) -> i32 {
        match index {
            0 => self.energy & 0xFFFF,
            1 => (self.energy >> 16) & 0xFFFF,
            2 => self.mode,
            3 => self.is_armed() as i32,
            4 => self.connected as i32,
            5 => self.connected_count,
            _ => 0,
        }
    }

    pub fn charge_percentage(&self) -> f32 {
        self.energy as f32 / MAX_ENERGY as f32
    }
}
