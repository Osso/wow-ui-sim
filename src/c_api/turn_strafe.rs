//! Turn/strafe presets operate on the working account bindings.

use rilua::vm::gc::arena::GcRef;
use rilua::vm::{state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::sim_substates::Keybindings;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};

// Retail KeyBindingsDocumentation.lua:230–241.
#[derive(PartialEq, Eq, Clone, Copy)]
enum Style {
    Modern = 0,
    Legacy = 1,
    Custom = 2,
}

const PRESETS: [(Style, [&str; 2]); 2] = [
    (Style::Modern, ["STRAFELEFT", "STRAFERIGHT"]),
    (Style::Legacy, ["TURNLEFT", "TURNRIGHT"]),
];
const PRIMARY_KEYS: [&str; 2] = ["A", "D"];
const NEEDS_DIALOG: &str = "accountNeedsTurnStrafeDialog";

pub(crate) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    // Forever 70707 KeyBindingsDocumentation.lua:133–142 and 230–241.
    if ACTIVE == ClientProfile::WowForever {
        // Forever KeyBindingsDocumentation.lua:109.
        table_set_rust_fn_static(state, namespace, "GetTurnStrafeStyle", get_style)?;
        return table_set_rust_fn_static(state, namespace, "SetTurnStrafeStyle", set_style);
    }
    if !ACTIVE.uses_retail_model() {
        return Ok(());
    }
    table_set_rust_fn_static(state, namespace, "GetTurnStrafeStyle", get_style)?;
    table_set_rust_fn_static(state, namespace, "SetTurnStrafeStyle", set_style)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "UpdateTurnStrafeBindingsForCharacter",
        update_bindings,
    )
}

fn matches_preset(bindings: &Keybindings, actions: [&str; 2]) -> bool {
    PRIMARY_KEYS.into_iter().zip(actions).all(|(key, action)| {
        bindings
            .table
            .base
            .iter()
            .any(|(bound, current)| bound == key && current == action)
    })
}

// INFERRED from R88h146: compare working base bindings, not transient overrides.
fn classify(bindings: &Keybindings) -> Style {
    PRESETS
        .iter()
        .find(|(_, actions)| matches_preset(bindings, *actions))
        .map_or(Style::Custom, |(style, _)| *style)
}

fn get_style(state: &mut LuaState) -> LuaResult<u32> {
    let style = classify(&borrow_state(state)?.keybindings);
    state.push(Val::Num(f64::from(style as u8)));
    Ok(1)
}

fn set_style(state: &mut LuaState) -> LuaResult<u32> {
    let requested = f64::from_stack(state, 1)?;
    let Some((_, actions)) = PRESETS
        .into_iter()
        .find(|(style, _)| f64::from(*style as u8) == requested)
    else {
        return Err(runtime_error(
            "SetTurnStrafeStyle accepts only Modern or Legacy",
        ));
    };
    if apply_preset(state, actions)? {
        fire_named_event_state(state, "UPDATE_BINDINGS", &[]);
    }
    Ok(0)
}

fn apply_preset(state: &LuaState, actions: [&str; 2]) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    if matches_preset(&sim.keybindings, actions) {
        return Ok(false);
    }
    for (key, action) in PRIMARY_KEYS.into_iter().zip(actions) {
        sim.keybindings.set(key, action);
    }
    Ok(true)
}

// INFERRED: the working account consumes its one-shot preference before notifying.
fn update_bindings(state: &mut LuaState) -> LuaResult<u32> {
    let notify = {
        let sim = borrow_state(state)?;
        if !sim.cvars.get_bool(NEEDS_DIALOG) {
            return Ok(0);
        }
        if !sim.cvars.set(NEEDS_DIALOG, "0") {
            return Err(runtime_error(
                "could not clear the turn/strafe dialog preference",
            ));
        }
        classify(&sim.keybindings) != Style::Legacy
    };
    if notify {
        fire_named_event_state(state, "NOTIFY_TURN_STRAFE_CHANGE", &[]);
    }
    Ok(0)
}
