//! Profession specialization text and per-line reminders (R88h136).

use std::collections::{HashMap, HashSet};

use super::helpers::read_untainted_signed32_argument;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, IntoStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, runtime_error};

#[derive(Debug, Clone)]
pub(super) struct Presentation {
    path_descriptions: HashMap<i32, String>,
    perk_descriptions: HashMap<i32, String>,
    sources: HashMap<(i32, i32), String>,
}

#[derive(serde::Deserialize, Default)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct SuppliedPresentation {
    path_descriptions: HashMap<i32, String>,
    perk_descriptions: HashMap<i32, String>,
    sources: Vec<PathSource>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PathSource {
    path_id: i32,
    config_id: i32,
    text: String,
}

#[derive(Clone, Copy)]
enum DescriptionKind {
    Path,
    Perk,
}

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetDescriptionForPath", path_description)?;
    table_set_rust_fn_static(state, namespace, "GetDescriptionForPerk", perk_description)?;
    table_set_rust_fn_static(state, namespace, "GetSourceTextForPath", source_text)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "ShouldShowPointsReminderForSkillLine",
        show_points_reminder_for_skill_line,
    )
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetProfessionSpecPresentation", supply_presentation)?
        .set_function("SetProfessionSpecReminderInputs", supply_reminder_inputs)
}

fn supply_presentation(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let input: SuppliedPresentation = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("invalid profession spec text: {error}")))?;
    let mut sources = HashMap::new();
    for row in input.sources {
        let key = (row.path_id, row.config_id);
        if sources.insert(key, row.text).is_some() {
            return Err(runtime_error(format!(
                "duplicate profession spec source {key:?}"
            )));
        }
    }
    let text = Presentation {
        path_descriptions: input.path_descriptions,
        perk_descriptions: input.perk_descriptions,
        sources,
    };
    borrow_state_mut(state)?.profession_spec_inputs.presentation = Some(text);
    Ok(0)
}

fn supply_reminder_inputs(state: &mut LuaState) -> LuaResult<u32> {
    let skill_line = u32::from_stack(state, 1)?;
    let enabled = bool::from_stack(state, 2)?;
    let eligible = bool::from_stack(state, 3)?;
    let mut sim = borrow_state_mut(state)?;
    let inputs = &mut sim.profession_spec_inputs;
    set_membership(&mut inputs.enabled_skill_lines, skill_line, enabled);
    set_membership(
        &mut inputs.points_eligible_skill_lines,
        skill_line,
        eligible,
    );
    Ok(0)
}

fn set_membership(set: &mut HashSet<u32>, id: u32, include: bool) {
    if include {
        set.insert(id);
    } else {
        set.remove(&id);
    }
}

fn path_description(state: &mut LuaState) -> LuaResult<u32> {
    let id =
        read_untainted_signed32_argument(state, 1, "GetDescriptionForPath", "expected pathID")?;
    push_description(state, id, DescriptionKind::Path)
}

fn perk_description(state: &mut LuaState) -> LuaResult<u32> {
    let id =
        read_untainted_signed32_argument(state, 1, "GetDescriptionForPerk", "expected perkID")?;
    push_description(state, id, DescriptionKind::Perk)
}

fn push_description(state: &mut LuaState, id: i32, kind: DescriptionKind) -> LuaResult<u32> {
    let text = {
        let sim = borrow_state(state)?;
        match &sim.profession_spec_inputs.presentation {
            Some(input) => supplied_description(input, id, kind),
            None => catalog_description(id, kind),
        }
        .to_owned()
    };
    let value = create_string(state, &text);
    value.into_stack(state)
}

fn supplied_description(input: &Presentation, id: i32, kind: DescriptionKind) -> &str {
    let descriptions = match kind {
        DescriptionKind::Path => &input.path_descriptions,
        DescriptionKind::Perk => &input.perk_descriptions,
    };
    descriptions.get(&id).map_or("", String::as_str)
}

#[cfg(feature = "client-retail")]
fn catalog_description(id: i32, kind: DescriptionKind) -> &'static str {
    use crate::traits::{TRAIT_DEFINITION_DB, TRAIT_ENTRY_DB, TRAIT_NODE_DB};

    // R88h136 verifies the 70688 entry dispatch. Unresolved tokens need a supplied rendering.
    let entry_type = match kind {
        DescriptionKind::Path => 7,
        DescriptionKind::Perk => 8,
    };
    let Some(node) = u32::try_from(id).ok().and_then(|id| TRAIT_NODE_DB.get(&id)) else {
        return "";
    };
    node.entry_ids
        .iter()
        .filter_map(|id| TRAIT_ENTRY_DB.get(id))
        .find(|entry| entry.entry_type == entry_type)
        .and_then(|entry| TRAIT_DEFINITION_DB.get(&entry.definition_id))
        .map(|row| row.override_description)
        .filter(|text| !text.contains('$'))
        .unwrap_or_default()
}

#[cfg(feature = "client-wowforever")]
fn catalog_description(_id: i32, _kind: DescriptionKind) -> &'static str {
    // R88h136: the matching base profession-trait tables contain no rows.
    ""
}

fn source_text(state: &mut LuaState) -> LuaResult<u32> {
    const API: &str = "GetSourceTextForPath";
    let path_id = read_untainted_signed32_argument(state, 1, API, "expected pathID")?;
    let config_id = read_untainted_signed32_argument(state, 2, API, "expected configID")?;
    let text = borrow_state(state)?
        .profession_spec_inputs
        .presentation
        .as_ref()
        .and_then(|input| input.sources.get(&(path_id, config_id)))
        .cloned()
        .unwrap_or_default();
    let value = create_string(state, &text);
    value.into_stack(state)
}

fn show_points_reminder_for_skill_line(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_untainted_signed32_argument(
        state,
        1,
        "ShouldShowPointsReminderForSkillLine",
        "expected skillLineID",
    )?;
    let Ok(skill_line) = u32::try_from(id) else {
        return false.into_stack(state);
    };
    let show =
        super::c_prof_specs_reminders::points_reminder_for(&*borrow_state(state)?, skill_line);
    show.into_stack(state)
}
