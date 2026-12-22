use crate::block_interact;
use crate::item_fx as fx;
use mod_api::{
    ClipBlock, ClipFluid, HostSide, InteractionResult, ItemPart, Registrar, ServerHost, UseItemEvent, UseOnEvent,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    TechBucket,
    XenoSeeds,
    RappelWinch,
    GlowingRappelWinch,
}

impl Tool {
    pub const ALL: [Tool; 4] = [Tool::TechBucket, Tool::XenoSeeds, Tool::RappelWinch, Tool::GlowingRappelWinch];

    pub fn item(self) -> &'static str {
        match self {
            Self::TechBucket => "sandstorm:tech_bucket",
            Self::XenoSeeds => "sandstorm:xeno_grass_seeds",
            Self::RappelWinch => "sandstorm:rappel_winch",
            Self::GlowingRappelWinch => "sandstorm:glowing_rappel_winch",
        }
    }
}

pub fn can_grow_xeno_grass(block: &str) -> bool {
    matches!(block, "minecraft:sand" | "minecraft:red_sand" | "sandstorm:salinized_sand")
}

pub struct ToolPart(pub Tool);

fn drain(host: &mut dyn ServerHost, player: u128) -> Option<InteractionResult> {
    let player = host.player(player)?;
    let level = player.level(host)?;
    let entity = player.entity();
    let eye = entity.eye_position(host)?;
    let end = fx::add(eye, fx::scale(entity.view_vector(host)?, 5.0));
    let hit = level.clip(host, eye, end, ClipBlock::Outline, ClipFluid::SourceOnly).filter(|hit| !hit.miss)?;
    if player.may_interact(host, hit.block) == Some(false) {
        return None;
    }
    if level.block(host, hit.block)?.id(host) != "minecraft:water" {
        return None;
    }
    level.remove_block(host, hit.block, false);
    fx::block_sound(host, level, hit.block, "minecraft:item.bucket.fill", 1.0, 1.0);
    Some(InteractionResult::Success)
}

#[mod_api::horizon_part]
impl ItemPart for ToolPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        match host {
            HostSide::Server(host) if self.0 == Tool::TechBucket => drain(host, event.player),
            _ => None,
        }
    }

    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let player = host.player(event.player)?;
        let level = player.level(host)?;
        let creative = player.is_creative(host) == Some(true);
        let living = host.living(player.entity())?;
        match self.0 {
            Tool::TechBucket => return None,
            Tool::XenoSeeds => {
                if !can_grow_xeno_grass(&level.block(host, event.pos)?.id(host)) {
                    return None;
                }
                let grass = fx::state_of(host, "sandstorm:xeno_grass_block")?;
                fx::set_block(host, level, event.pos, grass);
                fx::block_sound(host, level, event.pos, "minecraft:block.grass.place", 1.0, 1.0);
            }
            Tool::RappelWinch | Tool::GlowingRappelWinch => {
                let target = std::array::from_fn(|axis| event.pos[axis] + event.face[axis]);
                let air = |id: &str| matches!(id, "minecraft:air" | "minecraft:cave_air");
                if !air(&level.block(host, target)?.id(host)) || air(&level.block(host, event.pos)?.id(host)) {
                    return None;
                }
                let glowing = self.0 == Tool::GlowingRappelWinch;
                let name = if glowing { "sandstorm:glowing_rappel_anchor" } else { "sandstorm:rappel_anchor" };
                let anchor = fx::state_of(host, name)?;
                fx::set_block(host, level, target, anchor);
                block_interact::deploy_rope(level, target, glowing);
                fx::block_sound(host, level, target, "minecraft:block.copper_bulb.turn_on", 1.0, 1.2);
                fx::block_sound(host, level, target, "minecraft:block.chain.place", 1.0, 0.8);
            }
        }
        if !creative {
            fx::consume_held(host, living, event.hand);
        }
        Some(InteractionResult::Success)
    }
}

pub fn register(r: &mut dyn Registrar) {
    for tool in Tool::ALL {
        let key = r.item_key(tool.item());
        r.item_part(key, ToolPart(tool));
    }
}

#[cfg(test)]
mod item_tools_rules {
    use super::*;

    #[test]
    fn xeno_seeds_only_take_on_sands() {
        assert!(can_grow_xeno_grass("minecraft:red_sand"));
        assert!(can_grow_xeno_grass("sandstorm:salinized_sand"));
        assert!(!can_grow_xeno_grass("minecraft:stone"));
    }
}
