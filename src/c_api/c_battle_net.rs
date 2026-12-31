//! `C_BattleNet` probe surface backed by `SimState.bnet_friends`.
//!
//! Migrates 5 entries off the namespace stub tables:
//!
//! - `C_BattleNet.GetNumFriends()` — Wrath only; returns the count of seeded bnet
//!   friends.
//! - `C_BattleNet.GetFriendAccountInfo(friendIndex, [wowAccountGUID])`
//!   — returns a `BNetAccountInfo` table for a 1-based friend index,
//!   or nil when out of range. The optional `wowAccountGUID` parameter
//!   is accepted but ignored (retail uses it to pick among multiple game
//!   accounts; we always return the first game-account entry).
//! - `C_BattleNet.GetAccountInfoByGUID(guid)` — returns a `BNetAccountInfo`
//!   table for the friend with the given character or bnet account GUID, or
//!   nil when unknown.
//! - `C_BattleNet.GetGameAccountInfoByGUID(wowAccountGUID)` — returns a
//!   `BNetGameAccountInfo` table for the game account matching the given
//!   WoW account GUID, or nil when unknown.
//! - `C_BattleNet.GetFriendNumGameAccounts(friendIndex)` — returns the
//!   number of game accounts for a 1-based friend index, or 0 when out
//!   of range.

use crate::c_api::c_friend_list::bnet_friend_at;
#[cfg(feature = "client-wrath")]
use crate::c_api::c_friend_list::bnet_friends_in_display_order;
use crate::c_api::helpers::{ensure_namespace, parse_numeric_string};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
#[cfg(feature = "bnet-friend-social")]
use crate::lua_api::methods::{table_set_num, val_to_string};
#[cfg(feature = "bnet-friend-social")]
use crate::lua_api::state_types::BnetFriendInvite;
use crate::lua_api::state_types::{BnetFriend, BnetGameAccount};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static, val_to_i32};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

#[cfg(any(modern_retail_api, classic_client_api, feature = "client-wrath"))]
pub(crate) mod blocked;
#[cfg(any(feature = "bnet-chat", feature = "client-wrath"))]
pub(crate) mod outgoing;

type BattleNetTable = GcRef<Table>;

/// Local account presence commands. Remote presence propagation is unmodeled.
/// One status value, so AFK and DND are never both true. VERIFIED on Retail (clean-room answer
/// 191); INFERRED on the other clients.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Presence {
    #[default]
    Available,
    Afk,
    Dnd,
}

pub(crate) fn register_c_battle_net_surface(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_BattleNet")?;
    register_texture_methods(state, table_ref)?;
    #[cfg(feature = "bnet-presence")]
    register_presence_methods(state, table_ref)?;
    #[cfg(feature = "bnet-chat")]
    outgoing::register(state, table_ref)?;
    register_friend_query_methods(state, table_ref)?;
    #[cfg(modern_retail_api)]
    register_profile_battle_net_methods(state, table_ref)?;
    Ok(())
}

#[cfg(modern_retail_api)]
fn register_profile_battle_net_methods(
    state: &mut LuaState,
    table_ref: BattleNetTable,
) -> LuaResult<()> {
    // Pinned Forever BattleNetDocumentation.lua:303 declares `SendGameData`.
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    table_set_rust_fn_static(
        state,
        table_ref,
        "SendGameData",
        super::addon_messages::send_game_data,
    )?;
    #[cfg(modern_retail_api)]
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        table_set_rust_fn_static(state, table_ref, "SetBlocked", blocked::set_blocked)?;
    }
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever
        || crate::client_profile::ACTIVE_INTERFACE_VERSION >= 120100
    {
        register_account_feature_methods(state, table_ref)?;
    }
    Ok(())
}

#[cfg(feature = "bnet-presence")]
fn register_presence_methods(state: &mut LuaState, table_ref: BattleNetTable) -> LuaResult<()> {
    table_set_rust_fn_static(state, table_ref, "SetAFK", |s| {
        set_presence(s, Presence::Afk)
    })?;
    table_set_rust_fn_static(state, table_ref, "SetDND", |s| {
        set_presence(s, Presence::Dnd)
    })
}

/// `SetAFK(isAFK = true)` and `SetDND(isDND = true)`. To clear a status that is not set does nothing.
/// INFERRED: `BN_INFO_CHANGED` follows a change, not a repeated value.
pub(crate) fn set_presence(state: &mut LuaState, status: Presence) -> LuaResult<u32> {
    let enable = Option::<bool>::from_stack(state, 1)?.unwrap_or(true);
    let previous = borrow_state(state)?.bnet_presence;
    let next = match enable {
        true => status,
        false if previous == status => Presence::Available,
        false => previous,
    };
    if next != previous {
        borrow_state_mut(state)?.bnet_presence = next;
        queue_account_event(state, "BN_INFO_CHANGED")?;
    }
    Ok(0)
}

/// An event about the local account; it has no account ID.
fn queue_account_event(state: &mut LuaState, name: &str) -> LuaResult<()> {
    borrow_state_mut(state)?.events.push(crate::event::Event {
        name: name.to_string(),
        args: Vec::new(),
    });
    Ok(())
}

/// Records an outgoing in-game friend request once per character name.
/// The server decides whether it is accepted; the simulator does not fabricate acceptance.
pub(crate) fn record_title_friend_request(sim: &mut crate::lua_api::state::SimState, name: &str) {
    let name = name.trim();
    let already_sent = sim
        .title_friend_requests
        .iter()
        .any(|sent| sent.eq_ignore_ascii_case(name));
    if !name.is_empty() && !already_sent {
        sim.title_friend_requests.push(name.to_string());
    }
}

fn register_texture_methods(state: &mut LuaState, table_ref: BattleNetTable) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "AreHighResTexturesInstalled",
        c_bnet_are_high_res_textures_installed,
    )?;
    // INFERRED: installed high-res textures toggle in place; otherwise the
    // client must download them and reload.
    // Mists Settings_Shared/Classic/GraphicsOverrides.lua:99 calls it too.
    #[cfg(any(feature = "bnet-friend-social", feature = "client-mists"))]
    table_set_rust_fn_static(
        state,
        table_ref,
        "CanToggleHighResTexturesWithoutClientReload",
        c_bnet_are_high_res_textures_installed,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "InstallHighResTextures",
        c_bnet_install_high_res_textures,
    )
}

fn register_friend_query_methods(state: &mut LuaState, table_ref: BattleNetTable) -> LuaResult<()> {
    #[cfg(feature = "bnet-friend-social")]
    register_friend_social_queries(state, table_ref)?;
    register_friend_account_queries(state, table_ref)?;
    register_documented_friend_methods(state, table_ref)?;
    register_friend_game_account_queries(state, table_ref)
}

#[cfg(feature = "bnet-friend-social")]
fn register_friend_social_queries(
    state: &mut LuaState,
    table_ref: BattleNetTable,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetFriendInviteInfo",
        c_bnet_get_friend_invite_info,
    )?;
    register_patch_12_1_friend_query_methods(state, table_ref)
}

fn register_friend_account_queries(
    state: &mut LuaState,
    table_ref: BattleNetTable,
) -> LuaResult<()> {
    let methods: [(&str, rilua::RustFn); 3] = [
        ("InviteFriend", c_bnet_invite_friend),
        ("GetFriendAccountInfo", c_bnet_get_friend_account_info),
        ("GetAccountInfoByGUID", c_bnet_get_account_info_by_guid),
    ];
    for (name, method) in methods {
        table_set_rust_fn_static(state, table_ref, name, method)?;
    }
    Ok(())
}

fn register_friend_game_account_queries(
    state: &mut LuaState,
    table_ref: BattleNetTable,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetGameAccountInfoByGUID",
        c_bnet_get_game_account_info_by_guid,
    )?;
    #[cfg(feature = "client-wrath")]
    register_wrath_friend_counts(state, table_ref)?;
    Ok(())
}

/// The other clients count with `GetFriendNumGameAccounts` and `BNGetNumFriends`. No
/// function list exists for Wrath, so its names stay.
#[cfg(feature = "client-wrath")]
fn register_wrath_friend_counts(state: &mut LuaState, table_ref: BattleNetTable) -> LuaResult<()> {
    let methods: [(&str, rilua::RustFn); 2] = [
        ("GetNumFriends", c_bnet_get_num_friends),
        ("GetFriendNumAccounts", c_bnet_get_friend_num_accounts),
    ];
    for (name, method) in methods {
        table_set_rust_fn_static(state, table_ref, name, method)?;
    }
    Ok(())
}

#[cfg(feature = "bnet-friend-social")]
fn register_patch_12_1_friend_query_methods(
    state: &mut LuaState,
    table_ref: BattleNetTable,
) -> LuaResult<()> {
    super::c_battle_net_friend_search::register(state, table_ref)?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetCustomTitleFriendName",
        c_bnet_get_custom_title_friend_name,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "SetCustomTitleFriendName",
        c_bnet_set_custom_title_friend_name,
    )?;
    table_set_rust_fn_static(state, table_ref, "SetFriendTags", c_bnet_set_friend_tags)?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "SendVerifiedBattleNetFriendInvite",
        c_bnet_send_verified_battle_net_friend_invite,
    )?;
    // Retail UnitPopupSharedButtonMixins.lua:3755.
    table_set_rust_fn_static(
        state,
        table_ref,
        "BNCheckBattleTagInviteToRecentAlly",
        crate::lua_api::globals::real::battle_net_friends::battle_tag_checks::check_recent_ally,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "BNCheckTitleFriendInviteToUnit",
        c_bnet_check_title_friend_invite_to_unit,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "SetAppearOffline",
        c_bnet_set_appear_offline,
    )
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn register_account_feature_methods(
    state: &mut LuaState,
    table_ref: BattleNetTable,
) -> LuaResult<()> {
    let methods: [(&str, fn(&mut LuaState) -> LuaResult<u32>); 5] = [
        ("AreFriendTagsEnabled", are_friend_tags_enabled),
        (
            "AreTitleFriendCustomNamesEnabled",
            are_title_friend_custom_names_enabled,
        ),
        ("AreTitleFriendsEnabled", are_title_friends_enabled),
        ("IsBattleNetFriendsListEnabled", is_friends_list_enabled),
        ("IsBattleNetFriendsListSupported", is_friends_list_supported),
    ];
    for (name, method) in methods {
        table_set_rust_fn_static(state, table_ref, name, method)?;
    }
    #[cfg(modern_retail_api)]
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        register_invite_text_features(state, table_ref)?;
    }
    Ok(())
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn register_invite_text_features(state: &mut LuaState, table: BattleNetTable) -> LuaResult<()> {
    // 70707 BattleNetDocumentation.lua:29,179.
    table_set_rust_fn_static(
        state,
        table,
        "AreRealIDFriendsEnabled",
        are_real_id_friends_enabled,
    )?;
    table_set_rust_fn_static(
        state,
        table,
        "GetFriendLevelFromInviteText",
        friend_level_from_text,
    )
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn are_real_id_friends_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.player_bnet_info.is_real_id_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn friend_level_from_text(state: &mut LuaState) -> LuaResult<u32> {
    let text = String::from_stack(state, 1)?;
    // INFERRED precedence (R88h156); 70707 BattleNetSharedDocumentation.lua:13–15.
    let level = if text.contains('@') {
        2
    } else if text.contains('#') {
        1
    } else {
        3
    };
    state.push(Val::Num(f64::from(level)));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn are_friend_tags_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.bnet_account_features.friend_tags;
    state.push(Val::Bool(enabled));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn are_title_friend_custom_names_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?
        .bnet_account_features
        .title_friend_custom_names;
    state.push(Val::Bool(enabled));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn are_title_friends_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.bnet_account_features.title_friends;
    state.push(Val::Bool(enabled));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn is_friends_list_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?
        .bnet_account_features
        .friends_list_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn is_friends_list_supported(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?
        .bnet_account_features
        .friends_list_supported;
    state.push(Val::Bool(enabled));
    Ok(1)
}

#[cfg(feature = "bnet-friend-social")]
fn c_bnet_check_title_friend_invite_to_unit(state: &mut LuaState) -> LuaResult<u32> {
    // The simulator has no title-friend unit-invite service. Keep the callable
    // probe deterministic and model-backed instead of a Lua inert default.
    state.push(Val::Bool(false));
    Ok(1)
}

#[cfg(feature = "bnet-friend-social")]
fn c_bnet_set_appear_offline(state: &mut LuaState) -> LuaResult<u32> {
    let appear_offline = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.bnet_appear_offline = appear_offline;
    Ok(0)
}

#[cfg(feature = "bnet-friend-social")]
fn c_bnet_get_custom_title_friend_name(state: &mut LuaState) -> LuaResult<u32> {
    let friend_index = integer_argument(state, 1)?;
    let name = {
        let sim = borrow_state(state)?;
        bnet_friend_at(&sim, friend_index)
            .and_then(|friend| friend.custom_title_friend_name.clone())
    };
    match name {
        Some(name) => {
            let name = create_string(state, &name);
            state.push(name);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

#[cfg(feature = "bnet-friend-social")]
fn c_bnet_set_custom_title_friend_name(state: &mut LuaState) -> LuaResult<u32> {
    let friend_index = integer_argument(state, 1)?;
    let name = Option::<String>::from_stack(state, 2)?;
    if let Some(friend) = friend_mut_by_index(&mut *borrow_state_mut(state)?, friend_index) {
        friend.custom_title_friend_name = name.filter(|name| !name.trim().is_empty());
    }
    Ok(0)
}

#[cfg(feature = "bnet-friend-social")]
fn c_bnet_set_friend_tags(state: &mut LuaState) -> LuaResult<u32> {
    let friend_index = integer_argument(state, 1)?;
    let tags = string_array_from_lua_table(state, crate::lua_bridge::stack_val(state, 2));
    if let Some(friend) = friend_mut_by_index(&mut *borrow_state_mut(state)?, friend_index) {
        friend.friend_tags = tags;
    }
    Ok(0)
}

#[cfg(feature = "bnet-friend-social")]
fn c_bnet_get_friend_invite_info(state: &mut LuaState) -> LuaResult<u32> {
    let invite_index = integer_argument(state, 1)?;
    let invite = {
        let sim = borrow_state(state)?;
        sim.bnet_friend_invites
            .get(friend_index_to_offset(invite_index))
            .cloned()
    };
    match invite {
        Some(invite) => {
            let table = push_friend_invite_info_table(state, &invite);
            state.push(table);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

/// INFERRED outgoing legacy request: do not manufacture an incoming invite
/// or an accepted friend. AddFriendTemplates.lua:204–216 ignores the return.
#[cfg(modern_retail_api)]
pub(crate) fn send_friend_request(state: &mut LuaState) -> LuaResult<u32> {
    let recipient = String::from_stack(state, 1)?;
    let message = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    let mut sim = borrow_state_mut(state)?;
    let account = &sim.player_bnet_info;
    let valid = (account.is_real_id_enabled && recipient.contains('@'))
        || (account.battle_tag.is_some() && recipient.contains('#'));
    if !valid || !sim.bnet_connection.features_enabled || !sim.bnet_connection.connected {
        return Ok(0);
    }
    if !sim
        .bnet_outgoing_friend_requests
        .iter()
        .any(|(name, _)| name.eq_ignore_ascii_case(&recipient))
    {
        sim.bnet_outgoing_friend_requests.push((recipient, message));
    }
    Ok(0)
}

#[cfg(feature = "bnet-friend-social")]
fn c_bnet_send_verified_battle_net_friend_invite(state: &mut LuaState) -> LuaResult<u32> {
    // Deprecated_BattleNet.lua:26 calls it without a name, after a BattleTag check.
    let Some(raw_name) = Option::<String>::from_stack(state, 1)? else {
        return crate::lua_api::globals::real::battle_net_friends::battle_tag_checks::send_verified(
            state,
        );
    };
    let battle_tag = raw_name.trim();
    if battle_tag.is_empty() {
        return Ok(0);
    }

    let mut sim = borrow_state_mut(state)?;
    if sim
        .bnet_friend_invites
        .iter()
        .any(|invite| is_same_bnet_invite(invite, battle_tag))
    {
        return Ok(0);
    }

    let invite_id = next_bnet_invite_id(&sim.bnet_friend_invites);
    sim.bnet_friend_invites
        .push(pending_bnet_friend_invite(battle_tag, invite_id));
    Ok(0)
}

#[cfg(feature = "bnet-friend-social")]
fn friend_index_to_offset(friend_index: i32) -> usize {
    usize::try_from(friend_index - 1).unwrap_or(usize::MAX)
}

#[cfg(feature = "bnet-friend-social")]
fn friend_mut_by_index(
    sim: &mut crate::lua_api::state::SimState,
    friend_index: i32,
) -> Option<&mut BnetFriend> {
    let id = bnet_friend_at(sim, friend_index)?.bnet_account_id;
    sim.bnet_friends
        .iter_mut()
        .find(|friend| friend.bnet_account_id == id)
}

#[cfg(feature = "bnet-friend-social")]
pub(super) fn string_array_from_lua_table(state: &LuaState, value: Val) -> Vec<String> {
    let Val::Table(table_ref) = value else {
        return Vec::new();
    };
    state
        .gc
        .tables
        .get(table_ref)
        .map(|table| {
            table
                .array_slice()
                .iter()
                .copied()
                .take_while(|value| !matches!(value, Val::Nil))
                .filter_map(|value| val_to_string(state, value))
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(feature = "bnet-friend-social")]
fn create_friend_tags_table(state: &mut LuaState, tags: &[String]) -> Val {
    let table = create_table(state);
    let Val::Table(table_ref) = table else {
        return table;
    };
    for (index, tag) in tags.iter().enumerate() {
        let tag = create_string(state, tag);
        table_set_num(state, table_ref, (index + 1) as f64, tag);
    }
    table
}

#[cfg(feature = "bnet-friend-social")]
fn is_same_bnet_invite(invite: &BnetFriendInvite, name: &str) -> bool {
    invite.battle_tag.eq_ignore_ascii_case(name) || invite.account_name.eq_ignore_ascii_case(name)
}

#[cfg(feature = "bnet-friend-social")]
fn next_bnet_invite_id(invites: &[BnetFriendInvite]) -> i32 {
    invites
        .iter()
        .map(|invite| invite.invite_id)
        .max()
        .unwrap_or(0)
        + 1
}

#[cfg(feature = "bnet-friend-social")]
fn pending_bnet_friend_invite(battle_tag: &str, invite_id: i32) -> BnetFriendInvite {
    BnetFriendInvite {
        invite_id,
        battle_tag: battle_tag.to_string(),
        account_name: account_name_from_invite(battle_tag),
        friend_level: 1,
        creation_timestamp: current_unix_timestamp(),
    }
}

#[cfg(feature = "bnet-friend-social")]
fn current_unix_timestamp() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(feature = "bnet-friend-social")]
fn push_friend_invite_info_table(state: &mut LuaState, invite: &BnetFriendInvite) -> Val {
    let table = create_table(state);
    let account_name = create_string(state, &invite.account_name);
    let battle_tag = create_string(state, &invite.battle_tag);
    table_set(state, table, "inviteID", Val::Num(invite.invite_id as f64));
    table_set(state, table, "accountName", account_name);
    table_set(state, table, "battleTag", battle_tag);
    table_set(
        state,
        table,
        "friendLevel",
        Val::Num(invite.friend_level as f64),
    );
    table_set(
        state,
        table,
        "creationTimestamp",
        Val::Num(invite.creation_timestamp as f64),
    );
    table
}

fn c_bnet_are_high_res_textures_installed(state: &mut LuaState) -> LuaResult<u32> {
    let installed = borrow_state(state)?.cvars.get_bool("useHighResTextures");
    state.push(Val::Bool(installed));
    Ok(1)
}

#[cfg(feature = "client-wrath")]
fn c_bnet_get_num_friends(state: &mut LuaState) -> LuaResult<u32> {
    let count = bnet_friends_in_display_order(&*borrow_state(state)?).len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

#[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
fn c_bnet_invite_friend(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::c_battle_net_invite::invite_friend(state)
}

#[cfg(not(any(feature = "retail-12-0-7", feature = "client-wowforever")))]
fn c_bnet_invite_friend(state: &mut LuaState) -> LuaResult<u32> {
    let Some(raw_name) = Option::<String>::from_stack(state, 1)? else {
        return Ok(0);
    };
    let friend_name = raw_name.trim();
    if friend_name.is_empty() {
        return Ok(0);
    }

    let mut sim = borrow_state_mut(state)?;
    if sim
        .bnet_friends
        .iter()
        .any(|friend| is_same_bnet_friend(friend, friend_name))
    {
        return Ok(0);
    }

    let next_index = sim.bnet_friends.len() as i32 + 1;
    let next_account_id = next_bnet_account_id(&sim.bnet_friends);
    sim.bnet_friends.push(invited_bnet_friend(
        friend_name,
        next_index,
        next_account_id,
    ));
    Ok(0)
}

#[cfg(not(any(feature = "retail-12-0-7", feature = "client-wowforever")))]
fn is_same_bnet_friend(friend: &BnetFriend, name: &str) -> bool {
    friend.battle_tag.eq_ignore_ascii_case(name) || friend.account_name.eq_ignore_ascii_case(name)
}

#[cfg(not(any(feature = "retail-12-0-7", feature = "client-wowforever")))]
fn next_bnet_account_id(friends: &[BnetFriend]) -> i32 {
    friends
        .iter()
        .map(|friend| friend.bnet_account_id)
        .max()
        .unwrap_or(100_000)
        + 1
}

#[cfg(not(any(feature = "retail-12-0-7", feature = "client-wowforever")))]
fn invited_bnet_friend(name: &str, friend_index: i32, account_id: i32) -> BnetFriend {
    BnetFriend {
        friend_index,
        bnet_account_guid: format!("BNet-0-{account_id}"),
        bnet_account_id: account_id,
        battle_tag: name.to_string(),
        account_name: account_name_from_invite(name),
        note: String::new(),
        custom_title_friend_name: None,
        friend_tags: Vec::new(),
        custom_message: String::new(),
        custom_message_time: 0,
        appear_offline: false,
        is_battle_tag_friend: true,
        friend_level: 1,
        is_friend: true,
        is_favorite: false,
        is_afk: false,
        is_dnd: false,
        last_online_time: 0,
        raf_link_type: 0,
        game_accounts: Vec::new(),
    }
}

#[cfg(any(not(feature = "retail-12-0-7"), feature = "retail-12-1-0"))]
fn account_name_from_invite(name: &str) -> String {
    name.split('#').next().unwrap_or(name).to_string()
}

/// An integer argument. A numeric string counts: a chat link carries its account ID as text.
fn integer_argument(state: &LuaState, index: i32) -> LuaResult<i32> {
    let value = stack_val(state, index);
    let number = match value {
        Val::Str(text) => state
            .gc
            .string_arena
            .get(text)
            .and_then(|text| parse_numeric_string(text.data())),
        _ => None,
    };
    val_to_i32(number.map_or(value, Val::Num), index)
}

fn c_bnet_get_friend_account_info(state: &mut LuaState) -> LuaResult<u32> {
    let friend_index = integer_argument(state, 1)?;
    let entry = bnet_friend_at(&*borrow_state(state)?, friend_index).cloned();
    let Some(friend) = entry else {
        state.push(Val::Nil);
        return Ok(1);
    };
    // Pick the first game account (retail: caller can pass wowAccountGUID
    // as arg 2 to select a specific one; we return the first online one
    // or the first available).
    let game_account = friend.game_accounts.first().cloned();
    let t = push_account_info_table(state, &friend, game_account.as_ref());
    state.push(t);
    Ok(1)
}

fn c_bnet_get_account_info_by_guid(state: &mut LuaState) -> LuaResult<u32> {
    let guid = match crate::lua_bridge::stack_val(state, 1) {
        Val::Str(_) => {
            crate::lua_api::methods::val_to_string(state, crate::lua_bridge::stack_val(state, 1))
                .unwrap_or_default()
        }
        _ => {
            state.push(Val::Nil);
            return Ok(1);
        }
    };
    let entry = {
        let sim = borrow_state(state)?;
        sim.bnet_friends
            .iter()
            .find_map(|friend| friend_with_guid(friend, &guid))
    };
    let Some((friend, game_account)) = entry else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let t = push_account_info_table(state, &friend, game_account.as_ref());
    state.push(t);
    Ok(1)
}

/// The friend and the game account that `guid` names. The GUID of a character names its
/// game account; the GUID of the Battle.net account gives the first one.
fn friend_with_guid(
    friend: &BnetFriend,
    guid: &str,
) -> Option<(BnetFriend, Option<BnetGameAccount>)> {
    let mut accounts = friend.game_accounts.iter();
    let game_account = if friend.bnet_account_guid == guid {
        accounts.next()
    } else {
        Some(accounts.find(|account| account.wow_account_guid == guid)?)
    };
    Some((friend.clone(), game_account.cloned()))
}

fn register_documented_friend_methods(
    state: &mut LuaState,
    table_ref: BattleNetTable,
) -> LuaResult<()> {
    if !crate::client_profile::ACTIVE.ships_api_documentation() {
        return Ok(());
    }
    // Forever declarations: BattleNetDocumentation.lua:100, 148, 194, 224.
    // Mists: 52, 82, 97, 125. Era and Anniversary: 43, 73, 88, 116.
    let methods: [(&str, rilua::RustFn); 4] = [
        ("GetGameAccountInfoByID", c_bnet_get_game_account_info_by_id),
        ("GetAccountInfoByID", c_bnet_get_account_info_by_id),
        (
            "GetFriendGameAccountInfo",
            c_bnet_get_friend_game_account_info,
        ),
        ("GetFriendNumGameAccounts", c_bnet_get_friend_num_accounts),
    ];
    for (name, method) in methods {
        table_set_rust_fn_static(state, table_ref, name, method)?;
    }
    Ok(())
}

fn c_bnet_get_account_info_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let account_id = integer_argument(state, 1)?;
    let friend = {
        let sim = borrow_state(state)?;
        sim.bnet_friends
            .iter()
            .find(|friend| friend.bnet_account_id == account_id)
            .cloned()
    };
    let Some(friend) = friend else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let game_account = friend.game_accounts.first().cloned();
    let account_info = push_account_info_table(state, &friend, game_account.as_ref());
    state.push(account_info);
    Ok(1)
}

fn c_bnet_get_friend_game_account_info(state: &mut LuaState) -> LuaResult<u32> {
    let friend_index = integer_argument(state, 1)?;
    let account_index = integer_argument(state, 2)?;
    let game_account = {
        let sim = borrow_state(state)?;
        bnet_friend_at(&sim, friend_index)
            .and_then(|friend| {
                one_based_index(account_index).and_then(|index| friend.game_accounts.get(index))
            })
            .cloned()
    };
    let Some(game_account) = game_account else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let info = push_game_account_info_table(state, &game_account);
    state.push(info);
    Ok(1)
}

fn one_based_index(index: i32) -> Option<usize> {
    usize::try_from(index).ok()?.checked_sub(1)
}

fn c_bnet_get_game_account_info_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = integer_argument(state, 1)?;
    let account = borrow_state(state)?
        .bnet_friends
        .iter()
        .flat_map(|friend| friend.game_accounts.iter())
        .find(|account| account.game_account_id == id)
        .cloned();
    let result = account.as_ref().map_or(Val::Nil, |account| {
        push_game_account_info_table(state, account)
    });
    state.push(result);
    Ok(1)
}

fn c_bnet_get_game_account_info_by_guid(state: &mut LuaState) -> LuaResult<u32> {
    let guid = match crate::lua_bridge::stack_val(state, 1) {
        Val::Str(_) => {
            crate::lua_api::methods::val_to_string(state, crate::lua_bridge::stack_val(state, 1))
                .unwrap_or_default()
        }
        _ => {
            state.push(Val::Nil);
            return Ok(1);
        }
    };
    let entry = {
        let sim = borrow_state(state)?;
        sim.bnet_friends
            .iter()
            .flat_map(|f| f.game_accounts.iter())
            .find(|g| g.wow_account_guid == guid)
            .cloned()
    };
    let Some(ga) = entry else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let t = push_game_account_info_table(state, &ga);
    state.push(t);
    Ok(1)
}

fn c_bnet_get_friend_num_accounts(state: &mut LuaState) -> LuaResult<u32> {
    let friend_index = integer_argument(state, 1)?;
    let count = {
        let sim = borrow_state(state)?;
        bnet_friend_at(&sim, friend_index)
            .map(|f| f.game_accounts.len())
            .unwrap_or(0)
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn c_bnet_install_high_res_textures(state: &mut LuaState) -> LuaResult<u32> {
    let _ = borrow_state_mut(state)?
        .cvars
        .set("useHighResTextures", "1");
    Ok(0)
}

/// Build a `BNetAccountInfo` Lua table from `friend` + optional
/// `game_account`. The `gameAccountInfo` nested table is set when a
/// game account is provided, or `nil` otherwise.
fn push_account_info_table(
    state: &mut LuaState,
    friend: &BnetFriend,
    game_account: Option<&BnetGameAccount>,
) -> Val {
    let t = create_table(state);
    write_account_identity_fields(state, t, friend);
    write_account_status_fields(state, t, friend);
    write_patch_12_1_account_fields(state, t, friend);
    attach_game_account_field(state, t, game_account);
    t
}

/// Build a `BNetGameAccountInfo` Lua table from a `BnetGameAccount`.
fn push_game_account_info_table(state: &mut LuaState, ga: &BnetGameAccount) -> Val {
    let t = create_table(state);
    write_game_account_character(state, t, ga);
    write_game_account_presence(state, t, ga);
    write_game_account_meta(state, t, ga);
    write_patch_12_1_game_account_fields(state, t, ga);
    t
}

fn write_game_account_character(state: &mut LuaState, t: Val, ga: &BnetGameAccount) {
    let character_name = create_string(state, &ga.character_name);
    let realm_name = create_string(state, &ga.realm_name);
    let realm_display_name = create_string(state, &ga.realm_display_name);
    let class_name = create_string(state, &ga.class_name);
    let faction_name = create_string(state, &ga.faction_name);
    let race_name = create_string(state, &ga.race_name);
    table_set(state, t, "characterName", character_name);
    table_set(state, t, "realmName", realm_name);
    table_set(state, t, "realmDisplayName", realm_display_name);
    table_set(state, t, "realmID", Val::Num(ga.realm_id as f64));
    table_set(state, t, "classID", Val::Num(ga.class_id as f64));
    table_set(state, t, "className", class_name);
    table_set(
        state,
        t,
        "characterLevel",
        Val::Num(ga.character_level as f64),
    );
    table_set(state, t, "factionName", faction_name);
    table_set(state, t, "raceName", race_name);
}

fn write_game_account_presence(state: &mut LuaState, t: Val, ga: &BnetGameAccount) {
    let area_name = create_string(state, &ga.area_name);
    let client_program = create_string(state, &ga.client_program);
    let rich_presence = create_string(state, &ga.rich_presence);
    table_set(state, t, "areaName", area_name);
    table_set(state, t, "isOnline", Val::Bool(ga.is_online));
    table_set(state, t, "isGameAFK", Val::Bool(ga.is_game_afk));
    table_set(state, t, "isGameBusy", Val::Bool(ga.is_game_busy));
    table_set(state, t, "clientProgram", client_program);
    table_set(state, t, "richPresence", rich_presence);
    table_set(state, t, "hasFocus", Val::Bool(ga.has_focus));
}

fn write_game_account_meta(state: &mut LuaState, t: Val, ga: &BnetGameAccount) {
    let player_guid = create_string(state, &ga.player_guid);
    table_set(state, t, "canSummon", Val::Bool(ga.can_summon));
    table_set(
        state,
        t,
        "isInCurrentRegion",
        Val::Bool(ga.is_in_current_region),
    );
    table_set(
        state,
        t,
        "gameAccountID",
        Val::Num(ga.game_account_id as f64),
    );
    table_set(state, t, "wowProjectID", Val::Num(ga.wow_project_id as f64));
    table_set(
        state,
        t,
        "timerunningSeasonID",
        Val::Num(ga.timerunning_season_id as f64),
    );
    table_set(state, t, "regionID", Val::Num(ga.region_id as f64));
    table_set(state, t, "playerGuid", player_guid);
}

fn write_account_identity_fields(state: &mut LuaState, t: Val, friend: &BnetFriend) {
    let battle_tag = create_string(state, &friend.battle_tag);
    let account_name = create_string(state, &friend.account_name);
    let note = create_string(state, &friend.note);
    let guid = create_string(state, &friend.bnet_account_guid);
    table_set(state, t, "battleTag", battle_tag);
    table_set(state, t, "accountName", account_name);
    table_set(state, t, "note", note);
    table_set(state, t, "bnetAccountGUID", guid);
    table_set(
        state,
        t,
        "bnetAccountID",
        Val::Num(friend.bnet_account_id as f64),
    );
}

fn write_account_status_fields(state: &mut LuaState, t: Val, friend: &BnetFriend) {
    write_custom_message_fields(state, t, friend);
    write_friend_relationship_flags(state, t, friend);
    write_presence_and_link_fields(state, t, friend);
}

#[cfg(feature = "bnet-friend-social")]
fn write_patch_12_1_account_fields(state: &mut LuaState, t: Val, friend: &BnetFriend) {
    let friend_tags = create_friend_tags_table(state, &friend.friend_tags);
    table_set(
        state,
        t,
        "friendLevel",
        Val::Num(friend.friend_level as f64),
    );
    table_set(state, t, "friendTags", friend_tags);
}

#[cfg(not(feature = "bnet-friend-social"))]
fn write_patch_12_1_account_fields(_state: &mut LuaState, _t: Val, _friend: &BnetFriend) {}

#[cfg(feature = "bnet-friend-social")]
fn write_patch_12_1_game_account_fields(state: &mut LuaState, t: Val, ga: &BnetGameAccount) {
    // Class token from the class ID; non-WoW accounts (class_id 0) leave it nil.
    let token = usize::try_from(ga.class_id - 1)
        .ok()
        .and_then(|index| crate::lua_api::game_data::CLASS_FILES.get(index));
    if let Some(token) = token {
        let class_filename = create_string(state, token);
        table_set(state, t, "classFilename", class_filename);
    }
}

#[cfg(not(feature = "bnet-friend-social"))]
fn write_patch_12_1_game_account_fields(_state: &mut LuaState, _t: Val, _ga: &BnetGameAccount) {}

/// `customMessage` + `customMessageTime` + `appearOffline` — the
/// user-set status block visible in the Battle.net friends panel.
fn write_custom_message_fields(state: &mut LuaState, t: Val, friend: &BnetFriend) {
    let custom_message = create_string(state, &friend.custom_message);
    table_set(state, t, "customMessage", custom_message);
    table_set(
        state,
        t,
        "customMessageTime",
        Val::Num(friend.custom_message_time as f64),
    );
    table_set(state, t, "appearOffline", Val::Bool(friend.appear_offline));
}

/// `isBattleTagFriend` / `isFriend` / `isFavorite` — the relationship
/// classification flags consumed by the friends list filter UI.
fn write_friend_relationship_flags(state: &mut LuaState, t: Val, friend: &BnetFriend) {
    table_set(
        state,
        t,
        "isBattleTagFriend",
        Val::Bool(friend.is_battle_tag_friend),
    );
    table_set(state, t, "isFriend", Val::Bool(friend.is_friend));
    table_set(state, t, "isFavorite", Val::Bool(friend.is_favorite));
}

/// `isAFK` / `isDND` / `lastOnlineTime` / `rafLinkType` — presence
/// state + Recruit-A-Friend link type returned by GetFriendAccountInfo.
fn write_presence_and_link_fields(state: &mut LuaState, t: Val, friend: &BnetFriend) {
    table_set(state, t, "isAFK", Val::Bool(friend.is_afk));
    table_set(state, t, "isDND", Val::Bool(friend.is_dnd));
    table_set(
        state,
        t,
        "lastOnlineTime",
        Val::Num(friend.last_online_time as f64),
    );
    table_set(
        state,
        t,
        "rafLinkType",
        Val::Num(friend.raf_link_type as f64),
    );
}

fn attach_game_account_field(state: &mut LuaState, t: Val, game_account: Option<&BnetGameAccount>) {
    use crate::client_profile::ACTIVE;
    let value = match game_account {
        Some(account) => push_game_account_info_table(state, account),
        None if ACTIVE.shares_retail_12_api() => offline_game_account_info(state),
        None => Val::Nil,
    };
    table_set(state, t, "gameAccountInfo", value);
}

// INFERRED R88h77: BNetAccountInfo.gameAccountInfo is non-nil even without
// a game session (Retail BattleNetDocumentation.lua:419; Forever :479).
fn offline_game_account_info(state: &mut LuaState) -> Val {
    let table = create_table(state);
    let empty_program = create_string(state, "");
    table_set(state, table, "clientProgram", empty_program);
    for field in [
        "isOnline",
        "isGameBusy",
        "isGameAFK",
        "isAppearOffline",
        "canSummon",
        "hasFocus",
        "isInCurrentRegion",
    ] {
        table_set(state, table, field, Val::Bool(false));
    }
    table_set(state, table, "gameAccountID", Val::Num(0.0));
    table_set(state, table, "regionID", Val::Num(0.0));
    table
}
