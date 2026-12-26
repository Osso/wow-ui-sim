use crate::lua_api::methods::{create_string, val_to_string};
use crate::lua_bridge::stack_val;
use rilua::Val;
use rilua::vm::state::LuaState;

/// Lua stack position of the first unit argument after self and the event.
const FIRST_UNIT_ARGUMENT: i32 = 3;
/// R88aj: the handler reads at most four unit arguments.
const MAX_UNIT_ARGUMENTS: i32 = 4;

/// R88aj scan rules are VERIFIED for Mists 5.5.4.70631, Retail 12.1.5.70688,
/// and Forever 1.60.1.70707. Do not claim native parity for other profiles.
/// Retail and Forever's secret-value state and forbidden-aspect lookup remain
/// UNKNOWN; the simulator supplies no native values for those inputs.
pub(super) fn scan_unit_arguments(state: &LuaState) -> Vec<String> {
    let mut units = Vec::new();
    for index in FIRST_UNIT_ARGUMENT..FIRST_UNIT_ARGUMENT + MAX_UNIT_ARGUMENTS {
        let value = stack_val(state, index);
        if !matches!(value, Val::Str(_) | Val::Num(_)) {
            break;
        }
        let unit = val_to_string(state, value).map(|unit| unit.to_ascii_lowercase());
        units.extend(unit.filter(|unit| is_valid_unit_filter(unit)));
    }
    units
}

/// Whether the lowercase text is a unit token, also one without a unit. INFERRED: the tokens of the
/// unit filter, the soft targets, `cursor` (a macro names it) and `target` after a token.
pub(crate) fn is_unit_token(text: &str) -> bool {
    is_valid_unit_filter(text)
        || matches!(
            text,
            "cursor"
                | "questnpc"
                | "softenemy"
                | "softfriend"
                | "softinteract"
                | "anyenemy"
                | "anyfriend"
        )
        || text.strip_suffix("target").is_some_and(is_unit_token)
}

pub(super) fn is_valid_unit_filter(unit: &str) -> bool {
    #[cfg(feature = "client-mists")]
    if matches!(unit, "boss6" | "boss7" | "boss8") {
        return false;
    }

    // `targettarget` and `focustarget` are the only compound tokens that are
    // proven native (VERIFIED, Mists 70631 and Retail 70688).
    matches!(
        unit,
        "player"
            | "pet"
            | "vehicle"
            | "target"
            | "focus"
            | "mouseover"
            | "npc"
            | "none"
            | "targettarget"
            | "focustarget"
    ) || has_numbered_unit_prefix(unit)
}

pub(super) fn push_registered_unit(state: &mut LuaState, unit: Option<&str>) {
    if let Some(unit) = unit {
        let unit = create_string(state, unit);
        state.push(unit);
    } else {
        state.push(Val::Nil);
    }
}

fn has_numbered_unit_prefix(unit: &str) -> bool {
    const PREFIXES: &[&str] = &[
        "party",
        "partypet",
        "raid",
        "raidpet",
        "boss",
        "arena",
        "arenapet",
        "nameplate",
    ];
    PREFIXES
        .iter()
        .any(|prefix| has_numeric_suffix(unit, prefix))
}

fn has_numeric_suffix(unit: &str, prefix: &str) -> bool {
    let Some(suffix) = unit.strip_prefix(prefix) else {
        return false;
    };
    !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit())
}
