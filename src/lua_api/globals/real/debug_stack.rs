//! `debugstack`: the frames of the call stack as text. See `docs/specs/debugstack.md`.

use super::stdlib_arguments::coerce_number;
use crate::lua_api::methods::{call_function_state, create_string, table_get, val_to_string};
use crate::lua_api::script_helpers::{new_rust_script_closure, rust_closure_upvalues};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

const DEFAULT_TOP_FRAMES: i64 = 12;
const DEFAULT_BOTTOM_FRAMES: i64 = 10;
/// `LUA_IDSIZE` less the terminator: the longest `=name` source.
const LONGEST_NAME: usize = 59;
/// The longest first line of a text chunk in its function location.
const LONGEST_TEXT_LINE: usize = 43;

/// The function keeps `debug.getinfo`, so a change of the `debug` table has no effect on it.
pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    let debug = LuaApiMut::get_global_val(lua, "debug");
    let state = lua.state_mut();
    let getinfo = table_get(state, debug, "getinfo");
    let function = new_rust_script_closure(state, debugstack, "debugstack", vec![getinfo]);
    LuaApiMut::set_global_val(lua, "debugstack", function)
}

/// `debugstack([coroutine,] [level [, top [, bottom]]])`.
fn debugstack(state: &mut LuaState) -> LuaResult<u32> {
    let getinfo = rust_closure_upvalues(state)?[0];
    let first = stack_val(state, 1);
    let thread = matches!(first, Val::Thread(_)).then_some(first);
    let shift = usize::from(thread.is_some());
    let mut number = |index: usize, default: i64| {
        let value = stack_val(state, index + shift);
        coerce_number(state, value).map_or(default, |number| number as i64)
    };
    // Level 0 is this function on its own stack, and the last called function on another one.
    let level = number(1, i64::from(thread.is_none()));
    let top = number(2, DEFAULT_TOP_FRAMES);
    let bottom = number(3, DEFAULT_BOTTOM_FRAMES);
    let text = StackReader { getinfo, thread }.write(state, level, top, bottom)?;
    let text = create_string(state, &text);
    state.push(text);
    Ok(1)
}

struct StackReader {
    getinfo: Val,
    thread: Option<Val>,
}

impl StackReader {
    /// `top` frames from `level`, then `...` and the last `bottom` frames of a longer stack.
    fn write(&self, state: &mut LuaState, level: i64, top: i64, bottom: i64) -> LuaResult<String> {
        let mut text = String::new();
        let elision = level.saturating_add(top);
        let mut current = level;
        while current < elision {
            let Some(frame) = self.frame(state, current)? else {
                return Ok(text);
            };
            text.push_str(&frame.line());
            current += 1;
        }
        let mut resumed = current.saturating_add(1);
        if self.frame(state, resumed.saturating_add(bottom))?.is_some() {
            text.push_str("...");
            while self.frame(state, resumed.saturating_add(bottom))?.is_some() {
                resumed += 1;
            }
            current = resumed;
        }
        while let Some(frame) = self.frame(state, current)? {
            text.push_str(&frame.line());
            current += 1;
        }
        Ok(text)
    }

    fn frame(&self, state: &mut LuaState, level: i64) -> LuaResult<Option<StackFrame>> {
        if level < 0 {
            return Ok(None);
        }
        let options = create_string(state, "Sln");
        let info = match self.thread {
            Some(thread) => {
                let arguments = [thread, Val::Num(level as f64), options];
                call_function_state(state, self.getinfo, &arguments)?
            }
            // `getinfo` has level 0 during its own call.
            None => {
                let arguments = [Val::Num((level + 1) as f64), options];
                call_function_state(state, self.getinfo, &arguments)?
            }
        };
        Ok(StackFrame::read(state, info))
    }
}

struct StackFrame {
    what: String,
    source: String,
    name: String,
    line: f64,
    line_defined: f64,
}

impl StackFrame {
    /// A level without a function has no `what`.
    fn read(state: &mut LuaState, info: Val) -> Option<Self> {
        if !matches!(info, Val::Table(_)) {
            return None;
        }
        let frame = Self {
            what: text_field(state, info, "what"),
            source: text_field(state, info, "source"),
            name: text_field(state, info, "name"),
            line: number_field(state, info, "currentline"),
            line_defined: number_field(state, info, "linedefined"),
        };
        (!frame.what.is_empty() && !frame.source.is_empty()).then_some(frame)
    }

    fn line(&self) -> String {
        let place = if self.what == "C" {
            "C"
        } else {
            self.source.strip_prefix('@').unwrap_or(&self.source)
        };
        let line = if self.line > 0.0 {
            format!("{}:", self.line)
        } else {
            String::new()
        };
        format!("[{place}]:{line} {}\n", self.function())
    }

    fn function(&self) -> String {
        if !self.name.is_empty() {
            format!("in function '{}'", self.name)
        } else if self.what == "main" {
            "in main chunk".to_owned()
        } else if self.line_defined > 0.0 {
            format!("in function <{}:{}>", self.location(), self.line_defined)
        } else {
            "?".to_owned()
        }
    }

    fn location(&self) -> String {
        if let Some(path) = self.source.strip_prefix('@') {
            return path.to_owned();
        }
        if let Some(name) = self.source.strip_prefix('=') {
            return name[..name.floor_char_boundary(LONGEST_NAME)].to_owned();
        }
        let line = self.source.split(['\r', '\n']).next().unwrap_or_default();
        let shown = &line[..line.floor_char_boundary(LONGEST_TEXT_LINE)];
        let mark = if shown.len() < line.len() { "..." } else { "" };
        format!("[string \"{shown}{mark}\"]")
    }
}

fn text_field(state: &mut LuaState, info: Val, key: &str) -> String {
    let value = table_get(state, info, key);
    val_to_string(state, value).unwrap_or_default()
}

fn number_field(state: &mut LuaState, info: Val, key: &str) -> f64 {
    match table_get(state, info, key) {
        Val::Num(number) => number,
        _ => 0.0,
    }
}
