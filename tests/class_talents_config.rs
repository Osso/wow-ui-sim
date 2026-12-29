//! Tests for `C_ClassTalents` config / trait-tree probes that read the
//! `TalentState` module:
//!
//! - `C_ClassTalents.GetActiveConfigID()`
//! - `C_ClassTalents.GetConfigIDsBySpecID(specID)`
//! - `C_ClassTalents.GetHeroTalentSpecsForClassSpec(classID, specID)`
//! - `C_ClassTalents.GetTraitTreeForSpec(specID)`
//!
//! These existed as dead `stub_nil` entries in `NAMESPACE_NIL_STUBS`
//! even though the real implementations already ran. The task is to
//! drop the dead entries after pinning the behavior with tests.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[test]
fn get_active_config_id_returns_protection_default() {
    let env = env();
    let active: i32 = env
        .eval("return C_ClassTalents.GetActiveConfigID()")
        .unwrap();
    let expected = if cfg!(feature = "client-wowforever") {
        1486
    } else {
        201
    };
    assert_eq!(
        active, expected,
        "seeded class starts on the profile config"
    );
}

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn get_config_ids_by_spec_id_returns_two_configs_per_paladin_spec() {
    let env = env();
    let (holy, prot, ret): (Vec<i32>, Vec<i32>, Vec<i32>) = env
        .eval(
            r#"
            local function array(tbl)
                local out = {}
                for i = 1, #tbl do out[i] = tbl[i] end
                return out
            end
            return array(C_ClassTalents.GetConfigIDsBySpecID(65)),
                   array(C_ClassTalents.GetConfigIDsBySpecID(66)),
                   array(C_ClassTalents.GetConfigIDsBySpecID(70))
            "#,
        )
        .unwrap();
    assert_eq!(holy, vec![101, 102]);
    assert_eq!(prot, vec![201, 202]);
    assert_eq!(ret, vec![301, 302]);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_config_ids_match_camelot_class_specializations() {
    let env = env();
    let (paladin, mage, retail): (Vec<i32>, Vec<i32>, Vec<i32>) = env.eval(
        "return C_ClassTalents.GetConfigIDsBySpecID(1486), C_ClassTalents.GetConfigIDsBySpecID(1482), C_ClassTalents.GetConfigIDsBySpecID(66)").unwrap();
    assert_eq!(paladin, vec![1486]);
    assert_eq!(mage, vec![1482]);
    assert!(retail.is_empty());
}

#[test]
fn get_config_ids_by_spec_id_returns_empty_for_unknown_spec() {
    let env = env();
    let n: i32 = env
        .eval("return #C_ClassTalents.GetConfigIDsBySpecID(999)")
        .unwrap();
    assert_eq!(n, 0);
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn get_hero_talent_specs_for_class_spec_returns_array_and_level() {
    let env = env();
    let (specs_a, specs_b, specs_c, level_for_b): (Vec<i32>, Vec<i32>, Vec<i32>, i32) = env
        .eval(
            r#"
            local function array(tbl)
                local out = {}
                for i = 1, #tbl do out[i] = tbl[i] end
                return out
            end
            local holy, _ = C_ClassTalents.GetHeroTalentSpecsForClassSpec(1, 65)
            local prot, level = C_ClassTalents.GetHeroTalentSpecsForClassSpec(1, 66)
            local ret, _ = C_ClassTalents.GetHeroTalentSpecsForClassSpec(1, 70)
            return array(holy), array(prot), array(ret), level
            "#,
        )
        .unwrap();

    assert_eq!(specs_a, vec![50, 49], "Holy hero specs");
    assert_eq!(specs_b, vec![49, 48], "Protection hero specs");
    assert_eq!(specs_c, vec![50, 48], "Retribution hero specs");
    assert_eq!(level_for_b, 71, "second return is the unlock level");
}

#[test]
fn get_trait_tree_for_spec_returns_tree_id() {
    let env = env();
    let (spec, expected) = if cfg!(feature = "client-wowforever") {
        (1486, 1100)
    } else {
        (66, 790)
    };
    let tree_id: i32 = env
        .eval(&format!(
            "return C_ClassTalents.GetTraitTreeForSpec({spec})"
        ))
        .unwrap();
    assert_eq!(tree_id, expected, "Paladin class talent tree");
}

#[test]
fn tree_info_has_only_the_keys_of_the_client() {
    // The stock wrapper adds zoom limits and a button size; it is not loaded here.
    let (tree, expected) = if cfg!(feature = "client-wowforever") {
        (
            1100,
            "ID=1100,cannotRefund=true,gates=table,hideSingleRankNumbers=false",
        )
    } else if cfg!(feature = "client-ptr") {
        (
            672,
            "ID=672,cannotRefund=false,gates=table,hideSingleRankNumbers=true",
        )
    } else {
        (672, "ID=672,gates=table,hideSingleRankNumbers=true")
    };
    let keys: String = env()
        .eval(&format!(
            r#"
            local keys = {{}}
            for key, value in pairs(C_Traits.GetTreeInfo(1, {tree})) do
                if key ~= "rootNodeID" then
                    local text = type(value) == "table" and "table" or tostring(value)
                    table.insert(keys, key .. "=" .. text)
                end
            end
            table.sort(keys)
            return table.concat(keys, ",")
            "#
        ))
        .unwrap();
    assert_eq!(keys, expected);
}

#[test]
fn get_trait_tree_for_unknown_spec_returns_nil() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_ClassTalents.GetTraitTreeForSpec(999) == nil")
        .unwrap();
    assert!(is_nil, "unknown specs should not map to a tree id");
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn initialize_view_loadout_drives_trait_node_spec_visibility() {
    let env = env();
    let (active_config, holy_visible, prot_visible, ret_visible): (i32, bool, bool, bool) = env
        .eval(
            r#"
            local configID = Constants.TraitConsts.VIEW_TRAIT_CONFIG_ID

            C_ClassTalents.InitializeViewLoadout(65, 80)
            local holyNode = C_Traits.GetNodeInfo(configID, 99839)

            C_ClassTalents.InitializeViewLoadout(66, 80)
            local protNode = C_Traits.GetNodeInfo(configID, 99838)

            C_ClassTalents.InitializeViewLoadout(70, 80)
            local retNode = C_Traits.GetNodeInfo(configID, 99837)

            return C_ClassTalents.GetActiveConfigID(),
                   holyNode and holyNode.isVisible or false,
                   protNode and protNode.isVisible or false,
                   retNode and retNode.isVisible or false
            "#,
        )
        .unwrap();

    assert_eq!(
        active_config, 201,
        "viewing another spec must not replace the active loadout"
    );
    assert!(holy_visible, "Holy hero selection node should be visible");
    assert!(
        prot_visible,
        "Protection hero selection node should be visible"
    );
    assert!(
        ret_visible,
        "Retribution hero selection node should be visible"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn get_node_info_uses_config_spec_visibility_over_stale_view_spec() {
    let env = env();
    let prot_visible: bool = env
        .eval(
            r#"
            C_ClassTalents.InitializeViewLoadout(65, 80)
            local protConfig = C_ClassTalents.GetConfigIDsBySpecID(66)[1]
            local protNode = C_Traits.GetNodeInfo(protConfig, 99838)
            return protNode and protNode.isVisible or false
            "#,
        )
        .unwrap();

    assert!(
        prot_visible,
        "GetNodeInfo(configID, nodeID) should use configID's spec visibility, not a stale view spec"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn view_loadouts_of_all_classes_have_consistent_subtree_visibility_and_currency() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local configID = Constants.TraitConsts.VIEW_TRAIT_CONFIG_ID
            -- Trees that a specialization cannot select. Their conditions in the client table
            -- are met: a row without a test, or a row with a set of more specializations.
            -- INFERRED from the table and the client rule (468); not seen in a client.
            local alsoShown = {
                [269] = {66}, [270] = {65}, [577] = {124, 126}, [1480] = {34},
                [1467] = {38}, [1468] = {36},
            }

            local function checkClass(classID)
                local numSpecs = C_SpecializationInfo.GetNumSpecializationsForClassID(classID)
                for specIndex = 1, numSpecs do
                    local specID = GetSpecializationInfoForClassID(classID, specIndex)
                    local treeID = C_ClassTalents.GetTraitTreeForSpec(specID)
                    if not treeID then
                        return "missing_tree:" .. tostring(classID) .. ":" .. tostring(specID)
                    end

                    C_ClassTalents.InitializeViewLoadout(specID, 80)
                    local shown = {}
                    local nodes = C_Traits.GetTreeNodes(treeID)
                    for _, nodeID in ipairs(nodes) do
                        local nodeInfo = C_Traits.GetNodeInfo(configID, nodeID)
                        if nodeInfo and nodeInfo.isVisible and nodeInfo.subTreeID then
                            local subtreeInfo = C_Traits.GetSubTreeInfo(configID, nodeInfo.subTreeID)
                            if not (subtreeInfo and subtreeInfo.traitCurrencyID) then
                                return "missing_currency:" .. tostring(classID) .. ":" .. tostring(specID) .. ":" .. tostring(nodeInfo.subTreeID)
                            end
                            shown[nodeInfo.subTreeID] = true
                        end
                    end
                    local heroTrees = C_ClassTalents.GetHeroTalentSpecsForClassSpec(classID, specID)
                    if #heroTrees ~= 2 then
                        return "hero_trees:" .. specID .. ":" .. #heroTrees
                    end
                    for _, heroTree in ipairs(alsoShown[specID] or {}) do
                        table.insert(heroTrees, heroTree)
                    end
                    for _, heroTree in ipairs(heroTrees) do
                        if not shown[heroTree] then
                            return "hero_tree_not_shown:" .. specID .. ":" .. heroTree
                        end
                        shown[heroTree] = nil
                    end
                    if next(shown) then
                        return "other_hero_tree_shown:" .. specID .. ":" .. next(shown)
                    end
                end
                return "ok"
            end

            for classID = 1, 13 do
                local classResult = checkClass(classID)
                if classResult ~= "ok" then return classResult end
            end
            return "ok"
            "#,
        )
        .unwrap();

    assert_eq!(
        result, "ok",
        "each specialization should show its hero trees, and each hero tree needs a currency"
    );
}

/// (class, talent tree) from `SkillLineXTraitTree` and `SkillRaceClassInfo` of 12.1.5.70783.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
const CLASS_TREES: &str = "{850, 790, 774, 852, 795, 750, 786, 658, 720, 1000, 793, 854, 872}";

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn the_active_config_has_the_tree_of_each_class_and_specialization() {
    let env = env();
    env.exec(&format!(
        r#"
        local specs, configs = 0, {{}}
        for classID, treeID in ipairs({CLASS_TREES}) do
            A_Admin.SetPlayerClass(classID)
            for index = 1, C_SpecializationInfo.GetNumSpecializationsForClassID(classID) do
                A_Admin.SetSpec(index)
                local specID = GetSpecializationInfoForClassID(classID, index)
                local configID = C_ClassTalents.GetActiveConfigID()
                local text = classID .. ":" .. specID .. ":" .. configID
                assert(C_Traits.GetConfigInfo(configID).treeIDs[1] == treeID, text)
                assert(C_ClassTalents.GetTraitTreeForSpec(specID) == treeID, text)
                assert(C_Traits.GetConfigIDByTreeID(treeID) == configID, text)
                assert(C_ClassTalents.GetConfigIDsBySpecID(specID)[1] == configID, text)
                assert(tContains(C_ClassTalents.GetHeroTalentSpecsForClassSpec(classID, specID),
                    C_ClassTalents.GetActiveHeroTalentSpec()), text)
                assert(not configs[configID], text)
                configs[configID] = true
                specs = specs + 1
            end
        end
        assert(specs == 40, specs)
        "#
    ))
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_specialization_offers_its_own_hero_talents() {
    let env = env();
    env.exec(
        r#"
        local expected = {
            {1, 71, "Colossus, Slayer"}, {1, 72, "Mountain Thane, Slayer"},
            {1, 73, "Colossus, Mountain Thane"},
            {3, 253, "Dark Ranger, Pack Leader"}, {3, 254, "Dark Ranger, Sentinel"},
            {3, 255, "Pack Leader, Sentinel"},
            {12, 577, "Aldrachi Reaver, Fel-Scarred"}, {12, 581, "Aldrachi Reaver, Annihilator"},
            {12, 1480, "Annihilator, Void-Scarred"},
        }
        for _, row in ipairs(expected) do
            local names = {}
            for _, id in ipairs(C_ClassTalents.GetHeroTalentSpecsForClassSpec(row[1], row[2])) do
                table.insert(names, C_Traits.GetSubTreeInfo(0, id).name)
            end
            table.sort(names)
            local text = table.concat(names, ", ")
            assert(text == row[3], row[2] .. ": " .. text)
        end
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn spent_points_stay_in_the_config_of_their_specialization() {
    let env = env();
    env.exec(
        r#"
        local function ranks(configID, nodeID)
            return C_Traits.GetNodeInfo(configID, nodeID).ranksPurchased
        end
        local function buyFirst(configID)
            local treeID = C_Traits.GetConfigInfo(configID).treeIDs[1]
            for _, nodeID in ipairs(C_Traits.GetTreeNodes(treeID)) do
                local node = C_Traits.GetNodeInfo(configID, nodeID)
                if node.canPurchaseRank and not node.subTreeID and #node.entryIDs == 1 then
                    assert(C_Traits.PurchaseRank(configID, nodeID))
                    return nodeID
                end
            end
            error("no talent can be bought")
        end
        local paladin = C_ClassTalents.GetActiveConfigID()
        local paladinNode = buyFirst(paladin)
        assert(ranks(paladin, paladinNode) == 1)

        A_Admin.SetPlayerClass(1)
        local warrior = C_ClassTalents.GetActiveConfigID()
        assert(warrior ~= paladin)
        local warriorNode = buyFirst(warrior)
        assert(warriorNode ~= paladinNode)

        A_Admin.SetPlayerClass(2)
        assert(C_ClassTalents.GetActiveConfigID() == paladin)
        assert(ranks(paladin, paladinNode) == 1)
        A_Admin.SetPlayerClass(1)
        assert(C_ClassTalents.GetActiveConfigID() == warrior)
        assert(ranks(warrior, warriorNode) == 1)
        "#,
    )
    .unwrap();
}

/// Retail and PTR expose the activation cast, not the legacy `SetSpecialization` global.
/// The error of a listener stops neither the later events nor the caller.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_specialization_change_sends_each_event_once() {
    let env = env();
    env.exec(
        r#"
        SENT = {}
        local listener = CreateFrame("Frame")
        for _, event in ipairs({"PLAYER_SPECIALIZATION_CHANGED", "ACTIVE_COMBAT_CONFIG_CHANGED",
            "ACTIVE_PLAYER_SPECIALIZATION_CHANGED"}) do
            listener:RegisterEvent(event)
        end
        listener:SetScript("OnEvent", function(_, event, value)
            local config = C_ClassTalents.GetActiveConfigID()
            table.insert(SENT, event .. ":" .. tostring(value) .. ":" .. config)
        end)
        function checkSent(config)
            local wanted = "PLAYER_SPECIALIZATION_CHANGED:player:" .. config
                .. ",ACTIVE_PLAYER_SPECIALIZATION_CHANGED:nil:" .. config
                .. ",ACTIVE_COMBAT_CONFIG_CHANGED:" .. config .. ":" .. config
            local sent = table.concat(SENT, ",")
            assert(sent == wanted, sent)
            SENT = {}
        end
        local failing = CreateFrame("Frame")
        failing:RegisterEvent("PLAYER_SPECIALIZATION_CHANGED")
        local failures = 0
        failing:SetScript("OnEvent", function() failures = failures + 1; error("addon error") end)
        function countFailures() return failures end
        A_Admin.SetManualClock(100)
        A_Admin.SetSpec(3)
        checkSent(301)
        A_Admin.SetSpec(3)
        assert(C_ClassTalents.LoadConfig(301, true) == Enum.LoadConfigResult.NoChangesNecessary)
        assert(#SENT == 0)
        A_Admin.SetSpec(1)
        checkSent(101)
        assert(C_SpecializationInfo.SetSpecialization(2))
        A_Admin.AdvanceTime(30)
        assert(#SENT == 0)
        "#,
    )
    .unwrap();
    wow_ui_sim::lua_api::cast_completion::tick_casting(&env);
    env.exec("checkSent(201); assert(countFailures() == 3)")
        .unwrap();
}

/// The stock window loads the active config without `autoApply` at its first show.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn only_an_applied_load_of_the_active_config_drops_the_ranks_of_the_host() {
    let env = env();
    env.exec(
        r#"
        local config = C_ClassTalents.GetActiveConfigID()
        local tree = C_Traits.GetConfigInfo(config).treeIDs[1]
        local function ranks(node) return C_Traits.GetNodeInfo(config, node).ranksPurchased end
        local node
        for _, id in ipairs(C_Traits.GetTreeNodes(tree)) do
            local info = C_Traits.GetNodeInfo(config, id)
            if info.isVisible and info.type == Enum.TraitNodeType.Single and info.ranksPurchased == 0 then
                node = id
                break
            end
        end
        assert(node, "no visible node without ranks")
        local sent = {}
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("TRAIT_TREE_CHANGED")
        listener:RegisterEvent("ACTIVE_COMBAT_CONFIG_CHANGED")
        listener:SetScript("OnEvent", function(_, event, value)
            table.insert(sent, event .. ":" .. value .. ":" .. ranks(node))
        end)
        local unchanged = Enum.LoadConfigResult.NoChangesNecessary

        A_Admin.SetTalentRank(node, 1)
        assert(C_ClassTalents.LoadConfig(config, false) == unchanged)
        assert(ranks(node) == 1 and #sent == 0)
        assert(C_ClassTalents.LoadConfig(config, true) == unchanged)
        assert(ranks(node) == 0 and not C_Traits.ConfigHasStagedChanges(config))
        assert(C_ClassTalents.LoadConfig(config, true) == unchanged)
        local events = table.concat(sent, ",")
        assert(events == "TRAIT_TREE_CHANGED:" .. tree .. ":0", events)
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn an_unknown_config_shows_no_talents_of_the_present_specialization() {
    let env = env();
    env.exec(
        r#"
        local protectionNode = 99838
        assert(C_Traits.GetNodeInfo(201, protectionNode).isVisible)
        assert(not C_Traits.GetNodeInfo(987654, protectionNode).isVisible)
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_level_change_keeps_the_viewed_specialization() {
    let env = env();
    env.exec(
        r#"
        local view, holyNode = Constants.TraitConsts.VIEW_TRAIT_CONFIG_ID, 99839
        C_ClassTalents.InitializeViewLoadout(65, 80)
        assert(C_Traits.GetNodeInfo(view, holyNode).isVisible)
        A_Admin.SetPlayerLevel(75)
        assert(C_Traits.GetNodeInfo(view, holyNode).isVisible)
        "#,
    )
    .unwrap();
}

/// The trees are those of all classes, not only of the player's class.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_new_loadout_takes_no_number_of_another_config() {
    let env = env();
    env.exec(
        r#"
        CREATED_CONFIG = nil
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("TRAIT_CONFIG_CREATED")
        listener:SetScript("OnEvent", function(_, _, info) CREATED_CONFIG = info.ID end)
        assert(C_ClassTalents.RequestNewConfig("Own loadout"))
        "#,
    )
    .unwrap();
    env.fire_on_update(0.1).unwrap();
    env.exec(&format!(
        r#"
        assert(CREATED_CONFIG, "the new loadout has no number")
        for classID in ipairs({CLASS_TREES}) do
            for index = 1, C_SpecializationInfo.GetNumSpecializationsForClassID(classID) do
                local specID = GetSpecializationInfoForClassID(classID, index)
                for _, configID in ipairs(C_ClassTalents.GetConfigIDsBySpecID(specID)) do
                    -- 1 and 9201 are the configs of the other trait systems.
                    assert(configID ~= 1 and configID ~= 9201)
                    assert(configID ~= CREATED_CONFIG or specID == 66, specID)
                end
            end
        end
        "#
    ))
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn supplied_trait_metadata_is_keyed_by_config_node_and_unit() {
    let env = env();
    env.exec(r#"
        A_Admin.SetTraitOperations([[{"configs":{"8":{"treeId":1,"editError":"","widgetSetId":62},"9":{"treeId":2,"editError":"Locked","widgetSetId":83}},"inspectStrings":{"target":"alpha","party1":"beta"},"increases":[{"nodeId":13,"entryId":14,"itemNameIncreasing":"Amber","itemQualityIncreasing":2,"numPointsIncreased":1},{"nodeId":13,"entryId":15,"itemNameIncreasing":"Azure","itemQualityIncreasing":3,"numPointsIncreased":4}],"readyForCommit":true}]])
        assert(C_Traits.CanEditConfig(8) and not C_Traits.CanEditConfig(9))
        assert(C_Traits.GetTraitSystemWidgetSetID(8)==62 and C_Traits.GetTraitSystemWidgetSetID(9)==83)
        assert(C_Traits.GenerateInspectImportString("target")=="alpha" and C_Traits.GenerateInspectImportString("party1")=="beta")
        assert(C_Traits.GetIncreasedTraitData(13,14)[1].numPointsIncreased==1)
        assert(C_Traits.GetIncreasedTraitData(13,15)[1].numPointsIncreased==4)
        assert(C_Traits.IsReadyForCommit())
        A_Admin.SetTraitOperations('{}')
        assert(not C_Traits.IsReadyForCommit())
    "#).unwrap();
}

/// A visible node with one entry and no rank, and a listener for the number of a new loadout.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
const FREE_NODE: &str = r#"
    function freeNode(config, tree)
        for _, id in ipairs(C_Traits.GetTreeNodes(tree)) do
            local info = C_Traits.GetNodeInfo(config, id)
            if info.isVisible and info.type == Enum.TraitNodeType.Single and info.ranksPurchased == 0 then
                return id, info.entryIDs[1]
            end
        end
        error("no visible node without ranks")
    end
    local listener = CreateFrame("Frame")
    listener:RegisterEvent("TRAIT_CONFIG_CREATED")
    listener:SetScript("OnEvent", function(_, _, info) CREATED_CONFIG = info.ID end)
"#;

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_viewed_loadout_shows_its_own_ranks() {
    let env = env();
    env.exec(FREE_NODE).unwrap();
    env.exec(
        r#"
        local view, active = Constants.TraitConsts.VIEW_TRAIT_CONFIG_ID, C_ClassTalents.GetActiveConfigID()
        assert(C_ClassTalents.ViewLoadout({}) == false, "no view specialization yet")
        C_ClassTalents.InitializeViewLoadout(70, 80)
        local tree = C_ClassTalents.GetTraitTreeForSpec(70)
        assert(C_Traits.GetConfigInfo(view).treeIDs[1] == tree)
        local node, entry = freeNode(view, tree)
        local before = C_Traits.GetNodeInfo(active, node).ranksPurchased
        local rows = {{nodeID = node, ranksGranted = 0, ranksPurchased = 1, selectionEntryID = entry}}
        assert(C_ClassTalents.ViewLoadout(rows, "text") == true)
        assert(C_Traits.GetNodeInfo(view, node).ranksPurchased == 1)
        assert(C_Traits.GetNodeInfo(active, node).ranksPurchased == before)
        assert(C_ClassTalents.GetActiveConfigID() == active)
        C_ClassTalents.InitializeViewLoadout(70, 80)
        assert(C_Traits.GetNodeInfo(view, node).ranksPurchased == 0)
        local ok, text = pcall(C_ClassTalents.ViewLoadout, {{nodeID = node}})
        assert(not ok and text:find("ViewLoadout", 1, true), text)
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn save_config_stores_the_committed_talents_in_the_loadout() {
    let env = env();
    env.exec(FREE_NODE).unwrap();
    env.exec(r#"assert(C_ClassTalents.RequestNewConfig("Own loadout"))"#)
        .unwrap();
    env.fire_on_update(0.1).unwrap();
    env.exec(
        r#"
        local active = C_ClassTalents.GetActiveConfigID()
        local node = freeNode(active, C_Traits.GetConfigInfo(active).treeIDs[1])
        A_Admin.SetTalentRank(node, 1)
        assert(C_ClassTalents.CommitConfig())
        assert(C_ClassTalents.SaveConfig(987654) == false)
        assert(C_ClassTalents.SaveConfig(CREATED_CONFIG) == true)
        -- A load of a loadout with the active talents changes nothing.
        local result = C_ClassTalents.LoadConfig(CREATED_CONFIG, false)
        assert(result == Enum.LoadConfigResult.NoChangesNecessary, result)
        assert(C_ClassTalents.GetActiveConfigID() == active)
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_confirmed_talent_wipe_takes_the_price_once() {
    let env = env();
    env.exec(FREE_NODE).unwrap();
    env.exec(
        r#"
        A_Admin.SetGlobalObservations('{"talentMasterInRange":true}')
        A_Admin.SetMoney(100000)
        local active = C_ClassTalents.GetActiveConfigID()
        local node = freeNode(active, C_Traits.GetConfigInfo(active).treeIDs[1])
        A_Admin.SetTalentRank(node, 1)
        ConfirmTalentWipe()
        assert(GetMoney() == 100000 and C_Traits.GetNodeInfo(active, node).ranksPurchased == 1)
        A_Admin.FireEvent("CONFIRM_TALENT_WIPE", 5000, 1)
        ConfirmTalentWipe()
        ConfirmTalentWipe()
        assert(GetMoney() == 95000)
        assert(C_Traits.GetNodeInfo(active, node).ranksPurchased == 0)
        "#,
    )
    .unwrap();
}
