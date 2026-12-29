//! `debuglocals`: the locals and upvalues of a function on the call stack.
//!
//! Clean-room answer 408, part 4: VERIFIED on Retail, PTR, Forever and Mists; INFERRED on Era
//! and Anniversary, which follow Mists. See `docs/specs/debuglocals.md`.

use super::stdlib_arguments::coerce_number;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::frame::methods::core_state::{debug_name, source_location};
use crate::lua_api::methods::{
    borrow_state, call_function_state, extract_frame_slot_zero_id, table_get,
};
use crate::lua_api::script_helpers::call_function_reporting;
use crate::lua_bridge::stack_val;
use rilua::table_security::{
    SecretPayloadKind, TableAccess, can_access_secrets, check_table_access, is_secret_table,
    secret_payload_kind, unwrap_secret,
};
use rilua::vm::closure::Closure;
use rilua::vm::debug_info::get_local_name;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

const MAX_LENGTH: usize = 4095;

/// The first argument is the level and also switches the filter; the client does not read the
/// second one.
pub(super) fn debuglocals(state: &mut LuaState) -> LuaResult<u32> {
    let first = stack_val(state, 1);
    let level = coerce_number(state, first).map_or(1, |level| level.max(1.0) as usize);
    let mut writer = LocalsWriter {
        text: Vec::new(),
        skips_functions_and_userdata: first.is_truthy(),
    };
    if let Some(frame) = frame_at_level(state, level) {
        for (name, value) in frame_variables(state, frame) {
            writer.write_variable(state, &name, value)?;
        }
    }
    writer.text.truncate(MAX_LENGTH);
    let result = state.gc.intern_string(&writer.text);
    state.push(Val::Str(result));
    Ok(1)
}

/// The call stack index of a level, as `lua_getstack` counts: a tail call takes a level of its
/// own and has no variables. The base frame is no level.
fn frame_at_level(state: &LuaState, level: usize) -> Option<usize> {
    let mut remaining = level as i64;
    let mut index = state.ci;
    while remaining > 0 && index > 0 {
        let frame = &state.call_stack[index];
        remaining -= 1;
        if frame.is_lua {
            remaining -= i64::from(frame.tail_calls);
        }
        index -= 1;
    }
    (remaining == 0 && index > 0).then_some(index)
}

/// All locals and unnamed slots of a calling frame, then the upvalues of its function.
fn frame_variables(state: &LuaState, index: usize) -> Vec<(String, Val)> {
    let frame = &state.call_stack[index];
    let slots = frame.base..state.call_stack[index + 1].func;
    let closure = match state.stack_get(frame.func) {
        Val::Function(function) => match state.gc.closures.get(function) {
            Some(Closure::Lua(closure)) => Some(closure),
            _ => None,
        },
        _ => None,
    };
    let pc = frame.saved_pc.saturating_sub(1);
    let locals = slots.enumerate().map(|(position, slot)| {
        let name = closure.and_then(|closure| get_local_name(&closure.proto, position + 1, pc));
        let name = name.unwrap_or("(*temporary)");
        (name.to_owned(), state.stack_get(slot))
    });
    let upvalues = closure.into_iter().flat_map(|closure| {
        let names = closure.proto.upvalue_names.iter().cloned();
        let values = closure.upvalues.iter().map(|&upvalue| {
            let upvalue = state.gc.upvalues.get(upvalue);
            upvalue.map_or(Val::Nil, |upvalue| upvalue.get(&state.stack))
        });
        names.zip(values)
    });
    locals.chain(upvalues).collect()
}

struct LocalsWriter {
    text: Vec<u8>,
    skips_functions_and_userdata: bool,
}

impl LocalsWriter {
    fn is_full(&self) -> bool {
        self.text.len() >= MAX_LENGTH
    }

    fn push(&mut self, text: &str) {
        self.text.extend_from_slice(text.as_bytes());
    }

    fn write_variable(&mut self, state: &mut LuaState, name: &str, value: Val) -> LuaResult<()> {
        if self.is_full() || self.is_skipped(state, value) {
            return Ok(());
        }
        self.push(name);
        self.push("=");
        if let Some(table) = self.write_value(state, value)? {
            self.write_entries(state, table)?;
        }
        self.push("\n");
        Ok(())
    }

    fn write_entries(&mut self, state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
        let mut last_key = Val::Nil;
        let mut is_open = false;
        while !self.is_full()
            && let Some((key, value)) = next_entry(state, table, last_key)?
        {
            last_key = key;
            if self.is_skipped(state, value) {
                continue;
            }
            self.push(if is_open { " " } else { "{\n " });
            is_open = true;
            self.write_key(state, key);
            self.push("=");
            self.write_value(state, value)?;
            self.push("\n");
        }
        if is_open {
            self.push("}");
        }
        Ok(())
    }

    fn is_skipped(&self, state: &LuaState, value: Val) -> bool {
        self.skips_functions_and_userdata
            && match secret_payload_kind(state, value) {
                Some(kind) => matches!(
                    kind,
                    SecretPayloadKind::Function
                        | SecretPayloadKind::Userdata
                        | SecretPayloadKind::LightUserdata
                ),
                None => matches!(
                    value,
                    Val::Function(_) | Val::Userdata(_) | Val::LightUserdata(_)
                ),
            }
    }

    fn write_key(&mut self, state: &LuaState, key: Val) {
        if let Some(kind) = secret_payload_kind(state, key) {
            self.push(&format!("<secret {}>", secret_type_name(kind)));
        } else if let Some(number) = coerce_number(state, key) {
            self.push(&number_text(number));
        } else if let Val::Str(string) = key {
            self.write_bytes_of(state, string);
        } else {
            self.push(key.type_name());
        }
    }

    /// Writes the text of a value. Returns the table whose entries the caller may show.
    fn write_value(&mut self, state: &mut LuaState, value: Val) -> LuaResult<Option<GcRef<Table>>> {
        let value = match secret_payload_kind(state, value) {
            Some(kind) if !can_access_secrets(state) => {
                self.push(&format!("<secret {}>", secret_type_name(kind)));
                return Ok(None);
            }
            Some(_) => {
                self.push("<secret>");
                unwrap_secret(state, value)?
            }
            None => value,
        };
        match value {
            Val::Nil => self.push("nil"),
            Val::Bool(value) => self.push(if value { "true" } else { "false" }),
            Val::Num(number) => self.push(&number_text(number)),
            Val::Str(string) => {
                self.push("\"");
                let start = self.text.len();
                self.write_bytes_of(state, string);
                let line_break = self.text[start..].iter().position(|&byte| byte == b'\n');
                if let Some(length) = line_break {
                    self.text.truncate(start + length);
                }
                self.push("\"");
            }
            Val::Userdata(_) | Val::LightUserdata(_) => self.push("<userdata>"),
            Val::Thread(_) => self.push("<thread>"),
            Val::Function(function) => {
                let location = match state.gc.closures.get(function) {
                    Some(Closure::Lua(closure)) => {
                        format!("{}:{}", closure.proto.source, closure.proto.line_defined)
                    }
                    _ => "=[C]:-1".to_owned(),
                };
                self.push(&format!("<function> defined {location}"));
            }
            Val::Table(table) => return self.write_table_name(state, table),
        }
        Ok(None)
    }

    fn write_table_name(
        &mut self,
        state: &mut LuaState,
        table: GcRef<Table>,
    ) -> LuaResult<Option<GcRef<Table>>> {
        let value = Val::Table(table);
        if is_secret_table(state, value) && !can_access_secrets(state) {
            self.push("<secret table>");
            return Ok(None);
        }
        if check_table_access(state, table, None, TableAccess::Iterate).is_err() {
            self.push("<forbidden table>");
            return Ok(None);
        }
        let to_debug_string = table_get(state, value, "ToDebugString");
        if matches!(to_debug_string, Val::Function(_)) {
            if let Val::Str(string) = call_to_debug_string(state, to_debug_string, value)? {
                self.write_bytes_of(state, string);
            }
        } else if let Some(id) = extract_frame_slot_zero_id(state, value) {
            let text = {
                let sim = borrow_state(state)?;
                let location = source_location(&sim, id).unwrap_or_default();
                format!("{} <{location}>", debug_name(&sim, id))
            };
            self.push(&text);
        } else {
            self.push("<table>");
        }
        Ok(Some(table))
    }

    fn write_bytes_of(&mut self, state: &LuaState, string: GcRef<rilua::vm::string::LuaString>) {
        if let Some(string) = state.gc.string_arena.get(string) {
            self.text.extend_from_slice(string.data());
        }
    }
}

fn next_entry(state: &LuaState, table: GcRef<Table>, key: Val) -> LuaResult<Option<(Val, Val)>> {
    let table = state.gc.tables.get(table);
    table.map_or(Ok(None), |table| table.next(key, &state.gc.string_arena))
}

/// The call is unprotected on Mists. Elsewhere an error goes to the error handler.
fn call_to_debug_string(state: &mut LuaState, function: Val, table: Val) -> LuaResult<Val> {
    if matches!(
        ACTIVE,
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary
    ) {
        return call_function_state(state, function, &[table]);
    }
    let results = call_function_reporting(state, function, &[table]).unwrap_or_default();
    Ok(results.first().copied().unwrap_or(Val::Nil))
}

fn number_text(number: f64) -> String {
    if number.is_nan() {
        "NaN".to_owned()
    } else if number.is_infinite() {
        "Infinite".to_owned()
    } else if number.fract() == 0.0 && number.abs() < i64::MAX as f64 {
        (number as i64).to_string()
    } else {
        format!("{number:.6}")
    }
}

const fn secret_type_name(kind: SecretPayloadKind) -> &'static str {
    match kind {
        SecretPayloadKind::Nil => "nil",
        SecretPayloadKind::Boolean => "boolean",
        SecretPayloadKind::Number => "number",
        SecretPayloadKind::String => "string",
        SecretPayloadKind::Table => "table",
        SecretPayloadKind::Function => "function",
        SecretPayloadKind::Userdata | SecretPayloadKind::LightUserdata => "userdata",
        SecretPayloadKind::Thread => "thread",
    }
}
