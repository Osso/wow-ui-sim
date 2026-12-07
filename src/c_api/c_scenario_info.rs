//! Modeled unit criteria input for `C_ScenarioInfo`.

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
use {
    super::ensure_namespace,
    crate::lua_api::methods::{borrow_state, create_string, create_table, table_set_static},
    crate::lua_bridge::{stack_val, table_set_rust_fn_static},
    rilua::table_security::{unwrap_secret, wrap_host_secret_number, wrap_host_secret_string},
    rilua::vm::state::LuaState,
    rilua::{LuaResult, Val},
};

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use crate::lua_api::state::ScenarioStep;

/// Supplied M+ Enemy Forces credit; percent and display text are not derived.
#[derive(Debug, Clone)]
pub struct UnitCriteriaProgress {
    pub actual_value: i32,
    pub percent_value: f64,
    pub percent_value_string: String,
    /// Inferred input-boundary classification, not a token-name heuristic.
    /// Replace with modeled identity restriction once native evidence exists.
    pub identity_restricted: bool,
}

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_ScenarioInfo")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetUnitCriteriaProgressValues",
        get_unit_criteria_progress_values,
    )?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    register_scenario_presentation(state, namespace)?;
    table_set_rust_fn_static(state, namespace, "GetDisplayInfo", get_display_info)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetTieredEntranceActiveSpells",
        get_tiered_entrance_active_spells,
    )
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn register_scenario_presentation(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "GetScenarioIconInfo",
        get_scenario_icon_info,
    )?;
    let scenario = ensure_namespace(state, "C_Scenario")?;
    table_set_rust_fn_static(state, scenario, "GetInfo", get_scenario_info)?;
    table_set_rust_fn_static(state, scenario, "IsInScenario", is_in_scenario)?;
    table_set_rust_fn_static(state, scenario, "GetStepInfo", get_step_info)
}

// Retail and Forever ScenarioInfoDocumentation.lua:69,293 (R88h195).
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn get_scenario_icon_info(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let map_id = i32::from_stack(state, 1)?;
    let icons = {
        let sim = borrow_state(state)?;
        let pois = sim.scenario_presentation.map_pois.get(&map_id);
        if pois.is_none() && !super::c_map::has_known_map(&sim.maps, map_id) {
            return Ok(0);
        }
        pois.filter(|_| sim.scenario.in_scenario)
            .map(|row| row.icons.clone())
            .unwrap_or_default()
    };
    let result = create_table(state);
    for (index, icon) in icons.into_iter().enumerate() {
        let row = create_scenario_icon_row(state, icon);
        super::helpers::set_table_array(state, result, index as i64 + 1, row);
    }
    state.push(result);
    Ok(1)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn create_scenario_icon_row(
    state: &mut LuaState,
    icon: crate::lua_api::state::ScenarioMapIcon,
) -> Val {
    let row = create_table(state);
    let atlas = create_string(state, &icon.atlas);
    let description = create_string(state, &icon.description);
    table_set_static(state, row, "x", Val::Num(icon.x));
    table_set_static(state, row, "y", Val::Num(icon.y));
    table_set_static(state, row, "atlas", atlas);
    table_set_static(state, row, "description", description);
    row
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
struct ScenarioInfoSnapshot {
    in_scenario: bool,
    name: String,
    current_step: i32,
    num_steps: i32,
    flags: i32,
    xp: i32,
    money: i32,
    scenario_type: i32,
    texture_kit: String,
    scenario_id: i32,
}

/// INFERRED from the selected objective tracker; native evidence is pending R88dh.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn get_scenario_info(state: &mut LuaState) -> LuaResult<u32> {
    let snapshot = read_scenario_info(state)?;
    push_scenario_info(state, snapshot);
    Ok(13)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn read_scenario_info(state: &LuaState) -> LuaResult<ScenarioInfoSnapshot> {
    let scenario = &borrow_state(state)?.scenario;
    Ok(ScenarioInfoSnapshot {
        in_scenario: scenario.in_scenario,
        name: scenario.name.clone(),
        current_step: scenario.current_step,
        num_steps: scenario.num_steps,
        flags: scenario.flags,
        xp: scenario.xp,
        money: scenario.money,
        scenario_type: scenario.scenario_type,
        texture_kit: scenario.texture_kit.clone(),
        scenario_id: scenario.scenario_id,
    })
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn push_scenario_info(state: &mut LuaState, snapshot: ScenarioInfoSnapshot) {
    let name = if snapshot.in_scenario {
        create_string(state, &snapshot.name)
    } else {
        Val::Nil
    };
    state.push(name);
    for value in [snapshot.current_step, snapshot.num_steps, snapshot.flags] {
        state.push(Val::Num(f64::from(value)));
    }
    state.push(Val::Nil);
    state.push(Val::Nil);
    state.push(Val::Nil);
    for value in [snapshot.xp, snapshot.money, snapshot.scenario_type] {
        state.push(Val::Num(f64::from(value)));
    }
    state.push(Val::Nil);
    let texture_kit = if snapshot.texture_kit.is_empty() {
        Val::Nil
    } else {
        create_string(state, &snapshot.texture_kit)
    };
    state.push(texture_kit);
    state.push(Val::Num(f64::from(snapshot.scenario_id)));
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn is_in_scenario(state: &mut LuaState) -> LuaResult<u32> {
    let in_scenario = borrow_state(state)?.scenario.in_scenario;
    state.push(Val::Bool(in_scenario));
    Ok(1)
}

/// INFERRED step projection for the original scenario tracker; pending R88dh.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn get_step_info(state: &mut LuaState) -> LuaResult<u32> {
    let step = {
        let scenario = &borrow_state(state)?.scenario;
        scenario
            .in_scenario
            .then(|| {
                scenario
                    .steps
                    .iter()
                    .find(|step| step.step_id == scenario.current_step)
                    .cloned()
            })
            .flatten()
    };
    let Some(step) = step else {
        return push_empty_step_info(state);
    };
    push_scenario_step(state, &step);
    Ok(12)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn push_empty_step_info(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Nil);
    state.push(Val::Nil);
    state.push(Val::Num(0.0));
    state.push(Val::Bool(false));
    state.push(Val::Bool(false));
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    state.push(Val::Nil);
    state.push(Val::Bool(false));
    state.push(Val::Bool(false));
    state.push(Val::Nil);
    Ok(12)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn push_scenario_step(state: &mut LuaState, step: &ScenarioStep) {
    let title = create_string(state, &step.title);
    state.push(title);
    let description = create_string(state, &step.description);
    state.push(description);
    state.push(Val::Num(f64::from(step.num_criteria)));
    state.push(Val::Bool(step.completed));
    state.push(Val::Bool(step.is_bonus_step));
    state.push(Val::Num(f64::from(step.bonus_reward_quest_id.unwrap_or(0))));
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    state.push(Val::Nil);
    state.push(Val::Bool(false));
    state.push(Val::Bool(false));
    state.push(Val::Nil);
}

/// Returns nothing outside a scenario or when it has no theme color.
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
fn get_display_info(state: &mut LuaState) -> LuaResult<u32> {
    let theme_color = {
        let sim = borrow_state(state)?;
        sim.scenario
            .in_scenario
            .then_some(sim.scenario.display_theme_color)
            .flatten()
    };
    let Some((r, g, b)) = theme_color else {
        return Ok(0);
    };
    let theme_color = super::c_allied_races::create_color_mixin(state, r, g, b);
    state.push(theme_color);
    let info = create_table(state);
    table_set_static(state, info, "themeColor", theme_color);
    state.pop();
    state.push(info);
    Ok(1)
}

/// Nil unless inside a tiered entrance scenario.
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
fn get_tiered_entrance_active_spells(state: &mut LuaState) -> LuaResult<u32> {
    let spells = {
        let sim = borrow_state(state)?;
        let scenario = &sim.scenario;
        (scenario.in_scenario && scenario.is_tiered_entrance)
            .then(|| scenario.tiered_entrance_active_spells.clone())
    };
    let Some(spells) = spells else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let table = create_table(state);
    for (index, spell_id) in spells.iter().enumerate() {
        super::helpers::set_table_array(
            state,
            table,
            index as i64 + 1,
            Val::Num(f64::from(*spell_id)),
        );
    }
    state.push(table);
    Ok(1)
}

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
fn get_unit_criteria_progress_values(state: &mut LuaState) -> LuaResult<u32> {
    let unit = read_unit_token(state)?;
    let progress = {
        let sim = borrow_state(state)?;
        if !sim.scenario.in_scenario {
            return Ok(0);
        }
        sim.scenario.unit_criteria.get(&unit).cloned()
    };
    // Inferred no-data policy: preserve absence, not fabricated zero progress.
    let Some(progress) = progress else {
        return Ok(0);
    };
    push_progress_results(state, &progress);
    Ok(3)
}

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
fn read_unit_token(state: &LuaState) -> LuaResult<String> {
    // Secret Lua input retains the VM's untainted-caller guard.
    let unit = unwrap_secret(state, stack_val(state, 1))?;
    let Val::Str(unit) = unit else {
        return Err(rilua::runtime_error(
            "GetUnitCriteriaProgressValues requires a UnitToken string at argument 1",
        ));
    };
    let string = state
        .gc
        .string_arena
        .get(unit)
        .ok_or_else(|| rilua::runtime_error("UnitToken string has been collected"))?;
    std::str::from_utf8(string.data())
        .map(str::to_owned)
        .map_err(|_| rilua::runtime_error("UnitToken must be a UTF-8 string"))
}

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
fn push_progress_results(state: &mut LuaState, progress: &UnitCriteriaProgress) {
    for number in [progress.actual_value as f64, progress.percent_value] {
        let value = if progress.identity_restricted {
            wrap_host_secret_number(state, number)
        } else {
            Val::Num(number)
        };
        state.push(value);
    }
    let display = if progress.identity_restricted {
        wrap_host_secret_string(state, &progress.percent_value_string)
    } else {
        create_string(state, &progress.percent_value_string)
    };
    state.push(display);
}
