//! Lightweight loader environment for addon loading.

use super::env::WowLuaEnv;
use super::globals::security::mark_secure_replay_state;
use super::methods::create_string;
use crate::Result;
use crate::loader::helpers::XML_HELPER_LOCALS;
use crate::lua_api::methods::call_function_state_multi;
use crate::lua_api::script_helpers::{
    ScriptRun, call_error_handler_state, for_each_dispatch_script, report_failed_handler_if_marked,
    run_script_entry_reporting,
};
use rilua::Val;
use rilua::vm::state::LuaState;
use rilua::{Function, LuaApiMut};
pub(crate) use sim_base::lua_api::loader_env::apply_loading_scoped_fenv_state;
pub(crate) use sim_system::lua_api::loader_env::GeneratedChunkArg;
pub(crate) use sim_system::lua_api::loader_env::create_addon_table;
pub(crate) use sim_system::lua_api::loader_env::create_addon_table_state;
use sim_system::lua_api::loader_env::create_generated_args_table;
use sim_system::lua_api::loader_env::stamp_load_source;
use std::cell::{Ref, RefMut};
use std::marker::PhantomData;
use std::ptr::NonNull;
use std::rc::Rc;

use super::state::SimState;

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

    pub fn exec(&self, code: &str) -> Result<()> {
        self.exec_with_arguments(code, |_| None)
    }

    /// As `exec`. The chunk gets the registry table `key` as its argument.
    pub fn exec_with_registry_table(&self, code: &str, key: &'static str) -> Result<()> {
        self.exec_with_arguments(code, |state| {
            Some(crate::lua_api::methods::registry_table_or_create(
                state, key,
            ))
        })
    }

    fn exec_with_arguments(
        &self,
        code: &str,
        argument: impl FnOnce(&mut LuaState) -> Option<Val>,
    ) -> Result<()> {
        self.with_state(|state| {
            let func = Self::load_dynamic_chunk_without_slots(state, code, "loader-exec")?;
            self.apply_generated_chunk_environment(state, &func)?;
            stamp_load_source(state, &func)?;
            let argument = argument(state);
            crate::lua_api::script_helpers::call_void_function_state(
                state,
                Val::Function(func.gc_ref()),
                argument.as_slice(),
            )
            .map_err(crate::Error::Other)
        })
    }

    /// Generated XML chunks receive the argument table before the wrapper evaluator.
    pub(crate) fn exec_with_args(&self, code: &str, args: &[GeneratedChunkArg]) -> Result<()> {
        self.exec_generated(code, args, XML_HELPER_LOCALS).map(drop)
    }

    /// `helper_locals` is `XML_HELPER_LOCALS`, or empty for a chunk that calls no helper.
    pub(crate) fn exec_generated(
        &self,
        code: &str,
        args: &[GeneratedChunkArg],
        helper_locals: &str,
    ) -> Result<Vec<Val>> {
        debug_assert!(
            !helper_locals.is_empty()
                || !XML_HELPER_LOCALS
                    .split(", ")
                    .any(|name| code.contains(name)),
            "the chunk calls an XML helper that it does not declare: {code}"
        );
        self.with_state(|state| {
            // Generated code reads its arguments through the `__args` local, so no
            // statement starts with `(`, which Lua 5.1 can reject as ambiguous.
            let separator = if crate::loader::helpers::uses_native_xml_wrapper_text() {
                '\n'
            } else {
                ' '
            };
            let comma = if helper_locals.is_empty() { "" } else { ", " };
            let source = format!("local __args{comma}{helper_locals} = ...{separator}{code}");
            let func = Self::load_dynamic_chunk_without_slots(state, &source, "loader-exec")?;
            self.apply_generated_chunk_environment(state, &func)?;
            stamp_load_source(state, &func)?;
            let values = Self::generated_values(state, args)?;
            call_function_state_multi(state, Val::Function(func.gc_ref()), &values)
                .map_err(|error| crate::Error::Other(error.to_string()))
        })
    }

    fn generated_values(
        state: &mut LuaState,
        args: &[GeneratedChunkArg],
    ) -> Result<super::globals::loader_script_bindings::XmlChunkArguments> {
        let args = if args.is_empty() {
            Val::Nil
        } else {
            create_generated_args_table(state, args)?
        };
        super::globals::loader_script_bindings::xml_chunk_arguments(state, args)
            .map_err(|error| crate::Error::Other(error.to_string()))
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
                    report_failed_handler_if_marked(state, widget_id, "OnEvent");
                    return Ok(());
                }
                let frame = crate::lua_api::methods::frame_ref(state, widget_id)?;
                let event_name = crate::lua_api::methods::create_string(state, event);
                let mut call_args = Vec::with_capacity(args.len() + 2);
                call_args.push(frame);
                call_args.push(event_name);
                call_args.extend_from_slice(args);
                for_each_dispatch_script(state, &handlers, &call_args, |state, handler| {
                    let previous_addon = {
                        let mut sim = self.state.borrow_mut();
                        let owner = sim
                            .widgets
                            .get(widget_id)
                            .and_then(|frame| frame.owner_addon);
                        std::mem::replace(&mut sim.executing_addon_index, owner)
                    };
                    let run = ScriptRun::limited(widget_id, Some(event));
                    let _ = run_script_entry_reporting(state, run, handler, &call_args);
                    self.state.borrow_mut().executing_addon_index = previous_addon;
                    Ok(())
                })?;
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
