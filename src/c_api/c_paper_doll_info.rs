use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::globals::inventory_slot;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const MAX_ARMOR_EFFECTIVENESS: f64 = 0.85;
const LOW_LEVEL_ARMOR_BASE: f64 = 400.0;
const LOW_LEVEL_ARMOR_PER_LEVEL: f64 = 85.0;
const HIGH_LEVEL_ARMOR_PER_LEVEL: f64 = 467.5;
const HIGH_LEVEL_ARMOR_OFFSET: f64 = 22_167.5;
const HIGH_LEVEL_ARMOR_FORMULA_MIN_LEVEL: f64 = 60.0;

pub(crate) fn register_c_paper_doll_info_surface(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_PaperDollInfo")?;
    register_stats(state, ns)?;
    #[cfg(any(
        feature = "client-retail",
        feature = "client-wowforever",
        feature = "client-mists"
    ))]
    super::c_pvp::rating_observations::register_inspected(state, ns)?;
    register_inventory_queries(state, ns)?;
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    ) {
        table_set_rust_fn_static(
            state,
            ns,
            "GetInspectAzeriteItemEmpoweredChoices",
            inspect_azerite_choices,
        )?;
    }
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    ) {
        // Retail PaperDollInfoDocumentation.lua:258; Forever:267.
        table_set_rust_fn_static(state, ns, "OffhandHasShield", offhand_has_shield)?;
    }
    #[cfg(modern_retail_api)]
    register_cursor_queries(state, ns)?;
    Ok(())
}

fn register_stats(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        table_set_rust_fn_static(state, ns, "GetMinItemLevel", get_min_item_level)?;
    }
    table_set_rust_fn_static(state, ns, "GetArmorEffectiveness", get_armor_effectiveness)?;
    table_set_rust_fn_static(
        state,
        ns,
        "GetArmorEffectivenessAgainstTarget",
        get_armor_effectiveness_against_target,
    )?;
    table_set_rust_fn_static(state, ns, "GetStaggerPercentage", get_stagger_percentage)?;
    #[cfg(not(feature = "client-wrath"))]
    table_set_rust_fn_static(state, ns, "OffhandHasWeapon", offhand_has_weapon)?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    use super::scenario_observations::inspect_guild::query as get_inspect_guild_info;
    table_set_rust_fn_static(state, ns, "GetInspectGuildInfo", get_inspect_guild_info)
}

fn register_inventory_queries(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    if cfg!(any(
        feature = "retail-12-1-0",
        feature = "client-wowforever"
    )) {
        register_inventory_slot_methods(state, ns)?;
        table_set_rust_fn_static(
            state,
            ns,
            "GetTemporaryEnchantmentInfo",
            get_temporary_enchantment_info,
        )?;
    }
    table_set_rust_fn_static(
        state,
        ns,
        "IsInventorySlotEnabled",
        is_inventory_slot_enabled,
    )?;
    #[cfg(feature = "temporary-enchant-cancel")]
    table_set_rust_fn_static(
        state,
        ns,
        "CancelTemporaryEnchantment",
        cancel_temporary_enchantment,
    )?;
    Ok(())
}

#[cfg(modern_retail_api)]
fn register_cursor_queries(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(
            state,
            ns,
            "CanAutoEquipCursorItem",
            crate::c_api::item_spell::cursor_slot_compatibility::can_auto_equip_cursor_item,
        )?;
        // Retail 12.1.5 PaperDollInfoDocumentation.lua:20; PTR/Forever :41.
        let name = if ACTIVE == ClientProfile::Retail {
            "CanCursorCanGoInSlot"
        } else {
            "CursorCanGoInSlot"
        };
        table_set_rust_fn_static(
            state,
            ns,
            name,
            crate::c_api::item_spell::cursor_slot_compatibility::can_cursor_go_in_slot,
        )?;
    }
    Ok(())
}

// VERIFIED R88h164: the current player's signed integer field is absent at zero.
fn get_min_item_level(state: &mut LuaState) -> LuaResult<u32> {
    let (present, floor) = {
        let sim = borrow_state(state)?;
        (sim.player.present, sim.player.minimum_item_level)
    };
    let value = if present && floor != 0 {
        Val::Num(f64::from(floor))
    } else {
        Val::Nil
    };
    state.push(value);
    Ok(1)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        return Ok(builder);
    }
    let builder = builder.set_function("SetMinimumItemLevel", supply_minimum_item_level)?;
    // The only reader, GetInspectAzeriteItemEmpoweredChoices, is published on
    // Retail and WowForever only (above); do not publish the writer on other
    // profiles.
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    ) {
        builder.set_function("SetInspectedAzeritePowers", supply_azerite_powers)
    } else {
        Ok(builder)
    }
}

fn supply_minimum_item_level(state: &mut LuaState) -> LuaResult<u32> {
    let floor = Option::<i32>::from_stack(state, 1)?.unwrap_or(0);
    borrow_state_mut(state)?.player.minimum_item_level = floor;
    Ok(0)
}

/// Weapon enchant index for the main-hand (16), off-hand (17), or ranged (18)
/// inventory slot.
fn weapon_enchant_slot(inventory_slot: i32) -> Option<usize> {
    match inventory_slot {
        16 => Some(0),
        17 => Some(1),
        18 => Some(2),
        _ => None,
    }
}

/// Removes temporary enchants from a weapon slot; permanent enchants and other
/// slots are untouched. INFERRED: a removal reports WEAPON_ENCHANT_CHANGED.
#[cfg(feature = "temporary-enchant-cancel")]
fn cancel_temporary_enchantment(state: &mut LuaState) -> LuaResult<u32> {
    let Some(weapon_slot) = weapon_enchant_slot(i32::from_stack(state, 1)?) else {
        return Ok(0);
    };
    let removed = {
        let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
        let enchants = &mut sim.weapon_enchants[weapon_slot];
        let before = enchants.len();
        enchants.retain(|enchant| {
            enchant.enchant_type != super::weapon_enchants::TEMPORARY_ENCHANT_TYPE
        });
        enchants.len() != before
    };
    if removed {
        crate::lua_api::script_helpers::fire_named_event_state(
            state,
            "WEAPON_ENCHANT_CHANGED",
            &[],
        );
    }
    Ok(0)
}

/// `TemporaryItemEnchantInfo` for the slot's temporary enchant, or nothing.
/// INFERRED: enchants without remaining time have no expiration time.
fn get_temporary_enchantment_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(weapon_slot) = weapon_enchant_slot(i32::from_stack(state, 1)?) else {
        return Ok(0);
    };
    let enchant = borrow_state(state)?.weapon_enchants[weapon_slot]
        .iter()
        .find(|enchant| enchant.enchant_type == super::weapon_enchants::TEMPORARY_ENCHANT_TYPE)
        .cloned();
    let Some(enchant) = enchant else {
        return Ok(0);
    };
    let info = crate::lua_api::methods::create_table(state);
    for (key, value) in [
        ("enchantID", f64::from(enchant.enchant_id)),
        ("remainingTimeMs", enchant.time_left),
        ("chargesRemaining", f64::from(enchant.charges)),
    ] {
        crate::lua_api::methods::table_set(state, info, key, Val::Num(value));
    }
    crate::lua_api::methods::table_set(
        state,
        info,
        "hasExpirationTime",
        Val::Bool(enchant.time_left > 0.0),
    );
    state.push(info);
    Ok(1)
}

fn register_inventory_slot_methods(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        ns,
        "GetInventorySlotInfo",
        inventory_slot::get_inventory_slot_info,
    )?;
    table_set_rust_fn_static(
        state,
        ns,
        "GetInventorySlotInfoForInvSlot",
        get_inventory_slot_info_for_inv_slot,
    )
}

fn get_inventory_slot_info_for_inv_slot(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED: Retail PaperDollInfoDocumentation.lua:173; Forever :182.
    let Val::Num(id) = stack_val(state, 1) else {
        return Ok(0);
    };
    let Some((name, icon)) = inventory_slot::lookup_numeric_slot(id) else {
        return Ok(0);
    };
    let slot_name = crate::lua_api::methods::create_string_static(state, name);
    state.push(Val::Num(id));
    state.push(Val::Num(f64::from(icon)));
    state.push(Val::Bool(false));
    state.push(slot_name);
    Ok(4)
}

fn get_armor_effectiveness(state: &mut LuaState) -> LuaResult<u32> {
    let armor = f64::from_stack(state, 1)?;
    let attacker_level = f64::from_stack(state, 2)?;
    state.push(Val::Num(armor_effectiveness(armor, attacker_level)));
    Ok(1)
}

fn get_armor_effectiveness_against_target(state: &mut LuaState) -> LuaResult<u32> {
    let armor = f64::from_stack(state, 1)?;
    let target_level = borrow_state(state)?
        .current_target
        .as_ref()
        .map(|target| target.level as f64);
    let Some(target_level) = target_level else {
        return Ok(0);
    };

    state.push(Val::Num(armor_effectiveness(armor, target_level)));
    Ok(1)
}

const OFFHAND_SLOT: i32 = 17;

fn offhand_has_shield(state: &mut LuaState) -> LuaResult<u32> {
    // ItemClass.Armor, ItemArmorSubclass.Shield; native classification: R88h139.
    const ARMOR_CLASS: u8 = 4;
    const SHIELD_SUBCLASS: u8 = 6;
    let sim = borrow_state(state)?;
    let offhand = sim
        .player
        .equipped_items
        .get(&OFFHAND_SLOT)
        .and_then(|item| crate::items::get_item(item.item_id));
    let has_shield = sim.player.present
        && offhand.is_some_and(|item| {
            item.item_class == Some(ARMOR_CLASS) && item.item_subclass == Some(SHIELD_SUBCLASS)
        });
    drop(sim);
    state.push(Val::Bool(has_shield));
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
fn offhand_has_weapon(state: &mut LuaState) -> LuaResult<u32> {
    const WEAPON_INVENTORY_TYPES: [u8; 4] = [13, 17, 21, 22];
    let item_id = borrow_state(state)?
        .player
        .equipped_items
        .get(&OFFHAND_SLOT)
        .map(|item| item.item_id);
    let is_weapon = item_id
        .and_then(crate::items::get_item)
        .is_some_and(|item| WEAPON_INVENTORY_TYPES.contains(&item.inventory_type));
    state.push(Val::Bool(is_weapon));
    Ok(1)
}

fn get_stagger_percentage(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let percentage = if cfg!(any(
        feature = "client-retail",
        feature = "client-wowforever"
    )) && matches!(unit.as_str(), "player" | "self")
    {
        let player = &borrow_state(state)?.player;
        if player.health_max > 0 {
            player.stagger_amount / f64::from(player.health_max) * 100.0
        } else {
            0.0
        }
    } else {
        0.0
    };

    // INFERRED R88ch: target-relative stagger has no supplied model.
    state.push(Val::Num(percentage));
    state.push(Val::Nil);
    Ok(2)
}

fn is_inventory_slot_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let name = match stack_val(state, 1) {
        Val::Str(s) => state
            .gc
            .string_arena
            .get(s)
            .and_then(|lua_str| std::str::from_utf8(lua_str.data()).ok())
            .map(str::to_owned),
        _ => None,
    };

    let enabled = name
        .as_deref()
        .and_then(inventory_slot::lookup_slot)
        .is_some();
    state.push(Val::Bool(enabled));
    Ok(1)
}

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
fn get_inspect_guild_info(state: &mut LuaState) -> LuaResult<u32> {
    let guild = {
        let sim = borrow_state(state)?;
        sim.world
            .guild_name
            .as_ref()
            .map(|name| (name.clone(), sim.world.guild_num_members))
    };

    let Some((name, members)) = guild else {
        return Ok(0);
    };

    state.push(Val::Num(0.0));
    state.push(Val::Num(members as f64));
    let name = crate::lua_api::methods::create_string(state, &name);
    state.push(name);
    Ok(3)
}

fn armor_effectiveness(armor: f64, attacker_level: f64) -> f64 {
    if armor <= 0.0 {
        return 0.0;
    }

    let mitigation_constant = armor_mitigation_constant(attacker_level);
    (armor / (armor + mitigation_constant)).clamp(0.0, MAX_ARMOR_EFFECTIVENESS)
}

fn armor_mitigation_constant(attacker_level: f64) -> f64 {
    let level = attacker_level.max(1.0);
    if level < HIGH_LEVEL_ARMOR_FORMULA_MIN_LEVEL {
        return LOW_LEVEL_ARMOR_BASE + LOW_LEVEL_ARMOR_PER_LEVEL * level;
    }

    (HIGH_LEVEL_ARMOR_PER_LEVEL * level - HIGH_LEVEL_ARMOR_OFFSET).max(1.0)
}

fn supply_azerite_powers(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let powers = read_power_ids(state, 3)?;
    let mut sim = borrow_state_mut(state)?;
    if powers.is_empty() {
        sim.inspected_azerite_powers.remove(&(unit, slot));
    } else {
        sim.inspected_azerite_powers.insert((unit, slot), powers);
    }
    Ok(0)
}

fn read_power_ids(state: &mut LuaState, index: i32) -> LuaResult<Vec<u32>> {
    let Val::Table(list) = stack_val(state, index) else {
        return Err(rilua::runtime_error(
            "inspected azerite powers require a table",
        ));
    };
    let count = list_table_len(state, list)?;
    (1..=count)
        .map(|position| read_power_id(state, list, position))
        .collect()
}

fn list_table_len(
    state: &LuaState,
    list: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<usize> {
    let table = state
        .gc
        .tables
        .get(list)
        .ok_or_else(|| rilua::runtime_error("invalid azerite power list"))?;
    Ok(table.len(&state.gc.string_arena))
}

fn read_power_id(
    state: &LuaState,
    list: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    position: usize,
) -> LuaResult<u32> {
    let row = state
        .gc
        .tables
        .get(list)
        .ok_or_else(|| rilua::runtime_error("invalid azerite power list"))?
        .get_int(position as i64);
    let Val::Num(value) = row else {
        return Err(rilua::runtime_error(
            "inspected azerite powers require numbers",
        ));
    };
    u32::try_from(value as i32)
        .ok()
        .filter(|id| *id as f64 == value)
        .ok_or_else(|| rilua::runtime_error("inspected azerite power out of range"))
}

// PaperDollInfoDocumentation.lua:78. INFERRED supplied choices for the unit/slot.
fn inspect_azerite_choices(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let powers = borrow_state(state)?
        .inspected_azerite_powers
        .get(&(unit, slot))
        .cloned();
    let Some(powers) = powers else {
        return Ok(0);
    };
    let result = crate::lua_api::methods::create_table(state);
    for (index, power) in powers.into_iter().enumerate() {
        super::helpers::set_table_array(
            state,
            result,
            index as i64 + 1,
            Val::Num(f64::from(power)),
        );
    }
    state.push(result);
    Ok(1)
}
