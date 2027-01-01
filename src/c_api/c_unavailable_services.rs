//! Calls whose client service has no data in the simulator. Each gives the result that the client
//! has for that state (clean-room answer 516, Retail), after it reads the documented arguments.

#[cfg(modern_retail_api)]
use super::helpers::checked;
use super::helpers::{bad_argument, push_false, register_methods};
use super::item_location::read_numeric_item_slot;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const QUEST_ITEM_USAGE: &str =
    "Usage: local canUse = C_QuestItemUse.CanUseQuestItemOnObject(item, unit [, checkRange])";

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_InterfaceFileManifest",
        &[("GetInterfaceArtFiles", no_art_files)],
    )?;
    register_methods(
        state,
        "C_QuestItemUse",
        &[("CanUseQuestItemOnObject", can_use_quest_item_on_object)],
    )?;
    // INFERRED: without a server the feedback feature is disabled. Nothing is sent and no message
    // comes, so the result is not true.
    register_methods(
        state,
        "C_UserFeedback",
        &[
            ("SubmitBug", push_false::<(String, Option<bool>)>),
            ("SubmitSuggestion", push_false::<String>),
        ],
    )?;
    #[cfg(modern_retail_api)]
    register_modern_services(state)?;
    #[cfg(not(feature = "client-wrath"))]
    register_shop(state)?;
    Ok(())
}

/// INFERRED: no support service and no cinematic player answers these calls.
#[cfg(modern_retail_api)]
fn register_modern_services(state: &mut LuaState) -> LuaResult<()> {
    let globals: [(&'static str, rilua::RustFn); 4] = [
        ("OpeningCinematic", checked::<()>),
        ("OutageDetected", checked::<()>),
        ("ReportBug", checked::<String>),
        ("ReportSuggestion", checked::<String>),
    ];
    for (name, function) in globals {
        crate::lua_bridge::table_set_rust_fn_static(state, state.global, name, function)?;
    }
    Ok(())
}

/// INFERRED: no shop answers these calls.
#[cfg(not(feature = "client-wrath"))]
fn register_shop(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_CatalogShop",
        &[
            ("BulkPurchaseProducts", push_false::<Val>),
            ("GetAvailableTransmogRaceInfos", no_race_infos),
        ],
    )
}

#[cfg(not(feature = "client-wrath"))]
fn no_race_infos(state: &mut LuaState) -> LuaResult<u32> {
    let races = crate::lua_api::methods::create_table(state);
    state.push(races);
    Ok(1)
}

/// INFERRED: an ordinary session has no art manifest. The client then gives no value.
fn no_art_files(_: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

/// An item without a tracked quest use gives false, and the simulator tracks none. An empty slot
/// is an argument error (VERIFIED); its text is INFERRED.
fn can_use_quest_item_on_object(state: &mut LuaState) -> LuaResult<u32> {
    let location = stack_val(state, 1);
    let item = match read_numeric_item_slot(state, location) {
        Some(slot) => slot.item_id(&*borrow_state(state)?),
        None => None,
    };
    if item.is_none() {
        return Err(bad_argument(1, "CanUseQuestItemOnObject", QUEST_ITEM_USAGE));
    }
    <(String, Option<bool>)>::from_stack(state, 2)?;
    state.push(Val::Bool(false));
    Ok(1)
}
