use mod_api::{
    BlockMetadata, Capability, Compound, Host, HostBlockStates, Identifier, ITEMS, ItemKey, ItemResource, ItemStack, LevelRef, ResourceHandler, ServerHost,
    SoundSource, Tag, Text,
};

pub fn block_id(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    let key = level.block(host, pos)?;
    host.block_states().name(key).ok().map(str::to_owned)
}

pub type Container = Capability<dyn ResourceHandler<ItemResource>>;

pub fn container(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<Container> {
    level.capability(host, &ITEMS, pos, None)
}

pub fn contents(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], limit: usize) -> Vec<(usize, ItemStack)> {
    let Some(handler) = container(host, level, pos) else { return Vec::new() };
    let mut found = Vec::new();
    for slot in 0..handler.size(host).min(limit) {
        let amount = handler.amount(host, slot);
        if let Some(stack) = handler.resource(host, slot).and_then(|resource| resource.to_stack(amount))
            && amount > 0
        {
            found.push((slot, stack));
        }
    }
    found
}

pub fn item_key(host: &dyn ServerHost, id: &str) -> Option<ItemKey> {
    Identifier::parse(id).ok().and_then(|id| host.item_key(&id))
}

pub fn item_id(host: &dyn ServerHost, stack: &ItemStack) -> String {
    stack.item().id(host).to_string()
}

pub fn stack_of(host: &dyn ServerHost, id: &str, count: u32) -> Option<ItemStack> {
    item_key(host, id).and_then(|key| ItemStack::new(key, count))
}

pub fn tell(host: &mut dyn ServerHost, player: u128, line: Text) {
    if let Some(player) = host.player(player) {
        let _ = player.tell(host, line);
    }
}

pub fn action_bar(host: &mut dyn ServerHost, player: u128, line: Text) {
    if let Some(player) = host.player(player) {
        let _ = player.action_bar(host, line);
    }
}

pub fn key(name: &str) -> Text {
    Text::translate(name.to_owned(), Vec::new())
}

pub fn key_with(name: &str, arguments: Vec<Text>) -> Text {
    Text::translate(name.to_owned(), arguments)
}

pub fn give(host: &mut dyn ServerHost, player: u128, stack: ItemStack) -> bool {
    match host.player(player) {
        Some(player) => player.give_stack(host, stack).is_ok(),
        None => false,
    }
}

pub fn inventory(host: &dyn ServerHost, player: u128) -> Vec<(u32, ItemStack)> {
    host.player(player).and_then(|player| player.inventory_slots(host)).unwrap_or_default()
}

pub fn set_slot(host: &mut dyn ServerHost, player: u128, slot: u32, stack: Option<ItemStack>) -> bool {
    match host.player(player) {
        Some(player) => player.set_inventory_slot(host, slot as _, stack).is_ok(),
        None => false,
    }
}

pub fn sneaking(host: &dyn ServerHost, player: u128) -> bool {
    host.player(player).and_then(|player| player.entity().is_shift_key_down(host)) == Some(true)
}

pub fn position(host: &dyn ServerHost, player: u128) -> Option<[f64; 3]> {
    host.player(player).and_then(|player| player.entity().position(host))
}

pub fn block_of(position: [f64; 3]) -> [i32; 3] {
    position.map(|axis| axis.floor() as i32)
}

pub fn center(pos: [i32; 3]) -> [f64; 3] {
    [f64::from(pos[0]) + 0.5, f64::from(pos[1]) + 0.5, f64::from(pos[2]) + 0.5]
}

pub fn sound(host: &mut dyn ServerHost, at: [f64; 3], name: &str, source: SoundSource, volume: f32, pitch: f32) {
    let dimension = host.dimension();
    if let Some(level) = host.level(dimension) {
        level.play_sound(host, name, at, source, volume, pitch);
    }
}

pub fn int(tag: &Compound, name: &str) -> i32 {
    match tag.get(&name.into()) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    }
}

pub fn long(tag: &Compound, name: &str) -> i64 {
    match tag.get(&name.into()) {
        Some(Tag::Long(value)) => *value,
        _ => 0,
    }
}

pub fn flag(tag: &Compound, name: &str) -> bool {
    matches!(tag.get(&name.into()), Some(Tag::Byte(value)) if *value != 0)
}

pub fn text(tag: &Compound, name: &str) -> String {
    match tag.get(&name.into()) {
        Some(Tag::String(value)) => value.to_string_lossy().to_string(),
        _ => String::new(),
    }
}

pub fn child(tag: &Compound, name: &str) -> Option<Compound> {
    match tag.get(&name.into()) {
        Some(Tag::Compound(value)) => Some(value.clone()),
        _ => None,
    }
}

pub fn list<'a>(tag: &'a Compound, name: &str) -> &'a [Tag] {
    match tag.get(&name.into()) {
        Some(Tag::List(values)) => values,
        _ => &[],
    }
}

pub fn compounds<'a>(tag: &'a Compound, name: &str) -> impl Iterator<Item = &'a Compound> {
    list(tag, name).iter().filter_map(|entry| match entry {
        Tag::Compound(value) => Some(value),
        _ => None,
    })
}

pub fn strings(tag: &Compound, name: &str) -> Vec<String> {
    list(tag, name)
        .iter()
        .filter_map(|entry| match entry {
            Tag::String(value) => Some(value.to_string_lossy().to_string()),
            _ => None,
        })
        .collect()
}

pub fn put(tag: &mut Compound, name: &str, value: Tag) {
    tag.insert(name.into(), value);
}

pub fn put_int(tag: &mut Compound, name: &str, value: i32) {
    put(tag, name, Tag::Int(value));
}

pub fn put_long(tag: &mut Compound, name: &str, value: i64) {
    put(tag, name, Tag::Long(value));
}

pub fn put_flag(tag: &mut Compound, name: &str, value: bool) {
    put(tag, name, Tag::Byte(i8::from(value)));
}

pub fn put_text(tag: &mut Compound, name: &str, value: &str) {
    put(tag, name, Tag::String(value.into()));
}

pub fn put_strings<'a>(tag: &mut Compound, name: &str, values: impl Iterator<Item = &'a String>) {
    put(tag, name, Tag::List(values.map(|value| Tag::String(value.as_str().into())).collect()));
}

pub fn put_compounds(tag: &mut Compound, name: &str, values: impl Iterator<Item = Compound>) {
    put(tag, name, Tag::List(values.map(Tag::Compound).collect()));
}
