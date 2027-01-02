use wow_ui_sim::lua_api::WowLuaEnv;

/// Two trees with a trait system in the catalogue of the client.
const AFFIX_TREES: [u32; 2] = if cfg!(feature = "client-wowforever") {
    [1066, 1118]
} else {
    [1262, 1141]
};

const DELVES_UI_SCRIPT: &str = r#"
    if C_DelvesUI.GetDelveEntranceHeaderString() ~= "Fungal Folly" then
        return "wrong_header"
    end

    if C_DelvesUI.GetDelveEntranceDescriptionString() ~= "The Fungal Folly winds deeper with every tier." then
        return "wrong_description"
    end

    if C_DelvesUI.GetDelveEntranceMapID() ~= 2339 then
        return "wrong_map_id"
    end

    if C_DelvesUI.HasActiveDelve() ~= false or C_DelvesUI.HasActiveDelve(0) ~= false then
        return "wrong_default_active_delve"
    end

    if C_DelvesUI.HasActiveDelve(2339) ~= false then
        return "former_map_argument_changed_active_delve"
    end

    if C_DelvesUI.GetTieredEntranceOptionalAffixTraitTreeID() ~= nil then
        return "unsupplied_optional_affix_tree"
    end
    A_Admin.SetTieredEntranceAffixTree(firstAffixTree)
    if C_DelvesUI.GetTieredEntranceOptionalAffixTraitTreeID() ~= firstAffixTree then
        return "wrong_first_optional_affix_tree"
    end
    A_Admin.SetTieredEntranceAffixTree(secondAffixTree)
    if C_DelvesUI.GetTieredEntranceOptionalAffixTraitTreeID() ~= secondAffixTree then
        return "wrong_second_optional_affix_tree"
    end
    A_Admin.SetTieredEntranceAffixTree(nil)
    if C_DelvesUI.GetTieredEntranceOptionalAffixTraitTreeID() ~= nil then
        return "optional_affix_tree_not_cleared"
    end

    local activeTier = C_DelvesUI.GetActiveDelveTier()
    if not activeTier or activeTier.tier ~= 4 or activeTier.modifierUIWidgetSetID ~= 4404 then
        return "wrong_active_tier"
    end

    local tiers = C_DelvesUI.GetDelveEntranceTiers()
    if #tiers ~= 5 then
        return "wrong_tier_count:" .. tostring(#tiers)
    end

    if tiers[1].tier ~= 1 or tiers[1].unlocked ~= true or tiers[1].suggestedILvl ~= 571 then
        return "wrong_first_tier"
    end

    if tiers[5].tier ~= 5 or tiers[5].unlocked ~= false or tiers[5].lockedReason ~= "Complete Tier 4 to unlock this delve tier." then
        return "wrong_locked_tier"
    end

    local tierFourEnabled, tierFourFailure = C_DelvesUI.IsDelveEntranceTierEnabled(4)
    if tierFourEnabled ~= true or tierFourFailure ~= nil then
        return "wrong_enabled_tier_result"
    end

    local tierFiveEnabled, tierFiveFailure = C_DelvesUI.IsDelveEntranceTierEnabled(5)
    if tierFiveEnabled ~= false or tierFiveFailure ~= "Complete Tier 4 to unlock this delve tier." then
        return "wrong_locked_tier_result"
    end

    local unknownEnabled, unknownFailure = C_DelvesUI.IsDelveEntranceTierEnabled(99)
    if unknownEnabled ~= false or unknownFailure ~= "Unknown tier" then
        return "wrong_unknown_tier_result"
    end

    local worldTierDifficulty = C_DelvesUI.GetWorldTierDifficultyForActivePlayer()
    if worldTierDifficulty ~= Enum.WorldTierDifficulty.Normal then
        return "wrong_world_tier_difficulty:" .. tostring(worldTierDifficulty)
    end

    C_DelvesUI.SelectDelveEntranceTier(2)
    local selectedActiveTier = C_DelvesUI.GetActiveDelveTier()
    if not selectedActiveTier or selectedActiveTier.tier ~= 2 or selectedActiveTier.modifierUIWidgetSetID ~= 4402 then
        return "select_tier_not_applied"
    end

    return "ok"
"#;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[test]
fn delves_ui_entrance_methods_use_seeded_tier_state() {
    let env = env();
    let expected_set = if cfg!(feature = "retail-12-1-5") {
        1114
    } else {
        5501
    };
    let actual_set: i32 = env
        .eval("return C_DelvesUI.GetDelveEntranceBackgroundWidgetSetID()")
        .unwrap();
    assert_eq!(actual_set, expected_set);
    let [first, second] = AFFIX_TREES;
    env.exec(&format!(
        "firstAffixTree, secondAffixTree = {first}, {second}"
    ))
    .unwrap();
    let result: String = env
        .eval(DELVES_UI_SCRIPT)
        .expect("seeded C_DelvesUI methods should be queryable");
    assert_eq!(result, "ok");
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn companion_functions_read_the_client_table() {
    let env = env();
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec(
        r#"
        local function same(got, want) assert(got == want, tostring(got) .. ' for ' .. tostring(want)) end
        local delves, curio = C_DelvesUI, Enum.CurioType
        same(delves.GetTraitTreeForCompanion(), 1223)
        same(delves.GetTraitTreeForCompanion(1), 874)
        same(delves.GetTraitTreeForCompanion(999), 0)
        assert(C_Traits.GetConfigIDByTreeID(1223), 'config of the companion tree')
        same(delves.GetRoleNodeForCompanion(), 110817)
        same(delves.GetRoleNodeForCompanion(1), 99809)
        same(delves.GetCurioNodeForCompanion(curio.Combat), 110786)
        same(delves.GetCurioNodeForCompanion(curio.Utility, 1), 99854)
        same(delves.GetRoleSubtreeForCompanion(Enum.CompanionRoleType.Tank), 140)
        same(delves.GetFlavorNodeNameForCompanion(), 'Poisons')
        "#,
    )
    .unwrap();
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn the_companion_has_its_own_trait_config() {
    let env = env();
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec(
        r#"
        local traits, config, role, damage, tank = C_Traits, 9201, 110817, 137778, 137789
        local class = C_ClassTalents.GetActiveConfigID()
        local hero = C_ClassTalents.GetActiveHeroTalentSpec()
        local updated = {}
        local frame = CreateFrame('Frame')
        frame:RegisterEvent('TRAIT_CONFIG_UPDATED')
        frame:SetScript('OnEvent', function(_, _, id) tinsert(updated, id) end)
        local function chosen()
            local entry = traits.GetNodeInfo(config, role).activeEntry
            return entry and entry.entryID
        end
        local function is_active(ability) return traits.GetNodeInfo(config, ability).subTreeActive end

        assert(chosen() == nil and not is_active(110793), 'no role at the start')
        assert(not traits.CommitConfig(config) and not traits.RollbackConfig(config))
        assert(traits.SetSelection(config, role, damage), 'select')
        assert(chosen() == damage and is_active(110793))
        assert(traits.GetSubTreeInfo(config, 141).isActive and not traits.GetSubTreeInfo(config, 140).isActive)
        assert(traits.ConfigHasStagedChanges(config) and not traits.ConfigHasStagedChanges(class))
        assert(traits.RollbackConfig(config) and chosen() == nil, 'rollback')

        assert(traits.SetSelection(config, role, damage) and traits.IsReadyForCommit() and traits.CommitConfig(config))
        assert(#updated == 1 and updated[1] == config, 'event of the commit')
        assert(traits.SetSelection(config, role, tank) and chosen() == tank)
        assert(traits.RollbackConfig(config) and chosen() == damage, 'back to the committed role')
        assert(C_ClassTalents.GetActiveConfigID() == class, 'active class config')
        assert(C_ClassTalents.GetActiveHeroTalentSpec() == hero, 'hero talents')
        assert(not traits.ConfigHasStagedChanges(class), 'class talents')
    "#,
    )
    .unwrap();
}
