pub mod requests;
use crate::c_api::c_friend_list::bnet_friend_at;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state_types::{BnetFriend, BnetGameAccount};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub fn online_accounts(friend: &BnetFriend) -> impl Iterator<Item = &BnetGameAccount> {
    friend
        .game_accounts
        .iter()
        .filter(|account| account.is_online)
}

/// INFERRED: the focused online account, else the first online one.
pub fn primary_account(friend: &BnetFriend) -> Option<&BnetGameAccount> {
    online_accounts(friend)
        .find(|account| account.has_focus)
        .or_else(|| online_accounts(friend).next())
}

/// The friend at a one-based list index.
pub fn friend_at(state: &LuaState, index: i32) -> LuaResult<Option<BnetFriend>> {
    Ok(bnet_friend_at(&*borrow_state(state)?, index).cloned())
}
