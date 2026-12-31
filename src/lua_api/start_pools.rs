//! The health and the power of a player character at rest, by class and level. The player and the
//! members of his group use the same functions. See `docs/specs/unit-primary-power.md`.

use crate::base_mana::client_base_mana;
use crate::class_power::{PowerPool, class_pool, class_power_type};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::game_data::default_party;
use crate::lua_api::state::{SecondaryPowerState, SimState};
use crate::spell_power::MANA_POWER_TYPE;

/// The maximum health. A scenario value that fits the level, not a native value: no client has a
/// table of the health with equipment, and the base health of Mists is far below it.
pub(crate) const fn start_health(level: i32) -> i32 {
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr) {
        return 100_000;
    }
    match level {
        ..=20 => 650,
        21..=60 => 3_500,
        61..=70 => 9_000,
        71..=80 => 16_000,
        _ => 400_000,
    }
}

/// The primary power. The maximum mana is the base mana of the client for class and level.
pub(crate) fn start_power(class_index: i32, level: i32, mana_percent: i32) -> PowerPool {
    let mana = client_base_mana(class_index, level);
    class_pool(class_index, (mana * mana_percent / 100, mana))
}

/// The two pools of the player that follow his class and level.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PlayerPools {
    pub(crate) health: (i32, i32),
    pub(crate) power_type: i32,
    pub(crate) power: (i32, i32),
}

impl SimState {
    pub(crate) fn player_pools(&self) -> PlayerPools {
        let player = &self.player;
        PlayerPools {
            health: (player.health, player.health_max),
            power_type: player.power_type,
            power: (player.power, player.power_max),
        }
    }

    /// Give the player full health and mana of his class and level. A dead player stays dead. A
    /// class that does not show mana keeps the unused mana pool.
    pub(crate) fn fill_player_pools(&mut self) {
        let (class_index, level) = (self.player.class_index, self.player.level);
        self.player.health_max = start_health(level);
        if self.player.health > 0 {
            self.player.health = self.player.health_max;
        }
        if class_power_type(class_index) == MANA_POWER_TYPE {
            self.fill_mana(client_base_mana(class_index, level));
        }
    }

    /// The example members have the level of the player until the group starts.
    pub(crate) fn level_idle_party(&mut self) {
        if self.party_group_active {
            return;
        }
        let count = self.party_members.len();
        self.party_members = default_party(self.player.level);
        self.party_members.truncate(count);
    }

    /// The mana is the second pool in a form with another power.
    fn fill_mana(&mut self, amount: i32) {
        let mana_type = i32::from(MANA_POWER_TYPE);
        if self.player.power_type == mana_type {
            self.player.power = amount;
            self.player.power_max = amount;
            return;
        }
        let mana = SecondaryPowerState {
            current: amount,
            max: amount,
        };
        self.player.secondary_powers.insert(mana_type, mana);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WARRIOR: i32 = 1;
    const PALADIN: i32 = 2;
    const MAGE: i32 = 8;

    #[test]
    fn the_start_state_has_the_pools_of_its_class_and_level() {
        let sim = SimState::default();
        let mana = client_base_mana(PALADIN, sim.player.level);
        let health = start_health(sim.player.level);
        let expected = PlayerPools {
            health: (health, health),
            power_type: 0,
            power: (mana, mana),
        };
        assert!(mana > 0);
        assert_eq!(sim.player_pools(), expected);
    }

    #[test]
    fn a_change_of_class_gives_the_mana_of_the_new_class() {
        let mut sim = SimState::default();
        let level = sim.player.level;
        sim.select_player_class(WARRIOR);
        assert_eq!(sim.player_pools().power, (0, 100));
        sim.select_player_class(MAGE);
        let mana = client_base_mana(MAGE, level);
        assert_eq!(sim.player_pools().power, (mana, mana));
    }

    #[test]
    fn the_example_members_follow_the_level_until_the_group_starts() {
        let mut sim = SimState::default();
        let levels = |sim: &SimState| -> Vec<i32> {
            sim.party_members
                .iter()
                .map(|member| member.level)
                .collect()
        };
        sim.select_player_level(20);
        assert_eq!(levels(&sim), [20; 4]);
        sim.party_group_active = true;
        sim.select_player_level(21);
        assert_eq!(levels(&sim), [20; 4]);
    }

    #[test]
    fn a_change_of_level_changes_both_pools_and_a_dead_player_stays_dead() {
        let mut sim = SimState::default();
        sim.select_player_level(20);
        let mana = client_base_mana(PALADIN, 20);
        let health = start_health(20);
        assert_eq!(sim.player_pools().health, (health, health));
        assert_eq!(sim.player_pools().power, (mana, mana));
        sim.player.health = 0;
        sim.select_player_level(21);
        assert_eq!(sim.player_pools().health, (0, start_health(21)));
    }
}
