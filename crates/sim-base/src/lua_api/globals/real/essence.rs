use crate::lua_api::state::{PlayerState, SecondaryPowerState};
use crate::lua_api::state_types::PowerRegen;

pub const POWER_TYPE: i32 = 19;
const EVOKER_CLASS_ID: i32 = 13;
const BASE_PIPS: i32 = 5;
const BASE_REGEN: f64 = 0.2;

pub(crate) fn seed_class_pool(player: &mut PlayerState) {
    if player.class_index == EVOKER_CLASS_ID {
        player
            .secondary_powers
            .entry(POWER_TYPE)
            .or_insert(SecondaryPowerState {
                current: BASE_PIPS,
                max: BASE_PIPS,
            });
    }
}

pub fn default_regen(player: &PlayerState, power: i32) -> PowerRegen {
    if power == POWER_TYPE && player.class_index == EVOKER_CLASS_ID {
        PowerRegen {
            base: BASE_REGEN,
            casting: BASE_REGEN,
        }
    } else {
        PowerRegen::default()
    }
}
