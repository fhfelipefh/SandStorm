use crate::entity_rules::{Species, wrap_degrees, yaw_towards};
use crate::entity_world::*;
use crate::sandworm_state::SandwormState;
use mod_api::{AttachmentCodec, AttachmentType, Compound, EntityRef, Holder, MobRef, ServerHost};

pub const VIEW: AttachmentType<Compound> = AttachmentType {
    namespace: "sandstorm",
    name: "entity_view",
    default: Compound::new,
    codec: Some(AttachmentCodec { encode: |value| Ok(value.clone()), decode: |value| Ok(value.clone()) }),
    copy_on_death: false,
    sync: true,
};

pub fn view_of(species: Species, memory: &Memory) -> Memory {
    let mut view = Memory::default();
    let mut flag = |name: &str, value: bool| view.set_flag(name, value);
    flag("deactivated", memory.flag("deactivated"));
    flag("tame", memory.uuid("owner").is_some() || memory.flag("overridden"));
    flag("sitting", memory.flag("sitting"));
    match species {
        Species::ScrapSentinel => flag("dormant", memory.flag("dormant")),
        Species::DefectiveSentinel => flag("charging", memory.int("warmup") > 0),
        Species::DerelictAutomaton => flag("overcharging", memory.flag("armed")),
        Species::ScoutDrone => flag("recharging", memory.int("recharge") > 0),
        Species::Fanghorn => flag("charging_horns", memory.int("cooldown") > 45),
        Species::Frostclaw => {
            flag("chest_burst", memory.flag("burst"));
            flag("slamming", memory.int("cooldown") > 105);
        }
        Species::CyberSteed => {
            for module in ["turret", "battery", "overdrive", "cargo"] {
                flag(module, memory.flag(module));
            }
        }
        Species::Megazord => {
            for module in ["flight", "submersible", "overdrive"] {
                flag(module, memory.flag(module));
            }
        }
        Species::CyberMole => flag("burrowed", memory.flag("burrowed")),
        Species::Golem => flag("overdrive", memory.flag("overdrive")),
        Species::AquiferBeetle => {
            flag("hibernating", !memory.flag("awake"));
            flag("steaming", memory.int("steam") > 0);
        }
        Species::NomadScavenger => flag("fleeing", memory.flag("fleeing")),
        Species::Grazer => flag("canister_broken", memory.flag("canister_broken")),
        Species::CuratorSentinel => flag("alarm", memory.int("alarm") > 0),
        Species::CyborgExcavator | Species::CyborgBuilder | Species::CyborgHarvester => {
            flag("working", memory.flag("working") && memory.has("job_x"))
        }
        _ => {}
    }
    match species {
        Species::Golem => {
            view.set("tier", memory.int("tier"));
            view.set("heat", memory.int("heat") / 50 * 50);
            view.set("attack_anim", memory.int("attack_anim"));
        }
        Species::Vulture => view.set("state", memory.int("state")),
        _ => {}
    }
    view
}

fn worm_view(host: &mut dyn ServerHost, entity: EntityRef, mob: MobRef, memory: &Memory, view: &mut Memory) {
    let state = SandwormState::from_ordinal(memory.int("state") as i32);
    view.set_flag("burrowed", state == SandwormState::Burrowed);
    view.set_flag("breaching", state == SandwormState::Breaching);
    view.set_flag("submerging", state == SandwormState::Submerging);
    let remaining = |key: &str| (35 - memory.int(key)).clamp(0, 35) * 1000 / 35;
    view.set("breach_progress", if state == SandwormState::Breaching { remaining("breach") } else { 0 });
    view.set("submerge_progress", if state == SandwormState::Submerging { remaining("submerge") } else { 0 });
    let bite = memory.int("bite");
    view.set("bite_progress", if bite > 0 { (28 - bite).clamp(0, 28) * 1000 / 28 } else { 0 });
    let target = mob.target(host).map(|living| living.entity()).and_then(|target| position(host, target));
    let pos = position(host, entity);
    if let (Some(at), Some(pos)) = (target, pos) {
        let yaw = entity.rotation(host).map(|rotation| rotation[0]).unwrap_or(0.0);
        view.set_flag("has_target", true);
        view.set("target_distance", ((at.x - pos.x).hypot(at.z - pos.z) as i64) * 1000);
        view.set("target_yaw", (wrap_degrees(yaw_towards(pos, at) - yaw) as i64 / 5 * 5) * 1000);
    }
}

pub fn publish(host: &mut dyn ServerHost, species: Species, entity: EntityRef, mob: MobRef, memory: &Memory) {
    let mut view = view_of(species, memory);
    if matches!(species, Species::Sandworm | Species::ApexSandworm) {
        worm_view(host, entity, mob, memory, &mut view);
    }
    view.set_flag("ridden", entity.is_vehicle(host) == Some(true));
    let holder = Holder::Entity(entity.id());
    let current = VIEW.get_existing(host.attachments(), holder).ok().flatten();
    if current.as_ref() != Some(&view.values) {
        let _ = VIEW.set(host.attachments(), holder, view.values);
    }
}

#[cfg(test)]
mod ent2_view_rules {
    use super::*;

    #[test]
    fn the_client_sees_beetle_sleep_and_golem_tier() {
        let mut memory = Memory::default();
        assert!(view_of(Species::AquiferBeetle, &memory).flag("hibernating"));
        memory.set_flag("awake", true);
        assert!(!view_of(Species::AquiferBeetle, &memory).flag("hibernating"));
        memory.set("tier", 3);
        assert_eq!(view_of(Species::Golem, &memory).int("tier"), 3);
    }
}
