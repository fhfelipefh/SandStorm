use mod_api::{BlockClick, ServerHost};

const CONSUMED_BY_THE_BLOCK: [&str; 2] = ["minecraft:lava_bucket", "sandstorm:advanced_refraction_lens"];

pub fn open(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> bool {
    let Some(player) = host.player(click.player) else { return false };
    let held = click.stack.map(|stack| stack.item());
    let sneaking = player.entity().is_shift_key_down(host) == Some(true);
    if held.is_some() && sneaking {
        return false;
    }
    if held.is_some_and(|item| CONSUMED_BY_THE_BLOCK.contains(&item.id(host).as_str())) {
        return false;
    }
    let Some(level) = player.level(host) else { return false };
    let block = level.block(host, click.pos).map(|block| block.id(host).to_string()).unwrap_or_default();
    if sneaking && block == "sandstorm:plasma_shield_generator" {
        return crate::gap2_devices::toggle_shield(host, click.player, click.pos);
    }
    if block == crate::sys_clone::POD {
        crate::sys_clone::visit(host, click.player, click.pos);
    }
    let Some(entity) = host.block_entity(level, click.pos) else { return false };
    player.open_menu(host, entity) == Ok(true)
}
