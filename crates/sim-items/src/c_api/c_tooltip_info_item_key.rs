use crate::items::ItemInfo;
use crate::lua_api::globals::missing_surface::tooltip_info::append_line;
use crate::lua_api::globals::missing_surface::tooltip_info::format_global_numeric;
use crate::lua_api::methods::table_set;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// WM94 §2: the simple requirement line uses numeric line type 5.
const LINE_TYPE_REQUIREMENT: f64 = 5.0;
/// WM94 §2: the working item level calculation is bounded to 1..=1300.
const WORKING_LEVEL_MIN: u32 = 1;
const WORKING_LEVEL_MAX: u32 = 1300;

pub const USAGE: &str =
    "Usage: local data = C_TooltipInfo.GetItemKey(itemID, itemLevel, itemSuffix [, requiredLevel])";

/// WM94 §2: the published override keeps the supplied value; only the working
/// level used for line composition is clamped.
pub fn item_with_working_level(catalog_item: &ItemInfo, level: u32) -> ItemInfo {
    let mut item = catalog_item.clone();
    if level != 0 {
        item.item_level = level.clamp(WORKING_LEVEL_MIN, WORKING_LEVEL_MAX) as u16;
    }
    item
}

/// WM94 §2: zero skips the line; otherwise the greater of the supplied and the
/// item requirement is published, and the line only appears above level 1.
pub fn publish_requirement(
    state: &mut LuaState,
    tooltip: Val,
    catalog_item: &ItemInfo,
    required_level: u32,
) -> LuaResult<()> {
    let requirement = required_level.max(u32::from(catalog_item.required_level));
    if required_level == 0 || requirement <= 1 {
        return Ok(());
    }
    let text = format_global_numeric(state, "ITEM_MIN_LEVEL", f64::from(requirement))?;
    let line = append_line(state, tooltip, LINE_TYPE_REQUIREMENT, &text, None);
    table_set(state, line, "level", Val::Num(f64::from(requirement)));
    Ok(())
}
