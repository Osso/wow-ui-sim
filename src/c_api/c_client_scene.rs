//! Active scene types reported by the host. The original visibility manager owns its UI mode.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum SceneType {
    Default = 0,
    Minigame = 1,
}

// Retail/Forever ClientSceneDocumentation.lua:10–22, 48–59.
pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_ClientScene")?;
    table_set_rust_fn_static(state, ns, "IsSceneTypeActive", is_scene_active)
}

fn read_scene_type(value: Val) -> LuaResult<SceneType> {
    match value {
        Val::Num(0.0) => Ok(SceneType::Default),
        Val::Num(1.0) => Ok(SceneType::Minigame),
        _ => Err(runtime_error("expected a valid ClientSceneType")),
    }
}

// R88h140, Retail 70688: an omitted or nil type checks for any active record.
fn is_scene_active(state: &mut LuaState) -> LuaResult<u32> {
    let requested = stack_val(state, 1);
    let is_active = {
        let sim = borrow_state(state)?;
        let active = &sim.active_client_scenes;
        match requested {
            Val::Nil => !active.is_empty(),
            value => active.contains(&read_scene_type(value)?),
        }
    };
    state.push(Val::Bool(is_active));
    Ok(1)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetClientSceneActive", set_scene_active)
}

fn set_scene_active(state: &mut LuaState) -> LuaResult<u32> {
    let scene = read_scene_type(stack_val(state, 1))?;
    let Val::Bool(active) = stack_val(state, 2) else {
        return Err(runtime_error("SetClientSceneActive: expected a boolean"));
    };
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        if active {
            sim.active_client_scenes.insert(scene)
        } else {
            sim.active_client_scenes.remove(&scene)
        }
    };
    if changed {
        dispatch_scene_event(state, scene, active)?;
    }
    Ok(0)
}

fn dispatch_scene_event(state: &mut LuaState, scene: SceneType, active: bool) -> LuaResult<()> {
    // INFERRED simulator policy: callbacks see the committed membership change.
    if active {
        dispatch_event_now(
            state,
            "CLIENT_SCENE_OPENED",
            &[Val::Num(f64::from(scene as u8))],
        )
    } else {
        dispatch_event_now(state, "CLIENT_SCENE_CLOSED", &[])
    }
}
