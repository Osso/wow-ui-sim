//! Outgoing invite commands: Retail, PTR and Forever have all of them in `C_PartyInfo`, Mists, Era and
//! Anniversary only the global `RequestInviteFromUnit`.

use super::pending_invites::{push_optional_string, push_string};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
#[cfg(modern_retail_api)]
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
#[cfg(modern_retail_api)]
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

#[derive(Clone, Debug)]
pub(crate) struct OutgoingInvite {
    kind: &'static str,
    name: String,
    guid: Option<String>,
    roles: [Option<bool>; 3],
}

// Retail/Forever PartyInfoDocumentation.lua:69,80,114,519.
// INFERRED: record the server-bound request without inventing membership or settlement.
#[cfg(modern_retail_api)]
pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    for (name, func) in [
        ("ConfirmInviteTravelPass", confirm_travel as rilua::RustFn),
        ("ConfirmInviteUnit", confirm_unit),
        ("ConfirmRequestInviteFromUnit", confirm_request),
        ("RequestInviteFromUnit", request_invite),
    ] {
        table_set_rust_fn_static(state, ns, name, func)?;
    }
    Ok(())
}

/// Classic SlashCommandsOverrides.lua (`/requestinvite`) and UnitPopupUtils.lua.
#[cfg(classic_client_api)]
pub(super) fn register_global(state: &mut LuaState) -> LuaResult<()> {
    let global = state.global;
    table_set_rust_fn_static(state, global, "RequestInviteFromUnit", request_invite)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("GetOutgoingPartyInvite", get_outgoing)
}

#[cfg(modern_retail_api)]
fn confirm_travel(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 2)?;
    record_outgoing(state, "travel", Some(guid), [None; 3])
}

#[cfg(modern_retail_api)]
fn confirm_unit(state: &mut LuaState) -> LuaResult<u32> {
    record_outgoing(state, "invite", None, [None; 3])
}

#[cfg(modern_retail_api)]
fn confirm_request(state: &mut LuaState) -> LuaResult<u32> {
    record_role_request(state, "confirmRequest")
}

fn request_invite(state: &mut LuaState) -> LuaResult<u32> {
    record_role_request(state, "request")
}

fn record_role_request(state: &mut LuaState, kind: &'static str) -> LuaResult<u32> {
    let roles = [
        Option::<bool>::from_stack(state, 2)?,
        Option::<bool>::from_stack(state, 3)?,
        Option::<bool>::from_stack(state, 4)?,
    ];
    record_outgoing(state, kind, None, roles)
}

fn record_outgoing(
    state: &mut LuaState,
    kind: &'static str,
    guid: Option<String>,
    roles: [Option<bool>; 3],
) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    borrow_state_mut(state)?.party_invite_confirmations.outgoing = Some(OutgoingInvite {
        kind,
        name,
        guid,
        roles,
    });
    Ok(0)
}

fn get_outgoing(state: &mut LuaState) -> LuaResult<u32> {
    let Some(request) = borrow_state(state)?
        .party_invite_confirmations
        .outgoing
        .clone()
    else {
        return Ok(0);
    };
    push_string(state, request.kind);
    push_string(state, &request.name);
    push_optional_string(state, request.guid.as_deref());
    for role in request.roles {
        state.push(role.map_or(Val::Nil, Val::Bool));
    }
    Ok(6)
}
