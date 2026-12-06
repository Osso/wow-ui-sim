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
    let expected = if cfg!(feature = "client-wowforever") { 1486 } else { 201 };
    assert_eq!(active, expected, "seeded class starts on the profile config");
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

    assert_eq!(specs_a, vec![49, 50], "Holy hero specs");
    assert_eq!(specs_b, vec![48, 49], "Protection hero specs");
    assert_eq!(specs_c, vec![48, 50], "Retribution hero specs");
    assert_eq!(level_for_b, 71, "second return is the unlock level");
}

#[test]
fn get_trait_tree_for_spec_returns_tree_id() {
    let env = env();
    let (spec, expected) = if cfg!(feature = "client-wowforever") { (1486, 1100) } else { (66, 790) };
    let tree_id: i32 = env.eval(&format!("return C_ClassTalents.GetTraitTreeForSpec({spec})")).unwrap();
    assert_eq!(tree_id, expected, "Paladin class talent tree");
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
    assert!(prot_visible, "Protection hero selection node should be visible");
    assert!(ret_visible, "Retribution hero selection node should be visible");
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
fn non_paladin_view_loadouts_have_consistent_subtree_visibility_and_currency() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local configID = Constants.TraitConsts.VIEW_TRAIT_CONFIG_ID

            local function checkClass(classID)
                local numSpecs = C_SpecializationInfo.GetNumSpecializationsForClassID(classID)
                for specIndex = 1, numSpecs do
                    local specID = GetSpecializationInfoForClassID(classID, specIndex)
                    local treeID = C_ClassTalents.GetTraitTreeForSpec(specID)
                    if not treeID then
                        return "missing_tree:" .. tostring(classID) .. ":" .. tostring(specID)
                    end

                    C_ClassTalents.InitializeViewLoadout(specID, 80)
                    local nodes = C_Traits.GetTreeNodes(treeID)
                    for _, nodeID in ipairs(nodes) do
                        local nodeInfo = C_Traits.GetNodeInfo(configID, nodeID)
                        if nodeInfo and nodeInfo.isVisible and nodeInfo.subTreeID then
                            local subtreeInfo = C_Traits.GetSubTreeInfo(configID, nodeInfo.subTreeID)
                            if not (subtreeInfo and subtreeInfo.traitCurrencyID) then
                                return "missing_currency:" .. tostring(classID) .. ":" .. tostring(specID) .. ":" .. tostring(nodeInfo.subTreeID)
                            end
                        end
                    end
                end
                return "ok"
            end

            return checkClass(6)
            "#,
        )
        .unwrap();

    assert_eq!(
        result, "ok",
        "Death Knight cache warmup should not expose visible subtree nodes without currencies"
    );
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
