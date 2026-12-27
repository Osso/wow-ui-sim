//! `C_AuthChallenge`: the challenge dialog of `Blizzard_AuthChallengeUI`.
//!
//! The host supplies the start, the form and the result through `A_Admin`; there is no network.
//! VERIFIED on Mists and Retail (clean room answer 345, part 8); INFERRED on PTR, Forever, Era
//! and Anniversary.

use crate::c_api::crafting_input::read_array;
use crate::c_api::helpers::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::protected_globals::refuse_tainted_secure_call;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, extract_frame_id, table_get, val_to_string,
};
use crate::lua_api::taint::{clear_active_stack_taint, restore_active_stack_taint};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val, runtime_error};

mod dialog;

use dialog::{
    DENIED, ERROR, INPUT, WAIT, call, fill_form, has_required_parts, input_box, set_text,
    show_screen, valid_frame,
};

const MAX_INPUTS: usize = 4;

/// A message of the client to the challenge server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuthChallengeReply {
    Submitted(Vec<AuthChallengeValue>),
    Cancelled,
}

#[derive(Clone, PartialEq, Eq)]
pub struct AuthChallengeValue {
    pub input_id: String,
    pub value: String,
}

/// The value can be a password: no log or panic text may show it.
impl std::fmt::Debug for AuthChallengeValue {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: <hidden>", self.input_id)
    }
}

#[derive(Clone, Debug, Default)]
pub struct AuthChallengeState {
    frame: Option<u64>,
    active: bool,
    /// Input IDs of the form on the screen; empty without a form.
    inputs: Vec<String>,
    /// Result of the last finished challenge; a new start does not reset it.
    succeeded: bool,
    pub replies: Vec<AuthChallengeReply>,
}

struct Form {
    prompt: String,
    errors: Vec<String>,
    inputs: Vec<FormInput>,
}

struct FormInput {
    id: String,
    label: String,
    password: bool,
    max_length: f64,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    let functions: [(&'static str, RustFn); 5] = [
        ("SetFrame", set_frame),
        ("Submit", submit),
        ("Cancel", cancel),
        ("OnTabPressed", on_tab_pressed),
        ("DidChallengeSucceed", did_challenge_succeed),
    ];
    let namespace = ensure_namespace(state, "C_AuthChallenge")?;
    for (name, function) in functions {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(builder);
    }
    builder
        .set_function("StartAuthChallenge", host_start)?
        .set_function("SetAuthChallengeForm", host_form)?
        .set_function("FinishAuthChallenge", host_finish)
}

fn set_frame(state: &mut LuaState) -> LuaResult<u32> {
    if refuse_tainted_secure_call(state)? {
        return Ok(0);
    }
    let frame = stack_val(state, 1);
    if !matches!(frame, Val::Table(_)) {
        return Ok(0);
    }
    let id = extract_frame_id(state, frame);
    if id.is_none() || !has_required_parts(state, frame)? {
        return Err(runtime_error("Invalid challenge frame"));
    }
    borrow_state_mut(state)?.auth_challenge.frame = id;
    Ok(0)
}

fn submit(state: &mut LuaState) -> LuaResult<u32> {
    if refuse_tainted_secure_call(state)? {
        return Ok(0);
    }
    let ids = std::mem::take(&mut borrow_state_mut(state)?.auth_challenge.inputs);
    if ids.is_empty() {
        cancel_challenge(state)?;
    } else if let Some(root) = valid_frame(state)? {
        let values = take_values(state, root, ids)?;
        let reply = AuthChallengeReply::Submitted(values);
        borrow_state_mut(state)?.auth_challenge.replies.push(reply);
        show_screen(state, root, WAIT)?;
    } else {
        finish_without_frame(state)?;
    }
    Ok(0)
}

/// Reads and clears the input boxes.
fn take_values(
    state: &mut LuaState,
    root: Val,
    ids: Vec<String>,
) -> LuaResult<Vec<AuthChallengeValue>> {
    let mut values = Vec::with_capacity(ids.len());
    for (index, input_id) in ids.into_iter().enumerate() {
        let input = input_box(state, root, index)?;
        let text = call(state, input, "GetText", &[])?;
        let value = val_to_string(state, text).unwrap_or_default();
        values.push(AuthChallengeValue { input_id, value });
        set_text(state, input, "")?;
    }
    Ok(values)
}

fn cancel(state: &mut LuaState) -> LuaResult<u32> {
    if !refuse_tainted_secure_call(state)? {
        cancel_challenge(state)?;
    }
    Ok(0)
}

fn on_tab_pressed(state: &mut LuaState) -> LuaResult<u32> {
    if refuse_tainted_secure_call(state)? {
        return Ok(0);
    }
    let reverse = !matches!(stack_val(state, 2), Val::Nil | Val::Bool(false));
    if let Some(input) = extract_frame_id(state, stack_val(state, 1)) {
        move_focus(state, input, reverse)?;
    }
    Ok(0)
}

/// Moves the focus from `current` in the shown inputs, with a wrap.
fn move_focus(state: &mut LuaState, current: u64, reverse: bool) -> LuaResult<()> {
    let count = borrow_state(state)?.auth_challenge.inputs.len();
    if count < 2 {
        return Ok(());
    }
    let Some(root) = valid_frame(state)? else {
        return Ok(());
    };
    let step = if reverse { count - 1 } else { 1 };
    for index in 0..count {
        let input = input_box(state, root, index)?;
        if extract_frame_id(state, input) == Some(current) {
            let next = input_box(state, root, (index + step) % count)?;
            call(state, next, "SetFocus", &[])?;
            break;
        }
    }
    Ok(())
}

fn did_challenge_succeed(state: &mut LuaState) -> LuaResult<u32> {
    if refuse_tainted_secure_call(state)? {
        return Ok(0);
    }
    let succeeded = borrow_state(state)?.auth_challenge.succeeded;
    state.push(Val::Bool(succeeded));
    Ok(1)
}

/// `A_Admin.StartAuthChallenge()`: the server sends a challenge.
fn host_start(state: &mut LuaState) -> LuaResult<u32> {
    as_host(state, |state| {
        if borrow_state(state)?.auth_challenge.active {
            cancel_challenge(state)?;
        }
        borrow_state_mut(state)?.auth_challenge.active = true;
        match valid_frame(state)? {
            Some(root) => show_screen(state, root, WAIT),
            None => dispatch_event_now(state, "AUTH_CHALLENGE_UI_INVALID", &[]),
        }
    })
}

/// `A_Admin.SetAuthChallengeForm(prompt, errors, inputs)`: the form of the active challenge
/// arrives. Each input is a table with `id`, `label`, `password` and `maxLength`.
fn host_form(state: &mut LuaState) -> LuaResult<u32> {
    let form = read_form(state)?;
    as_host(state, |state| show_form(state, form))
}

fn show_form(state: &mut LuaState, form: Form) -> LuaResult<()> {
    if !borrow_state(state)?.auth_challenge.active {
        return Ok(());
    }
    if form.inputs.is_empty() || form.inputs.len() > MAX_INPUTS {
        return finish(state, false, Some(ERROR));
    }
    let Some(root) = valid_frame(state)? else {
        return finish_without_frame(state);
    };
    fill_form(state, root, &form)?;
    let ids = form.inputs.into_iter().map(|input| input.id).collect();
    borrow_state_mut(state)?.auth_challenge.inputs = ids;
    show_screen(state, root, INPUT)
}

fn read_form(state: &mut LuaState) -> LuaResult<Form> {
    let prompt = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let errors = read_array(state, stack_val(state, 2))?;
    let rows = read_array(state, stack_val(state, 3))?;
    Ok(Form {
        prompt,
        errors: errors
            .into_iter()
            .filter_map(|error| val_to_string(state, error))
            .collect(),
        inputs: rows
            .into_iter()
            .map(|row| read_form_input(state, row))
            .collect(),
    })
}

/// `A_Admin.FinishAuthChallenge(errorCode)`: the server ends the active challenge; nil is success.
fn host_finish(state: &mut LuaState) -> LuaResult<u32> {
    let error = Option::<String>::from_stack(state, 1)?;
    as_host(state, |state| {
        if !borrow_state(state)?.auth_challenge.active {
            return Ok(());
        }
        let screen = error
            .as_deref()
            .map(|code| if code == "DENIED" { DENIED } else { ERROR });
        finish(state, screen.is_none(), screen)
    })
}

/// The challenge steps are client code: the taint of the host's caller does not apply.
fn as_host(
    state: &mut LuaState,
    step: impl FnOnce(&mut LuaState) -> LuaResult<()>,
) -> LuaResult<u32> {
    let taints = clear_active_stack_taint(state);
    let result = step(state);
    restore_active_stack_taint(state, taints);
    result.map(|()| 0)
}

fn read_form_input(state: &mut LuaState, row: Val) -> FormInput {
    let mut text = |key| {
        let value = table_get(state, row, key);
        val_to_string(state, value).unwrap_or_default()
    };
    let (id, label) = (text("id"), text("label"));
    FormInput {
        id,
        label,
        password: table_get(state, row, "password") == Val::Bool(true),
        max_length: match table_get(state, row, "maxLength") {
            Val::Num(length) => length,
            _ => 0.0,
        },
    }
}

fn cancel_challenge(state: &mut LuaState) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        let challenge = &mut sim.auth_challenge;
        if challenge.active {
            challenge.replies.push(AuthChallengeReply::Cancelled);
        }
    }
    finish(state, false, None)
}

fn finish_without_frame(state: &mut LuaState) -> LuaResult<()> {
    dispatch_event_now(state, "AUTH_CHALLENGE_UI_INVALID", &[])?;
    finish(state, false, None)
}

/// Ends the challenge. Without a last screen the dialog closes.
fn finish(state: &mut LuaState, succeeded: bool, screen: Option<&str>) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        let challenge = &mut sim.auth_challenge;
        if std::mem::take(&mut challenge.active) {
            challenge.succeeded = succeeded;
        }
        challenge.inputs.clear();
    }
    if let Some(root) = valid_frame(state)? {
        match screen {
            Some(screen) => show_screen(state, root, screen)?,
            None => {
                call(state, root, "Hide", &[])?;
            }
        }
    }
    dispatch_event_now(state, "AUTH_CHALLENGE_FINISHED", &[])
}
