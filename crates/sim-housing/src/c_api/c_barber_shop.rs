//! `C_BarberShop` — character-customization surface read by
//! `Blizzard_BarbershopUI`. Backed by `state.barber_shop`.
//!
//! Covers `Blizzard_BarbershopUI/Mainline/Blizzard_BarberShopUI.lua`
//! and the altered-form availability query from `BarberShopDocumentation.lua`.
//! Availability follows the host's current-character alternate-race snapshot;
//! it is independent of which form is currently being viewed.
//! `GetCurrentCost` remains unmodeled.
//!
//! Event semantics:
//! - `Cancel()` → fires `BARBER_SHOP_RESULT(false)` so the addon's
//!   close path treats the cancel as a non-success.
//! - `ApplyCustomizationChoices()` → keeps a previewed look, fires
//!   `BARBER_SHOP_RESULT(true)` then `BARBER_SHOP_APPEARANCE_APPLIED`,
//!   returns `true`.
//! - `SetCustomizationChoice` → fires `BARBER_SHOP_COST_UPDATE` (drives
//!   the Accept/Reset button enable state via `UpdateButtons`).
//! - `ResetCustomizationChoices` and `RandomizeCustomizationChoices`
//!   fire `BARBER_SHOP_FORCE_CUSTOMIZATIONS_UPDATE` so the addon
//!   re-pulls the customization tree.
//! - `SetViewingAlteredForm`, `SetViewingShapeshiftForm`,
//!   `SetViewingChrModel`, `RotateCamera`, `ResetCameraRotation`, and
//!   `SetSelectedSex` fire `BARBER_SHOP_CAMERA_VALUES_UPDATED` so the
//!   addon's one-shot listener resets the model rotation.
//! - A change of the viewed form or model also queues
//!   `BARBER_SHOP_FORCE_CUSTOMIZATIONS_UPDATE`.

use crate::c_api::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, create_table_with_fields,
    table_set_num,
};
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
use crate::lua_api::methods::{table_get, val_to_string};
use crate::lua_api::state_types::{
    BarberShopAlternateFormRace, BarberShopCategory, BarberShopCharacterData, BarberShopOption,
};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::offer_verbs::push_event;

#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
mod classic_styles;

type BarberShopMethod = fn(&mut LuaState) -> LuaResult<u32>;

const BARBER_SHOP_METHODS: &[(&str, BarberShopMethod)] = &[
    ("HasCustomizationFeature", has_customization_feature),
    ("GetCurrentCharacterData", get_current_character_data),
    ("IsViewingAlteredForm", is_viewing_altered_form),
    ("HasAlteredForm", has_altered_form),
    ("GetViewingChrModel", get_viewing_chr_model),
    ("Cancel", cancel),
    ("ResetCustomizationChoices", reset_customization_choices),
    ("ApplyCustomizationChoices", apply_customization_choices),
    ("HasAnyChanges", has_any_changes),
    ("GetAvailableCustomizations", get_available_customizations),
    ("SetCustomizationChoice", set_customization_choice),
    ("ClearPreviewChoices", clear_preview_choices),
    ("PreviewCustomizationChoice", preview_customization_choice),
    (
        "MarkCustomizationChoiceAsSeen",
        mark_customization_choice_as_seen,
    ),
    (
        "MarkCustomizationOptionAsSeen",
        mark_customization_option_as_seen,
    ),
    ("SaveSeenChoices", save_seen_choices),
    ("GetCurrentCameraZoom", get_current_camera_zoom),
    ("SetCameraZoomLevel", set_camera_zoom_level),
    ("ZoomCamera", zoom_camera),
    ("RotateCamera", rotate_camera),
    ("ResetCameraRotation", reset_camera_rotation),
    ("SetViewingAlteredForm", set_viewing_altered_form),
    ("SetViewingShapeshiftForm", set_viewing_shapeshift_form),
    ("SetViewingChrModel", set_viewing_chr_model),
    ("SetModelDressState", set_model_dress_state),
    ("SetCameraDistanceOffset", set_camera_distance_offset),
    (
        "RandomizeCustomizationChoices",
        randomize_customization_choices,
    ),
    ("SetSelectedSex", set_selected_sex),
];

pub fn register_c_barber_shop_surface(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_BarberShop")?;
    for &(name, func) in BARBER_SHOP_METHODS {
        table_set_rust_fn_static(state, ns, name, func)?;
    }
    #[cfg(any(
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    classic_styles::register(state, ns)?;
    Ok(())
}

/// Localized attribute label, previewed style name and whether it differs from the
/// worn style. `None` for an attribute without a modeled style ring.
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub(crate) fn classic_style(
    state: &mut LuaState,
    ring: usize,
) -> LuaResult<Option<(String, String, bool)>> {
    const LABELS: [&str; 3] = [
        "HAIR_NORMAL_STYLE",
        "HAIR_NORMAL_COLOR",
        "FACIAL_HAIR_NORMAL",
    ];
    let style = borrow_state(state)?
        .barber_shop
        .classic_styles
        .get(ring)
        .copied();
    let (Some(style), Some(key)) = (style, LABELS.get(ring)) else {
        return Ok(None);
    };
    let value = table_get(state, Val::Table(state.global), key);
    let label = val_to_string(state, value).unwrap_or_default();
    // INFERRED: real style names come from client data; number the styles instead.
    let name = format!("{label} {}", style.selected + 1);
    Ok(Some((label, name, style.selected != style.worn)))
}

fn has_customization_feature(state: &mut LuaState) -> LuaResult<u32> {
    let mask = i32::from_stack(state, 1)?;
    let flags = borrow_state(state)?.barber_shop.feature_flags;
    state.push(Val::Bool((flags & mask) != 0));
    Ok(1)
}

fn get_current_character_data(state: &mut LuaState) -> LuaResult<u32> {
    let Some(data) = borrow_state(state)?.barber_shop.current_character.clone() else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let table = build_character_data_table(state, &data);
    state.push(table);
    Ok(1)
}

fn is_viewing_altered_form(state: &mut LuaState) -> LuaResult<u32> {
    let viewing = borrow_state(state)?.barber_shop.viewing_altered_form;
    state.push(Val::Bool(viewing));
    Ok(1)
}

fn has_altered_form(state: &mut LuaState) -> LuaResult<u32> {
    let has_altered_form = borrow_state(state)?
        .barber_shop
        .current_character
        .as_ref()
        .is_some_and(|character| character.alternate_form_race.is_some());
    state.push(Val::Bool(has_altered_form));
    Ok(1)
}

fn get_viewing_chr_model(state: &mut LuaState) -> LuaResult<u32> {
    let chr_model = borrow_state(state)?.barber_shop.viewing_chr_model;
    state.push(optional_id_val(chr_model));
    Ok(1)
}

fn cancel(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.barber_shop.discard();
    dispatch_event_now(state, "BARBER_SHOP_RESULT", &[Val::Bool(false)])?;
    // Classic UIParent closes the chair on this event, not on the result.
    if matches!(
        ACTIVE,
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary
    ) {
        dispatch_event_now(state, "BARBER_SHOP_CLOSE", &[])?;
    }
    Ok(0)
}

fn reset_customization_choices(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.barber_shop.discard();
    dispatch_event_now(state, "BARBER_SHOP_FORCE_CUSTOMIZATIONS_UPDATE", &[])?;
    Ok(0)
}

fn apply_customization_choices(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        sim.barber_shop.keep();
        if let Some(sex) = sim.barber_shop.selected_sex.take() {
            // `UnitSex` is `Enum.UnitSex` plus two.
            sim.player.sex = sex + 2;
        }
    }
    dispatch_event_now(state, "BARBER_SHOP_RESULT", &[Val::Bool(true)])?;
    dispatch_event_now(state, "BARBER_SHOP_APPEARANCE_APPLIED", &[])?;
    state.push(Val::Bool(true));
    Ok(1)
}

fn has_any_changes(state: &mut LuaState) -> LuaResult<u32> {
    // A previewed Classic style differs like a chosen customization does
    // (VERIFIED on Mists: `isCurrent` uses the same predicate).
    let has_changes = {
        let sim = borrow_state(state)?;
        sim.barber_shop.has_changes || sim.barber_shop.changed_styles() > 0
    };
    state.push(Val::Bool(has_changes));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use super::c_character_creation_customizations::barber as client_catalog;
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[path = "c_barber_shop/no_client_catalog.rs"]
pub mod client_catalog;

fn get_available_customizations(state: &mut LuaState) -> LuaResult<u32> {
    let Some(categories) = borrow_state(state)?
        .barber_shop
        .available_customizations
        .clone()
    else {
        return client_catalog::publish(state);
    };
    let table_val = create_table(state);
    let Val::Table(table_ref) = table_val else {
        unreachable!("create_table must return a table");
    };
    for (index, category) in categories.iter().enumerate() {
        let entry = build_category_table(state, category);
        table_set_num(state, table_ref, (index + 1) as f64, entry);
    }
    state.push(table_val);
    Ok(1)
}

fn set_customization_choice(state: &mut LuaState) -> LuaResult<u32> {
    let target = (i32::from_stack(state, 1)?, i32::from_stack(state, 2)?);
    drop_preview_for(state, target)?;
    if choose(state, target, true)? {
        borrow_state_mut(state)?.barber_shop.has_changes = true;
    }
    dispatch_event_now(state, "BARBER_SHOP_COST_UPDATE", &[])?;
    Ok(0)
}

/// The preview of the same choice becomes permanent; another one is restored first.
fn drop_preview_for(state: &mut LuaState, target: (i32, i32)) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let barber = &mut sim.barber_shop;
    if barber
        .preview
        .as_ref()
        .is_some_and(|preview| preview.0 == target)
    {
        barber.preview = None;
    }
    barber.restore_preview();
    Ok(())
}

fn choose(state: &mut LuaState, target: (i32, i32), by_player: bool) -> LuaResult<bool> {
    if let Some(chosen) = client_catalog::choose(state, target, by_player)? {
        return Ok(chosen);
    }
    let mut sim = borrow_state_mut(state)?;
    sim.barber_shop.choices.insert(target.0, target.1);
    Ok(true)
}

fn clear_preview_choices(state: &mut LuaState) -> LuaResult<u32> {
    let clear_saved = bool::from_stack(state, 1).unwrap_or(false);
    borrow_state_mut(state)?.barber_shop.restore_preview();
    if clear_saved {
        client_catalog::forget_choices(state)?;
    }
    Ok(0)
}

fn preview_customization_choice(state: &mut LuaState) -> LuaResult<u32> {
    let target = (i32::from_stack(state, 1)?, i32::from_stack(state, 2)?);
    borrow_state_mut(state)?.barber_shop.restore_preview();
    let before = borrow_state(state)?.barber_shop.choices.clone();
    choose(state, target, false)?;
    borrow_state_mut(state)?.barber_shop.preview = Some((target, before));
    Ok(0)
}

fn mark_customization_choice_as_seen(state: &mut LuaState) -> LuaResult<u32> {
    let choice_id = i32::from_stack(state, 1)?;
    client_catalog::mark_choice_seen(state, choice_id)
}

fn mark_customization_option_as_seen(state: &mut LuaState) -> LuaResult<u32> {
    let option_id = i32::from_stack(state, 1)?;
    client_catalog::mark_option_seen(state, option_id)
}

fn save_seen_choices(state: &mut LuaState) -> LuaResult<u32> {
    crate::seen_choices::save_marked(&mut *borrow_state_mut(state)?);
    Ok(0)
}

fn get_current_camera_zoom(state: &mut LuaState) -> LuaResult<u32> {
    let zoom = borrow_state(state)?.barber_shop.camera_zoom;
    state.push(Val::Num(zoom as f64));
    Ok(1)
}

fn set_camera_zoom_level(state: &mut LuaState) -> LuaResult<u32> {
    let zoom = f32::from_stack(state, 1)?;
    borrow_state_mut(state)?.barber_shop.camera_zoom = zoom;
    Ok(0)
}

fn zoom_camera(state: &mut LuaState) -> LuaResult<u32> {
    let delta = f32::from_stack(state, 1)?;
    borrow_state_mut(state)?.barber_shop.camera_zoom += delta;
    Ok(0)
}

fn rotate_camera(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "BARBER_SHOP_CAMERA_VALUES_UPDATED", &[])?;
    Ok(0)
}

fn reset_camera_rotation(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "BARBER_SHOP_CAMERA_VALUES_UPDATED", &[])?;
    Ok(0)
}

fn set_viewing_altered_form(state: &mut LuaState) -> LuaResult<u32> {
    let viewing = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.barber_shop.viewing_altered_form = viewing;
    dispatch_event_now(state, "BARBER_SHOP_FORCE_CUSTOMIZATIONS_UPDATE", &[])?;
    Ok(0)
}

fn set_viewing_shapeshift_form(state: &mut LuaState) -> LuaResult<u32> {
    let form_id = optional_int_from_stack(state, 1);
    view_model(state, form_id.and_then(client_catalog::model_of_form))
}

/// VERIFIED (answer 694 d): a model that the client does not have keeps the viewed one.
fn set_viewing_chr_model(state: &mut LuaState) -> LuaResult<u32> {
    let model = optional_int_from_stack(state, 1);
    if model.is_some_and(|model| !client_catalog::knows_model(model)) {
        return Ok(0);
    }
    view_model(state, model)
}

/// VERIFIED (answer 694): nothing occurs without a character or for the viewed model, and the
/// camera event comes before the other one. INFERRED: the list is announced after the call,
/// because the stock UI stores its selected category only then.
fn view_model(state: &mut LuaState, model: Option<i32>) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        let shop = &mut sim.barber_shop;
        if shop.current_character.is_none() || shop.viewing_chr_model == model {
            return Ok(0);
        }
        shop.viewing_chr_model = model;
    }
    dispatch_event_now(state, "BARBER_SHOP_CAMERA_VALUES_UPDATED", &[])?;
    push_event(state, "BARBER_SHOP_FORCE_CUSTOMIZATIONS_UPDATE")?;
    Ok(0)
}

fn set_model_dress_state(state: &mut LuaState) -> LuaResult<u32> {
    let dressed = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.barber_shop.model_dressed = dressed;
    Ok(0)
}

fn set_camera_distance_offset(state: &mut LuaState) -> LuaResult<u32> {
    let offset = f32::from_stack(state, 1)?;
    borrow_state_mut(state)?.barber_shop.camera_distance_offset = offset;
    Ok(0)
}

fn randomize_customization_choices(state: &mut LuaState) -> LuaResult<u32> {
    client_catalog::randomize(state)?;
    dispatch_event_now(state, "BARBER_SHOP_FORCE_CUSTOMIZATIONS_UPDATE", &[])?;
    Ok(0)
}

fn set_selected_sex(state: &mut LuaState) -> LuaResult<u32> {
    let sex_id = i32::from_stack(state, 1)?;
    {
        let mut sim = borrow_state_mut(state)?;
        sim.barber_shop.selected_sex = Some(sex_id);
        if let Some(character) = sim.barber_shop.current_character.as_mut() {
            character.sex = sex_id;
        }
    }
    dispatch_event_now(state, "BARBER_SHOP_CAMERA_VALUES_UPDATED", &[])?;
    Ok(0)
}

fn build_character_data_table(state: &mut LuaState, data: &BarberShopCharacterData) -> Val {
    let name_val = create_string(state, &data.name);
    let file_name_val = create_string(state, &data.file_name);
    let icon_atlas_val = create_string(state, &data.create_screen_icon_atlas);
    let alternate_form_val = match &data.alternate_form_race {
        Some(form) => build_alternate_form_table(state, form),
        None => Val::Nil,
    };
    create_table_with_fields(
        state,
        &[
            ("name", name_val),
            ("fileName", file_name_val),
            ("alternateFormRaceData", alternate_form_val),
            ("createScreenIconAtlas", icon_atlas_val),
            ("sex", Val::Num(data.sex as f64)),
        ],
    )
}

fn build_alternate_form_table(state: &mut LuaState, form: &BarberShopAlternateFormRace) -> Val {
    let name_val = create_string(state, &form.name);
    let file_name_val = create_string(state, &form.file_name);
    let icon_atlas_val = create_string(state, &form.create_screen_icon_atlas);
    create_table_with_fields(
        state,
        &[
            ("raceID", Val::Num(form.race_id as f64)),
            ("name", name_val),
            ("fileName", file_name_val),
            ("createScreenIconAtlas", icon_atlas_val),
        ],
    )
}

fn build_category_table(state: &mut LuaState, category: &BarberShopCategory) -> Val {
    let name_val = create_string(state, &category.name);
    let options_val = build_options_table(state, &category.options);
    create_table_with_fields(state, &[("name", name_val), ("options", options_val)])
}

fn build_options_table(state: &mut LuaState, options: &[BarberShopOption]) -> Val {
    let table_val = create_table(state);
    let Val::Table(table_ref) = table_val else {
        unreachable!("create_table must return a table");
    };
    for (index, option) in options.iter().enumerate() {
        let entry = build_option_table(state, option);
        table_set_num(state, table_ref, (index + 1) as f64, entry);
    }
    table_val
}

fn build_option_table(state: &mut LuaState, option: &BarberShopOption) -> Val {
    let name_val = create_string(state, &option.name);
    create_table_with_fields(
        state,
        &[
            ("optionID", Val::Num(option.option_id as f64)),
            ("name", name_val),
            ("currentChoice", optional_id_val(option.current_choice_id)),
        ],
    )
}

fn optional_int_from_stack(state: &LuaState, slot: i32) -> Option<i32> {
    match i32::from_stack(state, slot) {
        Ok(value) => Some(value),
        Err(_) => None,
    }
}

fn optional_id_val(value: Option<i32>) -> Val {
    match value {
        Some(n) => Val::Num(n as f64),
        None => Val::Nil,
    }
}
