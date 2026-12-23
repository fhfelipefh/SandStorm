use crate::sys_util as util;
use mod_api::{
    AttachmentCodec, AttachmentType, BlockClick, Compound, Holder, HostSide, InteractionResult, ItemPart, LogicalSide,
    Registrar, ServerHost, SoundSource, Text, UseItemEvent,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

pub struct Quest {
    pub id: &'static str,
    pub chapter: u8,
    pub required: &'static str,
    pub prerequisites: &'static [&'static str],
    pub reward: &'static str,
    pub count: u32,
    pub condition: Option<&'static str>,
}

pub const KILL_SANDWORM: &str = "sandstorm.kill_sandworm";
pub const KILL_AUTOMATON: &str = "sandstorm.kill_automaton";
pub const THUMPER: &str = "sandstorm.thumper_activated";

#[rustfmt::skip]
pub const QUESTS: &[Quest] = &[
    Quest { id: "suit_diagnostics", chapter: 1, required: "sandstorm:space_suit_helmet", prerequisites: &[], reward: "sandstorm:space_ration", count: 2, condition: Some("sandstorm.battery_60") },
    Quest { id: "compact_sandstone", chapter: 1, required: "minecraft:sandstone", prerequisites: &["suit_diagnostics"], reward: "minecraft:sandstone", count: 4, condition: None },
    Quest { id: "emergency_workbench", chapter: 1, required: "sandstorm:sandstone_workbench", prerequisites: &["compact_sandstone"], reward: "sandstorm:space_ration", count: 2, condition: None },
    Quest { id: "sandstone_furnace", chapter: 1, required: "sandstorm:sandstone_furnace", prerequisites: &["emergency_workbench"], reward: "sandstorm:raw_silicon", count: 4, condition: None },
    Quest { id: "tool_base", chapter: 1, required: "sandstorm:tool_base", prerequisites: &["sandstone_furnace"], reward: "sandstorm:raw_silicon", count: 2, condition: None },
    Quest { id: "electric_component", chapter: 1, required: "sandstorm:electric_component", prerequisites: &["tool_base"], reward: "sandstorm:raw_silicon", count: 2, condition: None },
    Quest { id: "silicon_pickaxe", chapter: 1, required: "sandstorm:silicon_pickaxe", prerequisites: &["electric_component"], reward: "sandstorm:space_ration", count: 2, condition: None },
    Quest { id: "silicon_shovel", chapter: 1, required: "sandstorm:silicon_shovel", prerequisites: &["silicon_pickaxe"], reward: "sandstorm:raw_silicon", count: 4, condition: None },
    Quest { id: "collect_coal", chapter: 1, required: "minecraft:coal", prerequisites: &["silicon_pickaxe"], reward: "minecraft:torch", count: 4, condition: None },
    Quest { id: "glass_canister", chapter: 2, required: "minecraft:glass_bottle", prerequisites: &["collect_coal"], reward: "sandstorm:brackish_water_bottle", count: 2, condition: None },
    Quest { id: "brackish_brine", chapter: 2, required: "sandstorm:brackish_water_bottle", prerequisites: &["glass_canister"], reward: "minecraft:sand", count: 4, condition: None },
    Quest { id: "silicon_smelting", chapter: 2, required: "sandstorm:raw_silicon", prerequisites: &["collect_coal"], reward: "sandstorm:scrap_metal", count: 2, condition: None },
    Quest { id: "silicon_wafer", chapter: 2, required: "sandstorm:silicon_wafer", prerequisites: &["silicon_smelting"], reward: "sandstorm:circuit_board", count: 2, condition: None },
    Quest { id: "basic_thermal_generator", chapter: 2, required: "sandstorm:basic_thermal_generator", prerequisites: &["silicon_smelting"], reward: "minecraft:coal", count: 8, condition: None },
    Quest { id: "desalination_system", chapter: 2, required: "sandstorm:desalination_filter", prerequisites: &["silicon_wafer", "brackish_brine"], reward: "sandstorm:filter_cartridge", count: 1, condition: None },
    Quest { id: "thermal_purification", chapter: 2, required: "sandstorm:potable_water_bottle", prerequisites: &["desalination_system"], reward: "sandstorm:potable_water_bottle", count: 2, condition: None },
    Quest { id: "circuit_manufacturing", chapter: 3, required: "sandstorm:circuit_board", prerequisites: &["silicon_wafer", "thermal_purification"], reward: "sandstorm:silicon_wafer", count: 4, condition: None },
    Quest { id: "additive_printer", chapter: 3, required: "sandstorm:printer_3d", prerequisites: &["circuit_manufacturing"], reward: "sandstorm:scrap_metal", count: 4, condition: None },
    Quest { id: "wireless_solar_receiver", chapter: 3, required: "sandstorm:wireless_solar_receiver", prerequisites: &["circuit_manufacturing"], reward: "sandstorm:scrap_metal", count: 4, condition: None },
    Quest { id: "anomaly_sensor", chapter: 3, required: "sandstorm:anomaly_radar", prerequisites: &["circuit_manufacturing"], reward: "sandstorm:circuit_board", count: 2, condition: None },
    Quest { id: "reprogrammer_tool", chapter: 3, required: "sandstorm:reprogrammer_tool", prerequisites: &["circuit_manufacturing"], reward: "sandstorm:scrap_metal", count: 4, condition: None },
    Quest { id: "cyber_hound_companion", chapter: 3, required: "sandstorm:cyber_hound_spawn_egg", prerequisites: &[], reward: "sandstorm:circuit_board", count: 2, condition: Some("sandstorm.tame_cyber_hound") },
    Quest { id: "polymer_recovery", chapter: 3, required: "sandstorm:salvaged_polymer", prerequisites: &["cyber_hound_companion"], reward: "sandstorm:salvaged_polymer", count: 4, condition: None },
    Quest { id: "hound_armor_upgrade", chapter: 3, required: "sandstorm:hound_defense_module", prerequisites: &["polymer_recovery"], reward: "sandstorm:scrap_metal", count: 4, condition: None },
    Quest { id: "hound_claws_upgrade", chapter: 3, required: "sandstorm:hound_attack_module", prerequisites: &["hound_armor_upgrade"], reward: "sandstorm:silicon_wafer", count: 2, condition: None },
    Quest { id: "hound_dodge_upgrade", chapter: 3, required: "sandstorm:hound_dodge_module", prerequisites: &["hound_claws_upgrade"], reward: "sandstorm:portable_energy_pack", count: 1, condition: None },
    Quest { id: "portable_battery_pack", chapter: 4, required: "sandstorm:portable_energy_pack", prerequisites: &["circuit_manufacturing"], reward: "sandstorm:copper_coil", count: 2, condition: None },
    Quest { id: "suit_capacity_expander_quest", chapter: 4, required: "sandstorm:suit_capacity_expander", prerequisites: &["portable_battery_pack"], reward: "sandstorm:circuit_board", count: 2, condition: None },
    Quest { id: "tactical_evasion", chapter: 4, required: "sandstorm:tactical_dodge_module", prerequisites: &["suit_capacity_expander_quest"], reward: "sandstorm:circuit_board", count: 2, condition: None },
    Quest { id: "energized_vibro_blade_quest", chapter: 4, required: "sandstorm:energized_vibro_blade", prerequisites: &["tactical_evasion"], reward: "sandstorm:space_ration", count: 2, condition: None },
    Quest { id: "sonic_defense", chapter: 4, required: "sandstorm:sonic_cannon", prerequisites: &["circuit_manufacturing"], reward: "sandstorm:circuit_board", count: 2, condition: None },
    Quest { id: "seismic_thumper", chapter: 4, required: "sandstorm:thumper", prerequisites: &["energized_vibro_blade_quest", "tactical_evasion", "sonic_defense"], reward: "sandstorm:scrap_metal", count: 4, condition: None },
    Quest { id: "seismic_bait", chapter: 4, required: "sandstorm:thumper", prerequisites: &["seismic_thumper"], reward: "sandstorm:scrap_metal", count: 4, condition: Some("sandstorm.thumper_activated") },
    Quest { id: "sandworm_hunt", chapter: 4, required: "sandstorm:sandworm_spawn_egg", prerequisites: &["seismic_bait", "energized_vibro_blade_quest", "tactical_evasion"], reward: "sandstorm:circuit_board", count: 4, condition: Some("sandstorm.kill_sandworm") },
    Quest { id: "sandworm_harvest", chapter: 4, required: "sandstorm:sandworm_chitin", prerequisites: &["sandworm_hunt"], reward: "sandstorm:silicon_wafer", count: 6, condition: None },
    Quest { id: "nanite_assembler", chapter: 4, required: "sandstorm:nanite_fabricator", prerequisites: &["additive_printer"], reward: "sandstorm:nano_actuator", count: 2, condition: None },
    Quest { id: "mecha_assembly", chapter: 4, required: "sandstorm:assembly_bay", prerequisites: &["nanite_assembler"], reward: "sandstorm:tech_disc", count: 1, condition: None },
    Quest { id: "megazord_upgrades", chapter: 4, required: "sandstorm:megazord_flight_module", prerequisites: &["mecha_assembly"], reward: "sandstorm:vectored_thruster", count: 2, condition: None },
    Quest { id: "molecular_modifier", chapter: 4, required: "sandstorm:molecular_modifier", prerequisites: &["nanite_assembler", "sandworm_harvest"], reward: "sandstorm:titanium_chitin_composite", count: 2, condition: None },
    Quest { id: "mechanical_menace", chapter: 4, required: "sandstorm:derelict_automaton_spawn_egg", prerequisites: &["sonic_defense"], reward: "sandstorm:titanium_chitin_composite", count: 2, condition: Some("sandstorm.kill_automaton") },
    Quest { id: "atmospheric_probe", chapter: 5, required: "sandstorm:atmospheric_analyzer", prerequisites: &["nanite_assembler"], reward: "sandstorm:circuit_board", count: 2, condition: None },
    Quest { id: "nutrient_bomb", chapter: 5, required: "sandstorm:nutrient_bomb", prerequisites: &["atmospheric_probe"], reward: "sandstorm:space_ration", count: 4, condition: None },
    Quest { id: "planet_terraformer", chapter: 5, required: "sandstorm:atmospheric_terraformer", prerequisites: &["atmospheric_probe", "mecha_assembly"], reward: "sandstorm:nano_actuator", count: 2, condition: None },
    Quest { id: "biosphere_cartridge", chapter: 5, required: "sandstorm:biosphere_cartridge_cryo", prerequisites: &["planet_terraformer"], reward: "sandstorm:biosphere_cartridge_oasis", count: 1, condition: None },
    Quest { id: "cryo_chiller", chapter: 5, required: "sandstorm:cryogenic_atmospheric_chiller", prerequisites: &["biosphere_cartridge"], reward: "sandstorm:titanium_chitin_composite", count: 4, condition: None },
    Quest { id: "amniotic_incubator", chapter: 5, required: "sandstorm:amniotic_incubator", prerequisites: &["biosphere_cartridge"], reward: "sandstorm:xeno_grass_seeds", count: 8, condition: None },
    Quest { id: "planetary_genesis", chapter: 5, required: "minecraft:grass_block", prerequisites: &["planet_terraformer"], reward: "minecraft:grass_block", count: 8, condition: None },
    Quest { id: "radioactive_refining", chapter: 5, required: "sandstorm:raw_uranium_concentrate", prerequisites: &["planetary_genesis"], reward: "sandstorm:raw_uranium_concentrate", count: 2, condition: None },
    Quest { id: "uranium_enrichment", chapter: 5, required: "sandstorm:enriched_uranium_pellet", prerequisites: &["radioactive_refining"], reward: "sandstorm:enriched_uranium_pellet", count: 2, condition: None },
    Quest { id: "subcritical_fission_core", chapter: 5, required: "sandstorm:subcritical_fission_core", prerequisites: &["uranium_enrichment"], reward: "sandstorm:mini_nuke", count: 2, condition: None },
    Quest { id: "tactical_nuclear_devastator", chapter: 5, required: "sandstorm:mini_nuke_launcher", prerequisites: &["subcritical_fission_core"], reward: "sandstorm:mini_nuke", count: 4, condition: None },
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Progress {
    pub claimed: BTreeSet<String>,
    pub conditions: BTreeSet<String>,
    pub ready: BTreeSet<String>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Status {
    Claimed,
    Ready,
    Open,
    Locked,
}

pub fn quest(id: &str) -> Option<&'static Quest> {
    QUESTS.iter().find(|quest| quest.id == id)
}

pub fn alternates(id: &str) -> &'static [&'static str] {
    match id {
        "compact_sandstone" => &[
            "minecraft:sandstone",
            "minecraft:red_sandstone",
            "minecraft:smooth_sandstone",
            "minecraft:cut_sandstone",
            "minecraft:chiseled_sandstone",
            "sandstorm:sandstone_workbench",
            "sandstorm:sandstone_furnace",
        ],
        "emergency_workbench" => &["sandstorm:sandstone_workbench", "minecraft:crafting_table"],
        "sandstone_furnace" => &["sandstorm:sandstone_furnace", "minecraft:furnace"],
        "glass_canister" => &[
            "minecraft:glass_bottle",
            "sandstorm:brackish_water_bottle",
            "sandstorm:potable_water_bottle",
            "minecraft:potion",
        ],
        "planetary_genesis" => &[
            "minecraft:grass_block",
            "minecraft:dirt",
            "sandstorm:xeno_grass_block",
            "sandstorm:xeno_grass_seeds",
        ],
        _ => &[],
    }
}

fn upgrade_tag(id: &str) -> Option<&'static str> {
    match id {
        "hound_armor_upgrade" => Some("sandstorm.hound_armor_upgraded"),
        "hound_claws_upgrade" => Some("sandstorm.hound_claws_upgraded"),
        "hound_dodge_upgrade" => Some("sandstorm.hound_dodge_upgraded"),
        _ => None,
    }
}

impl Quest {
    pub fn title_key(&self) -> String {
        format!("quest.sandstorm.{}.title", self.id)
    }

    pub fn task_key(&self) -> String {
        format!("quest.sandstorm.{}.task", self.id)
    }

    pub fn prerequisites_met(&self, progress: &Progress) -> bool {
        self.prerequisites.iter().all(|id| progress.claimed.contains(*id))
    }

    pub fn satisfied(&self, progress: &Progress, tags: &[String], items: &[String]) -> bool {
        let tagged = |tag: &str| tags.iter().any(|owned| owned == tag);
        if let Some(condition) = self.condition {
            return progress.conditions.contains(condition) || tagged(condition);
        }
        if upgrade_tag(self.id).is_some_and(tagged) {
            return true;
        }
        items.iter().any(|item| item == self.required || alternates(self.id).contains(&item.as_str()))
    }

    pub fn status(&self, progress: &Progress) -> Status {
        if progress.claimed.contains(self.id) {
            Status::Claimed
        } else if !self.prerequisites_met(progress) {
            Status::Locked
        } else if progress.ready.contains(self.id) {
            Status::Ready
        } else {
            Status::Open
        }
    }
}

impl Progress {
    pub fn refresh(&mut self, tags: &[String], items: &[String]) -> Vec<&'static Quest> {
        let newly: Vec<&Quest> = QUESTS
            .iter()
            .filter(|quest| {
                !self.claimed.contains(quest.id)
                    && !self.ready.contains(quest.id)
                    && quest.prerequisites_met(self)
                    && quest.satisfied(self, tags, items)
            })
            .collect();
        for quest in &newly {
            self.ready.insert(quest.id.to_owned());
        }
        newly
    }

    pub fn claim(&mut self, id: &str, tags: &[String], items: &[String]) -> Option<&'static Quest> {
        let quest = quest(id)?;
        if self.claimed.contains(id)
            || !quest.prerequisites_met(self)
            || !(self.ready.contains(id) || quest.satisfied(self, tags, items))
        {
            return None;
        }
        self.claimed.insert(id.to_owned());
        Some(quest)
    }

    pub fn focus_chapter(&self) -> u8 {
        QUESTS
            .iter()
            .filter(|quest| !self.claimed.contains(quest.id) && quest.prerequisites_met(self))
            .map(|quest| quest.chapter)
            .min()
            .unwrap_or(5)
    }

    pub fn encode(&self) -> Compound {
        let mut tag = Compound::new();
        util::put_strings(&mut tag, "claimed", self.claimed.iter());
        util::put_strings(&mut tag, "conditions", self.conditions.iter());
        util::put_strings(&mut tag, "ready", self.ready.iter());
        tag
    }

    pub fn decode(tag: &Compound) -> Self {
        Self {
            claimed: util::strings(tag, "claimed").into_iter().collect(),
            conditions: util::strings(tag, "conditions").into_iter().collect(),
            ready: util::strings(tag, "ready").into_iter().collect(),
        }
    }
}

static PROGRESS: AttachmentType<Progress> = AttachmentType {
    namespace: "sandstorm",
    name: "player_quests",
    default: Progress::default,
    codec: Some(AttachmentCodec { encode: |value| Ok(value.encode()), decode: |tag| Ok(Progress::decode(tag)) }),
    copy_on_death: true,
    sync: false,
};

static ONLINE: Mutex<BTreeMap<u128, u32>> = Mutex::new(BTreeMap::new());

fn load(host: &mut dyn ServerHost, player: u128) -> Option<Progress> {
    PROGRESS.get(host.attachments(), Holder::Player(player)).ok()
}

fn store(host: &mut dyn ServerHost, player: u128, progress: Progress) {
    let _ = PROGRESS.set(host.attachments(), Holder::Player(player), progress);
}

fn player_tags(host: &dyn ServerHost, player: u128) -> Vec<String> {
    host.player(player).and_then(|player| player.entity().tags(host)).unwrap_or_default()
}

fn carried(host: &dyn ServerHost, player: u128) -> Vec<String> {
    util::inventory(host, player).iter().map(|(_, stack)| util::item_id(host, stack)).collect()
}

pub fn progress_of(host: &mut dyn ServerHost, player: u128) -> Option<Progress> {
    load(host, player)
}

pub fn force_ready(host: &mut dyn ServerHost, player: u128, id: &str) {
    let Some(mut progress) = load(host, player) else { return };
    if progress.ready.insert(id.to_owned()) {
        store(host, player, progress);
    }
}

pub fn complete_condition(host: &mut dyn ServerHost, player: u128, condition: &str) {
    let Some(mut progress) = load(host, player) else { return };
    if let Some(entity) = host.player(player).map(|player| player.entity()) {
        entity.add_tag(host, condition);
    }
    if progress.conditions.insert(condition.to_owned()) {
        store(host, player, progress);
        notify(host, player);
    }
}

fn notify(host: &mut dyn ServerHost, player: u128) {
    let Some(mut progress) = load(host, player) else { return };
    let tags = player_tags(host, player);
    let items = carried(host, player);
    let newly = progress.refresh(&tags, &items);
    let Some(first) = newly.first() else { return };
    store(host, player, progress);
    util::action_bar(host, player, util::key_with("hud.sandstorm.quest_ready", vec![util::key(&first.title_key())]));
    if let Some(at) = util::position(host, player) {
        util::sound(host, at, "minecraft:entity.player.levelup", SoundSource::Players, 0.7, 1.2);
    }
}

pub fn claim(host: &mut dyn ServerHost, player: u128, id: &str) -> bool {
    let Some(mut progress) = load(host, player) else { return false };
    let tags = player_tags(host, player);
    let items = carried(host, player);
    let Some(quest) = progress.claim(id, &tags, &items) else { return false };
    let Some(reward) = util::stack_of(host, quest.reward, quest.count) else { return false };
    let name = reward.display_name(host).unwrap_or_else(|| Text::literal(quest.reward));
    store(host, player, progress);
    util::give(host, player, reward);
    let line = util::key_with(
        "gui.sandstorm.datapad.claimed_success",
        vec![util::key(&quest.title_key()), Text::literal(quest.count.to_string()), name],
    );
    util::tell(host, player, line);
    if let Some(at) = util::position(host, player) {
        util::sound(host, at, "minecraft:ui.toast.challenge_complete", SoundSource::Players, 1.0, 1.2);
    }
    true
}

fn status_key(status: Status) -> &'static str {
    match status {
        Status::Claimed => "gui.sandstorm.datapad.status.completed",
        Status::Ready => "gui.sandstorm.datapad.status.ready",
        Status::Open => "gui.sandstorm.datapad.status.available",
        Status::Locked => "gui.sandstorm.datapad.status.locked",
    }
}

fn show(host: &mut dyn ServerHost, player: u128) {
    notify(host, player);
    let Some(progress) = load(host, player) else { return };
    let chapter = progress.focus_chapter();
    util::tell(host, player, util::key("gui.sandstorm.datapad.title"));
    let mut locked = 0;
    let mut done = 0;
    for quest in QUESTS.iter().filter(|quest| quest.chapter == chapter) {
        match quest.status(&progress) {
            Status::Locked => locked += 1,
            Status::Claimed => done += 1,
            status => {
                let line = Text::literal("[")
                    .append(util::key(status_key(status)))
                    .append(Text::literal("] "))
                    .append(util::key(&quest.title_key()))
                    .append(Text::literal(": "))
                    .append(util::key(&quest.task_key()));
                util::tell(host, player, line);
            }
        }
    }
    util::tell(host, player, Text::literal(format!("{chapter}/5: {done} done, {locked} locked. Sneak + use to claim.")));
}

pub fn ui_statuses(host: &mut dyn ServerHost, player: u128) -> Option<(String, u8)> {
    notify(host, player);
    let progress = load(host, player)?;
    let statuses = QUESTS.iter().map(|quest| crate::ui_console::status_code(quest.status(&progress))).collect();
    Some((statuses, progress.focus_chapter()))
}

pub fn use_datapad(host: &mut dyn ServerHost, player: u128) {
    if util::sneaking(host, player) && crate::datapad_blueprints::clear(host, player) {
        return;
    }
    if !util::sneaking(host, player) {
        let console = crate::ui_console::Console::Datapad { chapter: None, page: 0 };
        if !crate::ui_console::open(host, player, console, None) {
            show(host, player);
        }
        return;
    }
    notify(host, player);
    for quest in QUESTS {
        claim(host, player, quest.id);
    }
    notify(host, player);
}

pub fn player_logged_in(host: &mut dyn ServerHost, player: u128) {
    if let Ok(mut online) = ONLINE.lock() {
        online.insert(player, 0);
    }
    if let Some(progress) = load(host, player)
        && let Some(entity) = host.player(player).map(|player| player.entity())
    {
        for condition in &progress.conditions {
            entity.add_tag(host, condition);
        }
    }
}

pub fn player_logged_out(player: u128) {
    if let Ok(mut online) = ONLINE.lock() {
        online.remove(&player);
    }
}

pub fn server_tick(host: &mut dyn ServerHost) {
    let due: Vec<u128> = match ONLINE.lock() {
        Ok(mut online) => online
            .iter_mut()
            .filter_map(|(player, ticks)| {
                *ticks += 1;
                (*ticks % 20 == 0).then_some(*player)
            })
            .collect(),
        Err(_) => return,
    };
    for player in due {
        notify(host, player);
    }
}

pub fn kill_condition(kind: &str) -> Option<&'static str> {
    match kind {
        "sandstorm:sandworm" | "sandstorm:apex_sandworm" => Some(KILL_SANDWORM),
        "sandstorm:derelict_automaton" => Some(KILL_AUTOMATON),
        _ => None,
    }
}

pub fn mob_killed(host: &mut dyn ServerHost, player: u128, kind: &str) {
    if let Some(condition) = kill_condition(kind) {
        complete_condition(host, player, condition);
    }
}

pub fn right_click_block(host: &mut dyn ServerHost, click: &BlockClick<'_>) {
    if click.side != LogicalSide::Server {
        return;
    }
    let dimension = host.dimension();
    let Some(level) = host.level(dimension) else { return };
    if util::block_id(host, level, click.pos).as_deref() == Some("sandstorm:thumper") {
        complete_condition(host, click.player, THUMPER);
    }
}

pub const DATAPAD: &str = "sandstorm:survival_datapad";

pub struct DatapadItem;

#[mod_api::horizon_part]
impl ItemPart for DatapadItem {
    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        if let HostSide::Server(host) = host {
            use_datapad(host, event.player);
        }
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let datapad = r.item_key(DATAPAD);
    r.item_part(datapad, DatapadItem);
}

#[cfg(test)]
mod sys_quest_rules {
    use super::*;

    fn items(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| (*id).to_owned()).collect()
    }

    #[test]
    fn table_matches_every_java_registration() {
        let java = include_str!("../../src/main/java/com/fhfelipefh/sandstorm/content/quest/QuestRegistry.java");
        assert_eq!(java.matches("new QuestData(").count(), QUESTS.len());
        for quest in QUESTS {
            assert!(java.contains(&format!("new QuestData(\"{}\", {},", quest.id, quest.chapter)), "{}", quest.id);
            assert!(quest.prerequisites.iter().all(|id| super::quest(id).is_some()), "{}", quest.id);
        }
    }

    #[test]
    fn claim_requires_prerequisites_and_item_and_pays_once() {
        let mut progress = Progress::default();
        assert!(progress.claim("compact_sandstone", &[], &items(&["minecraft:sandstone"])).is_none());
        assert!(progress.claim("suit_diagnostics", &[], &[]).is_none());
        let tags = items(&["sandstorm.battery_60"]);
        assert!(progress.claim("suit_diagnostics", &tags, &[]).is_some());
        assert!(progress.claim("suit_diagnostics", &tags, &[]).is_none());
        assert!(progress.claim("compact_sandstone", &[], &items(&["minecraft:red_sandstone"])).is_some());
    }

    #[test]
    fn ready_quests_stay_claimable_after_the_item_is_gone_and_survive_saving() {
        let mut progress = Progress::default();
        progress.claimed.insert("suit_diagnostics".to_owned());
        let newly = progress.refresh(&[], &items(&["minecraft:sandstone"]));
        assert!(newly.iter().any(|quest| quest.id == "compact_sandstone"));
        let mut restored = Progress::decode(&progress.encode());
        assert_eq!(restored, progress);
        assert!(restored.claim("compact_sandstone", &[], &[]).is_some());
    }

    #[test]
    fn kills_map_to_java_condition_tags() {
        assert_eq!(kill_condition("sandstorm:sandworm"), Some(KILL_SANDWORM));
        assert_eq!(kill_condition("sandstorm:derelict_automaton"), Some(KILL_AUTOMATON));
        assert_eq!(kill_condition("minecraft:zombie"), None);
    }
}
