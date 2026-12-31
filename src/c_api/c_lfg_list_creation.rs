//! Listing creation text fields (`C_LFGList.ClearCreationTextFields`,
//! `CopyActiveEntryInfoToCreationFields`; Forever 70707
//! `LFGListInfoDocumentation.lua:54-68`).
//!
//! The fields are the edit boxes Blizzard registers with
//! `StoreSecureReference`: `LFGListCreationName`, `LFGListCreationDescription`
//! and `LFGListCreationVoiceChat` (`Blizzard_GroupFinder/Mainline/LFGList.xml:1730,1847`,
//! `LFGList.lua:4814`) and the Vanilla-style `LFGListingComment`
//! (`Blizzard_GroupFinder_VanillaStyle/Mainline/Blizzard_LFGVanilla_Listing.xml:615`).
//! Their text is protected from Lua (`securityDisableSetText`), so the client
//! writes it natively. `CreateListing`/`UpdateListing` capture the field text
//! into the active entry's `name`, `comment` and `voiceChat`.
//! INFERRED (R-request pending): the reference-name to entry-field mapping.

use crate::lua_api::frame::methods::text_attribute_event::set_frame_text_value;
use crate::lua_api::methods::{borrow_state, extract_frame_id, table_get};
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::LfgActivityInfo;
use crate::widget::WidgetType;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Entry text captured from the creation fields.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CreationText {
    pub name: String,
    pub comment: String,
    pub voice_chat: String,
}

#[derive(Clone, Copy)]
enum Field {
    Name,
    Comment,
    VoiceChat,
}

const FIELD_REFERENCES: &[(Field, &str)] = &[
    (Field::Name, "LFGListCreationName"),
    (Field::Comment, "LFGListCreationDescription"),
    (Field::Comment, "LFGListingComment"),
    (Field::VoiceChat, "LFGListCreationVoiceChat"),
];

impl CreationText {
    fn field(&self, field: Field) -> &str {
        match field {
            Field::Name => &self.name,
            Field::Comment => &self.comment,
            Field::VoiceChat => &self.voice_chat,
        }
    }

    fn field_mut(&mut self, field: Field) -> &mut String {
        match field {
            Field::Name => &mut self.name,
            Field::Comment => &mut self.comment,
            Field::VoiceChat => &mut self.voice_chat,
        }
    }
}

pub(crate) fn clear_creation_text_fields(state: &mut LuaState) -> LuaResult<u32> {
    write_fields(state, &CreationText::default())?;
    Ok(0)
}

/// Retail 70783 and Forever 70707: LFGListInfoDocumentation.lua:50.
/// INFERRED: clear the registered application note, not the listing draft.
pub(crate) fn clear_application_text_fields(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(id) = registered_edit_box(state, "LFGListApplicationDescription")? {
        set_frame_text_value(state, id, Some(String::new()), false)?;
    }
    Ok(0)
}

/// Without an active listing the fields keep their text.
pub(crate) fn copy_active_entry_info_to_creation_fields(state: &mut LuaState) -> LuaResult<u32> {
    let text = borrow_state(state)?
        .lfg_active_entry
        .as_ref()
        .map(|entry| entry.text.clone());
    if let Some(text) = text {
        write_fields(state, &text)?;
    }
    Ok(0)
}

/// Text of the registered creation fields; an unregistered field reads empty.
pub(crate) fn read_creation_text(state: &mut LuaState) -> LuaResult<CreationText> {
    let mut text = CreationText::default();
    for (field, reference) in FIELD_REFERENCES {
        let Some(id) = registered_edit_box(state, reference)? else {
            continue;
        };
        let value = borrow_state(state)?
            .widgets
            .get(id)
            .and_then(|frame| frame.text.clone())
            .unwrap_or_default();
        *text.field_mut(*field) = value;
    }
    Ok(text)
}

fn write_fields(state: &mut LuaState, text: &CreationText) -> LuaResult<()> {
    for (field, reference) in FIELD_REFERENCES {
        if let Some(id) = registered_edit_box(state, reference)? {
            set_frame_text_value(state, id, Some(text.field(*field).to_string()), false)?;
        }
    }
    Ok(())
}

/// `StoreSecureReference` currently publishes references as globals
/// (`workarounds/temporary/secure_reference_defaults.rs`).
fn registered_edit_box(state: &mut LuaState, reference: &str) -> LuaResult<Option<u64>> {
    let globals = Val::Table(state.global);
    let value = table_get(state, globals, reference);
    let Some(id) = extract_frame_id(state, value) else {
        return Ok(None);
    };
    let is_edit_box = borrow_state(state)?
        .widgets
        .get(id)
        .is_some_and(|frame| frame.widget_type == WidgetType::EditBox);
    Ok(is_edit_box.then_some(id))
}

/// Retail LFGListInfoDocumentation.lua:318,589; Mainline/LFGList.lua:3990
/// consumes the undeclared expensive current-area query as a Boolean.
pub(crate) fn register_editor_methods(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_LFGList")?;
    for (name, handler) in [
        (
            "GetActivityInfoExpensive",
            activity_in_current_area as rilua::RustFn,
        ),
        ("GetKeystoneForActivity", keystone_for_activity),
        (
            "GetOwnedKeystoneActivityAndGroupAndLevel",
            owned_keystone_activity,
        ),
        ("SetEntryTitle", set_entry_title),
        ("DoesEntryTitleMatchPrebuiltTitle", matches_entry_title),
    ] {
        crate::lua_bridge::table_set_rust_fn_static(state, ns, name, handler)?;
    }
    Ok(())
}

fn activity_in_current_area(state: &mut LuaState) -> LuaResult<u32> {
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

fn keystone_for_activity(state: &mut LuaState) -> LuaResult<u32> {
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
fn prebuilt_title(state: &mut LuaState) -> LuaResult<Option<String>> {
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

fn set_entry_title(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(title) = prebuilt_title(state)? {
        if let Some(id) = registered_edit_box(state, "LFGListCreationName")? {
            set_frame_text_value(state, id, Some(title), false)?;
        }
    }
    Ok(0)
}

fn matches_entry_title(state: &mut LuaState) -> LuaResult<u32> {
    let title = prebuilt_title(state)?;
    let actual = read_creation_text(state)?.name;
    state.push(Val::Bool(title.is_some_and(|title| title == actual)));
    Ok(1)
}

/// Retail LFGListInfoDocumentation.lua:350. The regular owned key is supplied
/// by the Mythic+ model; no Timewalking key is currently supplied.
fn owned_keystone_activity(state: &mut LuaState) -> LuaResult<u32> {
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
