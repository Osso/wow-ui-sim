//! SkillInfoDocumentation.lua:10–107,113–134, the same file on Forever 70707 and PTR 70668.
//! INFERRED (R88h88): one-based indices enumerate the current visible rows;
//! the stock profession rows come from the existing learned-profession model.
use crate::lua_api::globals::missing_surface::professions::{
    abandon_profession_impl, publish_profession_change,
};
use crate::lua_api::globals::profession_data::skill_lines::line_rank;
use crate::lua_api::globals::profession_data::{PROFESSIONS, ProfessionInfo};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_get, table_set_static,
    val_to_string,
};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

#[derive(Clone, Debug, Default)]
pub struct SkillLine {
    pub id: i32,
    pub name: String,
    pub header: bool,
    pub collapsed: bool,
    pub rank: i32,
    pub temp_points: i32,
    pub modifier: i32,
    pub max_rank: i32,
    pub abandonable: bool,
    pub step_cost: i32,
    pub rank_cost: i32,
    pub min_level: i32,
    pub cost_type: i32,
    pub parent_id: i32,
    pub category_id: i32,
    pub description: String,
}

#[derive(Debug, Default)]
pub struct SkillInfoState {
    pub lines: Vec<SkillLine>,
    pub selected_id: Option<i32>,
}

const SKILL_FUNCTION: &str = "A_Admin.SetSkillLines";

/// `A_Admin.SetSkillLines(rows)` replaces the host-supplied skill
/// rows behind `C_SkillInfo`. Row fields follow `SkillLineAttributes` in
/// SkillInfoDocumentation.lua; `skillID` and `name` are required. Numeric
/// fields must be finite integers in [-2147483648, 2147483647]; text fields
/// (`name`, `description`) must be valid UTF-8. Supplied rows precede the
/// seeded profession rows and override a profession with the same ID in the
/// `C_SkillInfo` projection only — `GetProfessionInfo` and the trade-skill
/// catalog keep their seeded profession values. A row that omits
/// `isAbandonable` is non-abandonable. Fires `SKILL_LINES_CHANGED`.
pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetSkillLines", |state: &mut LuaState| -> LuaResult<u32> {
        let rows = read_skill_rows(state, stack_val(state, 1))?;
        let mut host = borrow_state_mut(state)?;
        host.skill_info.lines = rows;
        drop(host);
        dispatch_event_now(state, "SKILL_LINES_CHANGED", &[])?;
        Ok(0)
    })
}

fn read_skill_rows(state: &mut LuaState, value: Val) -> LuaResult<Vec<SkillLine>> {
    let Val::Table(array) = value else {
        return Err(runtime_error(format!(
            "{SKILL_FUNCTION}: expected an array of SkillLineAttributes rows"
        )));
    };
    let length = state
        .gc
        .tables
        .get(array)
        .map_or(0, |table| table.len(&state.gc.string_arena));
    let mut rows = Vec::with_capacity(length);
    for index in 1..=length {
        let row = state
            .gc
            .tables
            .get(array)
            .map_or(Val::Nil, |table| table.get_int(index as i64));
        rows.push(read_skill_row(state, row)?);
    }
    Ok(rows)
}

fn read_skill_row(state: &mut LuaState, value: Val) -> LuaResult<SkillLine> {
    let Val::Table(_) = value else {
        return Err(runtime_error(format!(
            "{SKILL_FUNCTION}: expected a SkillLineAttributes table"
        )));
    };
    fn read_skill_text(state: &mut LuaState, row: Val, key: &str) -> LuaResult<String> {
        match table_get(state, row, key) {
            Val::Nil if key == "description" => Ok(String::new()),
            value @ Val::Str(_) => val_to_string(state, value).ok_or_else(|| skill_invalid(key)),
            _ => Err(skill_invalid(key)),
        }
    }
    Ok(SkillLine {
        id: read_skill_int(state, value, "skillID")?,
        name: read_skill_text(state, value, "name")?,
        header: read_skill_bool(state, value, "isHeader")?,
        collapsed: read_skill_bool(state, value, "isCollapsed")?,
        rank: read_skill_int_opt(state, value, "rank")?,
        temp_points: read_skill_int_opt(state, value, "tempPoints")?,
        modifier: read_skill_int_opt(state, value, "modifier")?,
        max_rank: read_skill_int_opt(state, value, "maxRank")?,
        abandonable: read_skill_bool(state, value, "isAbandonable")?,
        step_cost: read_skill_int_opt(state, value, "stepCost")?,
        rank_cost: read_skill_int_opt(state, value, "rankCost")?,
        min_level: read_skill_int_opt(state, value, "minLevel")?,
        cost_type: read_skill_int_opt(state, value, "costType")?,
        parent_id: read_skill_int_opt(state, value, "parentSkillLineID")?,
        category_id: read_skill_int_opt(state, value, "skillLineCategoryID")?,
        description: read_skill_text(state, value, "description")?,
    })
}

fn skill_invalid(key: &str) -> rilua::LuaError {
    runtime_error(format!("{SKILL_FUNCTION}: invalid {key}"))
}

fn read_skill_int(state: &mut LuaState, row: Val, key: &str) -> LuaResult<i32> {
    match table_get(state, row, key) {
        Val::Num(value)
            if value.fract() == 0.0
                && (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&value) =>
        {
            Ok(value as i32)
        }
        _ => Err(skill_invalid(key)),
    }
}

fn read_skill_int_opt(state: &mut LuaState, row: Val, key: &str) -> LuaResult<i32> {
    match table_get(state, row, key) {
        Val::Nil => Ok(0),
        Val::Num(value)
            if value.fract() == 0.0
                && (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&value) =>
        {
            Ok(value as i32)
        }
        _ => Err(skill_invalid(key)),
    }
}

fn read_skill_bool(state: &mut LuaState, row: Val, key: &str) -> LuaResult<bool> {
    match table_get(state, row, key) {
        Val::Nil => Ok(false),
        Val::Bool(value) => Ok(value),
        _ => Err(skill_invalid(key)),
    }
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_SkillInfo")?;
    let methods: &[(&str, rilua::RustFn)] = &[
        ("AbandonSkill", abandon),
        ("CollapseSkillHeader", collapse),
        ("ExpandSkillHeader", expand),
        ("GetNumSkillLines", count),
        ("GetSelectedSkill", selected),
        ("GetSkillLineInfo", by_index),
        ("GetSkillLineInfoByID", by_id),
        ("SetSelectedSkill", select),
    ];
    for &(name, method) in methods {
        table_set_rust_fn_static(state, namespace, name, method)?;
    }
    Ok(())
}

fn profession_row(host: &SimState, profession: &ProfessionInfo) -> SkillLine {
    let rank = line_rank(&host.crafting, profession.skill_line_id);
    SkillLine {
        id: profession.skill_line_id,
        name: profession.name.into(),
        rank: rank.current,
        max_rank: rank.maximum,
        modifier: profession.skill_modifier,
        abandonable: true,
        ..Default::default()
    }
}

fn skill_rows(host: &SimState) -> Vec<SkillLine> {
    let supplied = &host.skill_info.lines;
    let profession_rows = PROFESSIONS
        .iter()
        .filter(|profession| {
            !host
                .crafting
                .unlearned_profession_ids
                .contains(&profession.skill_line_id)
                && !supplied
                    .iter()
                    .any(|row| row.id == profession.skill_line_id)
        })
        .map(|profession| profession_row(host, profession));
    supplied
        .iter()
        .filter(|row| !host.crafting.unlearned_profession_ids.contains(&row.id))
        .cloned()
        .chain(profession_rows)
        .collect()
}

fn visible_rows(host: &SimState) -> Vec<SkillLine> {
    let rows = skill_rows(host);
    rows.iter()
        .filter(|row| {
            !rows.iter().any(|header| {
                header.header
                    && header.collapsed
                    && header.id != row.id
                    && (header.id == row.parent_id || header.id == row.category_id)
            })
        })
        .cloned()
        .collect()
}

fn find_index(host: &SimState, index: usize) -> Option<SkillLine> {
    index
        .checked_sub(1)
        .and_then(|i| visible_rows(host).into_iter().nth(i))
}

fn count(state: &mut LuaState) -> LuaResult<u32> {
    let n = visible_rows(&*borrow_state(state)?).len();
    state.push(Val::Num(n as f64));
    Ok(1)
}

fn selected(state: &mut LuaState) -> LuaResult<u32> {
    let host = borrow_state(state)?;
    let index = visible_rows(&host)
        .iter()
        .position(|row| Some(row.id) == host.skill_info.selected_id);
    drop(host);
    state.push(Val::Num(index.map_or(0, |i| i + 1) as f64));
    Ok(1)
}

fn select(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)? as usize;
    let mut host = borrow_state_mut(state)?;
    host.skill_info.selected_id = find_index(&host, index)
        .filter(|row| !row.header)
        .map(|row| row.id);
    Ok(0)
}

fn by_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)? as usize;
    let row = find_index(&*borrow_state(state)?, index);
    push_row(state, row)
}

fn by_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let row = skill_rows(&*borrow_state(state)?)
        .into_iter()
        .find(|row| row.id == id);
    push_row(state, row)
}

fn push_row(state: &mut LuaState, row: Option<SkillLine>) -> LuaResult<u32> {
    let Some(row) = row else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let table = create_table(state);
    for (key, value) in [
        ("name", row.name.as_str()),
        ("description", row.description.as_str()),
    ] {
        let text = create_string(state, value);
        table_set_static(state, table, key, text);
    }
    for (key, value) in [
        ("isHeader", row.header),
        ("isCollapsed", row.collapsed),
        ("isAbandonable", row.abandonable),
    ] {
        table_set_static(state, table, key, Val::Bool(value));
    }
    set_numbers(state, table, &row);
    state.push(table);
    Ok(1)
}

fn set_numbers(state: &mut LuaState, table: Val, row: &SkillLine) {
    for (key, value) in [
        ("skillID", row.id),
        ("rank", row.rank),
        ("tempPoints", row.temp_points),
        ("modifier", row.modifier),
        ("maxRank", row.max_rank),
        ("stepCost", row.step_cost),
        ("rankCost", row.rank_cost),
        ("minLevel", row.min_level),
        ("costType", row.cost_type),
        ("parentSkillLineID", row.parent_id),
        ("skillLineCategoryID", row.category_id),
    ] {
        table_set_static(state, table, key, Val::Num(f64::from(value)));
    }
}

fn collapse(state: &mut LuaState) -> LuaResult<u32> {
    set_collapsed(state, true)
}
fn expand(state: &mut LuaState) -> LuaResult<u32> {
    set_collapsed(state, false)
}

fn set_collapsed(state: &mut LuaState, collapsed: bool) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)? as usize;
    let mut host = borrow_state_mut(state)?;
    let Some(row) = find_index(&host, index).filter(|row| row.header) else {
        return Ok(0);
    };
    let Some(header) = host
        .skill_info
        .lines
        .iter_mut()
        .find(|entry| entry.id == row.id)
    else {
        return Ok(0);
    };
    header.collapsed = collapsed;
    drop(host);
    dispatch_event_now(state, "SKILL_LINES_CHANGED", &[])?;
    Ok(0)
}

fn abandon(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let can_abandon = skill_rows(&*borrow_state(state)?)
        .iter()
        .any(|row| row.id == id && row.abandonable);
    if can_abandon {
        abandon_profession_impl(state, id);
        publish_profession_change(state);
    }
    Ok(0)
}
