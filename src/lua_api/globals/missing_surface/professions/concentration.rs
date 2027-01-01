//! `C_TradeSkillUI.GetConcentrationCurrencyID`. VERIFIED on Retail (clean room answer 656, Q3): an exact
//! match of the skill line of an expansion; a base line and an unknown line give 0. INFERRED: 0 on
//! each other client, whose tables have no row.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// `(skill line, currency)` of `ProfessionExpansion`, Retail 12.1.5.70688 and PTR 12.1.7.70668.
pub(crate) const CURRENCIES: &[(i32, i32)] = &[
    (2822, 3050),
    (2823, 3054),
    (2825, 3051),
    (2827, 3052),
    (2828, 3053),
    (2829, 3047),
    (2830, 3049),
    (2831, 3048),
    (2871, 3045),
    (2872, 3040),
    (2874, 3046),
    (2875, 3044),
    (2878, 3043),
    (2879, 3013),
    (2880, 3042),
    (2883, 3041),
    (2906, 3161),
    (2907, 3162),
    (2909, 3163),
    (2910, 3164),
    (2913, 3165),
    (2914, 3166),
    (2915, 3167),
    (2918, 3168),
];

/// Only Retail and PTR have rows.
pub(crate) const HAS_ROWS: bool = matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr);

pub(super) fn currency_id(state: &mut LuaState) -> LuaResult<u32> {
    let line = i32::from_stack(state, 1)?;
    let row = CURRENCIES
        .iter()
        .find(|(skill_line, _)| HAS_ROWS && *skill_line == line);
    let currency = row.map_or(0, |(_, currency)| *currency);
    state.push(Val::Num(f64::from(currency)));
    Ok(1)
}
