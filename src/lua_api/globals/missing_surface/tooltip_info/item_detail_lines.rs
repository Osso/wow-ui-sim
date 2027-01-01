use super::builders::OwnedPresentation;
use super::use_requirement_lines::{
    append_ability_line, append_races_line, append_skill_line, append_standing_line,
};
use crate::items::ItemInfo;
use crate::use_requirements;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;
use sim_data_profile::item_detail_table::item_details;
use sim_items::lua_api::globals::missing_surface::tooltip_info::item_detail_lines::append_classes_line;
use sim_items::lua_api::globals::missing_surface::tooltip_info::item_detail_lines::append_durability_line;
use sim_items::lua_api::globals::missing_surface::tooltip_info::item_detail_lines::append_level_line;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::item_detail_lines::append_possession_lines;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::item_detail_lines::condition_color;

/// The durability, and what the player must be, have and know. VERIFIED order (clean room answer 587);
/// INFERRED: the ability stands before the skill on each client, as on Mists.
pub(super) fn append_requirement_lines(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    item: &ItemInfo,
    owned: Option<&OwnedPresentation>,
) -> LuaResult<()> {
    let details = item_details(item_id);
    append_durability_line(state, tooltip, &details, owned)?;
    let needed = use_requirements::of_item(item_id);
    if let Some(races) = &needed.races {
        append_races_line(state, tooltip, races)?;
    }
    append_classes_line(state, tooltip, details.class_mask)?;
    append_level_line(state, tooltip, u32::from(item.required_level))?;
    if let Some(skill) = &needed.skill {
        append_skill_line(state, tooltip, skill)?;
    }
    if let Some(ability) = &needed.ability {
        append_ability_line(state, tooltip, ability)?;
    }
    if let Some(standing) = &needed.standing {
        append_standing_line(state, tooltip, standing)?;
    }
    Ok(())
}
