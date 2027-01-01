use crate::Result;
use rilua::Function;
use rilua::Val;
use rilua::vm::state::LuaState;

pub fn apply_loading_scoped_fenv_state(state: &mut LuaState, func: &Function) -> Result<()> {
    let scoped_env = {
        let sim = super::methods::borrow_state(state)?;
        sim.loading_scoped_script_env
    };
    let Some(Val::Table(env_ref)) = scoped_env else {
        return Ok(());
    };
    if !matches!(
        state.gc.closures.get(func.gc_ref()),
        Some(rilua::vm::closure::Closure::Lua(_))
    ) {
        return Ok(());
    }
    let env = rilua::Table::from_gc_ref(env_ref);
    rilua::api::state_set_fenv(state, func, &env)?;
    Ok(())
}
