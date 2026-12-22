use crate::item_fx as fx;
use crate::item_sim::{self, Kind};
use crate::event_emp;
use crate::item_suit;
use mod_api::{
    ClipBlock, ClipFluid, EntityRef, Hand, HostSide, InteractionResult, ItemPart, LevelRef, LivingRef, PlayerRef,
    Registrar, ServerHost, Text, UseItemEvent,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weapon {
    SonicCannon,
    PlasmaRifle,
    HeavyPlasmaCannon,
    CryoLance,
    RailgunHarpoon,
    EmpBlaster,
    AutoEmpGrenade,
    SmokeGrenade,
    ToxinDart,
    MiniNukeLauncher,
    GravitonLapse,
    GravitonReversal,
    GravitonVoid,
}

impl Weapon {
    pub const ALL: [Weapon; 13] = [
        Weapon::SonicCannon,
        Weapon::PlasmaRifle,
        Weapon::HeavyPlasmaCannon,
        Weapon::CryoLance,
        Weapon::RailgunHarpoon,
        Weapon::EmpBlaster,
        Weapon::AutoEmpGrenade,
        Weapon::SmokeGrenade,
        Weapon::ToxinDart,
        Weapon::MiniNukeLauncher,
        Weapon::GravitonLapse,
        Weapon::GravitonReversal,
        Weapon::GravitonVoid,
    ];

    pub fn item(self) -> &'static str {
        match self {
            Self::SonicCannon => "sandstorm:sonic_cannon",
            Self::PlasmaRifle => "sandstorm:plasma_rifle",
            Self::HeavyPlasmaCannon => "sandstorm:heavy_plasma_cannon",
            Self::CryoLance => "sandstorm:cryo_lance",
            Self::RailgunHarpoon => "sandstorm:apex_railgun_harpoon",
            Self::EmpBlaster => "sandstorm:emp_blaster",
            Self::AutoEmpGrenade => "sandstorm:auto_emp_grenade",
            Self::SmokeGrenade => "sandstorm:smoke_grenade",
            Self::ToxinDart => "sandstorm:paralytic_toxin_dart",
            Self::MiniNukeLauncher => "sandstorm:mini_nuke_launcher",
            Self::GravitonLapse => "sandstorm:graviton_lapse_cannon",
            Self::GravitonReversal => "sandstorm:graviton_reversal_cannon",
            Self::GravitonVoid => "sandstorm:graviton_void_cannon",
        }
    }

    pub fn cooldown(self) -> i32 {
        match self {
            Self::SonicCannon => 25,
            Self::PlasmaRifle => 7,
            Self::HeavyPlasmaCannon => 18,
            Self::CryoLance => 20,
            Self::RailgunHarpoon => 40,
            Self::EmpBlaster => 400,
            Self::AutoEmpGrenade | Self::SmokeGrenade => 20,
            Self::ToxinDart => 15,
            Self::MiniNukeLauncher => 100,
            Self::GravitonLapse => 30,
            Self::GravitonReversal => 35,
            Self::GravitonVoid => 50,
        }
    }

    pub fn energy_cost(self) -> i64 {
        match self {
            Self::SonicCannon => 2500,
            Self::PlasmaRifle => 800,
            Self::HeavyPlasmaCannon => 1800,
            Self::CryoLance => 500,
            Self::GravitonLapse => 3000,
            Self::GravitonReversal => 3500,
            Self::GravitonVoid => 6000,
            _ => 0,
        }
    }
}

pub struct WeaponPart(pub Weapon);

#[mod_api::horizon_part]
impl ItemPart for WeaponPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        match host {
            HostSide::Client(_) => Some(InteractionResult::Success),
            HostSide::Server(host) => Some(fire(host, self.0, event.player, event.player_entity_id, event.hand)),
        }
    }
}

struct Shooter {
    player: PlayerRef,
    entity: EntityRef,
    living: LivingRef,
    level: LevelRef,
    feet: [f64; 3],
    eye: [f64; 3],
    look: [f64; 3],
    creative: bool,
}

fn shooter(host: &dyn ServerHost, player: u128, entity_id: i32) -> Option<Shooter> {
    let player = host.player(player)?;
    let (entity, living) = fx::player_living(host, entity_id)?;
    Some(Shooter {
        player,
        entity,
        living,
        level: player.level(host)?,
        feet: entity.position(host)?,
        eye: entity.eye_position(host)?,
        look: fx::normalize(entity.view_vector(host)?),
        creative: player.is_creative(host) == Some(true),
    })
}

fn ray_end(host: &dyn ServerHost, shot: &Shooter, range: f64, fluids: ClipFluid) -> ([f64; 3], Option<[i32; 3]>) {
    let end = fx::add(shot.eye, fx::scale(shot.look, range));
    match shot.level.clip(host, shot.eye, end, ClipBlock::Collider, fluids) {
        Some(hit) if !hit.miss => (hit.location, Some(hit.block)),
        _ => (end, None),
    }
}

fn pierced(host: &dyn ServerHost, shot: &Shooter, end: [f64; 3], grow: f64, hostile_only: bool) -> Vec<(f64, EntityRef, LivingRef)> {
    let min = std::array::from_fn(|axis| shot.eye[axis].min(end[axis]) - 1.5);
    let max = std::array::from_fn(|axis| shot.eye[axis].max(end[axis]) + 1.5);
    let mut hits: Vec<_> = fx::living_around(host, shot.level, min, max, Some(shot.entity))
        .into_iter()
        .filter(|(entity, _)| !hostile_only || fx::is_hostile(host, *entity))
        .filter_map(|(entity, living)| {
            let bounds = entity.bounding_box(host)?;
            fx::segment_hits_box(shot.eye, end, bounds, grow).map(|at| (at, entity, living))
        })
        .collect();
    hits.sort_by(|left, right| left.0.total_cmp(&right.0));
    hits
}

fn trail(host: &mut dyn ServerHost, level: LevelRef, from: [f64; 3], to: [f64; 3], name: &str, step: f64) {
    let delta = fx::sub(to, from);
    let steps = (fx::length(delta) / step) as usize;
    for index in 1..=steps.min(150) {
        let at = fx::add(from, fx::scale(delta, index as f64 / (steps + 1) as f64));
        fx::particles(host, level, name, at, [0.03; 3], 0.01, 1);
    }
}

fn no_power(host: &mut dyn ServerHost, shot: &Shooter) -> InteractionResult {
    fx::notify(host, shot.player, "tooltip.sandstorm.weapon.no_power", Vec::new());
    fx::sound(host, shot.level, shot.feet, "sandstorm:suit.battery.low", 1.0, 1.0);
    InteractionResult::Fail
}

fn wear(host: &mut dyn ServerHost, shot: &Shooter, hand: Hand) {
    if !shot.creative {
        shot.living.hurt_and_break(host, fx::hand_slot(hand), 1);
    }
}

fn spend(host: &mut dyn ServerHost, shot: &Shooter, hand: Hand) {
    if !shot.creative {
        fx::consume_held(host, shot.living, hand);
    }
}

fn take_ammo(host: &mut dyn ServerHost, player: PlayerRef, id: &str) -> bool {
    let slots = player.inventory_slots(host).unwrap_or_default();
    let found = slots.into_iter().find(|(_, stack)| fx::item_id(host, stack) == id);
    let Some((slot, stack)) = found else {
        return false;
    };
    player.set_inventory_slot(host, slot, stack.shrink(1)).is_ok()
}

fn fire(host: &mut dyn ServerHost, weapon: Weapon, player: u128, entity_id: i32, hand: Hand) -> InteractionResult {
    let Some(shot) = shooter(host, player, entity_id) else {
        return InteractionResult::Pass;
    };
    let cost = weapon.energy_cost();
    let mut powered = true;
    if cost > 0 {
        powered = item_suit::consume(host, shot.player, cost);
        if !powered && weapon != Weapon::CryoLance {
            return no_power(host, &shot);
        }
    }
    if weapon == Weapon::MiniNukeLauncher && !shot.creative && !take_ammo(host, shot.player, "sandstorm:mini_nuke") {
        fx::chat(host, shot.player, "tooltip.sandstorm.mini_nuke_launcher.no_ammo", Vec::new());
        fx::sound(host, shot.level, shot.feet, "minecraft:block.dispenser.fail", 1.0, 0.8);
        return InteractionResult::Fail;
    }
    shot.player.set_item_cooldown(host, weapon.item(), weapon.cooldown());
    match weapon {
        Weapon::SonicCannon => sonic(host, &shot),
        Weapon::PlasmaRifle => plasma(host, &shot),
        Weapon::HeavyPlasmaCannon => heavy_plasma(host, &shot),
        Weapon::CryoLance => {
            if !powered {
                wear(host, &shot, hand);
            }
            cryo(host, &shot);
        }
        Weapon::RailgunHarpoon => {
            harpoon(host, &shot);
            wear(host, &shot, hand);
        }
        Weapon::EmpBlaster => {
            emp(host, &shot);
            wear(host, &shot, hand);
        }
        Weapon::AutoEmpGrenade => {
            auto_emp(host, &shot);
            spend(host, &shot, hand);
        }
        Weapon::SmokeGrenade => {
            fx::sound(host, shot.level, shot.feet, "minecraft:entity.splash_potion.throw", 0.6, 0.8);
            item_sim::launch(shot.level, shot.entity, shot.eye, fx::scale(shot.look, 1.0), Kind::Smoke);
            spend(host, &shot, hand);
        }
        Weapon::ToxinDart => {
            fx::sound(host, shot.level, shot.feet, "minecraft:entity.arrow.shoot", 0.8, 1.3);
            item_sim::launch(shot.level, shot.entity, shot.eye, fx::scale(shot.look, 1.6), Kind::Dart);
            spend(host, &shot, hand);
        }
        Weapon::MiniNukeLauncher => {
            for (id, volume, pitch) in [
                ("minecraft:entity.generic.explode", 1.5, 0.5),
                ("minecraft:entity.firework_rocket.launch", 2.0, 0.6),
                ("minecraft:entity.warden.sonic_boom", 1.0, 0.6),
            ] {
                fx::sound(host, shot.level, shot.feet, id, volume, pitch);
            }
            fx::push(host, shot.entity, [-shot.look[0] * 0.6, 0.1, -shot.look[2] * 0.6]);
            item_sim::launch(shot.level, shot.entity, shot.eye, fx::scale(shot.look, 1.8), Kind::MiniNuke);
            wear(host, &shot, hand);
        }
        Weapon::GravitonLapse => {
            fx::sound(host, shot.level, shot.feet, "minecraft:block.beacon.power_select", 1.4, 1.4);
            fx::sound(host, shot.level, shot.feet, "sandstorm:item.plasma_rifle.fire", 1.2, 0.7);
            item_sim::launch(shot.level, shot.entity, shot.eye, fx::scale(shot.look, 1.35), Kind::Lapse);
        }
        Weapon::GravitonReversal => {
            fx::sound(host, shot.level, shot.feet, "minecraft:entity.warden.sonic_boom", 1.2, 1.4);
            fx::sound(host, shot.level, shot.feet, "sandstorm:item.plasma_rifle.fire", 1.4, 0.6);
            item_sim::launch(shot.level, shot.entity, shot.eye, fx::scale(shot.look, 2.2), Kind::Reversal);
        }
        Weapon::GravitonVoid => {
            fx::sound(host, shot.level, shot.feet, "minecraft:entity.warden.sonic_boom", 1.8, 0.9);
            fx::sound(host, shot.level, shot.feet, "minecraft:block.beacon.activate", 1.5, 1.45);
            item_sim::launch(shot.level, shot.entity, shot.eye, fx::scale(shot.look, 1.85), Kind::Void);
        }
    }
    InteractionResult::Success
}

fn sonic(host: &mut dyn ServerHost, shot: &Shooter) {
    let end = fx::add(shot.eye, fx::scale(shot.look, 24.0));
    let min = std::array::from_fn(|axis| shot.eye[axis].min(end[axis]) - 4.0);
    let max = std::array::from_fn(|axis| shot.eye[axis].max(end[axis]) + 4.0);
    let enemies: Vec<_> = fx::living_around(host, shot.level, min, max, Some(shot.entity))
        .into_iter()
        .filter(|(entity, _)| fx::is_hostile(host, *entity))
        .collect();
    for (entity, _) in &enemies {
        fx::hurt(host, *entity, "sonic_boom", 20.0, Some(shot.entity));
        fx::accelerate(host, *entity, [shot.look[0] * 1.5, 0.4, shot.look[2] * 1.5]);
    }
    for step in 1..=12 {
        let at = fx::add(shot.eye, fx::scale(shot.look, step as f64 * 2.0));
        fx::particles(host, shot.level, "sonic_boom", at, [0.0; 3], 0.0, 1);
    }
    fx::sound(host, shot.level, shot.feet, "sandstorm:item.sonic_cannon.blast", 1.2, 1.2);
    fx::notify(host, shot.player, "telemetry.sandstorm.sonic_blast", vec![Text::literal(enemies.len().to_string())]);
}

fn plasma(host: &mut dyn ServerHost, shot: &Shooter) {
    let (mut end, _) = ray_end(host, shot, 48.0, ClipFluid::None);
    if let Some((at, target, _)) = pierced(host, shot, end, 0.3, true).first() {
        let target = *target;
        end = fx::add(shot.eye, fx::scale(fx::sub(end, shot.eye), *at));
        fx::hurt(host, target, "player_attack", 12.0, Some(shot.entity));
        ignite(host, target, 60);
        let name = fx::kind_id(host, target).replace(':', ".");
        fx::notify(host, shot.player, "telemetry.sandstorm.plasma_hit", vec![Text::translate(format!("entity.{name}"), Vec::new())]);
    }
    trail(host, shot.level, shot.eye, end, "electric_spark", 0.6);
    fx::sound(host, shot.level, shot.feet, "sandstorm:item.plasma_rifle.fire", 1.2, 1.4);
}

fn ignite(host: &mut dyn ServerHost, target: EntityRef, ticks: i32) {
    let mut data = mod_api::Compound::default();
    data.insert("Fire".into(), mod_api::Tag::Short(ticks as i16));
    target.merge_nbt(host, data);
}

fn heavy_plasma(host: &mut dyn ServerHost, shot: &Shooter) {
    let (end, block) = ray_end(host, shot, 72.0, ClipFluid::None);
    let targets = pierced(host, shot, end, 0.5, true);
    for (_, target, _) in &targets {
        fx::hurt(host, *target, "player_attack", 32.0, Some(shot.entity));
        ignite(host, *target, 100);
    }
    if let Some(pos) = block {
        let key = shot.level.block(host, pos).map(|block| block.id(host));
        if matches!(key.as_deref(), Some("minecraft:sand" | "minecraft:red_sand")) {
            if let Some(glass) = fx::state_of(host, "minecraft:glass") {
                fx::set_block(host, shot.level, pos, glass);
            }
        }
    }
    trail(host, shot.level, shot.eye, end, "electric_spark", 0.5);
    fx::sound(host, shot.level, shot.feet, "sandstorm:item.plasma_rifle.fire", 1.5, 0.8);
    if !targets.is_empty() {
        fx::notify(host, shot.player, "telemetry.sandstorm.heavy_plasma_pierce", vec![Text::literal(targets.len().to_string())]);
    }
}

fn cryo(host: &mut dyn ServerHost, shot: &Shooter) {
    let (end, block) = ray_end(host, shot, 28.0, ClipFluid::SourceOnly);
    trail(host, shot.level, shot.eye, end, "snowflake", 0.5);
    trail(host, shot.level, shot.eye, end, "item_snowball", 1.5);
    for (_, target, living) in pierced(host, shot, end, 1.2, false) {
        let frozen = target.ticks_frozen(host).unwrap_or(0) + 300;
        target.set_ticks_frozen(host, frozen);
        fx::effect(host, living, "slowness", 100, 3);
        fx::hurt(host, target, "freeze", if frozen >= 140 { 32.0 } else { 10.0 }, Some(shot.entity));
        if let Some(at) = target.position(host) {
            fx::sound(host, shot.level, at, "minecraft:block.glass.break", 1.4, 1.2);
            fx::particles(host, shot.level, "snowflake", [at[0], at[1] + 0.5, at[2]], [0.4, 0.6, 0.4], 0.1, 20);
        }
    }
    if let Some(pos) = block {
        let replacement = match shot.level.block(host, pos).map(|block| block.id(host)).as_deref() {
            Some("minecraft:water") => Some("minecraft:ice"),
            Some("minecraft:lava") => Some("minecraft:obsidian"),
            _ => None,
        };
        if let Some(state) = replacement.and_then(|name| fx::state_of(host, name)) {
            fx::set_block(host, shot.level, pos, state);
        }
    }
    fx::sound(host, shot.level, shot.feet, "minecraft:entity.snow_golem.shoot", 1.2, 1.3);
    fx::sound(host, shot.level, shot.feet, "minecraft:block.brewing_stand.brew", 0.8, 1.8);
}

fn harpoon(host: &mut dyn ServerHost, shot: &Shooter) {
    let (end, _) = ray_end(host, shot, 48.0, ClipFluid::None);
    fx::sound(host, shot.level, shot.feet, "minecraft:entity.lightning_bolt.thunder", 2.0, 1.8);
    trail(host, shot.level, shot.eye, end, "electric_spark", 0.4);
    trail(host, shot.level, shot.eye, end, "sonic_boom", 3.0);
    for (_, target, _) in pierced(host, shot, end, 0.5, false) {
        fx::hurt(host, target, "player_attack", 32.0, Some(shot.entity));
        fx::push(host, target, [shot.look[0] * 1.5, 0.4, shot.look[2] * 1.5]);
    }
}

pub fn emp_paralysis_ticks(distance: f64) -> i32 {
    let proximity = (1.0 - distance / 48.0).clamp(0.0, 1.0);
    1200 + (proximity * 1200.0) as i32
}

fn emp(host: &mut dyn ServerHost, shot: &Shooter) {
    for name in ["darkness", "blindness"] {
        fx::effect(host, shot.living, name, 140, 0);
    }
    fx::effect(host, shot.living, "slowness", 140, 4);
    crate::ui_sync::interfere(shot.player.uuid(), 140);
    fx::sound(host, shot.level, shot.feet, "minecraft:entity.warden.sonic_boom", 1.8, 1.6);
    fx::sound(host, shot.level, shot.feet, "minecraft:entity.generic.explode", 1.2, 0.7);
    let [x, y, z] = shot.feet;
    fx::particles(host, shot.level, "sonic_boom", [x, y + 1.0, z], [0.0; 3], 0.0, 1);
    for degrees in (0..360).step_by(15) {
        let angle = f64::from(degrees).to_radians();
        let at = [x + angle.cos() * 2.5, y + 0.8, z + angle.sin() * 2.5];
        fx::particles(host, shot.level, "electric_spark", at, [0.1; 3], 0.08, 4);
    }
    let mut count = 0;
    for (target, living) in fx::around(host, shot.level, shot.feet, 48.0, Some(shot.entity)) {
        if !event_emp::is_android_or_automaton(&fx::kind_id(host, target)) {
            continue;
        }
        let Some(at) = target.position(host) else {
            continue;
        };
        let _ = living;
        event_emp::paralyze(host, target, emp_paralysis_ticks(fx::length(fx::sub(at, shot.feet))));
        fx::particles(host, shot.level, "electric_spark", [at[0], at[1] + 1.0, at[2]], [0.25; 3], 0.08, 12);
        count += 1;
    }
    fx::notify(host, shot.player, "telemetry.sandstorm.emp_blaster_fired", vec![Text::literal(count.to_string())]);
}

fn auto_emp(host: &mut dyn ServerHost, shot: &Shooter) {
    let [x, y, z] = shot.feet;
    let found = fx::living_around(host, shot.level, [x - 10.0, y - 5.0, z - 10.0], [x + 10.0, y + 5.0, z + 10.0], Some(shot.entity));
    for (target, living) in found {
        if host.mob(target).is_none() || fx::is_companion(host, living) {
            continue;
        }
        item_sim::paralyze(host, target, living, 300);
        fx::hurt(host, target, "magic", 4.0, None);
    }
    fx::particles(host, shot.level, "electric_spark", [x, y + 1.0, z], [1.8, 0.8, 1.8], 0.15, 45);
    fx::sound(host, shot.level, shot.feet, "minecraft:entity.lightning_bolt.thunder", 0.7, 1.8);
    fx::sound(host, shot.level, shot.feet, "minecraft:block.redstone_torch.burnout", 1.0, 0.7);
    fx::notify(host, shot.player, "message.sandstorm.auto_emp_detonated", Vec::new());
}

pub fn register(r: &mut dyn Registrar) {
    for weapon in Weapon::ALL {
        let key = r.item_key(weapon.item());
        r.item_part(key, WeaponPart(weapon));
    }
}

#[cfg(test)]
mod item_weapons_rules {
    use super::*;

    #[test]
    fn costs_and_cooldowns_match_the_java_items() {
        assert_eq!((Weapon::SonicCannon.energy_cost(), Weapon::SonicCannon.cooldown()), (2500, 25));
        assert_eq!((Weapon::PlasmaRifle.energy_cost(), Weapon::PlasmaRifle.cooldown()), (800, 7));
        assert_eq!((Weapon::HeavyPlasmaCannon.energy_cost(), Weapon::HeavyPlasmaCannon.cooldown()), (1800, 18));
        assert_eq!((Weapon::GravitonVoid.energy_cost(), Weapon::GravitonVoid.cooldown()), (6000, 50));
        assert_eq!(Weapon::EmpBlaster.cooldown(), 400);
        assert_eq!(Weapon::ALL.len(), 13);
    }

    #[test]
    fn emp_paralysis_grows_with_proximity() {
        assert_eq!(emp_paralysis_ticks(0.0), 2400);
        assert_eq!(emp_paralysis_ticks(24.0), 1800);
        assert_eq!(emp_paralysis_ticks(90.0), 1200);
    }
}
