//! `C_Housing.GetHouseLevelRewardsForLevel`: the rewards of a house level.
//!
//! Source: HouseLevelRewardInfo and HouseLevelData of 12.1.5.70688 (wago.tools, enUS).
//! 12.1.7.70493 has the same rows; the build 1.60.1.70707 of Forever has neither table.

use crate::c_api::helpers::{ensure_namespace, set_table_array};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{create_string, create_table, table_set};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// `Enum.HouseLevelRewardType.Object`. INFERRED: each row is an object reward, because the
/// table has a name, a text and an icon, but no old and new value.
const OBJECT_REWARD: f64 = 1.0;

struct Reward {
    level: i32,
    icon: u32,
    name: &'static str,
    description: &'static str,
}

/// By level, then by the order column of the table.
const REWARDS: &[Reward] = &[
    Reward {
        level: 1,
        icon: 4217590,
        name: "Initial Room Collection",
        description: "Start building your house with many basic room shapes. Welcome Home!",
    },
    Reward {
        level: 1,
        icon: 8164790,
        name: "Exterior Decoration",
        description: "You may place 200 points of Decor in your yard.",
    },
    Reward {
        level: 3,
        icon: 8164790,
        name: "Increased Exterior Decoration",
        description: "You may now place an additional 50 points of Decor in your yard, for a total of 250.",
    },
    Reward {
        level: 5,
        icon: 8164790,
        name: "Increased Exterior Decoration",
        description: "You may now place an additional 50 points of Decor in your yard, for a total of 300.",
    },
    Reward {
        level: 6,
        icon: 7487068,
        name: "Hearthlight Armillary",
        description: "You will obtain a Hearthlight Armillary, an impressive device capable of manipulating ambient light within and around its owner's house, either to dim or enhance it.|n|nAdditional copies can be purchased from the Last Architect in your neighborhood.",
    },
    Reward {
        level: 7,
        icon: 135769,
        name: "Room and Decor Placement Budget Bonuses",
        description: "The Room Placement Budget and Decor Placement Budget for this level have been significantly increased (+10 Room, +500 Decor).",
    },
    Reward {
        level: 7,
        icon: 8164790,
        name: "Increased Exterior Decoration",
        description: "You may now place an additional 50 points of Decor in your yard, for a total of 350.",
    },
    Reward {
        level: 8,
        icon: 7252953,
        name: "Medium-Size House Exteriors",
        description: "You may now use medium-size house exteriors for your house.",
    },
    Reward {
        level: 9,
        icon: 135769,
        name: "Room and Decor Placement Budget Bonuses",
        description: "The Room Placement Budget and Decor Placement Budget for this level have been significantly increased (+10 Room, +500 Decor).",
    },
    Reward {
        level: 10,
        icon: 7137527,
        name: "Treasures from Distant Lands",
        description: "Visit the Last Architect in your neighborhood once each week to obtain an Arcanostorage Sphere, containing a random piece of decor from a curated selection of the Last Architect's collection.",
    },
    Reward {
        level: 11,
        icon: 135769,
        name: "Room and Decor Placement Budget Bonuses",
        description: "The Room Placement Budget and Decor Placement Budget for this level have been significantly increased (+10 Room, +500 Decor).",
    },
    Reward {
        level: 12,
        icon: 7252953,
        name: "Large-Size House Exteriors",
        description: "You may now use large-size house exteriors for your house.",
    },
];

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let housing = ensure_namespace(state, "C_Housing")?;
    table_set_rust_fn_static(
        state,
        housing,
        "GetHouseLevelRewardsForLevel",
        rewards_for_level,
    )
}

fn rewards_of(level: i32) -> impl Iterator<Item = &'static Reward> {
    let client_has_rows = ACTIVE != ClientProfile::WowForever;
    REWARDS
        .iter()
        .filter(move |reward| client_has_rows && reward.level == level)
}

/// VERIFIED: the call answers from the client table. INFERRED: the event comes inside the call,
/// with an empty list for a level without rows.
fn rewards_for_level(state: &mut LuaState) -> LuaResult<u32> {
    let level = i32::from_stack(state, 1)?;
    let saved_top = state.top;
    let list = create_table(state);
    state.push(list);
    for (index, reward) in rewards_of(level).enumerate() {
        let row = create_table(state);
        set_table_array(state, list, index as i64 + 1, row);
        fill_reward(state, row, reward);
    }
    let payload = [Val::Num(f64::from(level)), list];
    let result = dispatch_event_now(state, "RECEIVED_HOUSE_LEVEL_REWARDS", &payload);
    state.top = saved_top;
    result.map(|()| 0)
}

fn fill_reward(state: &mut LuaState, row: Val, reward: &Reward) {
    table_set(state, row, "type", Val::Num(OBJECT_REWARD));
    table_set(state, row, "iconTexture", Val::Num(f64::from(reward.icon)));
    let name = create_string(state, reward.name);
    table_set(state, row, "objectName", name);
    let description = create_string(state, reward.description);
    table_set(state, row, "tooltipText", description);
}
