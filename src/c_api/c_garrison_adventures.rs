//! Covenant adventure calls of `C_Garrison`. The combat of a covenant mission is not modeled, so
//! no combat setup exists: a call about it gives the result that the client has for that state
//! (VERIFIED: clean-room answer 510), after it reads the documented arguments.
#[cfg(feature = "retail-12-1-5")]
use super::c_garrison_combat_log_spell::push_auto_combat_spell;
use super::c_garrison_followers::identity::{FollowerKey, owned};
use super::c_garrison_followers::model::{FollowerRow, OwnedFollower};
use super::c_garrison_missions::encounters::encounter_list;
use super::c_garrison_missions::roster::{add_follower, remove_follower};
use super::helpers::{
    allocate_lua_value_from_json, checked, push_false, push_nil, register_methods,
};
use crate::lua_api::methods::{borrow_state, create_table};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn};
use serde_json::{Value, json};

const CALLS: &[(&str, RustFn)] = &[
    ("AddFollowerToMission", add_follower),
    ("GetAutoMissionBoardState", push_empty_list::<f64>),
    ("GetAutoMissionEnvironmentEffect", push_nil::<f64>),
    (
        "GetAutoMissionTargetingInfo",
        push_empty_list::<(f64, FollowerKey, f64)>,
    ),
    (
        "GetAutoMissionTargetingInfoForSpell",
        push_empty_list::<(f64, f64, f64)>,
    ),
    ("GetAutoTroops", push_empty_list::<f64>),
    ("GetFollowerAutoCombatSpells", follower_auto_combat_spells),
    ("GetFollowerAutoCombatStats", push_nil::<FollowerKey>),
    (
        "GetFollowerMissionCompleteInfo",
        follower_mission_complete_info,
    ),
    ("GetMissionCompleteEncounters", complete_encounters),
    ("IsEnvironmentCountered", push_false::<f64>),
    ("RegenerateCombatLog", push_false::<f64>),
    ("RemoveFollowerFromMission", remove_follower),
    // Requests: the client changes nothing locally. The fast-forward flag is for the replay only.
    ("RushHealAllFollowers", checked::<f64>),
    ("RushHealFollower", checked::<FollowerKey>),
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
    let (follower, _level) = <(FollowerKey, f64)>::from_stack(state, 1)?;
    let FollowerKey::Row(id) = follower else {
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

/// The enemies of a mission that the player has; without it an empty list.
fn complete_encounters(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let is_known = borrow_state(state)?
        .garrison_mission_lists
        .mission(id)
        .is_some();
    let list = if is_known {
        encounter_list(state, id)
    } else {
        create_table(state)
    };
    state.push(list);
    Ok(1)
}

/// Without the follower the client builds a default record. INFERRED: its fields are the
/// documented ones that are not nilable, with zero, false or empty values. The health and the role
/// of covenant combat are not modeled and stay zero.
fn follower_mission_complete_info(state: &mut LuaState) -> LuaResult<u32> {
    let key = FollowerKey::from_stack(state, 1)?;
    let mut record = json!({
        "level": 0, "quality": 0, "currentXP": 0, "maxXP": 0, "height": 0, "scale": 0,
        "portraitIconID": 0, "boardIndex": 0, "health": 0, "maxHealth": 0, "role": 0,
        "name": "", "classAtlas": "", "textureKit": "", "isTroop": false, "displayIDs": [],
    });
    if let FollowerKey::Owned(id) = key {
        if let Some((of, follower)) = owned(state, id)? {
            fill_record(&mut record, of, &follower);
        }
    }
    let record = allocate_lua_value_from_json(state, &record);
    state.push(record);
    Ok(1)
}

/// INFERRED: the rows name no size, so the model has its own size.
fn fill_record(record: &mut Value, of: FollowerRow, follower: &OwnedFollower) {
    let board_index = follower.mission.and_then(|place| place.board_index);
    let known = [
        ("name", json!(follower.name(of))),
        ("level", json!(follower.level)),
        ("quality", json!(follower.quality)),
        ("currentXP", json!(follower.xp)),
        (
            "maxXP",
            json!(of.xp_to_next(follower.level, follower.quality)),
        ),
        ("height", json!(1)),
        ("scale", json!(1)),
        ("portraitIconID", json!(of.side.icon)),
        ("boardIndex", json!(board_index.unwrap_or(0))),
        ("textureKit", json!(of.side.texture_kit)),
        ("isTroop", json!(of.is_troop())),
        ("displayIDs", json!([{ "id": of.side.display_id }])),
    ];
    for (key, value) in known {
        record[key] = value;
    }
    if let Some(class) = of.class_spec() {
        record["classAtlas"] = json!(class.atlas);
        record["className"] = json!(of.class_name());
    }
}
