pub use sim_base::c_api::c_spell_book::SpellBookItemAutoCast;
#[cfg(all(feature = "client-retail", test))]
use sim_combat::c_api::c_spell_book::c_spell_book_get_spell_book_item_auto_cast;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_combat::c_api::c_spell_book::flyout_has_spell;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_combat::c_api::c_spell_book::register_admin;
pub(crate) use sim_combat::c_api::c_spell_book::register_c_spell_book;
pub(crate) use sim_combat::c_api::c_spell_book::register_level_admin;
#[cfg(all(test, feature = "client-retail"))]
mod tests {
    use super::c_spell_book_get_spell_book_item_auto_cast;
    use crate::lua_api::WowLuaEnv;
    use rilua::{LuaApiMut, Val};

    #[test]
    fn autocast_internal_output_has_two_booleans() {
        let env = WowLuaEnv::new().expect("Lua environment should initialize");
        let mut lua = env.rilua_mut();
        let state = lua.state_mut();
        let saved_base = state.base;
        let saved_top = state.top;
        state.base = saved_top;
        state.push(Val::Num(1.0));
        state.push(Val::Num(0.0));

        // Publisher VERIFIED; handler-to-publisher edge UNKNOWN (R88j.1/.2 addendum).
        // This checks only the simulator's internal output, not the public return.
        let count = c_spell_book_get_spell_book_item_auto_cast(state)
            .expect("internal autocast output should complete");
        assert_eq!(count, 2);
        assert!(matches!(state.stack_get(state.top - 2), Val::Bool(_)));
        assert!(matches!(state.stack_get(state.top - 1), Val::Bool(_)));

        state.top = saved_top;
        state.base = saved_base;
    }
}
