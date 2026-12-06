//! Explicit empty-state queries exposed after removal of C_* synthesis.
//!
//! Missing systems: quest-session invitations, frame visibility, lobby matchmaking,
//! covenant calling snapshots and character services popups.
//! Retire each namespace's defaults when that backing system supplies queries
//! (and calling request completion) through c_api. Ordinary quest/LFG/widget
//! state does not model these separate service contracts.
//!
//! Values below are simulator empty-state choices consistent with cached API
//! return types, not documented client defaults or native-parity evidence.
//! Commands without a modeled effect are deliberately absent, not accept-and-drop.

use crate::client_profile::{ACTIVE, ClientProfile};

const SESSION_AND_QUEUE_DEFAULTS: &str = r#"
local function install(namespace, name, fn)
    if rawget(namespace, name) == nil then
        namespace[name] = fn
    end
end

-- These namespaces are declared in all cached profiles except Wrath.
if rawget(_G, "C_QuestSession") == nil then C_QuestSession = {} end
if rawget(_G, "C_ClientScene") == nil then C_ClientScene = {} end
if rawget(_G, "C_LobbyMatchmakerInfo") == nil then C_LobbyMatchmakerInfo = {} end

if not modeledQuestSession then
    for _, name in ipairs({"CanStart", "CanStop", "Exists", "HasJoined", "HasPendingCommand"}) do install(C_QuestSession, name, function() return false end) end
    for _, name in ipairs({"GetPendingCommand", "GetAvailableSessionCommand", "GetProposedMaxLevelForSession"}) do install(C_QuestSession, name, function() return 0 end) end
    install(C_QuestSession, "GetSessionBeginDetails", function() return nil end)
end
install(C_QuestSession, "GetSuperTrackedQuest", function() return nil end)
if not modeledLobbyQueue then
    install(C_LobbyMatchmakerInfo, "IsInQueue", function() return false end)
end
"#;

const MODERN_DEFAULTS: &str = r#"
local function install(namespace, name, fn)
    if rawget(namespace, name) == nil then
        namespace[name] = fn
    end
end

-- These functions/namespaces are declared only in Retail, PTR, and Forever.
-- Queued-detail queries are not needed on the disabled/no-queue startup path.
-- Do not invent a non-nil PartyPlaylistEntry or silently accept queue commands.
if rawget(_G, "C_CovenantCallings") == nil then C_CovenantCallings = {} end
if not modeledCallings then
install(C_CovenantCallings, "RequestCallings", function()
    -- Complete the documented request with an empty BountyInfo array. FireEvent
    -- uses the existing synchronous dispatcher; this is not a discarded request.
    FireEvent("COVENANT_CALLINGS_UPDATED", {})
end)
end

"#;

// Forever declares these members, but has no mentor membership/eligibility,
// flyout artwork metadata, combat-text event payload stream, or Recent Allies
// game-type support policy. Retire each default when the corresponding c_api
// producer owns that state. Existing spell_flyouts has no texture field; do not
// reuse its legacy tuple-shaped GetFlyoutInfo as C_Flyout's structured result.
const FOREVER_DEFAULTS: &str = r#"
local function install(namespace, name, fn)
    if rawget(namespace, name) == nil then
        namespace[name] = fn
    end
end

if rawget(_G, "C_Flyout") == nil then C_Flyout = {} end
-- MayReturnNothing=true: unknown artwork returns no values, not a fake fileID.
install(C_Flyout, "GetFlyoutTexture", function(flyoutID) end)

if rawget(_G, "C_PlayerMentorship") == nil then C_PlayerMentorship = {} end
install(C_PlayerMentorship, "IsActivePlayerConsideredNewcomer", function() return false end)
install(C_PlayerMentorship, "IsMentorRestricted", function() return true end)
install(C_PlayerMentorship, "GetMentorLevelRequirement", function() return nil end)
install(C_PlayerMentorship, "GetMentorRequirements", function() return {}, {}, 0 end)

-- Namespace, active unit and enabled queries are supplied by shared c_api state.
install(C_RecentAllies, "IsSystemSupported", function() return false end)
install(C_RecentAllies, "IsInteractionCategoryFilterSupportedForCurrentGameType", function(filter) return false end)
-- Do not fabricate request completion, readiness, mutations or populated lookups.
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    if matches!(
        ACTIVE,
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary
    ) {
        // Retire when c_api models combat-text event payload routing.
        lua.exec(
            r#"
            if rawget(C_CombatText, "GetCurrentEventInfo") == nil then
                function C_CombatText.GetCurrentEventInfo() end
            end
        "#,
        )?;
    }
    let modeled = matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever);
    let modeled_lobby = ACTIVE == ClientProfile::Retail;
    lua.exec(&format!(
        "local modeledQuestSession = {modeled}\nlocal modeledLobbyQueue = {modeled_lobby}\n{SESSION_AND_QUEUE_DEFAULTS}"
    ))?;
    apply_modern_defaults(lua)?;
    if ACTIVE == ClientProfile::WowForever {
        lua.exec(FOREVER_DEFAULTS)?;
    }
    Ok(())
}

fn apply_modern_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        let modeled = ACTIVE == ClientProfile::Retail;
        lua.exec(&format!(
            "local modeledCallings = {modeled}\n{MODERN_DEFAULTS}"
        ))?;
    }
    if matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever) {
        lua.exec(
            r#"
            if rawget(C_LobbyMatchmakerInfo, "GetQueueFromMainlineEnabled") == nil then
                function C_LobbyMatchmakerInfo.GetQueueFromMainlineEnabled() return false end
            end
            C_FrameManager = C_FrameManager or {}
            if rawget(C_FrameManager, "GetFrameVisibilityState") == nil then
                rawset(C_FrameManager, "GetFrameVisibilityState", function(_frameType) return false end)
            end
        "#,
        )?;
    }
    if ACTIVE == ClientProfile::Ptr {
        apply_ptr_defaults(lua)?;
    }
    Ok(())
}

fn apply_ptr_defaults(lua: &mut rilua::Lua) -> crate::Result<()> {
    lua.exec(
            r#"
            C_CharacterServicesPublic = C_CharacterServicesPublic or {}
            if rawget(C_CharacterServicesPublic, "ShouldSeeControlPopup") == nil then
                function C_CharacterServicesPublic.ShouldSeeControlPopup() return false end
            end
            C_ClientScene.IsSceneTypeActive = C_ClientScene.IsSceneTypeActive or function() return false end
            if rawget(C_CovenantCallings, "AreCallingsUnlocked") == nil then
                function C_CovenantCallings.AreCallingsUnlocked() return false end
            end
        "#,
    )?;
    Ok(())
}
