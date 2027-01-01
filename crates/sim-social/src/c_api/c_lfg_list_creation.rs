use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::LfgActivityInfo;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub use sim_base::c_api::c_lfg_list_creation::CreationText;
use sim_base::c_api::c_lfg_list_creation::Field;

pub const FIELD_REFERENCES: &[(Field, &str)] = &[
    (Field::Name, "LFGListCreationName"),
    (Field::Comment, "LFGListCreationDescription"),
    (Field::Comment, "LFGListingComment"),
    (Field::VoiceChat, "LFGListCreationVoiceChat"),
];

/// Text of the registered creation fields; an unregistered field reads empty.
pub(crate) fn read_creation_text(state: &mut LuaState) -> LuaResult<CreationText> {
    let mut text = CreationText::default();
    for (field, reference) in FIELD_REFERENCES {
        let sim = borrow_state(state)?;
        let Some(id) = sim.secure_edit_box(reference) else {
            continue;
        };
        let value = sim
            .widgets
            .get(id)
            .and_then(|frame| frame.text.clone())
            .unwrap_or_default();
        *text.field_mut(*field) = value;
    }
    Ok(text)
}

pub fn activity_in_current_area(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let id = u32::from_stack(state, 1)?;
    let current = borrow_state(state)?
        .lfg_activities
        .iter()
        .any(|activity| activity.activity_id == id && activity.is_current_area);
    state.push(Val::Bool(current));
    Ok(1)
}

fn keystone_level(sim: &SimState, id: u32) -> Option<i32> {
    let activity = sim
        .lfg_activities
        .iter()
        .find(|activity| activity.activity_id == id)?;
    let key = sim.mythic_plus.owned_keystone?;
    (activity.challenge_map_id == Some(key.challenge_map_id)).then_some(key.level)
}

pub fn keystone_for_activity(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let id = u32::from_stack(state, 1)?;
    let level = {
        let sim = borrow_state(state)?;
        keystone_level(&sim, id)
    };
    if let Some(level) = level {
        state.push(Val::Num(f64::from(level)));
        return Ok(1);
    }
    Ok(0)
}

/// The short name of a keystone activity is "Mythic+"; its group has the name of the dungeon.
fn dungeon_name<'a>(sim: &'a SimState, activity: &'a LfgActivityInfo) -> &'a str {
    sim.lfg_activity_groups
        .iter()
        .find(|group| group.group_id == activity.group_id)
        .map_or(&activity.full_name, |group| &group.name)
}

// INFERRED: the activity name is the draft title when no native template is supplied.
pub fn prebuilt_title(state: &mut LuaState) -> LuaResult<Option<String>> {
    use crate::lua_bridge::FromStack;
    let id = u32::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let Some(activity) = sim
        .lfg_activities
        .iter()
        .find(|activity| activity.activity_id == id)
    else {
        return Ok(None);
    };
    let title = match keystone_level(&sim, id) {
        Some(level) => format!("{} +{level}", dungeon_name(&sim, activity)),
        None => activity.full_name.clone(),
    };
    Ok(Some(title))
}

pub fn matches_entry_title(state: &mut LuaState) -> LuaResult<u32> {
    let title = prebuilt_title(state)?;
    let actual = read_creation_text(state)?.name;
    state.push(Val::Bool(title.is_some_and(|title| title == actual)));
    Ok(1)
}

/// Retail LFGListInfoDocumentation.lua:350. The regular owned key is supplied
/// by the Mythic+ model; no Timewalking key is currently supplied.
pub fn owned_keystone_activity(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    if Option::<bool>::from_stack(state, 1)?.unwrap_or(false) {
        return Ok(0);
    }
    let owned = {
        let sim = borrow_state(state)?;
        sim.mythic_plus.owned_keystone.and_then(|key| {
            sim.lfg_activities
                .iter()
                .find(|activity| activity.challenge_map_id == Some(key.challenge_map_id))
                .map(|activity| (activity.activity_id, activity.group_id, key.level))
        })
    };
    let Some((activity, group, level)) = owned else {
        return Ok(0);
    };
    for value in [f64::from(activity), f64::from(group), f64::from(level)] {
        state.push(Val::Num(value));
    }
    Ok(3)
}
