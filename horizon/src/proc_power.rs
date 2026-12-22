use crate::machine::MachineState;
use crate::proc_common::{NEIGHBORS, block_id, level_in_place, offset, read_int};
use mod_api::{Compound, ServerHost, Tag};

const ACCUMULATOR: &str = "sandstorm:solid_state_accumulator";
pub const ACCUMULATOR_KEY: &str = "storedEnergy";

pub fn draw_power(host: &mut dyn ServerHost, pos: [i32; 3], state: &mut MachineState) {
    let Some(level) = level_in_place(host) else {
        return;
    };
    for (step, _) in NEIGHBORS {
        if state.energy >= state.max_energy {
            return;
        }
        let neighbor = offset(pos, step);
        if block_id(host, level, neighbor) != ACCUMULATOR {
            continue;
        }
        let Some(entity) = host.block_entity(level, neighbor) else {
            continue;
        };
        let Some(data) = entity.data(host) else {
            continue;
        };
        let stored = read_int(&data, ACCUMULATOR_KEY);
        let drained = state.absorb_accumulator(stored);
        if drained > 0 {
            let mut patch = Compound::new();
            patch.insert(ACCUMULATOR_KEY.into(), Tag::Int(stored - drained));
            let _ = entity.merge_data(host, patch);
        }
    }
}
