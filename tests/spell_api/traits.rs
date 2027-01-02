use super::{WowLuaEnv, env};

const FOREVER: bool = cfg!(feature = "client-wowforever");
const CONFIG: i32 = if FOREVER { 1486 } else { 100_066 };
/// The Forever export has no skyriding tree.
const SKYRIDING_CONFIG: Option<i32> = if FOREVER { None } else { Some(1) };
const TREE: i32 = if FOREVER { 1100 } else { 790 };
const CURRENCY: i32 = if FOREVER { 3820 } else { 2801 };

#[test]
fn test_traits_generate_import_string() {
    let env = env();
    let s: String = env.eval("return C_Traits.GenerateImportString(1)").unwrap();
    assert!(!s.is_empty());
}

#[test]
fn test_traits_get_config_id_by_system_id() {
    let env = env();
    let id: Option<i32> = env
        .eval("return (C_Traits.GetConfigIDBySystemID(1))")
        .unwrap();
    assert_eq!(id, SKYRIDING_CONFIG);
}

/// Native searches only the Generic configs, so a class tree has none (clean room answer 514).
#[test]
fn test_traits_get_config_id_by_tree_id() {
    let env = env();
    let (id, class_values): (Option<i32>, i32) = env
        .eval(&format!(
            "return (C_Traits.GetConfigIDByTreeID(672)), select('#', C_Traits.GetConfigIDByTreeID({TREE}))"
        ))
        .unwrap();
    assert_eq!((id, class_values), (SKYRIDING_CONFIG, 0));
}

#[test]
fn test_traits_get_config_info() {
    let env = env_with_active_config();
    let is_table: bool = env
        .eval("return type(C_Traits.GetConfigInfo(ACTIVE_CONFIG)) == 'table'")
        .unwrap();
    assert!(is_table);
}

#[test]
fn test_traits_get_config_info_exposes_tree_ids() {
    let env = env();
    let first_tree_id: i32 = env
        .eval(&format!(
            "return C_Traits.GetConfigInfo({CONFIG}).treeIDs[1]"
        ))
        .unwrap();
    assert_eq!(first_tree_id, TREE);
}

#[test]
fn test_traits_get_node_info_unknown() {
    let env = env();
    let id: i32 = env.eval("return C_Traits.GetNodeInfo(1, 1).ID").unwrap();
    assert_eq!(id, 1);
}

#[test]
fn test_traits_get_node_info_exposes_position_fields() {
    let env = env();
    let result: String = env
        .eval(&format!(
            r#"
            local nodeID = C_Traits.GetTreeNodes({CONFIG}, {TREE})[1]
            local info = C_Traits.GetNodeInfo({CONFIG}, nodeID)
            if type(info) ~= "table" then
                return "expected_table"
            end
            if info.posX == nil or info.posY == nil then
                return "missing_position"
            end
            if info.type == nil or info.flags == nil then
                return "missing_node_shape"
            end
            if type(info.visibleEdges) ~= "table" then
                return "missing_edges"
            end
            return "ok"
            "#
        ))
        .unwrap();
    assert_eq!(result, "ok");
}

/// A parent talent and the two talents that it unlocks.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
/// A node, its maximum rank, and its rows for the unlocked nodes in the order of `TraitEdge`.
const PARENT: (u32, u32, &str) = if FOREVER {
    (105701, 3, "105693")
} else {
    (81621, 2, "103861 93357")
};

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn node_edges(env: &wow_ui_sim::lua_api::WowLuaEnv, node: u32, active_only: bool) -> String {
    env.eval(&format!(
        r#"
        local rows = {{}}
        for _, edge in ipairs(C_Traits.GetNodeInfo({CONFIG}, {node}).visibleEdges) do
            if edge.isActive or not {active_only} then rows[#rows + 1] = edge.targetNode end
        end
        return table.concat(rows, " ")
        "#
    ))
    .unwrap()
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn visible_edges_name_the_unlocked_talents_and_are_active_at_full_rank() {
    let env = env();
    let (parent, max_rank, children) = PARENT;
    let first = children.split(' ').next().unwrap();
    env.state().borrow_mut().talents.node_ranks.clear();
    for rank in 0..=max_rank {
        let mut state = env.state().borrow_mut();
        state.talents.node_ranks.insert(parent, rank);
        drop(state);
        let full = rank == max_rank;
        assert_eq!(node_edges(&env, parent, false), children);
        let active = if full { children } else { "" };
        assert_eq!(node_edges(&env, parent, true), active, "rank {rank}");
        let meets: bool = env
            .eval(&format!(
                "return C_Traits.GetNodeInfo({CONFIG}, {first}).meetsEdgeRequirements"
            ))
            .unwrap();
        assert_eq!(meets, full, "child at parent rank {rank}");
    }
    assert_eq!(node_edges(&env, first.parse().unwrap(), false), "");
}

/// 81508 and 103852 belong to Holy; the config is for Protection.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn hidden_talents_give_and_get_no_visible_edges() {
    let env = env();
    let targets = node_edges(&env, 81597, false);
    let has = |node: &str| targets.split(' ').any(|target| target == node);
    assert!(has("81507") && !has("81508"), "{targets}");

    assert_eq!(node_edges(&env, 103852, false), "");
    let status: String = env
        .eval(&format!(
            "local info = C_Traits.GetNodeInfo({CONFIG}, 103852)
             return tostring(info.isVisible) .. ' ' .. tostring(info.meetsEdgeRequirements)"
        ))
        .unwrap();
    assert_eq!(status, "false false");
}

#[test]
fn test_traits_get_entry_info_nil() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_Traits.GetEntryInfo(1, 1) == nil")
        .unwrap();
    assert!(is_nil);
}

#[test]
fn test_traits_get_condition_info_exposes_condition_shape() {
    let env = env();
    if FOREVER {
        env.exec(
            r#"
            local configID = C_ClassTalents.GetActiveConfigID()
            local node = C_Traits.GetNodeInfo(configID, 105320)
            assert(tContains(node.groupIDs, 11486))
            local info = C_Traits.GetConditionInfo(configID, 43327)
            assert(type(info) == 'table' and info.condID == 43327)
            assert(info.ranksGranted == nil or info.ranksGranted > 0)
            assert(type(info.isMet) == 'boolean' and type(info.isSufficient) == 'boolean')
            assert(type(info.type) == 'number')
        "#,
        )
        .unwrap();
        return;
    }
    let result: String = env
        .eval(
            r#"
            local configID = C_ClassTalents.GetActiveConfigID()
            local treeID = C_Traits.GetConfigInfo(configID).treeIDs[1]
            for _, nodeID in ipairs(C_Traits.GetTreeNodes(configID, treeID)) do
                local node = C_Traits.GetNodeInfo(configID, nodeID)
                for _, conditionID in ipairs(node.conditionIDs or {}) do
                    local info = C_Traits.GetConditionInfo(configID, conditionID)
                    if type(info) ~= "table" then
                        return "expected_table"
                    end
                    if info.condID ~= conditionID then
                        return "bad_id"
                    end
                    if info.ranksGranted ~= nil and info.ranksGranted <= 0 then
                        return "bad_ranks"
                    end
                    if type(info.isMet) ~= "boolean" or type(info.isSufficient) ~= "boolean" then
                        return "missing_state"
                    end
                    if type(info.type) ~= "number" then
                        return "missing_type"
                    end
                    return "ok"
                end
            end
            return "no_conditions"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

/// Rows of tree 790: a tier with flag 1, a specialization with flag 4, a level without a flag.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_condition_shows_its_flags() {
    env()
        .exec(
            r#"
            for id, want in pairs({
                [48134] = "true false false",
                [20144] = "false false true",
                [49368] = "false false false",
            }) do
                local info = C_Traits.GetConditionInfo(C_ClassTalents.GetActiveConfigID(), id)
                local got = tostring(info.isGate) .. " " .. tostring(info.isAlwaysMet)
                    .. " " .. tostring(info.isSufficient)
                assert(got == want, id .. ": " .. got)
            end
            "#,
        )
        .unwrap();
}

#[test]
fn test_traits_get_condition_info_unknown_returns_nil() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_Traits.GetConditionInfo(C_ClassTalents.GetActiveConfigID(), 999999999) == nil")
        .unwrap();
    assert!(is_nil);
}

#[test]
#[cfg(not(modern_retail_api))]
fn test_traits_initialize_view_loadout() {
    let env = env();
    let ok: bool = env
        .eval("return C_Traits.InitializeViewLoadout(1, 1)")
        .unwrap();
    assert!(ok);
}

#[test]
fn test_traits_get_tree_info_valid() {
    let env = env();
    let is_table: bool = env
        .eval(&format!(
            "return type(C_Traits.GetTreeInfo({}, {})) == 'table'",
            if FOREVER { CONFIG } else { 1 },
            if FOREVER { TREE } else { 1 }
        ))
        .unwrap();
    assert!(is_table, "Known tree exists in the profile catalog");
}

#[test]
fn test_traits_get_tree_hash_is_stable_and_tree_specific() {
    let env = env();
    let result: String = env
        .eval(&format!(
            r#"
            local function hashString(treeID)
                local hash = C_Traits.GetTreeHash(treeID)
                assert(type(hash) == "table" and #hash == 16, "expected a 16-lane tree hash")
                return table.concat(hash, ",")
            end

            return hashString({TREE}) .. "|" .. hashString(999999)
            "#
        ))
        .unwrap();

    let (paladin_hash, missing_hash) = result
        .split_once('|')
        .expect("hash result should contain a separator");
    assert!(
        paladin_hash.split(',').any(|lane| lane != "0"),
        "known trees should produce a non-zero tree hash"
    );
    assert!(
        missing_hash.split(',').all(|lane| lane == "0"),
        "unknown trees should produce an all-zero tree hash"
    );
    assert_ne!(paladin_hash, missing_hash);
}

#[test]
fn test_traits_get_tree_currency_info_exposes_currency_fields() {
    let env = env();
    let result: String = env
        .eval(&format!(
            r#"
            local info = C_Traits.GetTreeCurrencyInfo({CONFIG}, {TREE}, false)
            if type(info) ~= "table" then
                return "expected_table"
            end
            if type(info[1]) ~= "table" then
                return "expected_entry"
            end
            if info[1].traitCurrencyID == nil then
                return "missing_currency_id"
            end
            if info[1].quantity == nil then
                return "missing_quantity"
            end
            if info[1].spent == nil then
                return "missing_spent"
            end
            return "ok"
            "#
        ))
        .unwrap();
    assert_eq!(result, "ok");
}

#[test]
fn test_traits_get_trait_currency_info_returns_currency_type() {
    let env = env();
    let has_currency_type: bool = env
        .eval(
            &format!("local _, _, currencyTypesID = C_Traits.GetTraitCurrencyInfo({CURRENCY}); return currencyTypesID ~= nil"),
        )
        .unwrap();
    assert!(has_currency_type);
}

#[test]
fn test_traits_get_tree_info_nil_invalid() {
    let env = env();
    let is_nil: bool = env
        .eval("return select('#', C_Traits.GetTreeInfo(1, 999999)) == 0")
        .unwrap();
    assert!(is_nil);
}

#[test]
fn test_traits_get_tree_nodes_empty() {
    let env = env();
    let is_table: bool = env
        .eval("return type(C_Traits.GetTreeNodes(1, 1)) == 'table'")
        .unwrap();
    assert!(is_table);
}

#[test]
#[cfg(not(modern_retail_api))]
fn all_tree_ids_have_the_trees_of_two_classes() {
    let env = env();
    let found: bool = env
        .eval(
            "local all = {} for _, id in ipairs(C_Traits.GetAllTreeIDs()) do all[id] = true end \
             return all[790] and all[850]",
        )
        .unwrap();
    assert!(found);
}

#[test]
fn test_traits_get_trait_system_flags() {
    let env = env();
    let config = if FOREVER { 1187 } else { 1 };
    let flags: i32 = env
        .eval(&format!("return C_Traits.GetTraitSystemFlags({config})"))
        .unwrap();
    assert_eq!(flags, if FOREVER { 1 } else { 2 });
}

#[test]
fn test_traits_get_trait_system_flags_for_class_config() {
    let env = env();
    let flags: i32 = env
        .eval(&format!("return C_Traits.GetTraitSystemFlags({CONFIG})"))
        .unwrap();
    assert_eq!(flags, if FOREVER { 1 } else { 0 });
}

/// `ACTIVE_CONFIG` is the active talent config; the Classic clients have no `C_ClassTalents`.
fn env_with_active_config() -> WowLuaEnv {
    let env = env();
    let config = env.state().borrow().talents.active_config_id;
    env.exec(&format!("A_Admin.ResetTalents() ACTIVE_CONFIG = {config}"))
        .unwrap();
    env
}

#[test]
fn test_traits_can_purchase_rank() {
    let env = env_with_active_config();
    let can: bool = env
        .eval(
            r#"
            local configID = ACTIVE_CONFIG
            local treeID = C_Traits.GetConfigInfo(configID).treeIDs[1]
            for _, nodeID in ipairs(C_Traits.GetTreeNodes(treeID)) do
                local nodeInfo = C_Traits.GetNodeInfo(configID, nodeID)
                if nodeInfo and nodeInfo.canPurchaseRank and nodeInfo.entryIDs and nodeInfo.entryIDs[1] then
                    return C_Traits.CanPurchaseRank(configID, nodeID, nodeInfo.entryIDs[1])
                end
            end
            return false
            "#,
        )
        .unwrap();
    assert!(can);
}

#[test]
fn test_traits_can_purchase_rank_matches_node_info() {
    let env = env_with_active_config();
    let result: String = env
        .eval(
            r#"
            local configID = ACTIVE_CONFIG
            local treeID = C_Traits.GetConfigInfo(configID).treeIDs[1]
            for _, nodeID in ipairs(C_Traits.GetTreeNodes(treeID)) do
                local nodeInfo = C_Traits.GetNodeInfo(configID, nodeID)
                if nodeInfo and nodeInfo.canPurchaseRank and nodeInfo.entryIDs and nodeInfo.entryIDs[1] then
                    local entryID = nodeInfo.entryIDs[1]
                    assert(C_Traits.CanPurchaseRank(configID, nodeID, entryID) == true, "CanPurchaseRank should match nodeInfo.canPurchaseRank")
                    return "ok"
                end
            end
            error("expected a purchasable node in the active config")
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[test]
fn test_traits_staged_changes_are_visible_after_purchase() {
    let env = env_with_active_config();
    let result: String = env
        .eval(
            r#"
            local configID = ACTIVE_CONFIG
            local treeID = C_Traits.GetConfigInfo(configID).treeIDs[1]
            local nodeID = nil
            local entryID = nil
            for _, candidateNodeID in ipairs(C_Traits.GetTreeNodes(treeID)) do
                local candidateInfo = C_Traits.GetNodeInfo(configID, candidateNodeID)
                if candidateInfo and candidateInfo.canPurchaseRank and candidateInfo.entryIDs and candidateInfo.entryIDs[1] then
                    nodeID = candidateNodeID
                    entryID = candidateInfo.entryIDs[1]
                    break
                end
            end
            assert(nodeID and entryID, "expected a purchasable node in the active config")

            assert(C_Traits.ConfigHasStagedChanges(configID) == false, "fresh config should not have staged changes")
            local purchases, refunds, swaps = C_Traits.GetStagedChanges(configID)
            assert(purchases == nil and refunds == nil and swaps == nil, "fresh config should not report staged changes")

            assert(C_Traits.CanPurchaseRank(configID, nodeID, entryID) == true, "node should be purchasable before the change")
            assert(C_Traits.PurchaseRank(configID, nodeID) == true, "purchase should succeed")
            assert(C_Traits.ConfigHasStagedChanges(configID) == true, "purchase should mark staged changes")

            purchases, refunds, swaps = C_Traits.GetStagedChanges(configID)
            assert(purchases and #purchases > 0 and purchases[1] == nodeID, "purchase should be reported for the changed node")
            assert(refunds and #refunds == 0, "purchase should not report refunds")
            assert(swaps and #swaps == 0, "purchase should not report selection swaps")

            local costs = C_Traits.GetStagedChangesCost(configID)
            assert(costs and #costs > 0, "purchase should report staged currency cost")
            local sawAmount = false
            for _, cost in ipairs(costs) do
                if cost.amount ~= 0 then
                    sawAmount = true
                    break
                end
            end
            assert(sawAmount, "staged costs should contain a non-zero amount")

            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

/// Client table `TraitCost`: node 104811 costs 500 for a rank, 104813 costs 1000, 81597 costs 1.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_rank_costs_the_price_of_its_node() {
    let env = env();
    let cost = |node: u32| -> (u32, u32) {
        env.eval(&format!(
            "local costs = C_Traits.GetNodeCost({CONFIG}, {node})
             assert(#costs == 1)
             return costs[1].ID, costs[1].amount"
        ))
        .unwrap()
    };
    let (currency, price) = cost(104811);
    assert_eq!(
        (price, cost(104813), cost(81597).1),
        (500, (currency, 1000), 1)
    );

    let spent = |node: u32, rank: u32| {
        let mut state = env.state().borrow_mut();
        state.talents.set_node_rank(node, rank);
        state.talents.spent_for_currency(currency)
    };
    assert_eq!(spent(104811, 3), 1500);
    assert_eq!(spent(104813, 1), 2500);
    assert_eq!(spent(104811, 1), 1500);
    let staged: i32 = env
        .eval(&format!(
            "for _, cost in ipairs(C_Traits.GetStagedChangesCost({CONFIG})) do
                 if cost.ID == {currency} then return cost.amount end
             end"
        ))
        .unwrap();
    assert_eq!(staged, 1500);
}

#[test]
fn test_traits_get_loadout_serialization_version() {
    let env = env();
    let ver: i32 = env
        .eval("return C_Traits.GetLoadoutSerializationVersion()")
        .unwrap();
    assert_eq!(ver, 2);
}
