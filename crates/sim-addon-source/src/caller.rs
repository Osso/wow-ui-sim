//! The Lua function that directly called the running native function.

use rilua::Val;
use rilua::vm::callinfo::CallInfo;
use rilua::vm::proto::Proto;
use rilua::vm::state::LuaState;

pub(crate) struct Caller<'a> {
    frame: &'a CallInfo,
    pub(crate) proto: &'a Proto,
}

impl<'a> Caller<'a> {
    /// Match the client: only a direct Lua caller names a module file. A C
    /// caller (for example `pcall(import, name)`) has no module origin.
    pub(crate) fn immediate(state: &'a LuaState) -> Option<Self> {
        let below_index = state.ci.checked_sub(1)?;
        let frame = state
            .call_stack
            .get(below_index)
            .filter(|frame| frame.is_lua)?;
        let Val::Function(function) = state.stack_get(frame.func) else {
            return None;
        };
        let closure = state.gc.closures.get(function)?.as_lua()?;
        Some(Self {
            frame,
            proto: closure.proto.as_ref(),
        })
    }

    /// `source:line: ` prefix of the current instruction.
    pub(crate) fn location(&self) -> Option<String> {
        let line_info = &self.proto.line_info;
        let line = line_info
            .get(self.frame.saved_pc.saturating_sub(1))
            .or_else(|| line_info.first())?;
        let source = rilua::error::chunkid(&self.proto.source);
        Some(format!("{source}:{line}: "))
    }
}
