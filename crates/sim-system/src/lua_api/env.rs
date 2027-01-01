use rilua::LuaApiMut;
pub(crate) use sim_base::lua_api::env::WowLuaAppData;
pub(crate) use sim_base::lua_api::env::next_timer_id;
use std::cell::RefCell;
use std::rc::Rc;

pub const EVAL_RESULTS_REGISTRY_KEY: &str = "__wow_eval_results";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BootstrapKind {
    Initial,
    Reload,
    HostWorldEntry,
    Logout,
}

pub fn timed_startup_phase<T>(label: &str, action: impl FnOnce() -> T) -> T {
    let phase_start = std::time::Instant::now();
    let result = action();
    crate::logging::eprintln_elapsed(&format!(
        "[Startup] {label} in {:.2?}",
        phase_start.elapsed()
    ));
    result
}

pub fn install_app_data_lua_handle(
    lua: &Rc<RefCell<rilua::Lua>>,
    handle: &Rc<RefCell<rilua::Lua>>,
) {
    let mut lua_ref = lua.borrow_mut();
    let app_data = lua_ref
        .state_mut()
        .app_data_mut::<WowLuaAppData>()
        .expect("WowLuaEnv rilua app_data should always exist");
    app_data.lua = Some(Rc::clone(handle));
}

pub fn clear_app_data_handles(lua: &Rc<RefCell<rilua::Lua>>) {
    let Ok(mut lua_ref) = lua.try_borrow_mut() else {
        return;
    };

    let Some(app_data) = lua_ref.state_mut().app_data_mut::<WowLuaAppData>() else {
        return;
    };

    app_data.lua = None;
    app_data.font_system = None;
}
