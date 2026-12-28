use crate::c_api::helpers::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, extract_frame_id, extract_frame_slot_zero_id};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use crate::widget::{Frame, is_drawn_region, is_region_object};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register_c_widget_surface(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_Widget")?;
    table_set_rust_fn_static(state, table_ref, "IsFrameWidget", is_frame_widget)?;
    if ACTIVE != ClientProfile::Wrath {
        table_set_rust_fn_static(state, table_ref, "IsWidget", is_widget)?;
        table_set_rust_fn_static(state, table_ref, "IsRenderableWidget", is_renderable_widget)?;
    }
    Ok(())
}

// Clean-room answer 345 part 2: both read slot 0 without metamethods and test only the class.
fn is_widget(state: &mut LuaState) -> LuaResult<u32> {
    push_class_test(state, is_region_object)
}

fn is_renderable_widget(state: &mut LuaState) -> LuaResult<u32> {
    push_class_test(state, is_drawn_region)
}

fn push_class_test(state: &mut LuaState, has_class: fn(&Frame) -> bool) -> LuaResult<u32> {
    let id = extract_frame_slot_zero_id(state, stack_val(state, 1));
    let recognized = {
        let sim = borrow_state(state)?;
        id.and_then(|id| sim.widgets.get(id)).is_some_and(has_class)
    };
    state.push(Val::Bool(recognized));
    Ok(1)
}

fn is_frame_widget(state: &mut LuaState) -> LuaResult<u32> {
    let is_frame = extract_frame_id(state, stack_val(state, 1)).is_some();
    state.push(Val::Bool(is_frame));
    Ok(1)
}
