use crate::lua_api::globals::real::texture_result::stored_path;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, val_to_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::ShapeshiftForm;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
pub(crate) use sim_base::lua_api::globals::real::shapeshift::cancel_active_spell;
pub(crate) use sim_base::lua_api::globals::real::shapeshift::cast_form_spell;
pub(crate) use sim_base::lua_api::globals::real::shapeshift::change_form;
pub(crate) use sim_base::lua_api::globals::real::shapeshift::leave_form;
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

fn stack_i32(state: &LuaState, index: i32) -> Option<i32> {
    match stack_val(state, index) {
        Val::Num(n) => Some(n as i32),
        _ => None,
    }
}

fn form_index_to_zero_based(index: i32) -> Option<usize> {
    usize::try_from(index.checked_sub(1)?).ok()
}

const WRATH_INFO: bool = cfg!(feature = "client-wrath");

fn push_form_info(state: &mut LuaState, form: &ShapeshiftForm) -> u32 {
    let texture = stored_path(&form.texture);
    let texture = match texture.parse::<u32>() {
        Ok(icon) => Val::Num(f64::from(icon)),
        Err(_) => create_string(state, &texture),
    };
    state.push(texture);
    if WRATH_INFO {
        let name = create_string(state, &form.name);
        state.push(name);
        state.push(if form.is_active {
            Val::Num(1.0)
        } else {
            Val::Nil
        });
        let castable = form.is_active || form.is_castable;
        state.push(if castable { Val::Num(1.0) } else { Val::Nil });
    } else {
        state.push(Val::Bool(form.is_active));
        state.push(Val::Bool(form.is_castable));
        state.push(Val::Num(form.spell_id as f64));
    }
    4
}

fn push_missing_form_info(state: &mut LuaState) -> u32 {
    if WRATH_INFO {
        return 0;
    }
    state.push(Val::Nil);
    1
}

fn form_info_index(state: &LuaState) -> LuaResult<Option<i32>> {
    if !WRATH_INFO {
        return Ok(stack_i32(state, 1));
    }
    let value = stack_val(state, 1);
    let number = match value {
        Val::Num(number) => Some(number),
        Val::Str(_) => val_to_string(state, value).and_then(|s| s.trim().parse::<f64>().ok()),
        _ => None,
    }
    .filter(|number| *number != 0.0)
    .ok_or_else(|| plain_usage_error(state, "Usage: GetShapeshiftFormInfo(index)"))?;
    Ok(Some(number as i32))
}

/// `GetNumShapeshiftForms()` — number of currently available stance/forms.
fn get_num_shapeshift_forms(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.shapeshift_forms.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// `GetShapeshiftForm([needsForm])` — active 1-based stance/form index, or `0` when no
/// form is active. VERIFIED (clean room answer 292): with a true argument also 0 for an
/// active spell without a form, such as a paladin aura.
fn get_shapeshift_form(state: &mut LuaState) -> LuaResult<u32> {
    let needs_form = !matches!(stack_val(state, 1), Val::Nil | Val::Bool(false));
    let index = {
        let sim = borrow_state(state)?;
        if needs_form && sim.active_form_id().is_none() {
            0
        } else {
            sim.active_form_index()
        }
    };
    state.push(Val::Num(index as f64));
    Ok(1)
}

fn get_shapeshift_form_id(state: &mut LuaState) -> LuaResult<u32> {
    let form = borrow_state(state)?.active_form_id();
    state.push(form.map_or(Val::Nil, |form| Val::Num(f64::from(form))));
    Ok(1)
}

/// Modern or native Wrath projection of the supplied form record.
fn get_shapeshift_form_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = form_info_index(state)? else {
        return Ok(push_missing_form_info(state));
    };
    let Some(zero_based) = form_index_to_zero_based(index) else {
        return Ok(push_missing_form_info(state));
    };
    let form = borrow_state(state)?
        .shapeshift_forms
        .get(zero_based)
        .cloned();
    let Some(form) = form else {
        return Ok(push_missing_form_info(state));
    };
    let pushed = push_form_info(state, &form);
    Ok(pushed)
}

/// `GetShapeshiftFormCooldown(index)` — `(start, duration, enable)`. Missing
/// or expired entries report `(0, 0, 1)` so the StanceBar swipe stays clear.
fn get_shapeshift_form_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let index = stack_i32(state, 1).unwrap_or(0);
    let (start, duration) = form_cooldown_times(&*borrow_state(state)?, index);
    state.push(Val::Num(start));
    state.push(Val::Num(duration));
    state.push(Val::Num(1.0));
    Ok(3)
}

fn form_cooldown_times(sim: &crate::lua_api::SimState, index: i32) -> (f64, f64) {
    #[cfg(feature = "client-wowforever")]
    {
        // VERIFIED R88h222: resolve the form's spell override and query shared cooldown state.
        // INFERRED: use the simulator's ordinary spell/GCD interval selection.
        let Some(form) = form_index_to_zero_based(index).and_then(|i| sim.shapeshift_forms.get(i))
        else {
            return (0.0, 0.0);
        };
        let spell_id = crate::c_api::spell_overrides::replacement(sim, form.spell_id);
        return crate::c_api::cooldown_duration::select_cooldown_duration_times(
            sim,
            spell_id,
            sim.clock_elapsed().as_secs_f64(),
            false,
        );
    }
    #[cfg(not(feature = "client-wowforever"))]
    sim.shapeshift_cooldowns
        .get(&index)
        .map_or((0.0, 0.0), |cd| (cd.start, cd.duration))
}

/// `CastShapeshiftForm(index)` enters the indexed form, or cancels it if it is active.
/// Out-of-range indexes are silent no-ops (matches Blizzard: clicking a non-existent stance is
/// harmless).
fn cast_shapeshift_form(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = stack_i32(state, 1) else {
        return Ok(0);
    };
    let Some(zero_based) = form_index_to_zero_based(index) else {
        return Ok(0);
    };
    let spell_id = borrow_state(state)?.form_spells().nth(zero_based);
    if let Some(spell_id) = spell_id
        && !cancel_active_spell(state, spell_id)?
    {
        cast_form_spell(state, spell_id)?;
    }
    Ok(0)
}

/// The client sends this event at its next flush, once and only for a changed bonus bar. The
/// flush of the simulator is the next frame.
pub fn publish_bonus_bar(state: &mut LuaState) -> LuaResult<()> {
    let changed = std::mem::take(&mut borrow_state_mut(state)?.bonus_bar_changed);
    if changed {
        fire_named_event_state(state, "UPDATE_BONUS_ACTIONBAR", &[]);
    }
    Ok(())
}

// VERIFIED R88h175: require player and current form. The active record
// represents the matched effect. A paladin aura, a seal and a stance stay. The slash command
// /cancelform of every client calls this function.
fn cancel_shapeshift_form(state: &mut LuaState) -> LuaResult<u32> {
    let is_in_form = {
        let sim = borrow_state(state)?;
        sim.player.present && sim.can_cancel_form()
    };
    if is_in_form {
        leave_form(state)?;
    }
    Ok(0)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetNumShapeshiftForms", get_num_shapeshift_forms)?;
    LuaApiMut::register_function(lua, "GetShapeshiftForm", get_shapeshift_form)?;
    LuaApiMut::register_function(lua, "GetShapeshiftFormID", get_shapeshift_form_id)?;
    LuaApiMut::register_function(lua, "GetShapeshiftFormInfo", get_shapeshift_form_info)?;
    LuaApiMut::register_function(
        lua,
        "GetShapeshiftFormCooldown",
        get_shapeshift_form_cooldown,
    )?;
    LuaApiMut::register_function(lua, "CastShapeshiftForm", cast_shapeshift_form)?;
    LuaApiMut::register_function(lua, "CancelShapeshiftForm", cancel_shapeshift_form)?;
    Ok(())
}
