//! Mail-state probe globals backed by `SimState.player.inbox`.
//!
//! Currently exposes:
//! - `HasNewMail()` / `C_Mail.HasNewMail()` — true when any inbox message is
//!   still unread.

use crate::client_profile::ACTIVE;
use crate::lua_api::globals::real::stdlib_arguments::coerce_number;
use crate::lua_api::globals::real::texture_result::texture_value;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_string_static, create_table,
};
use crate::lua_api::state_types::{BuyerInvoice, MailAttachment, MailMessage};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

fn get_num_stationeries(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.player.stationery_catalog.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_stationery_info(state: &mut LuaState) -> LuaResult<u32> {
    let raw_index = i64::from_stack(state, 1)?;
    let index = usize::try_from(raw_index)
        .ok()
        .and_then(|index| index.checked_sub(1));
    let entry = {
        let model = borrow_state(state)?;
        index.and_then(|index| model.player.stationery_catalog.get(index).cloned())
    };
    let Some(entry) = entry else { return Ok(0) };
    let name = create_string(state, &entry.name);
    state.push(name);
    let texture = match entry.texture {
        crate::lua_api::state_types::MailStationeryTexture::Path(path) => {
            create_string(state, &path)
        }
        crate::lua_api::state_types::MailStationeryTexture::FileId(id) => Val::Num(id),
    };
    state.push(texture);
    state.push(entry.cost.map(Val::Num).unwrap_or(Val::Nil));
    Ok(3)
}

fn select_stationery(state: &mut LuaState) -> LuaResult<u32> {
    let raw_index = i64::from_stack(state, 1)?;
    let index = usize::try_from(raw_index)
        .ok()
        .and_then(|index| index.checked_sub(1));
    let mut model = borrow_state_mut(state)?;
    model.player.selected_stationery =
        index.filter(|index| *index < model.player.stationery_catalog.len());
    Ok(0)
}

fn get_selected_stationery_texture(state: &mut LuaState) -> LuaResult<u32> {
    let texture = {
        let model = borrow_state(state)?;
        model
            .player
            .selected_stationery
            .and_then(|index| model.player.stationery_catalog.get(index))
            .map(|entry| entry.texture.clone())
    };
    let value = match texture {
        Some(crate::lua_api::state_types::MailStationeryTexture::Path(path)) => {
            create_string(state, &path)
        }
        Some(crate::lua_api::state_types::MailStationeryTexture::FileId(id)) => Val::Num(id),
        None => Val::Nil,
    };
    state.push(value);
    Ok(1)
}

fn has_new_mail(state: &mut LuaState) -> LuaResult<u32> {
    let unread = borrow_state(state)?
        .player
        .inbox
        .iter()
        .any(|mail| !mail.was_read);
    state.push(Val::Bool(unread));
    Ok(1)
}

// VERIFIED R88h171: the native getter projects three sender slots in their
// existing order, rather than deriving a new list from the inbox on demand.
fn latest_three_senders(state: &mut LuaState) -> LuaResult<u32> {
    let senders = borrow_state(state)?.player.pending_mail_senders.clone();
    let mut count = 0;
    for sender in senders.into_iter().flatten() {
        let value = create_string(state, &sender);
        state.push(value);
        count += 1;
    }
    Ok(count)
}

fn register_unread_senders(lua: &mut rilua::Lua) -> crate::Result<()> {
    use crate::client_profile::ACTIVE;
    if ACTIVE.shares_retail_12_api() {
        LuaApiMut::register_function(lua, "GetLatestThreeSenders", latest_three_senders)?;
    }
    Ok(())
}

fn mailbox_index(raw_index: f64) -> Option<usize> {
    let index = raw_index as i32;
    index
        .checked_sub(1)
        .and_then(|value| usize::try_from(value).ok())
}

fn inbox_entry(
    state: &LuaState,
    raw_index: f64,
) -> Option<crate::lua_api::state_types::MailMessage> {
    let index = mailbox_index(raw_index)?;
    borrow_state(state).ok()?.player.inbox.get(index).cloned()
}

fn attachment_at(
    state: &LuaState,
    mail_index: f64,
    attachment_index: f64,
) -> Option<crate::lua_api::state_types::MailAttachment> {
    let attachment_index = mailbox_index(attachment_index)?;
    inbox_entry(state, mail_index)?
        .items
        .get(attachment_index)
        .cloned()
}

fn send_mail_attachment_at(
    state: &LuaState,
    raw_index: f64,
) -> Option<crate::lua_api::state_types::MailAttachment> {
    let index = mailbox_index(raw_index)?;
    borrow_state(state)
        .ok()?
        .player
        .send_mail_items
        .get(index)?
        .as_ref()
        .map(|draft| draft.projection())
}

fn icon_for_item(state: &mut LuaState, item_id: u32) -> Val {
    let icon = borrow_state(state)
        .ok()
        .and_then(|sim| sim.item_icon(item_id));
    texture_value(state, icon.unwrap_or(134400))
}

fn push_mail_attachment(
    state: &mut LuaState,
    attachment: crate::lua_api::state_types::MailAttachment,
) -> LuaResult<u32> {
    let item = borrow_state(state)?.item_info(attachment.item_id);
    let name = item.map(|row| row.name).unwrap_or("Unknown");
    let name = create_string_static(state, name);
    state.push(name);
    state.push(Val::Num(attachment.item_id as f64));
    let icon = icon_for_item(state, attachment.item_id);
    state.push(icon);
    state.push(Val::Num(attachment.count as f64));
    state.push(Val::Num(
        item.map(|row| row.quality as f64)
            .unwrap_or(attachment.quality as f64),
    ));
    Ok(5)
}

fn get_inbox_num_items(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.player.inbox.len() as f64;
    state.push(Val::Num(count));
    state.push(Val::Num(count));
    Ok(2)
}

fn get_inbox_header_info(state: &mut LuaState) -> LuaResult<u32> {
    let raw_index = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0);
    let Some(mail) = inbox_entry(state, raw_index) else {
        return push_empty_inbox_header(state);
    };
    push_inbox_header(state, &mail);
    push_inbox_attachment_preview(state, mail.items.first());
    Ok(15)
}

/// Answer 447: an index without a mail gives 15 values too.
fn push_empty_inbox_header(state: &mut LuaState) -> LuaResult<u32> {
    let values = [Val::Nil; 4]
        .into_iter()
        .chain([Val::Num(0.0); 3])
        .chain([Val::Nil; 8]);
    for value in values {
        state.push(value);
    }
    Ok(15)
}

/// The number of the first attachment and its link. The Classic `MailFrame.lua:174`
/// names the last value `firstItemID`: INFERRED, an item ID there.
fn push_inbox_attachment_preview(state: &mut LuaState, first: Option<&MailAttachment>) {
    let quantity = first.map_or(Val::Nil, |item| Val::Num(f64::from(item.count)));
    state.push(quantity);
    if !ACTIVE.shares_retail_12_api() {
        state.push(first.map_or(Val::Nil, |item| Val::Num(f64::from(item.item_id))));
        return;
    }
    let link = first.and_then(|item| {
        let sim = borrow_state(state).ok()?;
        item.link(&sim)
    });
    let value = link.map_or(Val::Nil, |link| create_string(state, &link));
    state.push(value);
}

fn push_inbox_header(state: &mut LuaState, mail: &MailMessage) {
    let package_icon = mail
        .package_item()
        .map_or(Val::Nil, |item_id| icon_for_item(state, item_id));
    state.push(package_icon);
    let stationery_icon = mail
        .letter_stationery()
        .map_or(Val::Nil, |row| icon_for_item(state, row.item_id));
    state.push(stationery_icon);
    let sender = create_string(state, &mail.sender);
    let subject = create_string(state, &mail.subject);
    state.push(sender);
    state.push(subject);
    state.push(Val::Num(mail.money as f64));
    state.push(Val::Num(mail.cod_amount as f64));
    state.push(Val::Num(mail.days_left as f64));
    // R88h198: native empty mail has an explicit nil count at position 8. INFERRED for the
    // Classic clients: their `MailFrame.lua:384` tests `not itemCount`.
    let item_count = if mail.items.is_empty() {
        Val::Nil
    } else {
        Val::Num(mail.items.len() as f64)
    };
    state.push(item_count);
    state.push(Val::Bool(mail.was_read));
    state.push(Val::Bool(mail.was_returned));
    state.push(Val::Bool(mail.text_copied));
    state.push(Val::Bool(mail.accepts_reply()));
    state.push(Val::Bool(mail.is_gm()));
}

fn get_inbox_item(state: &mut LuaState) -> LuaResult<u32> {
    let mail_index = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0);
    let attachment_index = Option::<f64>::from_stack(state, 2)?.unwrap_or(0.0);
    let Some(attachment) = attachment_at(state, mail_index, attachment_index) else {
        return Ok(0);
    };
    push_mail_attachment(state, attachment)?;
    state.push(Val::Bool(true));
    state.push(Val::Bool(false));
    Ok(7)
}

fn get_inbox_item_link(state: &mut LuaState) -> LuaResult<u32> {
    let mail_index = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0);
    let attachment_index = Option::<f64>::from_stack(state, 2)?.unwrap_or(0.0);
    let Some(attachment) = attachment_at(state, mail_index, attachment_index) else {
        return Ok(0);
    };
    let link = attachment.link(&*borrow_state(state)?);
    match link {
        Some(link) => {
            let link = create_string(state, &link);
            state.push(link);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn read_inbox_body(state: &LuaState, raw_index: f64) -> Option<MailMessage> {
    let index = mailbox_index(raw_index)?;
    let mut sim = borrow_state_mut(state).ok()?;
    let mail = sim.player.inbox.get_mut(index)?;
    let newly_read = !std::mem::replace(&mut mail.was_read, true);
    let snapshot = mail.clone();
    if newly_read {
        sim.player.refresh_pending_mail_senders();
    }
    Some(snapshot)
}

/// `stationeryID1` and `stationeryID2` of `MailFrame.lua`: the left and the right background.
fn push_stationery_images(state: &mut LuaState, mail: &MailMessage) {
    let row = mail.letter_stationery();
    for side in 0..2 {
        state.push(row.map_or(Val::Nil, |row| Val::Num(f64::from(row.images[side]))));
    }
}

fn get_inbox_text(state: &mut LuaState) -> LuaResult<u32> {
    let raw_index = coerce_number(state, stack_val(state, 1))
        .ok_or_else(|| plain_usage_error(state, "Usage: GetInboxText(index)"))?;
    let Some(mail) = read_inbox_body(state, raw_index) else {
        return Ok(0);
    };
    let body = create_string(state, &mail.body);
    state.push(body);
    push_stationery_images(state, &mail);
    state.push(Val::Bool(mail.can_copy_text()));
    state.push(Val::Bool(mail.buyer_invoice.is_some()));
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let is_crafting_order = mail.crafting_order.is_some();
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    let is_crafting_order = false;
    state.push(Val::Bool(is_crafting_order));
    Ok(6)
}

fn get_inbox_invoice_info(state: &mut LuaState) -> LuaResult<u32> {
    if !ACTIVE.uses_retail_model() {
        return Ok(0);
    }
    let index = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0);
    let Some(invoice) = inbox_entry(state, index).and_then(|mail| mail.buyer_invoice) else {
        // VERIFIED R88h231: the rejected row returns three nils and four zeros.
        for value in [Val::Nil; 3].into_iter().chain([Val::Num(0.0); 4]) {
            state.push(value);
        }
        return Ok(7);
    };
    push_buyer_invoice(state, invoice);
    Ok(12)
}

fn push_buyer_invoice(state: &mut LuaState, invoice: BuyerInvoice) {
    let item_name = borrow_state(state)
        .ok()
        .and_then(|sim| sim.item_info(invoice.item_id))
        .map_or("Unknown", |item| item.name);
    let kind = create_string_static(state, "buyer");
    let name = create_string_static(state, item_name);
    state.push(kind);
    state.push(name);
    state.push(Val::Nil);
    // The reader uses bid (#4) for Amount Paid and count (#11) for stack size.
    for number in [invoice.paid, 0, 0, 0, 0, 0, 0, i64::from(invoice.count)] {
        state.push(Val::Num(number as f64));
    }
    state.push(Val::Bool(false));
}

fn has_inbox_item(state: &mut LuaState) -> LuaResult<u32> {
    let mail_index = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0);
    let attachment_index = Option::<f64>::from_stack(state, 2)?.unwrap_or(0.0);
    state.push(Val::Bool(
        attachment_at(state, mail_index, attachment_index).is_some(),
    ));
    Ok(1)
}

fn has_send_mail_item(state: &mut LuaState) -> LuaResult<u32> {
    let raw_index = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0);
    state.push(Val::Bool(
        send_mail_attachment_at(state, raw_index).is_some(),
    ));
    Ok(1)
}

fn get_send_mail_item(state: &mut LuaState) -> LuaResult<u32> {
    let raw_index = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0);
    let attachment = send_mail_attachment_at(state, raw_index);
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        return push_wrath_send_mail_item(state, attachment);
    }
    match attachment {
        Some(attachment) => push_mail_attachment(state, attachment),
        None => Ok(0),
    }
}

fn push_wrath_send_mail_item(
    state: &mut LuaState,
    attachment: Option<crate::lua_api::state_types::MailAttachment>,
) -> LuaResult<u32> {
    let Some(attachment) = attachment else {
        // Scenario default: the native empty-slot tuple is not established.
        state.push(Val::Nil);
        state.push(Val::Nil);
        state.push(Val::Num(0.0));
        return Ok(3);
    };
    let item = borrow_state(state)?.item_info(attachment.item_id);
    let name = create_string_static(state, item.map(|row| row.name).unwrap_or("Unknown"));
    state.push(name);
    let icon = icon_for_item(state, attachment.item_id);
    state.push(icon);
    state.push(Val::Num(attachment.count as f64));
    state.push(Val::Num(
        item.map(|row| row.quality as f64)
            .unwrap_or(attachment.quality as f64),
    ));
    Ok(4)
}

fn get_send_mail_item_link(state: &mut LuaState) -> LuaResult<u32> {
    let raw_index = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0);
    let Some(attachment) = send_mail_attachment_at(state, raw_index) else {
        return Ok(0);
    };
    let link = attachment.link(&*borrow_state(state)?);
    match link {
        Some(link) => {
            let link = create_string(state, &link);
            state.push(link);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn inbox_item_can_delete(state: &mut LuaState) -> LuaResult<u32> {
    let raw_index = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0);
    let deletable = inbox_entry(state, raw_index)
        .map(|mail| mail.money == 0 && mail.items.is_empty())
        .unwrap_or(false);
    state.push(Val::Bool(deletable));
    Ok(1)
}

fn can_check_inbox(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    state.push(Val::Num(0.0));
    Ok(2)
}

fn has_inbox_money(state: &mut LuaState) -> LuaResult<u32> {
    let raw_index = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0);
    let has_money = inbox_entry(state, raw_index)
        .map(|mail| mail.money > 0)
        .unwrap_or(false);
    state.push(Val::Bool(has_money));
    Ok(1)
}

fn get_num_items(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.player.inbox.len() as f64;
    state.push(Val::Num(count));
    Ok(1)
}

fn set_opening_all(state: &mut LuaState) -> LuaResult<u32> {
    let opening = matches!(crate::lua_bridge::stack_val(state, 1), Val::Bool(true));
    borrow_state_mut(state)?.player.opening_all_mail = opening;
    Ok(0)
}

fn ensure_c_mail_table(state: &mut LuaState) -> GcRef<Table> {
    let key = state.gc.intern_string_static(b"C_Mail");
    let global = state.global;
    let existing = state
        .gc
        .tables
        .get(global)
        .map(|t| t.get_str(key, &state.gc.string_arena));
    if let Some(Val::Table(r)) = existing {
        return r;
    }
    let new_val = create_table(state);
    let Val::Table(new_ref) = new_val else {
        unreachable!("create_table must return a table");
    };
    if let Some(global_table) = state.gc.tables.get_mut(global) {
        let _ = global_table.raw_set(Val::Str(key), new_val, &state.gc.string_arena);
    }
    state.gc.barrier_back(global);
    new_ref
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        LuaApiMut::register_function(lua, "GetNumStationeries", get_num_stationeries)?;
        LuaApiMut::register_function(lua, "GetStationeryInfo", get_stationery_info)?;
        LuaApiMut::register_function(lua, "SelectStationery", select_stationery)?;
        LuaApiMut::register_function(
            lua,
            "GetSelectedStationeryTexture",
            get_selected_stationery_texture,
        )?;
    }
    register_unread_senders(lua)?;
    LuaApiMut::register_function(lua, "HasNewMail", has_new_mail)?;
    LuaApiMut::register_function(lua, "GetInboxNumItems", get_inbox_num_items)?;
    LuaApiMut::register_function(lua, "GetInboxHeaderInfo", get_inbox_header_info)?;
    LuaApiMut::register_function(lua, "GetInboxItem", get_inbox_item)?;
    LuaApiMut::register_function(lua, "GetInboxItemLink", get_inbox_item_link)?;
    LuaApiMut::register_function(lua, "GetInboxText", get_inbox_text)?;
    LuaApiMut::register_function(lua, "GetInboxInvoiceInfo", get_inbox_invoice_info)?;
    LuaApiMut::register_function(lua, "HasInboxItem", has_inbox_item)?;
    LuaApiMut::register_function(lua, "HasSendMailItem", has_send_mail_item)?;
    LuaApiMut::register_function(lua, "GetSendMailItem", get_send_mail_item)?;
    LuaApiMut::register_function(lua, "GetSendMailItemLink", get_send_mail_item_link)?;
    LuaApiMut::register_function(lua, "InboxItemCanDelete", inbox_item_can_delete)?;
    register_mail_namespace(lua.state_mut())?;
    Ok(())
}

fn register_mail_namespace(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_c_mail_table(state);
    table_set_rust_fn_static(state, table_ref, "HasNewMail", has_new_mail)?;
    table_set_rust_fn_static(state, table_ref, "CanCheckInbox", can_check_inbox)?;
    table_set_rust_fn_static(state, table_ref, "HasInboxMoney", has_inbox_money)?;
    table_set_rust_fn_static(state, table_ref, "GetNumItems", get_num_items)?;
    table_set_rust_fn_static(state, table_ref, "SetOpeningAll", set_opening_all)?;
    Ok(())
}
