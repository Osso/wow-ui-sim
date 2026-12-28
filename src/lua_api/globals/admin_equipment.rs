//! Rilua A_Admin handlers — Equipment.
//!
//! Extracted from rilua_admin_extras.rs per the 750-line file cap and to keep
//! each sub-module focused on a single concern. The parent entry
//! point in admin.rs imports these as pub(super) and weaves
//! them into the A_Admin TableBuilder chain.

use crate::c_api::ammo_slot::is_ammo_slot;
use crate::c_api::classic_bag_slots;
use crate::lua_api::methods::{borrow_state_mut, create_string};
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::runtime_error;
use rilua::vm::state::LuaState;

// ── Equipment ─────────────────────────────────────────────────────────────────

pub(super) fn set_equipped_item_durability(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let current = u32::from_stack(state, 2)?;
    let maximum = u32::from_stack(state, 3)?;
    if !super::inventory_probes::is_equipment_slot(slot) || maximum == 0 || current > maximum {
        return Err(runtime_error(
            "A_Admin.SetEquippedItemDurability: invalid slot or durability",
        ));
    }
    let mut sim = borrow_state_mut(state)?;
    if !sim.player.equipped_items.contains_key(&slot) {
        return Err(runtime_error(
            "A_Admin.SetEquippedItemDurability: slot has no equipped item",
        ));
    }
    sim.equipped_item_durability
        .insert(slot, (current, maximum));
    drop(sim);
    super::state_backed_queries::dispatch_event_now(state, "UPDATE_INVENTORY_ALERTS", &[])?;
    Ok(0)
}

/// Finite-value check shared by the Forever defense host inputs (ui63).
/// `unit` names the argument unit in the error ("percentage" or "points").
#[cfg(feature = "client-wowforever")]
fn finite_input(state: &mut LuaState, name: &str, unit: &str) -> LuaResult<f64> {
    let value = f64::from_stack(state, 1)?;
    if !value.is_finite() {
        return Err(runtime_error(&format!("{name}: expected a finite {unit}")));
    }
    Ok(value)
}

/// INFERRED (ui63): supply the final Forever dodge chance in percentage
/// points, mirroring `SetPlayerBlockChance` for the Camelot Dodge row.
#[cfg(feature = "client-wowforever")]
pub(super) fn set_player_dodge_chance(state: &mut LuaState) -> LuaResult<u32> {
    let percent = finite_input(state, "SetPlayerDodgeChance", "percentage")?;
    if percent < 0.0 {
        return Err(runtime_error(
            "SetPlayerDodgeChance: expected a finite non-negative percentage",
        ));
    }
    borrow_state_mut(state)?.player.stats.dodge_chance = Some(percent);
    super::state_backed_queries::dispatch_event_now(state, "COMBAT_RATING_UPDATE", &[])?;
    Ok(0)
}

/// INFERRED (ui63): supply the final Forever parry chance in percentage
/// points, mirroring `SetPlayerBlockChance` for the Camelot Parry row.
#[cfg(feature = "client-wowforever")]
pub(super) fn set_player_parry_chance(state: &mut LuaState) -> LuaResult<u32> {
    let percent = finite_input(state, "SetPlayerParryChance", "percentage")?;
    if percent < 0.0 {
        return Err(runtime_error(
            "SetPlayerParryChance: expected a finite non-negative percentage",
        ));
    }
    borrow_state_mut(state)?.player.stats.parry_chance = percent;
    super::state_backed_queries::dispatch_event_now(state, "COMBAT_RATING_UPDATE", &[])?;
    Ok(0)
}

/// INFERRED (ui65): supply the Forever melee hit-chance modifier in
/// percentage points for `GetHitModifier()` (Camelot Hit row).
#[cfg(feature = "client-wowforever")]
pub(super) fn set_hit_modifier(state: &mut LuaState) -> LuaResult<u32> {
    set_hit_field(state, "SetHitModifier")
}

/// INFERRED (ui65): supply the Forever off-hand hit modifier in
/// percentage points for `GetOffhandHitModifier()`.
#[cfg(feature = "client-wowforever")]
pub(super) fn set_offhand_hit_modifier(state: &mut LuaState) -> LuaResult<u32> {
    set_hit_field(state, "SetOffhandHitModifier")
}

/// INFERRED (ui65): supply the Forever ranged hit modifier in
/// percentage points for `GetRangedHitModifier()`.
#[cfg(feature = "client-wowforever")]
pub(super) fn set_ranged_hit_modifier(state: &mut LuaState) -> LuaResult<u32> {
    set_hit_field(state, "SetRangedHitModifier")
}

/// INFERRED (ui65): supply the Forever spell hit modifier in
/// percentage points for `GetSpellHitModifier()`.
#[cfg(feature = "client-wowforever")]
pub(super) fn set_spell_hit_modifier(state: &mut LuaState) -> LuaResult<u32> {
    set_hit_field(state, "SetSpellHitModifier")
}

#[cfg(feature = "client-wowforever")]
fn set_hit_field(state: &mut LuaState, name: &str) -> LuaResult<u32> {
    let percent = finite_input(state, name, "percentage")?;
    {
        let stats = &mut borrow_state_mut(state)?.player.stats;
        match name {
            "SetHitModifier" => stats.hit_modifier = percent,
            "SetOffhandHitModifier" => stats.offhand_hit_modifier = percent,
            "SetRangedHitModifier" => stats.ranged_hit_modifier_pct = percent,
            _ => stats.spell_hit_modifier = percent,
        }
    }
    super::state_backed_queries::dispatch_event_now(state, "COMBAT_RATING_UPDATE", &[])?;
    Ok(0)
}

/// INFERRED (ui63): supply the Forever defense-skill modifier in skill
/// points (may be negative) for `UnitDefenseSkill(unit)`.
#[cfg(feature = "client-wowforever")]
pub(super) fn set_player_defense_modifier(state: &mut LuaState) -> LuaResult<u32> {
    let modifier = finite_input(state, "SetPlayerDefenseModifier", "points")?;
    borrow_state_mut(state)?.player.stats.defense_modifier = Some(modifier);
    super::state_backed_queries::dispatch_event_now(state, "COMBAT_RATING_UPDATE", &[])?;
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) fn set_player_block_chance(state: &mut LuaState) -> LuaResult<u32> {
    let percent = f64::from_stack(state, 1)?;
    if !percent.is_finite() || percent < 0.0 {
        return Err(runtime_error(
            "SetPlayerBlockChance: expected a finite non-negative percentage",
        ));
    }
    borrow_state_mut(state)?.player.stats.block_chance = percent;
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        // INFERRED (audit 52): invalidate the original Camelot stat pane.
        super::state_backed_queries::dispatch_event_now(state, "COMBAT_RATING_UPDATE", &[])?;
    }
    Ok(0)
}

pub(super) fn equip_item(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let item_id = u32::from_stack(state, 2)?;
    if is_ammo_slot(slot) {
        return supply_ammo(state, Some(item_id));
    }
    let previous = update_equipped_item(state, slot, item_id)?;
    if previous.is_none_or(|item| item.item_id != item_id)
        && crate::c_api::world_loot_object::is_equippable_spell_slot(slot)
    {
        super::state_backed_queries::dispatch_event_now(
            state,
            "PLAYER_EQUIPED_SPELLS_CHANGED",
            &[],
        )?;
    }
    publish_supplied_equipment(state)
}

/// Ammo is a choice of an item in the bags, not a worn item.
/// INFERRED: the stock character window refreshes the slot on `UNIT_INVENTORY_CHANGED`.
fn supply_ammo(state: &mut LuaState, item_id: Option<u32>) -> LuaResult<u32> {
    borrow_state_mut(state)?.player.ammo_item_id = item_id;
    let unit = create_string(state, "player");
    super::state_backed_queries::dispatch_event_now(state, "UNIT_INVENTORY_CHANGED", &[unit])?;
    Ok(0)
}

fn publish_supplied_equipment(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::owned_stock::publish_owned_counts(state)?;
    super::state_backed_queries::dispatch_event_now(state, "UPDATE_INVENTORY_ALERTS", &[])?;
    Ok(0)
}

fn update_equipped_item(
    state: &mut LuaState,
    slot: i32,
    item_id: u32,
) -> LuaResult<Option<crate::lua_api::state_types::EquippedItem>> {
    use crate::lua_api::state_types::EquippedItem;
    let mut st = borrow_state_mut(state)?;
    crate::c_api::item_upgrade_eligibility::discard_location(
        &mut st,
        crate::c_api::item_location::ItemSlot::Equipment(slot),
    );
    let item = EquippedItem::new(item_id);
    let previous = st.player.equipped_items.insert(slot, item);
    st.equipped_item_tooltip_guids.remove(&slot);
    if previous.as_ref().is_none_or(|item| item.item_id != item_id) {
        st.equipped_item_durability.remove(&slot);
    }
    recompute_stats(&mut st);
    Ok(previous)
}

/// Recompute derived stats, preserving Forever defense inputs (ui63).
/// Other profiles keep the plain `compute` replacement.
fn recompute_stats(st: &mut crate::lua_api::state::SimState) {
    #[cfg(feature = "client-wowforever")]
    st.player.stats.recompute_preserving_defense_inputs(
        &st.player.equipped_items,
        &st.item_overrides,
        st.player.class_index,
    );
    #[cfg(not(feature = "client-wowforever"))]
    {
        use crate::lua_api::state_types::CharacterStats;
        st.player.stats = CharacterStats::compute(
            &st.player.equipped_items,
            &st.item_overrides,
            st.player.class_index,
        );
    }
}

pub(super) fn unequip_item(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    if is_ammo_slot(slot) {
        return supply_ammo(state, None);
    }
    let mut st = borrow_state_mut(state)?;
    crate::c_api::item_upgrade_eligibility::discard_location(
        &mut st,
        crate::c_api::item_location::ItemSlot::Equipment(slot),
    );
    // A bag in a bag slot leaves its container too; one with contents stays.
    if let Some(bag) = classic_bag_slots::bag_of_slot(&st, slot) {
        classic_bag_slots::take_bag(&mut st, bag);
        drop(st);
        return publish_supplied_equipment(state);
    }
    let previous = st.player.equipped_items.remove(&slot);
    st.equipped_item_tooltip_guids.remove(&slot);
    st.equipped_item_durability.remove(&slot);
    recompute_stats(&mut st);
    drop(st);
    if previous.is_some() && crate::c_api::world_loot_object::is_equippable_spell_slot(slot) {
        super::state_backed_queries::dispatch_event_now(
            state,
            "PLAYER_EQUIPED_SPELLS_CHANGED",
            &[],
        )?;
    }
    publish_supplied_equipment(state)
}

/// Supply or clear the opaque GUID used by one equipped-copy tooltip request.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) fn set_equipped_item_guid(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let guid = Option::<String>::from_stack(state, 2)?;
    if guid.as_ref().is_some_and(|guid| guid.is_empty()) {
        return Err(rilua::runtime_error(
            "A_Admin.SetEquippedItemGUID: guid must be a nonempty string or nil",
        ));
    }
    let mut sim = borrow_state_mut(state)?;
    if !sim.player.equipped_items.contains_key(&slot) {
        return Err(rilua::runtime_error(
            "A_Admin.SetEquippedItemGUID: equipment slot has no item",
        ));
    }
    match guid {
        Some(guid) => {
            sim.equipped_item_tooltip_guids.insert(slot, guid);
        }
        None => {
            sim.equipped_item_tooltip_guids.remove(&slot);
        }
    }
    Ok(0)
}
