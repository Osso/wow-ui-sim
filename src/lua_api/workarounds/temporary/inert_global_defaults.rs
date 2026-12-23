//! Temporary inert global defaults for unmodeled world/social state.
//!
//! These functions are startup compatibility fallbacks. The simulator does not
//! model battleground queues, social restrictions,
//! commentator mode, cinematic playback, or group role composition yet, so keep the defaults
//! explicit in the workaround layer.

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const UNMODELED_WORLD_PRESENCE_LUA: &str = r#"
if IsPlayerInWorld == nil then
    function IsPlayerInWorld()
        return true
    end
end
"#;

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const BNET_GLOBAL_DEFAULTS_LUA: &str = r#"
if BNGetNumFriends == nil then
    function BNGetNumFriends() return 0, 0, 0, 0 end
end
if BNGetNumFriendInvites == nil then
    function BNGetNumFriendInvites() return 0 end
end
"#;

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const DISPLAY_CHANNEL_DEFAULTS_LUA: &str = r#"
if GetNumDisplayChannels == nil then
    function GetNumDisplayChannels()
        return 0
    end
end
if GetChannelDisplayInfo == nil then
    function GetChannelDisplayInfo(_index)
        return nil
    end
end
"#;

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const GUILD_FACTION_DEFAULT_LUA: &str = r#"
if GetGuildFactionGroup == nil then
    function GetGuildFactionGroup() return 1 end
end
"#;

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const CAN_SHOW_ROLE_DEFAULT_LUA: &str = r#"
if CanShowSetRoleButton == nil then
    function CanShowSetRoleButton() return false end
end
"#;

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const ARTIFACT_EQUIPPED_DEFAULT_LUA: &str = r#"
if HasArtifactEquipped == nil then
    function HasArtifactEquipped() return false end
end
"#;

const INERT_GLOBAL_DEFAULTS_LUA: &str = r#"
C_Commentator = C_Commentator or __wow_namespace()
C_SocialRestrictions = C_SocialRestrictions or __wow_namespace()
C_FriendList = C_FriendList or __wow_namespace()
C_GuildBank = C_GuildBank or __wow_namespace()
"#;

// Base keybinding-category and Battle.net friend-info defaults. VERIFIED
// absent natively on Retail 70688 and Forever 70707 (cleanroom Q2/Q3), so
// model profiles skip this block entirely; older profiles keep base values.
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const ABSENT_DEFAULTS_LUA: &str = r#"
if ACCOUNT_BINDINGS == nil then ACCOUNT_BINDINGS = 1 end
if CHARACTER_BINDINGS == nil then CHARACTER_BINDINGS = 2 end
if CHARACTERBINDINGS == nil then CHARACTERBINDINGS = CHARACTER_BINDINGS end

if BNGetFriendInfo == nil then
    function BNGetFriendInfo() return nil end
end
"#;

// Older profiles without the modeled Rust producers keep these guarded
// stubs at base values. On Retail/Forever this whole block is compiled
// out at head, so these guards do not execute there. On base, the same
// block ran after register_globals/C API tables and the runtime surface
// but before region::register (env_init/mod.rs): UnitExists
// (globals/group_queries), C_SocialRestrictions.IsChatDisabled
// (c_social_restrictions), C_Commentator.IsSpectating (c_commentator),
// C_FriendList counts/ignore (missing_surface/friend_list), and
// IsOnTournamentRealm (global_observations) were already registered, so
// their base guards were no-ops. GetCurrentRegionName was registered
// later by region::register, which overwrites unconditionally, so it
// owned the final value. On Classic (no declaration and no
// runtime-selected loader for C_Commentator.SendAddonMessage), the
// sender stays nil; only Retail/PTR/Forever publish the Rust sender.
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const GUARDED_GLOBAL_DEFAULTS_LUA: &str = r#"
EVENT_TOAST_MANAGER_OFFSET_Y_OVERRIDE = false
CLOCK_TICKER_Y_OVERRIDE = CLOCK_TICKER_Y_OVERRIDE or false

if GetCurrentRegionName == nil then
    function GetCurrentRegionName() return "US" end
end
if UnitExists == nil then
    function UnitExists(unit)
        return unit == "player"
    end
end

if rawget(C_SocialRestrictions, "IsChatDisabled") == nil then
    -- INFERRED: other profiles have no modeled chat-disabled input.
    function C_SocialRestrictions.IsChatDisabled() return false end
end

if rawget(C_Commentator, "IsSpectating") == nil then
    function C_Commentator.IsSpectating() return false end
end
if rawget(C_FriendList, "GetNumFriends") == nil then
    function C_FriendList.GetNumFriends() return 0 end
end
if rawget(C_FriendList, "GetNumOnlineFriends") == nil then
    function C_FriendList.GetNumOnlineFriends() return 0 end
end
if rawget(C_FriendList, "GetNumIgnores") == nil then
    function C_FriendList.GetNumIgnores() return 0 end
end
if rawget(C_FriendList, "GetIgnoreName") == nil then
    function C_FriendList.GetIgnoreName() return nil end
end

if IsOnTournamentRealm == nil then
    function IsOnTournamentRealm()
        return false
    end
end

"#;

// The modern cursor presentation model owns these globals on Retail, PTR and
// Forever. Keep the existing guarded compatibility defaults on older profiles.
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const NATIVE_REGISTERED_GLOBAL_DEFAULTS_LUA: &str = r#"
if ClearCursorHoveredItem == nil then
    function ClearCursorHoveredItem()
        return nil
    end
end
if SetCursorHoveredItem == nil then
    function SetCursorHoveredItem(_itemLocation)
        return nil
    end
end
if SetCursorHoveredItemTradeItem == nil then
    function SetCursorHoveredItemTradeItem(_enabled)
        return nil
    end
end
if GetGuildRenameRequired == nil then
    function GetGuildRenameRequired()
        return false
    end
end
if WorldLootObjectExists == nil then
    function WorldLootObjectExists(_unit)
        return false
    end
end
if GetDefaultLanguage == nil then
    function GetDefaultLanguage() return "Common", 1 end
end
if GetAlternativeDefaultLanguage == nil then
    function GetAlternativeDefaultLanguage() return nil end
end
if GetNumLanguages == nil then
    function GetNumLanguages() return 1 end
end
if GetLanguageByIndex == nil then
    function GetLanguageByIndex(index)
        if index == 1 then return GetDefaultLanguage() end
        return nil
    end
end
if GetMaxBattlefieldID == nil then
    function GetMaxBattlefieldID() return 0 end
end
if IsActiveBattlefieldArena == nil then
    function IsActiveBattlefieldArena() return false end
end
if IsPVPTimerRunning == nil then
    function IsPVPTimerRunning() return false end
end
if GetActiveLootRollIDs == nil then
    function GetActiveLootRollIDs() return {} end
end
"#;

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const INERT_GUILD_PERKS_DEFAULT_LUA: &str = r#"
if GetNumGuildPerks == nil then
    function GetNumGuildPerks() return 0 end
end
if RequestGuildRewards == nil then
    function RequestGuildRewards()
        return nil
    end
end
"#;

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
const AVAILABLE_BANDWIDTH_DEFAULT_LUA: &str = r#"
if GetAvailableBandwidth == nil then
    function GetAvailableBandwidth()
        local bandwidthIn, bandwidthOut = GetNetStats()
        return math.max(tonumber(bandwidthIn) or 0, tonumber(bandwidthOut) or 0)
    end
end
"#;

// Historical/nonmainline profiles retain only their prior inert query.
#[cfg(not(any(
    all(
        feature = "retail-12-0-5",
        any(feature = "profile-retail", feature = "client-ptr")
    ),
    feature = "client-retail",
    feature = "client-wowforever"
)))]
const UNMODELED_SPELL_CONFIRMATION_QUERY_LUA: &str = r#"
if GetSpellConfirmationPromptsInfo == nil then
    function GetSpellConfirmationPromptsInfo()
        return {}
    end
end
"#;

// Profiles without the modeled native registration keep the inert compatibility value.
#[cfg(not(any(
    all(feature = "profile-retail", feature = "retail-12-1-5"),
    feature = "client-wowforever"
)))]
const SOCIAL_UI_DEFAULTS_LUA: &str = r#"
C_SocialUI = C_SocialUI or __wow_namespace()
if rawget(C_SocialUI, "IsSystemEnabled") == nil then
    function C_SocialUI.IsSystemEnabled() return false end
end
"#;

#[cfg(not(all(feature = "profile-retail", feature = "retail-12-1-5")))]
const CINEMATIC_SUMMARY_DEFAULT_LUA: &str = r#"
-- No cinematic ever plays (InCinematic is a false stub), so there is no summary;
-- the documented result is a non-nil string. Replace with cinematic playback state.
if GetCurrentCinematicSummary == nil then
    function GetCurrentCinematicSummary() return "" end
end
"#;

#[cfg(not(all(feature = "profile-retail", feature = "retail-12-1-5")))]
const SOCIAL_SETTINGS_DEFAULTS_LUA: &str = r#"
if type(GetBuildInfo) == "function" and select(4, GetBuildInfo()) >= 120100 then
    if rawget(C_SocialRestrictions, "IsFriendsDisabled") == nil then
        function C_SocialRestrictions.IsFriendsDisabled() return false end
    end
end
"#;

/// Classic clients have `GetCurrentCinematicSummary` (their `MovieFrame.lua`
/// calls it) although their interface numbers are lower than 12.0.5.
/// Wrath 3.3.5a has no such function.
#[cfg(not(all(feature = "profile-retail", feature = "retail-12-1-5")))]
fn has_cinematic_summary() -> bool {
    use crate::client_profile::{ACTIVE, CLIENT_INTERFACE, ClientProfile};
    match ACTIVE {
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary => true,
        ClientProfile::Wrath => false,
        _ => CLIENT_INTERFACE >= 120005,
    }
}

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(any(
        all(
            feature = "retail-12-0-5",
            any(feature = "profile-retail", feature = "client-ptr")
        ),
        feature = "client-retail",
        feature = "client-wowforever"
    )))]
    lua.exec(UNMODELED_SPELL_CONFIRMATION_QUERY_LUA)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    lua.exec(UNMODELED_WORLD_PRESENCE_LUA)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    lua.exec(DISPLAY_CHANNEL_DEFAULTS_LUA)?;
    lua.exec(INERT_GLOBAL_DEFAULTS_LUA)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    apply_nonmodel_bootstrap_defaults(lua)?;
    #[cfg(not(all(feature = "client-retail", feature = "retail-12-1-5")))]
    apply_social_and_download_defaults(lua)?;
    Ok(())
}

#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
fn apply_nonmodel_bootstrap_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    lua.exec(ABSENT_DEFAULTS_LUA)?;
    lua.exec(GUARDED_GLOBAL_DEFAULTS_LUA)?;
    lua.exec(ARTIFACT_EQUIPPED_DEFAULT_LUA)?;
    lua.exec(GUILD_FACTION_DEFAULT_LUA)?;
    lua.exec(CAN_SHOW_ROLE_DEFAULT_LUA)?;
    lua.exec(NATIVE_REGISTERED_GLOBAL_DEFAULTS_LUA)?;
    Ok(())
}

#[cfg(not(all(feature = "client-retail", feature = "retail-12-1-5")))]
fn apply_social_and_download_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    lua.exec(INERT_GUILD_PERKS_DEFAULT_LUA)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    lua.exec(BNET_GLOBAL_DEFAULTS_LUA)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    lua.exec(AVAILABLE_BANDWIDTH_DEFAULT_LUA)?;
    #[cfg(not(all(feature = "profile-retail", feature = "retail-12-1-5")))]
    lua.exec(SOCIAL_SETTINGS_DEFAULTS_LUA)?;
    #[cfg(not(all(feature = "profile-retail", feature = "retail-12-1-5")))]
    if has_cinematic_summary() {
        lua.exec(CINEMATIC_SUMMARY_DEFAULT_LUA)?;
    }
    #[cfg(not(any(
        all(feature = "profile-retail", feature = "retail-12-1-5"),
        feature = "client-wowforever"
    )))]
    if cfg!(feature = "retail-12-1-0") {
        lua.exec(SOCIAL_UI_DEFAULTS_LUA)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    const INERT_DEFAULTS_CHECK_LUA: &str = r#"
if GetCurrentRegionName() ~= "US" then return "region" end
local bnetTotal, bnetOnline, bnetFavorite, bnetFavoriteOnline = BNGetNumFriends()
if bnetTotal ~= EXPECTED_BNET_COUNTS[1] or bnetOnline ~= EXPECTED_BNET_COUNTS[2] or bnetFavorite ~= EXPECTED_BNET_COUNTS[3] or bnetFavoriteOnline ~= EXPECTED_BNET_COUNTS[4] then return "bnet_counts" end
if BNGetNumFriendInvites() ~= 0 then return "bnet_invites" end
if EXPECTED_BNET_INFO == "absent" then
    if rawget(_G, "BNGetFriendInfo") ~= nil then return "bnet_info" end
elseif BNGetFriendInfo(1) ~= nil then return "bnet_info" end
local languageName, languageID = GetDefaultLanguage()
if languageName ~= "Common" or languageID ~= EXPECTED_DEFAULT_LANGUAGE_ID then return "language" end
if GetAlternativeDefaultLanguage() ~= nil then return "alt_language" end
if GetNumLanguages() ~= 1 then return "num_languages" end
local indexedLanguageName, indexedLanguageID = GetLanguageByIndex(1)
if indexedLanguageName ~= "Common" or indexedLanguageID ~= EXPECTED_DEFAULT_LANGUAGE_ID then return "indexed_language" end
if GetLanguageByIndex(2) ~= nil then return "missing_indexed_language" end
if GetMaxBattlefieldID() ~= EXPECTED_MAX_BATTLEFIELD_ID then return "battlefield_id" end
if IsActiveBattlefieldArena() ~= false then return "battlefield_arena" end
if IsPVPTimerRunning() ~= false then return "pvp_timer" end
if HasArtifactEquipped() ~= false then return "artifact" end
if UnitExists("player") ~= true or UnitExists("target") ~= false then return "unit" end
if EXPECTED_TOAST_OVERRIDE == "absent" then
    if rawget(_G, "EVENT_TOAST_MANAGER_OFFSET_Y_OVERRIDE") ~= nil then return "toast_offset" end
elseif EVENT_TOAST_MANAGER_OFFSET_Y_OVERRIDE ~= false then return "toast_offset" end
if EXPECTED_CLOCK_OVERRIDE == "absent" then
    if rawget(_G, "CLOCK_TICKER_Y_OVERRIDE") ~= nil then return "clock_ticker" end
elseif CLOCK_TICKER_Y_OVERRIDE ~= false then return "clock_ticker" end
if C_SocialRestrictions.IsChatDisabled() ~= false then return "social" end
if C_Commentator.IsSpectating() ~= false then return "spectating" end
if EXPECTED_SEND_CODE == "absent" then
    if rawget(C_Commentator, "SendAddonMessage") ~= nil then return "send" end
elseif C_Commentator.SendAddonMessage("A", "B", "WHISPER") ~= 6 then
    return "send"
end
if type(C_GuildBank) ~= "table" then return "guild_bank" end
if type(C_FriendList.GetNumFriends()) ~= "number" then return "friends" end
if type(C_FriendList.GetNumOnlineFriends()) ~= "number" then return "online_friends" end
if C_FriendList.GetNumIgnores() ~= 0 then return "ignores" end
if C_FriendList.GetIgnoreName(1) ~= nil then return "ignore_name" end
if EXPECTED_ABSENT_DEFAULTS == "absent" then
    if rawget(_G, "ACCOUNT_BINDINGS") ~= nil then return "bindings" end
    if rawget(_G, "CHARACTER_BINDINGS") ~= nil then return "bindings" end
    if rawget(_G, "CHARACTERBINDINGS") ~= nil then return "bindings" end
elseif ACCOUNT_BINDINGS ~= 1 or CHARACTER_BINDINGS ~= 2 or CHARACTERBINDINGS ~= CHARACTER_BINDINGS then
    return "bindings"
end
if IsOnTournamentRealm() ~= false then return "tournament" end
if GetNumDisplayChannels() ~= 0 then return "display_channels" end
if GetChannelDisplayInfo(1) ~= nil then return "channel_display_info" end
if Ambiguate("Alyth-Realm", "short") ~= "Alyth" then return "ambiguate_short" end
if Ambiguate("Alyth-Realm", "none") ~= "Alyth-Realm" then return "ambiguate_none" end
if AreTalentsLocked() ~= false then return "talents_locked" end
if GetGuildFactionGroup() ~= EXPECTED_GUILD_FACTION then return "guild_faction" end
if WorldLootObjectExists("player") ~= false then return "world_loot_object" end
if CanShowSetRoleButton() ~= false then return "role_button" end
if #GetSpellConfirmationPromptsInfo() ~= 0 then return "spell_prompts" end
if #GetActiveLootRollIDs() ~= 0 then return "loot_rolls" end
if GetNumArenaOpponents() ~= 0 then return "arena" end
if GetNumArenaOpponentSpecs() ~= 0 then return "arena_specs" end
return "ok"
"#;

    fn expected_override(env: &WowLuaEnv, name: &str) {
        let value = if cfg!(any(
            feature = "client-retail",
            feature = "client-wowforever"
        )) {
            "absent"
        } else {
            "false"
        };
        let assignment = format!("EXPECTED_{name} = \"{value}\"");
        env.exec(&assignment)
            .expect("override expectation should be set");
    }

    fn is_model_profile() -> bool {
        cfg!(any(
            feature = "client-retail",
            feature = "client-wowforever"
        ))
    }

    fn expected_absent_defaults(env: &WowLuaEnv) {
        let value = if is_model_profile() { "absent" } else { "base" };
        env.exec(&format!("EXPECTED_ABSENT_DEFAULTS = \"{value}\""))
            .expect("absent-defaults expectation should be set");
        env.exec(&format!("EXPECTED_BNET_INFO = \"{value}\""))
            .expect("BNGetFriendInfo expectation should be set");
        // Sender registration (retail-12-0-0 / client-wowforever: Retail,
        // PTR, Forever) validates WHISPER routing and returns 6 without a
        // target. Classic publishes no sender, so the check expects nil.
        let send_code = if cfg!(any(
            feature = "retail-12-0-0",
            feature = "client-wowforever"
        )) {
            "whisper_target_required"
        } else {
            "absent"
        };
        env.exec(&format!("EXPECTED_SEND_CODE = \"{send_code}\""))
            .expect("send expectation should be set");
    }

    fn install_expected_value_assignments(env: &WowLuaEnv) {
        let guild_faction = if is_model_profile() { -1 } else { 1 };
        let bnet_counts = expected_bnet_counts();
        let language_id = expected_default_language_id();
        let battlefield_id = expected_max_battlefield_id();
        env.exec(&format!(
            "EXPECTED_GUILD_FACTION = {guild_faction}; EXPECTED_BNET_COUNTS = {{{}, {}, {}, {}}}; EXPECTED_DEFAULT_LANGUAGE_ID = {language_id}; EXPECTED_MAX_BATTLEFIELD_ID = {battlefield_id}",
            bnet_counts.0, bnet_counts.1, bnet_counts.2, bnet_counts.3
        ))
        .expect("expected default values should be set");
    }

    fn expected_bnet_counts() -> (i32, i32, i32, i32) {
        if is_model_profile() {
            (2, 1, 1, 0)
        } else {
            (0, 0, 0, 0)
        }
    }

    fn configure_expected_defaults(env: &WowLuaEnv) {
        expected_override(&env, "TOAST_OVERRIDE");
        expected_override(&env, "CLOCK_OVERRIDE");
        expected_absent_defaults(env);
        install_expected_value_assignments(env);
    }

    fn expected_default_language_id() -> i32 {
        if cfg!(any(
            feature = "client-retail",
            feature = "client-wowforever"
        )) {
            7
        } else {
            1
        }
    }

    fn expected_max_battlefield_id() -> i32 {
        if cfg!(any(
            feature = "client-retail",
            feature = "client-wowforever"
        )) {
            3
        } else {
            0
        }
    }

    fn default_language_check() -> String {
        let world_check = if cfg!(any(
            feature = "client-retail",
            feature = "client-wowforever"
        )) {
            r#"if IsPlayerInWorld() ~= false then return "player_world" end"#
        } else {
            r#"if IsPlayerInWorld() ~= true then return "player_world" end"#
        };
        [world_check, INERT_DEFAULTS_CHECK_LUA].join("\n")
    }

    #[test]
    // Loot-spec assertions moved to tests/loot_specialization.rs: the selected
    // UnitPopupSharedButtonMixins.lua:1824,1854,1902 consumes the modeled globals.
    fn installs_region_social_and_group_defaults() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        configure_expected_defaults(&env);
        let result: String = env
            .eval(&default_language_check())
            .expect("inert defaults should be callable");
        assert_eq!(result, "ok");
    }

    fn install_preservation_fixture(env: &WowLuaEnv) {
        env.exec(PRESERVATION_FIXTURE_LUA)
            .expect("fixture should install existing members");
    }

    fn reapply_bootstrap_preserving_members(env: &WowLuaEnv) {
        let mut lua = env.lua.borrow_mut();
        super::apply_bootstrap(&mut lua).expect("inert defaults should apply");
    }

    fn assert_preservation_probe(env: &WowLuaEnv) {
        let result: String = env
            .eval(PRESERVATION_PROBE_LUA)
            .expect("preservation probe should run");
        assert_eq!(result, "ok");
        assert_unit_in_subgroup_publication(env);
    }

    #[test]
    fn preserves_existing_members() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        configure_expected_defaults(&env);
        install_preservation_fixture(&env);
        reapply_bootstrap_preserving_members(&env);
        assert_preservation_probe(&env);
    }

    const PRESERVATION_FIXTURE_LUA: &str = r#"
            function IsPlayerInWorld() return false end
            function GetCurrentRegionName() return "EU" end
            function GetAlternativeDefaultLanguage() return "Orcish", 2 end
            function GetNumLanguages() return 2 end
            function GetLanguageByIndex(index)
                if index == 1 then return "Common", 1 end
                if index == 2 then return "Orcish", 2 end
                return nil
            end
            function IsPVPTimerRunning() return true end
            function HasArtifactEquipped() return true end
            C_SocialRestrictions.IsChatDisabled = function() return true end
            C_Commentator.ExistingMember = 7
            C_FriendList.GetNumFriends = function() return 3 end
            EVENT_TOAST_MANAGER_OFFSET_Y_OVERRIDE = true
            CLOCK_TICKER_Y_OVERRIDE = true
            ACCOUNT_BINDINGS = 9
            function BNGetNumFriends() return 5, 4, 3, 2 end
            function Ambiguate() return "Existing" end
            function WorldLootObjectExists() return true end
            function GetNumArenaOpponentSpecs() return 3 end
            "#;

    const PRESERVATION_PROBE_LUA: &str = r#"
                if IsPlayerInWorld() ~= false then return "overwrote_world_state" end
                if GetCurrentRegionName() ~= "EU" then return "overwrote_global" end
                local altLanguageName, altLanguageID = GetAlternativeDefaultLanguage()
                if altLanguageName ~= "Orcish" or altLanguageID ~= 2 then return "overwrote_alt_language" end
                if GetNumLanguages() ~= 2 then return "overwrote_num_languages" end
                local indexedLanguageName, indexedLanguageID = GetLanguageByIndex(2)
                if indexedLanguageName ~= "Orcish" or indexedLanguageID ~= 2 then return "overwrote_indexed_language" end
                if IsPVPTimerRunning() ~= true then return "overwrote_pvp_timer" end
                if HasArtifactEquipped() ~= true then return "overwrote_artifact" end
                if C_SocialRestrictions.IsChatDisabled() ~= true then return "overwrote_namespace_member" end
                if C_Commentator.ExistingMember ~= 7 then return "lost_member" end
                if EXPECTED_SEND_CODE == "absent" then
                    if rawget(C_Commentator, "SendAddonMessage") ~= nil then return "send_publication" end
                elseif type(C_Commentator.SendAddonMessage) ~= "function" then return "missing_default" end
                if C_FriendList.GetNumFriends() ~= 3 then return "overwrote_friend_list" end
                if type(C_FriendList.GetNumOnlineFriends) ~= "function" then return "missing_friend_default" end
                if ACCOUNT_BINDINGS ~= 9 then return "overwrote_binding" end
                local total, online, favorite, mobile = BNGetNumFriends()
                if total ~= 5 or online ~= 4 or favorite ~= 3 or mobile ~= 2 then return "overwrote_bnet_counts" end
                if Ambiguate("A-B", "short") ~= "Existing" then return "overwrote_ambiguate" end
                if type(BNGetNumFriendInvites) ~= "function" then return "missing_bnet_default" end
                if WorldLootObjectExists("player") ~= true then return "overwrote_world_loot_object" end
                if type(ClearCursorHoveredItem) ~= "function" then return "missing_cursor_hover_default" end
                if GetNumGuildPerks() ~= 0 then return "bad_guild_perks_default" end
                if GetNumArenaOpponentSpecs() ~= 3 then return "overwrote_arena_specs" end
                if EXPECTED_TOAST_OVERRIDE == "absent" then
                    if rawget(_G, "EVENT_TOAST_MANAGER_OFFSET_Y_OVERRIDE") ~= true then return "toast_offset_overwrite" end
                elseif EVENT_TOAST_MANAGER_OFFSET_Y_OVERRIDE ~= false then return "toast_offset_overwrite" end
                if CLOCK_TICKER_Y_OVERRIDE ~= true then return "overwrote_clock_ticker" end
                return "ok"
                "#;

    fn assert_unit_in_subgroup_publication(env: &WowLuaEnv) {
        if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
            env.exec("assert(UnitInSubgroup == nil)")
                .expect("Wrath does not publish UnitInSubgroup");
            return;
        }
        env.exec(
            r#"
            assert(type(UnitInSubgroup) == "function")
            assert(select('#', UnitInSubgroup("player")) == 1)
            assert(UnitInSubgroup("player") == false)
            "#,
        )
        .expect("profile publishes UnitInSubgroup with one false result and no owner");
    }
}
