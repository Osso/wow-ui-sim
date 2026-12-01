//! Explicit empty-state queries exposed after removal of C_* synthesis.
//!
//! Missing systems: quest-session coordination, client scenes, legacy frame
//! visibility policy, lobby matchmaking, covenant calling service snapshots,
//! and character boost/services popup state.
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

install(C_QuestSession, "CanStart", function() return false end)
install(C_QuestSession, "CanStop", function() return false end)
install(C_QuestSession, "Exists", function() return false end)
install(C_QuestSession, "HasJoined", function() return false end)
install(C_QuestSession, "HasPendingCommand", function() return false end)
-- QuestSessionConstantsDocumentation.lua:13: QuestSessionCommand.None = 0.
install(C_QuestSession, "GetPendingCommand", function() return 0 end)
install(C_QuestSession, "GetAvailableSessionCommand", function() return 0 end)
install(C_QuestSession, "GetProposedMaxLevelForSession", function() return 0 end)
install(C_QuestSession, "GetSessionBeginDetails", function() return nil end)
install(C_QuestSession, "GetSuperTrackedQuest", function() return nil end)
install(C_LobbyMatchmakerInfo, "IsInQueue", function() return false end)
"#;

const MODERN_DEFAULTS: &str = r#"
local function install(namespace, name, fn)
    if rawget(namespace, name) == nil then
        namespace[name] = fn
    end
end

-- These functions/namespaces are declared only in Retail, PTR, and Forever.
install(C_ClientScene, "IsSceneTypeActive", function(desiredSceneType) return false end)
install(C_LobbyMatchmakerInfo, "GetQueueFromMainlineEnabled", function() return false end)
-- Queued-detail queries are not needed on the disabled/no-queue startup path.
-- Do not invent a non-nil PartyPlaylistEntry or silently accept queue commands.
if rawget(_G, "C_CovenantCallings") == nil then C_CovenantCallings = {} end
install(C_CovenantCallings, "RequestCallings", function()
    -- Complete the documented request with an empty BountyInfo array. FireEvent
    -- uses the existing synchronous dispatcher; this is not a discarded request.
    FireEvent("COVENANT_CALLINGS_UPDATED", {})
end)

-- Consumer-inferred signature in BoostTutorial.lua:224, not API-doc-declared.
-- Missing system: character boost/services popup state. User-approved false
-- policy; retire when that state is modeled. Same consumer in Retail/PTR/Forever.
if rawget(_G, "C_CharacterServicesPublic") == nil then C_CharacterServicesPublic = {} end
install(C_CharacterServicesPublic, "ShouldSeeControlPopup", function() return false end)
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
        ClientProfile::Mists
            | ClientProfile::Era
            | ClientProfile::Anniversary
            | ClientProfile::WowForever
    ) {
        // Missing combat-text event payload stream. Retire when c_api owns event
        // payload routing. These four cached docs declare an empty Returns list.
        lua.exec(
            r#"
            if rawget(C_CombatText, "GetCurrentEventInfo") == nil then
                function C_CombatText.GetCurrentEventInfo() end
            end
        "#,
        )?;
    }
    lua.exec(SESSION_AND_QUEUE_DEFAULTS)?;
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
        lua.exec(MODERN_DEFAULTS)?;
    }
    if matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever) {
        lua.exec(
            r#"
            C_FrameManager = C_FrameManager or {}
            if rawget(C_FrameManager, "GetFrameVisibilityState") == nil then
                rawset(C_FrameManager, "GetFrameVisibilityState", function(_frameType) return false end)
            end
        "#,
        )?;
    }
    if ACTIVE == ClientProfile::Ptr {
        lua.exec(
            r#"
            if rawget(C_CovenantCallings, "AreCallingsUnlocked") == nil then
                function C_CovenantCallings.AreCallingsUnlocked() return false end
            end
        "#,
        )?;
    }
    Ok(())
}
