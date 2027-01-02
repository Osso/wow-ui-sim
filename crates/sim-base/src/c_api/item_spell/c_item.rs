use super::helpers::unit_is_reachable;
use super::item_name_lookup::owned_item_id_by_name;
use crate::c_api::helpers::{parse_numeric_string, truncate_to_int32};
use crate::c_api::item_descriptor::LinkCharacter;
use crate::items::ItemInfo;
use crate::lua_api::SimState;
use crate::lua_api::globals::group_queries::relationships::range_refused;
use crate::lua_api::globals::missing_surface::traits::player_spec_id;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::val_to_string;
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

/// Parse the id from a hyperlink (`|Hitem:123:...|h`) or a bare link string
/// (`item:123:...`); WoW APIs accept both forms.
pub fn parse_prefixed_id(value: &str, prefix: &str) -> Option<u32> {
    let bare = format!("{prefix}:");
    let hyperlink = format!("|H{bare}");
    let fields = match value.find(&hyperlink) {
        Some(start) => &value[start + hyperlink.len()..],
        None => value.strip_prefix(&bare)?,
    };
    let digits: String = fields
        .chars()
        .take_while(|ch| ch.is_ascii_digit())
        .collect();
    digits.parse().ok()
}

pub fn parse_item_id_from_val(state: &LuaState, value: Val) -> Option<i32> {
    match value {
        Val::Num(number) => Some(truncate_to_int32(number)),
        Val::Str(_) => val_to_string(state, value).map(|text| {
            parse_prefixed_id(&text, "item")
                .and_then(|id| i32::try_from(id).ok())
                .or_else(|| parse_numeric_string(text.as_bytes()).map(truncate_to_int32))
                .or_else(|| item_id_by_name(state, &text))
                .unwrap_or(0)
        }),
        _ => None,
    }
}

pub fn item_id_by_name(state: &LuaState, name: &str) -> Option<i32> {
    let id = owned_item_id_by_name(&*borrow_state(state).ok()?, name)?;
    i32::try_from(id).ok()
}

/// Inventory and generated-data maps use unsigned keys for signed native IDs.
pub fn parse_item_id_key(state: &LuaState, value: Val) -> Option<u32> {
    parse_item_id_from_val(state, value).map(|id| id as u32)
}

/// The level and the specialization of the player, for the links that the simulator builds.
pub fn link_character(sim: &SimState) -> LinkCharacter {
    LinkCharacter {
        level: sim.player.level as u32,
        specialization: player_spec_id(sim).unwrap_or_default(),
    }
}

/// Payload fields after the item ID: enchant, four gems, suffix, unique ID, level, ...
pub fn new_link_fields(sim: &SimState) -> [i64; 18] {
    let character = link_character(sim);
    let mut fields = [0; 18];
    fields[7] = i64::from(character.level);
    fields[8] = i64::from(character.specialization);
    fields
}

pub fn item_link_for_id(sim: &SimState, item_id: u32) -> Option<String> {
    item_link_with_fields(sim, item_id, &new_link_fields(sim))
}

/// Shared item-link formatter with explicit, unnamed payload fields.
/// R88l.2: complete colon-delimited zero fields are compacted; unknown
/// fields are supplied as zero, not invented level/spec/bonus values.
pub fn item_link_with_fields(sim: &SimState, item_id: u32, fields: &[i64]) -> Option<String> {
    sim.item_info(item_id)
        .map(|item| item_link(item, &item_link_payload(item_id, fields)))
}

pub fn item_link(item: &ItemInfo, payload: &str) -> String {
    format!(
        "|cnIQ{}:|Hitem:{payload}|h[{}]|h|r",
        item.quality, item.name
    )
}

pub fn item_link_payload(item_id: u32, fields: &[i64]) -> String {
    let mut payload = item_id.to_string();
    for field in fields {
        payload.push(':');
        if *field != 0 {
            payload.push_str(&field.to_string());
        }
    }
    payload
}

pub fn spell_link_for_id(spell_id: u32) -> Option<String> {
    let name = crate::spell_lookup::get_spell_name(spell_id)?;
    Some(format_spell_link(spell_id, name))
}

pub fn format_spell_link(spell_id: u32, name: &str) -> String {
    format!("|cff71d5ff|Hspell:{spell_id}|h[{name}]|h|r")
}

pub fn item_guid_for_bag_slot(bag: i32, slot: i32, item_id: u32) -> String {
    format!("Item-{bag}-{slot}-{item_id}")
}

pub fn parse_item_guid(guid: &str) -> Option<(i32, i32, u32)> {
    let mut parts = guid.split('-');
    if parts.next()? != "Item" {
        return None;
    }
    Some((
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    ))
}

pub fn item_id_is_keystone(sim: &crate::lua_api::SimState, item_id: u32) -> bool {
    sim.item_info(item_id)
        .is_some_and(|item| item.item_class == Some(5) && item.item_subclass == Some(1))
}

pub fn c_item_is_item_in_range(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    if range_refused(state, "C_Item.IsItemInRange", &unit)? {
        // INFERRED: one nil.
        state.push(Val::Nil);
        return Ok(1);
    }
    let in_range = {
        let sim = borrow_state(state)?;
        unit_is_reachable(&sim, &unit)
    };
    state.push(Val::Bool(in_range));
    Ok(1)
}

pub fn location_item(state: &mut LuaState, location: Val) -> Option<(u32, Option<String>)> {
    if let Val::Num(slot) = table_get(state, location, "equipmentSlotIndex") {
        let sim = borrow_state(state).ok()?;
        return resolve_equipped_location_item(&sim, slot as i32);
    }
    let bag = match table_get(state, location, "bagID") {
        Val::Num(number) => number as i32,
        _ => 0,
    };
    let slot = match table_get(state, location, "slotIndex") {
        Val::Num(number) => number as i32,
        _ => 0,
    };
    let sim = borrow_state(state).ok()?;
    let item = sim.bag_items.get(&(bag, slot))?;
    Some((item.item_id, item.hyperlink.clone()))
}

pub fn resolve_equipped_location_item(sim: &SimState, slot: i32) -> Option<(u32, Option<String>)> {
    let bag = sim
        .bag_info
        .values()
        .find(|bag| bag.inventory_slot == Some(slot) && bag.item_id.is_some());
    sim.player
        .equipped_items
        .get(&slot)
        .map(|item| {
            let link = bag
                .filter(|bag| bag.item_id == Some(item.item_id))
                .and_then(|bag| bag.hyperlink.clone())
                .or_else(|| item.hyperlink.clone());
            (item.item_id, link)
        })
        .or_else(|| bag.and_then(|bag| bag.item_id.map(|id| (id, bag.hyperlink.clone()))))
}
