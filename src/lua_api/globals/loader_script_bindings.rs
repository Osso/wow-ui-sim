//! Private loader helpers for XML script binding slots.
//!
//! These are not WoW API globals. The XML loader emits calls to them when it
//! needs to install intrinsic script bindings without going through the public
//! `SetScript` normal-binding path.

use crate::lua_api::env::WowLuaAppData;
use crate::lua_api::methods::frame_id_from_stack;
use crate::lua_api::methods::val_to_string;
use crate::lua_bridge::stack_val;
use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::Val;
use rilua::runtime_error;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::lua_api::globals::loader_script_bindings::XmlChunkArguments;
pub(crate) use sim_base::lua_api::globals::loader_script_bindings::xml_chunk_arguments;
use sim_system::lua_api::globals::loader_script_bindings::ACCEPT_SCRIPT_REGISTRY_KEY;
pub use sim_system::lua_api::globals::loader_script_bindings::EVALUATE_SCRIPT_REGISTRY_KEY;
use sim_system::lua_api::globals::loader_script_bindings::SET_SCRIPT_BINDING_REGISTRY_KEY;
use sim_system::lua_api::globals::loader_script_bindings::XML_ANIMATION_GROUP_REGISTRY_KEY;
use sim_system::lua_api::globals::loader_script_bindings::XML_GLOBAL_REGISTRY_KEY;
use sim_system::lua_api::globals::loader_script_bindings::XML_MISSING_TEMPLATE_REGISTRY_KEY;
use sim_system::lua_api::globals::loader_script_bindings::XML_MIXIN_REGISTRY_KEY;
use sim_system::lua_api::globals::loader_script_bindings::XML_STORE_REGISTRY_KEY;
use sim_system::lua_api::globals::loader_script_bindings::evaluate_xml_wrapper_global;
use sim_system::lua_api::globals::loader_script_bindings::register_private;
use sim_system::lua_api::globals::loader_script_bindings::set_script_binding_from_xml;
use sim_system::lua_api::globals::loader_script_bindings::xml_global;
use sim_system::lua_api::globals::loader_script_bindings::xml_missing_template;
use sim_system::lua_api::globals::loader_script_bindings::xml_mixin;
use sim_system::lua_api::globals::loader_script_bindings::xml_store;

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    let evaluate = if crate::loader::helpers::uses_native_xml_wrapper_text() {
        register_private(
            state,
            EVALUATE_SCRIPT_REGISTRY_KEY,
            evaluate_xml_wrapper_global,
        )
    } else {
        Val::Nil
    };
    let helpers = [
        evaluate,
        register_private(state, ACCEPT_SCRIPT_REGISTRY_KEY, accept_xml_script),
        register_private(
            state,
            SET_SCRIPT_BINDING_REGISTRY_KEY,
            set_script_binding_from_xml,
        ),
        register_private(state, XML_GLOBAL_REGISTRY_KEY, xml_global),
        register_private(state, XML_STORE_REGISTRY_KEY, xml_store),
        register_private(state, XML_MIXIN_REGISTRY_KEY, xml_mixin),
        register_private(
            state,
            XML_MISSING_TEMPLATE_REGISTRY_KEY,
            xml_missing_template,
        ),
        register_private(
            state,
            XML_ANIMATION_GROUP_REGISTRY_KEY,
            crate::lua_api::frame::methods::button_anchor_hierarchy::create_animation_group,
        ),
    ];
    state
        .app_data_mut::<WowLuaAppData>()
        .ok_or_else(|| runtime_error("XML helpers need the app data"))?
        .xml_helpers = Some(helpers);
    Ok(())
}

/// Tells whether the object takes the script. The second result is the function that the kind and
/// the name (arguments 3 and 4) give, or nil.
fn accept_xml_script(state: &mut LuaState) -> LuaResult<u32> {
    let frame_id = frame_id_from_stack(state, 1)?;
    let handler_name = val_to_string(state, stack_val(state, 2))
        .ok_or_else(|| runtime_error("accept xml script: handler name required"))?;
    let accepted = crate::lua_api::frame::methods::text_attribute_event::accept_xml_script(
        state,
        frame_id,
        &handler_name,
    )?;
    let kind = val_to_string(state, stack_val(state, 3));
    let name = val_to_string(state, stack_val(state, 4));
    let handler = match (accepted, kind, name) {
        (true, Some(kind), Some(name)) => {
            crate::lua_api::globals::create_frame::resolve_named_handler(
                state,
                frame_id,
                &handler_name,
                (&kind, &name),
            )?
        }
        _ => None,
    };
    state.push(Val::Bool(accepted));
    state.push(handler.unwrap_or(Val::Nil));
    Ok(2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lua_api::methods::registry_get;
    use crate::lua_api::state::SimState;
    use rilua::LuaApi;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn chunk_arguments_are_the_registered_helpers_and_an_error_before() {
        let mut lua = rilua::Lua::new().unwrap();
        let sim_state = Rc::new(RefCell::new(SimState::default()));
        lua.state_mut().set_app_data(WowLuaAppData::new(sim_state));
        let own = Val::Num(7.0);
        assert!(xml_chunk_arguments(lua.state_mut(), own).is_err());

        register_all(&mut lua).unwrap();

        let arguments = xml_chunk_arguments(lua.state_mut(), own).unwrap();
        let registered = [
            EVALUATE_SCRIPT_REGISTRY_KEY,
            ACCEPT_SCRIPT_REGISTRY_KEY,
            SET_SCRIPT_BINDING_REGISTRY_KEY,
            XML_GLOBAL_REGISTRY_KEY,
            XML_STORE_REGISTRY_KEY,
            XML_MIXIN_REGISTRY_KEY,
            XML_MISSING_TEMPLATE_REGISTRY_KEY,
            XML_ANIMATION_GROUP_REGISTRY_KEY,
        ]
        .map(|key| registry_get(lua.state_mut(), key));
        assert_eq!(arguments[0], own);
        assert_eq!(arguments[1..=registered.len()], registered);
        assert!(
            registered[1..]
                .iter()
                .all(|helper| matches!(helper, Val::Function(_)))
        );
    }
}
