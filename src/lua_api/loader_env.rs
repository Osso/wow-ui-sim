//! Lightweight loader environment for addon loading.

use super::env::WowLuaEnv;
use super::globals::security::mark_secure_replay_state;
use super::methods::create_string;
use crate::Result;
use crate::lua_api::methods::{call_function_state_multi, create_table};
use crate::lua_api::script_helpers::call_error_handler_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::Val;
use rilua::vm::state::LuaState;
use rilua::{Function, LuaApiMut};
use std::cell::{Ref, RefMut};
use std::marker::PhantomData;
use std::ptr::NonNull;
use std::rc::Rc;

use super::state::SimState;

pub(crate) enum GeneratedChunkArg {
    String(String),
    Number(f64),
    FontStringCreator,
    /// The W13 XML-wrapper evaluate helper, bound by
    /// `crate::loader::helpers::evaluate_prelude` as a local so scoped
    /// chunks never resolve `debug` in their (unpack-only) fenv.
    XmlWrapperEvaluate,
}

pub struct LoaderEnv<'a> {
    lua: Rc<std::cell::RefCell<rilua::Lua>>,
    state: Rc<std::cell::RefCell<SimState>>,
    current_state: Option<NonNull<LuaState>>,
    _marker: PhantomData<&'a WowLuaEnv>,
}

impl<'a> LoaderEnv<'a> {
    pub fn new(env: &'a WowLuaEnv) -> Self {
        Self {
            lua: Rc::clone(&env.lua),
            state: Rc::clone(&env.state),
            current_state: None,
            _marker: PhantomData,
        }
    }

    pub fn from_parts(
        lua: Rc<std::cell::RefCell<rilua::Lua>>,
        state: Rc<std::cell::RefCell<SimState>>,
    ) -> LoaderEnv<'static> {
        Self::from_parts_with_state(lua, state, None)
    }

    pub fn from_parts_active(
        lua: Rc<std::cell::RefCell<rilua::Lua>>,
        state: Rc<std::cell::RefCell<SimState>>,
        current_state: &mut LuaState,
    ) -> LoaderEnv<'static> {
        Self::from_parts_with_state(lua, state, Some(NonNull::from(current_state)))
    }

    fn from_parts_with_state(
        lua: Rc<std::cell::RefCell<rilua::Lua>>,
        state: Rc<std::cell::RefCell<SimState>>,
        current_state: Option<NonNull<LuaState>>,
    ) -> LoaderEnv<'static> {
        LoaderEnv {
            lua,
            state,
            current_state,
            _marker: PhantomData,
        }
    }

    fn load_dynamic_chunk_without_slots(
        state: &mut LuaState,
        code: &str,
        tag: &str,
    ) -> Result<rilua::Function> {
        let saved_slots = state.global_slots.take();
        let cache_tag = format!("{tag}-no-global-slots");
        let result = crate::loader::chunk_cache::load_chunk(state, code, &cache_tag)
            .map_err(|e| crate::Error::Other(e.to_string()));
        state.global_slots = saved_slots;
        result
    }

    pub fn with_state<T, E>(
        &self,
        f: impl FnOnce(&mut LuaState) -> std::result::Result<T, E>,
    ) -> std::result::Result<T, E> {
        match self.current_state {
            Some(mut current_state) => {
                let state = unsafe { current_state.as_mut() };
                f(state)
            }
            None => {
                let mut lua = self.lua.borrow_mut();
                f(lua.state_mut())
            }
        }
    }

    fn loading_addon_uses_secure_env(&self) -> bool {
        let state = self.state.borrow();
        state.loading_addon_secure_env.unwrap_or_else(|| {
            state
                .loading_addon_index
                .and_then(|idx| state.addons.get(idx as usize))
                .is_some_and(|addon| addon.use_secure_env)
        })
    }

    fn apply_generated_chunk_environment(
        &self,
        state: &mut LuaState,
        func: &Function,
    ) -> Result<()> {
        let secure_addon = self.loading_addon_uses_secure_env();
        if secure_addon {
            // Retail 12.1.5 uses the temporary proxy; other profiles use secureenv.
            mark_secure_replay_state(state, func)?;
        }
        let preserve_secure_replay = secure_addon
            && crate::client_profile::is_active_retail_12_1_5()
            && super::methods::borrow_state(state)?
                .loading_scoped_script_env
                .is_some();
        if preserve_secure_replay {
            return Ok(());
        }
        apply_loading_scoped_fenv_state(state, func)
    }

    /// Execute generated code, passing the XML-wrapper evaluate helper
    /// as the first chunk argument. Script-bearing hosts use this so
    /// inline bodies evaluate without any global lookup; other hosts
    /// keep the plain `exec` vararg contract.
    pub(crate) fn exec_with_evaluate(&self, code: &str) -> Result<()> {
        self.exec_chunk(code, true, &[], true)
    }

    pub fn exec(&self, code: &str) -> Result<()> {
        self.exec_chunk(code, true, &[], false)
    }

    pub(crate) fn exec_with_result(&self, code: &str) -> Result<Vec<Val>> {
        self.exec_chunk_with_result(code, true, &[], false)
    }

    pub(crate) fn exec_with_result_and_evaluate(&self, code: &str) -> Result<Vec<Val>> {
        self.exec_chunk_with_result(code, true, &[], true)
    }

    pub fn exec_public(&self, code: &str) -> Result<()> {
        self.exec_chunk(code, false, &[], false)
    }

    /// Execute generated code with a fresh argument table and no additional Lua locals.
    pub(crate) fn exec_with_args(&self, code: &str, args: &[GeneratedChunkArg]) -> Result<()> {
        self.exec_chunk(code, true, args, false)
    }

    fn exec_chunk(
        &self,
        code: &str,
        use_loading_environment: bool,
        args: &[GeneratedChunkArg],
        use_evaluate: bool,
    ) -> Result<()> {
        self.with_state(|state| {
            let func = Self::load_dynamic_chunk_without_slots(state, code, "loader-exec")?;
            if use_loading_environment {
                self.apply_generated_chunk_environment(state, &func)?;
            }
            let mut call_args = Vec::new();
            if use_evaluate && crate::loader::helpers::uses_native_xml_wrapper_text() {
                call_args.push(
                    super::globals::loader_script_bindings::evaluate_xml_wrapper_value(state),
                );
            }
            if !args.is_empty() {
                call_args.push(create_generated_args_table(state, args)?);
            }
            crate::lua_api::script_helpers::call_void_function_state(
                state,
                Val::Function(func.gc_ref()),
                &call_args,
            )
            .map_err(crate::Error::Other)
        })
    }

    fn exec_chunk_with_result(
        &self,
        code: &str,
        use_loading_environment: bool,
        args: &[GeneratedChunkArg],
        use_evaluate: bool,
    ) -> Result<Vec<Val>> {
        self.with_state(|state| {
            let func = Self::load_dynamic_chunk_without_slots(state, code, "loader-exec")?;
            if use_loading_environment {
                self.apply_generated_chunk_environment(state, &func)?;
            }
            let mut call_args = Vec::new();
            if use_evaluate && crate::loader::helpers::uses_native_xml_wrapper_text() {
                call_args.push(
                    super::globals::loader_script_bindings::evaluate_xml_wrapper_value(state),
                );
            }
            if !args.is_empty() {
                call_args.push(create_generated_args_table(state, args)?);
            }
            call_function_state_multi(state, Val::Function(func.gc_ref()), &call_args)
                .map_err(|error| crate::Error::Other(error.to_string()))
        })
    }

    pub fn exec_with_varargs(
        &self,
        code: &str,
        name: &str,
        addon_name: &str,
        addon_table: Val,
    ) -> Result<()> {
        self.with_state(|state| {
            let saved_slots = state.global_slots.take();
            let func = LuaApiMut::load_bytes(state, code.as_bytes(), name)?;
            state.global_slots = saved_slots;
            let addon_name = create_string(state, addon_name);
            crate::lua_api::methods::call_function_state(
                state,
                Val::Function(func.gc_ref()),
                &[addon_name, addon_table],
            )?;
            Ok(())
        })
    }

    pub fn fire_event_with_args(&self, event: &str, args: &[Val]) -> Result<()> {
        let saved_top = self.with_state(|state| {
            let saved_top = state.top;
            for value in args {
                state.push(*value);
            }
            Ok::<_, crate::Error>(saved_top)
        })?;
        let result = self.fire_rooted_event(event, args);
        self.with_state(|state| {
            state.top = saved_top;
            result
        })
    }

    fn fire_rooted_event(&self, event: &str, args: &[Val]) -> Result<()> {
        let listeners = self.with_state(|state| {
            crate::c_api::restricted_actions::apply_host_event(state, event)?;
            #[cfg(feature = "retail-12-0-5")]
            crate::c_api::aura_entry::apply_entry_event(state, event)?;
            Ok::<Vec<u64>, crate::Error>(crate::lua_api::script_helpers::get_event_listeners(
                state, event,
            ))
        })?;
        for widget_id in listeners {
            let result: std::result::Result<(), crate::Error> = self.with_state(|state| {
                let handlers = crate::lua_api::script_helpers::get_scripts_for_dispatch(
                    state, widget_id, "OnEvent",
                );
                if handlers.is_empty() {
                    return Ok(());
                }
                let frame = crate::lua_api::methods::frame_ref(state, widget_id)?;
                let event_name = crate::lua_api::methods::create_string(state, event);
                let mut call_args = Vec::with_capacity(args.len() + 2);
                call_args.push(frame);
                call_args.push(event_name);
                call_args.extend_from_slice(args);
                for handler in handlers {
                    let previous_addon = {
                        let mut sim = self.state.borrow_mut();
                        let owner = sim
                            .widgets
                            .get(widget_id)
                            .and_then(|frame| frame.owner_addon);
                        std::mem::replace(&mut sim.executing_addon_index, owner)
                    };
                    if let Err(error) = crate::lua_api::script_helpers::call_frame_handler_state(
                        state,
                        widget_id,
                        handler,
                        &call_args,
                        Some(event),
                    ) {
                        call_error_handler_state(state, &error);
                    }
                    self.state.borrow_mut().executing_addon_index = previous_addon;
                }
                Ok(())
            });
            if let Err(error) = result {
                self.with_state(|state| {
                    call_error_handler_state(state, &error.to_string());
                    Ok::<(), crate::Error>(())
                })?;
            }
        }
        Ok(())
    }

    pub fn restore_post_cleanup_globals(&self) -> crate::Result<()> {
        let mut lua = self.lua.borrow_mut();
        super::workarounds::restore_post_cleanup_globals(&mut lua, Rc::clone(&self.state))
    }

    pub fn create_addon_table(&self) -> Result<Val> {
        self.with_state(create_addon_table_state)
    }

    pub fn lua(&self) -> &Rc<std::cell::RefCell<rilua::Lua>> {
        &self.lua
    }

    pub fn rilua(&self) -> Ref<'_, rilua::Lua> {
        self.lua.borrow()
    }

    pub fn rilua_mut(&self) -> RefMut<'_, rilua::Lua> {
        self.lua.borrow_mut()
    }

    pub fn state(&self) -> &Rc<std::cell::RefCell<SimState>> {
        &self.state
    }

    /// The TOC files parsed in this UI session.
    pub fn toc_cache(&self) -> Rc<crate::toc::TocCache> {
        self.state.borrow().toc_cache()
    }
}

fn create_generated_args_table(state: &mut LuaState, args: &[GeneratedChunkArg]) -> Result<Val> {
    let table_ref = state
        .gc
        .alloc_table(rilua::vm::table::Table::with_sizes(args.len(), 1));
    let mut positional_index = 0;
    for arg in args {
        let value = match arg {
            GeneratedChunkArg::String(text) => create_string(state, text),
            GeneratedChunkArg::Number(number) => Val::Num(*number),
            GeneratedChunkArg::XmlWrapperEvaluate => {
                super::globals::loader_script_bindings::evaluate_xml_wrapper_value(state)
            }
            GeneratedChunkArg::FontStringCreator => {
                table_set_rust_fn_static(
                    state,
                    table_ref,
                    "__createFontString",
                    crate::lua_api::frame::methods::button_anchor_hierarchy::create_font_string_for_xml,
                )
                .map_err(|error| crate::Error::Other(error.to_string()))?;
                continue;
            }
        };
        positional_index += 1;
        let table = state.gc.tables.get_mut(table_ref).ok_or_else(|| {
            crate::Error::Other("generated XML arguments table is invalid".into())
        })?;
        table
            .raw_set(
                Val::Num(positional_index as f64),
                value,
                &state.gc.string_arena,
            )
            .map_err(|error| crate::Error::Other(error.to_string()))?;
    }
    state.gc.barrier_back(table_ref);
    Ok(Val::Table(table_ref))
}

pub(crate) fn apply_loading_scoped_fenv_state(state: &mut LuaState, func: &Function) -> Result<()> {
    let scoped_env = {
        let sim = super::methods::borrow_state(state)?;
        sim.loading_scoped_script_env
    };
    let Some(Val::Table(env_ref)) = scoped_env else {
        return Ok(());
    };
    let env = rilua::Table::from_gc_ref(env_ref);
    rilua::api::state_set_fenv(state, func, &env)?;
    Ok(())
}

pub(crate) fn create_addon_table(lua: &mut rilua::Lua) -> Result<Val> {
    create_addon_table_state(lua.state_mut())
}

pub(crate) fn create_addon_table_state(state: &mut LuaState) -> Result<Val> {
    let table = create_table(state);
    let Val::Table(table_ref) = table else {
        unreachable!("create_table must return a table");
    };
    table_set_rust_fn_static(state, table_ref, "unpack", addon_table_unpack)?;
    Ok(table)
}

fn addon_table_unpack(state: &mut LuaState) -> rilua::LuaResult<u32> {
    let table = state.stack_get(state.base);
    let values = addon_table_values(state, table);
    for value in values {
        state.push(value);
    }
    Ok(4)
}

fn addon_table_values(state: &LuaState, table: Val) -> [Val; 4] {
    let Val::Table(table_ref) = table else {
        return [Val::Nil, Val::Nil, Val::Nil, Val::Nil];
    };
    let Some(table) = state.gc.tables.get(table_ref) else {
        return [Val::Nil, Val::Nil, Val::Nil, Val::Nil];
    };
    let values = table.array_slice();
    [
        values.first().copied().unwrap_or(Val::Nil),
        values.get(1).copied().unwrap_or(Val::Nil),
        values.get(2).copied().unwrap_or(Val::Nil),
        values.get(3).copied().unwrap_or(Val::Nil),
    ]
}
