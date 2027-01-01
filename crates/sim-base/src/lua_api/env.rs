use super::state::SimState;
use crate::font::WowFontSystem;
use crate::lua_api::methods::borrow_state_mut;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;
use std::cell::RefCell;
use std::rc::Rc;

/// Allocate the next opaque timer id for this environment.
///
/// Native WoW has one timer-id space per client. Each `WowLuaEnv` is a
/// separate simulated client, so the counter lives in `SimState` instead of a
/// process-global static that parallel environments would share.
pub fn next_timer_id(state: &mut LuaState) -> LuaResult<u64> {
    Ok(borrow_state_mut(state)?.allocate_timer_id())
}

#[derive(Clone)]
pub struct WowLuaAppData {
    pub sim_state: Rc<RefCell<SimState>>,
    pub lua: Option<Rc<RefCell<rilua::Lua>>>,
    pub font_system: Option<Rc<RefCell<WowFontSystem>>>,
    /// Sticky dirty bit for rebuilding `SimState::on_update_frames` from
    /// registry handler caches when incremental sync could not borrow state.
    pub on_update_cache_dirty: bool,
    /// Pre-interned handles for the hot-literal whitelist. Populated by
    /// `HotLiteralRegistry::install` during bootstrap (Track 1 sub-item 2).
    /// `None` on a fresh VM before the register-globals pass runs.
    pub hot_literals: Option<crate::lua_api::hot_literals::HotLiteralHandles>,
    /// Frozen slot vector for the Track 3 global-slot fast path.
    /// Populated by `global_slots::install` at the end of
    /// `init_lua_state`. `None` on a fresh VM before bootstrap runs.
    pub global_slots: Option<crate::lua_api::global_slots::GlobalSlotTable>,
    pub addon_modules: Option<sim_addon_source::ModuleRegistry>,
    /// The helpers of the generated XML chunks. The registry owns them;
    /// `loader_script_bindings::register_all` sets both.
    pub xml_helpers: Option<[Val; 8]>,
}

impl WowLuaAppData {
    pub fn new(sim_state: Rc<RefCell<SimState>>) -> Self {
        Self {
            sim_state,
            lua: None,
            font_system: None,
            on_update_cache_dirty: true,
            hot_literals: None,
            global_slots: None,
            addon_modules: None,
            xml_helpers: None,
        }
    }
}
