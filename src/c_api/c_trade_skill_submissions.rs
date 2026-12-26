//! INFERRED: pending client-side crafting and profession-respec requests.
//! Server validation, crafting outcomes and specialization refunds are supplied externally.
use std::collections::{HashMap, HashSet};

use super::read_field;
use crate::c_api::crafting_input::{integer, read_allocations, read_array, read_identity};
use crate::c_api::crafting_reagents::{CraftingReagentInfo, ItemSlotModification};
use crate::c_api::item_location::{ItemSlot, read_numeric_item_slot};
use crate::c_api::item_spell::{item_guid_for_bag_slot, parse_item_guid};
use crate::lua_api::globals::profession_data::is_recipe_known;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CraftTarget {
    Enchant {
        recipe: i32,
        casts: i32,
        item: Option<String>,
    },
    Salvage {
        recipe: i32,
        casts: i32,
        item: String,
    },
    Recraft {
        item: String,
    },
    RecraftOrder {
        order: String,
        item: String,
    },
}

#[derive(Debug, Clone)]
pub struct CraftRequest {
    pub target: CraftTarget,
    pub allocations: Option<Vec<CraftingReagentInfo>>,
    pub removed_modifications: Option<Vec<ItemSlotModification>>,
    pub concentration: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RespecDecision {
    Confirm(i32),
    Cancel(i32),
}

#[derive(Debug, Clone, Default)]
pub struct SubmissionState {
    respec: Option<(i32, bool)>,
    respec_decision_start: usize,
    nearby: HashSet<i32>,
    /// Incoming crafter orders, independent of locally placed customer orders.
    recraft_order_targets: HashMap<String, String>,
    pub pending_respec: Vec<RespecDecision>,
    pub pending_crafts: Vec<CraftRequest>,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = crate::c_api::ensure_namespace(state, "C_TradeSkillUI")?;
    for (name, method) in [
        (
            "CheckRespecNPC",
            check_respec as fn(&mut LuaState) -> LuaResult<u32>,
        ),
        ("ConfirmProfessionRespec", confirm_respec),
        ("CancelProfessionRespec", cancel_respec),
        ("IsNearProfessionSpellFocus", near_focus),
        ("CraftEnchant", enchant),
        ("CraftSalvage", salvage),
        ("DoesRecraftingRecipeAcceptItem", accepts_recraft),
        ("RecraftRecipe", recraft),
        ("RecraftRecipeForOrder", recraft_order),
    ] {
        table_set_rust_fn_static(state, ns, name, method)?;
    }
    Ok(())
}

pub(crate) fn register_admin(b: TableBuilder) -> LuaResult<TableBuilder> {
    b.set_function("SetProfessionRespecContext", set_respec)?
        .set_function("SetRecraftOrderTarget", set_order_target)?
        .set_function("GetSubmittedProfessionRespec", submitted_respec)?
        .set_function("SetNearProfessionSpellFocus", set_near_focus)
}

fn set_respec(state: &mut LuaState) -> LuaResult<u32> {
    let config = Option::<i32>::from_stack(state, 1)?;
    let nearby = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    let session = &mut sim.crafting.submissions;
    session.respec = config.map(|id| (id, nearby));
    session.respec_decision_start = session.pending_respec.len();
    Ok(0)
}

fn check_respec(state: &mut LuaState) -> LuaResult<u32> {
    let nearby = borrow_state(state)?
        .crafting
        .submissions
        .respec
        .is_some_and(|(_, nearby)| nearby);
    push_bool(state, nearby)
}

fn confirm_respec(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let session = &mut sim.crafting.submissions;
    if let Some((id, true)) = session.respec {
        session.respec = None;
        session.pending_respec.push(RespecDecision::Confirm(id));
    }
    Ok(0)
}

fn cancel_respec(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let session = &mut sim.crafting.submissions;
    if let Some((id, _)) = session.respec.take() {
        session.pending_respec.push(RespecDecision::Cancel(id));
    }
    Ok(0)
}

fn submitted_respec(state: &mut LuaState) -> LuaResult<u32> {
    let submitted = {
        let sim = borrow_state(state)?;
        let session = &sim.crafting.submissions;
        match session.pending_respec.get(session.respec_decision_start) {
            Some(RespecDecision::Confirm(id)) => Val::Num(f64::from(*id)),
            _ => Val::Nil,
        }
    };
    state.push(submitted);
    Ok(1)
}

fn near_focus(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let near = borrow_state(state)?
        .crafting
        .submissions
        .nearby
        .contains(&id);
    push_bool(state, near)
}

fn set_near_focus(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let near = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    let nearby = &mut sim.crafting.submissions.nearby;
    if near {
        nearby.insert(id);
    } else {
        nearby.remove(&id);
    }
    Ok(0)
}

fn set_order_target(state: &mut LuaState) -> LuaResult<u32> {
    let order = String::from_stack(state, 1)?;
    let item = Option::<String>::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    let targets = &mut sim.crafting.submissions.recraft_order_targets;
    if let Some(item) = item {
        targets.insert(order, item);
    } else {
        targets.remove(&order);
    }
    Ok(0)
}

fn push_bool(state: &mut LuaState, value: bool) -> LuaResult<u32> {
    state.push(Val::Bool(value));
    Ok(1)
}

fn bag_item_guid(state: &mut LuaState, location: Val) -> LuaResult<Option<String>> {
    let Some(ItemSlot::Bag(bag, slot)) = read_numeric_item_slot(state, location) else {
        return Ok(None);
    };
    let item = borrow_state(state)?.inventory().get_bag_item(bag, slot);
    Ok(item.map(|(id, _)| item_guid_for_bag_slot(bag, slot, id)))
}

fn carried_item(sim: &SimState, guid: &str) -> Option<(u32, i32)> {
    let (bag, slot, item_id) = parse_item_guid(guid)?;
    let (held, count) = sim.inventory().get_bag_item(bag, slot)?;
    (held == item_id).then_some((held, count))
}

fn can_recraft(sim: &SimState, recipe: i32, guid: &str) -> bool {
    let inputs = &sim.crafting.reagents.targeting;
    carried_item(sim, guid).is_some()
        && inputs
            .recraft_items
            .get(&recipe)
            .is_some_and(|items| items.iter().any(|item| item == guid))
}

fn accepts_recraft(state: &mut LuaState) -> LuaResult<u32> {
    let recipe = i32::from_stack(state, 2)?;
    let item = bag_item_guid(state, stack_val(state, 1))?;
    let eligible = {
        let sim = borrow_state(state)?;
        item.is_some_and(|guid| can_recraft(&sim, recipe, &guid))
    };
    push_bool(state, eligible)
}

fn optional_allocations(
    state: &mut LuaState,
    index: i32,
) -> LuaResult<Option<Vec<CraftingReagentInfo>>> {
    let value = stack_val(state, index);
    if value.is_nil() {
        return Ok(None);
    }
    read_allocations(state, value).map(Some)
}

fn read_modification(state: &mut LuaState, row: Val) -> LuaResult<ItemSlotModification> {
    let data_slot_index = integer(read_field(state, row, "dataSlotIndex")?, "dataSlotIndex", 1)?;
    let reagent = read_field(state, row, "reagent")?;
    let reagent = read_identity(state, reagent)?;
    Ok(ItemSlotModification {
        data_slot_index,
        reagent,
    })
}

fn optional_modifications(
    state: &mut LuaState,
    index: i32,
) -> LuaResult<Option<Vec<ItemSlotModification>>> {
    let value = stack_val(state, index);
    if value.is_nil() {
        return Ok(None);
    }
    let rows = read_array(state, value)?;
    rows.into_iter()
        .map(|row| read_modification(state, row))
        .collect::<LuaResult<Vec<_>>>()
        .map(Some)
}

fn read_casts(state: &LuaState) -> LuaResult<i32> {
    let value = stack_val(state, 2);
    if value.is_nil() {
        return Ok(1);
    }
    integer(value, "numCasts", 1)
}

fn enchant(state: &mut LuaState) -> LuaResult<u32> {
    let recipe = i32::from_stack(state, 1)?;
    let casts = read_casts(state)?;
    let allocations = optional_allocations(state, 3)?;
    let location = stack_val(state, 4);
    let item = bag_item_guid(state, location)?;
    if !location.is_nil() && item.is_none() {
        return Ok(0);
    }
    let request = CraftRequest {
        target: CraftTarget::Enchant {
            recipe,
            casts,
            item,
        },
        allocations,
        removed_modifications: None,
        concentration: Option::<bool>::from_stack(state, 5)?,
    };
    enqueue_craft(state, request)?;
    Ok(0)
}

fn salvage(state: &mut LuaState) -> LuaResult<u32> {
    let recipe = i32::from_stack(state, 1)?;
    let casts = read_casts(state)?;
    let Some(item) = bag_item_guid(state, stack_val(state, 3))? else {
        return Ok(0);
    };
    let request = CraftRequest {
        target: CraftTarget::Salvage {
            recipe,
            casts,
            item,
        },
        allocations: optional_allocations(state, 4)?,
        removed_modifications: None,
        concentration: Option::<bool>::from_stack(state, 5)?,
    };
    enqueue_craft(state, request)?;
    Ok(0)
}

fn recraft(state: &mut LuaState) -> LuaResult<u32> {
    let item = String::from_stack(state, 1)?;
    let request = read_recraft_request(state, CraftTarget::Recraft { item }, 2)?;
    let accepted = enqueue_craft(state, request)?;
    push_bool(state, accepted)
}

fn recraft_order(state: &mut LuaState) -> LuaResult<u32> {
    let order = String::from_stack(state, 1)?;
    let item = String::from_stack(state, 2)?;
    let request = read_recraft_request(state, CraftTarget::RecraftOrder { order, item }, 3)?;
    let accepted = enqueue_craft(state, request)?;
    push_bool(state, accepted)
}

fn read_recraft_request(
    state: &mut LuaState,
    target: CraftTarget,
    index: i32,
) -> LuaResult<CraftRequest> {
    Ok(CraftRequest {
        target,
        allocations: optional_allocations(state, index)?,
        removed_modifications: optional_modifications(state, index + 1)?,
        concentration: Option::<bool>::from_stack(state, index + 2)?,
    })
}

fn enchant_eligible(
    sim: &SimState,
    recipe: i32,
    item: &Option<String>,
    allocations: &Option<Vec<CraftingReagentInfo>>,
) -> bool {
    let known = is_recipe_known(&sim.crafting, recipe);
    let Some(guid) = item else {
        return known;
    };
    let key = (recipe, allocations.clone());
    known
        && sim
            .crafting
            .reagents
            .targeting
            .enchant_items
            .get(&key)
            .is_some_and(|items| items.contains(guid))
}

fn salvage_eligible(sim: &SimState, recipe: i32, guid: &str, casts: i32) -> bool {
    let Some((id, count)) = carried_item(sim, guid) else {
        return false;
    };
    count >= casts
        && sim
            .crafting
            .reagents
            .targeting
            .salvage_items
            .get(&recipe)
            .is_some_and(|items| items.contains(&(id as i32)))
}

fn recraft_eligible(sim: &SimState, guid: &str) -> bool {
    let original = sim.crafting.reagents.original_recipe_ids.get(guid);
    original.is_some_and(|recipe| {
        is_recipe_known(&sim.crafting, *recipe) && can_recraft(sim, *recipe, guid)
    })
}

fn eligible(sim: &SimState, request: &CraftRequest) -> bool {
    match &request.target {
        CraftTarget::Enchant { recipe, item, .. } => {
            enchant_eligible(sim, *recipe, item, &request.allocations)
        }
        CraftTarget::Salvage {
            recipe,
            casts,
            item,
        } => salvage_eligible(sim, *recipe, item, *casts),
        CraftTarget::Recraft { item } => recraft_eligible(sim, item),
        CraftTarget::RecraftOrder { order, item } => {
            sim.crafting.submissions.recraft_order_targets.get(order) == Some(item)
        }
    }
}

fn enqueue_craft(state: &mut LuaState, request: CraftRequest) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    if !eligible(&sim, &request) {
        return Ok(false);
    }
    sim.crafting.submissions.pending_crafts.push(request);
    Ok(true)
}
