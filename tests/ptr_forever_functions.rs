//! Functions that PTR and Forever document and the other clients do not have.
#![cfg(ptr_forever_api)]

use wow_ui_sim::lua_api::WowLuaEnv;

/// Each row is one group: the calls of the stock consumers and the state that they read back.
const GROUPS: &[(&str, &str)] = &[
    (
        "BlizzCon kiosk",
        r##"
        assert(C_BlizzCon2026.IsActive() == false)
        assert(C_BlizzCon2026.IsColdSwapFeatureEnabled() == false)
        C_BlizzCon2026.SetExperience(Enum.Bc26Experience.Dungeon)
        assert(C_BlizzCon2026.GetExperience() == Enum.Bc26Experience.Dungeon)
        assert(not pcall(C_BlizzCon2026.SetExperience, 2))
        "##,
    ),
    (
        "trainer window",
        r##"
        local categorized = C_Trainer.GetCategorizeTrainerUI()
        C_Trainer.SetCategorizeTrainerUI(not categorized)
        assert(C_Trainer.GetCategorizeTrainerUI() == not categorized)
        assert(C_Trainer.GetTrainerType() == Enum.TrainerType.General)
        "##,
    ),
    (
        "solo roles",
        r##"
        C_LFGListRoles.SetRoles({ tank = false, healer = true, dps = false })
        local roles = C_LFGListRoles.GetRoles()
        assert(roles.healer and not roles.tank and not roles.dps)
        "##,
    ),
    (
        "shard transfer",
        r##"
        assert(GetEvictionTimeRemaining() == 0)
        A_Admin.SetShardTransferOffer("Shard", 60)
        local left = GetEvictionTimeRemaining()
        assert(left > 0 and left <= 60, left)
        C_PlayerInteractionManager.ShardTransferConfirm()
        assert(GetEvictionTimeRemaining() == 0)
        "##,
    ),
    (
        "names and tutorial",
        r##"
        local link = C_NameUtil.ReplaceSurnameSeparatorWithLinkSeparator("First Last")
        assert(link == "First-Last", link)
        C_Tutorial.SendTutorialStartButtonTelem(true)
        assert(A_Admin.GetTutorialStartChoices()[1] == true)
        "##,
    ),
    (
        "raid markers",
        r##"
        assert(GetNextAvailableRaidTargetMarkerIndex(3) == 3)
        assert(GetNextAvailableRaidTargetMarkerIndex(1, true) == 1)
        assert(not pcall(GetNextAvailableRaidTargetMarkerIndex, 9))
        "##,
    ),
    (
        "loot, quests, targeting and reload",
        r##"
        C_AutoLoot.SetUseAutoLootToggle(true)
        C_LootFrame.TryAutoLoot()
        assert(type(C_QuestLog.GetQuestTimers()) == "table")
        assert(C_QuestLog.IsEliteQuest(1) == false)
        C_GamepadTargeting.SetFilter(Enum.GamepadTargetingFilters.Hostile)
        C_GamepadTargeting.Enable()
        C_GamepadTargeting.Disable()
        local x, y = GetCursorCenterPosition()
        assert(type(x) == "number" and type(y) == "number")
        assert(C_ActionBar.IsInterruptAction(1) == false)
        assert(type(UIReload) == "function" and type(ToggleSit) == "function")
        "##,
    ),
    (
        "pointer",
        r##"
        C_Spell.PlaceTargetingSpellAtCursor()
        assert(SpellIsTargeting() == false)
        assert(UnitHasMouseoverHighlight("player") == false)
        "##,
    ),
    (
        "item deletion",
        r##"
        assert(select("#", C_Item.DeleteItem("Item-0-0-0")) == 0)
        assert(select("#", C_Item.ConfirmDeleteItem("Item-0-0-0")) == 0)
        assert(not pcall(C_Item.ConfirmDeleteItem))
        "##,
    ),
    (
        "major factions",
        r##"
        assert(C_MajorFactions.GetMajorFactionProgressionInfo(-1) == nil)
        assert(C_MajorFactions.GetTotalReputationForRenownLevel(-1, 1) == 0)
        "##,
    ),
];

#[test]
fn ptr_and_forever_functions_use_the_shared_state() {
    let env = WowLuaEnv::new().unwrap();
    let failures: Vec<String> = GROUPS
        .iter()
        .filter_map(|(name, script)| {
            env.exec(script)
                .err()
                .map(|error| format!("{name}: {error}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
