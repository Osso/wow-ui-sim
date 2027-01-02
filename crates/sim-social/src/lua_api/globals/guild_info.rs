//! `C_GuildInfo.GetClubId` / `IsGuildOfficer` / `CanSpeakInGuildChat` and the
//! Communities Guild Info panel text getters/setters.
//!
//! Backed by `SimState::world`:
//!
//! - `GetClubId()` — the club ID of the guild, or nil; also `C_Club.GetGuildClubId()`.
//! - `IsDiscordStreamSeparate()` — false; Discord guild stream separation is not modeled.
//! - `IsGuildOfficer()` — `world.guild_is_officer` (default false).
//! - `CanSpeakInGuildChat()` — `world.guild_can_speak_in_chat` (default true;
//!   retail's "no explicit mute" baseline keeps addons' chat input enabled).
//! - `CanViewOfficerNote()` / `CanEditOfficerNote()` — `world.guild_is_officer`.
//! - `GetMOTD()` / `SetMOTD(text)` — read/write `world.guild_motd`. `SetMOTD`
//!   fires `GUILD_MOTD` so `CommunitiesGuildInfoFrame_OnEvent` repaints.
//! - `GetInfoText()` / `SetInfoText(text)` — read/write `world.guild_info_text`.
//!   `SetInfoText` fires `GUILD_ROSTER_UPDATE` so the panel re-runs
//!   `CommunitiesGuildInfoFrame_UpdateText`.
//! - `GetGuildNewsInfo(index)` — projects host-supplied `world.guild_news` rows;
//!   nil for an out-of-range index.
//! - `IsGuildRankAssignmentAllowed(guid, rankOrder)` — INFERRED predicate mirroring
//!   `c_api::guild_rank_order`: actor (first roster member) rank ≤ 2, target below
//!   the actor, requested rank below the actor and within `guild_ranks`.
//! - `SetGuildRankOrder(guid, rankOrder)` — update the supplied member rank.
//!
//! Admin:
//! - `A_Admin.SetGuildClubId(id?)` — nil / empty restores the ID of the scenario.
//! - `A_Admin.SetGuildIsOfficer(b?)` / `A_Admin.SetGuildCanSpeakInChat(b?)` —
//!   no-arg defaults to true.
//! - `A_Admin.SetGuildMOTD(text?)` / `A_Admin.SetGuildInfoText(text?)` —
//!   nil clears.
//! - `A_Admin.SetGuildChallenges(rows?)` — replace the challenge list. Each
//!   row is a table with `challengeType`, `current`, `max`, `gold`, `maxGold`.
//!   Pass nil to clear.

use super::guild_verbs::{guild_invite, guild_leave, guild_promote, guild_uninvite};
use super::state_backed_queries::dispatch_event_now;
use crate::c_api::guild_rank_order::rank_is_assignable;
use crate::event::{Event, EventArg};
use crate::lua_api::SimState;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set_num, table_set_static,
};
use crate::lua_api::state_types::GuildChallenge;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaApiMut, LuaResult, Val};

pub fn get_club_id(state: &mut LuaState) -> LuaResult<u32> {
    let club_id = borrow_state(state)?
        .world
        .guild_club_id()
        .map(str::to_owned);
    match club_id {
        Some(id) => {
            let val = create_string(state, &id);
            state.push(val);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

pub fn is_discord_stream_separate(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

pub fn is_guild_officer(state: &mut LuaState) -> LuaResult<u32> {
    let v = borrow_state(state)?.world.guild_is_officer;
    state.push(Val::Bool(v));
    Ok(1)
}

pub fn can_speak_in_guild_chat(state: &mut LuaState) -> LuaResult<u32> {
    let v = borrow_state(state)?.world.guild_can_speak_in_chat;
    state.push(Val::Bool(v));
    Ok(1)
}

pub fn can_view_officer_note(state: &mut LuaState) -> LuaResult<u32> {
    let v = borrow_state(state)?.world.guild_is_officer;
    state.push(Val::Bool(v));
    Ok(1)
}

pub fn can_edit_officer_note(state: &mut LuaState) -> LuaResult<u32> {
    let v = borrow_state(state)?.world.guild_is_officer;
    state.push(Val::Bool(v));
    Ok(1)
}

/// A request needs a guild, and one request goes out in 10 seconds (VERIFIED on Retail and Mists,
/// answer 338; INFERRED on the other clients).
pub fn guild_roster(state: &mut LuaState) -> LuaResult<u32> {
    let sim = &mut *borrow_state_mut(state)?;
    let now = sim.clock_elapsed().as_secs_f64();
    if sim.world.guild_name.is_some()
        && guild_request_allowed(&mut sim.guild_roster_last_request, now, 10.0)
    {
        queue_roster_update(sim);
    }
    Ok(0)
}

/// The roster reply is processed, or the client itself changed the list (VERIFIED, clean room).
pub(crate) fn queue_roster_update(sim: &mut SimState) {
    queue_roster_event(sim, false);
}

/// The server announces a change of the guild: a member, a rank, the leader or the message of the
/// day. The stock handlers then request the roster, so the limit starts again (VERIFIED, clean room).
pub(crate) fn queue_guild_change(sim: &mut SimState) {
    queue_roster_event(sim, true);
    sim.guild_roster_last_request = None;
}

/// A member joins or leaves. INFERRED: the client requests the roster itself, so its reply follows,
/// and the limit holds for the request of a stock handler.
pub(crate) fn queue_member_change(sim: &mut SimState) {
    queue_guild_change(sim);
    sim.guild_roster_last_request = Some(sim.clock_elapsed().as_secs_f64());
    queue_roster_update(sim);
}

fn queue_roster_event(sim: &mut SimState, can_request_roster: bool) {
    sim.events.push(Event {
        name: "GUILD_ROSTER_UPDATE".to_string(),
        args: vec![EventArg::Boolean(can_request_roster)],
    });
}

/// Records a request at `now`, unless the last one is less than `interval_seconds` old.
pub(crate) fn guild_request_allowed(
    last_request: &mut Option<f64>,
    now: f64,
    interval_seconds: f64,
) -> bool {
    let is_allowed = last_request.is_none_or(|last| now - last >= interval_seconds);
    if is_allowed {
        *last_request = Some(now);
    }
    is_allowed
}

pub fn get_guild_news_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let row = usize::try_from(index.saturating_sub(1)).ok().and_then(|i| {
        borrow_state(state)
            .ok()
            .and_then(|sim| sim.world.guild_news.get(i).cloned())
    });
    let Some(row) = row else {
        state.push(Val::Nil);
        return Ok(1);
    };
    push_guild_news_info(state, &row)
}

fn push_guild_news_info(
    state: &mut LuaState,
    row: &crate::lua_api::state::GuildNewsRow,
) -> LuaResult<u32> {
    let data = guild_news_data_table(state, &row.data);
    let info = create_table(state);
    state.push(info);
    set_guild_news_fields(state, info, row, data);
    Ok(1)
}

fn guild_news_data_table(state: &mut LuaState, values: &[i32]) -> Val {
    let data = create_table(state);
    state.push(data);
    let Val::Table(data_ref) = data else {
        unreachable!()
    };
    for (slot, value) in values.iter().enumerate() {
        table_set_num(
            state,
            data_ref,
            (slot + 1) as f64,
            Val::Num(f64::from(*value)),
        );
    }
    data
}

fn set_guild_news_fields(
    state: &mut LuaState,
    info: Val,
    row: &crate::lua_api::state::GuildNewsRow,
    data: Val,
) {
    let who = optional_text(state, &row.who_text);
    let what = optional_text(state, &row.what_text);
    table_set_static(state, info, "isSticky", Val::Bool(row.sticky));
    table_set_static(state, info, "isHeader", Val::Bool(row.header));
    table_set_static(state, info, "newsType", Val::Num(f64::from(row.news_type)));
    table_set_static(state, info, "whoText", who);
    table_set_static(state, info, "whatText", what);
    table_set_static(
        state,
        info,
        "newsDataID",
        Val::Num(f64::from(row.news_data_id)),
    );
    table_set_static(state, info, "data", data);
    table_set_static(state, info, "weekday", Val::Num(f64::from(row.weekday)));
    table_set_static(state, info, "day", Val::Num(f64::from(row.day)));
    table_set_static(state, info, "month", Val::Num(f64::from(row.month)));
    table_set_static(state, info, "year", Val::Num(f64::from(row.year)));
    table_set_static(
        state,
        info,
        "guildMembersPresent",
        Val::Num(f64::from(row.members_present)),
    );
}

fn optional_text(state: &mut LuaState, text: &Option<String>) -> Val {
    match text {
        Some(text) => create_string(state, text),
        None => Val::Nil,
    }
}

pub fn is_guild_rank_assignment_allowed(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let rank = i32::from_stack(state, 2)?;
    let allowed = {
        let sim = borrow_state(state)?;
        let world = &sim.world;
        let mut members = world.guild_members.iter();
        members
            .find(|member| member.guid.as_deref() == Some(guid.as_str()))
            .is_some_and(|member| rank_is_assignable(world, member, rank))
    };
    state.push(Val::Bool(allowed));
    Ok(1)
}

pub fn get_motd(state: &mut LuaState) -> LuaResult<u32> {
    let motd = borrow_state(state)?.world.guild_motd.clone();
    let val = create_string(state, &motd);
    state.push(val);
    Ok(1)
}

pub fn set_motd(state: &mut LuaState) -> LuaResult<u32> {
    let text = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    {
        let mut st = borrow_state_mut(state)?;
        st.world.guild_motd = text.clone();
        st.events.push(Event {
            name: "GUILD_MOTD".to_string(),
            args: vec![EventArg::String(text)],
        });
        queue_guild_change(&mut st);
    }
    Ok(0)
}

pub fn get_info_text(state: &mut LuaState) -> LuaResult<u32> {
    let text = borrow_state(state)?.world.guild_info_text.clone();
    let val = create_string(state, &text);
    state.push(val);
    Ok(1)
}

pub fn set_info_text(state: &mut LuaState) -> LuaResult<u32> {
    let text = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    {
        let mut st = borrow_state_mut(state)?;
        st.world.guild_info_text = text;
        queue_roster_update(&mut st);
    }
    Ok(0)
}

/// VERIFIED R88h257: Forever scans six physical slots with signed max > 0.
fn forever_active_challenges(rows: &[GuildChallenge]) -> impl Iterator<Item = &GuildChallenge> {
    (0..6).filter_map(|slot| {
        rows.iter()
            .find(|row| row.challenge_type == slot)
            .filter(|row| row.max > 0)
    })
}

pub fn get_num_guild_challenges(state: &mut LuaState) -> LuaResult<u32> {
    let n = {
        let sim = borrow_state(state)?;
        let rows = &sim.world.guild_challenges;
        if cfg!(feature = "client-wowforever") {
            forever_active_challenges(rows).count()
        } else {
            rows.len()
        }
    };
    state.push(Val::Num(n as f64));
    Ok(1)
}

/// Forever uses a one-based active-slot ordinal (R88h257); other profiles retain type lookup.
pub fn get_guild_challenge_info(state: &mut LuaState) -> LuaResult<u32> {
    let order_index = i32::from_stack(state, 1)?;
    let challenge = {
        let sim = borrow_state(state)?;
        let rows = &sim.world.guild_challenges;
        if cfg!(feature = "client-wowforever") {
            usize::try_from(order_index)
                .ok()
                .and_then(|index| index.checked_sub(1))
                .and_then(|index| forever_active_challenges(rows).nth(index))
        } else {
            rows.iter().find(|c| c.challenge_type == order_index)
        }
        .cloned()
    };
    let Some(c) = challenge else {
        if cfg!(feature = "client-wowforever") {
            return Ok(0);
        }
        state.push(Val::Nil);
        return Ok(1);
    };
    state.push(Val::Num(c.challenge_type as f64));
    state.push(Val::Num(c.current as f64));
    state.push(Val::Num(c.max as f64));
    state.push(Val::Num(c.gold as f64));
    state.push(Val::Num(c.max_gold as f64));
    Ok(5)
}

fn ensure_c_guild_info_table(state: &mut LuaState) -> GcRef<Table> {
    let key = state.gc.intern_string_static(b"C_GuildInfo");
    let global = state.global;
    let existing = state
        .gc
        .tables
        .get(global)
        .map(|t| t.get_str(key, &state.gc.string_arena));
    if let Some(Val::Table(r)) = existing {
        return r;
    }
    let new_val = create_table(state);
    let Val::Table(new_ref) = new_val else {
        unreachable!("create_table must return a table");
    };
    if let Some(global_table) = state.gc.tables.get_mut(global) {
        let _ = global_table.raw_set(Val::Str(key), new_val, &state.gc.string_arena);
    }
    state.gc.barrier_back(global);
    new_ref
}

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    let table_ref = ensure_c_guild_info_table(state);
    register_c_guild_info_methods(state, table_ref)?;
    register_guild_challenge_globals(lua)?;
    Ok(())
}

fn register_c_guild_info_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    register_guild_identity_methods(state, table_ref)?;
    register_guild_permission_methods(state, table_ref)?;
    register_guild_text_methods(state, table_ref)?;
    table_set_rust_fn_static(state, table_ref, "Invite", guild_invite)?;
    table_set_rust_fn_static(state, table_ref, "Uninvite", guild_uninvite)?;
    table_set_rust_fn_static(state, table_ref, "Promote", guild_promote)?;
    table_set_rust_fn_static(state, table_ref, "Leave", guild_leave)?;
    Ok(())
}

fn register_guild_identity_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, table_ref, "GetClubId", get_club_id)?;
    table_set_rust_fn_static(state, table_ref, "GuildRoster", guild_roster)?;
    table_set_rust_fn_static(state, table_ref, "GetGuildNewsInfo", get_guild_news_info)?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "IsDiscordStreamSeparate",
        is_discord_stream_separate,
    )?;
    table_set_rust_fn_static(state, table_ref, "IsGuildOfficer", is_guild_officer)?;
    Ok(())
}

fn register_guild_permission_methods(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "CanSpeakInGuildChat",
        can_speak_in_guild_chat,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "CanViewOfficerNote",
        can_view_officer_note,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "CanEditOfficerNote",
        can_edit_officer_note,
    )?;
    register_guild_rank_methods(state, table_ref)
}

fn register_guild_rank_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "IsGuildRankAssignmentAllowed",
        is_guild_rank_assignment_allowed,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "SetGuildRankOrder",
        crate::c_api::guild_rank_order::set_guild_rank_order,
    )?;
    Ok(())
}

fn register_guild_text_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, table_ref, "GetMOTD", get_motd)?;
    table_set_rust_fn_static(state, table_ref, "SetMOTD", set_motd)?;
    table_set_rust_fn_static(state, table_ref, "GetInfoText", get_info_text)?;
    table_set_rust_fn_static(state, table_ref, "SetInfoText", set_info_text)?;
    Ok(())
}

fn register_guild_challenge_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetNumGuildChallenges", get_num_guild_challenges)?;
    LuaApiMut::register_function(lua, "GetGuildChallengeInfo", get_guild_challenge_info)?;
    LuaApiMut::register_function(
        lua,
        "IsGuildRankAssignmentAllowed",
        is_guild_rank_assignment_allowed,
    )?;
    Ok(())
}

/// `A_Admin.SetGuildClubId(id?)` — nil or an empty string restores the ID of the scenario.
pub fn admin_set_guild_club_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = Option::<String>::from_stack(state, 1)?.filter(|s| !s.is_empty());
    borrow_state_mut(state)?.world.supplied_guild_club_id = id;
    Ok(0)
}

/// `A_Admin.SetGuildIsOfficer(b?)` — no-arg defaults to true.
pub fn admin_set_guild_is_officer(state: &mut LuaState) -> LuaResult<u32> {
    let v = Option::<bool>::from_stack(state, 1)?.unwrap_or(true);
    borrow_state_mut(state)?.world.guild_is_officer = v;
    Ok(0)
}

/// `A_Admin.SetGuildCanSpeakInChat(b?)` — no-arg defaults to true.
pub fn admin_set_guild_can_speak_in_chat(state: &mut LuaState) -> LuaResult<u32> {
    let v = Option::<bool>::from_stack(state, 1)?.unwrap_or(true);
    borrow_state_mut(state)?.world.guild_can_speak_in_chat = v;
    Ok(0)
}

/// `A_Admin.SetGuildMOTD(text?)` — pass nil to clear.
pub fn admin_set_guild_motd(state: &mut LuaState) -> LuaResult<u32> {
    let text = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    borrow_state_mut(state)?.world.guild_motd = text.clone();
    // INFERRED (R88h257): publish a supplied snapshot after storing it.
    if cfg!(feature = "client-wowforever") {
        let payload = create_string(state, &text);
        dispatch_event_now(state, "GUILD_MOTD", &[payload])?;
        queue_guild_change(&mut *borrow_state_mut(state)?);
    }
    Ok(0)
}

/// `A_Admin.SetGuildInfoText(text?)` — pass nil to clear.
pub fn admin_set_guild_info_text(state: &mut LuaState) -> LuaResult<u32> {
    let text = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    borrow_state_mut(state)?.world.guild_info_text = text;
    // INFERRED (R88h257): supplied details need no further roster request.
    if cfg!(feature = "client-wowforever") {
        dispatch_event_now(state, "GUILD_ROSTER_UPDATE", &[Val::Bool(false)])?;
    }
    Ok(0)
}

/// `A_Admin.SetGuildChallenges(rows?)` — replace `world.guild_challenges`.
/// Each row is a table `{ challengeType, current, max, gold, maxGold }`.
/// Pass nil or an empty table to clear.
pub fn admin_set_guild_challenges(state: &mut LuaState) -> LuaResult<u32> {
    let rows = match Val::from_stack(state, 1)? {
        Val::Table(tref) => read_guild_challenge_rows(state, tref),
        _ => Vec::new(),
    };
    borrow_state_mut(state)?.world.guild_challenges = rows;
    // INFERRED (R88h257): refresh the original challenge consumer after the snapshot.
    if cfg!(feature = "client-wowforever") {
        dispatch_event_now(state, "GUILD_CHALLENGE_UPDATED", &[])?;
    }
    Ok(0)
}

fn read_guild_challenge_rows(state: &mut LuaState, table: GcRef<Table>) -> Vec<GuildChallenge> {
    let len = state
        .gc
        .tables
        .get(table)
        .map(|t| t.array_len())
        .unwrap_or(0);
    let row_refs: Vec<_> = (1..=len)
        .filter_map(|i| match state.gc.tables.get(table)?.get_int(i as i64) {
            Val::Table(row) => Some(row),
            _ => None,
        })
        .collect();
    row_refs
        .into_iter()
        .map(|row| GuildChallenge {
            challenge_type: read_field_int(state, row, "challengeType"),
            current: read_field_int(state, row, "current"),
            max: read_field_int(state, row, "max"),
            gold: read_field_int(state, row, "gold"),
            max_gold: read_field_int(state, row, "maxGold"),
        })
        .collect()
}

fn read_field_int(state: &mut LuaState, row_ref: GcRef<Table>, key: &str) -> i32 {
    let key_str = state.gc.intern_string(key.as_bytes());
    let val = state
        .gc
        .tables
        .get(row_ref)
        .map(|t| t.get_str(key_str, &state.gc.string_arena))
        .unwrap_or(Val::Nil);
    match val {
        Val::Num(n) => n as i32,
        _ => 0,
    }
}
