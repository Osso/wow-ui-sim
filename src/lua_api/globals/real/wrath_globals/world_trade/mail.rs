//! Wrath inbox globals over the mail model. Their return shapes differ from the later clients.
//!
//! Consumer: Wrath `MailFrame.lua`.

use super::super::flag;
use crate::items::{ItemInfo, PLAIN_LETTER_ID};
use crate::lua_api::globals::real::texture_result::{file_path, texture_value};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::MailMessage;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_inventory::BagItem;

/// The zero-based inbox row of the 1-based index in the first argument.
fn row_argument(state: &mut LuaState) -> LuaResult<Option<usize>> {
    let index = Option::<i64>::from_stack(state, 1)?.unwrap_or(0);
    Ok(usize::try_from(index - 1).ok())
}

fn mail_argument(state: &mut LuaState) -> LuaResult<Option<MailMessage>> {
    let row = row_argument(state)?;
    let sim = borrow_state(state)?;
    Ok(row.and_then(|row| sim.player.inbox.get(row).cloned()))
}

fn item(state: &LuaState, item_id: u32) -> Option<&'static ItemInfo> {
    borrow_state(state).ok()?.item_info(item_id)
}

fn icon(state: &mut LuaState, item_id: u32) -> Val {
    match item(state, item_id) {
        Some(item) => texture_value(state, item.icon_file_data_id),
        None => Val::Nil,
    }
}

/// The letter button shows while the text is takeable and not yet created. A mail
/// without money, items or text to take is deleted when it closes.
fn text_created(mail: &MailMessage) -> bool {
    mail.text_copied || mail.body.is_empty()
}

/// packageIcon, stationeryIcon, sender, subject, money, CODAmount, daysLeft,
/// itemCount, wasRead, wasReturned, textCreated, canReply, isGM, firstItemQuantity.
pub(super) fn get_inbox_header_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(mail) = mail_argument(state)? else {
        return Ok(0);
    };
    let package = mail
        .items
        .first()
        .map_or(Val::Nil, |first| icon(state, first.item_id));
    state.push(package);
    let stationery_icon = mail
        .letter_stationery()
        .map_or(Val::Nil, |row| icon(state, row.item_id));
    state.push(stationery_icon);
    for text in [&mail.sender, &mail.subject] {
        let text = create_string(state, text);
        state.push(text);
    }
    state.push(Val::Num(mail.money as f64));
    state.push(Val::Num(mail.cod_amount as f64));
    state.push(Val::Num(f64::from(mail.days_left)));
    push_header_flags(state, &mail);
    Ok(14)
}

fn push_header_flags(state: &mut LuaState, mail: &MailMessage) {
    let count = mail.items.len();
    state.push(if count == 0 {
        Val::Nil
    } else {
        Val::Num(count as f64)
    });
    for value in [
        mail.was_read,
        mail.was_returned,
        text_created(mail),
        mail.can_reply,
        mail.is_gm(),
    ] {
        state.push(flag(value));
    }
    let first = mail.items.first();
    state.push(first.map_or(Val::Nil, |item| Val::Num(f64::from(item.count))));
}

/// name, texture, count, quality, canUse.
pub(super) fn get_inbox_item(state: &mut LuaState) -> LuaResult<u32> {
    let slot = Option::<i64>::from_stack(state, 2)?.unwrap_or(0);
    let attachment = mail_argument(state)?.and_then(|mail| {
        let slot = usize::try_from(slot - 1).ok()?;
        mail.items.get(slot).cloned()
    });
    let Some((attachment, info)) = attachment.and_then(|a| item(state, a.item_id).map(|i| (a, i)))
    else {
        return Ok(0);
    };
    let name = create_string(state, info.name);
    state.push(name);
    let icon = icon(state, attachment.item_id);
    state.push(icon);
    state.push(Val::Num(f64::from(attachment.count)));
    state.push(Val::Num(f64::from(info.quality)));
    state.push(flag(true));
    Ok(5)
}

/// The name of the background: `MailFrame.lua:465` puts `Interface\Stationery\` before it
/// and the number of the side after it.
fn background_name(mail: &MailMessage) -> Option<String> {
    let [left, _] = mail.letter_stationery()?.images;
    let path = file_path(left)?;
    let (_, file) = path.rsplit_once('\\')?;
    file.strip_suffix('1').map(str::to_string)
}

/// bodyText, stationery texture, isTakeable, isInvoice. Reading marks the mail read.
pub(super) fn get_inbox_text(state: &mut LuaState) -> LuaResult<u32> {
    let row = row_argument(state)?;
    let mail = {
        let mut sim = borrow_state_mut(state)?;
        row.and_then(|row| mark_read(&mut sim, row))
    };
    let Some(mail) = mail else {
        return Ok(0);
    };
    let body = create_string(state, &mail.body);
    state.push(body);
    let art = background_name(&mail).map_or(Val::Nil, |name| create_string(state, &name));
    state.push(art);
    state.push(flag(mail.can_copy_text()));
    state.push(flag(mail.buyer_invoice.is_some()));
    Ok(4)
}

fn mark_read(sim: &mut SimState, row: usize) -> Option<MailMessage> {
    let mail = sim.player.inbox.get_mut(row)?;
    let newly_read = !std::mem::replace(&mut mail.was_read, true);
    let snapshot = mail.clone();
    if newly_read {
        sim.player.refresh_pending_mail_senders();
    }
    Some(snapshot)
}

/// Puts the text in a free bag slot as a Plain Letter. Full bags change nothing.
pub(super) fn take_inbox_text_item(state: &mut LuaState) -> LuaResult<u32> {
    let row = row_argument(state)?;
    let bag = {
        let mut sim = borrow_state_mut(state)?;
        row.and_then(|row| copy_text(&mut sim, row))
    };
    if let Some(bag) = bag {
        crate::c_api::new_items::publish_bag_receipt(state, bag)?;
        dispatch_event_now(state, "MAIL_INBOX_UPDATE", &[])?;
    }
    Ok(0)
}

fn copy_text(sim: &mut SimState, row: usize) -> Option<i32> {
    if !sim.player.inbox.get(row)?.can_copy_text() {
        return None;
    }
    let letter = BagItem {
        item_id: PLAIN_LETTER_ID,
        stack_count: 1,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
        owned_identity: None,
    };
    let bag = sim.inventory_mut().receive_bag_item(letter)?;
    sim.player.inbox.get_mut(row)?.text_copied = true;
    Some(bag)
}
