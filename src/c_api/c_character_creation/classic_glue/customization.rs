//! Appearance choices. The simulator stores them; no 3D model shows them.

use super::state::CUSTOMIZATION_OPTIONS;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Race whose second form the Mists screen offers.
const WORGEN_RACE_ID: u32 = 22;
/// `Enum.CharCustomizationType.HairColor`.
const HAIR_COLOR_OPTION: usize = 3;

pub(super) const MEMBERS: &[(&str, rilua::RustFn)] = &[
    ("GetCustomizationDetails", get_customization_details),
    ("CycleCharCustomization", cycle_char_customization),
    ("RandomizeCharCustomization", randomize_char_customization),
    ("GetNumFeatureVariations", get_num_feature_variations),
    ("SetPreviewFramesFeature", set_preview_frames_feature),
    (
        "GetSelectedFeatureVariation",
        get_selected_feature_variation,
    ),
    ("SelectFeatureVariation", select_feature_variation),
    (
        "GetSkinVariationIsHairColor",
        get_skin_variation_is_hair_color,
    ),
    ("HasAlteredForm", has_altered_form),
    ("IsViewingAlteredForm", is_viewing_altered_form),
    ("SetViewingAlteredForm", set_viewing_altered_form),
];

/// Zero-based option index argument; `None` when it names no option.
fn option_argument(state: &mut LuaState, base: i64) -> LuaResult<Option<usize>> {
    let value = i64::from_stack(state, 1)?;
    Ok(usize::try_from(value - base)
        .ok()
        .filter(|option| *option < CUSTOMIZATION_OPTIONS))
}

fn get_customization_details(state: &mut LuaState) -> LuaResult<u32> {
    let option = option_argument(state, 0)?;
    let name = {
        let sim = borrow_state(state)?;
        let creation = &sim.classic_creation;
        let options = &creation.race_row().options[usize::from(creation.female)];
        option.map_or("", |option| options[option].name)
    };
    let name = create_string(state, name);
    state.push(name);
    Ok(1)
}

/// The screen's buttons are numbered 1 to 5.
fn cycle_char_customization(state: &mut LuaState) -> LuaResult<u32> {
    let option = option_argument(state, 1)?;
    let delta = i64::from_stack(state, 2)?;
    if let Some(option) = option {
        borrow_state_mut(state)?
            .classic_creation
            .cycle_choice(option, delta);
    }
    Ok(0)
}

fn randomize_char_customization(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .classic_creation
        .randomize_choices();
    Ok(0)
}

/// Without an argument, the feature the preview frames show.
fn get_num_feature_variations(state: &mut LuaState) -> LuaResult<u32> {
    let option = match stack_val(state, 1) {
        Val::Nil => Some(borrow_state(state)?.classic_creation.preview_feature),
        _ => option_argument(state, 0)?,
    };
    let count = match option {
        Some(option) => borrow_state(state)?.classic_creation.option_count(option),
        None => 0,
    };
    state.push(Val::Num(f64::from(count)));
    Ok(1)
}

fn set_preview_frames_feature(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(option) = option_argument(state, 0)? {
        borrow_state_mut(state)?.classic_creation.preview_feature = option;
    }
    Ok(0)
}

fn get_selected_feature_variation(state: &mut LuaState) -> LuaResult<u32> {
    let choice = {
        let sim = borrow_state(state)?;
        let creation = &sim.classic_creation;
        creation.choices[creation.preview_feature]
    };
    state.push(Val::Num(f64::from(choice)));
    Ok(1)
}

fn select_feature_variation(state: &mut LuaState) -> LuaResult<u32> {
    let choice = u32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let feature = sim.classic_creation.preview_feature;
    sim.classic_creation.select_choice(feature, choice);
    Ok(0)
}

/// Races without a separate hair color choice color the hair with the skin.
fn get_skin_variation_is_hair_color(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?
        .classic_creation
        .option_count(HAIR_COLOR_OPTION);
    state.push(Val::Bool(count <= 1));
    Ok(1)
}

fn has_altered_form(state: &mut LuaState) -> LuaResult<u32> {
    let has_form = borrow_state(state)?.classic_creation.race == WORGEN_RACE_ID;
    state.push(Val::Bool(has_form));
    Ok(1)
}

fn is_viewing_altered_form(state: &mut LuaState) -> LuaResult<u32> {
    let viewing = {
        let sim = borrow_state(state)?;
        sim.classic_creation.race == WORGEN_RACE_ID && sim.character_create_viewing_altered_form
    };
    state.push(Val::Bool(viewing));
    Ok(1)
}

fn set_viewing_altered_form(state: &mut LuaState) -> LuaResult<u32> {
    let requested = !matches!(stack_val(state, 1), Val::Nil | Val::Bool(false));
    let mut sim = borrow_state_mut(state)?;
    sim.character_create_viewing_altered_form =
        requested && sim.classic_creation.race == WORGEN_RACE_ID;
    Ok(0)
}
