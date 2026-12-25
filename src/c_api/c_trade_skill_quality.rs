//! Recipe quality snapshots supplied by the host; no DB2 quality catalog inferred.
use super::item_spell::parse_item_id_key;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::HashMap;

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct CraftingQualityInfo {
    pub quality: u32,
    pub icon: String,
    pub icon_small: String,
    pub icon_inventory: String,
    pub icon_mixed: String,
    pub icon_appear: String,
    pub icon_dissolve: String,
    pub bar_fill: String,
    pub bar_background: String,
    pub bar_background_cap: String,
    pub bar_highlight: String,
    pub icon_chat: String,
    pub icon_quest_objective: String,
}

#[derive(Debug, Default)]
pub struct RecipeQualityInputs {
    pub item_quality: HashMap<(u32, u32), CraftingQualityInfo>,
    pub reagent_item_quality: HashMap<u32, CraftingQualityInfo>,
    pub reagent_links: HashMap<(u32, u32, u32), String>,
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !matches!(
        ACTIVE,
        ClientProfile::Retail
            | ClientProfile::Ptr
            | ClientProfile::WowForever
            | ClientProfile::Mists
            | ClientProfile::Era
            | ClientProfile::Anniversary
    ) {
        return Ok(());
    }
    let ns = super::ensure_namespace(state, "C_TradeSkillUI")?;
    // VERIFIED Forever 70707 shapes: TradeSkillUIDocumentation.lua:349,671,721.
    // INFERRED: interpret the supplied recipe records as on Retail.
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        table_set_rust_fn_static(state, ns, "GetRecipeItemQualityInfo", item_quality)?;
        table_set_rust_fn_static(state, ns, "GetRecipeQualityReagentLink", reagent_link)?;
        table_set_rust_fn_static(state, ns, "GetItemCraftedQualityInfo", crafted_item_quality)?;
    }
    table_set_rust_fn_static(state, ns, "GetItemReagentQualityInfo", reagent_item_quality)?;
    if ACTIVE.shares_retail_12_api() {
        register_quality_projections(state, ns)?;
    }
    Ok(())
}

fn register_quality_projections(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    for (name, method) in [
        (
            "GetItemCraftedQualityByItemInfo",
            crafted_quality_value as rilua::RustFn,
        ),
        ("GetItemReagentQualityByItemInfo", reagent_quality_value),
        ("GetQualitiesForRecipe", qualities_for_recipe),
    ] {
        table_set_rust_fn_static(state, ns, name, method)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if ACTIVE.shares_retail_12_api() {
        builder.set_function("SetCraftingQualityRecord", set_crafting_quality_record)
    } else {
        Ok(builder)
    }
}

fn set_crafting_quality_record(state: &mut LuaState) -> LuaResult<u32> {
    let kind = String::from_stack(state, 1)?;
    let id = read_integer(state, 2)?;
    let quality_id = Option::<u32>::from_stack(state, 3)?;
    let row = read_quality_record(state)?;
    let mut sim = borrow_state_mut(state)?;
    match (kind.as_str(), quality_id) {
        ("crafted", None) => {
            sim.crafted_item_quality.insert(id, row);
        }
        ("reagent", None) => {
            sim.recipe_quality_inputs
                .reagent_item_quality
                .insert(id, row);
        }
        ("recipe", Some(quality_id)) if quality_id > 0 => {
            sim.recipe_quality_inputs
                .item_quality
                .insert((id, quality_id), row);
        }
        _ => {
            return Err(rilua::runtime_error(
                "expected crafted/reagent item or recipe with quality ID",
            ));
        }
    }
    Ok(0)
}

fn read_quality_record(state: &LuaState) -> LuaResult<CraftingQualityInfo> {
    let json = String::from_stack(state, 4)?;
    let row: CraftingQualityInfo = serde_json::from_str(&json).map_err(|error| {
        rilua::runtime_error(format!("A_Admin.SetCraftingQualityRecord: {error}"))
    })?;
    if row.quality == 0 {
        return Err(rilua::runtime_error(
            "A_Admin.SetCraftingQualityRecord: quality rank must be positive",
        ));
    }
    Ok(row)
}

fn item_id(state: &LuaState) -> LuaResult<Option<u32>> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    if !matches!(value, Val::Num(_) | Val::Str(_)) {
        return Err(rilua::runtime_error("itemInfo must be an item ID or link"));
    }
    Ok(parse_item_id_key(state, value))
}

// INFERRED Retail 70688 saved local projection: quality annotation is optional.
// Host-supplied records model the annotation; final native return is unknown.
fn crafted_quality_value(state: &mut LuaState) -> LuaResult<u32> {
    let id = item_id(state)?;
    let quality = {
        let sim = borrow_state(state)?;
        id.and_then(|id| sim.crafted_item_quality.get(&id).map(|row| row.quality))
    };
    state.push(quality.map_or(Val::Nil, |value| Val::Num(f64::from(value))));
    Ok(1)
}

// INFERRED Retail 70688: the two-stage crafting-item / quality lookup is optional.
// The host supplies resolved records; their absence models a lookup miss.
fn reagent_quality_value(state: &mut LuaState) -> LuaResult<u32> {
    let id = item_id(state)?;
    let quality = {
        let sim = borrow_state(state)?;
        id.and_then(|id| {
            sim.recipe_quality_inputs
                .reagent_item_quality
                .get(&id)
                .map(|row| row.quality)
        })
    };
    state.push(quality.map_or(Val::Nil, |value| Val::Num(f64::from(value))));
    Ok(1)
}

fn qualities_for_recipe(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_integer(state, 1)?;
    let mut qualities: Vec<_> = borrow_state(state)?
        .recipe_quality_inputs
        .item_quality
        .keys()
        .filter_map(|(recipe, quality)| (*recipe == id).then_some(*quality))
        .collect();
    if qualities.is_empty() {
        state.push(Val::Nil);
        return Ok(1);
    }
    qualities.sort_unstable();
    let table = create_table(state);
    state.push(table);
    for (i, quality) in qualities.into_iter().enumerate() {
        super::helpers::set_table_array(state, table, i as i64 + 1, Val::Num(f64::from(quality)));
    }
    Ok(1)
}

fn read_integer(state: &LuaState, index: i32) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, index))?;
    match value {
        Val::Num(n) if n.is_finite() && n.fract() == 0.0 && n > 0.0 && n <= u32::MAX as f64 => {
            Ok(n as u32)
        }
        _ => Err(rilua::runtime_error(format!(
            "argument {index} must be a positive integer"
        ))),
    }
}

fn item_quality(state: &mut LuaState) -> LuaResult<u32> {
    let key = (read_integer(state, 1)?, read_integer(state, 2)?);
    let record = borrow_state(state)?
        .recipe_quality_inputs
        .item_quality
        .get(&key)
        .cloned();
    let Some(record) = record else {
        state.push(Val::Nil);
        return Ok(1);
    };
    Ok(push_crafting_quality_snapshot(state, &record))
}

fn crafted_item_quality(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    if !matches!(value, Val::Num(_) | Val::Str(_)) {
        return Err(rilua::runtime_error(
            "C_TradeSkillUI.GetItemCraftedQualityInfo: itemInfo must be an item ID or link",
        ));
    }
    let record = match parse_item_id_key(state, value) {
        Some(item_id) => borrow_state(state)?
            .crafted_item_quality
            .get(&item_id)
            .cloned(),
        None => None,
    };
    let Some(record) = record else {
        state.push(Val::Nil);
        return Ok(1);
    };
    Ok(push_crafting_quality_snapshot(state, &record))
}

fn reagent_item_quality(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    // The Classic TradeSkillUIDocumentation.lua declares a numeric item ID.
    let takes_item_id_only = ACTIVE == ClientProfile::Mists || ACTIVE.is_vanilla_client();
    if takes_item_id_only && !matches!(value, Val::Num(_)) {
        return Err(rilua::runtime_error(
            "C_TradeSkillUI.GetItemReagentQualityInfo: itemID must be a number",
        ));
    }
    if !matches!(value, Val::Num(_) | Val::Str(_)) {
        return Err(rilua::runtime_error(
            "C_TradeSkillUI.GetItemReagentQualityInfo: itemInfo must be an item ID or link",
        ));
    }
    let record = match parse_item_id_key(state, value) {
        Some(item_id) => borrow_state(state)?
            .recipe_quality_inputs
            .reagent_item_quality
            .get(&item_id)
            .cloned(),
        None => None,
    };
    let Some(record) = record else {
        state.push(Val::Nil);
        return Ok(1);
    };
    Ok(push_crafting_quality_snapshot(state, &record))
}

fn push_crafting_quality_snapshot(state: &mut LuaState, record: &CraftingQualityInfo) -> u32 {
    let result = create_table(state);
    state.push(result);
    table_set(
        state,
        result,
        "quality",
        Val::Num(f64::from(record.quality)),
    );
    for (key, text) in [
        ("icon", &record.icon),
        ("iconSmall", &record.icon_small),
        ("iconInventory", &record.icon_inventory),
        ("iconMixed", &record.icon_mixed),
        ("iconAppear", &record.icon_appear),
        ("iconDissolve", &record.icon_dissolve),
        ("barFill", &record.bar_fill),
        ("barBackground", &record.bar_background),
        ("barBackgroundCap", &record.bar_background_cap),
        ("barHighlight", &record.bar_highlight),
        ("iconChat", &record.icon_chat),
    ] {
        let value = create_string(state, text);
        table_set(state, result, key, value);
    }
    if ACTIVE != ClientProfile::Mists {
        let value = create_string(state, &record.icon_quest_objective);
        table_set(state, result, "iconQuestObjective", value);
    }
    1
}

fn reagent_link(state: &mut LuaState) -> LuaResult<u32> {
    let key = (
        read_integer(state, 1)?,
        read_integer(state, 2)?,
        read_integer(state, 3)?,
    );
    // INFERRED: an unconfigured tuple is an explicit error, not a fabricated link.
    let link = borrow_state(state)?
        .recipe_quality_inputs
        .reagent_links
        .get(&key)
        .cloned()
        .ok_or_else(|| rilua::runtime_error("recipe reagent quality link is not configured"))?;
    let value = create_string(state, &link);
    state.push(value);
    Ok(1)
}
