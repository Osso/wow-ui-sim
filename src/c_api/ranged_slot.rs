#[cfg(not(feature = "client-wrath"))]
use crate::c_api::helpers::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
#[cfg(not(feature = "client-wrath"))]
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
#[cfg(not(feature = "client-wrath"))]
use rilua::vm::state::LuaState;
#[cfg(not(feature = "client-wrath"))]
use rilua::{LuaResult, Val};

#[derive(Clone, Copy, Debug)]
pub struct RangedSlotState {
    /// INFERRED R88dv: the clients with the original weapon rules show the slot;
    /// Mists and Retail have no ranged slot.
    pub shown: bool,
    pub active_repeat_spell: Option<u32>,
}

impl Default for RangedSlotState {
    fn default() -> Self {
        Self {
            shown: matches!(
                ACTIVE,
                ClientProfile::Era | ClientProfile::Anniversary | ClientProfile::WowForever
            ),
            active_repeat_spell: None,
        }
    }
}

#[cfg(not(feature = "client-wrath"))]
pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_PaperDollInfo")?;
    table_set_rust_fn_static(state, namespace, "IsRangedSlotShown", is_ranged_slot_shown)
}

#[cfg(not(feature = "client-wrath"))]
fn is_ranged_slot_shown(state: &mut LuaState) -> LuaResult<u32> {
    let shown = borrow_state(state)?.ranged_slot.shown;
    state.push(Val::Bool(shown));
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetRangedSlotShown", set_ranged_slot_shown)
}

#[cfg(not(feature = "client-wrath"))]
fn set_ranged_slot_shown(state: &mut LuaState) -> LuaResult<u32> {
    let shown = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.ranged_slot.shown = shown;
    Ok(0)
}
