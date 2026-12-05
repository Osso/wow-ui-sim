//! Named M3 policies for social services without backing capability snapshots.
//!
//! Cached documentation fixes signatures/return types, not native defaults.
//! Retire each policy when its named missing system publishes the query in c_api.

use crate::client_profile::{ACTIVE, ClientProfile};

const SHARED: &str = r#"
local function install(namespace, name, fn)
    if rawget(namespace, name) == nil then namespace[name] = fn end
end
C_PartyInfo = C_PartyInfo or {}
C_SocialRestrictions = C_SocialRestrictions or {}
C_LFGInfo = C_LFGInfo or {}
C_LFGList = C_LFGList or {}
C_GuildBank = C_GuildBank or {}

-- Missing per-member faction/category roster. Existing party members have no
-- faction field; their legacy faction query inherits the player's faction.
install(C_PartyInfo, "IsCrossFactionParty", function(category) return false end)
-- Missing LFD service availability.
-- Existing dungeon/listing data does not establish either service capability.
install(C_LFGInfo, "IsLFDEnabled", function() return false end)
-- Missing realm guild-bank capability. Preserve Mists' existing storage-backed
-- publication; other profiles have no enabled bank service snapshot.
install(C_GuildBank, "IsGuildBankEnabled", function() return false end)
"#;

const MODERN: &str = r#"
local function install(namespace, name, fn)
    if rawget(namespace, name) == nil then namespace[name] = fn end
end
C_PlayerMentorship = C_PlayerMentorship or {}
C_ChatInfo = C_ChatInfo or {}
C_FriendList = C_FriendList or {}
-- Missing learned-language capability model. Use only the explicit legacy
-- language list until that model replaces both the legacy and C_* queries.
install(C_ChatInfo, "CanPlayerSpeakLanguage", function(languageID)
    for index = 1, GetNumLanguages() do
        local _, knownID = GetLanguageByIndex(index)
        if knownID == languageID then return true end
    end
    return false
end)
"#;

// Missing Battle.net friend-tag/game-type capability policy. Only the Forever
// cache declares this member; friend-tag data does not establish game support.
const FOREVER: &str = r#"
C_BattleNet = C_BattleNet or {}
if rawget(C_BattleNet, "IsFriendTagSupportedForCurrentGameType") == nil then
    function C_BattleNet.IsFriendTagSupportedForCurrentGameType(friendTag) return false end
end
"#;

const LEGACY_RESTRICTIONS: &str = r#"
if rawget(C_LFGList, "IsPlayerAuthenticatedForLFG") == nil then
    function C_LFGList.IsPlayerAuthenticatedForLFG(activityCategoryID) return false end
end
if rawget(C_SocialRestrictions, "IsSilenced") == nil then
    function C_SocialRestrictions.IsSilenced() return false end
end
if rawget(C_SocialRestrictions, "CanReceiveChat") == nil then
    function C_SocialRestrictions.CanReceiveChat() return true end
end
"#;

const PTR: &str = r#"
if rawget(C_PlayerMentorship, "GetMentorshipStatus") == nil then
    function C_PlayerMentorship.GetMentorshipStatus(playerLocation) return 0 end
end
if rawget(C_FriendList, "IsLegacyFriendSystemEnabled") == nil then
    function C_FriendList.IsLegacyFriendSystemEnabled() return false end
end
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    lua.exec(SHARED)?;
    if !matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        lua.exec(LEGACY_RESTRICTIONS)?;
    }
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        lua.exec(MODERN)?;
    }
    if ACTIVE == ClientProfile::Ptr {
        lua.exec(PTR)?;
    }
    if ACTIVE == ClientProfile::WowForever {
        lua.exec(FOREVER)?;
    }
    Ok(())
}
