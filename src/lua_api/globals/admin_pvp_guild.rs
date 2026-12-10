//! Rilua A_Admin handlers — PvP & guild.
//!
//! Extracted from rilua_admin_world.rs per the 750-line file cap and to keep
//! each sub-module focused on a single concern. The parent entry
//! point in admin.rs imports these as pub(super) and weaves
//! them into the A_Admin TableBuilder chain.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::BattlefieldStatus;
use crate::lua_api::state_types::GuildPerk;
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

// ── PvP & guild ───────────────────────────────────────────────────────────────

pub(super) fn set_pvp_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.player.pvp_enabled = enabled;
    #[cfg(feature = "client-wowforever")]
    supply_actual_pvp_flag(state, enabled)?;
    Ok(0)
}

#[cfg(feature = "client-wowforever")]
fn supply_actual_pvp_flag(state: &mut LuaState, enabled: bool) -> LuaResult<()> {
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let previous = sim.player.pvp_actual;
        sim.player.pvp_actual = enabled;
        previous != enabled
    };
    // INFERRED (R88h264): this host input supplies both observations, not server acceptance.
    if changed {
        dispatch_event_now(state, "UPDATE_FACTION", &[])?;
        let unit = rilua::Val::Str(state.gc.intern_string(b"player"));
        dispatch_event_now(state, "UNIT_FACTION", &[unit])?;
    }
    Ok(())
}

pub(super) fn set_honor_level(state: &mut LuaState) -> LuaResult<u32> {
    let level = i32::from_stack(state, 1)?;
    borrow_state_mut(state)?.player.honor_level = level;
    Ok(0)
}

/// Seed the supplied lifetime honor snapshot used by GetPVPLifetimeStats.
pub(super) fn set_pvp_lifetime_stats(state: &mut LuaState) -> LuaResult<u32> {
    let honorable_kills = i32::from_stack(state, 1)?;
    let dishonorable_kills = i32::from_stack(state, 2)?;
    let highest_rank = i32::from_stack(state, 3)?;
    let mut sim = borrow_state_mut(state)?;
    sim.pvp_honor.lifetime_honorable_kills = honorable_kills;
    sim.pvp_honor.lifetime_dishonorable_kills = dishonorable_kills;
    sim.pvp_honor.lifetime_highest_rank = highest_rank;
    Ok(0)
}

/// Replace the two recent honor snapshots independently of lifetime honor.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(super) fn set_pvp_recent_stats(state: &mut LuaState) -> LuaResult<u32> {
    let session_honorable = i32::from_stack(state, 1)?;
    let session_dishonorable = i32::from_stack(state, 2)?;
    let yesterday_honorable = i32::from_stack(state, 3)?;
    let yesterday_dishonorable = i32::from_stack(state, 4)?;
    if [
        session_honorable,
        session_dishonorable,
        yesterday_honorable,
        yesterday_dishonorable,
    ]
    .iter()
    .any(|count| *count < 0)
    {
        return Err(rilua::runtime_error(
            "SetPVPRecentStats: kill counts must be nonnegative",
        ));
    }
    let mut sim = borrow_state_mut(state)?;
    let honor = &mut sim.pvp_honor;
    honor.session_honorable_kills = session_honorable;
    honor.session_dishonorable_kills = session_dishonorable;
    honor.yesterday_honorable_kills = yesterday_honorable;
    honor.yesterday_dishonorable_kills = yesterday_dishonorable;
    Ok(0)
}

pub(super) fn set_battlefield_max_id(state: &mut LuaState) -> LuaResult<u32> {
    let max_id = i32::from_stack(state, 1)?;
    borrow_state_mut(state)?.max_battlefield_id = max_id;
    Ok(0)
}

pub(super) fn set_battlefield_queue(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let queued = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    sim.battlefield_queue = if queued {
        crate::lua_api::state::BattlefieldQueue {
            status: BattlefieldStatus::Queued,
            index,
            name: format!("Battleground {index}"),
            queued_at: Some(sim.clock_elapsed()),
            ..Default::default()
        }
    } else {
        Default::default()
    };
    drop(sim);
    // INFERRED (R88h257): notify after replacing the supplied queue.
    if cfg!(feature = "client-wowforever") {
        dispatch_event_now(
            state,
            "UPDATE_BATTLEFIELD_STATUS",
            &[rilua::Val::Num(index.into())],
        )?;
    }
    Ok(0)
}

pub(super) fn set_battlefield_arena(state: &mut LuaState) -> LuaResult<u32> {
    let active = bool::from_stack(state, 1)?;
    let record_flag = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    sim.world.battlefield_arena = active;
    sim.world.current_arena_record_flag = record_flag;
    Ok(0)
}

pub(super) fn set_player_present(state: &mut LuaState) -> LuaResult<u32> {
    let present = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.player.present = present;
    Ok(0)
}

pub(super) fn set_pvp_timer(state: &mut LuaState) -> LuaResult<u32> {
    let running = bool::from_stack(state, 1)?;
    let deadline_ms = u32::from_stack(state, 2)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let changed = sim.pvp_timer_running != running || sim.pvp_timer_deadline_ms != deadline_ms;
        sim.pvp_timer_running = running;
        sim.pvp_timer_deadline_ms = deadline_ms;
        changed
    };
    // INFERRED host notification; UnitDocumentation.lua:4024 documents unitTarget (R88h255).
    if cfg!(feature = "client-wowforever") && changed {
        let player = crate::lua_api::methods::create_string(state, "player");
        dispatch_event_now(state, "PVP_TIMER_UPDATE", &[player])?;
    }
    Ok(0)
}

pub(super) fn set_guild_perks(state: &mut LuaState) -> LuaResult<u32> {
    let argument_count = state.top.saturating_sub(state.base);
    if argument_count % 2 != 0 {
        return Err(rilua::LuaError::Runtime(rilua::RuntimeError {
            message: "A_Admin.SetGuildPerks expects spellID, level pairs".into(),
            level: 0,
            traceback: vec![],
        }));
    }
    let perks = (1..=argument_count)
        .step_by(2)
        .map(|index| {
            Ok(GuildPerk {
                spell_id: u32::from_stack(state, index as i32)?,
                level: u32::from_stack(state, (index + 1) as i32)?,
            })
        })
        .collect::<LuaResult<Vec<_>>>()?;
    borrow_state_mut(state)?.world.guild_perks = perks;
    Ok(0)
}

pub(super) fn set_guild_info(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let rank = String::from_stack(state, 2)?;
    let num_members = i32::from_stack(state, 3)?;
    let details = guild_info_details(state)?;
    let mut st = borrow_state_mut(state)?;
    st.world.guild_info_details = details;
    st.world.guild_name = Some(name);
    st.world.guild_rank = Some(rank);
    st.world.guild_num_members = num_members;
    Ok(0)
}

fn guild_info_details(state: &LuaState) -> LuaResult<Option<[i32; 4]>> {
    let Some(month) = Option::<i32>::from_stack(state, 4)? else {
        return Ok(None);
    };
    Ok(Some([
        month,
        i32::from_stack(state, 5)?,
        i32::from_stack(state, 6)?,
        i32::from_stack(state, 7)?,
    ]))
}

pub(super) fn join_guild(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let rank = String::from_stack(state, 2)?;
    let num_members = i32::from_stack(state, 3)?;
    let mut st = borrow_state_mut(state)?;
    st.world.guild_info_details = None;
    st.world.guild_name = Some(name);
    st.world.guild_rank = Some(rank);
    st.world.guild_num_members = num_members;
    drop(st);
    dispatch_event_now(state, "PLAYER_GUILD_UPDATE", &[])?;
    Ok(0)
}

pub(super) fn clear_guild(state: &mut LuaState) -> LuaResult<u32> {
    let mut st = borrow_state_mut(state)?;
    st.world.guild_info_details = None;
    st.world.guild_name = None;
    st.world.guild_rank = None;
    st.world.guild_num_members = 0;
    Ok(0)
}

pub(super) fn leave_guild(state: &mut LuaState) -> LuaResult<u32> {
    let mut st = borrow_state_mut(state)?;
    st.world.guild_info_details = None;
    st.world.guild_name = None;
    st.world.guild_rank = None;
    st.world.guild_num_members = 0;
    drop(st);
    dispatch_event_now(state, "PLAYER_GUILD_UPDATE", &[])?;
    Ok(0)
}
