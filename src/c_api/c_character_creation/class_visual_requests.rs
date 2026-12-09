//! Record the class-visual requests issued by the original Retail Glue screen.

use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, RustFn, Val};

use crate::lua_api::methods::{borrow_state_mut, table_set_static};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};

pub(super) fn update_registration(
    state: &mut LuaState,
    namespace: GcRef<Table>,
    is_glue: bool,
) -> LuaResult<()> {
    let requests: [(&str, RustFn); 3] = [
        ("PlaySpellVisualKitOnCharacter", request_character_visual),
        ("PlaySpellVisualKitOnGround", request_ground_visual),
        ("StopSpellVisualKit", stop_ground_visual),
    ];
    for (name, callback) in requests {
        if is_glue {
            table_set_rust_fn_static(state, namespace, name, callback)?;
        } else {
            table_set_static(state, Val::Table(namespace), name, Val::Nil);
        }
    }
    Ok(())
}

fn request_character_visual(state: &mut LuaState) -> LuaResult<u32> {
    let kit = i32::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .character_creation
        .requested_character_visual_kit = Some(kit);
    Ok(0)
}

fn request_ground_visual(state: &mut LuaState) -> LuaResult<u32> {
    let kit = i32::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .character_creation
        .requested_ground_visual_kit = Some(kit);
    Ok(0)
}

fn stop_ground_visual(state: &mut LuaState) -> LuaResult<u32> {
    let kit = i32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if sim.character_creation.requested_ground_visual_kit == Some(kit) {
        sim.character_creation.requested_ground_visual_kit = None;
    }
    Ok(0)
}
