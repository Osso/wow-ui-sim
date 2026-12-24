//! Minimap tracking tooltips: `SetTracking` of Wrath and `SetTrackingSpell` of the
//! vanilla clients. INFERRED from the stock callers.

use super::content::{apply_tooltip_lines, replace_with_spell_then_show};
use super::pet_totem::{colored_line, global_text};
use crate::c_api::classic_tracking::active;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, frame_id_from_stack};
use crate::lua_api::tooltip::TooltipLine;
use crate::lua_bridge::table_set_rust_fn;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, runtime_error};

pub(super) fn register(state: &mut LuaState, metatable: GcRef<Table>) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Wrath {
        table_set_rust_fn(state, metatable, "SetTracking", set_tracking)?;
    }
    if ACTIVE.is_vanilla_client() {
        table_set_rust_fn(state, metatable, "SetTrackingSpell", set_tracking_spell)?;
    }
    Ok(())
}

/// Shows the active tracking spell and returns whether there is one.
fn show_active_spell(state: &mut LuaState, tooltip_id: u64) -> LuaResult<bool> {
    let Some(spell_id) = active(&*borrow_state(state)?) else {
        return Ok(false);
    };
    replace_with_spell_then_show(state, tooltip_id, spell_id)
}

fn set_tracking_spell(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    show_active_spell(state, tooltip_id)?;
    Ok(0)
}

/// Without an active spell, the button tells how to choose one.
fn set_tracking(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    if !show_active_spell(state, tooltip_id)? {
        let lines = vec![no_tracking_line(state)?];
        apply_tooltip_lines(state, tooltip_id, lines, None, None, true)?;
    }
    Ok(0)
}

fn no_tracking_line(state: &mut LuaState) -> LuaResult<TooltipLine> {
    let hint = global_text(state, "MINIMAP_TRACKING_TOOLTIP_NONE")
        .ok_or_else(|| runtime_error("tooltip setter requires MINIMAP_TRACKING_TOOLTIP_NONE"))?;
    let line = colored_line(state, hint, "NORMAL_FONT_COLOR")?;
    Ok(TooltipLine { wrap: true, ..line })
}
