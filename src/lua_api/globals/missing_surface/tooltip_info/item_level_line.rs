//! The item level row of an item tooltip. See `docs/specs/tooltip-item-level-row.md`.

use super::super::LINE_TYPE_ITEM_LEVEL;
use super::builders::tooltip_detail_color;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::items::{ItemInfo, ItemKind, detailed_item_kind};
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Class and subclass of an artifact relic, which has a level but no slot.
const ARTIFACT_RELIC: (u8, u8) = (3, 11);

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
    let color = Some(tooltip_detail_color(state));
    super::append_line(state, tooltip, LINE_TYPE_ITEM_LEVEL, &text, color);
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

/// INFERRED: only equippable items and relics (asked in clean room request 583).
fn has_shown_level(kind: ItemKind) -> bool {
    kind.inventory_type != 0 || (kind.class, kind.subclass) == ARTIFACT_RELIC
}
