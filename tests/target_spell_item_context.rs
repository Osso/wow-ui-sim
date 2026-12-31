#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn load_stock_ui() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    let ui = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path()
        .expect("profile Blizzard UI cache should exist");
    env.state().borrow_mut().addon_base_paths = vec![ui.clone()];
    crate::common::load_profile_framexml(&env);
    for (name, toc) in wow_ui_sim::loader::discover_blizzard_addons(&ui) {
        wow_ui_sim::loader::load_addon(&env.loader_env(), &toc)
            .unwrap_or_else(|error| panic!("{name}: {error}"));
    }
    env
}

#[test]
fn item_context_uses_supplied_pending_target_spell_metadata() {
    let env = load_stock_ui();
    env.exec(
        r#"
        A_Admin.SetPendingTargetSpell(1719, true, false, false)
        assert(ItemButtonUtil.GetItemContext() == ItemButtonUtil.ItemContextEnum.Enchanting)

        A_Admin.SetPendingTargetSpell(20154, false, true, false)
        assert(ItemButtonUtil.GetItemContext() == ItemButtonUtil.ItemContextEnum.JumpUpgradeTrack)

        A_Admin.SetPendingTargetSpell(324739, false, false, true)
        assert(ItemButtonUtil.GetItemContext() == ItemButtonUtil.ItemContextEnum.ReplaceBonusTree)
        "#,
    )
    .expect("stock item-context consumer should read supplied target-spell metadata");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn item_context_uses_supplied_item_condition_target_spell() {
    let env = load_stock_ui();
    env.exec(
        r#"
        A_Admin.SetPendingTargetSpell(1719, false, false, false, true)
        assert(ItemButtonUtil.GetItemContext() == ItemButtonUtil.ItemContextEnum.CheckItemCondition)
        A_Admin.SetPendingTargetSpell(20154, false, false, false, false)
        assert(ItemButtonUtil.GetItemContext() ~= ItemButtonUtil.ItemContextEnum.CheckItemCondition)
    "#,
    )
    .expect("original item context distinguishes the supplied condition flag");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_world_map_action_button_tracks_quest_spell_transitions() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &["Blizzard_UIPanels_Game"],
        &[],
        |env, loaded| {
            assert!(loaded.iter().any(|name| name == "Blizzard_UIPanels_Game"));
            env.exec(
                r#"
                local button = CreateFromMixins(WorldMapActionButtonMixin)
                local seen = {}
                button:SetOnCastChangedCallback(function(value) seen[#seen + 1] = value end)
                local listener = CreateFrame('Frame')
                listener:RegisterEvent('CURRENT_SPELL_CAST_CHANGED')
                listener:SetScript('OnEvent', function(_, event) button:OnEvent(event) end)
                button:UpdateCastingState()
                assert(#seen == 1 and seen[1] == false)
                A_Admin.SetPendingTargetSpell(1719, false, false, false, false, true)
                assert(#seen == 2 and seen[2] == true)
                A_Admin.SetPendingTargetSpell(20154, false, false, false, false, false)
                assert(#seen == 3 and seen[3] == false)
                A_Admin.SetPendingTargetSpell(1719, false, false, false, false, true)
                SpellStopTargeting()
                assert(#seen == 5 and seen[4] == true and seen[5] == false)
            "#,
            )
            .expect(
                "original cast-change callback must observe the pending quest target transitions",
            );
        },
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn the_world_map_spell_waits_for_a_quest() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        assert(select("#", GetWorldMapActionButtonSpellInfo()) == 0)
        assert(ClickWorldMapActionButton() == false)
        local quest
        for index = 1, C_QuestLog.GetNumQuestLogEntries() do
            local info = C_QuestLog.GetInfo(index)
            quest = quest or (not info.isHeader and info.questID)
        end
        A_Admin.SetWorldMapActionSpell(1719, 55)
        assert(strjoin(" ", GetWorldMapActionButtonSpellInfo()) == "1719 55")
        assert(IsQuestIDValidSpellTarget(quest) == false, "no spell waits")
        local sent
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("UNIT_SPELLCAST_SENT")
        frame:SetScript("OnEvent", function(_, _, _, _, _, spellID) sent = spellID end)
        assert(ClickWorldMapActionButton() == true and SpellCanTargetQuest())
        assert(IsQuestIDValidSpellTarget(quest) == true)
        assert(IsQuestIDValidSpellTarget(-1) == false)
        assert(UseWorldMapActionButtonSpellOnQuest(999999999) == false and SpellCanTargetQuest())
        assert(UseWorldMapActionButtonSpellOnQuest(quest) == true)
        assert(sent == 1719 and not SpellCanTargetQuest())
        local ok, message = pcall(IsQuestIDValidSpellTarget)
        assert(not ok and message:find("Usage: IsQuestValidSpellTarget(questID)", 1, true))
        "##,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_keyring_button_uses_host_capability() {
    let env = load_stock_ui();
    env.state().borrow_mut().action_bar_state.keyring_ui_enabled = true;
    env.exec("SetCVar('showKeyring', '1'); KeyRingButton:OnBagUpdate(); assert(KeyRingButton.bagAtlas == 'UI-HUD-ActionBar-Keyring-Small')").unwrap();
    env.state().borrow_mut().action_bar_state.keyring_ui_enabled = false;
    env.exec("SetCVar('showKeyring', '0'); KeyRingButton:OnBagUpdate(); assert(KeyRingButton.bagAtlas == 'UI-HUD-ActionBar-Keyring-Small')").unwrap();
    env.state().borrow_mut().action_bar_state.keyring_ui_enabled = true;
    env.exec("KeyRingButton:OnBagUpdate(); assert(KeyRingButton.bagAtlas == 'UI-HUD-ActionBar-IconFrame-Slot-Small')").unwrap();
}
