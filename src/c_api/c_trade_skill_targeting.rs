//! Host observations for recipe targeting, reagent eligibility and tooltip text.
//! Retail TradeSkillUIDocumentation.lua:209, 227, 257, 303, 409, 573, 589,
//! 770, 810, 1048; Forever:224, 242, 272, 318, 424, 588, 604, 785, 825, 1063.
use super::{array_entry, number, rooted_table, text};
use crate::c_api::crafting_input::{integer, read_allocations, read_array, read_identity};
use crate::c_api::crafting_reagents::{CraftingReagent, CraftingReagentInfo};
use crate::c_api::item_spell::{item_guid_for_bag_slot, item_link_for_id};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, val_to_string};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use std::collections::{BTreeSet, HashMap};

type Allocations = Vec<CraftingReagentInfo>;
type BonusKey = (i32, i32, Allocations, Option<String>);
type EnchantKey = (i32, Option<Allocations>);

#[derive(Debug, Clone, Default)]
pub struct TargetingInputs {
    pub original_abilities: HashMap<String, i32>,
    recraft_items: HashMap<i32, Vec<String>>,
    enchant_items: HashMap<EnchantKey, Vec<String>>,
    hide_unowned: HashMap<i32, (bool, bool)>,
    salvage_items: HashMap<i32, Vec<i32>>,
    slot_status: HashMap<(i32, i32, i32), (bool, String)>,
    difficulty: HashMap<(i32, Allocations), String>,
    bonuses: HashMap<BonusKey, Vec<String>>,
    recraft_validity: HashMap<(String, CraftingReagent), bool>,
}

fn supported() -> bool {
    matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever)
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !supported() {
        return Ok(());
    }
    let ns = crate::c_api::ensure_namespace(state, "C_TradeSkillUI")?;
    for (name, method) in [
        (
            "GetOriginalCraftRecipeID",
            original_recipe as fn(&mut LuaState) -> LuaResult<u32>,
        ),
        ("GetRecraftItems", recraft_items),
        ("DoesRecraftingRecipeAcceptItem", recraft_accepts),
        ("GetEnchantItems", enchant_items),
        ("GetHideUnownedFlags", hide_unowned),
        ("GetSalvagableItemIDs", salvage_items),
        ("GetCraftingTargetItems", crafting_targets),
        ("GetReagentSlotStatus", slot_status),
        ("GetReagentDifficultyText", difficulty_text),
        ("GetCraftingReagentBonusText", bonus_text),
        ("IsRecraftReagentValid", recraft_validity),
    ] {
        table_set_rust_fn_static(state, ns, name, method)?;
    }
    Ok(())
}

pub(crate) fn register_admin(b: TableBuilder) -> LuaResult<TableBuilder> {
    if !supported() {
        return Ok(b);
    }
    b.set_function("SetRecraftEligibleItems", set_recraft_items)?
        .set_function("SetEnchantEligibleItems", set_enchant_items)?
        .set_function("SetRecipeHideUnownedFlags", set_hide_unowned)?
        .set_function("SetRecipeSalvageItems", set_salvage_items)?
        .set_function("SetCraftingReagentSlotStatus", set_slot_status)?
        .set_function("SetCraftingReagentDifficulty", set_difficulty)?
        .set_function("SetCraftingReagentBonus", set_bonus)?
        .set_function("SetRecraftReagentValidity", set_recraft_validity)
}

fn text_array(state: &mut LuaState, values: &[String]) -> Val {
    let table = rooted_table(state);
    for (index, value) in values.iter().enumerate() {
        let value = create_string(state, value);
        array_entry(state, table, index, value);
    }
    table
}

fn read_text_array(state: &LuaState, index: i32) -> LuaResult<Vec<String>> {
    read_array(state, stack_val(state, index))?
        .into_iter()
        .map(|value| {
            val_to_string(state, value).ok_or_else(|| runtime_error("expected string in array"))
        })
        .collect()
}

fn read_ids(state: &LuaState, index: i32) -> LuaResult<Vec<i32>> {
    read_array(state, stack_val(state, index))?
        .into_iter()
        .map(|value| integer(value, "itemID", 1))
        .collect()
}

fn original_recipe(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let inputs = &sim.crafting.reagents;
    let recipe = inputs.original_recipe_ids.get(&guid).copied();
    let ability = inputs.targeting.original_abilities.get(&guid).copied();
    drop(sim);
    state.push(recipe.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    state.push(ability.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(2)
}

fn recraft_items(state: &mut LuaState) -> LuaResult<u32> {
    let recipe = Option::<i32>::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let items = &sim.crafting.reagents.targeting.recraft_items;
    let result = match recipe {
        Some(id) => items.get(&id).cloned().unwrap_or_default(),
        None => items
            .values()
            .flatten()
            .cloned()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect(),
    };
    drop(sim);
    let table = text_array(state, &result);
    state.push(table);
    Ok(1)
}

fn set_recraft_items(state: &mut LuaState) -> LuaResult<u32> {
    let recipe = i32::from_stack(state, 1)?;
    let items = read_text_array(state, 2)?;
    borrow_state_mut(state)?
        .crafting
        .reagents
        .targeting
        .recraft_items
        .insert(recipe, items);
    Ok(0)
}

fn enchant_key(state: &mut LuaState) -> LuaResult<EnchantKey> {
    let recipe = i32::from_stack(state, 1)?;
    let value = stack_val(state, 2);
    let reagents = if matches!(value, Val::Nil) {
        None
    } else {
        Some(read_allocations(state, value)?)
    };
    Ok((recipe, reagents))
}

fn enchant_items(state: &mut LuaState) -> LuaResult<u32> {
    let key = enchant_key(state)?;
    let result = borrow_state(state)?
        .crafting
        .reagents
        .targeting
        .enchant_items
        .get(&key)
        .cloned()
        .unwrap_or_default();
    let table = text_array(state, &result);
    state.push(table);
    Ok(1)
}

fn set_enchant_items(state: &mut LuaState) -> LuaResult<u32> {
    let key = enchant_key(state)?;
    let items = read_text_array(state, 3)?;
    borrow_state_mut(state)?
        .crafting
        .reagents
        .targeting
        .enchant_items
        .insert(key, items);
    Ok(0)
}

fn hide_unowned(state: &mut LuaState) -> LuaResult<u32> {
    let recipe = i32::from_stack(state, 1)?;
    let (cannot_modify, always_show) = borrow_state(state)?
        .crafting
        .reagents
        .targeting
        .hide_unowned
        .get(&recipe)
        .copied()
        .unwrap_or_default();
    state.push(Val::Bool(cannot_modify));
    state.push(Val::Bool(always_show));
    Ok(2)
}

fn set_hide_unowned(state: &mut LuaState) -> LuaResult<u32> {
    let recipe = i32::from_stack(state, 1)?;
    let cannot_modify = bool::from_stack(state, 2)?;
    let always_show = bool::from_stack(state, 3)?;
    borrow_state_mut(state)?
        .crafting
        .reagents
        .targeting
        .hide_unowned
        .insert(recipe, (cannot_modify, always_show));
    Ok(0)
}

fn salvage_items(state: &mut LuaState) -> LuaResult<u32> {
    let recipe = i32::from_stack(state, 1)?;
    let ids = borrow_state(state)?
        .crafting
        .reagents
        .targeting
        .salvage_items
        .get(&recipe)
        .cloned()
        .unwrap_or_default();
    let table = rooted_table(state);
    for (index, id) in ids.into_iter().enumerate() {
        array_entry(state, table, index, Val::Num(f64::from(id)));
    }
    state.push(table);
    Ok(1)
}

fn set_salvage_items(state: &mut LuaState) -> LuaResult<u32> {
    let recipe = i32::from_stack(state, 1)?;
    let ids = read_ids(state, 2)?;
    borrow_state_mut(state)?
        .crafting
        .reagents
        .targeting
        .salvage_items
        .insert(recipe, ids);
    Ok(0)
}

struct TargetItem {
    id: i32,
    guid: String,
    quantity: i32,
    link: Option<String>,
}

fn carried_targets(state: &LuaState, ids: &[i32]) -> LuaResult<Vec<TargetItem>> {
    let sim = borrow_state(state)?;
    let mut locations: Vec<_> = sim
        .bag_items
        .iter()
        .filter(|((bag, _), item)| {
            (0..=5).contains(bag) && ids.contains(&(item.item_id as i32)) && item.stack_count > 0
        })
        .collect();
    locations.sort_by_key(|(location, _)| **location);
    Ok(locations
        .into_iter()
        .map(|(&(bag, slot), item)| TargetItem {
            id: item.item_id as i32,
            guid: item_guid_for_bag_slot(bag, slot, item.item_id),
            quantity: item.stack_count,
            link: item
                .hyperlink
                .clone()
                .or_else(|| item_link_for_id(item.item_id)),
        })
        .collect())
}

fn crafting_targets(state: &mut LuaState) -> LuaResult<u32> {
    let ids = read_ids(state, 1)?;
    let targets = carried_targets(state, &ids)?;
    let table = rooted_table(state);
    for (index, target) in targets.iter().enumerate() {
        let row = rooted_table(state);
        number(state, row, "itemID", target.id);
        number(state, row, "quantity", target.quantity);
        text(state, row, "itemGUID", &target.guid);
        if let Some(link) = &target.link {
            text(state, row, "hyperlink", link);
        }
        array_entry(state, table, index, row);
    }
    state.push(table);
    Ok(1)
}

fn slot_key(state: &LuaState) -> LuaResult<(i32, i32, i32)> {
    Ok((
        i32::from_stack(state, 1)?,
        i32::from_stack(state, 2)?,
        i32::from_stack(state, 3)?,
    ))
}

fn slot_status(state: &mut LuaState) -> LuaResult<u32> {
    let key = slot_key(state)?;
    let (locked, reason) = borrow_state(state)?
        .crafting
        .reagents
        .targeting
        .slot_status
        .get(&key)
        .cloned()
        .unwrap_or_default();
    state.push(Val::Bool(locked));
    let reason = create_string(state, &reason);
    state.push(reason);
    Ok(2)
}

fn set_slot_status(state: &mut LuaState) -> LuaResult<u32> {
    let key = slot_key(state)?;
    let locked = bool::from_stack(state, 4)?;
    let reason = String::from_stack(state, 5)?;
    borrow_state_mut(state)?
        .crafting
        .reagents
        .targeting
        .slot_status
        .insert(key, (locked, reason));
    Ok(0)
}

fn difficulty_key(state: &mut LuaState) -> LuaResult<(i32, Allocations)> {
    let index = i32::from_stack(state, 1)?;
    let reagents = read_allocations(state, stack_val(state, 2))?;
    Ok((index, reagents))
}

fn difficulty_text(state: &mut LuaState) -> LuaResult<u32> {
    let key = difficulty_key(state)?;
    let value = borrow_state(state)?
        .crafting
        .reagents
        .targeting
        .difficulty
        .get(&key)
        .cloned()
        .unwrap_or_default();
    let text = create_string(state, &value);
    state.push(text);
    Ok(1)
}

fn set_difficulty(state: &mut LuaState) -> LuaResult<u32> {
    let key = difficulty_key(state)?;
    let value = String::from_stack(state, 3)?;
    borrow_state_mut(state)?
        .crafting
        .reagents
        .targeting
        .difficulty
        .insert(key, value);
    Ok(0)
}

fn bonus_key(state: &mut LuaState) -> LuaResult<BonusKey> {
    let recipe = i32::from_stack(state, 1)?;
    let index = i32::from_stack(state, 2)?;
    let reagents = read_allocations(state, stack_val(state, 3))?;
    let guid = Option::<String>::from_stack(state, 4)?;
    Ok((recipe, index, reagents, guid))
}

fn bonus_text(state: &mut LuaState) -> LuaResult<u32> {
    let key = bonus_key(state)?;
    let value = borrow_state(state)?
        .crafting
        .reagents
        .targeting
        .bonuses
        .get(&key)
        .cloned()
        .unwrap_or_default();
    let table = text_array(state, &value);
    state.push(table);
    Ok(1)
}

fn set_bonus(state: &mut LuaState) -> LuaResult<u32> {
    let key = bonus_key(state)?;
    let value = read_text_array(state, 5)?;
    borrow_state_mut(state)?
        .crafting
        .reagents
        .targeting
        .bonuses
        .insert(key, value);
    Ok(0)
}

fn recraft_key(state: &mut LuaState) -> LuaResult<(String, CraftingReagent)> {
    let guid = String::from_stack(state, 1)?;
    let reagent = read_identity(state, stack_val(state, 2))?;
    Ok((guid, reagent))
}

fn recraft_validity(state: &mut LuaState) -> LuaResult<u32> {
    let key = recraft_key(state)?;
    let valid = borrow_state(state)?
        .crafting
        .reagents
        .targeting
        .recraft_validity
        .get(&key)
        .copied()
        .unwrap_or(false);
    state.push(Val::Bool(valid));
    Ok(1)
}

fn set_recraft_validity(state: &mut LuaState) -> LuaResult<u32> {
    let key = recraft_key(state)?;
    let valid = bool::from_stack(state, 3)?;
    borrow_state_mut(state)?
        .crafting
        .reagents
        .targeting
        .recraft_validity
        .insert(key, valid);
    Ok(0)
}

fn recraft_accepts(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::table_get;
    let location = stack_val(state, 1);
    let recipe = i32::from_stack(state, 2)?;
    let bag = integer(table_get(state, location, "bagID"), "bagID", 0).ok();
    let slot = integer(table_get(state, location, "slotIndex"), "slotIndex", 1).ok();
    let sim = borrow_state(state)?;
    let accepted = bag
        .zip(slot)
        .and_then(|(bag, slot)| {
            let (id, _) = sim.get_bag_item(bag, slot)?;
            Some(item_guid_for_bag_slot(bag, slot, id))
        })
        .is_some_and(|guid| {
            sim.crafting
                .reagents
                .targeting
                .recraft_items
                .get(&recipe)
                .is_some_and(|items| items.contains(&guid))
        });
    drop(sim);
    state.push(Val::Bool(accepted));
    Ok(1)
}
