//! Temporary Battle.net account defaults.
//!
//! Retail Battle.net state is partially modeled through `C_BattleNet`; its account
//! feature queries of 12.1 still answer a fixed `true` here.

const BATTLE_NET_ACCOUNT_DEFAULTS_LUA: &str = r#"
if type(GetBuildInfo) == "function" and select(4, GetBuildInfo()) >= 120100 then
  C_BattleNet = C_BattleNet or __wow_namespace()
  C_BattleNet.AreFriendTagsEnabled = C_BattleNet.AreFriendTagsEnabled or function() return true end
  C_BattleNet.AreTitleFriendCustomNamesEnabled = C_BattleNet.AreTitleFriendCustomNamesEnabled or function() return true end
  C_BattleNet.AreTitleFriendsEnabled = C_BattleNet.AreTitleFriendsEnabled or function() return true end
  C_BattleNet.IsBattleNetFriendsListEnabled = C_BattleNet.IsBattleNetFriendsListEnabled or function() return true end
  C_BattleNet.IsBattleNetFriendsListSupported = C_BattleNet.IsBattleNetFriendsListSupported or function() return true end
end
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    lua.exec(BATTLE_NET_ACCOUNT_DEFAULTS_LUA)?;
    Ok(())
}
