//! Namespaces that the stock startup reads on every client but Wrath.
//! Contract: `docs/specs/quest-session-controls.md`, `mainline-lobby-queue-membership.md` and
//! `combat-text-current-event.md`.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn run(code: &str) {
    let env = WowLuaEnv::new().expect("create environment");
    env.exec(code).unwrap_or_else(|error| panic!("{error}"));
}

#[test]
fn the_quest_session_follows_the_host() {
    run(r#"
        assert(not C_QuestSession.CanStart() and not C_QuestSession.Exists())
        A_Admin.SetQuestSession("eligible")
        assert(C_QuestSession.CanStart())
        C_QuestSession.RequestSessionStart()
        assert(C_QuestSession.HasPendingCommand())
        A_Admin.SetQuestSession("owner")
        assert(C_QuestSession.HasJoined() and C_QuestSession.CanStop())
    "#);
}

#[test]
fn the_session_quest_is_the_super_tracked_quest() {
    run(r#"
        assert(C_QuestSession.GetSuperTrackedQuest() == nil)
        C_QuestSession.SetQuestIsSuperTracked(76, true)
        assert(C_QuestSession.GetSuperTrackedQuest() == 76)
        C_QuestSession.SetQuestIsSuperTracked(76, false)
        assert(C_QuestSession.GetSuperTrackedQuest() == nil)
    "#);
}

#[test]
fn the_lobby_queue_follows_the_host() {
    run(r#"
        assert(C_LobbyMatchmakerInfo.IsInQueue() == false)
        A_Admin.SetMainlineLobbyQueued(true)
        assert(C_LobbyMatchmakerInfo.IsInQueue() == true)
    "#);
}

#[test]
fn a_combat_text_event_has_its_payload_only_while_it_runs() {
    run(r#"
        local count, amount
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("COMBAT_TEXT_UPDATE")
        frame:SetScript("OnEvent", function()
            count = select('#', C_CombatText.GetCurrentEventInfo())
            amount = C_CombatText.GetCurrentEventInfo()
        end)
        A_Admin.FireEvent("COMBAT_TEXT_UPDATE", "DAMAGE", 12)
        assert(count == 1 and amount == 12, tostring(amount))
        assert(select('#', C_CombatText.GetCurrentEventInfo()) == 0)
    "#);
}

/// Forever reads the same models as Retail.
#[cfg(modern_retail_api)]
#[test]
fn callings_mentors_and_managed_frames_follow_the_host() {
    run(r#"
        local rows
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("COVENANT_CALLINGS_UPDATED")
        frame:SetScript("OnEvent", function(_, _, callings) rows = callings end)
        C_CovenantCallings.RequestCallings()
        assert(#rows == 0)
        A_Admin.SetCovenantCallings('[{"questID":76,"factionID":1,"icon":2,"numObjectives":3}]')
        C_CovenantCallings.RequestCallings()
        assert(#rows == 1 and rows[1].questID == 76)

        assert(C_PlayerMentorship.IsMentorRestricted())
        assert(not C_PlayerMentorship.IsActivePlayerConsideredNewcomer())
        A_Admin.SetPlayerMentorship('{"level":60,"newcomer":true,"restricted":false}')
        assert(C_PlayerMentorship.GetMentorLevelRequirement() == 60)
        assert(C_PlayerMentorship.IsActivePlayerConsideredNewcomer())

        assert(C_FrameManager.GetFrameVisibilityState(0) == false)
        A_Admin.SetManagedFrameVisibility(0, true)
        assert(C_FrameManager.GetFrameVisibilityState(0) == true)
    "#);
}
