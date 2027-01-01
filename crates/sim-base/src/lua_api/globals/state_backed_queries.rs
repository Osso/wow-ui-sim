use crate::lua_api::event_callback_lists;
use crate::lua_api::globals::strings::client_string;
#[cfg(feature = "client-wrath")]
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::val_to_string;
use crate::lua_api::script_helpers::{dispatch_named_event_handlers, get_event_listeners};
use crate::lua_api::state::LootSlot;
use crate::lua_api::state::SimState;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

/// Signals an event synchronously with the ambient stack taint cleared, so each
/// handler runs with its own stored taint. Native evidence (aso, 4.3.4.15595,
/// `vFrameScript_SignalEvent`): ambient taint is saved, cleared and restored
/// around dispatch. No Retail 12.x confirmation.
///
/// The stack keeps the arguments alive until the last listener returns: a listener
/// can start a collection, and the collector does not see the slice.
pub fn dispatch_event_now(state: &mut LuaState, event_name: &str, args: &[Val]) -> LuaResult<()> {
    let taints = crate::lua_api::taint::clear_active_stack_taint(state);
    let saved_top = state.top;
    for &arg in args {
        state.push(arg);
    }
    let result = dispatch_event_clean(state, event_name, args);
    state.top = saved_top;
    crate::lua_api::taint::restore_active_stack_taint(state, taints);
    result
}

/// Send a game error: the number that `type_global` holds and the client string `text_name`.
pub fn dispatch_named_game_error(
    state: &mut LuaState,
    type_global: &str,
    text_name: &str,
) -> LuaResult<()> {
    let message = client_string(state, text_name)?;
    dispatch_game_error(state, type_global, message)
}

/// As `dispatch_named_game_error`, with `value` in place of the first `placeholder` of the text.
pub fn dispatch_formatted_game_error(
    state: &mut LuaState,
    type_global: &str,
    text_name: &str,
    (placeholder, value): (&str, &str),
) -> LuaResult<()> {
    let format = client_string(state, text_name)?;
    let text = val_to_string(state, format).unwrap_or_default();
    let message = create_string(state, &text.replacen(placeholder, value, 1));
    dispatch_game_error(state, type_global, message)
}

/// The server refuses an item for want of space. VERIFIED on Retail (clean room answer 287):
/// inventory result 51 gives this error.
pub fn dispatch_inventory_full(state: &mut LuaState) -> LuaResult<()> {
    dispatch_named_game_error(state, "LE_GAME_ERR_INV_FULL", "ERR_INV_FULL")
}

/// The 12340 event carries the text only; the later clients put the error number before it.
pub fn dispatch_game_error(state: &mut LuaState, type_global: &str, message: Val) -> LuaResult<()> {
    let code = crate::c_api::global_val(state, type_global);
    let is_wrath = crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath;
    let arguments = &[code, message][usize::from(is_wrath)..];
    dispatch_event_now(state, "UI_ERROR_MESSAGE", arguments)
}

fn dispatch_event_clean(state: &mut LuaState, event_name: &str, args: &[Val]) -> LuaResult<()> {
    #[cfg(feature = "client-wrath")]
    if let Some(events) = super::real::wrath_globals::roster_events::replacements(event_name) {
        return events
            .iter()
            .try_for_each(|event| dispatch_event_clean(state, event, &[]));
    }
    #[cfg(feature = "client-wrath")]
    if event_name == "QUEST_LOG_UPDATE" {
        borrow_state_mut(state)?
            .quest_log_entries
            .prune_manual_watches();
    }
    crate::c_api::restricted_actions::apply_host_event(state, event_name)?;
    crate::c_api::c_trade_skill_filter::schedule_after_bag_update(state, event_name)?;
    #[cfg(feature = "retail-12-0-5")]
    crate::c_api::aura_entry::apply_entry_event(state, event_name)?;
    let listeners = get_event_listeners(state, event_name);
    for widget_id in listeners {
        dispatch_named_event_handlers(state, widget_id, event_name, args)?;
    }
    event_callback_lists::dispatch(state, event_name, args);
    Ok(())
}

pub struct LootSlotDisplay {
    pub texture: u32,
    pub name: String,
    pub quantity: i32,
    pub currency_id: Option<i32>,
    pub quality: i32,
}

/// A coin slot and an unknown item or currency keep the placeholder texture and name.
pub fn loot_slot_display(sim: &SimState, slot: &LootSlot) -> LootSlotDisplay {
    let (record, quantity, currency_id) = match slot {
        LootSlot::Item(item) => {
            let record = sim.item_info(item.item_id).map(|info| {
                let quality = i32::from(info.quality);
                (info.icon_file_data_id, info.name.to_string(), quality)
            });
            (record, item.stack_count.max(1), None)
        }
        LootSlot::Currency {
            currency_id,
            quantity,
        } => {
            let record = sim.currency_info.get(currency_id);
            let record = record.map(|info| (info.icon_file_id, info.name.clone(), info.quality));
            (record, *quantity, Some(*currency_id))
        }
        LootSlot::Coin { .. } => (None, 0, None),
    };
    let (texture, name, quality) = record.unwrap_or_else(|| (0, "Unknown Item".to_string(), 1));
    LootSlotDisplay {
        texture: if texture == 0 { 134400 } else { texture },
        name,
        quantity,
        currency_id,
        quality,
    }
}
