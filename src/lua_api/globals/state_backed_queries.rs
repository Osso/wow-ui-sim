//! State-backed globals and namespaces that still fell through to bootstrap
//! stubs.
//!
//! This module fixes the split where admin helpers mutate `SimState`, but the
//! public query globals still read static Lua bootstrap defaults.

use crate::c_api::item_spell::item_link_for_id;
use crate::lua_api::event_callback_lists;
use crate::lua_api::game_data::RACE_DATA;
use crate::lua_api::globals::real::texture_result::texture_value;
use crate::lua_api::globals::strings::client_string;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set, val_to_string,
};
use crate::lua_api::script_helpers::{dispatch_named_event_handlers, get_event_listeners};
use crate::lua_api::state::{
    LootRollEligibility, LootRollInfo, LootRollTexture, LootSlot, SimState,
};
use crate::lua_api::state_types::WorldState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaApiMut, LuaResult, Val};

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetMoney", get_money)?;
    LuaApiMut::register_function(lua, "GetAverageItemLevel", get_average_item_level)?;
    LuaApiMut::register_function(lua, "FireEvent", fire_event)?;
    crate::c_api::c_ui::register_globals(lua)?;
    LuaApiMut::register_function(lua, "GetLootRollItemInfo", get_loot_roll_item_info)?;
    LuaApiMut::register_function(lua, "GetLootRollItemLink", get_loot_roll_item_link)?;
    LuaApiMut::register_function(lua, "GetLootRollTimeLeft", get_loot_roll_time_left)?;
    LuaApiMut::register_function(lua, "GetActiveLootRollIDs", get_active_loot_roll_ids)?;
    register_loot_slot_functions(lua)?;
    LuaApiMut::register_function(lua, "UnitRace", unit_race)?;
    LuaApiMut::register_function(lua, "UnitSex", unit_sex)?;
    LuaApiMut::register_function(lua, "UnitSexBase", unit_sex)?;
    // The shipped files of Mists, Era and Anniversary call it in no code that runs.
    #[cfg(not(classic_client_api))]
    LuaApiMut::register_function(lua, "UnitHonorLevel", unit_honor_level)?;
    LuaApiMut::register_function(
        lua,
        "UnitPowerBarTimerInfo",
        super::real::power_bar_timers::unit_power_bar_timer_info,
    )?;
    super::real::cursor_presentation::register_all(lua)?;
    register_legacy_guild_globals(lua)?;
    Ok(())
}

fn register_legacy_guild_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    // Camelot uses C_SpecializationInfo; its deprecated alias addon is excluded.
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::WowForever {
        LuaApiMut::register_function(lua, "GetSpecialization", get_specialization)?;
    }
    LuaApiMut::register_function(lua, "GetGuildInfo", get_guild_info_for_unit)?;
    LuaApiMut::register_function(lua, "GetGMStatus", get_gm_status)?;

    let state = lua.state_mut();
    register_c_guild(state)?;
    register_c_weekly_rewards(state)?;
    Ok(())
}

fn register_loot_slot_functions(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetLootSlotInfo", get_loot_slot_info)?;
    LuaApiMut::register_function(lua, "GetLootSlotLink", get_loot_slot_link)?;
    LuaApiMut::register_function(lua, "GetLootSlotType", get_loot_slot_type)?;
    LuaApiMut::register_function(lua, "LootSlotHasItem", loot_slot_has_item)?;
    LuaApiMut::register_function(lua, "LootSlot", loot_slot)?;
    LuaApiMut::register_function(lua, "IsFishingLoot", is_fishing_loot)?;
    LuaApiMut::register_function(lua, "RollOnLoot", roll_on_loot)?;
    LuaApiMut::register_function(lua, "ConfirmLootRoll", confirm_loot_roll)?;
    Ok(())
}

/// Signals an event synchronously with the ambient stack taint cleared, so each
/// handler runs with its own stored taint. Native evidence (aso, 4.3.4.15595,
/// `vFrameScript_SignalEvent`): ambient taint is saved, cleared and restored
/// around dispatch. No Retail 12.x confirmation.
///
/// The stack keeps the arguments alive until the last listener returns: a listener
/// can start a collection, and the collector does not see the slice.
pub(crate) fn dispatch_event_now(
    state: &mut LuaState,
    event_name: &str,
    args: &[Val],
) -> LuaResult<()> {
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
pub(crate) fn dispatch_named_game_error(
    state: &mut LuaState,
    type_global: &str,
    text_name: &str,
) -> LuaResult<()> {
    let message = client_string(state, text_name)?;
    dispatch_game_error(state, type_global, message)
}

/// As `dispatch_named_game_error`, with `value` in place of the first `placeholder` of the text.
pub(crate) fn dispatch_formatted_game_error(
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
pub(crate) fn dispatch_inventory_full(state: &mut LuaState) -> LuaResult<()> {
    dispatch_named_game_error(state, "LE_GAME_ERR_INV_FULL", "ERR_INV_FULL")
}

/// The 12340 event carries the text only; the later clients put the error number before it.
pub(crate) fn dispatch_game_error(
    state: &mut LuaState,
    type_global: &str,
    message: Val,
) -> LuaResult<()> {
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

fn get_money(state: &mut LuaState) -> LuaResult<u32> {
    let money = {
        let sim = borrow_state(state)?;
        sim.player.money as f64 + super::trade_verbs::retail_trade_money_reservations(&sim)
    };
    state.push(Val::Num(money));
    Ok(1)
}

fn get_average_item_level(state: &mut LuaState) -> LuaResult<u32> {
    let item_level = borrow_state(state)?.player.item_level as f64;
    state.push(Val::Num(item_level));
    state.push(Val::Num(item_level));
    state.push(Val::Num(item_level));
    Ok(3)
}

fn fire_event(state: &mut LuaState) -> LuaResult<u32> {
    let event_name = String::from_stack(state, 1)?;
    let nargs = state.top as i32 - state.base as i32;
    let mut args = Vec::new();
    for slot in 2..=nargs {
        args.push(crate::lua_bridge::stack_val(state, slot));
    }
    dispatch_event_now(state, &event_name, &args)?;
    Ok(0)
}

fn get_loot_roll_item_info(state: &mut LuaState) -> LuaResult<u32> {
    let roll_id = i32::from_stack(state, 1)?;
    let Some(info) = borrow_state(state)?.world.loot_rolls.get(&roll_id).cloned() else {
        return Ok(0);
    };
    push_loot_roll_item_fields(state, &info);
    use crate::client_profile::{ACTIVE, ClientProfile};
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        push_loot_roll_eligibility(state, &info.eligibility);
        return Ok(13);
    }
    if cfg!(feature = "client-wrath") {
        push_wrath_loot_roll_reasons(state, &info.eligibility);
        return Ok(12);
    }
    state.push(Val::Num(info.eligibility.disenchant_skill_required as f64));
    state.push(Val::Num(info.item_level as f64));
    Ok(10)
}

/// 3.3.5 `LootFrame.lua:339` reads three ineligibility reasons and the enchanting skill.
/// A roll type without a supplied reason gets the `LOOT_ROLL_INELIGIBLE_REASON` that names it.
fn push_wrath_loot_roll_reasons(state: &mut LuaState, eligibility: &LootRollEligibility) {
    for (reason, default) in [
        (eligibility.reason_need, 1),
        (eligibility.reason_greed, 2),
        (eligibility.reason_disenchant, 3),
    ] {
        state.push(Val::Num(f64::from(reason.unwrap_or(default))));
    }
    state.push(Val::Num(f64::from(eligibility.disenchant_skill_required)));
}

fn push_loot_roll_item_fields(state: &mut LuaState, info: &LootRollInfo) {
    let texture = match &info.texture {
        Some(LootRollTexture::FileId(id)) => texture_value(state, *id),
        Some(LootRollTexture::Path(path)) => create_string(state, path),
        None => Val::Nil,
    };
    state.push(texture);
    let name = info
        .name
        .as_deref()
        .map_or(Val::Nil, |name| create_string(state, name));
    state.push(name);
    state.push(Val::Num(info.count as f64));
    state.push(Val::Num(info.quality as f64));
    state.push(Val::Bool(info.bind_on_pickup));
    state.push(Val::Bool(info.can_need));
    state.push(Val::Bool(info.can_greed));
    state.push(Val::Bool(info.can_disenchant));
}

/// VERIFIED (70688/70707): skill is result 12, Transmog is result 13.
fn push_loot_roll_eligibility(state: &mut LuaState, eligibility: &LootRollEligibility) {
    for reason in [
        eligibility.reason_need,
        eligibility.reason_greed,
        eligibility.reason_disenchant,
    ] {
        state.push(reason.map_or(Val::Nil, |reason| Val::Num(f64::from(reason))));
    }
    state.push(Val::Num(f64::from(eligibility.disenchant_skill_required)));
    state.push(Val::Bool(eligibility.can_transmog));
}

fn get_loot_roll_item_link(state: &mut LuaState) -> LuaResult<u32> {
    let roll_id = i32::from_stack(state, 1)?;
    let link = borrow_state(state)?
        .world
        .loot_rolls
        .get(&roll_id)
        .map(|info| info.item_link.clone())
        .filter(|link| !link.is_empty());
    match link {
        Some(link) => {
            let link = create_string(state, &link);
            state.push(link);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn get_loot_roll_time_left(state: &mut LuaState) -> LuaResult<u32> {
    let roll_id = i32::from_stack(state, 1)?;
    let remaining = {
        let sim = borrow_state(state)?;
        sim.world
            .loot_rolls
            .get(&roll_id)
            .map(|roll| roll.remaining_ms(sim.clock_now()))
    };
    state.push(Val::Num(remaining.unwrap_or(0.0)));
    Ok(1)
}

fn get_active_loot_roll_ids(state: &mut LuaState) -> LuaResult<u32> {
    let mut ids: Vec<i32> = borrow_state(state)?
        .world
        .loot_rolls
        .keys()
        .copied()
        .collect();
    ids.sort_unstable();
    let array = create_table(state);
    for (index, roll_id) in ids.into_iter().enumerate() {
        set_array_entry(state, array, index + 1, Val::Num(roll_id as f64));
    }
    state.push(array);
    Ok(1)
}

fn loot_slot_index(state: &mut LuaState) -> LuaResult<Option<usize>> {
    let slot = i32::from_stack(state, 1)?;
    Ok((slot > 0).then_some((slot - 1) as usize))
}

fn get_loot_slot_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = loot_slot_index(state)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let Some(slot) = borrow_state(state)?.loot_slot_at(index).cloned() else {
        state.push(Val::Nil);
        return Ok(1);
    };

    push_loot_slot_info(state, &slot)
}

/// The stock `LootFrame.lua` of every client but Wrath reads texture, name, quantity,
/// currency ID, quality and locked. A currency slot shows its currency data and the
/// quantity of the slot.
fn push_loot_slot_info(state: &mut LuaState, slot: &LootSlot) -> LuaResult<u32> {
    let shown = loot_slot_display(&*borrow_state(state)?, slot);
    let currency_id = shown.currency_id.map(f64::from).map_or(Val::Nil, Val::Num);
    let name = create_string(state, &shown.name);
    state.push(Val::Num(f64::from(shown.texture)));
    state.push(name);
    state.push(Val::Num(f64::from(shown.quantity)));
    state.push(currency_id);
    state.push(Val::Num(f64::from(shown.quality)));
    state.push(Val::Bool(false));
    Ok(6)
}

pub(crate) struct LootSlotDisplay {
    pub(crate) texture: u32,
    pub(crate) name: String,
    pub(crate) quantity: i32,
    pub(crate) currency_id: Option<i32>,
    pub(crate) quality: i32,
}

/// A coin slot and an unknown item or currency keep the placeholder texture and name.
pub(crate) fn loot_slot_display(sim: &SimState, slot: &LootSlot) -> LootSlotDisplay {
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

fn get_loot_slot_link(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = loot_slot_index(state)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let sim = borrow_state(state)?;
    let link = sim.loot_slot_at(index).and_then(|slot| match slot {
        LootSlot::Item(item) => item
            .hyperlink
            .clone()
            .or_else(|| item_link_for_id(&sim, item.item_id)),
        LootSlot::Currency { .. } | LootSlot::Coin { .. } => None,
    });
    drop(sim);
    match link {
        Some(link) => {
            let link = create_string(state, &link);
            state.push(link);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn get_loot_slot_type(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = loot_slot_index(state)? else {
        state.push(Val::Num(0.0));
        return Ok(1);
    };
    let slot_type = match borrow_state(state)?.loot_slot_at(index) {
        Some(LootSlot::Item(_)) => 1.0,
        Some(LootSlot::Coin { .. }) => 2.0,
        Some(LootSlot::Currency { .. }) => 3.0,
        None => 0.0,
    };
    state.push(Val::Num(slot_type));
    Ok(1)
}

fn loot_slot_has_item(state: &mut LuaState) -> LuaResult<u32> {
    let has_item = loot_slot_index(state)?.is_some_and(|index| {
        borrow_state(state).is_ok_and(|sim| sim.loot_slot_at(index).is_some())
    });
    state.push(Val::Bool(has_item));
    Ok(1)
}

fn loot_slot(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = loot_slot_index(state)? else {
        return Ok(0);
    };
    super::real::group_loot::request_slot(state, index)?;
    Ok(0)
}

fn is_fishing_loot(state: &mut LuaState) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let is_fishing = (0..sim.loot_slots.len()).any(|index| {
        matches!(sim.loot_slot_at(index), Some(LootSlot::Item(item)) if item.item_id == 6358)
    });
    drop(sim);
    state.push(Val::Bool(is_fishing));
    Ok(1)
}

/// An item that binds when picked up needs the consent of the player: the stock question calls
/// `ConfirmLootRoll`. INFERRED from `GameEvent.HandleConfirmLootRoll` and its dialogs.
fn roll_on_loot(state: &mut LuaState) -> LuaResult<u32> {
    let roll_id = i32::from_stack(state, 1)?;
    let roll_type = i32::from_stack(state, 2)?;
    let binds = is_open_loot_roll(&*borrow_state(state)?, roll_id)
        && borrow_state(state)?.world.loot_rolls[&roll_id].bind_on_pickup;
    let question = match roll_type {
        _ if !binds => None,
        LOOT_ROLL_PASS => None,
        LOOT_ROLL_DISENCHANT => Some("CONFIRM_DISENCHANT_ROLL"),
        _ => Some("CONFIRM_LOOT_ROLL"),
    };
    let Some(question) = question else {
        return choose_loot_roll(state, roll_id, roll_type);
    };
    let arguments = [Val::Num(f64::from(roll_id)), Val::Num(f64::from(roll_type))];
    dispatch_event_now(state, question, &arguments)?;
    Ok(0)
}

const LOOT_ROLL_PASS: i32 = 0;
const LOOT_ROLL_DISENCHANT: i32 = 3;

fn is_open_loot_roll(sim: &SimState, roll_id: i32) -> bool {
    let roll = sim.world.loot_rolls.get(&roll_id);
    roll.is_some_and(|roll| roll.remaining_ms(sim.clock_now()) > 0.0)
}

fn confirm_loot_roll(state: &mut LuaState) -> LuaResult<u32> {
    let roll_id = i32::from_stack(state, 1)?;
    let roll_type = i32::from_stack(state, 2)?;
    if !is_open_loot_roll(&*borrow_state(state)?, roll_id) {
        return Ok(0);
    }
    choose_loot_roll(state, roll_id, roll_type)
}

fn choose_loot_roll(state: &mut LuaState, roll_id: i32, roll_type: i32) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        // INFERRED R88h209/R88h236: accept only a live Forever roll, even
        // before the tick that publishes its cancellation.
        if cfg!(feature = "client-wowforever") && !is_open_loot_roll(&sim, roll_id) {
            return Ok(0);
        }
        sim.world.loot_rolls.remove(&roll_id);
        sim.last_loot_roll_choice = Some(roll_type);
    }
    dispatch_event_now(state, "CANCEL_LOOT_ROLL", &[Val::Num(roll_id as f64)])?;
    #[cfg(classic_client_api)]
    crate::c_api::classic_loot_history::publish_choice(state, roll_id, roll_type)?;
    Ok(0)
}

fn unit_race(state: &mut LuaState) -> LuaResult<u32> {
    let Some(unit) = super::unit_misc::read_existing_unit(state)? else {
        return Ok(0);
    };
    let race_index = {
        let sim = borrow_state(state)?;
        let member_race = super::unit_api::active_group_member_index(&sim, &unit)
            .and_then(|index| sim.party_members.get(index))
            .and_then(|member| member.race_index);
        member_race
            .unwrap_or(sim.player.race_index)
            .min(RACE_DATA.len().saturating_sub(1))
    };
    let (localized, english, _) = RACE_DATA[race_index];
    let localized = create_string(state, localized);
    let english = create_string(state, english);
    state.push(localized);
    state.push(english);
    state.push(Val::Num((race_index + 1) as f64));
    super::real::unit_secret_predicates::finish_identity_restricted(state, &[&unit], 3)
}

/// `UnitSex` / `UnitSexBase`. INFERRED: no unit has a modeled base sex
/// distinct from its displayed sex.
fn unit_sex(state: &mut LuaState) -> LuaResult<u32> {
    let Some(unit) = super::unit_misc::read_existing_unit(state)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let sex = {
        let sim = borrow_state(state)?;
        let opponent = sim.arena_opponents.get(&unit);
        opponent.map_or(f64::from(sim.player.sex), |opponent| {
            f64::from(opponent.gender)
        })
    };
    state.push(Val::Num(sex));
    super::real::unit_secret_predicates::finish_identity_restricted(state, &[&unit], 1)
}

#[cfg(not(classic_client_api))]
fn unit_honor_level(state: &mut LuaState) -> LuaResult<u32> {
    let _ = Option::<String>::from_stack(state, 1)?;
    let honor_level = borrow_state(state)?.player.honor_level;
    state.push(Val::Num(honor_level as f64));
    Ok(1)
}

fn get_specialization(state: &mut LuaState) -> LuaResult<u32> {
    let spec_index = borrow_state(state)?.player.active_spec_index;
    state.push(Val::Num(spec_index as f64));
    Ok(1)
}

fn get_gm_status(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "UPDATE_GM_STATUS", &[Val::Num(0.0)])?;
    Ok(0)
}

fn register_c_guild(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_Guild");
    table_set_rust_fn_static(state, table_ref, "GetGuildInfo", c_guild_get_guild_info)?;
    table_set_rust_fn_static(state, table_ref, "IsInGuild", c_guild_is_in_guild)?;
    Ok(())
}

/// Retail 12.1.0 `GetGuildInfo(unit)` no longer accepts compound unit tokens.
/// INFERRED: a compound token (a unit followed by a `target` suffix, e.g.
/// `targettarget`, `party1target`) returns nothing instead of erroring.
fn get_guild_info_for_unit(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    if cfg!(feature = "retail-12-1-0") && is_compound_unit_token(&unit) {
        return Ok(0);
    }
    push_guild_info_values(state, own_rank_index)
}

/// Zero-based: 0 is the guild master (`TabardFrame.lua:92`).
fn own_rank_index(world: &WorldState) -> i32 {
    let rank = world.guild_rank.as_deref().unwrap_or("");
    super::guild_verbs::rank_index_of_name(world, rank) - 1
}

fn is_compound_unit_token(unit: &str) -> bool {
    let unit = unit.to_ascii_lowercase();
    unit.len() > "target".len() && unit.ends_with("target")
}

fn c_guild_get_guild_info(state: &mut LuaState) -> LuaResult<u32> {
    let _ = Option::<String>::from_stack(state, 1)?;
    push_guild_info_values(state, |world| world.guild_num_members)
}

fn push_guild_info_values(
    state: &mut LuaState,
    third_value: fn(&WorldState) -> i32,
) -> LuaResult<u32> {
    let (name, rank, third_value) = {
        let world = &borrow_state(state)?.world;
        (
            world.guild_name.clone(),
            world.guild_rank.clone(),
            third_value(world),
        )
    };
    let Some(name) = name else {
        return Ok(0);
    };
    let name = create_string(state, &name);
    state.push(name);
    match rank {
        Some(rank) => {
            let rank = create_string(state, &rank);
            state.push(rank);
        }
        None => state.push(Val::Nil),
    }
    state.push(Val::Num(f64::from(third_value)));
    Ok(3)
}

fn c_guild_is_in_guild(state: &mut LuaState) -> LuaResult<u32> {
    let in_guild = borrow_state(state)?.world.guild_name.is_some();
    state.push(Val::Bool(in_guild));
    Ok(1)
}

fn register_c_weekly_rewards(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_WeeklyRewards");
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetActivities",
        crate::c_api::c_weekly_rewards::activities::get_activities,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "HasAvailableRewards",
        c_weekly_rewards_has_available_rewards,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "CanClaimRewards",
        c_weekly_rewards_can_claim_rewards,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetConquestWeeklyProgress",
        c_weekly_rewards_get_conquest_weekly_progress,
    )?;
    Ok(())
}

fn c_weekly_rewards_get_conquest_weekly_progress(state: &mut LuaState) -> LuaResult<u32> {
    let progress = create_table(state);
    table_set(state, progress, "progress", Val::Num(0.0));
    table_set(state, progress, "maxProgress", Val::Num(0.0));
    table_set(state, progress, "displayType", Val::Num(0.0));
    table_set(state, progress, "unlocksCompleted", Val::Num(0.0));
    table_set(state, progress, "maxUnlocks", Val::Num(0.0));
    table_set(state, progress, "sampleItemHyperlink", Val::Nil);
    state.push(progress);
    Ok(1)
}

fn c_weekly_rewards_has_available_rewards(state: &mut LuaState) -> LuaResult<u32> {
    let has_rewards = borrow_state(state)?.world.great_vault_has_rewards;
    state.push(Val::Bool(has_rewards));
    Ok(1)
}

fn c_weekly_rewards_can_claim_rewards(state: &mut LuaState) -> LuaResult<u32> {
    let can_claim = borrow_state(state)?.world.great_vault_can_claim;
    state.push(Val::Bool(can_claim));
    Ok(1)
}

fn ensure_namespace(state: &mut LuaState, name: &'static str) -> GcRef<Table> {
    let key = state.gc.intern_string(name.as_bytes());
    let global = state.global;
    let existing = state
        .gc
        .tables
        .get(global)
        .map(|table| table.get_str(key, &state.gc.string_arena));
    if let Some(Val::Table(table_ref)) = existing {
        return table_ref;
    }

    let namespace = create_table(state);
    let Val::Table(table_ref) = namespace else {
        unreachable!("create_table must return a table");
    };
    if let Some(global_table) = state.gc.tables.get_mut(global) {
        let _ = global_table.raw_set(Val::Str(key), namespace, &state.gc.string_arena);
    }
    state.gc.barrier_back(global);
    table_ref
}

fn set_array_entry(state: &mut LuaState, table: Val, index: usize, value: Val) {
    let Val::Table(table_ref) = table else {
        return;
    };
    if let Some(array) = state.gc.tables.get_mut(table_ref) {
        let _ = array.raw_set(Val::Num(index as f64), value, &state.gc.string_arena);
    }
    state.gc.barrier_back(table_ref);
}

#[cfg(test)]
mod tests {
    use super::dispatch_event_now;
    use crate::lua_api::WowLuaEnv;
    use rilua::{LuaApiMut, Val};

    /// The first receiver is a per-frame callback without parameters, so no Lua frame
    /// holds the arguments while it collects. An `OnEvent` script would hold them.
    #[test]
    fn event_arguments_survive_a_collection_by_the_first_callback() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            local first = CreateFrame("Frame")
            first:RegisterEventCallback("ENCOUNTER_STATE_CHANGED", function()
                collectgarbage("collect")
                Collected = true
            end)
            local second = CreateFrame("Frame")
            second:RegisterEventCallback("ENCOUNTER_STATE_CHANGED", function(_, argument)
                Received = argument
            end)
            "#,
        )
        .unwrap();
        {
            let mut lua = env.rilua_mut();
            let state = lua.state_mut();
            let argument = Val::Str(state.gc.intern_string(b"held only by the slice"));
            dispatch_event_now(state, "ENCOUNTER_STATE_CHANGED", &[argument]).unwrap();
        }
        env.exec("assert(Collected and Received == 'held only by the slice')")
            .unwrap();
    }
}
