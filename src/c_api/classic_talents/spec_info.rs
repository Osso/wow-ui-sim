//! `C_SpecializationInfo` view of the Vanilla and TBC talent trees.

use super::{Ranks, active_group, catalog, class_id, rows};
use crate::lua_api::methods::{
    borrow_state, create_string, create_table, table_get, table_set_static,
};
use crate::lua_api::state::WrathTalentRow;
use crate::lua_bridge::stack_val;
use crate::specializations;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

fn is_set(value: Val) -> bool {
    !matches!(value, Val::Nil | Val::Bool(false))
}

fn index_of(value: Val) -> Option<u32> {
    match value {
        Val::Num(number) if number >= 1.0 => Some(number as u32),
        _ => None,
    }
}

struct TalentTabView {
    tab: &'static catalog::Tab,
    spec: &'static specializations::SpecInfo,
    spent: u32,
    preview: u32,
}

fn talent_tab(
    state: &LuaState,
    index: u32,
    group: Option<u32>,
) -> LuaResult<Option<TalentTabView>> {
    let sim = borrow_state(state)?;
    let group = group.unwrap_or_else(|| active_group(&sim));
    let class = class_id(&sim);
    let spec = specializations::specs_for_class(class).nth(index as usize - 1);
    let (Some(tab), Some(spec)) = (catalog::class_tab(class, index), spec) else {
        return Ok(None);
    };
    let talents = &sim.classic_talents;
    let spent = talents.points_in_tab(group, tab, Ranks::Learned);
    Ok(Some(TalentTabView {
        tab,
        spec,
        spent,
        preview: talents.points_in_tab(group, tab, Ranks::Preview) - spent,
    }))
}

/// `GetSpecializationInfo(tabIndex, isInspect, isPet, target, sex, group)` for a
/// talent tab of the player. Returns `None` for any other query.
///
/// The native tab ID of these clients is unknown: the ID, description, role and
/// primary stat stay those of the specialization with the same index.
pub(crate) fn push_talent_tab(state: &mut LuaState) -> LuaResult<Option<u32>> {
    let other_unit = is_set(stack_val(state, 2)) || is_set(stack_val(state, 3));
    let Some(index) = index_of(stack_val(state, 1)).filter(|_| !other_unit) else {
        return Ok(None);
    };
    let Some(view) = talent_tab(state, index, index_of(stack_val(state, 6)))? else {
        return Ok(None);
    };
    push_tab_values(state, &view);
    Ok(Some(10))
}

fn push_tab_values(state: &mut LuaState, view: &TalentTabView) {
    let TalentTabView { tab, spec, .. } = view;
    state.push(Val::Num(f64::from(spec.id)));
    for text in [tab.name, spec.description] {
        let value = create_string(state, text);
        state.push(value);
    }
    state.push(Val::Num(f64::from(tab.icon)));
    let role = create_string(state, spec.role);
    state.push(role);
    state.push(Val::Num(f64::from(spec.primary_stat)));
    state.push(Val::Num(f64::from(view.spent)));
    let background = create_string(state, tab.background);
    state.push(background);
    state.push(Val::Num(f64::from(view.preview)));
    state.push(Val::Bool(true));
}

/// `GetTalentInfo(query)` by `specializationIndex` and `talentIndex`, or by
/// `tier` and `column`. Inspected and pet talents are not modeled: nil.
pub(crate) fn get_talent_info(state: &mut LuaState) -> LuaResult<u32> {
    let query = stack_val(state, 1);
    if !matches!(query, Val::Table(_)) {
        return Err(rilua::runtime_error("GetTalentInfo requires a query table"));
    }
    let result = match find_talent(state, query)? {
        Some((talent, row)) => talent_table(state, talent, &row),
        None => Val::Nil,
    };
    state.push(result);
    Ok(1)
}

type FoundTalent = (&'static catalog::Talent, WrathTalentRow);

fn find_talent(state: &mut LuaState, query: Val) -> LuaResult<Option<FoundTalent>> {
    let [tab_index, talent_index, tier, column, group] = [
        "specializationIndex",
        "talentIndex",
        "tier",
        "column",
        "groupIndex",
    ]
    .map(|field| index_of(table_get(state, query, field)));
    let other_unit = ["isInspect", "isPet"]
        .map(|field| is_set(table_get(state, query, field)))
        .contains(&true);
    let Some(tab_index) = tab_index.filter(|_| !other_unit) else {
        return Ok(None);
    };
    let sim = borrow_state(state)?;
    let group = group.unwrap_or_else(|| active_group(&sim));
    let Some(tab) = catalog::class_tab(class_id(&sim), tab_index) else {
        return Ok(None);
    };
    let mut talents = tab.talents.iter().zip(rows(&sim, group, tab_index));
    Ok(match talent_index {
        Some(index) => talents.nth(index as usize - 1),
        None => talents.find(|(_, row)| tier == Some(row.tier) && column == Some(row.column)),
    })
}

fn talent_table(state: &mut LuaState, talent: &catalog::Talent, row: &WrathTalentRow) -> Val {
    let table = create_table(state);
    let name = create_string(state, talent.name);
    table_set_static(state, table, "name", name);
    for (key, value) in talent_numbers(talent, row) {
        table_set_static(state, table, key, Val::Num(f64::from(value)));
    }
    for (key, value) in talent_flags(row) {
        table_set_static(state, table, key, Val::Bool(value));
    }
    table
}

fn talent_numbers(talent: &catalog::Talent, row: &WrathTalentRow) -> [(&'static str, u32); 8] {
    [
        ("talentID", talent.id),
        ("icon", talent.icon),
        ("tier", row.tier),
        ("column", row.column),
        ("rank", row.rank),
        ("maxRank", row.max_rank),
        ("previewRank", row.preview_rank),
        (
            "spellID",
            talent.spells[row.rank.saturating_sub(1) as usize],
        ),
    ]
}

fn talent_flags(row: &WrathTalentRow) -> [(&'static str, bool); 9] {
    [
        ("meetsPrereq", row.meets_prereq),
        ("meetsPreviewPrereq", row.meets_preview_prereq),
        ("selected", row.rank > 0),
        ("known", row.rank > 0),
        ("available", row.meets_prereq),
        ("isExceptional", row.exceptional),
        ("hasGoldBorder", false),
        ("isPVPTalentUnlocked", false),
        ("grantedByAura", false),
    ]
}
