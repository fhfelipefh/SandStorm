use crate::entity_rules::radial_falloff;
use crate::entity_world::*;
use crate::vec3::Vec3;
use mod_api::{
    BlockClick, BlockPart, EntityRef, GeneralEntityCategory, GeneralSavePolicy, Hand,
    HostSide, Identifier, InteractionResult, ItemPart, ItemStack, LevelRef, PlayerRef, ProjectileImpactEvent, Registrar,
    ServerHost, UseItemEvent, UseWithoutItemEvent,
};

const DIMENSIONS: [&str; 3] = ["minecraft:overworld", "minecraft:the_nether", "minecraft:the_end"];
const BIO_POD: &str = "sandstorm:bio_regeneration_pod";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub entity: &'static str,
    pub power: f32,
    pub inaccuracy: f32,
    pub cooldown: i32,
}

pub const LAUNCHERS: [(&str, Shot); 3] = [
    ("sandstorm:stun_grenade", Shot { entity: "sandstorm:stun_grenade", power: 1.1, inaccuracy: 1.0, cooldown: 20 }),
    ("sandstorm:nutrient_bomb", Shot { entity: "sandstorm:nutrient_bomb", power: 0.9, inaccuracy: 1.0, cooldown: 0 }),
    ("sandstorm:fiberglass_spear", Shot { entity: "sandstorm:fiberglass_spear", power: 2.5, inaccuracy: 1.0, cooldown: 20 }),
];

struct Launcher {
    item: &'static str,
    shot: Shot,
}

#[mod_api::horizon_part]
impl ItemPart for Launcher {
    fn use_item(&self, side: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = side else { return Some(InteractionResult::Success) };
        Some(launch(host, self.item, self.shot, event.player, event.hand, event.stack))
    }
}

fn dimension_of(host: &dyn ServerHost, level: LevelRef) -> Option<&'static str> {
    DIMENSIONS.into_iter().find(|dimension| host.level(dimension) == Some(level))
}

fn spend(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, stack: &ItemStack) {
    if player.is_creative(host) == Some(true) {
        return;
    }
    if let Some(living) = host.living(player.entity()) {
        let _ = living.set_hand_item(host, hand, stack.clone().shrink(1));
    }
}

fn launch(host: &mut dyn ServerHost, item: &str, shot: Shot, user: u128, hand: Hand, stack: &ItemStack) -> InteractionResult {
    let Some(player) = host.player(user) else { return InteractionResult::Fail };
    let entity = player.entity();
    let (Some(living), Some(level), Some(pos)) = (host.living(entity), entity.level(host), position(host, entity)) else {
        return InteractionResult::Fail;
    };
    let Ok(kind) = Identifier::parse(shot.entity) else { return InteractionResult::Fail };
    if host.spawn_projectile_from_rotation(living, &kind, stack, 0.0, shot.power, shot.inaccuracy).is_none() {
        return InteractionResult::Fail;
    }
    let throw = match item {
        "sandstorm:fiberglass_spear" => "sandstorm:item.fiberglass_spear.throw",
        _ => "minecraft:entity.splash_potion.throw",
    };
    sound(host, level, throw, pos, 0.6, 0.8);
    spend(host, player, hand, stack);
    if shot.cooldown > 0 {
        player.set_item_cooldown(host, item, shot.cooldown);
    }
    InteractionResult::Success
}

pub fn on_tick(host: &mut dyn ServerHost, kind: &str, id: u32) {
    if kind != "sandstorm:medbay_seat" {
        return;
    }
    let Some(seat) = host.entity(id) else { return };
    let (Some(level), Some(pos)) = (seat.level(host), position(host, seat)) else { return };
    let cell = [pos.x.floor() as i32, pos.y.floor() as i32, pos.z.floor() as i32];
    if seat.is_vehicle(host) != Some(true) || block_id(host, level, cell) != BIO_POD {
        seat.discard(host);
    }
}

struct Pod;

#[mod_api::horizon_part]
impl BlockPart for Pod {
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let click: &BlockClick<'_> = event.click;
        let player = host.player(click.player)?;
        let entity = player.entity();
        if entity.is_shift_key_down(host) == Some(true) || entity.vehicle(host).is_some() {
            return None;
        }
        let level = entity.level(host)?;
        let dimension = dimension_of(host, level)?;
        let pos = click.pos;
        let at = [f64::from(pos[0]) + 0.5, f64::from(pos[1]) + 0.1, f64::from(pos[2]) + 0.5];
        let occupied = !entities_in(host, level, around(Vec3::new(at[0], at[1], at[2]), 0.4, 0.4, 0.4))
            .into_iter()
            .all(|other| kind_id(host, other) != "sandstorm:medbay_seat");
        if occupied {
            return None;
        }
        let id = host.summon(dimension, "sandstorm:medbay_seat", at, Default::default())?;
        let seat = host.entity(id)?;
        if !entity.start_riding(host, seat, true) {
            seat.discard(host);
            return None;
        }
        sound(host, level, "minecraft:block.iron_door.close", Vec3::new(at[0], at[1], at[2]), 0.8, 1.2);
        sound(host, level, "minecraft:block.beacon.activate", Vec3::new(at[0], at[1], at[2]), 0.6, 1.5);
        tell(host, player, "telemetry.sandstorm.medbay_entered");
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    r.declare_general_entity("graviton_sphere", GeneralEntityCategory::Misc, 0.9, 0.9, GeneralSavePolicy::NoSave, false, 10, 2, 1, &[])
        .expect("graviton sphere entity type");
    r.declare_general_entity("medbay_seat", GeneralEntityCategory::Misc, 0.01, 0.01, GeneralSavePolicy::NoSave, true, 5, 3, 1, &[])
        .expect("medbay seat entity type");
    let pod = r.block_key(BIO_POD);
    r.block_part(pod, Pod);
    for (item, shot) in LAUNCHERS {
        let key = r.item_key(item);
        r.item_part(key, Launcher { item, shot });
    }
}

fn stun(host: &mut dyn ServerHost, level: LevelRef, at: Vec3, projectile: EntityRef) {
    sound(host, level, "minecraft:entity.generic.explode", at, 1.2, 1.8);
    sound(host, level, "minecraft:block.bell.use", at, 1.0, 2.0);
    particles(host, level, "minecraft:explosion", at, Vec3::ZERO, 0.0, 1);
    particles(host, level, "minecraft:electric_spark", at, Vec3::new(0.5, 0.5, 0.5), 0.15, 30);
    for target in living_in(host, level, around(at, 7.0, 7.0, 7.0), projectile) {
        let distance = target.pos.distance_to(at);
        if distance > 7.0 {
            continue;
        }
        let factor = radial_falloff(distance, 7.0);
        hurt(host, target.entity, "minecraft:generic", (4.0 * factor + 1.0) as f32, None);
        let scaled = |base: f64, floor: i32| (base * factor) as i32 + floor;
        if target.kind == "minecraft:player" {
            if !untouchable(host, target.entity) {
                effect(host, target.entity, "minecraft:blindness", scaled(140.0, 40), 0);
                effect(host, target.entity, "minecraft:darkness", scaled(100.0, 20), 0);
                effect(host, target.entity, "minecraft:slowness", scaled(80.0, 20), 2);
            }
        } else {
            effect(host, target.entity, "minecraft:slowness", scaled(120.0, 40), 3);
            effect(host, target.entity, "minecraft:weakness", scaled(120.0, 40), 2);
            calm(host, target.entity);
        }
    }
}

fn calm(host: &mut dyn ServerHost, entity: EntityRef) {
    if let Some(mob) = host.mob(entity) {
        mob.set_target(host, None);
        mob.stop(host);
    }
}

pub fn on_impact(host: &mut dyn ServerHost, event: &mut ProjectileImpactEvent<'_>) {
    if !event.kind.starts_with("sandstorm:") {
        return;
    }
    let Some(level) = host.level(event.dimension) else { return };
    let Some(projectile) = host.entity(event.projectile) else { return };
    let owner = host.entity(event.owner);
    let at = vector(event.at);
    match event.kind {
        "sandstorm:stun_grenade" => stun(host, level, at, projectile),
        "sandstorm:fiberglass_spear" => {
            if let Some(victim) = event.entity.and_then(|id| host.entity(id)) {
                hurt(host, victim, "minecraft:thrown", 24.0, owner);
                particles(host, level, "minecraft:crit", at, Vec3::new(0.3, 0.3, 0.3), 0.2, 20);
            }
            sound(host, level, "sandstorm:item.fiberglass_spear.shatter", at, 1.2, 1.1);
        }
        "sandstorm:nutrient_bomb" => {
            sound(host, level, "minecraft:entity.splash_potion.break", at, 1.0, 1.2);
            particles(host, level, "minecraft:happy_villager", at, Vec3::new(0.5, 0.3, 0.5), 0.1, 24);
        }
        _ => {}
    }
}

#[cfg(test)]
mod entity_projectile_rules {
    use super::*;

    #[test]
    fn every_launcher_and_thrown_type_is_declared() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/sandstorm/horizon");
        for (item, shot) in LAUNCHERS {
            let item = item.trim_start_matches("sandstorm:");
            assert!(root.join(format!("item/{item}.json")).exists(), "{item}");
            let entity = shot.entity.trim_start_matches("sandstorm:");
            assert!(root.join(format!("entity_type/{entity}.json")).exists(), "{entity}");
        }
    }
}
