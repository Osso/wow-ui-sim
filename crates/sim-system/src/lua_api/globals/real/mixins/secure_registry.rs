use rilua::Val;
use rilua::vm::state::LuaState;
use sim_base::lua_api::globals::create_frame::helpers::secure_mixin_methods;

/// The methods of a secure mixin, else the mixin itself.
pub(super) fn resolve_mixin_methods(state: &mut LuaState, mixin: Val) -> Val {
    match secure_mixin_methods(state, mixin) {
        Val::Nil => mixin,
        methods => methods,
    }
}
