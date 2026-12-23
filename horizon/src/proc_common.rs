use mod_api::item::containers::ModBlockEntityFields as Fields;
use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTicksEvent, BlockPart, BlockUpdateFlags, CanPlaceItemEvent, Compound, Direction,
    Host, Identifier, InteractionResult, ItemKey, ItemStack, LevelRef, MenuButtonEvent, ModContainer, ParticleKey, ParticleOptions,
    Registrar, Screen, ScreenClickEvent, ScreenDrawEvent, ScreenEvent, ScreenTooltipEvent, ServerHost, SoundSource, Tag, UseWithoutItemEvent,
};
use std::sync::OnceLock;

pub const HUD_X: f32 = 180.0;
pub const HUD_LINE: f32 = 10.0;
pub const BUTTON_WIDTH: f32 = 74.0;
pub const BUTTON_HEIGHT: f32 = 12.0;
const BUTTON_TOP: f32 = 62.0;
const DIMENSIONS: [&str; 3] = ["minecraft:overworld", "minecraft:the_nether", "minecraft:the_end"];

pub trait Machine: Send + Sync + 'static {
    fn name(&self) -> &'static str;

    fn tick(&self, host: &mut dyn ServerHost, pos: [i32; 3], fields: &mut Fields);

    fn admits(&self, _slot: usize, _item: ItemKey) -> Option<bool> {
        None
    }

    fn hud(&self, _data: &[i32]) -> Vec<HudLine> {
        Vec::new()
    }

    fn buttons(&self) -> &'static [&'static str] {
        &[]
    }

    fn press(&self, _button: usize, _fields: &mut Fields) {}

    fn button_label(&self, _host: &dyn mod_api::ClientHost, _button: usize, _data: &[i32]) -> Option<String> {
        None
    }

    fn sneak_use(&self, _host: &mut dyn ServerHost, _player: u128, _pos: [i32; 3]) -> Option<InteractionResult> {
        None
    }

    fn press_by(&self, _host: &mut dyn ServerHost, _player: u128, _pos: [i32; 3], button: usize, fields: &mut Fields) {
        self.press(button, fields);
    }
}

pub struct ProcPart {
    machine: Box<dyn Machine>,
    block: String,
}

pub fn button_at(count: usize, at: [f32; 2]) -> Option<usize> {
    let column = at[0] - HUD_X;
    let row = at[1] - BUTTON_TOP;
    if !(0.0..BUTTON_WIDTH).contains(&column) || row < 0.0 {
        return None;
    }
    let index = (row / (BUTTON_HEIGHT + 2.0)) as usize;
    (index < count && row - index as f32 * (BUTTON_HEIGHT + 2.0) < BUTTON_HEIGHT).then_some(index)
}

#[mod_api::horizon_part]
impl BlockPart for ProcPart {
    fn use_without_item(&self, host: &mut dyn ServerHost, event: &mut UseWithoutItemEvent<'_>) -> Option<InteractionResult> {
        let player = event.click.player;
        if !crate::sys_util::sneaking(host, player) {
            return None;
        }
        self.machine.sneak_use(host, player, event.click.pos)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for ProcPart {
    fn screen(&self, _: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        let view = crate::ui2_views::view(self.machine.name())?;
        (event.block == self.block).then(|| view.screen())
    }

    fn screen_tooltip(&self, host: &dyn mod_api::ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        if let Some(view) = crate::ui2_views::view(self.machine.name()).filter(|_| event.block == self.block) {
            event.lines.extend(view.tooltip(host, event.data, event.at));
        }
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        self.machine.admits(event.slot as usize, event.stack.item())
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        if event.block == self.block {
            event.ticks = true;
        }
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        self.machine.tick(host, pos, &mut event.entity);
    }

    fn screen_draw(&self, host: &dyn mod_api::ClientHost, event: &mut ScreenDrawEvent<'_>) {
        if let Some(view) = crate::ui2_views::view(self.machine.name()) {
            if event.block == self.block {
                let mut canvas = crate::ui2_canvas::Canvas { origin: event.origin, draw: &mut *event.draw };
                view.draw(host, &mut canvas, event.data);
            }
            return;
        }
        let [x, y] = event.origin;
        for (line, text) in self.machine.hud(event.data).iter().enumerate() {
            event.draw.text(&hud_text(host, text), [x + HUD_X, y + 4.0 + line as f32 * HUD_LINE], 0xFFFF_FFFF, true);
        }
        for (index, label) in self.machine.buttons().iter().enumerate() {
            let top = y + BUTTON_TOP + index as f32 * (BUTTON_HEIGHT + 2.0);
            event.draw.fill([x + HUD_X, top, BUTTON_WIDTH, BUTTON_HEIGHT], 0xC020_2020);
            let text = self
                .machine
                .button_label(host, index, event.data)
                .unwrap_or_else(|| hud_text(host, &hud_line(label, Vec::new())));
            event.draw.text(&text, [x + HUD_X + 3.0, top + 2.0], 0xFFFF_FFFF, false);
        }
    }

    fn screen_click(&self, _: &dyn mod_api::ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        if let Some(view) = crate::ui2_views::view(self.machine.name()) {
            return view.click(event.data, event.at).filter(|_| event.block == self.block && !event.right);
        }
        button_at(self.machine.buttons().len(), event.at).map(|index| index as i32)
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let Ok(button) = usize::try_from(event.context.id) else {
            return;
        };
        if button < self.machine.buttons().len() || crate::ui2_views::view(self.machine.name()).is_some() {
            self.machine.press_by(host, event.context.player, event.context.pos, button, &mut event.entity);
        }
    }
}

pub fn declare(r: &mut dyn Registrar, machine: Box<dyn Machine>) {
    let name = machine.name();
    let kind = r.block_entity_type(name).blocks(&[name]).build();
    let part = ProcPart { block: format!("sandstorm:{name}"), machine };
    r.block_entity_part(&kind, part).expect("processing block entity");
}

#[allow(clippy::too_many_arguments)]
pub fn container(
    r: &mut dyn Registrar,
    name: &str,
    slots: usize,
    menu: &str,
    down: &[usize],
    up: &[usize],
    side: &[usize],
    inputs: &[usize],
    outputs: &[usize],
) {
    let block = r.block_key(&format!("sandstorm:{name}"));
    let side = side.to_vec();
    r.block_container(
        &block,
        ModContainer {
            slots,
            faces: [down.to_vec(), up.to_vec(), side.clone(), side.clone(), side.clone(), side],
            inputs: inputs.to_vec(),
            outputs: outputs.to_vec(),
            menu: Some(menu.to_owned()),
            facing: None,
        },
    );
}

pub struct ItemSet {
    ids: &'static [&'static str],
    keys: Vec<ItemKey>,
}

impl ItemSet {
    pub fn new(r: &mut dyn Registrar, ids: &'static [&'static str]) -> Self {
        let keys = ids.iter().map(|id| r.item_key(id)).collect();
        Self { ids, keys }
    }

    pub fn contains(&self, key: ItemKey) -> bool {
        debug_assert_eq!(self.ids.len(), self.keys.len());
        self.keys.contains(&key)
    }
}

static PARTICLES: OnceLock<Vec<(&'static str, ParticleKey)>> = OnceLock::new();

const PARTICLE_IDS: [&str; 10] = [
    "minecraft:splash",
    "minecraft:happy_villager",
    "minecraft:electric_spark",
    "minecraft:smoke",
    "minecraft:cloud",
    "minecraft:poof",
    "minecraft:snowflake",
    "minecraft:bubble_pop",
    "minecraft:large_smoke",
    "minecraft:enchant",
];

pub fn register_particles(r: &mut dyn Registrar) {
    let keys = PARTICLE_IDS.iter().map(|id| (*id, r.particle_key(id))).collect();
    let _ = PARTICLES.set(keys);
}

pub fn particles(host: &mut dyn ServerHost, level: LevelRef, id: &str, at: [f64; 3], spread: [f64; 3], speed: f64, count: i32) {
    let key = PARTICLES.get().and_then(|keys| keys.iter().find(|(name, _)| *name == id));
    if let Some((_, key)) = key {
        level.send_particles(host, &ParticleOptions::simple(*key), None, at, spread, speed, count);
    }
}

pub fn sound(host: &mut dyn ServerHost, level: LevelRef, id: &str, pos: [i32; 3], volume: f32, pitch: f32) {
    level.play_sound(host, id, center(pos, 0.5), SoundSource::Blocks, volume, pitch);
}

pub fn center(pos: [i32; 3], height: f64) -> [f64; 3] {
    [f64::from(pos[0]) + 0.5, f64::from(pos[1]) + height, f64::from(pos[2]) + 0.5]
}

pub fn offset(pos: [i32; 3], by: [i32; 3]) -> [i32; 3] {
    [pos[0] + by[0], pos[1] + by[1], pos[2] + by[2]]
}

pub const NEIGHBORS: [([i32; 3], Direction); 6] = [
    ([0, -1, 0], Direction::Down),
    ([0, 1, 0], Direction::Up),
    ([0, 0, -1], Direction::North),
    ([0, 0, 1], Direction::South),
    ([-1, 0, 0], Direction::West),
    ([1, 0, 0], Direction::East),
];

pub type HudLine = (&'static str, Vec<String>);

pub fn hud_line(key: &'static str, args: Vec<String>) -> HudLine {
    (key, args)
}

fn hud_text(host: &dyn mod_api::ClientHost, (key, args): &HudLine) -> String {
    let args: Vec<String> = args
        .iter()
        .map(|arg| match arg.strip_prefix('@') {
            Some(translated) => crate::ui2_canvas::tr(host, translated),
            None => arg.clone(),
        })
        .collect();
    crate::ui2_canvas::trf(host, &format!("gui.sandstorm.hz.hud.{key}"), &args)
}

pub fn level_in_place(host: &dyn Host) -> Option<LevelRef> {
    DIMENSIONS.iter().filter_map(|dimension| host.level(dimension)).find(|level| level.in_place(host))
}

pub fn block_id(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> String {
    level.block(host, pos).map(|block| block.id(host)).unwrap_or_default()
}

pub fn set_state(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], state: &str) -> bool {
    let Some(state) = host.block_state_id(state) else {
        return false;
    };
    level.set_block(host, pos, state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS).unwrap_or(false)
}

pub fn read_int(nbt: &Compound, key: &str) -> i32 {
    match nbt.get(&key.into()) {
        Some(Tag::Int(value)) => *value,
        Some(Tag::Byte(value)) => i32::from(*value),
        _ => 0,
    }
}

pub fn read_int_or(nbt: &Compound, key: &str, fallback: i32) -> i32 {
    if nbt.contains_key(&key.into()) { read_int(nbt, key) } else { fallback }
}

pub fn write_int(nbt: &mut Compound, key: &str, value: i32) {
    nbt.insert(key.into(), Tag::Int(value));
}

pub fn read_tank(nbt: &Compound) -> i32 {
    match nbt.get(&"fluids".into()) {
        Some(Tag::List(tanks)) => match tanks.first() {
            Some(Tag::Compound(tank)) => read_int(tank, "Amount"),
            _ => 0,
        },
        _ => 0,
    }
}

pub fn write_tank(nbt: &mut Compound, fluid: &str, amount: i32) {
    let mut tank = Compound::new();
    let name = if amount > 0 { fluid } else { "minecraft:empty" };
    tank.insert("Fluid".into(), Tag::String(name.into()));
    tank.insert("Amount".into(), Tag::Int(amount.max(0)));
    nbt.insert("fluids".into(), Tag::List(vec![Tag::Compound(tank)]));
}

pub fn item_id(host: &dyn Host, slot: &Option<ItemStack>) -> String {
    slot.as_ref().map(|stack| stack.item().id(host)).unwrap_or_default()
}

pub fn count(slot: &Option<ItemStack>) -> u32 {
    slot.as_ref().map_or(0, ItemStack::count)
}

pub fn key_of(host: &dyn Host, id: &str) -> Option<ItemKey> {
    Identifier::parse(id).ok().and_then(|id| host.item_key(&id))
}

pub fn shrink(slot: &mut Option<ItemStack>) {
    *slot = slot.take().and_then(|stack| stack.shrink(1));
}

pub fn fits(host: &dyn Host, slot: &Option<ItemStack>, id: &str, amount: u32) -> bool {
    match slot {
        None => true,
        Some(stack) => stack.item().id(host) == id && stack.count() + amount <= host.max_stack_size(stack.item()).unwrap_or(64),
    }
}

pub fn put(host: &dyn Host, slot: &mut Option<ItemStack>, id: &str, amount: u32) {
    match slot {
        Some(stack) => {
            let _ = stack.grow(amount);
        }
        None => *slot = key_of(host, id).and_then(|key| ItemStack::new(key, amount)),
    }
}

#[cfg(test)]
mod proc_common_rules {
    use super::*;

    #[test]
    fn buttons_are_hit_only_inside_their_rows() {
        assert_eq!(button_at(2, [HUD_X + 1.0, BUTTON_TOP + 1.0]), Some(0));
        assert_eq!(button_at(2, [HUD_X + 1.0, BUTTON_TOP + BUTTON_HEIGHT + 3.0]), Some(1));
        assert_eq!(button_at(2, [HUD_X + 1.0, BUTTON_TOP + BUTTON_HEIGHT + 1.0]), None);
        assert_eq!(button_at(2, [HUD_X - 1.0, BUTTON_TOP + 1.0]), None);
        assert_eq!(button_at(1, [HUD_X + 1.0, BUTTON_TOP + BUTTON_HEIGHT + 3.0]), None);
        assert_eq!(button_at(0, [HUD_X + 1.0, BUTTON_TOP + 1.0]), None);
    }

    #[test]
    fn tanks_round_trip_in_the_game_format() {
        let mut nbt = Compound::new();
        assert_eq!(read_tank(&nbt), 0);
        write_tank(&mut nbt, "minecraft:water", 750);
        assert_eq!(read_tank(&nbt), 750);
        write_tank(&mut nbt, "minecraft:water", -5);
        assert_eq!(read_tank(&nbt), 0);
    }

    #[test]
    fn missing_values_fall_back() {
        let mut nbt = Compound::new();
        assert_eq!(read_int_or(&nbt, "Radius", 16), 16);
        write_int(&mut nbt, "Radius", 0);
        assert_eq!(read_int_or(&nbt, "Radius", 16), 0);
    }
}
