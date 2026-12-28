//! Documented numeric publication; no downstream domain behavior implied.

use crate::lua_api::methods::table_get;
use rilua::Val;
use rilua::vm::state::LuaState;

fn set_enum_member(state: &mut LuaState, table: Val, name: &str, value: Val) {
    super::set_namespace_member(state, table, name, value)
        .expect("Enum group must have a secure registration peer");
}

pub(crate) fn register(state: &mut LuaState) {
    let enums = super::ensure_enum_table(state);
    for &(name, member, value) in ADDITIONS {
        let values = table_get(state, enums, name);
        set_enum_member(state, values, member, Val::Num(f64::from(value)));
        publish_metadata(state, enums, name, values);
    }
}

#[cfg(feature = "retail-12-1-0")]
pub(crate) fn refresh_metadata(state: &mut LuaState) {
    let enums = super::ensure_enum_table(state);
    for &(name, _, _) in ADDITIONS {
        let values = table_get(state, enums, name);
        publish_metadata(state, enums, name, values);
    }
}

fn publish_metadata(state: &mut LuaState, enums: Val, name: &str, values: Val) {
    let Val::Table(values_ref) = values else {
        panic!("Enum.{name} must be initialized before 12.0.5 publication");
    };
    let members = state.gc.tables.get(values_ref).unwrap().hash_entries();
    let numbers = members.iter().filter_map(|(_, value)| match value {
        Val::Num(number) => Some(*number),
        _ => None,
    });
    let (count, min, max) = numbers.fold(
        (0, f64::INFINITY, f64::NEG_INFINITY),
        |(count, min, max), value| (count + 1, min.min(value), max.max(value)),
    );
    let metadata = table_get(state, enums, &format!("{name}Meta"));
    set_enum_member(state, metadata, "NumValues", Val::Num(f64::from(count)));
    set_enum_member(state, metadata, "MinValue", Val::Num(min));
    set_enum_member(state, metadata, "MaxValue", Val::Num(max));
}

// Previously published under the cumulative retail-12-0-5 feature, including PTR
// and historical retail builds. Preserve that scope and its later members.
// CurrencyConstantsDocumentation.lua:95–114, TransmogSharedDocumentation.lua:46–56,
// PlayerHousingConstantsDocumentation.lua:52–68.
const ADDITIONS: &[(&str, &str, i32)] = &[
    ("CurrencyFlagsB", "CurrencyBNoBonusXP", 2048),
    ("TransmogIllusionFlags", "AllowedRangedShieldsHoldables", 4),
    ("HouseFinderSuggestionReason", "HomeOwner", 64),
];
