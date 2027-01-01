use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::item_equip::dispatch_lock_transition;
use crate::c_api::item_spell::item_equip::find_identity_slot;
use crate::c_api::item_spell::item_equip::set_lock_reason;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::frame_ref;
use crate::lua_api::script_helpers::{
    ScriptRun, for_each_dispatch_script, get_event_listeners, get_scripts_for_dispatch,
    run_script_entry_reporting,
};
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::MailDraftAttachment;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub fn push_event(state: &mut LuaState, name: &str) -> LuaResult<()> {
    for widget_id in get_event_listeners(state, name) {
        let Ok(frame) = frame_ref(state, widget_id) else {
            continue;
        };
        let event_name_val = create_string(state, name);
        let handlers = get_scripts_for_dispatch(state, widget_id, "OnEvent");
        let args = [frame, event_name_val];
        for_each_dispatch_script(state, &handlers, &args, |state, handler| {
            let _ = run_script_entry_reporting(state, ScriptRun::STORED, handler, &args);
            Ok(())
        })?;
    }
    Ok(())
}
// Simulator lock reason, separate from equip, item interaction and script locks.
pub const MAIL_SELECTION_LOCK: u32 = 1 << 3;

/// Release the draft and stop Open All. Each close of the mailbox does this before its event.
/// VERIFIED for Retail and Mists (clean room 121): `SECURE_TRANSFER_CANCEL` comes first. INFERRED
/// for the others; the 12340 client has no secure transfer.
pub(crate) fn cancel_mail_work(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE != ClientProfile::Wrath {
        push_event(state, "SECURE_TRANSFER_CANCEL")?;
    }
    release_letter(state)?;
    if ACTIVE == ClientProfile::WowForever {
        cancel_forever_open_all(state)?;
    }
    Ok(())
}

fn cancel_forever_open_all(state: &mut LuaState) -> LuaResult<()> {
    let was_opening = std::mem::take(&mut borrow_state_mut(state)?.player.opening_all_mail);
    if was_opening {
        super::state_backed_queries::dispatch_event_now(state, "MAIL_OPEN_ALL_CANCELED", &[])?;
    }
    Ok(())
}

pub fn release_letter(state: &mut LuaState) -> LuaResult<()> {
    let unlocks = clear_outgoing_selection(&mut *borrow_state_mut(state)?);
    for slot in unlocks {
        dispatch_lock_transition(state, slot, false)?;
    }
    Ok(())
}

// VERIFIED (R88h201, Retail 70688), INFERRED on the other clients: closing releases each
// selected item's lock by identity and clears the outgoing slots. A tab switch does neither.
fn clear_outgoing_selection(sim: &mut SimState) -> Vec<ItemSlot> {
    sim.player.send_mail_money = 0;
    sim.player.send_mail_cod = 0;
    sim.player.mail_refund_request_open = false;
    let drafts = std::mem::take(&mut sim.player.send_mail_items);
    drafts
        .iter()
        .flatten()
        .filter_map(|draft| {
            let (slot, changed) = unlock_attachment(sim, draft)?;
            changed.then_some(slot)
        })
        .collect()
}

pub fn unlock_attachment(
    sim: &mut SimState,
    draft: &MailDraftAttachment,
) -> Option<(ItemSlot, bool)> {
    let id = draft.item.owned_identity?;
    let slot = find_identity_slot(sim, id)?;
    let changed = set_lock_reason(sim, slot, id, MAIL_SELECTION_LOCK, false);
    Some((slot, changed))
}
