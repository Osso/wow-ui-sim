use crate::lua_api::methods::call_function_state;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

const UNKNOWN_PORTRAIT: &[u8] = b"Interface\\ICONS\\INV_Misc_QuestionMark";

pub fn apply_portrait_file(
    state: &mut LuaState,
    texture: Val,
    file: Option<u32>,
) -> LuaResult<u32> {
    let art = match file {
        Some(file) => Val::Num(file.into()),
        None => Val::Str(state.gc.intern_string_static(UNKNOWN_PORTRAIT)),
    };
    call_texture_method(state, texture, b"SetTexture", &[art])?;
    Ok(0)
}

pub fn call_texture_method(
    state: &mut LuaState,
    texture: Val,
    method: &'static [u8],
    values: &[Val],
) -> LuaResult<()> {
    let key = state.gc.intern_string_static(method);
    let setter = state.gettable(texture, Val::Str(key))?;
    let mut args = Vec::with_capacity(1 + values.len());
    args.push(texture);
    args.extend_from_slice(values);
    call_function_state(state, setter, &args)?;
    Ok(())
}
