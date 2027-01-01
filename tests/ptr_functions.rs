//! Functions that only PTR has: `docs/specs/talebound.md` and `docs/specs/ptr-functions.md`.
#![cfg(feature = "client-ptr")]

use wow_ui_sim::c_api::c_catalog_shop_products::CatalogShopProductInfo;
use wow_ui_sim::lua_api::WowLuaEnv;

/// `heard(event)` gives the arguments of the last such event, or nil.
const LISTENER: &str = r##"
    local last = {}
    local listener = CreateFrame("Frame")
    listener:SetScript("OnEvent", function(_, event, ...) last[event] = { ... } end)
    for _, event in ipairs({ "SCRIBE_CLASS_CHANGED", "TALE_RUN_CLEAR_RESULT",
        "GAME_MODE_EXP_BAR_DATA_UPDATED", "SECURE_TRANSFER_CONFIRM_VC_PRODUCT_PURCHASE",
        "CATALOG_SHOP_VIRTUAL_CURRENCY_BALANCE_UPDATE" }) do
        listener:RegisterEvent(event)
    end
    function heard(event)
        local arguments = last[event]
        last[event] = nil
        return arguments
    end
"##;

/// Each row is one group: the calls of the stock consumers and the state that they read back in WoW Hack.
/// `deliver()` lets the server answer the requests before it.
const GROUPS: &[(&str, &str)] = &[
    (
        "scribe classes",
        r##"
        local ids = Enum.ScribeClassID
        assert(C_ScribeUI.GetCurrClassID() == ids.None)
        assert(C_ScribeUI.GetClassInfoFromClassID(0) == nil)
        local classes = {}
        for _, id in ipairs({ ids.None, ids.Witch, ids.Slayer, ids.Inquisitor }) do
            local info = C_ScribeUI.GetClassInfoFromClassID(id)
            assert(C_Texture.GetAtlasInfo(info.classTextureAtlasName), info.className)
            assert((info.classDescription == "") == (id == ids.None))
            table.insert(classes, info.className .. info.traitTreeID)
        end
        classes = table.concat(classes, ",")
        assert(classes == "Traveler1172,Witch1167,Slayer1171,Inquisitor1172", classes)
        C_ScribeUI.SetCurrClassID(ids.Slayer)
        assert(C_ScribeUI.GetCurrClassID() == ids.None and not heard("SCRIBE_CLASS_CHANGED"))
        deliver()
        assert(heard("SCRIBE_CLASS_CHANGED")[1] == ids.Slayer)
        assert(C_ScribeUI.GetCurrClassID() == ids.Slayer)
        C_ScribeUI.SetCurrClassID(ids.Slayer)
        deliver()
        assert(not heard("SCRIBE_CLASS_CHANGED"))
        assert(not pcall(C_ScribeUI.SetCurrClassID, 1))
        "##,
    ),
    (
        "experience bar",
        r##"
        assert(C_GameModeExpBar.GetCurrentLevel() == 0)
        assert(C_GameModeExpBar.GetMaxXPForLevel() == 1)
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
        deliver()
        assert(not heard("TALE_RUN_CLEAR_RESULT"))
        A_Admin.SetActiveTale(true)
        A_Admin.AddTaleProgress(7, "First", true)
        A_Admin.AddTaleProgress(8, "Second", false)
        local progress = C_DelvesUI.GetActiveTieredEntranceProgress()
        assert(#progress == 2 and C_DelvesUI.HasActiveTale())
        assert(progress[1].questID == 7 and progress[1].completed)
        assert(progress[2].description == "Second" and not progress[2].completed)
        C_DelvesUI.RequestClearActiveTale()
        assert(C_DelvesUI.HasActiveTale() and not heard("TALE_RUN_CLEAR_RESULT"))
        deliver()
        assert(heard("TALE_RUN_CLEAR_RESULT")[1] == true)
        assert(not C_DelvesUI.HasActiveTale())
        assert(#C_DelvesUI.GetActiveTieredEntranceProgress() == 0)
        "##,
    ),
    (
        "character values",
        r##"
        assert(C_WoWHackCharacterStats.GetStatPointsBySpellID(1249411) == 0)
        A_Admin.SetWoWHackStatPoints(1249411, 150.75)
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
        assert(C_Spell.GetConfirmationPromptHideOnEscape(145909) == false)
        assert(C_Spell.GetConfirmationPromptHideOnEscape(100) == true)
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
        "shop",
        r##"
        local session = C_CatalogShop.OpenCatalogShopInteractionFromRewards()
        assert(C_CatalogShop.ValidateOverrideShopInteraction(session))
        assert(C_CatalogShop.BypassAchievementRequirement() == false)
        assert(C_CatalogShop.PurchaseProductWithSelectedProducts(5, { 6 }) == false)
        assert(C_CatalogShop.PurchaseProductWithSelectedProducts(21, { 6 }) == true)
        assert(C_CatalogShop.ShouldDisplayUsesTemporaryCharactersWarningText(5) == false)
        assert(#C_CatalogShop.GetSelectionGroupInfo(5) == 0)
        assert(C_CurrencyInfo.GetVcBalanceForTalebound() == 0)
        C_CatalogShop.ConfirmVCProductPurchase({ 5 })
        assert(not heard("SECURE_TRANSFER_CONFIRM_VC_PRODUCT_PURCHASE"))
        C_CatalogShop.ConfirmVCProductPurchase({ 21, 5 })
        assert(heard("SECURE_TRANSFER_CONFIRM_VC_PRODUCT_PURCHASE"))
        "##,
    ),
    (
        "shop balances",
        r##"
        A_Admin.SetCatalogShopObservations([[{ "balances": { "XSB": "40" } }]])
        assert(not C_CatalogShop.IsFinishedLoadingVirtualCurrencies())
        C_CatalogShop.RefreshVirtualCurrencyBalance("XSB")
        assert(not C_CatalogShop.IsFinishedLoadingVirtualCurrencies())
        deliver()
        local balance = heard("CATALOG_SHOP_VIRTUAL_CURRENCY_BALANCE_UPDATE")
        assert(balance[1] == "XSB" and balance[2] == "40")
        assert(C_CatalogShop.IsFinishedLoadingVirtualCurrencies())
        assert(not C_CatalogShop.IsFinishedLoadingVirtualCurrencies())
        "##,
    ),
];

const WOWHACK: i32 = 3;

fn wowhack_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(LISTENER).unwrap();
    env.set_server_mirrored_cvar("rewardsShopEnabled", "1")
        .unwrap();
    let mut sim = env.state().borrow_mut();
    sim.game_rules.active_game_mode = WOWHACK;
    let product = CatalogShopProductInfo {
        price: "10".into(),
        ..Default::default()
    };
    sim.catalog_shop_products.products.insert(21, product);
    drop(sim);
    env
}

/// Runs the parts of a group with an answer of the server at each `deliver()`.
fn run_group(env: &WowLuaEnv, script: &str) -> Result<(), String> {
    // The parts share their locals through one coroutine.
    env.exec(&format!(
        "Group = coroutine.create(function() local deliver = coroutine.yield {script} end)"
    ))
    .map_err(|error| error.to_string())?;
    loop {
        let (passed, error, ended): (bool, Option<String>, bool) = env
            .eval(
                "local passed, error = coroutine.resume(Group)
                 return passed, error, coroutine.status(Group) == 'dead'",
            )
            .map_err(|error| error.to_string())?;
        if !passed {
            return Err(error.unwrap_or_default());
        }
        if ended {
            return Ok(());
        }
        env.process_timers().map_err(|error| error.to_string())?;
    }
}

#[test]
fn ptr_functions_use_their_state() {
    let env = wowhack_env();
    let run = |&(name, script): &(&str, &str)| {
        let result = run_group(&env, script);
        result.err().map(|error| format!("{name}: {error}"))
    };
    let failures: Vec<String> = GROUPS.iter().filter_map(run).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_wowhack_values_are_empty_in_the_other_modes() {
    let env = wowhack_env();
    env.state().borrow_mut().game_rules.active_game_mode = 0;
    env.exec(
        r##"
        A_Admin.SetGameModeExperience(3, 250, 1000)
        A_Admin.SetWoWHackStatPoints(1249411, 150)
        A_Admin.SetWoWHackVisualKits({ 11 })
        assert(C_ScribeUI.GetCurrClassID() == 0)
        assert(C_GameModeExpBar.GetCurrentLevel() == 0)
        assert(C_GameModeExpBar.GetCurrentXP() == 0)
        assert(C_GameModeExpBar.GetMaxXPForLevel() == 1)
        assert(C_WoWHackCharacterStats.GetStatPointsBySpellID(1249411) == 0)
        assert(#C_WoWHackAppearance.GetPlayerAuraSpellVisualKitIDs() == 0)
        "##,
    )
    .unwrap();
}

#[test]
fn a_disabled_rewards_shop_gives_no_session() {
    let env = wowhack_env();
    env.set_server_mirrored_cvar("rewardsShopEnabled", "0")
        .unwrap();
    let session: String = env
        .eval("return C_CatalogShop.OpenCatalogShopInteractionFromRewards()")
        .unwrap();
    assert_eq!(session, "");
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
            for _, slot in ipairs({ 1, 13, 61, 145, 157, 409 }) do
                table.insert(kinds, C_ActionBar.GetSpellTypeRestrictionForAction(slot))
            end
            return table.concat(kinds, ",")
            "##,
        )
        .unwrap()
    };
    assert_eq!(read(), "0,0,0,0,0,0");
    env.state().borrow_mut().game_rules.active_game_mode = WOWHACK;
    assert_eq!(read(), "1,0,2,3,1,0");
}

/// The rule counts in a party, raid or scenario instance, also without a group.
#[test]
fn a_game_rule_keeps_the_leader_in_an_instance() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        A_Admin.SetPartySize(0)
        assert(C_PartyInfo.CanPromoteToLeader())
        A_Admin.SetInstanceInfo("Test", "party", 1, 5)
        A_Admin.SetInInstance(true)
        A_Admin.SetGameRule("RestrictPartyLeaderChangeInInstances", nil)
        assert(C_PartyInfo.CanPromoteToLeader())
        A_Admin.SetGameRule("RestrictPartyLeaderChangeInInstances", true)
        assert(not C_PartyInfo.CanPromoteToLeader())
        A_Admin.SetInstanceInfo("Test", "pvp", 1, 5)
        assert(C_PartyInfo.CanPromoteToLeader())
        "##,
    )
    .unwrap();
}
