//! Uniqueness of an item on every client but Wrath; on Retail, PTR and Forever also the set or the
//! spell that its effects give.

#[cfg(modern_retail_api)]
use super::c_item::{DEFAULT_LINK_FIELDS, item_link_with_fields};
#[cfg(modern_retail_api)]
use super::item_effects::effects_of;
use crate::lua_api::methods::{borrow_state, create_string};
#[cfg(modern_retail_api)]
use crate::lua_bridge::FromStack;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};
#[cfg(modern_retail_api)]
use sim_data_profile::item_rules::TRANSMOG_SET_SPELLS;
use sim_data_profile::item_rules::{LIMIT_CATEGORIES, UNIQUE_ITEMS};

/// `ItemEffect.TriggerType` of each item in the slots for equipable spells.
#[cfg(modern_retail_api)]
const EQUIPABLE_SPELL_TRIGGER: i32 = 9;

type LimitCategory = (u32, i32, &'static str);

pub(super) fn register(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    let functions: &[(&str, rilua::RustFn)] = &[
        ("GetItemUniqueness", get_item_uniqueness),
        ("GetItemUniquenessByID", get_item_uniqueness_by_id),
        #[cfg(modern_retail_api)]
        (
            "GetFirstTriggeredSpellForItem",
            get_first_triggered_spell_for_item,
        ),
        #[cfg(modern_retail_api)]
        ("GetItemLearnTransmogSet", get_item_learn_transmog_set),
        #[cfg(modern_retail_api)]
        ("GetDelvePreviewItemLink", get_delve_preview_item_link),
    ];
    for &(name, function) in functions {
        table_set_rust_fn_static(state, table_ref, name, function)?;
    }
    Ok(())
}

fn item_argument(state: &mut LuaState, function: &str) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    super::parse_item_id_key(state, value)
        .ok_or_else(|| runtime_error(format!("C_Item.{function}: expected itemInfo")))
}

/// The unique-equipped flag and the limit category of the item.
fn uniqueness(item: u32) -> (bool, Option<&'static LimitCategory>) {
    let Ok(index) = UNIQUE_ITEMS.binary_search_by_key(&item, |row| row.0) else {
        return (false, None);
    };
    let (_, category, unique) = UNIQUE_ITEMS[index];
    let category = LIMIT_CATEGORIES
        .binary_search_by_key(&category, |row| row.0)
        .ok()
        .map(|index| &LIMIT_CATEGORIES[index]);
    (unique, category)
}

fn get_item_uniqueness(state: &mut LuaState) -> LuaResult<u32> {
    let item = item_argument(state, "GetItemUniqueness")?;
    if uniqueness(item) == (false, None) {
        return Ok(0);
    }
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    Ok(2)
}

/// VERIFIED (clean-room 508-A): the order of the results, and that the flag and the category are
/// independent. INFERRED: `Quantity` is the count (the player conditions of a category are not
/// modeled), and an item that the client does not know gives nothing.
fn get_item_uniqueness_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let item = item_argument(state, "GetItemUniquenessByID")?;
    if borrow_state(state)?.item_info(item).is_none() {
        return Ok(0);
    }
    let (unique, category) = uniqueness(item);
    state.push(Val::Bool(unique));
    let Some(&(id, quantity, name)) = category else {
        state.push(Val::Nil);
        state.push(Val::Nil);
        state.push(Val::Nil);
        return Ok(4);
    };
    let name = create_string(state, name);
    state.push(name);
    state.push(Val::Num(f64::from(quantity)));
    state.push(Val::Num(f64::from(id)));
    Ok(4)
}

/// VERIFIED (508-A): the first nonzero spell of an effect of one type. INFERRED: the type is the
/// one that all items for the equipable spell slots have. No bonus list adds such an effect here,
/// so the quality changes nothing.
#[cfg(modern_retail_api)]
fn get_first_triggered_spell_for_item(state: &mut LuaState) -> LuaResult<u32> {
    let item = u32::from_stack(state, 1)?;
    i32::from_stack(state, 2)?;
    let spell = effects_of(item)
        .iter()
        .find(|effect| effect.3 == EQUIPABLE_SPELL_TRIGGER && effect.2 > 0)
        .map(|effect| Val::Num(f64::from(effect.2)));
    state.push(spell.unwrap_or(Val::Nil));
    Ok(1)
}

/// VERIFIED (508-A): the set comes from the effects of the item. INFERRED: a spell that the item
/// casts or teaches has the effect "learn transmog set".
#[cfg(modern_retail_api)]
fn get_item_learn_transmog_set(state: &mut LuaState) -> LuaResult<u32> {
    let item = item_argument(state, "GetItemLearnTransmogSet")?;
    let set = effects_of(item)
        .iter()
        .filter_map(|effect| u32::try_from(effect.2).ok())
        .find_map(|spell| {
            let index = TRANSMOG_SET_SPELLS.binary_search_by_key(&spell, |row| row.0);
            index.ok().map(|index| TRANSMOG_SET_SPELLS[index].1)
        });
    state.push(set.map_or(Val::Nil, |set| Val::Num(f64::from(set))));
    Ok(1)
}

/// VERIFIED (508-A): a link that the client builds for the item and the context. INFERRED: the
/// context is its field in the link. UNKNOWN: the bonus lists of a context, so the link has none.
#[cfg(modern_retail_api)]
fn get_delve_preview_item_link(state: &mut LuaState) -> LuaResult<u32> {
    const CONTEXT_FIELD: usize = 10;
    let item = u32::from_stack(state, 1)?;
    let mut fields = DEFAULT_LINK_FIELDS;
    fields[CONTEXT_FIELD] = i64::from(i32::from_stack(state, 2)?);
    let link = item_link_with_fields(&*borrow_state(state)?, item, &fields);
    let link = link.map(|link| create_string(state, &link));
    state.push(link.unwrap_or(Val::Nil));
    Ok(1)
}
