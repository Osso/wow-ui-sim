//! Mail verbs that mutate `SimState.player.inbox` and dispatch
//! `MAIL_INBOX_UPDATE` / `MAIL_SEND_SUCCESS` events.
//!
//! Migrates 4 entries off `GLOBAL_NIL_STUBS`:
//!
//! - `SendMail(recipient, subject, body)` — delivers outgoing mail to the
//!   recipient's inbox. Clears `send_mail_items` and `send_mail_money` /
//!   `send_mail_cod`. Fires `MAIL_SEND_SUCCESS`. For the simulator,
//!   "delivery" means the mail lands in the player's own inbox so admin
//!   flows can observe it — retail routes by account but the sim has
//!   a single account view.
//! - `DeleteMail(index)` — removes the 1-based inbox entry. Fires
//!   `MAIL_INBOX_UPDATE` when the index was valid.
//! - `ForwardMail(index, recipient, [subject])` — removes the inbox
//!   entry and re-enqueues a copy in the inbox with a new sender
//!   (the forwarder) and the supplied subject. Fires `MAIL_INBOX_UPDATE`.
//! - `CloseMail()` — ends an open mailbox interaction. The inbox list
//!   persists.
//!
//! Registered from `register_tail_globals` after `missing_surface` so the
//! Rust impls overwrite any pre-existing stub_nil entries.

use crate::c_api::container_purchase;
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::item_equip::{
    dispatch_lock_transition, ensure_identity, find_identity_slot, set_lock_reason,
};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::admin::build_mail;
use crate::lua_api::globals::real::stdlib_arguments::coerce_number;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, frame_ref};
use crate::lua_api::script_helpers::{
    ScriptRun, for_each_dispatch_script, get_event_listeners, get_scripts_for_dispatch,
    run_script_entry_reporting,
};
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::{BagItem, MailAttachment, MailDraftAttachment, PlayerState};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
use std::collections::BTreeSet;

fn push_event(state: &mut LuaState, name: &str) -> LuaResult<()> {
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

fn stack_i32(state: &mut LuaState, index: i32) -> Option<i32> {
    match stack_val(state, index) {
        Val::Num(n) => Some(n as i32),
        _ => None,
    }
}

fn opt_string(state: &mut LuaState, index: i32) -> Option<String> {
    Option::<String>::from_stack(state, index).ok().flatten()
}

fn required_string(state: &mut LuaState, index: i32) -> Option<String> {
    let value = opt_string(state, index)?;
    (!value.is_empty()).then_some(value)
}

fn inbox_index(index: i32) -> Option<usize> {
    index
        .checked_sub(1)
        .and_then(|value| usize::try_from(value).ok())
}

/// Postage per attachment, and of a letter without attachments. VERIFIED for Mists and Retail
/// (clean room request 109).
const MAIL_POSTAGE: u64 = 30;
/// `SetSendMailMoney` refuses this amount without an event. VERIFIED for Mists;
/// INFERRED for the others, and for the exact Retail limit.
const SEND_MAIL_MONEY_LIMIT: u64 = if ACTIVE.shares_retail_12_api() {
    100_000_000_000
} else {
    10_000_000_000
};
// Simulator lock reason, separate from equip, item interaction and script locks.
pub(crate) const MAIL_SELECTION_LOCK: u32 = 1 << 3;

/// `SendMail(recipient, subject, body)` — delivers a copy to the player's
/// inbox (single-account sim), attaches pending `send_mail_*` items / money,
/// then clears the pending-send slots.
fn send_mail(state: &mut LuaState) -> LuaResult<u32> {
    let (Some(recipient), Some(subject)) = (required_string(state, 1), required_string(state, 2))
    else {
        return Ok(0);
    };
    let body = opt_string(state, 3).unwrap_or_default();
    let receipt = settle_outgoing_mail(&mut *borrow_state_mut(state)?, recipient, subject, body);
    let bags = match receipt {
        Ok(bags) => bags,
        Err(refusal) => {
            publish_send_refusal(state, refusal)?;
            return Ok(0);
        }
    };
    crate::c_api::new_items::publish_bag_receipts(state, bags)?;
    push_event(state, "PLAYER_MONEY")?;
    push_event(state, "MAIL_SEND_SUCCESS")?;
    push_event(state, "MAIL_INBOX_UPDATE")?;
    Ok(0)
}

enum SendRefusal {
    MoneyWithCod,
    Unaffordable,
}

/// The client does not test the price in `SendMail` (VERIFIED for Mists and Retail). INFERRED: the
/// server refuses the letter.
fn publish_send_refusal(state: &mut LuaState, refusal: SendRefusal) -> LuaResult<()> {
    match refusal {
        SendRefusal::MoneyWithCod => publish_mail_failed(state, None),
        SendRefusal::Unaffordable => publish_server_refusal(state, None, "ERR_NOT_ENOUGH_MONEY"),
    }
}

/// VERIFIED order: Retail, Forever and PTR send `MAIL_FAILED` before the error, and Mists sends
/// it after the error. The error of the other clients is UNKNOWN, so they send none.
fn publish_server_refusal(
    state: &mut LuaState,
    item_id: Option<u32>,
    error: &str,
) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Mists {
        publish_error(state, error)?;
    }
    publish_mail_failed(state, item_id)?;
    if ACTIVE.shares_retail_12_api() {
        publish_error(state, error)?;
    }
    Ok(())
}

/// Only the server's mail result sends this event (VERIFIED for Retail, Forever, PTR and Mists).
/// `MailInfoDocumentation.lua` declares an optional item ID, and the vendor Open All
/// skips that item from then on. The Wrath handler reads no argument.
fn publish_mail_failed(state: &mut LuaState, item_id: Option<u32>) -> LuaResult<()> {
    let item_id = [item_id.map_or(Val::Nil, |id| Val::Num(f64::from(id)))];
    let payload: &[Val] = if ACTIVE == ClientProfile::Wrath {
        &[]
    } else {
        &item_id
    };
    super::state_backed_queries::dispatch_event_now(state, "MAIL_FAILED", payload)
}

fn settle_outgoing_mail(
    sim: &mut SimState,
    recipient: String,
    subject: String,
    body: String,
) -> Result<BTreeSet<i32>, SendRefusal> {
    let player = &sim.player;
    if player.send_mail_money > 0 && player.send_mail_cod > 0 {
        return Err(SendRefusal::MoneyWithCod);
    }
    let debit = send_mail_price(player);
    if player.money < debit {
        return Err(SendRefusal::Unaffordable);
    }
    let (items, bags) = take_outgoing_attachments(sim);
    let player = &mut sim.player;
    player.money -= debit;
    let money = std::mem::take(&mut player.send_mail_money);
    let id = player.next_mail_id;
    player.next_mail_id = id.saturating_add(1);
    let mut mail = build_mail(id, recipient, subject, body, money, items);
    mail.cod_amount = std::mem::take(&mut player.send_mail_cod);
    player.mail_refund_request_open = false;
    player.deliver_mail(mail);
    Ok(bags)
}

fn take_outgoing_attachments(sim: &mut SimState) -> (Vec<MailAttachment>, BTreeSet<i32>) {
    let slots = std::mem::take(&mut sim.player.send_mail_items);
    let mut bags = BTreeSet::new();
    let items = slots
        .into_iter()
        .flatten()
        .filter_map(|draft| {
            let (bag, item) = take_selected_item(sim, draft)?;
            bags.insert(bag);
            Some(item.projection())
        })
        .collect();
    (items, bags)
}

fn take_selected_item(
    sim: &mut SimState,
    mut draft: MailDraftAttachment,
) -> Option<(i32, MailDraftAttachment)> {
    let (slot, _) = unlock_attachment(sim, &draft)?;
    let ItemSlot::Bag(bag, index) = slot else {
        return None;
    };
    draft.item = sim.inventory_mut().remove_bag_item((bag, index))?;
    crate::c_api::item_upgrade_eligibility::discard_location(sim, slot);
    Some((bag, draft))
}

/// `DeleteMail(index)` — remove the 1-based inbox entry. Silent no-op on
/// out-of-range or non-numeric input.
fn delete_mail(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = stack_i32(state, 1) else {
        return Ok(0);
    };
    let removed = {
        let mut st = borrow_state_mut(state)?;
        let Some(zero_based) = index.checked_sub(1).and_then(|n| usize::try_from(n).ok()) else {
            return Ok(0);
        };
        if zero_based >= st.player.inbox.len() {
            return Ok(0);
        }
        st.player.inbox.remove(zero_based);
        st.player.refresh_pending_mail_senders();
        true
    };
    if removed {
        push_event(state, "MAIL_INBOX_UPDATE")?;
    }
    Ok(0)
}

/// `ForwardMail(index, recipient, [subject])` — re-enqueue a copy of the
/// mail with a new sender/subject, remove the original. Silent no-op when
/// index or recipient is missing.
fn forward_mail(state: &mut LuaState) -> LuaResult<u32> {
    let (Some(index), Some(recipient)) = (stack_i32(state, 1), required_string(state, 2)) else {
        return Ok(0);
    };
    let new_subject = opt_string(state, 3);
    if forward_inbox_entry(
        &mut *borrow_state_mut(state)?,
        index,
        recipient,
        new_subject,
    ) {
        push_event(state, "MAIL_INBOX_UPDATE")?;
    }
    Ok(0)
}

fn forward_inbox_entry(
    sim: &mut SimState,
    index: i32,
    recipient: String,
    subject: Option<String>,
) -> bool {
    let Some(index) = inbox_index(index) else {
        return false;
    };
    let player = &mut sim.player;
    if index >= player.inbox.len() {
        return false;
    }
    let original = player.inbox.remove(index);
    let subject = subject.unwrap_or_else(|| format!("Fwd: {}", original.subject));
    let id = player.next_mail_id;
    player.next_mail_id = id.saturating_add(1);
    player.deliver_mail(build_mail(
        id,
        recipient,
        subject,
        original.body,
        0,
        original.items,
    ));
    true
}

fn check_inbox(state: &mut LuaState) -> LuaResult<u32> {
    push_event(state, "MAIL_INBOX_UPDATE")?;
    Ok(0)
}

fn take_inbox_item(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::c_mail::execute_retrieval(state, settle_inbox_item)
}

fn settle_inbox_item(state: &mut LuaState) -> LuaResult<u32> {
    let Some((mail, attachment)) = read_claim_indices(state)? else {
        return Ok(0);
    };
    let receipt = settle_priced_attachment(&mut *borrow_state_mut(state)?, mail, attachment);
    match receipt {
        Ok((bag, price)) => publish_attachment_receipt(state, bag, price)?,
        Err(refusal) => publish_refusal(state, refusal)?,
    }
    Ok(0)
}

fn publish_refusal(state: &mut LuaState, refusal: AttachmentRefusal) -> LuaResult<()> {
    match refusal {
        AttachmentRefusal::Unavailable => Ok(()),
        AttachmentRefusal::Unaffordable => publish_unaffordable_claim(state),
        AttachmentRefusal::BagsFull { item_id } => publish_full_bag_refusal(state, item_id),
    }
}

/// The client refuses this claim itself, so it sends no `MAIL_FAILED`. VERIFIED for Mists, and
/// for the Retail `AutoLootMailItem`. INFERRED for the Retail `TakeInboxItem`, Forever and PTR:
/// there the server can also refuse a COD claim with `MAIL_FAILED`. UNKNOWN for the others.
fn publish_unaffordable_claim(state: &mut LuaState) -> LuaResult<()> {
    match ACTIVE {
        ClientProfile::Retail
        | ClientProfile::Ptr
        | ClientProfile::WowForever
        | ClientProfile::Mists => publish_error(state, "ERR_NOT_ENOUGH_MONEY"),
        ClientProfile::Wrath | ClientProfile::Era | ClientProfile::Anniversary => Ok(()),
    }
}

/// The server refuses this claim: VERIFIED for `TakeInboxItem`, INFERRED for `AutoLootMailItem`.
/// INFERRED: the argument is the item ID, and Era and Anniversary send `MAIL_FAILED`. Wrath has
/// no Open All and no documented payload, so it sends nothing.
fn publish_full_bag_refusal(state: &mut LuaState, item_id: u32) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    publish_server_refusal(state, Some(item_id), "ERR_INV_FULL")
}

// INFERRED R88h243: use the shipped error number and text for this refusal.
fn publish_error(state: &mut LuaState, text_global: &str) -> LuaResult<()> {
    super::state_backed_queries::dispatch_named_game_error(
        state,
        &format!("LE_GAME_{text_global}"),
        text_global,
    )
}

fn read_claim_indices(state: &mut LuaState) -> LuaResult<Option<(usize, usize)>> {
    let mail_index = stack_i32(state, 1).ok_or_else(|| {
        rilua::runtime_error("Usage: TakeInboxItem(messageIndex[, attachmentIndex])")
    })?;
    // VERIFIED (R88h174): nil, nonnumeric and zero select the first occupied slot.
    // The simulator stores only occupied slots; its first slot is always index 0.
    let attachment = stack_i32(state, 2).unwrap_or(0);
    if !(0..=16).contains(&attachment) {
        return Ok(None);
    }
    let attachment_index = (attachment.max(1) - 1) as usize;
    Ok(inbox_index(mail_index).map(|mail_index| (mail_index, attachment_index)))
}

fn publish_attachment_receipt(state: &mut LuaState, bag: i32, price: i64) -> LuaResult<()> {
    push_event(state, "MAIL_INBOX_UPDATE")?;
    if price > 0 {
        super::state_backed_queries::dispatch_event_now(state, "PLAYER_MONEY", &[])?;
    }
    crate::c_api::new_items::publish_bag_receipt(state, bag)
}

fn take_inbox_text_item(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::c_mail::execute_retrieval(state, |state| {
        let Some(index) = stack_i32(state, 1).and_then(inbox_index) else {
            return Ok(0);
        };
        let bag = settle_letter_copy(&mut *borrow_state_mut(state)?, index);
        if let Some(bag) = bag {
            crate::c_api::new_items::publish_bag_receipt(state, bag)?;
            super::state_backed_queries::dispatch_event_now(state, "MAIL_INBOX_UPDATE", &[])?;
        }
        Ok(0)
    })
}

/// Puts the text in a free bag slot as a Plain Letter. Full bags change nothing.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn settle_letter_copy(sim: &mut SimState, index: usize) -> Option<i32> {
    let mail = sim.player.inbox.get(index)?;
    if !mail.can_copy_text() {
        return None;
    }
    let text = super::real::interaction_dialogs::ItemText {
        item: mail.subject.clone(),
        creator: Some(mail.sender.clone()),
        pages: vec![mail.body.clone()],
        material: None,
        page: 1,
        is_full_page: false,
    };
    let bag = super::real::interaction_dialogs::receive_letter(sim, text)?;
    sim.player.inbox[index].text_copied = true;
    Some(bag)
}

/// These clients have no `ItemText` model, so the letter in the bag has no text to read.
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
pub(super) fn settle_letter_copy(sim: &mut SimState, index: usize) -> Option<i32> {
    if !sim.player.inbox.get(index)?.can_copy_text() {
        return None;
    }
    let letter = BagItem {
        item_id: crate::items::PLAIN_LETTER_ID,
        stack_count: 1,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
        owned_identity: None,
    };
    let bag = sim.inventory_mut().receive_bag_item(letter)?;
    sim.player.inbox[index].text_copied = true;
    Some(bag)
}

fn auto_loot_mail_item(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::c_mail::execute_retrieval(state, |state| {
        clear_inbox_payload_from_stack(state, true)
    })
}

fn take_inbox_money(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::c_mail::execute_retrieval(state, |state| {
        clear_inbox_payload_from_stack(state, false)
    })
}

fn clear_inbox_payload_from_stack(state: &mut LuaState, include_items: bool) -> LuaResult<u32> {
    let Some(mail_index) = stack_i32(state, 1) else {
        return Ok(0);
    };
    let Some(mail_index) = inbox_index(mail_index) else {
        return Ok(0);
    };
    let (money, bags, refusal) =
        clear_inbox_mail_payload(&mut *borrow_state_mut(state)?, mail_index, include_items);
    if money || !bags.is_empty() {
        push_event(state, "MAIL_INBOX_UPDATE")?;
    }
    if money {
        super::state_backed_queries::dispatch_event_now(state, "PLAYER_MONEY", &[])?;
    }
    crate::c_api::new_items::publish_bag_receipts(state, bags)?;
    publish_refusal(state, refusal)?;
    Ok(0)
}

/// Whether the balance changed, the bags that received items, and why the claim stopped.
fn clear_inbox_mail_payload(
    sim: &mut SimState,
    mail_index: usize,
    include_items: bool,
) -> (bool, BTreeSet<i32>, AttachmentRefusal) {
    let mut bags = BTreeSet::new();
    let Some(mail) = sim.player.inbox.get_mut(mail_index) else {
        return (false, bags, AttachmentRefusal::Unavailable);
    };
    let money = std::mem::take(&mut mail.money);
    sim.player.money += money as i64;
    let mut balance_changed = money > 0;
    if !include_items {
        return (balance_changed, bags, AttachmentRefusal::Unavailable);
    }
    let refusal = loop {
        match settle_priced_attachment(sim, mail_index, 0) {
            Ok((bag, price)) => {
                bags.insert(bag);
                balance_changed |= price > 0;
            }
            Err(refusal) => break refusal,
        }
    };
    (balance_changed, bags, refusal)
}

enum AttachmentRefusal {
    /// No such message or attachment.
    Unavailable,
    Unaffordable,
    BagsFull {
        item_id: u32,
    },
}

fn settle_priced_attachment(
    sim: &mut SimState,
    mail_index: usize,
    attachment_index: usize,
) -> Result<(i32, i64), AttachmentRefusal> {
    let mail = sim
        .player
        .inbox
        .get(mail_index)
        .ok_or(AttachmentRefusal::Unavailable)?;
    let price = i64::try_from(mail.cod_amount).map_err(|_| AttachmentRefusal::Unavailable)?;
    let attachment = mail
        .items
        .get(attachment_index)
        .ok_or(AttachmentRefusal::Unavailable)?;
    if price > 0 && sim.player.money < price {
        return Err(AttachmentRefusal::Unaffordable);
    }
    let item_id = attachment.item_id;
    let item = bag_item_from_attachment(attachment);
    let bag = sim
        .inventory_mut()
        .receive_bag_item(item)
        .ok_or(AttachmentRefusal::BagsFull { item_id })?;
    let mail = &mut sim.player.inbox[mail_index];
    mail.items.remove(attachment_index);
    mail.cod_amount = 0;
    sim.player.money -= price;
    Ok((bag, price))
}

fn bag_item_from_attachment(attachment: &MailAttachment) -> BagItem {
    if let Some(item) = &attachment.owned_item {
        return item.clone();
    }
    BagItem {
        item_id: attachment.item_id,
        stack_count: attachment.count,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
        owned_identity: None,
    }
}

fn delete_inbox_item(state: &mut LuaState) -> LuaResult<u32> {
    delete_mail(state)
}

fn return_inbox_item(state: &mut LuaState) -> LuaResult<u32> {
    delete_mail(state)
}

/// `CloseMail()` does nothing without an open mailbox. VERIFIED for Retail, Forever, PTR and
/// Mists; INFERRED for Wrath, Era and Anniversary.
/// INFERRED: the vendor `OnHide` calls `CloseMail` from the close event and gets no second event.
fn close_mail(state: &mut LuaState) -> LuaResult<u32> {
    use crate::c_api::c_player_interaction_manager::{MAIL_INTERACTION, clear_interaction_type};
    clear_interaction_type(state, MAIL_INTERACTION)?;
    Ok(0)
}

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

/// `SetSendMailMoney(amount)`: whether the letter now holds the amount. The refusal is VERIFIED
/// for Mists and Retail (clean room request 109). The event and the true result of a success are
/// VERIFIED for Mists and INFERRED for the others: the Wrath `StaticPopup.lua:839` sends the
/// letter only after a true result.
fn set_send_mail_money(state: &mut LuaState) -> LuaResult<u32> {
    let amount = match stack_val(state, 1) {
        Val::Num(amount) => amount.max(0.0) as i64,
        _ => 0,
    };
    if amount > borrow_state(state)?.player.money {
        publish_error(state, "ERR_NOT_ENOUGH_MONEY")?;
        state.push(Val::Bool(false));
        return Ok(1);
    }
    let amount = amount.unsigned_abs();
    let accepted = amount < SEND_MAIL_MONEY_LIMIT;
    if accepted {
        borrow_state_mut(state)?.player.send_mail_money = amount;
        super::state_backed_queries::dispatch_event_now(state, "SEND_MAIL_MONEY_CHANGED", &[])?;
    }
    state.push(Val::Bool(accepted));
    Ok(1)
}

fn get_send_mail_money(state: &mut LuaState) -> LuaResult<u32> {
    let money = borrow_state(state)?.player.send_mail_money as f64;
    state.push(Val::Num(money));
    Ok(1)
}

fn set_send_mail_cod(state: &mut LuaState) -> LuaResult<u32> {
    let cod = stack_i32(state, 1).unwrap_or(0).max(0) as u64;
    borrow_state_mut(state)?.player.send_mail_cod = cod;
    Ok(0)
}

fn get_send_mail_cod(state: &mut LuaState) -> LuaResult<u32> {
    let cod = borrow_state(state)?.player.send_mail_cod as f64;
    state.push(Val::Num(cod));
    Ok(1)
}

/// The attached money and the postage.
fn send_mail_price(player: &PlayerState) -> i64 {
    let attachments = player.send_mail_items.iter().flatten().count() as u64;
    let price = player.send_mail_money + MAIL_POSTAGE * attachments.max(1);
    i64::try_from(price).unwrap_or(i64::MAX)
}

fn get_send_mail_price(state: &mut LuaState) -> LuaResult<u32> {
    let price = send_mail_price(&borrow_state(state)?.player);
    state.push(Val::Num(price as f64));
    Ok(1)
}

/// `ClearSendMail()`. VERIFIED for Retail and Mists (clean room 121), INFERRED for the others:
/// the three events also follow for an empty letter. A mailbox close does not send them.
fn clear_send_mail(state: &mut LuaState) -> LuaResult<u32> {
    release_letter(state)?;
    for event in [
        "SEND_MAIL_MONEY_CHANGED",
        "SEND_MAIL_COD_CHANGED",
        "MAIL_SEND_SUCCESS",
    ] {
        push_event(state, event)?;
    }
    Ok(0)
}

fn release_letter(state: &mut LuaState) -> LuaResult<()> {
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

fn unlock_attachment(sim: &mut SimState, draft: &MailDraftAttachment) -> Option<(ItemSlot, bool)> {
    let id = draft.item.owned_identity?;
    let slot = find_identity_slot(sim, id)?;
    let changed = set_lock_reason(sim, slot, id, MAIL_SELECTION_LOCK, false);
    Some((slot, changed))
}

fn set_send_mail_showing(state: &mut LuaState) -> LuaResult<u32> {
    let showing = matches!(stack_val(state, 1), Val::Bool(true));
    borrow_state_mut(state)?.player.send_mail_showing = showing;
    Ok(0)
}

/// INFERRED: only the letter of another player can be reported. A returned letter is the own one.
fn can_complain_inbox_item(state: &mut LuaState) -> LuaResult<u32> {
    let index = stack_i32(state, 1).and_then(inbox_index);
    let can_complain = {
        let sim = borrow_state(state)?;
        let letter = index.and_then(|index| sim.player.inbox.get(index));
        letter.is_some_and(|letter| {
            letter.accepts_reply() && !letter.was_returned && letter.buyer_invoice.is_none()
        })
    };
    state.push(Val::Bool(can_complain));
    Ok(1)
}

/// `ClickSendMailItemButton(index, clearItem)`. VERIFIED for Retail and Mists (clean room 122),
/// INFERRED for the others: `clearItem` clears the slot and leaves the cursor alone. Without it,
/// an empty cursor picks the attachment up.
fn click_send_mail_item_button(state: &mut LuaState) -> LuaResult<u32> {
    let slot = stack_i32(state, 1).and_then(inbox_index);
    if matches!(stack_val(state, 2), Val::Bool(true)) {
        remove_attachment(state, slot)?;
    } else if borrow_state(state)?.cursor_item.is_none() {
        pickup_attachment(state, slot)?;
    } else {
        attach_cursor_item(state, slot)?;
    }
    Ok(0)
}

fn remove_attachment(state: &mut LuaState, slot: Option<usize>) -> LuaResult<()> {
    if empty_slot(state, slot)? {
        push_event(state, "MAIL_SEND_INFO_UPDATE")?;
    }
    Ok(())
}

/// Whether the slot had an item. The item stays in its bag slot, so this needs no free slot.
fn empty_slot(state: &mut LuaState, slot: Option<usize>) -> LuaResult<bool> {
    let released = {
        let mut sim = borrow_state_mut(state)?;
        let draft = slot
            .and_then(|slot| sim.player.send_mail_items.get_mut(slot))
            .and_then(Option::take);
        let Some(draft) = draft else {
            return Ok(false);
        };
        unlock_attachment(&mut sim, &draft)
    };
    if let Some((location, true)) = released {
        dispatch_lock_transition(state, location, false)?;
    }
    Ok(true)
}

/// `RespondMailLockSendItem(slot, keepItem)`: the answer to `MAIL_LOCK_SEND_ITEMS`. VERIFIED for
/// Retail, Mists, Forever and PTR (clean room 281), INFERRED for the others. The slot is the one
/// of the caller, not of the event; an empty or unknown slot also closes the request.
fn respond_mail_lock_send_item(state: &mut LuaState) -> LuaResult<u32> {
    let slot = coerce_number(state, stack_val(state, 1))
        .ok_or_else(|| runtime_error("Usage: RespondMailLockSendItem(slot, keepItem)"))?;
    let keep_item = !matches!(stack_val(state, 2), Val::Nil | Val::Bool(false));
    let was_open = std::mem::take(&mut borrow_state_mut(state)?.player.mail_refund_request_open);
    if !was_open {
        return Ok(0);
    }
    if !keep_item {
        empty_slot(state, inbox_index(slot as i32))?;
        push_event(state, "MAIL_SEND_INFO_UPDATE")?;
    }
    push_event(state, "MAIL_UNLOCK_SEND_ITEMS")?;
    Ok(0)
}

/// The item stays locked in its slot, so no unlock event comes.
fn pickup_attachment(state: &mut LuaState, slot: Option<usize>) -> LuaResult<()> {
    let picked = {
        let mut sim = borrow_state_mut(state)?;
        slot.and_then(|slot| sim.player.send_mail_items.get_mut(slot))
            .and_then(Option::take)
    };
    let Some(draft) = picked else {
        return Ok(());
    };
    hold_attachment(state, &draft)?;
    push_event(state, "MAIL_SEND_INFO_UPDATE")
}

/// The cursor takes over the lock of an attachment that left the letter.
fn hold_attachment(state: &mut LuaState, draft: &MailDraftAttachment) -> LuaResult<()> {
    let slot = {
        let sim = borrow_state(state)?;
        draft
            .item
            .owned_identity
            .and_then(|identity| find_identity_slot(&sim, identity))
    };
    if let Some(slot) = slot {
        crate::c_api::cursor_hold::hold(state, slot, None)?;
    }
    unlock_attachment(&mut *borrow_state_mut(state)?, draft);
    Ok(())
}

/// An open refund request refuses each new attachment. VERIFIED for Retail, Mists, Forever and PTR
/// (clean room 281), INFERRED for the others.
fn attach_cursor_item(state: &mut LuaState, slot: Option<usize>) -> LuaResult<()> {
    let Some(slot) = draft_slot(&*borrow_state(state)?, slot) else {
        return Ok(());
    };
    if borrow_state(state)?.player.mail_refund_request_open {
        return publish_error(state, "ERR_CLIENT_LOCKED_OUT");
    }
    let (needs_answer, displaced) = {
        let mut sim = borrow_state_mut(state)?;
        let Some(draft) = reserve_cursor_item(&mut sim) else {
            return Ok(());
        };
        let needs_answer = has_refund_time(&sim, &draft);
        sim.player.mail_refund_request_open = needs_answer;
        (
            needs_answer,
            sim.player.send_mail_items[slot].replace(draft),
        )
    };
    if needs_answer {
        publish_refund_request(state, slot)?;
    }
    publish_attachment_change(state, displaced)
}

fn has_refund_time(sim: &SimState, draft: &MailDraftAttachment) -> bool {
    let identity = draft.item.owned_identity;
    identity.is_some_and(|identity| container_purchase::refundable(sim, identity).is_some())
}

fn publish_refund_request(state: &mut LuaState, slot: usize) -> LuaResult<()> {
    let link = {
        let sim = borrow_state(state)?;
        let draft = sim.player.send_mail_items[slot].as_ref();
        draft.and_then(|draft| draft.projection().link(&sim))
    };
    let link = link.map_or(Val::Nil, |link| create_string(state, &link));
    let arguments = [Val::Num((slot + 1) as f64), link];
    super::state_backed_queries::dispatch_event_now(state, "MAIL_LOCK_SEND_ITEMS", &arguments)
}

/// The given slot, or the first free one.
fn draft_slot(sim: &SimState, index: Option<usize>) -> Option<usize> {
    let drafts = &sim.player.send_mail_items;
    index
        .or_else(|| drafts.iter().position(Option::is_none))
        .filter(|slot| *slot < drafts.len())
}

// The letter takes over the lock of the held item.
// INFERRED (clean room 122): it ignores a split amount and takes the whole source stack.
// INFERRED: it refuses a keystone that left the receptacle.
fn reserve_cursor_item(sim: &mut SimState) -> Option<MailDraftAttachment> {
    if sim.keystone.cursor_location.is_some() {
        return None;
    }
    let location = crate::c_api::cursor_hold::held_slot(sim)?;
    let ItemSlot::Bag(bag, slot) = location else {
        return None;
    };
    if !(1..=sim.inventory().bag_num_slots(bag)).contains(&slot) {
        return None;
    }
    let id = ensure_identity(sim, location)?;
    set_lock_reason(sim, location, id, MAIL_SELECTION_LOCK, true);
    let item = sim.bag_items.get(&(bag, slot))?.clone();
    let quality = sim
        .item_info(item.item_id)
        .map_or(1, |item| i32::from(item.quality));
    Some(MailDraftAttachment { item, quality })
}

/// VERIFIED for Retail and Mists (clean room 121 and 260), INFERRED for the others: an update, the
/// cursor clear, the old attachment on the cursor, an update. No lock changes.
fn publish_attachment_change(
    state: &mut LuaState,
    displaced: Option<MailDraftAttachment>,
) -> LuaResult<()> {
    push_event(state, "MAIL_SEND_INFO_UPDATE")?;
    super::real::cursor_model::clear_and_announce(state)?;
    if let Some(draft) = displaced {
        hold_attachment(state, &draft)?;
    }
    push_event(state, "MAIL_SEND_INFO_UPDATE")
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_inbox_verbs(lua)?;
    register_send_mail_verbs(lua)?;
    Ok(())
}

fn register_inbox_verbs(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "SendMail", send_mail)?;
    LuaApiMut::register_function(lua, "DeleteMail", delete_mail)?;
    LuaApiMut::register_function(lua, "ForwardMail", forward_mail)?;
    LuaApiMut::register_function(lua, "CheckInbox", check_inbox)?;
    LuaApiMut::register_function(lua, "TakeInboxItem", take_inbox_item)?;
    LuaApiMut::register_function(lua, "TakeInboxTextItem", take_inbox_text_item)?;
    LuaApiMut::register_function(lua, "TakeInboxMoney", take_inbox_money)?;
    LuaApiMut::register_function(lua, "AutoLootMailItem", auto_loot_mail_item)?;
    LuaApiMut::register_function(lua, "DeleteInboxItem", delete_inbox_item)?;
    LuaApiMut::register_function(lua, "ReturnInboxItem", return_inbox_item)?;
    LuaApiMut::register_function(lua, "CloseMail", close_mail)?;
    LuaApiMut::register_function(lua, "CanComplainInboxItem", can_complain_inbox_item)?;
    Ok(())
}

fn register_send_mail_verbs(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "ClearSendMail", clear_send_mail)?;
    LuaApiMut::register_function(lua, "SetSendMailMoney", set_send_mail_money)?;
    LuaApiMut::register_function(lua, "GetSendMailMoney", get_send_mail_money)?;
    LuaApiMut::register_function(lua, "SetSendMailCOD", set_send_mail_cod)?;
    LuaApiMut::register_function(lua, "GetSendMailCOD", get_send_mail_cod)?;
    LuaApiMut::register_function(lua, "GetSendMailPrice", get_send_mail_price)?;
    LuaApiMut::register_function(lua, "SetSendMailShowing", set_send_mail_showing)?;
    LuaApiMut::register_function(lua, "ClickSendMailItemButton", click_send_mail_item_button)?;
    LuaApiMut::register_function(lua, "RespondMailLockSendItem", respond_mail_lock_send_item)?;
    Ok(())
}
