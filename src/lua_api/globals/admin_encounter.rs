//! Rilua A_Admin handlers — Encounter.
//!
//! Extracted from rilua_admin_world.rs per the 750-line file cap and to keep
//! each sub-module focused on a single concern. The parent entry
//! point in admin.rs imports these as pub(super) and weaves
//! them into the A_Admin TableBuilder chain.

mod unit_status;

use crate::lua_api::SimState;
use crate::lua_api::globals::admin::opt_string_stack;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, table_get, val_to_string};
use crate::lua_api::state::{LootRollEligibility, LootRollInfo, LootRollTexture};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_inventory::BagItem;

// ── Encounter ─────────────────────────────────────────────────────────────────

pub(super) fn simulate_boss_kill(state: &mut LuaState) -> LuaResult<u32> {
    let encounter_id = i32::from_stack(state, 1)?;
    let name = String::from_stack(state, 2)?;
    let difficulty_id = i32::from_stack(state, 3)?;
    let group_size = i32::from_stack(state, 4)?;
    let name_val = crate::lua_api::methods::create_string(state, &name);
    let mut payload = vec![
        Val::Num(encounter_id as f64),
        name_val,
        Val::Num(difficulty_id as f64),
        Val::Num(group_size as f64),
        Val::Num(1.0),
    ];
    if cfg!(feature = "retail-12-0-7") {
        payload.push(unit_status::copy_status_input(state)?);
    }
    dispatch_encounter_end(state, &payload)?;
    let name_val = crate::lua_api::methods::create_string(state, &name);
    dispatch_event_now(
        state,
        "BOSS_KILL",
        &[Val::Num(encounter_id as f64), name_val],
    )?;
    Ok(0)
}

fn dispatch_encounter_end(state: &mut LuaState, payload: &[Val]) -> LuaResult<()> {
    // Keep the copied status list alive across every listener, including callbacks
    // which collect garbage before a later listener receives the snapshot.
    let saved_top = state.top;
    for value in payload {
        state.push(*value);
    }
    let result = dispatch_event_now(state, "ENCOUNTER_END", payload);
    state.top = saved_top;
    result
}

pub(super) fn start_loot_roll(state: &mut LuaState) -> LuaResult<u32> {
    let roll_id = i32::from_stack(state, 1)?;
    let roll_time = f64::from_stack(state, 2)?;
    let started_at = crate::lua_api::methods::borrow_state(state)?.clock_now();
    let info = build_loot_roll_info(state, roll_id, roll_time, started_at)?;
    borrow_state_mut(state)?
        .world
        .loot_rolls
        .insert(roll_id, info);
    #[cfg(classic_client_api)]
    crate::c_api::classic_loot_history::publish_start(state, roll_id)?;
    #[cfg(not(classic_client_api))]
    dispatch_roll_start(state, roll_id, roll_time)?;
    Ok(0)
}

#[cfg(not(classic_client_api))]
fn dispatch_roll_start(state: &mut LuaState, roll_id: i32, roll_time: f64) -> LuaResult<()> {
    // VERIFIED (R88h270, 70688 serializer): three positions; the optional
    // lootHandle is explicit nil when absent (70783 dispatch INFERRED).
    dispatch_event_now(
        state,
        "START_LOOT_ROLL",
        &[Val::Num(roll_id as f64), Val::Num(roll_time), Val::Nil],
    )
}

fn build_loot_roll_info(
    state: &mut LuaState,
    roll_id: i32,
    roll_time: f64,
    started_at: std::time::Instant,
) -> LuaResult<LootRollInfo> {
    let mut seed = RollSeed::from_stack(state, roll_id);
    let catalog_id = catalog_id_for_roll(&seed, roll_id);
    seed.fill_from_catalog(&*borrow_state(state)?, catalog_id);
    let options = crate::lua_bridge::stack_val(state, 8);
    let binds = linked_item_binds(&*borrow_state(state)?, &seed);
    Ok(LootRollInfo {
        roll_id,
        started_at,
        roll_time,
        texture: seed.texture,
        name: seed.name,
        count: roll_option_number(state, options, "count").unwrap_or(1),
        quality: seed.quality,
        bind_on_pickup: roll_option_bool(state, options, "bindOnPickup", binds),
        can_need: roll_option_bool(state, options, "canNeed", true),
        can_greed: roll_option_bool(state, options, "canGreed", true),
        can_disenchant: roll_option_bool(state, options, "canDisenchant", false),
        eligibility: roll_eligibility(state, options),
        item_level: seed.item_level,
        item_link: seed.item_link,
        descriptor: seed.descriptor,
    })
}

struct RollSeed {
    item_link: String,
    descriptor: Option<crate::c_api::item_descriptor::ItemDescriptor>,
    name: Option<String>,
    texture: Option<LootRollTexture>,
    quality: i32,
    quality_supplied: bool,
    item_level: i32,
    item_level_supplied: bool,
}

impl RollSeed {
    fn from_stack(state: &mut LuaState, _roll_id: i32) -> Self {
        let item_link = opt_string_stack(state, 7, "");
        Self {
            descriptor: crate::c_api::item_descriptor::parse_bounded_item_link(&item_link)
                .map(|parsed| parsed.descriptor),
            name: val_to_string(state, crate::lua_bridge::stack_val(state, 3)),
            texture: roll_texture(state),
            quality: roll_number(state, 5, 4),
            quality_supplied: crate::lua_bridge::stack_val(state, 5) != Val::Nil,
            item_level: roll_number(state, 6, 0),
            item_level_supplied: crate::lua_bridge::stack_val(state, 6) != Val::Nil,
            item_link,
        }
    }

    // ui-fix-81: the two-argument admin form names the item by roll ID;
    // fill catalog fields so OnShow keeps the frame (VERIFIED R88h270).
    fn fill_from_catalog(&mut self, sim: &SimState, catalog_id: Option<u32>) {
        let Some(item) = catalog_id.and_then(|id| sim.item_info(id)) else {
            return;
        };
        self.name.get_or_insert_with(|| item.name.to_string());
        if self.texture.is_none() {
            self.texture = Some(LootRollTexture::FileId(item.icon_file_data_id));
        }
        if !self.quality_supplied {
            self.quality = i32::from(item.quality);
        }
        if !self.item_level_supplied {
            self.item_level = i32::from(item.item_level);
        }
        if self.item_link.is_empty()
            && let Some(id) = catalog_id
        {
            self.item_link =
                crate::c_api::item_spell::item_link_for_id(sim, id).unwrap_or_default();
            self.descriptor =
                crate::c_api::item_descriptor::parse_bounded_item_link(&self.item_link)
                    .map(|parsed| parsed.descriptor);
        }
    }
}

/// Whether the item of the link binds when picked up. A roll without a known item binds.
fn linked_item_binds(sim: &SimState, seed: &RollSeed) -> bool {
    const ON_PICKUP: u8 = 1;
    let id = seed.descriptor.as_ref().map(|value| value.item_id);
    let item = id.and_then(|id| sim.item_info(id));
    item.is_none_or(|item| item.bonding == ON_PICKUP)
}

fn catalog_id_for_roll(seed: &RollSeed, roll_id: i32) -> Option<u32> {
    seed.descriptor
        .as_ref()
        .map(|value| value.item_id)
        .filter(|id| *id > 0)
        .or_else(|| u32::try_from(roll_id).ok().filter(|id| *id > 0))
}

fn roll_texture(state: &LuaState) -> Option<LootRollTexture> {
    match crate::lua_bridge::stack_val(state, 4) {
        Val::Num(id) if id > 0.0 => Some(LootRollTexture::FileId(id as u32)),
        Val::Str(key) => val_to_string(state, Val::Str(key)).map(LootRollTexture::Path),
        _ => None,
    }
}

fn roll_eligibility(state: &mut LuaState, options: Val) -> LootRollEligibility {
    LootRollEligibility {
        reason_need: roll_option_number(state, options, "reasonNeed"),
        reason_greed: roll_option_number(state, options, "reasonGreed"),
        reason_disenchant: roll_option_number(state, options, "reasonDisenchant"),
        disenchant_skill_required: roll_option_number(state, options, "deSkillRequired")
            .unwrap_or(0),
        can_transmog: roll_option_bool(state, options, "canTransmog", false),
    }
}

fn roll_option_number(state: &mut LuaState, options: Val, key: &str) -> Option<i32> {
    match table_get(state, options, key) {
        Val::Num(value) => Some(value as i32),
        _ => None,
    }
}

fn roll_option_bool(state: &mut LuaState, options: Val, key: &str, default: bool) -> bool {
    match table_get(state, options, key) {
        Val::Bool(value) => value,
        _ => default,
    }
}

fn roll_number(state: &LuaState, slot: i32, default: i32) -> i32 {
    match crate::lua_bridge::stack_val(state, slot) {
        Val::Num(number) => number as i32,
        _ => default,
    }
}

pub(super) fn end_loot_roll(state: &mut LuaState) -> LuaResult<u32> {
    let roll_id = i32::from_stack(state, 1)?;
    let removed = borrow_state_mut(state)?.world.loot_rolls.remove(&roll_id);
    // INFERRED (R88h209): explicit host completion cancels this card before completion dispatch.
    use crate::client_profile::ACTIVE;
    if ACTIVE.shares_retail_12_api() && removed.is_some() {
        dispatch_roll_cancel(state, roll_id)?;
    }
    #[cfg(classic_client_api)]
    {
        let results = crate::lua_bridge::stack_val(state, 2);
        crate::c_api::classic_loot_history::publish_completion(state, roll_id, results)?;
    }
    dispatch_event_now(state, "LOOT_ROLLS_COMPLETE", &[Val::Num(roll_id as f64)])?;
    #[cfg(classic_client_api)]
    crate::c_api::classic_loot_history::release_waiting(state)?;
    crate::c_api::c_loot_history::publish_supplied_reply(state)?;
    Ok(0)
}

fn dispatch_roll_cancel(state: &mut LuaState, roll_id: i32) -> LuaResult<()> {
    dispatch_event_now(state, "CANCEL_LOOT_ROLL", &[Val::Num(roll_id as f64)])
}

// INFERRED R88h236: the simulated deadline retires the actionable record;
// the original Need-result animation is a separate presentation lifecycle.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn expire_loot_rolls(state: &mut LuaState) -> LuaResult<()> {
    let expired = {
        let mut sim = borrow_state_mut(state)?;
        let now = sim.clock_now();
        let mut expired = Vec::new();
        sim.world.loot_rolls.retain(|id, roll| {
            let active = roll.remaining_ms(now) > 0.0;
            if !active {
                expired.push(*id);
            }
            active
        });
        expired.sort_unstable();
        expired
    };
    for id in expired {
        dispatch_roll_cancel(state, id)?;
    }
    Ok(())
}

pub(super) fn add_loot_item(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    let stack_count = Option::<i32>::from_stack(state, 2)?.unwrap_or(1);
    let hyperlink = opt_string_stack(state, 3, "");
    let hyperlink = (!hyperlink.is_empty()).then_some(hyperlink);
    let mut sim = borrow_state_mut(state)?;
    sim.loot_slots
        .push(crate::lua_api::state::LootSlot::Item(BagItem {
            item_id,
            stack_count,
            hyperlink,
            durability: None,
            applied_transmog: None,
            owned_identity: None,
        }));
    sim.loot_frame_open = true;
    Ok(0)
}

#[cfg(feature = "client-wrath")]
pub(super) fn add_loot_money(state: &mut LuaState) -> LuaResult<u32> {
    let copper = u64::from(u32::from_stack(state, 1)?);
    let mut sim = borrow_state_mut(state)?;
    sim.loot_slots
        .push(crate::lua_api::state::LootSlot::Coin { copper });
    sim.loot_frame_open = true;
    Ok(0)
}

/// Opens the loot window on the added slots. Auto loot takes all of them.
#[cfg(not(modern_retail_api))]
pub(super) fn open_loot(state: &mut LuaState) -> LuaResult<u32> {
    let requested = Option::<bool>::from_stack(state, 1)?;
    let auto = match requested {
        Some(auto) => auto,
        None => {
            borrow_state_mut(state)?
                .cvars
                .get("autoLootDefault")
                .as_deref()
                == Some("1")
        }
    };
    let flag = Val::Num(f64::from(u8::from(auto)));
    dispatch_event_now(state, "LOOT_OPENED", &[flag])?;
    if auto {
        crate::c_api::c_loot::try_auto_loot(state)?;
    }
    Ok(0)
}

pub(super) fn clear_loot(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.loot_slots.clear();
    sim.loot_claimed_slots.clear();
    sim.loot_frame_open = false;
    Ok(0)
}

pub(super) fn get_last_loot_roll_choice(state: &mut LuaState) -> LuaResult<u32> {
    let choice = crate::lua_api::methods::borrow_state(state)?.last_loot_roll_choice;
    match choice {
        Some(choice) => state.push(Val::Num(choice as f64)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}
