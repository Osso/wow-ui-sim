use super::content::{apply_tooltip_lines, run_script_then_show};
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
use crate::c_api::classic_professions::catalog::Recipe;
use crate::lua_api::tooltip::TooltipLine;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const DESCRIPTION_COLOR: (f32, f32, f32) = (1.0, 0.82, 0.0);

pub fn index_arg(state: &LuaState, position: i32) -> i32 {
    match stack_val(state, position) {
        Val::Num(value) => value as i32,
        _ => 0,
    }
}

/// The recipe itself: its name and description.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub fn show_recipe(state: &mut LuaState, tooltip_id: u64, recipe: &Recipe) -> LuaResult<()> {
    show_spell(
        state,
        tooltip_id,
        recipe.name,
        recipe.description,
        recipe.spell,
    )
}

pub fn show_spell(
    state: &mut LuaState,
    tooltip_id: u64,
    name: &str,
    description: &str,
    spell: u32,
) -> LuaResult<()> {
    let mut lines = vec![line(name, (1.0, 1.0, 1.0), false)];
    if !description.is_empty() {
        lines.push(line(description, DESCRIPTION_COLOR, true));
    }
    apply_tooltip_lines(state, tooltip_id, lines, Some(spell), true)?;
    run_script_then_show(state, tooltip_id, Some("OnTooltipSetSpell"))
}

fn line(text: &str, color: (f32, f32, f32), wrap: bool) -> TooltipLine {
    TooltipLine {
        left_text: text.to_string(),
        left_color: color,
        left_segments: Vec::new(),
        right_text: None,
        right_color: color,
        right_segments: Vec::new(),
        wrap,
        attachments: Vec::new(),
        inset: 0.0,
    }
}
