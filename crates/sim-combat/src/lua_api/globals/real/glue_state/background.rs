//! R88ad.9 `GetLoginScreenBackground`: a native background object that accepts
//! the high-resolution file selects it; otherwise the low-resolution file is used.

use super::{CLASSIC, in_client_form};
use crate::c_api::{read_untainted_signed32_argument, read_untainted_string_argument};
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

const NAME: &str = "GetLoginScreenBackground";
const USAGE: &str = if CLASSIC {
    "Usage: GetLoginScreenBackground(\"highresbg\", \"lowresbg\")"
} else {
    "Usage: local result = GetLoginScreenBackground(highResFileID, lowResFileID)"
};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let function = if CLASSIC {
        get_login_screen_background_path
    } else {
        get_login_screen_background
    };
    LuaApiMut::register_function(state, NAME, function)
}

fn get_login_screen_background(state: &mut LuaState) -> LuaResult<u32> {
    let high = read_untainted_signed32_argument(state, 1, USAGE)?;
    let low = read_untainted_signed32_argument(state, 2, USAGE)?;
    let accepted = borrow_state(state)?
        .glue_state
        .login_background_file_ids
        .contains(&high);
    state.push(Val::Num(f64::from(if accepted { high } else { low })));
    Ok(1)
}

/// The Classic screens pass model paths. The simulator has no native background object, so the
/// low-resolution path is the answer (INFERRED from Retail).
fn get_login_screen_background_path(state: &mut LuaState) -> LuaResult<u32> {
    for index in 1..=2 {
        in_client_form(
            state,
            read_untainted_string_argument(state, index, USAGE),
            USAGE,
        )?;
    }
    let low = stack_val(state, 2);
    state.push(low);
    Ok(1)
}
