pub(crate) use sim_base::lua_api::globals::currency_data::mists::currency_flags;
pub(crate) use sim_base::lua_api::globals::currency_data::mists::shown_amount;
use sim_base::lua_api::globals::currency_data::mists::stored_per_shown;
/// The stored amount of a price in shown units.
pub(crate) fn stored_amount(id: i32, shown: i64) -> i64 {
    shown * i64::from(stored_per_shown(id))
}
