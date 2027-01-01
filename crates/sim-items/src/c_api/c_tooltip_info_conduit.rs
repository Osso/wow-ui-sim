use crate::lua_api::globals::missing_surface::tooltip_info::global_text;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// `Enum.TooltipDataType.EnhancedConduit`; the only conduit-typed enum value.
pub const TOOLTIP_TYPE_CONDUIT: f64 = 13.0;
pub const LINE_TYPE_SPELL_NAME: f64 = 13.0;
pub const LINE_TYPE_ITEM_LEVEL: f64 = 31.0;
pub const LINE_TYPE_ITEM_BINDING: f64 = 20.0;
pub const LINE_TYPE_SPELL_DESCRIPTION: f64 = 34.0;
pub const LINE_TYPE_PLAIN: f64 = 0.0;
/// WM94 §5: a missing rank-properties row uses default quality 4.
pub const DEFAULT_RANK_QUALITY: u8 = 4;

pub const USAGE: &str = "Usage: local data = C_TooltipInfo.GetConduit(conduitID, conduitRank)";

pub fn conduit_type_label(state: &mut LuaState, conduit_type: u8) -> LuaResult<Option<String>> {
    let key = match conduit_type {
        0 => "CONDUIT_TYPE_FINESSE",
        1 => "CONDUIT_TYPE_POTENCY",
        2 => "CONDUIT_TYPE_ENDURANCE",
        _ => return Ok(None),
    };
    Ok(global_text(state, key))
}
