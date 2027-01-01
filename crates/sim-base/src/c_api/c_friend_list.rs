use crate::lua_api::state::SimState;
use crate::lua_api::state_types::BnetFriend;

/// The friend indices of the stock lists: records that are friends, those with a game online
/// first, each group in record order. Retail, PTR and Forever put the favorites before them
/// (`Mainline/FriendsFrame.lua:856-887` reads `1..numBNetFavorite` as favorites); online
/// favorites first is INFERRED.
pub fn bnet_friends_in_display_order(sim: &SimState) -> Vec<&BnetFriend> {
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
pub fn wrath_bnet_is_connected(sim: &SimState) -> bool {
    sim.bnet_connection.features_enabled && sim.bnet_connection.connected
}

/// The friend at a 1-based index of that order.
pub fn bnet_friend_at(sim: &SimState, index: i32) -> Option<&BnetFriend> {
    let offset = usize::try_from(index).ok()?.checked_sub(1)?;
    bnet_friends_in_display_order(sim).get(offset).copied()
}

/// The 1-based index of an account in that order.
pub fn bnet_friend_display_index(sim: &SimState, account_id: i32) -> Option<i32> {
    let listed = bnet_friends_in_display_order(sim);
    let position = listed
        .iter()
        .position(|f| f.bnet_account_id == account_id)?;
    Some(position as i32 + 1)
}
