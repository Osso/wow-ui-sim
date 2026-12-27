//! Rilua A_Admin handlers — Action bars, Bags.
//!
//! Extracted from rilua_admin_world.rs per the 750-line file cap and to keep
//! each sub-module focused on a single concern. The parent entry
//! point in admin.rs imports these as pub(super) and weaves
//! them into the A_Admin TableBuilder chain.

use crate::c_api::new_items::{publish_bag_receipt, publish_bag_receipts};
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::{GuildBankRankPermissions, PetActionSlot, PossessActionSlot};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use std::collections::BTreeSet;

// ── Action bars ───────────────────────────────────────────────────────────────

pub(super) fn set_possess_bar_visible(state: &mut LuaState) -> LuaResult<u32> {
    let visible = bool::from_stack(state, 1)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let previous = sim.action_bar_state.possess_bar_visible;
        sim.action_bar_state.possess_bar_visible = visible;
        previous != visible
    };
    if changed {
        refresh_possess_bar(state)?;
    }
    Ok(0)
}

/// Sends the event on which the stock possess bar of the client reads the model again:
/// `PossessBar_OnEvent` on Wrath, `ActionBarController_OnEvent` on the other clients.
/// Retail and PTR send none. INFERRED (R88h264 for Forever).
fn refresh_possess_bar(state: &mut LuaState) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    let event = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => return Ok(()),
        ClientProfile::Wrath => "UPDATE_BONUS_ACTIONBAR",
        _ => "UPDATE_POSSESS_BAR",
    };
    super::state_backed_queries::dispatch_event_now(state, event, &[])
}

/// `A_Admin.SetActionSlot(slot, spellID)`. The main bar shows the slots of the active form, for
/// example 73 to 84 in Battle Stance, and slots 1 to 12 without a form page.
pub(super) fn set_action_slot(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    let spell_id = u32::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    crate::c_api::action_macros::clear_slot(&mut sim, slot);
    sim.action_bars.insert(slot, spell_id);
    drop(sim);
    publish_supplied_action_slot(state, slot)?;
    Ok(0)
}

fn publish_supplied_action_slot(state: &mut LuaState, slot: u32) -> LuaResult<()> {
    // INFERRED (R88h264): refresh the stock spellbook after the supplied write.
    if cfg!(feature = "client-wowforever") {
        super::state_backed_queries::dispatch_event_now(
            state,
            "ACTIONBAR_SLOT_CHANGED",
            &[Val::Num(slot.into())],
        )?;
    }
    Ok(())
}

pub(super) fn set_possess_action_slot(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    let texture = String::from_stack(state, 2)?;
    let spell_id = u32::from_stack(state, 3)?;
    let enabled = bool::from_stack(state, 4)?;
    let Some(index) = slot
        .checked_sub(1)
        .and_then(|slot| usize::try_from(slot).ok())
    else {
        return Ok(0);
    };
    {
        let mut sim = borrow_state_mut(state)?;
        if let Some(entry) = sim.action_bar_state.possess_slots.get_mut(index) {
            *entry = Some(PossessActionSlot {
                texture,
                spell_id,
                enabled,
            });
        }
    }
    #[cfg(feature = "retail-12-1-5")]
    if index == 0 {
        crate::c_api::c_tooltip_info_possession::write_possession_spell_id(state, spell_id)?;
    }
    if cfg!(not(modern_retail_api)) {
        refresh_possess_bar(state)?;
    }
    Ok(0)
}

pub(super) fn set_pet_action_slot(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    let name = String::from_stack(state, 2)?;
    let texture = String::from_stack(state, 3)?;
    let spell_id = Option::<u32>::from_stack(state, 4)?;
    let passive = Option::<bool>::from_stack(state, 5)?.unwrap_or(false);
    let is_attack = Option::<bool>::from_stack(state, 6)?.unwrap_or(false);
    let action = PetActionSlot {
        has_action: true,
        name: Some(name),
        texture: Some(texture),
        is_token: false,
        is_active: false,
        is_attack,
        auto_cast_allowed: !passive,
        auto_cast_enabled: false,
        spell_id,
        passive,
        cooldown: None,
        packed_action: 0,
    };
    supply_pet_action_slot(state, slot, action)
}

fn supply_pet_action_slot(
    state: &mut LuaState,
    slot: u32,
    action: PetActionSlot,
) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let Some(entry) = sim.pet_actions.get_mut((slot as usize).wrapping_sub(1)) else {
        return Ok(0);
    };
    *entry = action;
    drop(sim);
    fire_named_event_state(state, "PET_BAR_UPDATE", &[]);
    fire_named_event_state(state, "PET_UI_UPDATE", &[]);
    Ok(0)
}

pub(super) fn clear_action_slot(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    crate::c_api::action_macros::clear_slot(&mut sim, slot);
    drop(sim);
    publish_supplied_action_slot(state, slot)?;
    Ok(0)
}

pub(super) fn clear_action_bars(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.action_macros.clear();
    sim.action_bars.clear();
    sim.action_collections.clear();
    sim.action_outfits.clear();
    sim.equipped_gear_outfit_action_slots.clear();
    sim.usability_watch.mark_dirty();
    drop(sim);
    publish_supplied_action_slot(state, 0)?;
    Ok(0)
}

// ── Bags ──────────────────────────────────────────────────────────────────────

pub(super) fn add_bag_item(state: &mut LuaState) -> LuaResult<u32> {
    use sim_inventory::BagItem;
    let bag = i32::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let item_id = u32::from_stack(state, 3)?;
    let stack = Option::<i32>::from_stack(state, 4)?;
    let mut sim = borrow_state_mut(state)?;
    crate::c_api::item_upgrade_eligibility::discard_location(
        &mut sim,
        crate::c_api::item_location::ItemSlot::Bag(bag, slot),
    );
    sim.inventory_mut().insert_new_bag_item(
        (bag, slot),
        BagItem {
            item_id,
            stack_count: stack.unwrap_or(1),
            hyperlink: None,
            durability: None,
            applied_transmog: None,
            owned_identity: None,
        },
    );
    drop(sim);
    publish_bag_receipt(state, bag)?;
    Ok(0)
}

/// `A_Admin.SetBagItemDurability(bag, slot, current, maximum)`; nil `maximum`
/// clears the pair. Requires an existing bag item and `current <= maximum`.
pub(super) fn set_bag_item_durability(state: &mut LuaState) -> LuaResult<u32> {
    let location = (i32::from_stack(state, 1)?, i32::from_stack(state, 2)?);
    let current = Option::<u32>::from_stack(state, 3)?;
    let maximum = Option::<u32>::from_stack(state, 4)?;
    let durability = match (current, maximum) {
        (Some(current), Some(maximum)) if maximum > 0 && current <= maximum => {
            Some((current, maximum))
        }
        (_, None) => None,
        _ => {
            return Err(rilua::runtime_error(
                "SetBagItemDurability requires 0 <= current <= maximum and maximum > 0",
            ));
        }
    };
    let mut sim = borrow_state_mut(state)?;
    let Some(item) = sim.bag_items.get_mut(&location) else {
        return Err(rilua::runtime_error(
            "SetBagItemDurability requires an item at the bag slot",
        ));
    };
    item.durability = durability;
    Ok(0)
}

pub(super) fn remove_bag_item(state: &mut LuaState) -> LuaResult<u32> {
    let bag = i32::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    crate::c_api::item_upgrade_eligibility::discard_location(
        &mut sim,
        crate::c_api::item_location::ItemSlot::Bag(bag, slot),
    );
    sim.inventory_mut().remove_bag_item((bag, slot));
    drop(sim);
    publish_bag_receipt(state, bag)?;
    Ok(0)
}

pub(super) fn clear_bags(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    crate::c_api::item_upgrade_eligibility::discard_bags(&mut sim);
    let bags: BTreeSet<i32> = sim.bag_items.keys().map(|&(bag, _)| bag).collect();
    sim.bag_items.clear();
    sim.new_bag_items.clear();
    drop(sim);
    publish_bag_receipts(state, bags)?;
    Ok(0)
}

pub(super) fn set_merchant_items(state: &mut LuaState) -> LuaResult<u32> {
    let items = match stack_val(state, 1) {
        Val::Table(items_ref) => state
            .gc
            .tables
            .get(items_ref)
            .map(|table| {
                table
                    .array_slice()
                    .iter()
                    .filter_map(|item| match item {
                        Val::Num(value) if *value > 0.0 => Some(*value as u32),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default(),
        Val::Num(value) if value > 0.0 => vec![value as u32],
        _ => Vec::new(),
    };

    borrow_state_mut(state)?.merchant_items = items;
    Ok(0)
}

pub(super) fn add_guild_bank_item(state: &mut LuaState) -> LuaResult<u32> {
    use sim_inventory::BagItem;
    let tab = i32::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let item_id = u32::from_stack(state, 3)?;
    let stack = Option::<i32>::from_stack(state, 4)?;
    borrow_state_mut(state)?.guild_bank_items.insert(
        (tab, slot),
        BagItem {
            item_id,
            stack_count: stack.unwrap_or(1),
            hyperlink: None,
            durability: None,
            applied_transmog: None,
            owned_identity: None,
        },
    );
    Ok(0)
}

pub(super) fn add_guild_bank_tab(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::state::GuildBankTab;
    let tab = GuildBankTab {
        name: String::from_stack(state, 1)?,
        icon: String::from_stack(state, 2)?,
        is_viewable: bool::from_stack(state, 3)?,
        can_deposit: bool::from_stack(state, 4)?,
        withdrawal_limit: i32::from_stack(state, 5)?,
        remaining_withdrawals: i32::from_stack(state, 6)?,
        is_filtered: bool::from_stack(state, 7)?,
    };
    borrow_state_mut(state)?.guild_bank_tabs.push(tab);
    Ok(0)
}

pub(super) fn clear_guild_bank_tabs(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.guild_bank_tabs.clear();
    Ok(0)
}

pub(super) fn set_guild_bank_tab_cost(state: &mut LuaState) -> LuaResult<u32> {
    let cost = i64::from_stack(state, 1)?;
    if cost < 0 {
        return Err(runtime_error("Guild bank tab cost must be nonnegative"));
    }
    borrow_state_mut(state)?.guild_bank_tab_cost = cost;
    fire_named_event_state(state, "GUILDBANK_UPDATE_TABS", &[]);
    Ok(0)
}

fn guild_bank_permission_values(state: &LuaState, argument: i32) -> LuaResult<Vec<i32>> {
    let Val::Table(reference) = stack_val(state, argument) else {
        return Err(runtime_error("Guild bank permissions must be tables"));
    };
    let values = state
        .gc
        .tables
        .get(reference)
        .map(|table| {
            table
                .array_slice()
                .iter()
                .filter_map(|value| match value {
                    Val::Num(number)
                        if number.is_finite()
                            && number.fract() == 0.0
                            && *number >= i32::MIN as f64
                            && *number <= i32::MAX as f64 =>
                    {
                        Some(*number as i32)
                    }
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(values)
}

pub(super) fn set_guild_bank_rank_permissions(state: &mut LuaState) -> LuaResult<u32> {
    let rank = i32::from_stack(state, 1)?;
    let money_per_day = i64::from_stack(state, 2)?;
    let can_repair = bool::from_stack(state, 5)?;
    let rights = guild_bank_permission_values(state, 3)?;
    let stacks = guild_bank_permission_values(state, 4)?;
    if !(1..=10).contains(&rank) || rights.len() != 6 || stacks.len() != 6 {
        return Err(runtime_error("Invalid guild bank rank permission input"));
    }
    if rights.iter().any(|value| !(0..=7).contains(value)) || stacks.iter().any(|value| *value < 0)
    {
        return Err(runtime_error("Invalid guild bank rank permission values"));
    }
    let permissions = GuildBankRankPermissions {
        money_per_day,
        tab_rights: rights.try_into().expect("validated six rights"),
        tab_stacks_per_day: stacks.try_into().expect("validated six stacks"),
    };
    let mut sim = borrow_state_mut(state)?;
    supply_guild_bank_permissions(&mut sim, rank, permissions, can_repair);
    drop(sim);
    fire_named_event_state(state, "GUILDBANK_UPDATE_WITHDRAWMONEY", &[]);
    fire_named_event_state(state, "GUILDBANK_UPDATE_TABS", &[]);
    Ok(0)
}

fn supply_guild_bank_permissions(
    sim: &mut crate::lua_api::SimState,
    rank: i32,
    permissions: GuildBankRankPermissions,
    can_repair: bool,
) {
    sim.guild_bank_withdraw_money_remaining = permissions.money_per_day;
    sim.world.guild_selected_rank = rank;
    sim.guild_bank_can_repair = can_repair;
    sim.world
        .guild_bank_rank_permissions
        .insert((rank - 1) as usize, permissions);
}

/// Supplies the copper amount returned by `GetGuildBankMoney()`.
/// INFERRED R88g9 (native evidence pending): a guild-money change reaches the
/// UI as `GUILDBANK_UPDATE_MONEY`, the event the original `MoneyFrame.lua:158-165`
/// GUILDBANK money type and `Blizzard_GuildBankUI.lua:21` register for.
pub(super) fn set_guild_bank_money(state: &mut LuaState) -> LuaResult<u32> {
    let copper = i64::from_stack(state, 1)?;
    borrow_state_mut(state)?.guild_bank_money = copper;
    fire_named_event_state(state, "GUILDBANK_UPDATE_MONEY", &[]);
    Ok(0)
}

pub(super) fn clear_guild_bank(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.guild_bank_items.clear();
    Ok(0)
}
