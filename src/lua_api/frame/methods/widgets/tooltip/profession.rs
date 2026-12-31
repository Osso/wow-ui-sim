//! Tooltips of the Vanilla and TBC CraftFrame (`SetCraftSpell`, `SetCraftItem`)
//! and spellbook, and of the trainer (`SetTrainerService`).

#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
use super::content::set_item_tooltip;
use super::content::{apply_tooltip_lines, run_script_then_show};
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
use crate::c_api::classic_class_trainer as class_trainer;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
use crate::c_api::classic_professions::catalog::Recipe;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
use crate::lua_api::globals::real::classic_craft::recipe_at;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
use crate::lua_api::globals::real::classic_spellbook::spell_in_slot;
use crate::lua_api::globals::real::classic_trainer;
#[cfg(classic_client_api)]
use crate::lua_api::globals::real::pet_spell_book;
use crate::lua_api::methods::{borrow_state, frame_id_from_stack};
use crate::lua_api::tooltip::TooltipLine;
use crate::lua_bridge::stack_val;
#[cfg(classic_client_api)]
use crate::spell_description_resolver::resolve_spell_description;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const DESCRIPTION_COLOR: (f32, f32, f32) = (1.0, 0.82, 0.0);

fn index_arg(state: &LuaState, position: i32) -> i32 {
    match stack_val(state, position) {
        Val::Num(value) => value as i32,
        _ => 0,
    }
}

pub(super) fn set_trainer_service(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    if let Some(service) = classic_trainer::service_at(state, index_arg(state, 2))? {
        let (name, _) = service.title();
        let description = service.description(&*borrow_state(state)?);
        show_spell(state, tooltip_id, name, &description, service.spell())?;
    }
    Ok(0)
}

#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(super) fn set_craft_spell(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    if let Some(recipe) = recipe_at(state, index_arg(state, 2))? {
        show_recipe(state, tooltip_id, recipe)?;
    }
    Ok(0)
}

/// `(index)` is the crafted item; `(index, reagent)` is one reagent.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(super) fn set_craft_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let Some(recipe) = recipe_at(state, index_arg(state, 2))? else {
        return Ok(0);
    };
    let reagent = usize::try_from(index_arg(state, 3))
        .ok()
        .and_then(|position| position.checked_sub(1));
    let item = match reagent {
        Some(position) => recipe.reagents.get(position).map(|&(item, _)| item),
        None => Some(recipe.item).filter(|&item| item != 0),
    };
    match item {
        Some(item) => set_item_tooltip(state, tooltip_id, item)?,
        None => show_recipe(state, tooltip_id, recipe)?,
    }
    Ok(0)
}

/// The spell in the pet book slot of `SetSpellBookItem(slot, "pet")`.
#[cfg(classic_client_api)]
pub(super) fn set_pet_spell(state: &mut LuaState, tooltip_id: u64) -> LuaResult<u32> {
    let spell = pet_spell_book::slot_spell(state, 2)?;
    if let Some(spell) = &spell {
        let sim = borrow_state(state)?;
        let description = resolve_spell_description(&sim, spell.spell_id);
        drop(sim);
        show_spell(state, tooltip_id, &spell.name, &description, spell.spell_id)?;
    }
    state.push(Val::Bool(spell.is_some()));
    Ok(1)
}

/// The Vanilla and TBC spellbook lists known spells, not the static catalogue.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(super) fn set_spell_book_item(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    if pet_spell_book::is_pet_book(state, 3) {
        return set_pet_spell(state, tooltip_id);
    }
    let slot = index_arg(state, 2).max(0) as u32;
    let entry = spell_in_slot(state, slot).and_then(class_trainer::spell);
    if let Some(entry) = entry {
        let description = class_trainer::description(&*borrow_state(state)?, entry);
        show_spell(state, tooltip_id, entry.name, &description, entry.spell)?;
    }
    state.push(Val::Bool(entry.is_some()));
    Ok(1)
}

/// The recipe itself: its name and description.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
fn show_recipe(state: &mut LuaState, tooltip_id: u64, recipe: &Recipe) -> LuaResult<()> {
    show_spell(
        state,
        tooltip_id,
        recipe.name,
        recipe.description,
        recipe.spell,
    )
}

fn show_spell(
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
