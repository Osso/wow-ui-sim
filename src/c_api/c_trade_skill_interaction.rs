//! Profession respec request lifecycle and supplied workstation proximity.
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::HashSet;

#[derive(Clone, Debug, Default)]
pub(crate) struct ProfessionInteraction {
    pending_respec: Option<i32>,
    at_respec_npc: bool,
    submitted_respec: Option<i32>,
    nearby: HashSet<i32>,
}
fn supported() -> bool {
    matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever)
}
pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if supported() {
        let ns = super::ensure_namespace(state, "C_TradeSkillUI")?;
        for (name, handler) in [
            ("CheckRespecNPC", check_respec as rilua::RustFn),
            ("ConfirmProfessionRespec", confirm_respec),
            ("CancelProfessionRespec", cancel_respec),
            ("IsNearProfessionSpellFocus", near_focus),
        ] {
            table_set_rust_fn_static(state, ns, name, handler)?;
        }
    }
    Ok(())
}
pub(crate) fn register_admin(b: TableBuilder) -> LuaResult<TableBuilder> {
    if !supported() {
        return Ok(b);
    }
    b.set_function("SetProfessionRespecRequest", set_respec)?
        .set_function("GetSubmittedProfessionRespec", submitted)?
        .set_function("SetNearProfessionSpellFocus", set_near_focus)
}
fn set_respec(state: &mut LuaState) -> LuaResult<u32> {
    let pending = Option::<i32>::from_stack(state, 1)?;
    let at_npc = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    sim.crafting.interaction.pending_respec = pending;
    sim.crafting.interaction.at_respec_npc = at_npc;
    sim.crafting.interaction.submitted_respec = None;
    Ok(0)
}
fn check_respec(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.crafting.interaction.at_respec_npc;
    state.push(Val::Bool(value));
    Ok(1)
}
fn confirm_respec(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let interaction = &mut sim.crafting.interaction;
    if interaction.at_respec_npc
        && let Some(id) = interaction.pending_respec.take()
    {
        interaction.submitted_respec = Some(id);
    }
    Ok(0)
}
fn cancel_respec(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.crafting.interaction.pending_respec = None;
    Ok(0)
}
fn submitted(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.crafting.interaction.submitted_respec;
    state.push(value.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}
fn near_focus(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let value = borrow_state(state)?
        .crafting
        .interaction
        .nearby
        .contains(&id);
    state.push(Val::Bool(value));
    Ok(1)
}
fn set_near_focus(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let near = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    let nearby = &mut sim.crafting.interaction.nearby;
    if near {
        nearby.insert(id);
    } else {
        nearby.remove(&id);
    }
    Ok(0)
}
