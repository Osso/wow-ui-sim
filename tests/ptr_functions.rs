//! Functions that only PTR has: `docs/specs/talebound.md` and `docs/specs/ptr-functions.md`.
#![cfg(feature = "client-ptr")]

use wow_ui_sim::lua_api::WowLuaEnv;

/// `heard(event)` gives the arguments of the last such event, or nil.
const LISTENER: &str = r##"
    local last = {}
    local listener = CreateFrame("Frame")
    listener:SetScript("OnEvent", function(_, event, ...) last[event] = { ... } end)
    for _, event in ipairs({ "SCRIBE_CLASS_CHANGED", "TALE_RUN_CLEAR_RESULT",
        "GAME_MODE_EXP_BAR_DATA_UPDATED", "SECURE_TRANSFER_CONFIRM_VC_PRODUCT_PURCHASE" }) do
        listener:RegisterEvent(event)
    end
    function heard(event)
        local arguments = last[event]
        last[event] = nil
        return arguments
    end
"##;

/// Each row is one group: the calls of the stock consumers and the state that they read back.
const GROUPS: &[(&str, &str)] = &[
    (
        "scribe classes",
        r##"
        local ids = Enum.ScribeClassID
        assert(C_ScribeUI.GetCurrClassID() == ids.None)
        assert(C_ScribeUI.GetClassInfoFromClassID(ids.None) == nil)
        local names, trees = {}, {}
        for _, id in ipairs({ ids.Witch, ids.Slayer, ids.Inquisitor }) do
            local info = C_ScribeUI.GetClassInfoFromClassID(id)
            assert(C_Texture.GetAtlasInfo(info.classTextureAtlasName), info.className)
            assert(info.classDescription ~= "")
            table.insert(names, info.className)
            assert(not trees[info.traitTreeID])
            trees[info.traitTreeID] = true
        end
        assert(table.concat(names, ",") == "Witch,Slayer,Inquisitor")
        C_ScribeUI.SetCurrClassID(ids.Slayer)
        assert(heard("SCRIBE_CLASS_CHANGED")[1] == ids.Slayer)
        assert(C_ScribeUI.GetCurrClassID() == ids.Slayer)
        C_ScribeUI.SetCurrClassID(ids.Slayer)
        C_ScribeUI.SetCurrClassID(1)
        assert(not heard("SCRIBE_CLASS_CHANGED"))
        assert(C_ScribeUI.GetCurrClassID() == ids.Slayer)
        "##,
    ),
    (
        "experience bar",
        r##"
        assert(C_GameModeExpBar.GetCurrentLevel() == 0)
        A_Admin.SetGameModeExperience(3, 250, 1000)
        assert(heard("GAME_MODE_EXP_BAR_DATA_UPDATED"))
        assert(C_GameModeExpBar.GetCurrentLevel() == 3)
        assert(C_GameModeExpBar.GetCurrentXP() == 250)
        assert(C_GameModeExpBar.GetMaxXPForLevel() == 1000)
        "##,
    ),
    (
        "tale run",
        r##"
        assert(not C_DelvesUI.HasActiveTale())
        C_DelvesUI.RequestClearActiveTale()
        assert(heard("TALE_RUN_CLEAR_RESULT")[1] == false)
        A_Admin.SetActiveTale(true)
        A_Admin.AddTaleProgress(7, "First", true)
        A_Admin.AddTaleProgress(8, "Second", false)
        local progress = C_DelvesUI.GetActiveTieredEntranceProgress()
        assert(#progress == 2 and C_DelvesUI.HasActiveTale())
        assert(progress[1].questID == 7 and progress[1].completed)
        assert(progress[2].description == "Second" and not progress[2].completed)
        C_DelvesUI.RequestClearActiveTale()
        assert(heard("TALE_RUN_CLEAR_RESULT")[1] == true)
        assert(not C_DelvesUI.HasActiveTale())
        assert(#C_DelvesUI.GetActiveTieredEntranceProgress() == 0)
        "##,
    ),
    (
        "character values",
        r##"
        assert(C_WoWHackCharacterStats.GetStatPointsBySpellID(1249411) == 0)
        A_Admin.SetWoWHackStatPoints(1249411, 150)
        assert(C_WoWHackCharacterStats.GetStatPointsBySpellID(1249411) == 150)
        assert(#C_WoWHackAppearance.GetPlayerAuraSpellVisualKitIDs() == 0)
        A_Admin.SetWoWHackVisualKits({ 11, 12 })
        assert(C_WoWHackAppearance.GetPlayerAuraSpellVisualKitIDs()[2] == 12)
        A_Admin.SetMeleeHitChanceTaken(-4.5)
        assert(GetMeleeHitChanceTakenModifier() == -4.5)
        "##,
    ),
    (
        "splash screen",
        r##"
        assert(C_GameRules.AlreadyShownOnce() == false)
        C_GameRules.SetAlreadyShownOnce(true)
        assert(C_GameRules.AlreadyShownOnce() == true)
        "##,
    ),
    (
        "confirmation prompt",
        r##"
        assert(C_Spell.GetConfirmationPromptHideOnEscape(100) == false)
        A_Admin.QueueSpellConfirmationPrompt({ spellID = 100, confirmType = 1, text = "Text",
            duration = 30, currencyID = 0, currencyCost = 0, difficultyID = 0, displayItemID = 0,
            itemContext = 0, treasureContextLevel = 0 })
        assert(C_Spell.GetConfirmationPromptHideOnEscape(100) == true)
        DeclineSpellConfirmationPrompt(100)
        assert(C_Spell.GetConfirmationPromptHideOnEscape(100) == false)
        "##,
    ),
    (
        "camera toggle",
        r##"
        TurnOrActionToggle()
        assert(IsMouselooking())
        TurnOrActionToggle()
        assert(not IsMouselooking())
        "##,
    ),
    (
        "leave the instance by a spell",
        r##"
        A_Admin.SetInInstance(true)
        A_Admin.SetGameRule("InstanceExitSpellEnabled", nil)
        C_LFGInfo.LeaveInstanceBySpell()
        assert(IsInInstance())
        A_Admin.SetGameRule("InstanceExitSpellEnabled", true)
        C_LFGInfo.LeaveInstanceBySpell()
        assert(not IsInInstance())
        "##,
    ),
    (
        "shop without a service",
        r##"
        local session = C_CatalogShop.OpenCatalogShopInteractionFromRewards()
        assert(C_CatalogShop.ValidateOverrideShopInteraction(session))
        assert(C_CatalogShop.BypassAchievementRequirement() == false)
        assert(C_CatalogShop.IsFinishedLoadingVirtualCurrencies() == false)
        assert(C_CatalogShop.PurchaseProductWithSelectedProducts(5, { 6 }) == false)
        assert(C_CatalogShop.ShouldDisplayUsesTemporaryCharactersWarningText(5) == false)
        assert(#C_CatalogShop.GetSelectionGroupInfo(5) == 0)
        assert(C_CurrencyInfo.GetVcBalanceForTalebound() == 0)
        C_CatalogShop.ConfirmVCProductPurchase({ 21, 22 })
        assert(heard("SECURE_TRANSFER_CONFIRM_VC_PRODUCT_PURCHASE"))
        "##,
    ),
];

#[test]
fn ptr_functions_use_their_state() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(LISTENER).unwrap();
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

#[test]
fn the_client_names_its_game_type_as_toc_files_do() {
    let names: (String, String) = WowLuaEnv::new()
        .unwrap()
        .eval("return GetGameFamily(), GetGameType()")
        .unwrap();
    assert_eq!(names, ("mainline".to_owned(), "standard".to_owned()));
}

/// The bars of the stock WoW Hack layout: main bar, defensive bar, ultimate bar.
#[test]
fn action_slots_have_a_spell_type_only_in_wowhack() {
    let env = WowLuaEnv::new().unwrap();
    let read = || -> String {
        env.eval(
            r##"
            local kinds = {}
            for _, slot in ipairs({ 1, 13, 61, 145, 157 }) do
                table.insert(kinds, C_ActionBar.GetSpellTypeRestrictionForAction(slot))
            end
            return table.concat(kinds, ",")
            "##,
        )
        .unwrap()
    };
    assert_eq!(read(), "0,0,0,0,0");
    env.state().borrow_mut().game_rules.active_game_mode = 3;
    assert_eq!(read(), "1,0,2,3,1");
}

#[test]
fn only_the_leader_of_an_own_group_can_promote() {
    let env = WowLuaEnv::new().unwrap();
    let can_promote = || -> bool { env.eval("return C_PartyInfo.CanPromoteToLeader()").unwrap() };
    env.exec("A_Admin.SetPartySize(0)").unwrap();
    assert!(!can_promote());
    env.exec("A_Admin.SetPartySize(3)").unwrap();
    assert!(can_promote());
    env.state().borrow_mut().is_party_lfg = true;
    assert!(!can_promote());
}
