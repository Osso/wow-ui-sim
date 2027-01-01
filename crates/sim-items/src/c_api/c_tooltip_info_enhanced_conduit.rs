use crate::lua_api::globals::missing_surface::tooltip_info::global_text;
use crate::lua_api::globals::missing_surface::tooltip_info::named_color;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// `Enum.TooltipDataType.EnhancedConduit`; the only conduit-typed enum value.
pub const TOOLTIP_TYPE_CONDUIT: f64 = 13.0;
pub const LINE_TYPE_SPELL_NAME: f64 = 13.0;
pub const LINE_TYPE_ITEM_LEVEL: f64 = 31.0;
pub const LINE_TYPE_ITEM_BINDING: f64 = 20.0;
pub const LINE_TYPE_SPELL_DESCRIPTION: f64 = 34.0;
pub const LINE_TYPE_PLAIN: f64 = 0.0;
pub const DEFAULT_RANK_QUALITY: u8 = 4;
/// WM108 §B2: the added ranks and the exact-rank row requirement.
pub const ENHANCED_RANK_BONUS: i64 = 2;
/// The highlight-colour token the description rewrites (WM108 §B3 context).
const HIGHLIGHT_TOKEN: &str = "|cffffffff";
/// `|c` plus eight hex digits.
const COLOR_TOKEN_LEN: usize = 10;

pub const USAGE: &str = "Usage: local data = C_TooltipInfo.GetEnhancedConduit(conduitID, rank)";

pub fn conduit_type_label(state: &mut LuaState, conduit_type: u8) -> LuaResult<Option<String>> {
    let key = match conduit_type {
        0 => "CONDUIT_TYPE_FINESSE",
        1 => "CONDUIT_TYPE_POTENCY",
        2 => "CONDUIT_TYPE_ENDURANCE",
        _ => return Ok(None),
    };
    Ok(global_text(state, key))
}

/// The enhanced colour, when the named-colour surface resolves it.
pub fn enhanced_color(state: &mut LuaState) -> Option<(f64, f64, f64)> {
    named_color(state, "SOULBIND_CONDUIT_ENHANCED_COLOR")
}

/// Replace every `|c` token whose eight hex digits equal the highlight colour,
/// ignoring hex case, with `replacement`.
pub fn replace_color_token(description: &str, replacement: &str) -> String {
    let mut out = String::with_capacity(description.len());
    let mut rest = description;
    while let Some(index) = rest.find("|c") {
        out.push_str(&rest[..index]);
        let token_end = index + COLOR_TOKEN_LEN;
        if token_end <= rest.len()
            && rest[index + 2..token_end].eq_ignore_ascii_case(&HIGHLIGHT_TOKEN[2..])
        {
            out.push_str(replacement);
            rest = &rest[token_end..];
        } else {
            out.push_str("|c");
            rest = &rest[index + 2..];
        }
    }
    out.push_str(rest);
    out
}

pub fn color_channel(value: f64) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}
