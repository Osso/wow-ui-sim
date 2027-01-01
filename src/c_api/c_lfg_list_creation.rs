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
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub use sim_base::c_api::c_lfg_list_creation::CreationText;
use sim_social::c_api::c_lfg_list_creation::FIELD_REFERENCES;
use sim_social::c_api::c_lfg_list_creation::activity_in_current_area;
use sim_social::c_api::c_lfg_list_creation::keystone_for_activity;
use sim_social::c_api::c_lfg_list_creation::matches_entry_title;
use sim_social::c_api::c_lfg_list_creation::owned_keystone_activity;
use sim_social::c_api::c_lfg_list_creation::prebuilt_title;

pub(crate) fn clear_creation_text_fields(state: &mut LuaState) -> LuaResult<u32> {
    write_fields(state, &CreationText::default())?;
    Ok(0)
}

/// Retail 70783 and Forever 70707: LFGListInfoDocumentation.lua:50.
/// INFERRED: clear the registered application note, not the listing draft.
pub(crate) fn clear_application_text_fields(state: &mut LuaState) -> LuaResult<u32> {
    let edit_box = borrow_state(state)?.secure_edit_box("LFGListApplicationDescription");
    if let Some(id) = edit_box {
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

fn write_fields(state: &mut LuaState, text: &CreationText) -> LuaResult<()> {
    for (field, reference) in FIELD_REFERENCES {
        let edit_box = borrow_state(state)?.secure_edit_box(reference);
        if let Some(id) = edit_box {
            set_frame_text_value(state, id, Some(text.field(*field).to_string()), false)?;
        }
    }
    Ok(())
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

fn set_entry_title(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(title) = prebuilt_title(state)? {
        let edit_box = borrow_state(state)?.secure_edit_box("LFGListCreationName");
        if let Some(id) = edit_box {
            set_frame_text_value(state, id, Some(title), false)?;
        }
    }
    Ok(0)
}
