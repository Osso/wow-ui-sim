//! Guild-state probe globals.
//!
//! Migrates 4 entries off `GLOBAL_FALSE_STUBS`:
//!
//! - `IsInGuild()`                 -> `world.guild_name.is_some()`
//! - `CanReplaceGuildMaster()`     -> `SimState.can_replace_guild_master`
//! - `GetAutoDeclineGuildInvites()` -> `SimState.auto_decline_guild_invites`
//! - `GetGuildRosterShowOffline()` -> `SimState.guild_roster_show_offline`
//! - `CanGuildInvite()`             -> true when the player is in a guild
//! - `CanGuildRemove()`             -> true when the player is in a guild
//! - `CanEditPublicNote()`          -> true when the player is in a guild
//! - `CanEditMOTD()`                -> `world.guild_is_officer` when in a guild
//! - `CanEditGuildInfo()` -> Wrath number1/nil from player guild/rank rights;
//!   other profiles retain the membership/officer probe.
//! - `IsGuildLeader()`              -> `guild_members[0].rank_index == 1` (the
//!   "self is first guild member" hack mirrors `c_club_get_member_info_for_self`).
//! - `CanGuildPromote()` / `CanGuildDemote()` -> true when the player is the
//!   Guild Leader or an Officer (rank_index <= 2 on the simplified model).
//!   `GuildRoster.lua`'s `SetupRankDropdown` calls these unconditionally; if
//!   they're nil the rank radio menu errors out and stays empty.
//! - `QueryGuildRecipes()`          -> fires `GUILD_TRADESKILL_UPDATE` in a guild
//! - `CanViewGuildRecipes(line)`    -> whether the host supplied the line
//! - `QueryGuildNews()`             -> fires `GUILD_NEWS_UPDATE` so the
//!   Communities panel calls `_Update` and seeds at least the MOTD row.
//! - `GuildNewsSort()`              -> fires `GUILD_NEWS_UPDATE` for the same
//!   reason. Real WoW sorts the news list; the sim has no records to sort.
//!
//! Migrates 4 roster-count entries off `GLOBAL_ZERO_STUBS` and supplies the
//! empty guild news count:
//!
//! - `GetNumGuildMembers()`   -> `world.guild_members.len()`
//! - `GetGuildRosterSize()`   -> `world.guild_members.len()`
//! - `GetGuildRosterInfo(i)`  -> synth row from `guild_members[i-1]` +
//!   `guild_ranks[rank_index-1]`
//! - `GetGuildRosterMOTD()`   -> `world.guild_motd`
//! - `GetNumGuildNews()`      -> 0, guild news state is unmodeled

use crate::lua_api::game_data::CLASS_LABELS;
use crate::lua_api::globals::real::legacy_guild_roster;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_string_static,
};
use crate::lua_api::state::SimState;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

const CLASS_FILES: &[&str] = &[
    "WARRIOR",
    "PALADIN",
    "HUNTER",
    "ROGUE",
    "PRIEST",
    "DEATHKNIGHT",
    "SHAMAN",
    "MAGE",
    "WARLOCK",
    "MONK",
    "DRUID",
    "DEMONHUNTER",
    "EVOKER",
];

fn player_class_info(class_index: i32) -> (&'static str, &'static str) {
    let idx = class_index
        .max(1)
        .min(CLASS_LABELS.len() as i32)
        .saturating_sub(1) as usize;
    (CLASS_LABELS[idx], CLASS_FILES[idx])
}

/// INFERRED (R88ce): Quick Join supplies GUIDs, so membership uses exact roster GUIDs.
fn is_guild_member(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let found = borrow_state(state)?
        .world
        .guild_members
        .iter()
        .any(|member| member.guid.as_deref() == Some(guid.as_str()));
    state.push(Val::Bool(found));
    Ok(1)
}

fn is_in_guild(state: &mut LuaState) -> LuaResult<u32> {
    let b = borrow_state(state)?.world.guild_name.is_some();
    state.push(Val::Bool(b));
    Ok(1)
}

fn can_replace_guild_master(state: &mut LuaState) -> LuaResult<u32> {
    let b = borrow_state(state)?.can_replace_guild_master;
    state.push(Val::Bool(b));
    Ok(1)
}

fn get_auto_decline_guild_invites(state: &mut LuaState) -> LuaResult<u32> {
    let b = borrow_state(state)?.auto_decline_guild_invites;
    state.push(Val::Bool(b));
    Ok(1)
}

fn get_guild_roster_show_offline(state: &mut LuaState) -> LuaResult<u32> {
    let b = borrow_state(state)?.guild_roster_show_offline;
    state.push(Val::Bool(b));
    Ok(1)
}

fn can_guild_invite(state: &mut LuaState) -> LuaResult<u32> {
    let b = borrow_state(state)?.world.guild_name.is_some();
    state.push(Val::Bool(b));
    Ok(1)
}

fn can_guild_remove(state: &mut LuaState) -> LuaResult<u32> {
    let b = borrow_state(state)?.world.guild_name.is_some();
    state.push(Val::Bool(b));
    Ok(1)
}

fn can_edit_public_note(state: &mut LuaState) -> LuaResult<u32> {
    let b = borrow_state(state)?.world.guild_name.is_some();
    state.push(Val::Bool(b));
    Ok(1)
}

fn can_edit_guild_details(state: &mut LuaState) -> LuaResult<bool> {
    let world = &borrow_state(state)?.world;
    Ok(world.guild_name.is_some() && world.guild_is_officer)
}

fn can_edit_motd(state: &mut LuaState) -> LuaResult<u32> {
    let b = can_edit_guild_details(state)?;
    state.push(Val::Bool(b));
    Ok(1)
}

fn can_edit_guild_info(state: &mut LuaState) -> LuaResult<u32> {
    if can_edit_guild_details(state)? {
        state.push(Val::Bool(true));
    } else {
        state.push(Val::Nil);
    }
    Ok(1)
}

pub(super) fn self_rank_index(state: &mut LuaState) -> LuaResult<Option<i32>> {
    let world = &borrow_state(state)?.world;
    if world.guild_name.is_none() {
        return Ok(None);
    }
    Ok(world.guild_members.first().map(|m| m.rank_index))
}

fn is_guild_leader(state: &mut LuaState) -> LuaResult<u32> {
    let b = player_leads_guild(state)?;
    state.push(Val::Bool(b));
    Ok(1)
}

pub(crate) fn player_leads_guild(state: &mut LuaState) -> LuaResult<bool> {
    Ok(self_rank_index(state)?.is_some_and(|rank| rank == 1))
}

fn can_guild_promote(state: &mut LuaState) -> LuaResult<u32> {
    let b = self_rank_index(state)?.is_some_and(|r| r <= 2);
    state.push(Val::Bool(b));
    Ok(1)
}

fn can_guild_demote(state: &mut LuaState) -> LuaResult<u32> {
    let b = self_rank_index(state)?.is_some_and(|r| r <= 2);
    state.push(Val::Bool(b));
    Ok(1)
}

/// INFERRED: the answer to the request is `GUILD_TRADESKILL_UPDATE`. The lines are in `crafting.guild_recipe_lines`.
fn query_guild_recipes(state: &mut LuaState) -> LuaResult<u32> {
    if borrow_state(state)?.world.guild_name.is_some() {
        dispatch_event_now(state, "GUILD_TRADESKILL_UPDATE", &[])?;
    }
    Ok(0)
}

/// `QueryGuildEventLog()` — retail asks the server for the guild event log
/// and fires `GUILD_EVENT_LOG_UPDATE` when it arrives. The sim has the log
/// in-memory, so dispatch the event synchronously to drive
/// `CommunitiesGuildLogFrame_Update`.
fn query_guild_event_log(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "GUILD_EVENT_LOG_UPDATE", &[])?;
    Ok(0)
}

fn get_num_guild_events(state: &mut LuaState) -> LuaResult<u32> {
    let n = borrow_state(state)?.world.guild_events.len() as f64;
    state.push(Val::Num(n));
    Ok(1)
}

/// `GetGuildEventInfo(index)` — returns
/// `(type, player1, player2, rank, year, month, day, hour)`. Out-of-range
/// indices push 8 nils.
fn get_guild_event_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let zero_based = match usize::try_from(index.saturating_sub(1)) {
        Ok(i) => i,
        Err(_) => return push_nil_event_row(state),
    };
    let event = {
        let st = borrow_state(state)?;
        st.world.guild_events.get(zero_based).cloned()
    };
    let Some(event) = event else {
        return push_nil_event_row(state);
    };
    let event_type = create_string(state, &event.event_type);
    let player1 = create_string(state, &event.player1);
    state.push(event_type);
    state.push(player1);
    match event.player2 {
        Some(name) => {
            let v = create_string(state, &name);
            state.push(v);
        }
        None => state.push(Val::Nil),
    }
    match event.rank_name {
        Some(rank) => {
            let v = create_string(state, &rank);
            state.push(v);
        }
        None => state.push(Val::Nil),
    }
    state.push(Val::Num(event.year as f64));
    state.push(Val::Num(event.month as f64));
    state.push(Val::Num(event.day as f64));
    state.push(Val::Num(event.hour as f64));
    Ok(8)
}

fn push_nil_event_row(state: &mut LuaState) -> LuaResult<u32> {
    for _ in 0..8 {
        state.push(Val::Nil);
    }
    Ok(8)
}

fn query_guild_news(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    {
        let sim = &mut *borrow_state_mut(state)?;
        let now = sim.clock_elapsed().as_secs_f64();
        let last_request = &mut sim.guild_news_last_request;
        if !super::guild_info::guild_request_allowed(last_request, now, 900.0) {
            return Ok(0);
        }
    }
    dispatch_event_now(state, "GUILD_NEWS_UPDATE", &[])?;
    Ok(0)
}

/// `GuildNewsSort(sortMode)` — sorts the guild news list and fires
/// `GUILD_NEWS_UPDATE` so panels re-populate. The sim has no guild news
/// records so there's nothing to sort, but the event fire is what
/// `CommunitiesGuildNewsFrame_OnShow` relies on to call `_Update` and seed
/// at least the MOTD entry into the data provider.
fn guild_news_sort(state: &mut LuaState) -> LuaResult<u32> {
    let mode = Option::<f64>::from_stack(state, 1)?;
    borrow_state_mut(state)?.world.guild_news_sorted = mode.is_some_and(|mode| mode != 0.0);
    dispatch_event_now(state, "GUILD_NEWS_UPDATE", &[])?;
    Ok(0)
}

#[cfg(not(feature = "client-wrath"))]
pub(super) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    builder.set_function("SetGuildRecipeLine", set_recipe_line)
}

/// `A_Admin.SetGuildRecipeLine(skillLineID, available)`: whether the guild has recipes of the line.
#[cfg(not(feature = "client-wrath"))]
fn set_recipe_line(state: &mut LuaState) -> LuaResult<u32> {
    let skill_line_id = i32::from_stack(state, 1)?;
    let is_available = bool::from_stack(state, 2)?;
    let lines = &mut borrow_state_mut(state)?.crafting.guild_recipe_lines;
    if is_available {
        lines.insert(skill_line_id);
    } else {
        lines.remove(&skill_line_id);
    }
    Ok(0)
}

/// INFERRED: a line without recipes of the guild, and an argument that is no line, give false.
fn can_view_guild_recipes(state: &mut LuaState) -> LuaResult<u32> {
    let skill_line_id = Option::<i32>::from_stack(state, 1).unwrap_or(None);
    let can_view = skill_line_id.is_some_and(|id| {
        borrow_state(state).is_ok_and(|sim| sim.crafting.guild_recipe_lines.contains(&id))
    });
    state.push(Val::Bool(can_view));
    Ok(1)
}

/// `GetNumGuildMembers()` returns (total, online). VERIFIED on Retail and
/// Forever (clean-room 98), INFERRED on PTR. The classic clients keep a third
/// online-and-mobile count; their native return count is UNKNOWN.
fn get_num_guild_members(state: &mut LuaState) -> LuaResult<u32> {
    let (total, online) = {
        let sim = borrow_state(state)?;
        let total = sim.world.guild_members.len() as f64;
        let online = sim
            .world
            .guild_members
            .iter()
            .filter(|member| member.online)
            .count() as f64;
        (total, online)
    };
    state.push(Val::Num(total));
    state.push(Val::Num(online));
    use crate::client_profile::{ACTIVE, ClientProfile};
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        return Ok(2);
    }
    state.push(Val::Num(0.0));
    Ok(3)
}

/// `GetGuildRosterSize()` — single-value variant. Retail returns the total
/// roster size (including offline members).
fn get_guild_roster_size(state: &mut LuaState) -> LuaResult<u32> {
    let n = borrow_state(state)?.world.guild_members.len() as f64;
    state.push(Val::Num(n));
    Ok(1)
}

fn get_num_guild_news(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.world.guild_news.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// INFERRED: sticky flag is numeric (1 = sticky, 0 = not) per the
/// `Blizzard_Communities/GuildNews.lua` menu buttons. Mutates the supplied row.
fn guild_news_set_sticky(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let sticky = i32::from_stack(state, 2)? != 0;
    if let Ok(i) = usize::try_from(index.saturating_sub(1)) {
        let mut sim = borrow_state_mut(state)?;
        if let Some(row) = sim.world.guild_news.get_mut(i) {
            row.sticky = sticky;
        }
    }
    Ok(0)
}

struct GuildGroup {
    is_guild_group: bool,
    present: usize,
    required: usize,
}

/// A guild group is a group inside an instance with enough members of the player's guild. The player
/// counts too (warcraft.wiki.gg `InGuildParty` and "Guild group").
fn guild_group(sim: &SimState) -> GuildGroup {
    let in_group = sim.party_group_active && !sim.party_members.is_empty();
    let is_guild_mate =
        |name: &str| (sim.world.guild_members.iter()).any(|member| member.name == name);
    let present = if in_group && sim.world.guild_name.is_some() {
        let others = sim.party_members.iter();
        1 + others.filter(|member| is_guild_mate(&member.name)).count()
    } else {
        0
    };
    let required = required_guild_members(sim);
    GuildGroup {
        is_guild_group: sim.world.in_instance && present >= required,
        present,
        required,
    }
}

/// 3 in a dungeon or a scenario, the whole team in an arena, 10 in a raid for 40 players, and 80% of
/// another raid or battleground.
fn required_guild_members(sim: &SimState) -> usize {
    let group_size = sim.party_members.len() + 1;
    if sim.world.instance_type == "arena" {
        return group_size;
    }
    let max_players = usize::try_from(sim.world.instance_max_players).unwrap_or(0);
    let size = if sim.world.instance_is_dynamic {
        group_size
    } else {
        max_players.max(group_size)
    };
    match size {
        ..=5 => 3,
        40 => 10,
        _ => (size * 4).div_ceil(5),
    }
}

/// The multiplier is 1: the guild experience bonus is not modeled.
fn in_guild_party(state: &mut LuaState) -> LuaResult<u32> {
    let group = guild_group(&*borrow_state(state)?);
    state.push(Val::Bool(group.is_guild_group));
    state.push(Val::Num(group.present as f64));
    state.push(Val::Num(group.required as f64));
    state.push(Val::Num(1.0));
    Ok(4)
}

/// VERIFIED on Mists and Retail (answer 537, part 4): the request has no limit, and each reply sends
/// the event, also with the same value.
fn request_guild_party_state(state: &mut LuaState) -> LuaResult<u32> {
    let event = "GUILD_PARTY_STATE_UPDATED";
    crate::lua_api::timer_layout::defer_rust_event(state, reply_guild_party_state, event)?;
    Ok(0)
}

fn reply_guild_party_state(state: &mut LuaState) -> LuaResult<u32> {
    let is_guild_group = guild_group(&*borrow_state(state)?).is_guild_group;
    let arguments = [Val::Bool(is_guild_group)];
    dispatch_event_now(state, "GUILD_PARTY_STATE_UPDATED", &arguments)?;
    Ok(0)
}

/// INFERRED: in a guild and in an active party/raid group.
fn is_in_guild_group(state: &mut LuaState) -> LuaResult<u32> {
    let result = {
        let sim = borrow_state(state)?;
        sim.world.guild_name.is_some() && sim.party_group_active && !sim.party_members.is_empty()
    };
    state.push(Val::Bool(result));
    Ok(1)
}

fn get_num_guild_perks(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.world.guild_perks.len() as f64;
    state.push(Val::Num(count));
    Ok(1)
}

/// INFERRED R88g3 (native evidence pending): returns perk name, spell ID and icon.
fn get_guild_perk_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let perk = match usize::try_from(i64::from(index) - 1) {
        Ok(position) => borrow_state(state)?
            .world
            .guild_perks
            .get(position)
            .copied(),
        Err(_) => None,
    };
    let found = perk.and_then(|perk| {
        let (name, _, icon) = super::spellbook_data::spell_metadata(perk.spell_id)?;
        Some((perk, name, icon))
    });
    let Some((perk, name, icon)) = found else {
        for _ in 0..3 {
            state.push(Val::Nil);
        }
        return Ok(3);
    };
    let name = create_string(state, name);
    state.push(name);
    state.push(Val::Num(f64::from(perk.spell_id)));
    state.push(Val::Num(f64::from(icon)));
    // Mists LevelUpDisplay.lua:450 reads the guild level that unlocks the perk.
    if cfg!(feature = "client-mists") {
        state.push(Val::Num(f64::from(perk.level)));
        return Ok(4);
    }
    Ok(3)
}

/// `GetGuildRosterMOTD()` — guild Message of the Day, empty string when unset.
fn get_guild_roster_motd(state: &mut LuaState) -> LuaResult<u32> {
    let motd = borrow_state(state)?.world.guild_motd.clone();
    let val = create_string(state, &motd);
    state.push(val);
    Ok(1)
}

/// `GetGuildRosterInfo(index)` — Retail/Forever include the roster GUID at return 17.
/// The sim synthesizes the remaining fields from the player's level/class and defaults.
fn get_guild_roster_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let Ok(zero_based) = usize::try_from(index.saturating_sub(1)) else {
        return push_nil_roster_row(state);
    };
    let maybe_row = {
        let st = borrow_state(state)?;
        build_roster_row(&st, zero_based)
    };
    let Some(row) = maybe_row else {
        return push_nil_roster_row(state);
    };

    push_roster_row_values(state, &row);
    Ok(guild_roster_info_field_count())
}

fn guild_roster_info_field_count() -> u32 {
    match crate::client_profile::ACTIVE {
        crate::client_profile::ClientProfile::Retail
        | crate::client_profile::ClientProfile::WowForever => 17,
        _ => 16,
    }
}

fn push_roster_row_values(state: &mut LuaState, row: &RosterRow) {
    let name = create_string(state, &row.name);
    let rank = create_string(state, &row.rank_name);
    let class_label = create_string_static(state, row.class_label);
    let class_file = create_string_static(state, row.class_file);
    let empty = create_string_static(state, "");

    state.push(name); // 1: name
    state.push(rank); // 2: rankName
    state.push(Val::Num(row.rank_index)); // 3: rankIndex
    state.push(Val::Num(row.level)); // 4: level
    state.push(class_label); // 5: class
    state.push(empty); // 6: zone
    let note = create_string(state, &row.note);
    let officer_note = create_string(state, &row.officer_note);
    state.push(note); // 7: note
    state.push(officer_note); // 8: officernote
    state.push(Val::Bool(row.online)); // 9: online
    // Wrath status is the AFK or DND text; empty shows "Online" (FriendsFrame.lua).
    let status = if cfg!(feature = "client-wrath") {
        empty
    } else {
        Val::Num(0.0)
    };
    state.push(status); // 10: status
    state.push(class_file); // 11: classFileName
    state.push(Val::Num(0.0)); // 12: achievementPoints
    state.push(Val::Num(0.0)); // 13: achievementRank
    state.push(Val::Bool(false)); // 14: isMobile
    state.push(Val::Bool(false)); // 15: isSoREligible
    state.push(Val::Num(0.0)); // 16: standingID
    push_roster_guid(state, row);
}

fn push_roster_guid(state: &mut LuaState, row: &RosterRow) {
    if guild_roster_info_field_count() != 17 {
        return;
    }
    let guid = row
        .guid
        .as_deref()
        .map(|guid| create_string(state, guid))
        .unwrap_or(Val::Nil);
    state.push(guid);
}

struct RosterRow {
    name: String,
    rank_name: String,
    rank_index: f64,
    level: f64,
    class_label: &'static str,
    class_file: &'static str,
    note: String,
    officer_note: String,
    online: bool,
    guid: Option<String>,
}

fn build_roster_row(st: &crate::lua_api::state::SimState, zero_based: usize) -> Option<RosterRow> {
    let member = legacy_guild_roster::listed_member(&st.world, zero_based)?;
    let rank_name = st
        .world
        .guild_ranks
        .get((member.rank_index.saturating_sub(1)).max(0) as usize)
        .map(|r| r.name.clone())
        .unwrap_or_else(|| "Member".into());
    let (class_label, class_file) = player_class_info(st.player.class_index);
    let notes = st.world.guild_member_notes.get(&member.name).cloned();
    let notes = notes.unwrap_or_default();
    Some(RosterRow {
        note: notes.public,
        officer_note: notes.officer,
        name: member.name.clone(),
        rank_name,
        rank_index: member.rank_index as f64 - 1.0,
        level: st.player.level as f64,
        class_label,
        class_file,
        online: member.online,
        guid: member.guid.clone(),
    })
}

fn push_nil_roster_row(state: &mut LuaState) -> LuaResult<u32> {
    for _ in 0..guild_roster_info_field_count() {
        state.push(Val::Nil);
    }
    Ok(guild_roster_info_field_count())
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_guild_membership_queries(lua)?;
    register_guild_permission_queries(lua)?;
    register_guild_event_queries(lua)?;
    register_guild_roster_queries(lua)?;
    Ok(())
}

#[cfg(community_api)]
fn display_guild_info(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::{borrow_state, create_string};
    let (name, count, details) = {
        let sim = borrow_state(state)?;
        if !sim.player.present {
            return Ok(0);
        }
        let Some(name) = sim.world.guild_name.clone() else {
            return Ok(0);
        };
        (
            name,
            sim.world.guild_num_members,
            sim.world.guild_info_details,
        )
    };
    let name = create_string(state, &name);
    publish_guild_info_line(state, "GUILD_NAME_TEMPLATE", &[name])?;
    if let Some([month, day, year, accounts]) = details {
        let args = [month, day, year, count, accounts].map(|number| Val::Num(f64::from(number)));
        publish_guild_info_line(state, "GUILD_INFO_TEMPLATE", &args)?;
    }
    Ok(0)
}

#[cfg(community_api)]
fn publish_guild_info_line(state: &mut LuaState, template: &str, args: &[Val]) -> LuaResult<()> {
    use crate::lua_api::methods::{call_function_state, table_get};
    let formatter = table_get(state, Val::Table(state.global), "format");
    let template = table_get(state, Val::Table(state.global), template);
    let mut values = vec![template];
    values.extend_from_slice(args);
    let message = call_function_state(state, formatter, &values)?;
    super::channel_verbs::publish_chat_list_message(state, "CHAT_MSG_SYSTEM", message, 0, "")
}

fn register_guild_membership_queries(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "IsInGuild", is_in_guild)?;
    #[cfg(community_api)]
    LuaApiMut::register_function(lua, "GuildInfo", display_guild_info)?;
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        LuaApiMut::register_function(lua, "GetNumGuildPerks", get_num_guild_perks)?;
        LuaApiMut::register_function(lua, "GetGuildPerkInfo", get_guild_perk_info)?;
        LuaApiMut::register_function(lua, "IsGuildMember", is_guild_member)?;
    }
    LuaApiMut::register_function(lua, "CanReplaceGuildMaster", can_replace_guild_master)?;
    LuaApiMut::register_function(
        lua,
        "GetAutoDeclineGuildInvites",
        get_auto_decline_guild_invites,
    )?;
    LuaApiMut::register_function(
        lua,
        "GetGuildRosterShowOffline",
        get_guild_roster_show_offline,
    )?;
    Ok(())
}

fn register_guild_permission_queries(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "CanGuildInvite", can_guild_invite)?;
    LuaApiMut::register_function(lua, "CanGuildRemove", can_guild_remove)?;
    LuaApiMut::register_function(lua, "CanEditPublicNote", can_edit_public_note)?;
    LuaApiMut::register_function(lua, "CanEditMOTD", can_edit_motd)?;
    // Retail Blizzard_Calendar.lua:2215 and 4181 and the Classic and Wrath
    // Blizzard_Calendar.lua consume this legacy global.
    LuaApiMut::register_function(
        lua,
        "CanEditGuildEvent",
        crate::c_api::c_calendar::can_edit_guild_event,
    )?;
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        super::real::wrath_guild_info::register_all(lua)?;
        super::real::wrath_guild_bank::register_all(lua)?;
    } else {
        LuaApiMut::register_function(lua, "CanEditGuildInfo", can_edit_guild_info)?;
        LuaApiMut::register_function(
            lua,
            "ViewGuildRecipes",
            super::missing_surface::professions::view_guild_recipes,
        )?;
    }
    LuaApiMut::register_function(lua, "CanGuildPromote", can_guild_promote)?;
    LuaApiMut::register_function(lua, "CanGuildDemote", can_guild_demote)?;
    LuaApiMut::register_function(lua, "IsGuildLeader", is_guild_leader)?;
    LuaApiMut::register_function(lua, "QueryGuildRecipes", query_guild_recipes)?;
    LuaApiMut::register_function(lua, "CanViewGuildRecipes", can_view_guild_recipes)?;
    Ok(())
}

fn register_guild_event_queries(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "QueryGuildNews", query_guild_news)?;
    LuaApiMut::register_function(lua, "GuildNewsSort", guild_news_sort)?;
    LuaApiMut::register_function(lua, "QueryGuildEventLog", query_guild_event_log)?;
    LuaApiMut::register_function(lua, "GetNumGuildEvents", get_num_guild_events)?;
    LuaApiMut::register_function(lua, "GetGuildEventInfo", get_guild_event_info)?;
    LuaApiMut::register_function(lua, "GetNumGuildNews", get_num_guild_news)?;
    Ok(())
}

fn register_guild_roster_queries(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetNumGuildMembers", get_num_guild_members)?;
    LuaApiMut::register_function(lua, "GetGuildRosterSize", get_guild_roster_size)?;
    LuaApiMut::register_function(lua, "GetGuildRosterMOTD", get_guild_roster_motd)?;
    LuaApiMut::register_function(lua, "GetGuildRosterInfo", get_guild_roster_info)?;
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        LuaApiMut::register_function(lua, "InGuildParty", in_guild_party)?;
        LuaApiMut::register_function(lua, "RequestGuildPartyState", request_guild_party_state)?;
        LuaApiMut::register_function(lua, "IsInGuildGroup", is_in_guild_group)?;
        LuaApiMut::register_function(lua, "GuildNewsSetSticky", guild_news_set_sticky)?;
    }
    Ok(())
}
