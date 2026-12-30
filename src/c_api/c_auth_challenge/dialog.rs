//! The frames of the challenge dialog: checks, texts, input boxes and screens.

use super::{Form, FormInput, MAX_INPUTS};
use crate::lua_api::methods::{
    borrow_state, call_function_state, create_string, frame_ref, val_to_string,
};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) const WAIT: &str = "WaitFrame";
pub(super) const INPUT: &str = "InputFrame";
pub(super) const DENIED: &str = "DeniedFrame";
pub(super) const ERROR: &str = "ErrorFrame";
const SPINNER: &str = "WaitFrame.AnimFrame.Anim";

/// The parts that `SetFrame` needs, without the input boxes.
const REQUIRED_PARTS: [(&str, &str); 8] = [
    (WAIT, "Frame"),
    (SPINNER, "AnimationGroup"),
    (DENIED, "Frame"),
    (ERROR, "Frame"),
    (INPUT, "Frame"),
    ("InputFrame.Prompt", "FontString"),
    ("InputFrame.Error", "FontString"),
    ("InputFrame.Info", "FontString"),
];

pub(super) fn fill_form(state: &mut LuaState, root: Val, form: &Form) -> LuaResult<()> {
    set_line(state, root, "InputFrame.Prompt", &form.prompt)?;
    set_line(state, root, "InputFrame.Error", &form.errors.join("|n"))?;
    for index in 0..MAX_INPUTS {
        let input = input_box(state, root, index)?;
        match form.inputs.get(index) {
            Some(form_input) => prepare_input(state, input, form_input)?,
            None => {
                call(state, input, "Hide", &[])?;
            }
        }
    }
    set_form_height(state, root, form.inputs.len())
}

fn prepare_input(state: &mut LuaState, input: Val, form_input: &FormInput) -> LuaResult<()> {
    set_text(state, input, "")?;
    let length = Val::Num(form_input.max_length);
    call(state, input, "SetMaxLetters", &[length])?;
    call(
        state,
        input,
        "SetPassword",
        &[Val::Bool(form_input.password)],
    )?;
    let label = part(state, input, "Label")?;
    set_text(state, label, &form_input.label)?;
    call(state, input, "Show", &[])?;
    Ok(())
}

/// INFERRED from the anchors in `Blizzard_AuthChallengeUI.xml`: the client sets the height, the
/// rule is UNKNOWN.
fn set_form_height(state: &mut LuaState, root: Val, inputs: usize) -> LuaResult<()> {
    const TEXT_GAPS: f64 = 18.0 + 18.0;
    const INPUT_STEP: f64 = 40.0 + 20.0;
    const BUTTON_ROW: f64 = 18.0 + 22.0 + 18.0;
    let mut height = TEXT_GAPS + INPUT_STEP * inputs as f64 + BUTTON_ROW;
    for name in ["InputFrame.Prompt", "InputFrame.Info"] {
        let line = part(state, root, name)?;
        if let Val::Num(text_height) = call(state, line, "GetStringHeight", &[])? {
            height += text_height;
        }
    }
    let input_frame = part(state, root, INPUT)?;
    call(state, input_frame, "SetHeight", &[Val::Num(height)])?;
    Ok(())
}

fn set_line(state: &mut LuaState, root: Val, name: &str, text: &str) -> LuaResult<()> {
    let line = part(state, root, name)?;
    set_text(state, line, text)?;
    call(state, line, "SetShown", &[Val::Bool(!text.is_empty())])?;
    Ok(())
}

pub(super) fn set_text(state: &mut LuaState, object: Val, text: &str) -> LuaResult<()> {
    let text = create_string(state, text);
    call(state, object, "SetText", &[text])?;
    Ok(())
}

/// Shows one of the four child frames, then the dialog.
pub(super) fn show_screen(state: &mut LuaState, root: Val, screen: &str) -> LuaResult<()> {
    for name in [WAIT, INPUT, DENIED, ERROR] {
        let child = part(state, root, name)?;
        call(state, child, "SetShown", &[Val::Bool(name == screen)])?;
    }
    if screen == WAIT {
        let spinner = part(state, root, SPINNER)?;
        call(state, spinner, "Play", &[])?;
    }
    call(state, root, "Show", &[])?;
    Ok(())
}

pub(super) fn valid_frame(state: &mut LuaState) -> LuaResult<Option<Val>> {
    let Some(id) = borrow_state(state)?.auth_challenge.frame else {
        return Ok(None);
    };
    let frame = frame_ref(state, id)?;
    Ok(has_required_parts(state, frame)?.then_some(frame))
}

pub(super) fn has_required_parts(state: &mut LuaState, frame: Val) -> LuaResult<bool> {
    for (name, object_type) in REQUIRED_PARTS {
        if !is_object(state, frame, name, object_type)? {
            return Ok(false);
        }
    }
    for index in 0..MAX_INPUTS {
        let input = input_box(state, frame, index)?;
        if !is_object(state, input, "", "EditBox")?
            || !is_object(state, input, "Label", "FontString")?
        {
            return Ok(false);
        }
    }
    Ok(true)
}

fn is_object(state: &mut LuaState, root: Val, name: &str, object_type: &str) -> LuaResult<bool> {
    let object = part(state, root, name)?;
    let Val::Function(_) = part(state, object, "GetObjectType")? else {
        return Ok(false);
    };
    let actual = call(state, object, "GetObjectType", &[])?;
    Ok(val_to_string(state, actual).as_deref() == Some(object_type))
}

pub(super) fn input_box(state: &mut LuaState, root: Val, index: usize) -> LuaResult<Val> {
    part(state, root, &format!("InputFrame.Input{}", index + 1))
}

/// The value at a path of keys, or nil; an empty path is the object.
fn part(state: &mut LuaState, object: Val, path: &str) -> LuaResult<Val> {
    let mut value = object;
    for key in path.split('.').filter(|key| !key.is_empty()) {
        if !matches!(value, Val::Table(_)) {
            return Ok(Val::Nil);
        }
        let key = create_string(state, key);
        value = state.gettable(value, key)?;
    }
    Ok(value)
}

pub(super) fn call(
    state: &mut LuaState,
    object: Val,
    method: &str,
    args: &[Val],
) -> LuaResult<Val> {
    let function = part(state, object, method)?;
    let mut arguments = vec![object];
    arguments.extend_from_slice(args);
    call_function_state(state, function, &arguments)
}
