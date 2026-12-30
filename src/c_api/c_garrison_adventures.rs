//! Covenant adventure calls of `C_Garrison`. The simulator has no owned followers, so no mission
//! has members and no combat setup exists: each call gives the result that the client has for
//! that state (VERIFIED: clean-room answer 510), after it reads the documented arguments.
#[cfg(feature = "retail-12-1-5")]
use super::c_garrison_combat_log_spell::push_auto_combat_spell;
use super::helpers::{checked, push_false, push_nil, register_methods};
use crate::lua_api::methods::{create_string, create_table, table_set_static};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};

/// The `GarrisonFollower` argument: a `GarrFollower` ID, or the GUID of an owned follower.
enum Follower {
    Catalog(u32),
    Owned,
}

impl FromStack for Follower {
    fn from_stack(state: &LuaState, index: i32) -> LuaResult<Self> {
        if matches!(stack_val(state, index), Val::Num(_)) {
            return u32::from_stack(state, index).map(Self::Catalog);
        }
        String::from_stack(state, index).map(|_| Self::Owned)
    }
}

const CALLS: &[(&str, RustFn)] = &[
    (
        "AddFollowerToMission",
        push_false::<(f64, Follower, Option<f64>)>,
    ),
    ("GetAutoMissionBoardState", push_empty_list::<f64>),
    ("GetAutoMissionEnvironmentEffect", push_nil::<f64>),
    (
        "GetAutoMissionTargetingInfo",
        push_empty_list::<(f64, Follower, f64)>,
    ),
    (
        "GetAutoMissionTargetingInfoForSpell",
        push_empty_list::<(f64, f64, f64)>,
    ),
    ("GetAutoTroops", push_empty_list::<f64>),
    ("GetFollowerAutoCombatSpells", follower_auto_combat_spells),
    ("GetFollowerAutoCombatStats", push_nil::<Follower>),
    (
        "GetFollowerMissionCompleteInfo",
        follower_mission_complete_info,
    ),
    ("GetMissionCompleteEncounters", push_empty_list::<f64>),
    ("IsEnvironmentCountered", push_false::<f64>),
    ("IsFollowerOnCompletedMission", push_false::<Follower>),
    ("RegenerateCombatLog", push_false::<f64>),
    (
        "RemoveFollowerFromMission",
        checked::<(f64, Follower, Option<f64>)>,
    ),
    // Requests: the client changes nothing locally. The fast-forward flag is for the replay only.
    ("RushHealAllFollowers", checked::<f64>),
    ("RushHealFollower", checked::<Follower>),
    ("SetAutoCombatSpellFastForward", checked::<bool>),
];

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_methods(state, "C_Garrison", CALLS)
}

fn push_empty_list<A: FromStack>(state: &mut LuaState) -> LuaResult<u32> {
    A::from_stack(state, 1)?;
    let list = create_table(state);
    state.push(list);
    Ok(1)
}

/// The spells other than the auto attack, and the auto attack or nil. A follower that is not
/// owned has no values. The level does not select a spell.
fn follower_auto_combat_spells(state: &mut LuaState) -> LuaResult<u32> {
    let (follower, _level) = <(Follower, f64)>::from_stack(state, 1)?;
    let Follower::Catalog(id) = follower else {
        return Ok(0);
    };
    push_catalog_spells(state, id)
}

/// Forever has no `GarrFollower` rows.
#[cfg(not(feature = "retail-12-1-5"))]
fn push_catalog_spells(_: &mut LuaState, _: u32) -> LuaResult<u32> {
    Ok(0)
}

#[cfg(feature = "retail-12-1-5")]
fn push_catalog_spells(state: &mut LuaState, id: u32) -> LuaResult<u32> {
    let followers = sim_data::garrison_auto_followers::GARR_AUTO_FOLLOWERS;
    let Ok(index) = followers.binary_search_by_key(&id, |row| row.0) else {
        return Ok(0);
    };
    let (_, auto_attack, spells) = followers[index];
    let list = create_table(state);
    state.push(list);
    let known = spells.into_iter().filter(|&spell| spell != 0);
    for (index, spell) in known.enumerate() {
        push_auto_combat_spell(state, spell);
        let info = state.pop();
        super::helpers::set_table_array(state, list, index as i64 + 1, info);
    }
    push_auto_combat_spell(state, auto_attack);
    Ok(2)
}

/// Without the follower the client builds a default record. INFERRED: its fields are the
/// documented ones that are not nilable, with zero, false or empty values.
fn follower_mission_complete_info(state: &mut LuaState) -> LuaResult<u32> {
    Follower::from_stack(state, 1)?;
    let record = create_table(state);
    state.push(record);
    for key in [
        "level",
        "quality",
        "currentXP",
        "maxXP",
        "height",
        "scale",
        "portraitIconID",
        "boardIndex",
        "health",
        "maxHealth",
        "role",
    ] {
        table_set_static(state, record, key, Val::Num(0.0));
    }
    let empty = create_string(state, "");
    for key in ["name", "classAtlas", "textureKit"] {
        table_set_static(state, record, key, empty);
    }
    table_set_static(state, record, "isTroop", Val::Bool(false));
    let displays = create_table(state);
    table_set_static(state, record, "displayIDs", displays);
    Ok(1)
}
