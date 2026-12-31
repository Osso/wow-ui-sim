//! The item level row of an item tooltip. See `docs/specs/tooltip-item-level-row.md`.

use super::super::LINE_TYPE_ITEM_LEVEL;
use super::builders::tooltip_detail_color;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::items::{ItemInfo, ItemKind, detailed_item_kind};
use crate::lua_api::methods::{borrow_state, table_set};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Item classes.
const WEAPON: u8 = 2;
const GEM: u8 = 3;
const ARMOR: u8 = 4;
const REAGENT: u8 = 5;
const PROJECTILE: u8 = 6;
const PROFESSION: u8 = 19;
/// Subclasses of gem and reagent.
const ARTIFACT_RELIC: u8 = 11;
const KEYSTONE: u8 = 1;

pub(super) fn append_item_level_line(
    state: &mut LuaState,
    tooltip: Val,
    item: &ItemInfo,
) -> LuaResult<()> {
    if !client_shows_item_level(state)? || !has_shown_level(detailed_item_kind(item)) {
        return Ok(());
    }
    let level = f64::from(item.item_level);
    let text = super::format_global_numeric(state, "ITEM_LEVEL", level)?;
    // INFERRED for Mists: the clients up to Wrath have the highlight color.
    let is_highlighted = ACTIVE == ClientProfile::Wrath;
    let color = is_highlighted.then(|| tooltip_detail_color(state));
    let line = super::append_line(state, tooltip, LINE_TYPE_ITEM_LEVEL, &text, color);
    if ACTIVE.shares_retail_12_api() {
        table_set(state, line, "itemLevel", Val::Num(level));
    }
    Ok(())
}

/// VERIFIED for the option of Wrath (stock `InterfaceOptionsPanels.lua`). INFERRED: Era and
/// Anniversary never show the level.
fn client_shows_item_level(state: &LuaState) -> LuaResult<bool> {
    Ok(match ACTIVE {
        ClientProfile::Era | ClientProfile::Anniversary => false,
        ClientProfile::Wrath => borrow_state(state)?.cvars.get_bool("showItemLevel"),
        _ => true,
    })
}

/// The class decides, not the slot. VERIFIED (clean room answer 583) on Retail, PTR, Forever and
/// Mists; INFERRED: the keystone is the reagent that Retail leaves out, and Wrath does as Mists.
fn has_shown_level(kind: ItemKind) -> bool {
    match kind.class {
        WEAPON | ARMOR | PROJECTILE => true,
        REAGENT => !ACTIVE.shares_retail_12_api() || kind.subclass != KEYSTONE,
        PROFESSION => ACTIVE.shares_retail_12_api(),
        GEM => ACTIVE.shares_retail_12_api() && kind.subclass == ARTIFACT_RELIC,
        _ => false,
    }
}
