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

/// Only the clients with a talent window of the modern kind document the namespace.
#[cfg(not(modern_retail_api))]
#[test]
fn the_classic_clients_have_no_class_talents() {
    let absent: bool = env().eval("return C_ClassTalents == nil").unwrap();
    assert!(absent);
}

#[cfg(modern_retail_api)]
#[test]
fn get_active_config_id_returns_protection_default() {
    let env = env();
    let active: i32 = env
        .eval("return C_ClassTalents.GetActiveConfigID()")
        .unwrap();
    let expected = if cfg!(feature = "client-wowforever") {
        1486
    } else {
        100_066
    };
    assert_eq!(
        active, expected,
        "each specialization has one active config"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_loadout_belongs_to_the_specialization_that_saved_it() {
    let env = env();
    let ids = |spec: u32| -> Vec<i32> {
        env.eval(&format!(
            "return C_ClassTalents.GetConfigIDsBySpecID({spec})"
        ))
        .unwrap()
    };
    assert_eq!(ids(66), Vec::<i32>::new(), "no loadout at the start");
    let first = crate::common::save_loadout(&env, "First");
    let second = crate::common::save_loadout(&env, "Second");
    env.exec("A_Admin.SetSpec(1)").unwrap();
    let holy = crate::common::save_loadout(&env, "Holy build");
    assert_eq!(
        (ids(65), ids(66), ids(70)),
        (vec![holy], vec![first, second], vec![])
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn a_new_forever_character_has_no_loadouts() {
    let env = env();
    env.exec(
        r#"
        for _, specID in ipairs({1486, 1482, 66}) do
            assert(#C_ClassTalents.GetConfigIDsBySpecID(specID) == 0, specID)
        end
        assert(#C_ClassTalents.GetConfigIDsBySpecID() == 0)
        "#,
    )
    .unwrap();
}

#[cfg(modern_retail_api)]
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

#[cfg(modern_retail_api)]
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
            "ID=672,cannotRefund=false,gates=table,hideSingleRankNumbers=true,titleText=Skyriding",
        )
    } else if cfg!(not(feature = "client-retail")) {
        (672, "ID=672,gates=table,hideSingleRankNumbers=true")
    } else {
        (
            672,
            "ID=672,gates=table,hideSingleRankNumbers=true,titleText=Skyriding",
        )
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

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn tree_info_has_the_title_and_the_texture_kit_of_the_tree() {
    env()
        .exec(
            r#"
            local drive = C_Traits.GetTreeInfo(1, 1056)
            assert(drive.titleText == "D.R.I.V.E." and drive.uiTextureKit == "thewarwithin")
            local blessings = C_Traits.GetTreeInfo(1, 1166)
            assert(blessings.titleText == "Loa Blessings" and blessings.uiTextureKit == "midnight")
            local class = C_Traits.GetTreeInfo(1, 790)
            assert(class.titleText == nil and class.uiTextureKit == nil)
            "#,
        )
        .unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn the_system_of_a_tree_comes_from_the_table_of_the_client() {
    // Skyriding, a tree that only PTR has, a Forever class tree, a Forever legacy tree.
    let systems: String = env()
        .eval(
            r#"
            local systems = {}
            for _, tree in ipairs({672, 1160, 1100, 1188}) do
                table.insert(systems, tostring((C_Traits.GetSystemIDByTreeID(tree))))
            end
            return table.concat(systems, ",")
            "#,
        )
        .unwrap();
    let expected = if cfg!(feature = "client-wowforever") {
        "nil,nil,10,45"
    } else if cfg!(feature = "client-ptr") {
        "1,39,nil,nil"
    } else {
        "1,nil,nil,nil"
    };
    assert_eq!(systems, expected);
}

/// Stock `DragonridingUtil.lua` and `SetConfigIDBySystemID` read a missing config as nil.
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_has_no_skyriding_config_and_finds_a_legacy_config_by_system() {
    env()
        .exec(
            r#"
            assert(C_Traits.GetConfigIDBySystemID(1) == nil)
            assert(C_Traits.GetConfigIDByTreeID(672) == nil)
            assert(C_Traits.GetConfigInfo(1) == nil)
            assert(C_Traits.GetConfigIDBySystemID(45) == 1187)
            assert(C_Traits.GetConfigIDBySystemID(10) == nil, "class trees have combat configs")
            "#,
        )
        .unwrap();
}

#[cfg(modern_retail_api)]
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
        active_config, 100_066,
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
    crate::common::learn_hero_talents(&env);
    crate::common::save_loadout(&env, "Protection build");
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
    crate::common::learn_hero_talents(&env);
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
                assert(not tContains(C_ClassTalents.GetConfigIDsBySpecID(specID), configID), text)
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
        A_Admin.ResetTalents()
        local paladinNode = buyFirst(paladin)
        assert(ranks(paladin, paladinNode) == 1)

        A_Admin.SetPlayerClass(1)
        local warrior = C_ClassTalents.GetActiveConfigID()
        assert(warrior ~= paladin)
        A_Admin.ResetTalents()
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
        checkSent(100070)
        "#,
    )
    .unwrap();
    let loadout = crate::common::save_loadout(&env, "Retribution build");
    env.exec(&format!("LOADOUT = {loadout}")).unwrap();
    env.exec(
        r#"
        A_Admin.SetSpec(3)
        assert(C_ClassTalents.LoadConfig(LOADOUT, true) == Enum.LoadConfigResult.NoChangesNecessary)
        assert(C_ClassTalents.GetActiveConfigID() == 100070)
        assert(#SENT == 0)
        A_Admin.SetSpec(1)
        checkSent(100065)
        assert(C_SpecializationInfo.SetSpecialization(2))
        A_Admin.AdvanceTime(30)
        assert(#SENT == 0)
        "#,
    )
    .unwrap();
    wow_ui_sim::lua_api::cast_completion::tick_casting(&env);
    env.exec("checkSent(100066); assert(countFailures() == 3)")
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
const LOADOUT_HELPERS: &str = r#"
    A_Admin.ResetTalents()
    CONFIG = C_ClassTalents.GetActiveConfigID()
    TREE = C_Traits.GetConfigInfo(CONFIG).treeIDs[1]
    SENT = {}
    local listener = CreateFrame("Frame")
    for _, event in ipairs({"TRAIT_NODE_CHANGED", "TRAIT_SUB_TREE_CHANGED", "TRAIT_TREE_CHANGED",
        "TRAIT_TREE_CURRENCY_INFO_UPDATED", "TRAIT_CONFIG_UPDATED", "ACTIVE_COMBAT_CONFIG_CHANGED",
        "SELECTED_LOADOUT_CHANGED"}) do
        listener:RegisterEvent(event)
    end
    listener:SetScript("OnEvent", function(_, event, value)
        table.insert(SENT, event .. ":" .. tostring(value))
    end)
    function ranks(node) return C_Traits.GetNodeInfo(CONFIG, node).ranksPurchased end
    function takeSent()
        local sent = table.concat(SENT, ",")
        SENT = {}
        return sent
    end
    -- Each node of the tree has one notice, and the events have this order.
    function checkWholeTree(want)
        local phases, nodes = {}, 0
        for _, entry in ipairs(SENT) do
            local event = entry:match("^[^:]+")
            if event == "TRAIT_NODE_CHANGED" then nodes = nodes + 1 end
            if phases[#phases] ~= event then table.insert(phases, event) end
        end
        assert(nodes == #C_Traits.GetTreeNodes(TREE), nodes)
        local order = table.concat(phases, ",")
        assert(order == want, order)
    end
    -- The first visible single node without ranks.
    for _, id in ipairs(C_Traits.GetTreeNodes(TREE)) do
        local info = C_Traits.GetNodeInfo(CONFIG, id)
        if info.isVisible and info.type == Enum.TraitNodeType.Single and info.ranksPurchased == 0 then
            NODE = id
            break
        end
    end
    assert(NODE, "no visible node without ranks")
"#;

/// `LOADOUT` is a loadout with the committed ranks (none), `OTHER` one of another specialization.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
fn env_with_loadouts() -> WowLuaEnv {
    let env = env();
    env.exec("A_Admin.SetSpec(1)").unwrap();
    let other = crate::common::save_loadout(&env, "Other specialization");
    env.exec("A_Admin.SetSpec(2) A_Admin.ResetTalents()")
        .unwrap();
    let loadout = crate::common::save_loadout(&env, "First loadout");
    env.exec(&format!("LOADOUT, OTHER = {loadout}, {other}"))
        .unwrap();
    env.exec(LOADOUT_HELPERS).unwrap();
    env
}

/// Clean-room answer 473: the active config, a config of another specialization and an unknown
/// number are errors. They keep the staged ranks and send no event.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_refused_load_keeps_the_staged_ranks() {
    let env = env_with_loadouts();
    env.exec(
        r#"
        A_Admin.SetTalentRank(NODE, 1)
        takeSent()
        for _, id in ipairs({CONFIG, OTHER, 987654}) do
            for _, apply in ipairs({false, true}) do
                local result, message, learned = C_ClassTalents.LoadConfig(id, apply)
                assert(result == Enum.LoadConfigResult.Error, id)
                assert(message == nil and next(learned) == nil)
            end
        end
        assert(ranks(NODE) == 1 and C_Traits.ConfigHasStagedChanges(CONFIG))
        assert(takeSent() == "")
        "#,
    )
    .unwrap();
}

/// Clean-room answer 494: the rollback events of the tree are before `TRAIT_TREE_CHANGED`, also
/// when the loadout has the committed ranks.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_load_first_rolls_back_the_staged_ranks() {
    let env = env_with_loadouts();
    env.exec(
        r#"
        A_Admin.SetTalentRank(NODE, 1)
        takeSent()
        local result, message, learned = C_ClassTalents.LoadConfig(LOADOUT, false)
        assert(result == Enum.LoadConfigResult.NoChangesNecessary, result)
        assert(message == nil and next(learned) == nil)
        assert(ranks(NODE) == 0 and not C_Traits.ConfigHasStagedChanges(CONFIG))

        checkWholeTree("TRAIT_NODE_CHANGED,TRAIT_SUB_TREE_CHANGED,"
            .. "TRAIT_TREE_CURRENCY_INFO_UPDATED,TRAIT_TREE_CHANGED")
        SENT = {}

        assert(C_ClassTalents.LoadConfig(LOADOUT, false) == Enum.LoadConfigResult.NoChangesNecessary)
        assert(takeSent() == "TRAIT_TREE_CHANGED:" .. TREE)
        "#,
    )
    .unwrap();
}

/// Clean-room answer 506: the new hero tree comes before the old one, each with a notice and a
/// record of its members that holds only `subTreeActive`.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_change_of_the_hero_tree_reports_the_members_of_both_trees() {
    let env = env();
    crate::common::learn_hero_talents(&env);
    env.exec(LOADOUT_HELPERS).unwrap();
    env.exec(
        r#"
        local function other(old)
            for _, node in ipairs(C_Traits.GetSubTreeInfo(CONFIG, old).subTreeSelectionNodeIDs) do
                if C_Traits.GetNodeInfo(CONFIG, node).isVisible then
                    for _, entry in ipairs(C_Traits.GetNodeInfo(CONFIG, node).entryIDs) do
                        local subTree = C_Traits.GetEntryInfo(CONFIG, entry).subTreeID
                        if subTree ~= old then return node, entry, subTree end
                    end
                end
            end
        end
        local old = C_ClassTalents.GetActiveHeroTalentSpec()
        local node, entry, new = other(old)
        assert(node, "no other hero tree")

        local want, got = {}, {}
        for _, subTree in ipairs({new, old}) do
            table.insert(want, "tree " .. subTree)
            for _, id in ipairs(C_Traits.GetTreeNodes(TREE)) do
                if C_Traits.GetNodeInfo(CONFIG, id).subTreeID == subTree then
                    table.insert(want, id .. " " .. tostring(subTree == new))
                end
            end
        end
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("TRAIT_SUB_TREE_CHANGED")
        listener:RegisterEvent("TRAIT_NODE_CHANGED_PARTIAL")
        listener:SetScript("OnEvent", function(_, event, id, partial)
            if event == "TRAIT_SUB_TREE_CHANGED" then table.insert(got, "tree " .. id) return end
            local key, value = next(partial)
            assert(key == "subTreeActive" and next(partial, key) == nil)
            table.insert(got, id .. " " .. tostring(value))
        end)
        assert(C_Traits.SetSelection(CONFIG, node, entry))
        assert(C_ClassTalents.GetActiveHeroTalentSpec() == new)
        assert(#want > 4 and table.concat(got, ",") == table.concat(want, ","), table.concat(got, ","))
        "#,
    )
    .unwrap();
}

/// Clean-room answer 506: the currency limits the reset, not the notices.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_reset_of_one_currency_reports_the_whole_tree() {
    let env = env();
    env.exec(LOADOUT_HELPERS).unwrap();
    env.exec(
        r#"
        A_Admin.SetTalentRank(NODE, 1)
        takeSent()
        assert(C_Traits.ResetTreeByCurrency(CONFIG, TREE, C_Traits.GetNodeCost(CONFIG, NODE)[1].ID))
        assert(ranks(NODE) == 0)
        checkWholeTree("TRAIT_NODE_CHANGED,TRAIT_SUB_TREE_CHANGED,TRAIT_TREE_CURRENCY_INFO_UPDATED")
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_loadout_is_copied_into_the_active_config() {
    let env = env_with_loadouts();
    env.exec(
        r#"
        -- The new loadout has the committed ranks of the active config, with NODE.
        A_Admin.SetTalentRank(NODE, 1)
        assert(C_Traits.CommitConfig(CONFIG))
        assert(C_ClassTalents.RequestNewConfig("With the node"))
        "#,
    )
    .unwrap();
    env.fire_on_update(0.1).unwrap();
    env.exec(
        r#"
        local ids = C_ClassTalents.GetConfigIDsBySpecID()
        WITH_NODE = ids[#ids]
        assert(#ids == 2 and C_Traits.GetConfigInfo(WITH_NODE).name == "With the node")
        takeSent()

        local result, _, learned = C_ClassTalents.LoadConfig(LOADOUT, false)
        assert(result == Enum.LoadConfigResult.Ready, result)
        assert(ranks(NODE) == 0 and C_Traits.ConfigHasStagedChanges(CONFIG))
        assert(next(learned) == nil, "no rank rises")
        assert(takeSent() == "TRAIT_TREE_CHANGED:" .. TREE)

        assert(C_ClassTalents.LoadConfig(LOADOUT, true) == Enum.LoadConfigResult.LoadInProgress)
        assert(ranks(NODE) == 0 and not C_Traits.ConfigHasStagedChanges(CONFIG))
        assert(not takeSent():find("TRAIT_CONFIG_UPDATED"))
        assert(C_ClassTalents.LoadConfig(WITH_NODE, true) == Enum.LoadConfigResult.Error)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.1).unwrap();
    env.exec(
        r#"
        local sent = takeSent()
        assert(sent == "TRAIT_CONFIG_UPDATED:" .. CONFIG, sent)
        local result, _, learned = C_ClassTalents.LoadConfig(WITH_NODE, true)
        assert(result == Enum.LoadConfigResult.LoadInProgress)
        assert(#learned == 1 and learned[1] == NODE)
        assert(ranks(NODE) == 1 and C_ClassTalents.GetActiveConfigID() == CONFIG)
        assert(C_ClassTalents.GetLastSelectedSavedConfigID(66) == nil)
        "#,
    )
    .unwrap();
}

/// Clean-room answer 497: the staged ranks go into the loadout at the next tick and stay staged in
/// the active config.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_save_stores_the_active_ranks_in_the_loadout() {
    let env = env_with_loadouts();
    env.exec(
        r#"
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("PLAYER_TALENT_UPDATE")
        listener:SetScript("OnEvent", function(_, event) table.insert(SENT, event) end)
        NAME = C_Traits.GetConfigInfo(LOADOUT).name
        A_Admin.SetTalentRank(NODE, 1)
        takeSent()
        assert(C_ClassTalents.SaveConfig(LOADOUT) == true)
        assert(takeSent() == "", "the call sends no event")
        "#,
    )
    .unwrap();
    env.fire_on_update(0.1).unwrap();
    let last = if cfg!(feature = "client-ptr") {
        ",PLAYER_TALENT_UPDATE"
    } else {
        ""
    };
    env.exec(&format!(
        r#"
        local sent = takeSent()
        assert(sent == "TRAIT_NODE_CHANGED:" .. NODE .. ",TRAIT_TREE_CURRENCY_INFO_UPDATED:" .. TREE
            .. ",TRAIT_CONFIG_UPDATED:" .. LOADOUT .. "{last}", sent)
        assert(ranks(NODE) == 1 and C_Traits.ConfigHasStagedChanges(CONFIG))
        assert(C_Traits.GetConfigInfo(LOADOUT).name == NAME)
        assert(C_ClassTalents.GetLastSelectedSavedConfigID(66) == nil)

        assert(C_Traits.RollbackConfig(CONFIG) and ranks(NODE) == 0)
        local result, _, learned = C_ClassTalents.LoadConfig(LOADOUT, false)
        assert(result == Enum.LoadConfigResult.Ready, result)
        assert(#learned == 1 and learned[1] == NODE and ranks(NODE) == 1)
        "#
    ))
    .unwrap();
}

/// Clean-room answer 497: no difference, or no loadout. The refusal of the active config and of a
/// loadout of another specialization is a policy of the simulator.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_refused_save_changes_nothing() {
    let env = env_with_loadouts();
    env.exec(
        r#"
        assert(C_ClassTalents.SaveConfig(LOADOUT) == false, "the ranks are equal")
        A_Admin.SetTalentRank(NODE, 1)
        takeSent()
        for _, id in ipairs({987654, CONFIG, OTHER}) do
            assert(C_ClassTalents.SaveConfig(id) == false, id)
        end
        "#,
    )
    .unwrap();
    env.fire_on_update(0.1).unwrap();
    env.exec(
        r#"
        local sent = takeSent()
        assert(sent == "", sent)
        assert(ranks(NODE) == 1 and C_Traits.ConfigHasStagedChanges(CONFIG))
        "#,
    )
    .unwrap();
}

/// Clean-room answer 494.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn the_stored_selection_starts_empty_and_survives_a_delete() {
    let env = env();
    env.exec(
        r#"
        assert(select('#', C_ClassTalents.GetLastSelectedSavedConfigID(66)) == 1)
        assert(C_ClassTalents.GetLastSelectedSavedConfigID(66) == nil)
        assert(C_ClassTalents.RequestNewConfig("Own loadout"))
        "#,
    )
    .unwrap();
    env.fire_on_update(0.1).unwrap();
    env.exec(
        r#"
        local ids = C_ClassTalents.GetConfigIDsBySpecID(66)
        local own = ids[#ids]
        C_ClassTalents.UpdateLastSelectedSavedConfigID(66, own)
        assert(C_ClassTalents.DeleteConfig(own))
        assert(#C_ClassTalents.GetConfigIDsBySpecID(66) == 0)
        assert(C_ClassTalents.GetLastSelectedSavedConfigID(66) == own)
        C_ClassTalents.UpdateLastSelectedSavedConfigID(66)
        assert(C_ClassTalents.GetLastSelectedSavedConfigID(66) == nil)
        "#,
    )
    .unwrap();
}

/// The second group has its own config. A class change goes to the config of the class, not to
/// that of the second group.
#[cfg(feature = "client-wowforever")]
#[test]
fn the_first_talent_group_keeps_its_config() {
    let env = env();
    env.exec(
        r#"
        local first = C_ClassTalents.GetActiveConfigID()
        A_Admin.SetSecondarySpecConfig(777)
        C_SpecializationInfo.SetActiveSpecGroup(2)
        assert(C_ClassTalents.GetActiveConfigID() == 777)
        C_SpecializationInfo.SetActiveSpecGroup(1)
        assert(C_ClassTalents.GetActiveConfigID() == first)
        C_SpecializationInfo.SetActiveSpecGroup(2)
        A_Admin.SetPlayerClass(8)
        A_Admin.SetPlayerClass(2)
        assert(C_ClassTalents.GetActiveConfigID() == first, C_ClassTalents.GetActiveConfigID())
        assert(C_SpecializationInfo.GetActiveSpecGroup() == 1)
        assert(C_SpecializationInfo.GetCombatConfigIDForSpecGroup(1) == first)
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn an_unknown_config_shows_no_talents_of_the_present_specialization() {
    let env = env();
    crate::common::learn_hero_talents(&env);
    let loadout = crate::common::save_loadout(&env, "Protection build");
    env.exec(&format!("LOADOUT = {loadout}")).unwrap();
    env.exec(
        r#"
        local protectionNode = 99838
        assert(C_Traits.GetNodeInfo(100066, protectionNode).isVisible)
        assert(C_Traits.GetNodeInfo(LOADOUT, protectionNode).isVisible)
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
        A_Admin.SetTraitOperations('{"readyForCommit":false}')
        assert(not C_Traits.IsReadyForCommit())
    "#).unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn the_combat_configs_hold_the_active_config_and_the_loadouts() {
    let env = env();
    env.exec(
        r#"
        local configs = C_Traits.GetConfigsByType(Enum.TraitConfigType.Combat)
        local loadouts = C_ClassTalents.GetConfigIDsBySpecID()
        assert(configs[1] == C_ClassTalents.GetActiveConfigID())
        assert(#configs == #loadouts + 1, #configs)
        for index, loadout in ipairs(loadouts) do assert(configs[index + 1] == loadout) end
        assert(#C_Traits.GetConfigsByType(Enum.TraitConfigType.Invalid) == 0)
        "#,
    )
    .expect("combat configs");
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn can_refund_rank_agrees_with_the_node_info() {
    let env = env();
    env.exec(
        r#"
        local config = C_ClassTalents.GetActiveConfigID()
        local tree = C_Traits.GetConfigInfo(config).treeIDs[1]
        local refundable = 0
        for _, node in ipairs(C_Traits.GetTreeNodes(tree)) do
            local canRefund = C_Traits.CanRefundRank(config, node)
            assert(canRefund == C_Traits.GetNodeInfo(config, node).canRefundRank, node)
            if canRefund then refundable = refundable + 1 end
        end
        assert(refundable > 0)
        assert(C_Traits.CanRefundRank(config, 0) == false)
        "#,
    )
    .expect("refundable nodes");
}

#[cfg(modern_retail_api)]
const CONFIG_INFO: &str = r#"
    local COMBAT, GENERIC = 1, 3
    local function check(config, kind, tree)
        local info = C_Traits.GetConfigInfo(config)
        local keys = {}
        for key in pairs(info) do table.insert(keys, key) end
        table.sort(keys)
        local text = config .. ":" .. table.concat(keys, ",")
        assert(text == config .. ":ID,name,treeIDs,type,usesSharedActionBars", text)
        assert(info.ID == config and info.type == kind, text)
        assert(type(info.name) == "string" and info.usesSharedActionBars == false, text)
        assert(tree == nil or #info.treeIDs == 1 and info.treeIDs[1] == tree, text)
    end
    check(C_ClassTalents.GetActiveConfigID(), COMBAT)
    local skyriding = C_Traits.GetConfigIDByTreeID(672)
    assert((skyriding ~= nil) == HAS_SKYRIDING)
    if skyriding then check(skyriding, GENERIC, 672) end
    local companion = C_Traits.GetConfigIDByTreeID(1223)
    assert((companion ~= nil) == HAS_COMPANION)
    if companion then check(companion, GENERIC, 1223) end
    for _, unknown in ipairs({-2, 987654}) do
        assert(select('#', C_Traits.GetConfigInfo(unknown)) == 0, unknown)
    end
    assert(select('#', C_Traits.GetConfigIDByTreeID(987654)) == 0)
    assert(select('#', C_Traits.GetConfigIDBySystemID(987654)) == 0)
"#;

/// Clean room answer 514, parts 1 to 3.
#[cfg(modern_retail_api)]
#[test]
fn a_config_record_has_five_keys_and_an_unknown_config_has_no_record() {
    let env = env();
    let is_retail = !cfg!(feature = "client-wowforever");
    env.exec(&format!(
        "HAS_SKYRIDING = {is_retail}; HAS_COMPANION = false"
    ))
    .unwrap();
    env.exec(CONFIG_INFO)
        .expect("config records without a companion");
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec(&format!("HAS_COMPANION = {is_retail}")).unwrap();
    env.exec(CONFIG_INFO)
        .expect("config records with a companion");
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn the_view_config_is_a_combat_record_after_its_initialization() {
    env()
        .exec(
            r#"
        local VIEW = Constants.TraitConsts.VIEW_TRAIT_CONFIG_ID
        assert(select('#', C_Traits.GetConfigInfo(VIEW)) == 0)
        C_ClassTalents.InitializeViewLoadout(65, 80)
        local info = C_Traits.GetConfigInfo(VIEW)
        assert(info.ID == VIEW and info.type == Enum.TraitConfigType.Combat)
        assert(info.treeIDs[1] == C_ClassTalents.GetTraitTreeForSpec(65))
        "#,
        )
        .expect("view config");
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever",
    feature = "client-mists"
))]
#[test]
fn the_generic_configs_are_those_that_their_trees_find() {
    env()
        .exec(
            r#"
        local configs = C_Traits.GetConfigsByType(Enum.TraitConfigType.Generic)
        assert(#configs >= 1, #configs)
        for _, config in ipairs(configs) do
            local tree = C_Traits.GetConfigInfo(config).treeIDs[1]
            assert(C_Traits.GetConfigIDByTreeID(tree) == config, config)
        end
        "#,
        )
        .expect("generic configs");
}

/// INFERRED: `ignoreCost` leaves out only the currency check.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn purchase_all_ranks_can_ignore_the_cost() {
    env()
        .exec(
            r#"
        local config = C_ClassTalents.GetActiveConfigID()
        local tree = C_Traits.GetConfigInfo(config).treeIDs[1]
        local function find(isWanted)
            for _, id in ipairs(C_Traits.GetTreeNodes(tree)) do
                local node = C_Traits.GetNodeInfo(config, id)
                if node.isVisible and not node.subTreeID and #node.entryIDs == 1 and isWanted(node) then
                    return id
                end
            end
        end
        local function buyable(node) return node.canPurchaseRank end
        local node = find(buyable)
        while node do
            assert(C_Traits.PurchaseAllRanks(config, node, false))
            node = find(buyable)
        end
        local unpaid = assert(find(function(info)
            return info.isAvailable and info.meetsEdgeRequirements and info.currentRank < info.maxRanks
        end), "no open node without points")
        local before = C_Traits.GetNodeInfo(config, unpaid).ranksPurchased
        assert(C_Traits.PurchaseAllRanks(config, unpaid, false))
        assert(C_Traits.GetNodeInfo(config, unpaid).ranksPurchased == before)
        assert(C_Traits.PurchaseAllRanks(config, unpaid, true))
        local after = C_Traits.GetNodeInfo(config, unpaid)
        assert(after.ranksPurchased == after.maxRanks)
        assert(C_Traits.PurchaseAllRanks(987654, unpaid, true) == false)
        "#,
        )
        .expect("purchase of all ranks");
}

/// A visible node with one entry and no rank.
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
fn a_confirmed_talent_wipe_takes_the_price_once() {
    let env = env();
    env.exec(FREE_NODE).unwrap();
    env.exec(
        r#"
        A_Admin.SetTalentMasterInRange(true)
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
