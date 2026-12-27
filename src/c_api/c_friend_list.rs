//! Exact current-profile friend-name queries and note mutation over owned social state.
//! Indexed and earlier name queries share the existing simulator projection.

use crate::lua_api::methods::{borrow_state_mut, create_string, create_table, table_set_static};
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::state::BnetBlockedEntry;
use crate::lua_api::state::BnetFriendInvite;
use crate::lua_api::state::SimState;
use crate::lua_api::state::SocialFriend;
use crate::lua_api::state_types::BnetFriend;
use crate::lua_bridge::FromStack;
use rilua::Val;
use rilua::vm::state::LuaState;

/// Existing online-first simulator projection, shared by namespace and legacy reads.
pub(crate) fn friends_in_display_order(friends: &[SocialFriend]) -> Vec<SocialFriend> {
    let mut ordered = friends.to_vec();
    ordered.sort_by_key(|friend| !friend.is_online);
    ordered
}

/// The friend indices of the stock lists: records that are friends, those with a game online
/// first, each group in record order. Retail, PTR and Forever put the favorites before them
/// (`Mainline/FriendsFrame.lua:856-887` reads `1..numBNetFavorite` as favorites); online
/// favorites first is INFERRED.
pub(crate) fn bnet_friends_in_display_order(sim: &SimState) -> Vec<&BnetFriend> {
    #[cfg(feature = "client-wrath")]
    if !wrath_bnet_is_connected(sim) {
        return Vec::new();
    }
    let favorites_first = !cfg!(any(feature = "client-wrath", classic_client_api));
    let mut listed: Vec<&BnetFriend> = sim.bnet_friends.iter().filter(|f| f.is_friend).collect();
    listed.sort_by_key(|friend| {
        let online = friend.game_accounts.iter().any(|a| a.is_online);
        (!(favorites_first && friend.is_favorite), !online)
    });
    listed
}

/// Wrath lists no friend and no invite while Battle.net is off or not connected.
#[cfg(feature = "client-wrath")]
pub(crate) fn wrath_bnet_is_connected(sim: &SimState) -> bool {
    sim.bnet_connection.features_enabled && sim.bnet_connection.connected
}

/// The friend at a 1-based index of that order.
pub(crate) fn bnet_friend_at(sim: &SimState, index: i32) -> Option<&BnetFriend> {
    let offset = usize::try_from(index).ok()?.checked_sub(1)?;
    bnet_friends_in_display_order(sim).get(offset).copied()
}

/// The 1-based index of an account in that order.
pub(crate) fn bnet_friend_display_index(sim: &SimState, account_id: i32) -> Option<i32> {
    let listed = bnet_friends_in_display_order(sim);
    let position = listed
        .iter()
        .position(|f| f.bnet_account_id == account_id)?;
    Some(position as i32 + 1)
}

/// Simulator response policy: enqueue refresh notification over the supplied list.
pub(crate) fn show_friends(state: &mut LuaState) -> rilua::LuaResult<u32> {
    borrow_state_mut(state)?
        .events
        .push_simple("FRIENDLIST_UPDATE");
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn set_social_ignore_name(state: &mut LuaState) -> rilua::LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let name = String::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    if index < 1 || index as usize > sim.social_ignores.len() + 1 {
        return Err(rilua::runtime_error(
            "A_Admin.SetSocialIgnoreName: index must append or replace an existing entry",
        ));
    }
    let index = index as usize;
    if index == sim.social_ignores.len() + 1 {
        sim.social_ignores.push(name);
    } else {
        sim.social_ignores[index - 1] = name;
    }
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn set_player_battle_net_info(state: &mut LuaState) -> rilua::LuaResult<u32> {
    use crate::c_api::c_battle_net::Presence;
    use crate::lua_api::state_types::PlayerBattleNetInfo;
    let battle_tag = Option::<String>::from_stack(state, 1)?;
    let account_id = Option::<i32>::from_stack(state, 2)?.unwrap_or_default();
    let broadcast_text = Option::<String>::from_stack(state, 3)?.unwrap_or_default();
    let is_afk = Option::<bool>::from_stack(state, 4)?.unwrap_or(false);
    let is_dnd = Option::<bool>::from_stack(state, 5)?.unwrap_or(false);
    let presence = match (is_afk, is_dnd) {
        (true, true) => {
            return Err(rilua::runtime_error(
                "SetPlayerBattleNetInfo: isAFK and isDND exclude each other",
            ));
        }
        (true, false) => Presence::Afk,
        (false, true) => Presence::Dnd,
        (false, false) => Presence::Available,
    };
    let is_real_id_enabled = Option::<bool>::from_stack(state, 6)?.unwrap_or(false);
    let is_appear_offline = Option::<bool>::from_stack(state, 7)?.unwrap_or(false);
    let connected = Option::<bool>::from_stack(state, 8)?.unwrap_or(false);
    let features_enabled = Option::<bool>::from_stack(state, 9)?.unwrap_or(true);
    let mut sim = borrow_state_mut(state)?;
    sim.player_bnet_info = PlayerBattleNetInfo {
        battle_tag,
        account_id,
        is_real_id_enabled,
        is_appear_offline,
    };
    sim.bnet_custom_message = broadcast_text;
    sim.bnet_presence = presence;
    sim.player_bnet_account_present = true;
    sim.bnet_connection = crate::lua_api::state_types::BattleNetConnectionState {
        features_enabled,
        connected,
    };
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn set_battle_net_account_features(state: &mut LuaState) -> rilua::LuaResult<u32> {
    use crate::lua_api::state_types::BattleNetAccountFeatures;
    let feature =
        |index| Option::<bool>::from_stack(state, index).map(|value| value.unwrap_or(true));
    let features = BattleNetAccountFeatures {
        friend_tags: feature(1)?,
        title_friend_custom_names: feature(2)?,
        title_friends: feature(3)?,
        friends_list_enabled: feature(4)?,
        friends_list_supported: feature(5)?,
    };
    borrow_state_mut(state)?.bnet_account_features = features;
    Ok(0)
}

pub(crate) fn set_battle_net_friend_invite(state: &mut LuaState) -> rilua::LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let invite = BnetFriendInvite {
        invite_id: i32::from_stack(state, 2)?,
        account_name: String::from_stack(state, 3)?,
        battle_tag: String::from_stack(state, 4)?,
        friend_level: i32::from_stack(state, 5)?,
        creation_timestamp: i64::from_stack(state, 6)?,
    };
    let mut sim = borrow_state_mut(state)?;
    if index < 1 || index as usize > sim.bnet_friend_invites.len() + 1 {
        return Err(rilua::runtime_error(
            "A_Admin.SetBattleNetFriendInvite: index must append or replace an entry",
        ));
    }
    let offset = (index - 1) as usize;
    if offset == sim.bnet_friend_invites.len() {
        let id = invite.invite_id;
        sim.bnet_friend_invites.push(invite);
        drop(sim);
        crate::lua_api::globals::state_backed_queries::dispatch_event_now(
            state,
            "BN_FRIEND_INVITE_ADDED",
            &[Val::Num(f64::from(id))],
        )?;
    } else {
        sim.bnet_friend_invites[offset] = invite;
    }
    Ok(0)
}

pub(crate) fn set_battle_net_friend_state(state: &mut LuaState) -> rilua::LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let is_friend = bool::from_stack(state, 2)?;
    let is_online = bool::from_stack(state, 3)?;
    let is_favorite = bool::from_stack(state, 4)?;
    let mut sim = borrow_state_mut(state)?;
    let offset = index
        .checked_sub(1)
        .and_then(|index| usize::try_from(index).ok());
    let friend = offset.and_then(|offset| sim.bnet_friends.get_mut(offset));
    let Some(friend) = friend else {
        return Err(rilua::runtime_error(
            "A_Admin.SetBattleNetFriendState: index must identify an existing friend",
        ));
    };
    friend.is_friend = is_friend;
    friend.is_favorite = is_favorite;
    for account in &mut friend.game_accounts {
        account.is_online = is_online;
    }
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn set_social_blocked_entry(state: &mut LuaState) -> rilua::LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let blocked_id = i32::from_stack(state, 2)?;
    let name = String::from_stack(state, 3)?;
    let mut sim = borrow_state_mut(state)?;
    if index < 1 || index as usize > sim.bnet_blocked_entries.len() + 1 {
        return Err(rilua::runtime_error(
            "A_Admin.SetSocialBlockedEntry: index must append or replace an existing entry",
        ));
    }
    let entry = BnetBlockedEntry { blocked_id, name };
    let index = index as usize;
    if index == sim.bnet_blocked_entries.len() + 1 {
        sim.bnet_blocked_entries.push(entry);
    } else {
        sim.bnet_blocked_entries[index - 1] = entry;
    }
    Ok(0)
}

/// Adds one row of the reply to `BNRequestFOFInfo(accountID)`.
pub(crate) fn set_battle_net_friend_of_friend(state: &mut LuaState) -> rilua::LuaResult<u32> {
    let account_id = i32::from_stack(state, 1)?;
    let row = crate::lua_api::state_types::FriendOfFriend {
        id: i32::from_stack(state, 2)?,
        account_name: String::from_stack(state, 3)?,
        mutual: bool::from_stack(state, 4)?,
    };
    let mut sim = borrow_state_mut(state)?;
    let rows = sim.world.friend_of_friend_rows.entry(account_id);
    rows.or_default().push(row);
    Ok(0)
}

#[cfg(any(feature = "client-wrath", classic_client_api))]
pub(crate) fn set_battle_net_local_account_id(state: &mut LuaState) -> rilua::LuaResult<u32> {
    let id = Option::<i32>::from_stack(state, 1)?;
    borrow_state_mut(state)?.legacy_bnet.local_account_id = id;
    Ok(0)
}

pub(crate) mod selected_ignore {
    use crate::c_api::helpers::ensure_namespace;
    use crate::lua_api::methods::{borrow_state, borrow_state_mut};
    use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
    use rilua::vm::state::LuaState;
    use rilua::{LuaResult, Val};

    pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
        let namespace = ensure_namespace(state, "C_FriendList")?;
        table_set_rust_fn_static(state, namespace, "GetSelectedIgnore", get_selected)?;
        table_set_rust_fn_static(state, namespace, "SetSelectedIgnore", set_selected)
    }

    fn get_selected(state: &mut LuaState) -> LuaResult<u32> {
        let selected = {
            let sim = borrow_state(state)?;
            sim.selected_social_ignore.as_ref().and_then(|identity| {
                sim.social_ignores
                    .iter()
                    .position(|name| name == identity)
                    .map(|index| index + 1)
            })
        };
        state.push(selected.map_or(Val::Nil, |index| Val::Num(index as f64)));
        Ok(1)
    }

    fn set_selected(state: &mut LuaState) -> LuaResult<u32> {
        let index = i32::from_stack(state, 1)?;
        let mut sim = borrow_state_mut(state)?;
        sim.selected_social_ignore = index
            .checked_sub(1)
            .and_then(|index| usize::try_from(index).ok())
            .and_then(|index| sim.social_ignores.get(index).cloned());
        Ok(0)
    }
}

#[cfg(not(feature = "client-wrath"))]
pub(crate) mod current {
    use super::build_friend_info_table;
    use crate::c_api::helpers::{ensure_namespace, mark_namespace_keys_removed};
    use crate::lua_api::methods::{borrow_state, borrow_state_mut, val_to_string};
    use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
    use rilua::vm::state::LuaState;
    use rilua::{LuaResult, Val};

    pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
        let namespace = ensure_namespace(state, "C_FriendList")?;
        mark_namespace_keys_removed(state, namespace, &["GetFriendInfoByName"]);
        table_set_rust_fn_static(state, namespace, "GetFriendInfo", get_friend_info)?;
        table_set_rust_fn_static(state, namespace, "SetFriendNotes", set_friend_notes)
    }

    fn set_friend_notes(state: &mut LuaState) -> LuaResult<u32> {
        let name_argument = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
        let notes_argument = rilua::table_security::unwrap_secret(state, stack_val(state, 2))?;
        let name = val_to_string(state, name_argument).ok_or_else(|| {
            rilua::runtime_error("C_FriendList.SetFriendNotes: argument 1 must be a UTF-8 string")
        })?;
        let notes = val_to_string(state, notes_argument).ok_or_else(|| {
            rilua::runtime_error("C_FriendList.SetFriendNotes: argument 2 must be a UTF-8 string")
        })?;
        let found = {
            let mut sim = borrow_state_mut(state)?;
            match sim
                .social_friends
                .iter_mut()
                .find(|friend| friend.name == name)
            {
                Some(friend) => {
                    friend.note = notes;
                    true
                }
                None => false,
            }
        };
        state.push(Val::Bool(found));
        Ok(1)
    }

    fn get_friend_info(state: &mut LuaState) -> LuaResult<u32> {
        let argument = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
        let name = val_to_string(state, argument).ok_or_else(|| {
            rilua::runtime_error("C_FriendList.GetFriendInfo: argument 1 must be a UTF-8 string")
        })?;
        let friend = {
            let sim = borrow_state(state)?;
            sim.social_friends
                .iter()
                .find(|friend| friend.name == name)
                .cloned()
        };
        let info = match friend {
            Some(friend) => build_friend_info_table(state, &friend),
            None => Val::Nil,
        };
        state.push(info);
        Ok(1)
    }
}

// Existing simulator compatibility projection, not a native DTO claim.
// Synthetic race, gender and guild constants retain their previous semantics.
pub(crate) fn build_friend_info_table(state: &mut LuaState, friend: &SocialFriend) -> Val {
    let table = create_table(state);
    let name = create_string(state, &friend.name);
    let full_name = create_string(state, &friend.name);
    let area = create_string(state, &friend.area);
    let class_name = create_string(state, &friend.class_name);
    let class_str = create_string(state, &friend.class_name);
    let filename = create_string(state, &friend.class_name.to_uppercase());
    let notes = create_string(state, &friend.note);
    let guid = create_string(state, &friend.guid);
    let race_str = create_string(state, "Human");
    let full_guild_name = create_string(state, "Heroes of Azeroth");
    table_set_static(state, table, "name", name);
    table_set_static(state, table, "fullName", full_name);
    table_set_static(state, table, "level", Val::Num(friend.level as f64));
    table_set_static(state, table, "area", area);
    table_set_static(state, table, "className", class_name);
    table_set_static(state, table, "classStr", class_str);
    table_set_static(state, table, "filename", filename);
    table_set_static(state, table, "notes", notes);
    table_set_static(state, table, "connected", Val::Bool(friend.is_online));
    table_set_static(state, table, "guid", guid);
    table_set_static(state, table, "raceStr", race_str);
    table_set_static(state, table, "gender", Val::Num(2.0));
    table_set_static(state, table, "fullGuildName", full_guild_name);
    // FriendInfo has these without `Nilable`; the friend records hold no such state.
    table_set_static(state, table, "afk", Val::Bool(false));
    table_set_static(state, table, "dnd", Val::Bool(false));
    table_set_static(state, table, "rafLinkType", Val::Num(0.0));
    table
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn register_legacy_mode(state: &mut LuaState) -> rilua::LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_FriendList")?;
    crate::lua_bridge::table_set_rust_fn_static(
        state,
        namespace,
        "IsLegacyFriendSystemEnabled",
        legacy_mode,
    )
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn register_admin_legacy_mode(
    builder: crate::lua_bridge::TableBuilder,
) -> rilua::LuaResult<crate::lua_bridge::TableBuilder> {
    builder
        .set_function(
            "SetLegacyFriendSystemEnabled",
            set_legacy_friend_system_enabled,
        )?
        .set_function(
            "SetFriendListManagerAvailable",
            set_friend_list_manager_available,
        )
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_legacy_friend_system_enabled(state: &mut LuaState) -> rilua::LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.cvars.set_imported(
        "legacyFriendSystemEnabledClient",
        if enabled { "1" } else { "0" },
    );
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_friend_list_manager_available(state: &mut LuaState) -> rilua::LuaResult<u32> {
    let available = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.friend_list_manager_available = available;
    Ok(0)
}

// R88h148 (70688/70707): manager absence has zero results; cached integer nonzero enables the mode.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn legacy_mode(state: &mut LuaState) -> rilua::LuaResult<u32> {
    let enabled = {
        let sim = crate::lua_api::methods::borrow_state(state)?;
        if !sim.friend_list_manager_available {
            return Ok(0);
        }
        sim.cvars
            .cached_integer_nonzero("legacyFriendSystemEnabledClient")
            .unwrap_or(false)
    };
    state.push(Val::Bool(enabled));
    Ok(1)
}
