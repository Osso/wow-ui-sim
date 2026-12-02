//! INFERRED local Covenant progress and reward catalog from the Retail/Forever
//! CovenantSanctumDocumentation.lua:65–171. Server eligibility is supplied.
use super::{borrow_state, borrow_state_mut, project, register_methods, set_table_array};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{create_string, create_table, table_get, table_set, val_to_string};
use crate::lua_bridge::{TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use std::collections::BTreeMap;

#[derive(Debug, Default)]
struct Progress {
    level: u32,
    levels: Vec<Level>,
    weekly_capped: bool,
    catch_up: bool,
}

#[derive(Clone, Copy, Debug)]
struct Level {
    level: u32,
    locked: bool,
    milestone: bool,
    capstone: bool,
}

#[derive(Clone, Debug)]
struct Reward {
    numbers: Vec<(&'static str, u32)>,
    text: Vec<(&'static str, String)>,
}

#[derive(Debug)]
pub(super) struct CovenantRenown {
    active_id: u32,
    progress: BTreeMap<u32, Progress>,
    rewards: BTreeMap<(u32, u32), Vec<Reward>>,
    soul_currencies: Vec<u32>,
    features: Vec<SanctumFeature>,
}

#[derive(Clone, Copy, Debug)]
struct SanctumFeature {
    tree_id: u32,
    feature_type: u32,
    ui_order: u32,
}

impl Default for CovenantRenown {
    fn default() -> Self {
        let mut rewards = BTreeMap::new();
        if ACTIVE == ClientProfile::WowForever {
            // Preserve the pre-existing simulator fixture, not native evidence.
            rewards.insert(
                (1, 5),
                vec![Reward {
                    numbers: vec![("uiOrder", 1), ("icon", 4089529)],
                    text: vec![
                        ("name", "Path of Ascension".into()),
                        ("description", "Unlocks a new covenant activity.".into()),
                        ("toastDescription", "Path of Ascension unlocked".into()),
                    ],
                }],
            );
        }
        Self {
            active_id: 0,
            progress: BTreeMap::new(),
            rewards,
            soul_currencies: Vec::new(),
            features: Vec::new(),
        }
    }
}

fn supported() -> bool {
    matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !supported() {
        return Ok(());
    }
    register_methods(
        state,
        "C_CovenantSanctumUI",
        &[
            ("GetRenownLevel", level),
            ("GetRenownLevels", levels),
            ("GetRenownRewardsForLevel", rewards),
            ("HasMaximumRenown", maxed),
            ("IsWeeklyRenownCapped", weekly_capped),
            ("IsPlayerInRenownCatchUpMode", catch_up),
            ("RequestCatchUpState", request_catch_up),
        ],
    )?;
    register_methods(state, "C_Covenants", &[("GetActiveCovenantID", active_id)])
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if !supported() {
        return Ok(builder);
    }
    builder
        .set_function("SetCovenantRenown", supply_progress)?
        .set_function("SetCovenantRenownRewards", supply_rewards)?
        .set_function("SetSanctumSoulCurrencies", supply_soul_currencies)?
        .set_function("SetSanctumFeatures", supply_features)
}

fn supply_soul_currencies(state: &mut LuaState) -> LuaResult<u32> {
    let rows = read_rows(state, 1)?
        .into_iter()
        .map(|row| number(row, "currencyID"))
        .collect::<LuaResult<Vec<_>>>()?;
    borrow_state_mut(state)?
        .scenario_observations
        .covenant_renown
        .soul_currencies = rows;
    Ok(0)
}

fn supply_features(state: &mut LuaState) -> LuaResult<u32> {
    let rows = read_rows(state, 1)?
        .into_iter()
        .map(|row| read_feature(state, row))
        .collect::<LuaResult<Vec<_>>>()?;
    borrow_state_mut(state)?
        .scenario_observations
        .covenant_renown
        .features = rows;
    Ok(0)
}

fn read_feature(state: &mut LuaState, row: Val) -> LuaResult<SanctumFeature> {
    Ok(SanctumFeature {
        tree_id: number(
            table_get(state, row, "garrTalentTreeID"),
            "garrTalentTreeID",
        )?,
        feature_type: number(table_get(state, row, "featureType"), "featureType")?,
        ui_order: number(table_get(state, row, "uiOrder"), "uiOrder")?,
    })
}

impl CovenantRenown {
    fn active_progress(&self) -> Option<&Progress> {
        self.progress.get(&self.active_id)
    }
}

fn active_id(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| Val::Num(f64::from(o.covenant_renown.active_id)))
}

fn level(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Num(f64::from(
            o.covenant_renown.active_progress().map_or(0, |p| p.level),
        ))
    })
}

fn maxed(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Bool(
            o.covenant_renown
                .active_progress()
                .is_some_and(|p| p.levels.last().is_some_and(|last| p.level >= last.level)),
        )
    })
}

fn weekly_capped(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Bool(
            o.covenant_renown
                .active_progress()
                .is_some_and(|p| p.weekly_capped),
        )
    })
}

fn catch_up(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Bool(
            o.covenant_renown
                .active_progress()
                .is_some_and(|p| p.catch_up),
        )
    })
}

fn request_catch_up(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "COVENANT_RENOWN_CATCH_UP_STATE_UPDATE", &[])?;
    Ok(0)
}

fn levels(state: &mut LuaState) -> LuaResult<u32> {
    let id = selector(state, 1)?;
    let rows = borrow_state(state)?
        .scenario_observations
        .covenant_renown
        .progress
        .get(&id)
        .map(|p| p.levels.clone())
        .unwrap_or_default();
    let array = create_table(state);
    state.push(array);
    for (i, row) in rows.into_iter().enumerate() {
        let table = create_table(state);
        set_table_array(state, array, (i + 1) as i64, table);
        table_set(state, table, "level", Val::Num(f64::from(row.level)));
        table_set(state, table, "locked", Val::Bool(row.locked));
        table_set(state, table, "isMilestone", Val::Bool(row.milestone));
        table_set(state, table, "isCapstone", Val::Bool(row.capstone));
    }
    Ok(1)
}

fn rewards(state: &mut LuaState) -> LuaResult<u32> {
    let key = (selector(state, 1)?, selector(state, 2)?);
    let rows = borrow_state(state)?
        .scenario_observations
        .covenant_renown
        .rewards
        .get(&key)
        .cloned()
        .unwrap_or_default();
    let array = create_table(state);
    state.push(array);
    for (i, row) in rows.iter().enumerate() {
        let table = create_table(state);
        set_table_array(state, array, (i + 1) as i64, table);
        for &(key, number) in &row.numbers {
            table_set(state, table, key, Val::Num(f64::from(number)));
        }
        for (key, text) in &row.text {
            let value = create_string(state, text);
            table_set(state, table, key, value);
        }
    }
    Ok(1)
}

fn supply_progress(state: &mut LuaState) -> LuaResult<u32> {
    let id = selector(state, 1)?;
    let progress = read_progress(state)?;
    if id == 0 {
        return Err(runtime_error("Covenant ID must be positive"));
    }
    let level = progress.level;
    let previous = store_progress(state, id, progress)?;
    if previous != level {
        let args = [Val::Num(f64::from(level)), Val::Num(f64::from(previous))];
        dispatch_event_now(state, "COVENANT_SANCTUM_RENOWN_LEVEL_CHANGED", &args)?;
    }
    Ok(0)
}

fn read_progress(state: &mut LuaState) -> LuaResult<Progress> {
    let level = selector(state, 2)?;
    let levels = read_rows(state, 3)?
        .into_iter()
        .map(|row| read_level(state, row))
        .collect::<LuaResult<Vec<_>>>()?;
    let ordered = levels
        .iter()
        .enumerate()
        .all(|(i, row)| row.level as usize == i + 1);
    let contains_level = levels.last().is_some_and(|last| level <= last.level);
    if !ordered || !contains_level {
        return Err(runtime_error(
            "Covenant level rows must be ordered 1..max and include current level",
        ));
    }
    let weekly_capped = boolean(stack_val(state, 4), "weeklyCapped")?;
    let catch_up = boolean(stack_val(state, 5), "catchUp")?;
    Ok(Progress {
        level,
        levels,
        weekly_capped,
        catch_up,
    })
}

fn store_progress(state: &mut LuaState, id: u32, progress: Progress) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let model = &mut sim.scenario_observations.covenant_renown;
    let previous = model.active_progress().map_or(0, |p| p.level);
    model.active_id = id;
    model.progress.insert(id, progress);
    Ok(previous)
}

fn selector(state: &LuaState, index: i32) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, index))?;
    number(value, "Covenant selector")
}

fn read_rows(state: &LuaState, index: i32) -> LuaResult<Vec<Val>> {
    let Val::Table(reference) = stack_val(state, index) else {
        return Err(runtime_error("Covenant rows require an array"));
    };
    let table = state
        .gc
        .tables
        .get(reference)
        .ok_or_else(|| runtime_error("Covenant row array collected"))?;
    Ok((1..=table.len(&state.gc.string_arena))
        .map(|index| table.get_int(index as i64))
        .collect())
}

fn read_level(state: &mut LuaState, row: Val) -> LuaResult<Level> {
    Ok(Level {
        level: number(table_get(state, row, "level"), "level")?,
        locked: boolean(table_get(state, row, "locked"), "locked")?,
        milestone: boolean(table_get(state, row, "isMilestone"), "isMilestone")?,
        capstone: boolean(table_get(state, row, "isCapstone"), "isCapstone")?,
    })
}

fn number(value: Val, name: &str) -> LuaResult<u32> {
    match value {
        Val::Num(n)
            if n.is_finite() && n.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(&n) =>
        {
            Ok(n as u32)
        }
        _ => Err(runtime_error(format!("{name} must be an unsigned integer"))),
    }
}

fn boolean(value: Val, name: &str) -> LuaResult<bool> {
    match value {
        Val::Bool(flag) => Ok(flag),
        _ => Err(runtime_error(format!("{name} must be a boolean"))),
    }
}

fn supply_rewards(state: &mut LuaState) -> LuaResult<u32> {
    let key = (selector(state, 1)?, selector(state, 2)?);
    let rows = read_rows(state, 3)?
        .into_iter()
        .map(|row| read_reward(state, row))
        .collect::<LuaResult<Vec<_>>>()?;
    borrow_state_mut(state)?
        .scenario_observations
        .covenant_renown
        .rewards
        .insert(key, rows);
    Ok(0)
}

fn read_reward(state: &mut LuaState, row: Val) -> LuaResult<Reward> {
    let numbers = read_reward_numbers(state, row)?;
    let mut text = Vec::new();
    for key in ["name", "description", "toastDescription"] {
        let value = table_get(state, row, key);
        if matches!(value, Val::Nil) {
            continue;
        }
        let Val::Str(_) = value else {
            return Err(runtime_error(format!("{key} must be a string")));
        };
        let value =
            val_to_string(state, value).ok_or_else(|| runtime_error("invalid reward string"))?;
        text.push((key, value));
    }
    Ok(Reward { numbers, text })
}

fn read_reward_numbers(state: &mut LuaState, row: Val) -> LuaResult<Vec<(&'static str, u32)>> {
    let mut numbers = vec![(
        "uiOrder",
        number(table_get(state, row, "uiOrder"), "uiOrder")?,
    )];
    for key in [
        "itemID",
        "spellID",
        "mountID",
        "transmogID",
        "transmogSetID",
        "titleMaskID",
        "garrFollowerID",
        "transmogIllusionSourceID",
        "icon",
    ] {
        let value = table_get(state, row, key);
        if !matches!(value, Val::Nil) {
            numbers.push((key, number(value, key)?));
        }
    }
    Ok(numbers)
}
