use crate::event_suit::{TEMP_TAG, UPGRADE_TAG, equipped_pieces, set_charge, suit_from_tags};
use crate::event_world::{prefixed_value, tags_of};
use mod_api::{LevelRef, PlayerRef, ServerHost};

fn within(at: [f64; 3], pos: [i32; 3], radius: f64) -> bool {
    (0..3).map(|axis| (at[axis] - f64::from(pos[axis]) - 0.5).powi(2)).sum::<f64>() <= radius * radius
}

fn feed(host: &mut dyn ServerHost, player: PlayerRef, tags: &[String], amount: i64) {
    let mut suit = suit_from_tags(tags);
    if suit.energy_storage().receive_energy(amount) <= 0 {
        return;
    }
    let energy = suit.energy_storage().stored_energy();
    let temperature = prefixed_value(tags, TEMP_TAG)
        .filter(|value| *value > 0)
        .map_or_else(|| suit.thermal().current_temperature(), |value| value as f64 / 100.0);
    set_charge(host, player, energy, temperature);
}

pub fn charge(host: &mut dyn ServerHost, player: PlayerRef, amount: i64) {
    if equipped_pieces(host, player) > 0 {
        let tags = tags_of(host, player.entity());
        feed(host, player, &tags, amount);
    }
}

pub fn charge_nearby(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    radius: f64,
    amount: impl Fn(&dyn Fn(&str) -> bool) -> i64,
) {
    for player in level.online_players(host).unwrap_or_default() {
        let near = player.entity().position(host).is_some_and(|at| within(at, pos, radius));
        if !near || equipped_pieces(host, player) == 0 {
            continue;
        }
        let tags = tags_of(host, player.entity());
        let upgraded = |name: &str| tags.iter().any(|tag| tag.strip_prefix(UPGRADE_TAG) == Some(name));
        let total = amount(&upgraded);
        feed(host, player, &tags, total);
    }
}

#[cfg(test)]
mod energy_suit_rules {
    use super::*;

    #[test]
    fn range_is_measured_from_the_block_centre() {
        assert!(within([4.5, 64.5, 0.5], [0, 64, 0], 4.0));
        assert!(!within([4.6, 64.5, 0.5], [0, 64, 0], 4.0));
    }
}
