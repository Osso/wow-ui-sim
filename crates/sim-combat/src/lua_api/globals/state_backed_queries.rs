//! State-backed globals and namespaces that still fell through to bootstrap
//! stubs.
//!
//! This module fixes the split where admin helpers mutate `SimState`, but the
//! public query globals still read static Lua bootstrap defaults.

use crate::c_api::item_spell::item_link_for_id;
use crate::lua_api::game_data::{RACE_DATA, race_id};
use crate::lua_api::globals::real::texture_result::texture_value;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::create_table;
use crate::lua_api::methods::table_set;
use crate::lua_api::state::{
    LootRollEligibility, LootRollInfo, LootRollTexture, LootSlot, SimState,
};
use crate::lua_api::state_types::WorldState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
pub(crate) use sim_base::lua_api::globals::state_backed_queries::dispatch_event_now;
pub(crate) use sim_base::lua_api::globals::state_backed_queries::dispatch_formatted_game_error;
pub(crate) use sim_base::lua_api::globals::state_backed_queries::dispatch_named_game_error;
pub(crate) use sim_base::lua_api::globals::state_backed_queries::loot_slot_display;
use sim_base::lua_api::globals::targeting_verbs::unit_record;

pub fn get_money(state: &mut LuaState) -> LuaResult<u32> {
    let money = {
        let sim = borrow_state(state)?;
        sim.player.money as f64 + super::trade_verbs::retail_trade_money_reservations(&sim)
    };
    state.push(Val::Num(money));
    Ok(1)
}

pub fn get_average_item_level(state: &mut LuaState) -> LuaResult<u32> {
    let item_level = borrow_state(state)?.player.item_level as f64;
    state.push(Val::Num(item_level));
    state.push(Val::Num(item_level));
    state.push(Val::Num(item_level));
    Ok(3)
}

pub fn fire_event(state: &mut LuaState) -> LuaResult<u32> {
    let event_name = String::from_stack(state, 1)?;
    let nargs = state.top as i32 - state.base as i32;
    let mut args = Vec::new();
    for slot in 2..=nargs {
        args.push(crate::lua_bridge::stack_val(state, slot));
    }
    dispatch_event_now(state, &event_name, &args)?;
    Ok(0)
}

pub fn get_loot_roll_item_info(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn get_loot_roll_item_link(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn get_loot_roll_time_left(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn get_active_loot_roll_ids(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn loot_slot_index(state: &mut LuaState) -> LuaResult<Option<usize>> {
    let slot = i32::from_stack(state, 1)?;
    Ok((slot > 0).then_some((slot - 1) as usize))
}

pub fn get_loot_slot_info(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn get_loot_slot_link(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn get_loot_slot_type(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn loot_slot_has_item(state: &mut LuaState) -> LuaResult<u32> {
    let has_item = loot_slot_index(state)?.is_some_and(|index| {
        borrow_state(state).is_ok_and(|sim| sim.loot_slot_at(index).is_some())
    });
    state.push(Val::Bool(has_item));
    Ok(1)
}

pub fn is_fishing_loot(state: &mut LuaState) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let is_fishing = (0..sim.loot_slots.len()).any(|index| {
        matches!(sim.loot_slot_at(index), Some(LootSlot::Item(item)) if item.item_id == 6358)
    });
    drop(sim);
    state.push(Val::Bool(is_fishing));
    Ok(1)
}

pub const LOOT_ROLL_PASS: i32 = 0;
pub const LOOT_ROLL_DISENCHANT: i32 = 3;

pub fn is_open_loot_roll(sim: &SimState, roll_id: i32) -> bool {
    let roll = sim.world.loot_rolls.get(&roll_id);
    roll.is_some_and(|roll| roll.remaining_ms(sim.clock_now()) > 0.0)
}

/// The name, the file name and the ID of the race of the unit; a creature gives its own name.
/// VERIFIED on Retail and Forever (clean-room answer 697), INFERRED on the other clients: a unit
/// without a race gives no values.
pub fn unit_race(state: &mut LuaState) -> LuaResult<u32> {
    let Some(unit) = super::unit_misc::read_existing_unit(state)? else {
        return Ok(0);
    };
    let Some((name, race_index)) = race_record(&*borrow_state(state)?, &unit) else {
        return Ok(0);
    };
    let name = create_string(state, &name);
    let file_name = create_string(state, RACE_DATA[race_index].1);
    state.push(name);
    state.push(file_name);
    state.push(Val::Num(f64::from(race_id(race_index))));
    super::real::unit_secret_predicates::finish_identity_restricted(state, &[&unit], 3)
}

fn race_record(sim: &SimState, unit: &str) -> Option<(String, usize)> {
    let record = unit_record(sim, unit)?;
    let race_index = record.race_index?;
    let race = RACE_DATA.get(race_index)?;
    let name = if record.is_player {
        race.0.to_owned()
    } else {
        record.name.clone()
    };
    Some((name, race_index))
}

/// `UnitSex` / `UnitSexBase`. INFERRED: no unit has a modeled base sex
/// distinct from its displayed sex.
pub fn unit_sex(state: &mut LuaState) -> LuaResult<u32> {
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
pub fn unit_honor_level(state: &mut LuaState) -> LuaResult<u32> {
    let _ = Option::<String>::from_stack(state, 1)?;
    let honor_level = borrow_state(state)?.player.honor_level;
    state.push(Val::Num(honor_level as f64));
    Ok(1)
}

pub fn get_specialization(state: &mut LuaState) -> LuaResult<u32> {
    let spec_index = borrow_state(state)?.player.active_spec_index;
    state.push(Val::Num(spec_index as f64));
    Ok(1)
}

pub fn get_gm_status(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "UPDATE_GM_STATUS", &[Val::Num(0.0)])?;
    Ok(0)
}

pub fn register_c_guild(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_Guild");
    table_set_rust_fn_static(state, table_ref, "GetGuildInfo", c_guild_get_guild_info)?;
    table_set_rust_fn_static(state, table_ref, "IsInGuild", c_guild_is_in_guild)?;
    Ok(())
}

/// Retail 12.1.0 `GetGuildInfo(unit)` no longer accepts compound unit tokens.
/// INFERRED: a compound token (a unit followed by a `target` suffix, e.g.
/// `targettarget`, `party1target`) returns nothing instead of erroring.
pub fn get_guild_info_for_unit(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn c_weekly_rewards_get_conquest_weekly_progress(state: &mut LuaState) -> LuaResult<u32> {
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

pub fn c_weekly_rewards_has_available_rewards(state: &mut LuaState) -> LuaResult<u32> {
    let has_rewards = borrow_state(state)?.world.great_vault_has_rewards;
    state.push(Val::Bool(has_rewards));
    Ok(1)
}

pub fn c_weekly_rewards_can_claim_rewards(state: &mut LuaState) -> LuaResult<u32> {
    let can_claim = borrow_state(state)?.world.great_vault_can_claim;
    state.push(Val::Bool(can_claim));
    Ok(1)
}

pub fn ensure_namespace(state: &mut LuaState, name: &'static str) -> GcRef<Table> {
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
