//! Server-supplied guild locale/datacenter preferences, Forever 70707.
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct PreferredPlay {
    loaded: bool,
    locale: u32,
    datacenter: u32,
    locale_changed: u32,
    datacenter_changed: u32,
    cooldown_days: u32,
    // Enum values are not published in the pinned docs; only the host supplies this.
    status: Option<u32>,
}

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetPreferredPlaySettings", read)?;
    table_set_rust_fn_static(state, namespace, "RequestPreferredPlaySettings", request)?;
    table_set_rust_fn_static(state, namespace, "SetPreferredPlaySettings", update)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetGuildPreferredPlaySettings", supply)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let input = PreferredPlay {
        loaded: false,
        locale: u32::from_stack(state, 1)?,
        datacenter: u32::from_stack(state, 2)?,
        locale_changed: u32::from_stack(state, 3)?,
        datacenter_changed: u32::from_stack(state, 4)?,
        cooldown_days: u32::from_stack(state, 5)?,
        status: Some(u32::from_stack(state, 6)?),
    };
    borrow_state_mut(state)?.guild_preferred_play = input;
    Ok(0)
}

fn read(state: &mut LuaState) -> LuaResult<u32> {
    let input = borrow_state(state)?.guild_preferred_play;
    state.push(Val::Bool(input.loaded));
    for value in [
        input.locale,
        input.datacenter,
        input.locale_changed,
        input.datacenter_changed,
        input.cooldown_days,
    ] {
        state.push(Val::Num(value.into()));
    }
    Ok(6)
}

// INFERRED: a server snapshot can complete the request synchronously offline.
fn request(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let started = sim.world.guild_name.is_some() && sim.guild_preferred_play.status.is_some();
    if started {
        sim.guild_preferred_play.loaded = true;
    }
    let input = sim.guild_preferred_play;
    drop(sim);
    if started {
        publish(state, input);
    }
    state.push(Val::Bool(started));
    Ok(1)
}

fn can_change(sim: &SimState) -> bool {
    sim.world.guild_name.is_some()
        && sim
            .world
            .guild_members
            .first()
            .is_some_and(|member| member.rank_index == 1)
        && sim.guild_preferred_play.loaded
}

fn cooldown_expired(now: u32, changed: u32, days: u32) -> bool {
    changed == 0 || u64::from(now) >= u64::from(changed) + u64::from(days) * 86400
}

fn apply(sim: &mut SimState, locale: u32, datacenter: u32, now: u32) -> bool {
    if !can_change(sim) {
        return false;
    }
    let input = &mut sim.guild_preferred_play;
    let change_locale = locale != 0 && locale != input.locale;
    let change_datacenter = datacenter != 0 && datacenter != input.datacenter;
    if change_locale
        && (!sim.guild_can_change_locale
            || !cooldown_expired(now, input.locale_changed, input.cooldown_days))
    {
        return false;
    }
    if change_datacenter
        && (!sim.guild_can_change_datacenter_locality
            || !cooldown_expired(now, input.datacenter_changed, input.cooldown_days))
    {
        return false;
    }
    if change_locale {
        input.locale = locale;
        input.locale_changed = now;
    }
    if change_datacenter {
        input.datacenter = datacenter;
        input.datacenter_changed = now;
    }
    change_locale || change_datacenter
}

fn update(state: &mut LuaState) -> LuaResult<u32> {
    let locale = Option::<u32>::from_stack(state, 1)?.unwrap_or(0);
    let datacenter = Option::<u32>::from_stack(state, 2)?.unwrap_or(0);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| rilua::runtime_error(e.to_string()))?
        .as_secs() as u32;
    let mut sim = borrow_state_mut(state)?;
    let started = apply(&mut sim, locale, datacenter, now);
    let input = sim.guild_preferred_play;
    drop(sim);
    if started {
        publish(state, input);
    }
    state.push(Val::Bool(started));
    Ok(1)
}

fn publish(state: &mut LuaState, input: PreferredPlay) {
    if let Some(status) = input.status {
        fire_named_event_state(
            state,
            "GUILD_PREFERRED_PLAY_SETTINGS_UPDATED",
            &[
                Val::Num(status.into()),
                Val::Num(input.locale.into()),
                Val::Num(input.datacenter.into()),
                Val::Num(input.locale_changed.into()),
                Val::Num(input.datacenter_changed.into()),
            ],
        );
    }
}
