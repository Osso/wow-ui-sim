//! Shared guild-tabard and bank storage globals.

use crate::c_api::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::texture_result::{push_texture, stored_path};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val};
use sim_inventory::BagItem;

const MAX_BANK_BAG_SLOTS: i32 = 7;

pub fn register_guild_tabard_files(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetGuildTabardFiles", get_guild_tabard_files)?;
    // The 12340 `Blizzard_GuildBankUI` calls the same six textures by this name.
    if ACTIVE == ClientProfile::Wrath {
        LuaApiMut::register_function(lua, "GetGuildTabardFileNames", get_guild_tabard_files)?;
    }
    Ok(())
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_bank_globals(lua)?;
    register_guild_bank_globals(lua)?;
    register_c_guild_bank(lua.state_mut())?;
    Ok(())
}

fn register_bank_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    // The classic clients register theirs in `real::classic_bank`.
    if crate::lua_api::state::classic_bag_layout::layout().is_some() {
        return Ok(());
    }
    LuaApiMut::register_function(lua, "GetNumBankSlots", get_num_bank_slots)?;
    LuaApiMut::register_function(lua, "GetBankSlotCost", get_bank_slot_cost)?;
    LuaApiMut::register_function(lua, "PurchaseSlot", purchase_slot)?;
    LuaApiMut::register_function(
        lua,
        "BankButtonIDToInvSlotID",
        bank_button_id_to_inv_slot_id,
    )?;
    Ok(())
}

/// Legacy guild-bank globals of the Retail, Forever, Wrath and Mists
/// `Blizzard_GuildBankUI`. Every name in `GUILD_BANK_GLOBALS` is a `_G` row in
/// `data/secure-publication/retail-12-1-5-70688.csv`. The pinned
/// `Blizzard_APIDocumentationGenerated` trees document none of them.
pub fn register_guild_bank_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_guild_bank_action_globals(lua)?;
    for (name, function) in GUILD_BANK_GLOBALS {
        LuaApiMut::register_function(lua, name, *function)?;
    }
    crate::lua_api::globals::real::guild_bank_logs::register_all(lua)?;
    Ok(())
}

fn register_guild_bank_action_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(
        lua,
        "AutoStoreGuildBankItem",
        crate::lua_api::globals::real::guild_bank_withdrawal::auto_store_guild_bank_item,
    )?;
    LuaApiMut::register_function(
        lua,
        "SplitGuildBankItem",
        crate::lua_api::globals::real::guild_bank_withdrawal::split_guild_bank_item,
    )?;
    #[cfg(feature = "retail-12-1-5")]
    register_retail_guild_bank_globals(lua)?;
    LuaApiMut::register_function(lua, "BuyGuildBankTab", buy_guild_bank_tab)?;
    LuaApiMut::register_function(lua, "SetGuildBankTabInfo", set_guild_bank_tab_info)?;
    Ok(())
}

const GUILD_BANK_GLOBALS: &[(&str, RustFn)] = &[
    ("GetCurrentGuildBankTab", get_current_guild_bank_tab),
    ("SetCurrentGuildBankTab", set_current_guild_bank_tab),
    ("GetNumGuildBankTabs", get_num_guild_bank_tabs),
    ("GetGuildBankTabInfo", get_guild_bank_tab_info),
    ("GetGuildBankTabCost", get_guild_bank_tab_cost),
    ("GetGuildBankText", get_guild_bank_text),
    ("SetGuildBankText", set_guild_bank_text),
    ("QueryGuildBankTab", query_guild_bank_tab),
    ("GetGuildBankItemInfo", get_guild_bank_item_info),
    ("GetGuildBankItemLink", get_guild_bank_item_link),
    ("PickupGuildBankItem", pickup_guild_bank_item),
    ("GetGuildBankMoney", get_guild_bank_money),
    ("GetGuildBankWithdrawMoney", get_guild_bank_withdraw_money),
    (
        "GetGuildBankWithdrawGoldLimit",
        get_guild_bank_withdraw_gold_limit,
    ),
    ("CanGuildBankRepair", can_guild_bank_repair),
    ("CanEditGuildTabInfo", can_edit_guild_tab_info),
    (
        "SetGuildBankWithdrawGoldLimit",
        set_guild_bank_withdraw_gold_limit,
    ),
    ("DepositGuildBankMoney", deposit_guild_bank_money),
    ("WithdrawGuildBankMoney", withdraw_guild_bank_money),
    ("PickupGuildBankMoney", pickup_guild_bank_money),
    ("CanWithdrawGuildBankMoney", can_withdraw_guild_bank_money),
    ("CanEditGuildBankTabInfo", can_edit_guild_bank_tab_info),
];

#[cfg(feature = "retail-12-1-5")]
fn register_retail_guild_bank_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_guild_bank_permission_globals(lua)?;
    crate::c_api::guild_bank_capability::register(lua.state_mut())
}

/// Gold limit of the selected rank, for the guild control window of Era and
/// Anniversary (`Classic/FriendsFrame.lua:2546,2683,2685`).
#[cfg(vanilla_client_api)]
pub fn register_guild_bank_gold_limit_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(
        lua,
        "GetGuildBankWithdrawGoldLimit",
        get_guild_bank_withdraw_gold_limit,
    )?;
    LuaApiMut::register_function(
        lua,
        "SetGuildBankWithdrawGoldLimit",
        set_guild_bank_withdraw_gold_limit,
    )
}

/// Tab permissions of the selected rank, for the guild control panels
/// (`Blizzard_GuildControlUI.lua:97,105,160` and, on Classic,
/// `FriendsFrame.lua:2576,2794,2798`). Wrath has its own getter in
/// `real::wrath_guild_bank`.
#[cfg(any(feature = "retail-12-1-5", classic_client_api))]
pub fn register_guild_bank_permission_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(
        lua,
        "GetGuildBankTabPermissions",
        guild_bank_tab_permissions,
    )?;
    LuaApiMut::register_function(
        lua,
        "SetGuildBankTabPermissions",
        set_guild_bank_tab_permissions,
    )?;
    LuaApiMut::register_function(
        lua,
        "SetGuildBankTabItemWithdraw",
        set_guild_bank_tab_item_withdraw,
    )
}

// INFERRED from GuildControlUI.lua:141–151 and BankTabPermissionTemplate ids 1/2.
#[cfg(any(feature = "retail-12-1-5", classic_client_api))]
fn set_guild_bank_tab_permissions(state: &mut LuaState) -> LuaResult<u32> {
    let tab = u32::from_stack(state, 1)?;
    let permission = u32::from_stack(state, 2)?;
    let enabled = bool::from_stack(state, 3)?;
    if !(1..=3).contains(&permission) {
        return Err(rilua::runtime_error("invalid guild bank permission index"));
    }
    let mask = 1 << (permission - 1);
    edit_guild_tab_permission(state, tab, |row, index| {
        let rights = &mut row.tab_rights[index];
        if enabled {
            *rights |= mask;
        } else {
            *rights &= !mask;
        }
    })
}

#[cfg(any(feature = "retail-12-1-5", classic_client_api))]
fn set_guild_bank_tab_item_withdraw(state: &mut LuaState) -> LuaResult<u32> {
    let tab = u32::from_stack(state, 1)?;
    let stacks = match crate::lua_bridge::stack_val(state, 2) {
        Val::Str(_) => String::from_stack(state, 2)?
            .parse::<i32>()
            .map_err(|_| rilua::runtime_error("invalid guild bank withdrawal count"))?,
        _ => i32::from_stack(state, 2)?,
    };
    if stacks < 0 {
        return Err(rilua::runtime_error("negative guild bank withdrawal count"));
    }
    edit_guild_tab_permission(state, tab, |row, index| {
        row.tab_stacks_per_day[index] = stacks
    })
}

#[cfg(any(feature = "retail-12-1-5", classic_client_api))]
fn selected_rank_offset(selected_rank: i32) -> LuaResult<usize> {
    let offset = selected_rank.checked_sub(1);
    offset
        .and_then(|offset| usize::try_from(offset).ok())
        .ok_or_else(|| rilua::runtime_error("no selected guild bank rank"))
}

#[cfg(any(feature = "retail-12-1-5", classic_client_api))]
fn edit_guild_tab_permission(
    state: &mut LuaState,
    tab: u32,
    edit: impl FnOnce(&mut crate::lua_api::state::GuildBankRankPermissions, usize),
) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let world = &mut sim.world;
    let rank = selected_rank_offset(world.guild_selected_rank)?;
    let mut row = world
        .guild_bank_rank_permissions
        .get(&rank)
        .cloned()
        .unwrap_or_default();
    let Some(index) = tab
        .checked_sub(1)
        .filter(|index| (*index as usize) < row.tab_rights.len())
    else {
        return Err(rilua::runtime_error("invalid guild bank tab"));
    };
    edit(&mut row, index as usize);
    world.guild_bank_rank_permissions.insert(rank, row);
    drop(sim);
    crate::lua_api::script_helpers::fire_named_event_state(state, "GUILDBANK_UPDATE_TABS", &[]);
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", classic_client_api))]
fn guild_bank_tab_permissions(state: &mut LuaState) -> LuaResult<u32> {
    let argument = crate::lua_bridge::stack_val(state, 1);
    let tab = crate::lua_api::wrath_arguments::convert_number(state, argument)?
        .ok_or_else(|| rilua::runtime_error("Usage: GetGuildBankTabPermissions(tab)"))?
        as i64;
    let sim = borrow_state(state)?;
    let row = sim
        .world
        .guild_selected_rank
        .checked_sub(1)
        .and_then(|rank| sim.world.guild_bank_rank_permissions.get(&(rank as usize)));
    let tab = usize::try_from(tab).ok().and_then(|tab| tab.checked_sub(1));
    let (rights, stacks) = row
        .zip(tab)
        .and_then(|(row, index)| {
            Some((
                *row.tab_rights.get(index)?,
                *row.tab_stacks_per_day.get(index)?,
            ))
        })
        .unwrap_or_default();
    drop(sim);
    for mask in [0x1, 0x2, 0x4] {
        state.push(Val::Bool(rights & mask != 0));
    }
    state.push(Val::Num(f64::from(stacks)));
    Ok(4)
}

fn register_c_guild_bank(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_GuildBank")?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "IsGuildBankEnabled",
        c_guild_bank_is_enabled,
    )
}

fn get_num_bank_slots(state: &mut LuaState) -> LuaResult<u32> {
    let slots = borrow_state(state)?.bank_purchased_slots;
    state.push(Val::Num(slots as f64));
    state.push(Val::Bool(slots >= MAX_BANK_BAG_SLOTS));
    Ok(2)
}

fn get_bank_slot_cost(state: &mut LuaState) -> LuaResult<u32> {
    let purchased_slots = i32::from_stack(state, 1).unwrap_or(0);
    let cost = 1_000 * i64::from(purchased_slots + 1);
    state.push(Val::Num(cost as f64));
    Ok(1)
}

fn purchase_slot(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.bank_purchased_slots = (sim.bank_purchased_slots + 1).min(MAX_BANK_BAG_SLOTS);
    Ok(0)
}

fn bank_button_id_to_inv_slot_id(state: &mut LuaState) -> LuaResult<u32> {
    let button_id = i32::from_stack(state, 1).unwrap_or(0);
    let is_bag = bool::from_stack(state, 2).unwrap_or(false);
    let inv_slot_id = if is_bag {
        bank_bag_inventory_slot_id(button_id)
    } else {
        button_id
    };
    state.push(Val::Num(inv_slot_id as f64));
    Ok(1)
}

fn bank_bag_inventory_slot_id(button_id: i32) -> i32 {
    68 + button_id
}

fn c_guild_bank_is_enabled(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    Ok(1)
}

fn get_current_guild_bank_tab(state: &mut LuaState) -> LuaResult<u32> {
    let tab = borrow_state(state)?.current_guild_bank_tab.max(1);
    state.push(Val::Num(tab as f64));
    Ok(1)
}

fn set_current_guild_bank_tab(state: &mut LuaState) -> LuaResult<u32> {
    let tab = i32::from_stack(state, 1).unwrap_or(1).max(1);
    borrow_state_mut(state)?.current_guild_bank_tab = tab;
    Ok(0)
}

fn get_num_guild_bank_tabs(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.guild_bank_tabs.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_guild_bank_tab_info(state: &mut LuaState) -> LuaResult<u32> {
    let tab = i32::from_stack(state, 1)?;
    let Some(index) = usize::try_from(tab).ok().and_then(|tab| tab.checked_sub(1)) else {
        return Ok(0);
    };
    let entry = borrow_state(state)?.guild_bank_tabs.get(index).cloned();
    let Some(entry) = entry else { return Ok(0) };
    let name = create_string(state, &entry.name);
    let icon = stored_path(&entry.icon);
    let icon = match icon.parse::<u32>() {
        Ok(id) => Val::Num(f64::from(id)),
        Err(_) => create_string(state, &icon),
    };
    state.push(name);
    state.push(icon);
    state.push(Val::Bool(entry.is_viewable));
    state.push(Val::Bool(entry.can_deposit));
    state.push(Val::Num(entry.withdrawal_limit as f64));
    state.push(Val::Num(entry.remaining_withdrawals as f64));
    state.push(Val::Bool(entry.is_filtered));
    Ok(7)
}

fn get_guild_bank_tab_cost(state: &mut LuaState) -> LuaResult<u32> {
    let cost = borrow_state(state)?.guild_bank_tab_cost;
    state.push(Val::Num(cost as f64));
    Ok(1)
}

// Original Mainline GuildBankUI.lua:253-325 and GameDialogDefs.lua:613-619.
fn buy_guild_bank_tab(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
    let leader = super::guild_probes::self_rank_index(state)? == Some(1);
    let max = guild_bank_purchase_cap(state);
    {
        let mut sim = borrow_state_mut(state)?;
        let cost = sim.guild_bank_tab_cost;
        let index = sim.guild_bank_tabs.len();
        if !leader || !sim.guild_bank_frame_open || index >= max || sim.guild_bank_money < cost {
            return Ok(0);
        }
        sim.guild_bank_money -= cost;
        let tab = new_guild_bank_tab(&sim, index);
        sim.guild_bank_tabs.push(tab);
    }
    dispatch_event_now(state, "GUILDBANK_UPDATE_TABS", &[])?;
    dispatch_event_now(state, "GUILDBANK_UPDATE_MONEY", &[])?;
    Ok(0)
}

/// The 12340 UI defines `MAX_GUILDBANK_TABS` only.
fn guild_bank_purchase_cap(state: &mut LuaState) -> usize {
    use crate::lua_api::methods::table_get_static;
    let globals = Val::Table(state.global);
    ["MAX_BUY_GUILDBANK_TABS", "MAX_GUILDBANK_TABS"]
        .into_iter()
        .find_map(|name| match table_get_static(state, globals, name) {
            Val::Num(count) => Some(count as usize),
            _ => None,
        })
        .unwrap_or(0)
}

fn new_guild_bank_tab(
    sim: &crate::lua_api::SimState,
    index: usize,
) -> crate::lua_api::state::GuildBankTab {
    use crate::lua_api::state::GuildBankTab;
    let rank = sim.world.guild_bank_rank_permissions.get(&0);
    let limit = rank
        .and_then(|p| p.tab_stacks_per_day.get(index))
        .copied()
        .unwrap_or(0);
    GuildBankTab {
        name: String::new(), // Original UI uses localized GUILDBANK_TAB_NUMBER for an unnamed tab.
        icon: "Interface\\Icons\\INV_Misc_QuestionMark".into(),
        is_viewable: true,
        can_deposit: true,
        withdrawal_limit: limit,
        remaining_withdrawals: limit,
        is_filtered: false,
    }
}

// Original Mainline GuildBankUI.lua:890-904.
fn set_guild_bank_tab_info(state: &mut LuaState) -> LuaResult<u32> {
    let tab = i32::from_stack(state, 1)?;
    let name = String::from_stack(state, 2)?;
    let icon = selected_tab_icon(state)?;
    let Some(index) = tab.checked_sub(1).and_then(|i| usize::try_from(i).ok()) else {
        return Ok(0);
    };
    {
        let mut sim = borrow_state_mut(state)?;
        if !sim.guild_bank_frame_open || !may_edit_tab(&sim, index) {
            return Ok(0);
        }
        let Some(entry) = sim.guild_bank_tabs.get_mut(index) else {
            return Ok(0);
        };
        entry.name = name;
        if let Some(icon) = icon {
            entry.icon = icon;
        }
    }
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "GUILDBANK_UPDATE_TABS",
        &[],
    )?;
    Ok(0)
}

fn get_guild_bank_text(state: &mut LuaState) -> LuaResult<u32> {
    let tab = i32::from_stack(state, 1).unwrap_or(1);
    let text = borrow_state(state)?
        .guild_bank_text
        .get(&tab)
        .cloned()
        .unwrap_or_default();
    let text = create_string(state, &text);
    state.push(text);
    Ok(1)
}

fn set_guild_bank_text(state: &mut LuaState) -> LuaResult<u32> {
    let tab = i32::from_stack(state, 1)?;
    let text = String::from_stack(state, 2)?;
    borrow_state_mut(state)?.guild_bank_text.insert(tab, text);
    Ok(0)
}

fn query_guild_bank_tab(state: &mut LuaState) -> LuaResult<u32> {
    set_current_guild_bank_tab(state)
}

fn get_guild_bank_item_info(state: &mut LuaState) -> LuaResult<u32> {
    let tab = i32::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let Some(item) = guild_bank_item(state, tab, slot)? else {
        return push_empty_guild_bank_item(state);
    };
    let item_info = borrow_state(state)?.item_info(item.item_id);
    let texture = item_info
        .map(|info| info.icon_file_data_id)
        .filter(|texture| *texture != 0)
        .unwrap_or(134400);
    let quality = item_info.map(|info| info.quality).unwrap_or(0);
    let is_filtered = crate::c_api::item_spell::is_filtered_by_search(
        &borrow_state(state)?.item_search_text,
        item_info,
    );
    push_texture(state, texture);
    state.push(Val::Num(item.stack_count as f64));
    state.push(Val::Bool(false));
    state.push(Val::Bool(is_filtered));
    state.push(Val::Num(quality as f64));
    Ok(5)
}

// VERIFIED (70688/70707): an empty slot publishes five values.
fn push_empty_guild_bank_item(state: &mut LuaState) -> LuaResult<u32> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if !matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        return Ok(0);
    }
    for value in [
        Val::Nil,
        Val::Num(0.0),
        Val::Bool(false),
        Val::Bool(false),
        Val::Nil,
    ] {
        state.push(value);
    }
    Ok(5)
}

fn guild_bank_item(state: &LuaState, tab: i32, slot: i32) -> LuaResult<Option<BagItem>> {
    Ok(borrow_state(state)?
        .guild_bank_items
        .get(&(tab, slot))
        .cloned())
}

fn get_guild_bank_item_link(state: &mut LuaState) -> LuaResult<u32> {
    let tab = i32::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let link = match guild_bank_item(state, tab, slot)? {
        Some(item) => {
            let sim = borrow_state(state)?;
            crate::c_api::item_spell::container_item_link(&sim, &item)
        }
        None => None,
    };
    match link {
        Some(link) => {
            let link = create_string(state, &link);
            state.push(link);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn pickup_guild_bank_item(state: &mut LuaState) -> LuaResult<u32> {
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::Wrath | ClientProfile::Mists
    ) {
        crate::lua_api::globals::real::guild_bank_withdrawal::deposit_cursor_item(state)?;
    }
    Ok(0)
}

fn get_guild_bank_money(state: &mut LuaState) -> LuaResult<u32> {
    let money = borrow_state(state)?.guild_bank_money;
    state.push(Val::Num(money as f64));
    Ok(1)
}

#[cfg(not(feature = "client-mists"))]
fn guild_bank_money_limit(state: &LuaState) -> LuaResult<Option<i64>> {
    let sim = borrow_state(state)?;
    let selected = sim.world.guild_selected_rank.checked_sub(1);
    let index = selected.and_then(|rank| usize::try_from(rank).ok());
    Ok(index
        .and_then(|index| sim.world.guild_bank_rank_permissions.get(&index))
        .map(|permissions| permissions.money_per_day))
}

fn get_guild_bank_withdraw_money(state: &mut LuaState) -> LuaResult<u32> {
    let limit = guild_bank_money_remaining(state)?;
    state.push(Val::Num(limit as f64));
    Ok(1)
}

fn guild_bank_money_remaining(state: &LuaState) -> LuaResult<i64> {
    Ok(borrow_state(state)?.guild_bank_withdraw_money_remaining)
}

fn get_guild_bank_withdraw_gold_limit(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(feature = "client-mists")]
    let _ = state;
    #[cfg(feature = "client-mists")]
    let gold = 0;
    #[cfg(not(feature = "client-mists"))]
    let gold = guild_bank_money_limit(state)?.unwrap_or(0);
    let gold = if gold < 0 { gold } else { gold / 10_000 };
    state.push(Val::Num(gold as f64));
    Ok(1)
}

fn set_guild_bank_withdraw_gold_limit(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(feature = "client-mists")]
    {
        let _ = state;
        return Ok(0);
    }
    #[cfg(not(feature = "client-mists"))]
    {
        #[cfg(not(vanilla_client_api))]
        let gold = i64::from_stack(state, 1)?;
        #[cfg(vanilla_client_api)]
        let gold = vanilla_gold_limit_argument(state)?;
        let selected = borrow_state(state)?
            .world
            .guild_selected_rank
            .checked_sub(1);
        if let Some(index) = selected.and_then(|rank| usize::try_from(rank).ok()) {
            borrow_state_mut(state)?
                .world
                .guild_bank_rank_permissions
                .entry(index)
                .or_default()
                .money_per_day = gold.saturating_mul(10_000);
        }
        Ok(0)
    }
}

/// The Accept button passes the text of its edit box (`Classic/FriendsFrame.lua:2683`).
#[cfg(vanilla_client_api)]
fn vanilla_gold_limit_argument(state: &LuaState) -> LuaResult<i64> {
    use crate::lua_api::frame::methods::methods_helpers::numeric_f64;
    match numeric_f64(state, crate::lua_bridge::stack_val(state, 1)) {
        Some(gold) => Ok(gold as i64),
        None => i64::from_stack(state, 1),
    }
}

fn deposit_guild_bank_money(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
    let amount = i64::from_stack(state, 1).unwrap_or(0).max(0);
    let funded = {
        let mut sim = borrow_state_mut(state)?;
        let funded = ACTIVE.uses_retail_model() && has_funded_cursor(&sim, amount);
        if !funded {
            if ACTIVE != ClientProfile::WowForever && sim.player.money < amount {
                return Ok(0);
            }
            sim.player.money -= amount;
        }
        sim.guild_bank_money += amount;
        funded
    };
    if funded {
        super::inventory_verbs::clear_cursor_payload(state)?;
    }
    if amount > 0 {
        dispatch_event_now(state, "GUILDBANK_UPDATE_MONEY", &[])?;
        dispatch_event_now(state, "PLAYER_MONEY", &[])?;
    }
    Ok(0)
}

// INFERRED (R88h214): a deposit matching reserved cursor copper spends that
// reservation. The native timing and simultaneous typed/cursor request are UNKNOWN.
fn has_funded_cursor(sim: &crate::lua_api::SimState, amount: i64) -> bool {
    use crate::lua_api::state::CursorInfo;
    if amount <= 0 {
        return false;
    }
    matches!(sim.cursor_item, Some(CursorInfo::Money { copper }) if copper == amount as u64)
}

fn withdraw_guild_bank_money(state: &mut LuaState) -> LuaResult<u32> {
    let amount = i64::from_stack(state, 1).unwrap_or(0).max(0);
    let mut sim = borrow_state_mut(state)?;
    let withdrawn = settle_guild_bank_withdrawal(&mut sim, amount);
    drop(sim);
    if withdrawn > 0 {
        use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
        dispatch_event_now(state, "GUILDBANK_UPDATE_MONEY", &[])?;
        if ACTIVE != ClientProfile::WowForever {
            dispatch_event_now(state, "GUILDBANK_UPDATE_WITHDRAWMONEY", &[])?;
        }
        dispatch_event_now(state, "PLAYER_MONEY", &[])?;
    }
    Ok(0)
}

fn settle_guild_bank_withdrawal(sim: &mut crate::lua_api::SimState, amount: i64) -> i64 {
    let remaining = sim.guild_bank_withdraw_money_remaining;
    let within_allowance = remaining < 0 || amount <= remaining;
    // INFERRED (R88h209/R88h214): confirmation settles the full amount or none.
    if amount > sim.guild_bank_money || !within_allowance {
        return 0;
    }
    sim.guild_bank_money -= amount;
    sim.player.money += amount;
    if remaining >= 0 {
        sim.guild_bank_withdraw_money_remaining -= amount;
    }
    amount
}

fn pickup_guild_bank_money(state: &mut LuaState) -> LuaResult<u32> {
    withdraw_guild_bank_money(state)
}

fn can_withdraw_guild_bank_money(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = guild_bank_money_remaining(state)? != 0;
    state.push(Val::Bool(allowed));
    Ok(1)
}

fn can_guild_bank_repair(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = borrow_state(state)?.guild_bank_can_repair;
    state.push(Val::Bool(allowed));
    Ok(1)
}

fn can_edit_guild_bank_tab_info(state: &mut LuaState) -> LuaResult<u32> {
    let tab = borrow_state(state)?.current_guild_bank_tab;
    can_edit_guild_tab(state, tab)
}

fn can_edit_guild_tab_info(state: &mut LuaState) -> LuaResult<u32> {
    let tab = i32::from_stack(state, 1).unwrap_or(1);
    can_edit_guild_tab(state, tab)
}

fn can_edit_guild_tab(state: &mut LuaState, tab: i32) -> LuaResult<u32> {
    #[cfg(feature = "client-mists")]
    let _ = tab;
    #[cfg(feature = "client-mists")]
    let allowed = true;
    #[cfg(not(feature = "client-mists"))]
    let allowed = {
        let sim = borrow_state(state)?;
        usize::try_from(tab.saturating_sub(1))
            .ok()
            .is_some_and(|index| can_edit_tab(&sim, index))
    };
    state.push(Val::Bool(allowed));
    Ok(1)
}

/// The 12340 popup passes the index of a macro item icon, later UIs the icon.
/// `None` keeps the tab icon.
fn selected_tab_icon(state: &mut LuaState) -> LuaResult<Option<String>> {
    let value = crate::lua_bridge::stack_val(state, 3);
    if ACTIVE != ClientProfile::Wrath {
        return match value {
            Val::Num(id) => Ok(Some(id.to_string())),
            _ => String::from_stack(state, 3).map(Some),
        };
    }
    let Val::Num(index) = value else {
        return Ok(None);
    };
    let sim = borrow_state(state)?;
    let position = (index as usize).checked_sub(1);
    let icon = position.and_then(|position| sim.macro_icons.item_icons().get(position));
    Ok(icon.map(i32::to_string))
}

/// Mists has no per-tab edit right to check.
fn may_edit_tab(sim: &crate::lua_api::SimState, tab: usize) -> bool {
    ACTIVE == ClientProfile::Mists || can_edit_tab(sim, tab)
}

fn can_edit_tab(sim: &crate::lua_api::SimState, tab: usize) -> bool {
    let selected = sim.world.guild_selected_rank.checked_sub(1);
    let index = selected.and_then(|rank| usize::try_from(rank).ok());
    index
        .and_then(|index| sim.world.guild_bank_rank_permissions.get(&index))
        .and_then(|permissions| permissions.tab_rights.get(tab))
        .is_some_and(|rights| rights & 0x4 != 0)
}

fn get_guild_tabard_files(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(180159.0));
    state.push(Val::Num(180158.0));
    state.push(Val::Nil);
    state.push(Val::Nil);
    state.push(Val::Nil);
    state.push(Val::Nil);
    Ok(6)
}
