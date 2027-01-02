//! Tests for A_Admin spec and talent API.

use wow_ui_sim::lua_api::WowLuaEnv;

const SPEC_GETTER: &str = "C_SpecializationInfo.GetSpecialization";

const FOREVER: bool = cfg!(feature = "client-wowforever");

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

// ============================================================================
// SetSpec / GetSpecialization
// ============================================================================

#[test]
fn test_set_spec_readable_via_get_specialization() {
    let env = env();
    let spec: i32 = env
        .eval(&format!(
            r#"
            A_Admin.SetSpec(3)
            return {SPEC_GETTER}()
            "#
        ))
        .unwrap();
    assert_eq!(spec, 3);
}

#[test]
fn test_inspect_specialization_returns_active_spec_id() {
    let env = env();
    let spec_id: i32 = env
        .eval(&format!(
            "A_Admin.SetSpec({}); return GetInspectSpecialization('player')",
            if FOREVER { 1 } else { 3 }
        ))
        .unwrap();
    assert_eq!(spec_id, if FOREVER { 1486 } else { 70 });
}

#[test]
fn test_specialization_role_by_id_returns_role_token() {
    let env = env();
    let role: String = env
        .eval(&format!(
            "return GetSpecializationRoleByID({})",
            if FOREVER { 1486 } else { 70 }
        ))
        .unwrap();
    assert_eq!(role, "DAMAGER");
}

#[test]
fn test_set_spec_one() {
    let env = env();
    let spec: i32 = env
        .eval(&format!(
            r#"
            A_Admin.SetSpec(1)
            return {SPEC_GETTER}()
            "#
        ))
        .unwrap();
    assert_eq!(spec, 1);
}

#[test]
fn test_set_spec_two() {
    let env = env();
    let spec: i32 = env
        .eval(&format!(
            r#"
            A_Admin.SetSpec(2)
            return {SPEC_GETTER}()
            "#
        ))
        .unwrap();
    assert_eq!(spec, 2);
}

#[test]
fn test_set_spec_overrides_previous() {
    let env = env();
    let spec: i32 = env
        .eval(&format!(
            r#"
            A_Admin.SetSpec(1)
            A_Admin.SetSpec(4)
            return {SPEC_GETTER}()
            "#
        ))
        .unwrap();
    assert_eq!(spec, 4);
}

#[test]
fn test_get_num_spec_groups_reports_active_player_group() {
    let env = env();
    let (num_groups, active_group): (i32, i32) = env
        .eval("return GetNumSpecGroups(false), C_SpecializationInfo.GetActiveSpecGroup(false)")
        .unwrap();

    assert_eq!(num_groups, 1);
    assert_eq!(active_group, 1);
}

#[test]
fn test_get_specialization_mastery_spells_returns_iterable_table() {
    let env = env();
    let (is_table, iterated): (bool, bool) = env
        .eval(
            r#"
            local masterySpells = C_SpecializationInfo.GetSpecializationMasterySpells(2)
            for _ in ipairs(masterySpells) do end
            return type(masterySpells) == "table", true
            "#,
        )
        .unwrap();

    assert!(is_table);
    assert!(iterated);
}

// ============================================================================
// SetTalentRank
// ============================================================================

// Node 100734 is a regular (type 0) node in the Paladin class talent tree (tree 994).
// It has no spec-set condition, so it is visible regardless of active spec.
const PALADIN_NODE_ID: i32 = if FOREVER { 105332 } else { 100734 };

#[test]
fn test_set_talent_rank_does_not_error() {
    let env = env();
    let ok: bool = env
        .eval(&format!(
            "A_Admin.SetTalentRank({PALADIN_NODE_ID}, 2); return true"
        ))
        .unwrap();
    assert!(ok);
}

#[test]
fn test_set_talent_rank_reflected_in_get_node_info() {
    let env = env();
    let ranks: i32 = env
        .eval(&format!(
            r#"
            A_Admin.SetTalentRank({node}, 2)
            local info = C_Traits.GetNodeInfo(1, {node})
            return info.ranksPurchased
            "#,
            node = PALADIN_NODE_ID,
        ))
        .unwrap();
    assert_eq!(ranks, 2);
}

#[test]
fn test_set_talent_rank_zero_clears_ranks() {
    let env = env();
    let ranks: i32 = env
        .eval(&format!(
            r#"
            A_Admin.SetTalentRank({node}, 3)
            A_Admin.SetTalentRank({node}, 0)
            local info = C_Traits.GetNodeInfo(1, {node})
            return info.ranksPurchased
            "#,
            node = PALADIN_NODE_ID,
        ))
        .unwrap();
    assert_eq!(ranks, 0);
}

#[test]
fn test_set_talent_rank_updates_current_rank() {
    let env = env();
    let (current, active): (i32, i32) = env
        .eval(&format!(
            r#"
            A_Admin.SetTalentRank({node}, 1)
            local info = C_Traits.GetNodeInfo(1, {node})
            return info.currentRank, info.activeRank
            "#,
            node = PALADIN_NODE_ID,
        ))
        .unwrap();
    assert_eq!(current, 1);
    assert_eq!(active, 1);
}

// ============================================================================
// SetTalentSelection
// ============================================================================

#[test]
fn test_set_talent_selection_does_not_error() {
    let env = env();
    let ok: bool = env
        .eval(&format!(
            "A_Admin.SetTalentSelection({}, {}); return true",
            if FOREVER { 110298 } else { 100754 },
            if FOREVER { 136852 } else { 122583 }
        ))
        .unwrap();
    assert!(ok);
}

// ============================================================================
// ResetTalents
// ============================================================================

#[test]
fn test_reset_talents_clears_node_ranks() {
    let env = env();
    let ranks: i32 = env
        .eval(&format!(
            r#"
            A_Admin.SetTalentRank({node}, 3)
            A_Admin.ResetTalents()
            local info = C_Traits.GetNodeInfo(1, {node})
            return info.ranksPurchased
            "#,
            node = PALADIN_NODE_ID,
        ))
        .unwrap();
    assert_eq!(ranks, 0, "ResetTalents should clear all node ranks to 0");
}

#[test]
fn test_reset_talents_does_not_error() {
    let env = env();
    let ok: bool = env
        .eval(
            &format!("A_Admin.SetTalentRank({PALADIN_NODE_ID}, 2); A_Admin.SetTalentRank({}, 1); A_Admin.ResetTalents(); return true", if FOREVER { 105639 } else { 100754 }),
        )
        .unwrap();
    assert!(ok);
}

#[test]
fn test_reset_talents_allows_re_setting_ranks() {
    let env = env();
    let ranks: i32 = env
        .eval(&format!(
            r#"
            A_Admin.SetTalentRank({node}, 3)
            A_Admin.ResetTalents()
            A_Admin.SetTalentRank({node}, 1)
            local info = C_Traits.GetNodeInfo(1, {node})
            return info.ranksPurchased
            "#,
            node = PALADIN_NODE_ID,
        ))
        .unwrap();
    assert_eq!(ranks, 1);
}

#[cfg(modern_retail_api)]
#[test]
fn test_trait_config_mapping_names_the_active_config() {
    let env = env();
    if FOREVER {
        env.exec(
            r#"
            for _, identity in ipairs({{2,1486,1100}, {8,1482,1112}}) do
                A_Admin.SetPlayerClass(identity[1])
                assert(C_ClassTalents.GetActiveConfigID() == identity[2])
                assert(C_Traits.GetConfigInfo(identity[2]).treeIDs[1] == identity[3])
            end
        "#,
        )
        .unwrap();
        return;
    }
    crate::common::save_loadout(&env, "Protection build");
    env.exec(
        r#"
        local active = C_ClassTalents.GetActiveConfigID()
        local treeID = C_Traits.GetConfigInfo(active).treeIDs[1]
        local loadout = C_ClassTalents.GetConfigIDsBySpecID(66)[1]
        assert(C_ClassTalents.LoadConfig(loadout, false) ~= Enum.LoadConfigResult.Error)
        assert(C_ClassTalents.GetActiveConfigID() == active)
        assert(C_Traits.GetConfigInfo(loadout).treeIDs[1] == treeID)
        "#,
    )
    .unwrap();
}

/// `ACTIVE_CONFIG` is the active talent config; the Classic clients have no `C_ClassTalents`.
fn env_with_active_config() -> WowLuaEnv {
    let env = env();
    let config = env.state().borrow().talents.active_config_id;
    env.exec(&format!("ACTIVE_CONFIG = {config}; A_Admin.ResetTalents()"))
        .unwrap();
    env
}

#[test]
fn test_can_purchase_rank_tracks_live_node_gating() {
    let env = env_with_active_config();
    let (node_id, entry_id, can_before, can_after): (i32, i32, bool, bool) = env
        .eval(
            r#"
            local configID = ACTIVE_CONFIG
            local treeID = C_Traits.GetConfigInfo(configID).treeIDs[1]

            for _, nodeID in ipairs(C_Traits.GetTreeNodes(treeID)) do
                local nodeInfo = C_Traits.GetNodeInfo(configID, nodeID)
                if nodeInfo and nodeInfo.canPurchaseRank and nodeInfo.entryIDs and #nodeInfo.entryIDs == 1 then
                    local entryID = nodeInfo.entryIDs[1]
                    local canBefore = C_Traits.CanPurchaseRank(configID, nodeID, entryID)
                    for _ = 1, nodeInfo.totalMaxRanks do
                        assert(C_Traits.PurchaseRank(configID, nodeID))
                    end
                    local canAfter = C_Traits.CanPurchaseRank(configID, nodeID, entryID)
                    return nodeID, entryID, canBefore, canAfter
                end
            end

            error("expected at least one purchasable node in the active config")
            "#,
        )
        .unwrap();

    assert!(node_id > 0, "expected a live purchasable node");
    assert!(entry_id > 0, "expected a live purchasable entry");
    assert!(
        can_before,
        "purchasable node should report true before spending"
    );
    assert!(!can_after, "maxed node should stop reporting purchasable");
}

/// For `env_with_active_config`.
/// Buys one rank for a currency of tree 790 as a player does: a choice node gets its first entry.
#[cfg(not(feature = "client-wowforever"))]
const BUY_HELPERS: &str = r#"
    A_Admin.ResetTalents()
    local config = ACTIVE_CONFIG
    local function spentOf(id)
        for _, currency in ipairs(C_Traits.GetTreeCurrencyInfo(config, 790, false)) do
            if currency.traitCurrencyID == id then return currency.spent end
        end
    end
    local function buy(currency)
        for _, node in ipairs(C_Traits.GetTreeNodes(790)) do
            local cost, info = C_Traits.GetNodeCost(config, node)[1], C_Traits.GetNodeInfo(config, node)
            if cost and cost.ID == currency and info.canPurchaseRank then
                if info.type == Enum.TraitNodeType.Selection then
                    return C_Traits.SetSelection(config, node, info.entryIDs[1])
                end
                return C_Traits.PurchaseRank(config, node)
            end
        end
    end
    local function buyUntil(currency, points)
        while spentOf(currency) < points do assert(buy(currency), "points: " .. spentOf(currency)) end
    end
"#;

// Clean room answer 464: the rank limits of choice and tiered nodes. No class tree of Forever
// has such a node.
#[cfg(not(feature = "client-wowforever"))]
const RANK_HELPERS: &str = r#"
    local function info(node) return C_Traits.GetNodeInfo(config, node) end
    local function spent()
        local sum = 0
        for _, currency in ipairs(C_Traits.GetTreeCurrencyInfo(config, 790, false)) do
            sum = sum + currency.spent
        end
        return sum
    end
    local function expect(label, node, ranks, max, entry)
        local now = info(node)
        assertEquals(ranks, now.ranksPurchased, label)
        assertEquals(max, now.totalMaxRanks, label)
        assertEquals(entry, now.activeEntry and now.activeEntry.entryID, label)
    end
"#;

#[cfg(not(feature = "client-wowforever"))]
fn assert_rank_script(script: &str) {
    let equals = r#"local function assertEquals(want, got, label)
        assert(want == got, label .. ": want " .. tostring(want) .. ", got " .. tostring(got))
    end"#;
    env_with_active_config()
        .exec(&format!(
            "{equals}\n{BUY_HELPERS}\n{RANK_HELPERS}\n{script}"
        ))
        .unwrap();
}

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn a_choice_node_gets_one_rank_of_one_entry() {
    assert_rank_script(
        r#"
        local node, first, second = 81469, 102431, 102430
        assert(C_Traits.PurchaseRank(config, 81502), "prerequisite")
        local before = spent()

        expect("no choice", node, 0, 1, nil)
        assertEquals(1, info(node).maxRanks, "maxRanks without a choice")
        assertEquals(false, C_Traits.PurchaseRank(config, node), "nothing to buy")
        assertEquals(before, spent(), "currency without a choice")

        assertEquals(true, C_Traits.SetSelection(config, node, first), "choose")
        expect("chosen", node, 1, 1, first)
        assertEquals(before + 1, spent(), "currency of the choice")
        assertEquals(false, info(node).canPurchaseRank, "full node")
        assertEquals(false, C_Traits.CanPurchaseRank(config, node, first), "chosen entry")
        assertEquals(false, C_Traits.CanPurchaseRank(config, node, second), "other entry")
        assertEquals(false, C_Traits.PurchaseRank(config, node), "second rank")
        assertEquals(false, C_Traits.SetSelection(config, node, first), "same entry")
        expect("unchanged", node, 1, 1, first)

        assertEquals(true, C_Traits.SetSelection(config, node, second), "other entry")
        expect("changed", node, 1, 1, second)
        assertEquals(before + 1, spent(), "currency after the change")

        assertEquals(true, C_Traits.SetSelection(config, node, nil), "clear")
        expect("cleared", node, 0, 1, nil)
        assertEquals(before, spent(), "currency after the refund")
        "#,
    );
}

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn a_choice_without_its_prerequisite_buys_nothing() {
    assert_rank_script(
        r#"
        local before = spent()
        assertEquals(false, C_Traits.SetSelection(config, 81469, 102431), "locked node")
        expect("locked", 81469, 0, 1, nil)
        assertEquals(before, spent(), "currency")
        "#,
    );
}

/// Clean room answer 467, part 1: `RefundRank` of a class talent takes the talents that need it;
/// `RefundAllRanks` refuses.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_refund_never_leaves_a_talent_without_its_prerequisite() {
    assert_rank_script(
        r#"
        local start, node, entry = 81502, 81469, 102431
        local before = spent()
        assertEquals(true, C_Traits.RefundRank(config, start), "class talent without a rank")
        assertEquals(true, C_Traits.RefundAllRanks(config, start), "no rank to refund")
        assertEquals(before, spent(), "no change")

        assert(C_Traits.PurchaseRank(config, start), "prerequisite")
        assert(C_Traits.SetSelection(config, node, entry), "dependent")
        assertEquals(before + 2, spent(), "two purchases")
        assertEquals(false, C_Traits.RefundAllRanks(config, start), "a dependent is in the way")
        assertEquals(before + 2, spent(), "refused")

        assertEquals(true, C_Traits.RefundRank(config, start), "with the dependent")
        assertEquals(0, info(start).ranksPurchased, "prerequisite")
        expect("dependent", node, 0, 1, nil)
        assertEquals(before, spent(), "both are refunded")
        "#,
    );
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_refund_takes_one_rank() {
    assert_rank_script(
        r#"
        buyUntil(2801, 8) -- the first talents with two ranks are in the second tier
        for _, node in ipairs(C_Traits.GetTreeNodes(790)) do
            local now = info(node)
            if now.canPurchaseRank and now.maxRanks > 1 and now.ranksPurchased == 0 then
                assert(C_Traits.TryPurchaseAllRanks(config, node))
                assertEquals(true, C_Traits.RefundRank(config, node), "refund")
                assertEquals(now.maxRanks - 1, info(node).ranksPurchased, "ranks of " .. node)
                return
            end
        end
        error("no talent with two ranks")
        "#,
    );
}

/// A hero talent has no cascade.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_hero_talent_without_a_rank_has_nothing_to_refund() {
    assert_rank_script(
        r#"
        A_Admin.SetTalentRank(95234, 0)
        assertEquals(false, C_Traits.RefundRank(config, 95234), "hero talent")
        "#,
    );
}

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn a_change_of_the_choice_keeps_the_number_of_ranks() {
    assert_rank_script(
        r#"
        local start, node, first, second = 107322, 107317, 132254, 132253
        A_Admin.SetTalentRank(start, info(start).totalMaxRanks)
        assertEquals(true, C_Traits.SetSelection(config, node, first), "choose")
        assertEquals(true, C_Traits.PurchaseRank(config, node), "second rank")
        expect("two ranks", node, 2, 5, first)
        assertEquals(true, C_Traits.SetSelection(config, node, second), "change")
        expect("changed", node, 2, 5, second)
        assertEquals(true, C_Traits.TryPurchaseAllRanks(config, node), "all ranks")
        expect("full", node, 5, 5, second)
        "#,
    );
}

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn a_tiered_node_has_the_ranks_of_all_its_entries() {
    assert_rank_script(
        r#"
        A_Admin.SetPlayerLevel(90)
        buyUntil(2800, 20)
        local node, entries = 110418, {137022, 137021, 137021, 137020}
        assertEquals(4, info(node).totalMaxRanks, "sum of the entries")
        local before = spent()
        for rank, entry in ipairs(entries) do
            assertEquals(true, C_Traits.CanPurchaseRank(config, node, entry), "entry " .. rank)
            assertEquals(true, C_Traits.PurchaseRank(config, node), "rank " .. rank)
        end
        assertEquals(before + 4, spent(), "currency")
        assertEquals(false, C_Traits.PurchaseRank(config, node), "fifth rank")
        assertEquals(4, info(node).ranksPurchased, "ranks")
        "#,
    );
}

/// Clean room answer 466: the highest met `RanksAllowed` value of 1, 3 and 4 limits the node.
/// Condition 49372 makes it available from level 81.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn the_level_limits_the_ranks_of_a_tiered_node() {
    let env = env_with_active_config();
    env.exec(&format!("{BUY_HELPERS}{}", "buyUntil(2800, 20)"))
        .unwrap();
    for (level, max, ranks) in [
        (80, 4, 0),
        (81, 1, 1),
        (83, 1, 1),
        (84, 3, 3),
        (89, 3, 3),
        (90, 4, 4),
    ] {
        env.state().borrow_mut().player.level = level;
        env.exec(&format!(
            r#"
            local config, node = C_ClassTalents.GetActiveConfigID(), 110418
            local info = C_Traits.GetNodeInfo(config, node)
            assert(info.maxRanks == {max}, "level {level}: maxRanks " .. info.maxRanks)
            assert(info.totalMaxRanks == 4, "level {level}: totalMaxRanks " .. info.totalMaxRanks)
            assert(C_Traits.TryPurchaseAllRanks(config, node))
            local bought = C_Traits.GetNodeInfo(config, node).ranksPurchased
            assert(bought == {ranks}, "level {level}: bought " .. bought)
            local limit = C_Traits.GetConditionInfo(config, 49370)
            assert(limit.isMet == ({level} >= 84), "level {level}: condition for level 84")
            C_Traits.RefundAllRanks(config, node)
            "#
        ))
        .unwrap();
    }
}

/// Clean room answer 466: conditions 20149 and 20159 grant a rank of node 81597 to two
/// specializations, condition 20156 grants one of node 81510 to the third.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_specialization_grants_ranks_without_a_purchase() {
    env()
        .exec(
            r#"
            local config, granted = C_ClassTalents.GetActiveConfigID(), 0
            local function isMet(condition)
                return C_Traits.GetConditionInfo(config, condition).isMet
            end
            for node, met in pairs({
                [81597] = isMet(20149) or isMet(20159),
                [81510] = isMet(20156),
            }) do
                C_Traits.RefundRank(config, node)
                local info = C_Traits.GetNodeInfo(config, node)
                local rank = met and 1 or 0
                assert(info.ranksPurchased == 0 and info.ranksIncreased == 0)
                assert(info.activeRank == rank and info.currentRank == rank, "ranks of " .. node)
                assert(#info.entryIDsWithCommittedRanks == rank, "entries of " .. node)
                assert(info.canRefundRank, "native reads no rank here")
                if met then
                    granted = granted + 1
                    assert(info.activeEntry.rank == 1 and not info.canPurchaseRank)
                    assert(not C_Traits.PurchaseRank(config, node))
                end
            end
            assert(granted == 1, "granted nodes: " .. granted)
            "#,
        )
        .unwrap();
}

/// The rows 20152 and 48134 of tree 790 open the two nodes with 8 and 20 points in the class half.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_tier_opens_with_the_points_spent_in_its_group() {
    let env = env_with_active_config();
    env.exec(&format!(
        "{BUY_HELPERS}{}",
        r#"
        local function check(node, amount)
            local info = C_Traits.GetNodeInfo(config, node)
            assert(info.isVisible, node .. " is not visible")
            assert(info.isAvailable == (spentOf(2800) >= amount), node .. " at " .. spentOf(2800))
            assert(info.isAvailable or not info.canPurchaseRank, "purchase of " .. node)
        end
        assert(spentOf(2800) < 8, "points at the start: " .. spentOf(2800))
        repeat
            check(81470, 8)
            check(81471, 20)
        until spentOf(2800) >= 21 or not buy(2800)
        assert(spentOf(2800) >= 21, "points at the end: " .. spentOf(2800))
        "#
    ))
    .unwrap();
}

/// A window keeps the node records until `TRAIT_NODE_CHANGED`. The tier with 8 points opens with
/// purchases; refunds above it close it again and take the talent behind it.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn the_talents_behind_a_tier_are_reported_when_it_opens_and_closes() {
    let env = env_with_active_config();
    env.exec(&format!(
        "{BUY_HELPERS}{}",
        r#"
        local saved, changed = {}, {}
        local function read(node) return C_Traits.GetNodeInfo(config, node) end
        for _, node in ipairs(C_Traits.GetTreeNodes(790)) do
            local cost = C_Traits.GetNodeCost(config, node)[1]
            if cost and cost.ID == 2800 and read(node).isVisible then saved[node] = read(node) end
        end
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("TRAIT_NODE_CHANGED")
        listener:SetScript("OnEvent", function(_, _, node) changed[node] = true end)
        local function check(label)
            for node, old in pairs(saved) do
                if changed[node] then old = read(node); saved[node] = old end
                assert(old.isAvailable == read(node).isAvailable,
                    label .. " at " .. spentOf(2800) .. ": no event for node " .. node)
            end
            changed = {}
        end

        local below, behind = {}, nil
        for node, old in pairs(saved) do below[node] = old.isAvailable end
        assert(spentOf(2800) < 8, "points at the start: " .. spentOf(2800))
        while not behind do
            assert(buy(2800), "points: " .. spentOf(2800))
            check("purchase")
            for node in pairs(saved) do
                if not below[node] and read(node).ranksPurchased > 0 then behind = node end
            end
        end

        local function supportsAnother(node)
            for _, edge in ipairs(read(node).visibleEdges) do
                if saved[edge.targetNode] and read(edge.targetNode).ranksPurchased > 0 then return true end
            end
        end
        local function refundOne()
            for node in pairs(saved) do
                if node ~= behind and read(node).ranksPurchased > 0 and not supportsAnother(node) then
                    return C_Traits.RefundRank(config, node)
                end
            end
        end
        while read(behind).ranksPurchased > 0 do
            assert(refundOne(), "refund at " .. spentOf(2800))
            check("refund")
        end
        assert(spentOf(2800) < 8, "points at the end: " .. spentOf(2800))
        assert(read(behind).meetsEdgeRequirements and not read(behind).isAvailable, "the tier took the talent")
        "#
    ))
    .unwrap();
}

/// Clean room answer 502: the four tiers of tree 790 with the first visible node of each group,
/// for Holy, Protection and Retribution. A gate stays in the list after it is met.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_tree_lists_its_gates_and_the_points_that_are_missing() {
    let env = env_with_active_config();
    env.exec(&format!(
        "{BUY_HELPERS}{}",
        r#"
        local function gates(config)
            local list = {}
            for _, gate in ipairs(C_Traits.GetTreeInfo(config, 790).gates) do
                table.insert(list, gate.topLeftNodeID .. ":" .. gate.conditionID)
            end
            return table.concat(list, " ")
        end
        for spec, want in pairs({
            [65] = "81630:20155 81571:20152 103852:20153 81554:48134",
            [66] = "81630:20155 81486:20152 103850:20153 81493:48134",
            [70] = "81630:20155 81542:20152 93008:20153 93164:48134",
        }) do
            local got = gates(100000 + spec)
            assert(got == want, spec .. ": " .. got)
        end

        local before = gates(config)
        local function missing(condition)
            return C_Traits.GetConditionInfo(config, condition).spentAmountRequired
        end
        local start = missing(48134)
        for bought = 1, 10 do
            assert(buy(2800), "purchase " .. bought)
            assert(missing(48134) == start - bought, "tier of 20 after " .. bought)
            local small = math.max(start - 12 - bought, 0)
            assert(missing(20152) == small, "tier of 8 after " .. bought)
            assert(C_Traits.GetConditionInfo(config, 20152).isMet == (small == 0))
        end
        assert(gates(config) == before, "a met gate stays")
        assert(C_Traits.GetConditionInfo(config, 49376).spentAmountRequired == nil)
        assert(C_Traits.GetConditionInfo(config, 20152).ranksGranted == nil)
        "#
    ))
    .unwrap();
}

/// The first talent of a hero tree is free at level 71.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn level_71_grants_the_first_hero_talent() {
    let env = env();
    for (level, rank) in [(70, 0), (71, 1)] {
        let mut state = env.state().borrow_mut();
        state.player.level = level;
        state.talents.set_node_rank(95234, 0);
        drop(state);
        let ranks: String = env
            .eval(
                r#"
                local info = C_Traits.GetNodeInfo(C_ClassTalents.GetActiveConfigID(), 95234)
                return info.ranksPurchased .. "," .. info.activeRank .. "," .. tostring(info.canRefundRank)
                "#,
            )
            .unwrap();
        assert_eq!(ranks, format!("0,{rank},false"), "level {level}");
    }
}

/// Node 99838 selects the hero tree of a Protection Paladin.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn the_hero_tree_selection_is_hidden_below_level_71() {
    let env = env();
    for (level, expected) in [(70, "false,false"), (71, "true,true")] {
        env.state().borrow_mut().player.level = level;
        let shown: String = env
            .eval(
                r#"
                local info = C_Traits.GetNodeInfo(C_ClassTalents.GetActiveConfigID(), 99838)
                local heroTree = C_ClassTalents.GetActiveHeroTalentSpec()
                return tostring(info.isVisible) .. "," .. tostring(heroTree ~= nil)
                "#,
            )
            .unwrap();
        assert_eq!(shown, expected, "level {level}");
    }
    let viewed: String = env
        .eval(
            r#"
            local config, seen = Constants.TraitConsts.VIEW_TRAIT_CONFIG_ID, {}
            for _, level in ipairs({ 70, 80 }) do
                C_ClassTalents.InitializeViewLoadout(66, level)
                seen[#seen + 1] = tostring(C_Traits.GetNodeInfo(config, 99838).isVisible)
            end
            return table.concat(seen, ",")
            "#,
        )
        .unwrap();
    assert_eq!(viewed, "false,true");
}

/// Node 110417 has entries of 1, 2 and 1 ranks.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn the_committed_entries_of_a_tiered_node_are_the_entries_with_ranks() {
    let env = env();
    env.state().borrow_mut().player.level = 90;
    for (ranks, entries) in [
        (0, ""),
        (1, "137019"),
        (2, "137019,137018"),
        (4, "137019,137018,137017"),
    ] {
        env.state()
            .borrow_mut()
            .talents
            .set_node_rank(110417, ranks);
        let committed: String = env
            .eval(
                r#"
                local info = C_Traits.GetNodeInfo(C_ClassTalents.GetActiveConfigID(), 110417)
                return table.concat(info.entryIDsWithCommittedRanks, ",")
                "#,
            )
            .unwrap();
        assert_eq!(committed, entries, "{ranks} ranks");
    }
}

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn try_purchase_all_ranks_takes_the_first_entry() {
    assert_rank_script(
        r#"
        local node, first = 81469, 102431
        assertEquals(true, C_Traits.TryPurchaseAllRanks(config, 81502), "single node")
        assertEquals(1, info(81502).ranksPurchased, "single rank")
        for _ = 1, 2 do
            assertEquals(true, C_Traits.TryPurchaseAllRanks(config, node), "choice node")
            expect("first entry", node, 1, 1, first)
        end
        assertEquals(false, C_Traits.TryPurchaseAllRanks(config, 99838), "hero talent choice")
        assertEquals(false, C_Traits.TryPurchaseAllRanks(config, 1), "missing node")
        assertEquals(false, C_Traits.TryPurchaseAllRanks(987654, node), "missing config")
        "#,
    );
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn the_starter_build_gives_only_steps_that_can_be_bought() {
    let env = env();
    env.exec(
        r#"
        local config = C_ClassTalents.GetActiveConfigID()
        local inTree = {}
        for _, node in ipairs(C_Traits.GetTreeNodes(790)) do inTree[node] = true end
        for _, currency in ipairs(C_Traits.GetTreeCurrencyInfo(config, 790, false)) do
            C_Traits.ResetTreeByCurrency(config, 790, currency.traitCurrencyID)
        end
        local steps, choices = 0, 0
        local node, entry = C_ClassTalents.GetNextStarterBuildPurchase()
        while node do
            steps = steps + 1
            assert(steps <= 68, "the build does not end")
            assert(inTree[node], node .. " is in another tree")
            local info = C_Traits.GetNodeInfo(config, node)
            if info.type == Enum.TraitNodeType.Selection then
                choices = choices + 1
                -- The table names no entry for some choices.
                if entry == 0 then entry = info.entryIDs[1] end
                assert(C_Traits.SetSelection(config, node, entry), "choice " .. node)
            else
                assert(C_Traits.PurchaseRank(config, node), "rank " .. node)
            end
            node, entry = C_ClassTalents.GetNextStarterBuildPurchase()
        end
        assert(choices > 0, "no choice node")
        assert(not C_ClassTalents.HasUnspentTalentPoints(), steps .. " steps leave points")
        "#,
    )
    .unwrap();
}

#[test]
fn test_staged_changes_expose_purchases_and_costs() {
    let env = env_with_active_config();
    let (purchase_node, cost_id, cost_amount): (i32, i32, i32) = env
        .eval(
            r#"
            local configID = ACTIVE_CONFIG
            local treeID = C_Traits.GetConfigInfo(configID).treeIDs[1]

            local purchaseNodeID = nil
            for _, nodeID in ipairs(C_Traits.GetTreeNodes(treeID)) do
                local nodeInfo = C_Traits.GetNodeInfo(configID, nodeID)
                if nodeInfo and nodeInfo.canPurchaseRank and nodeInfo.entryIDs and #nodeInfo.entryIDs == 1 then
                    purchaseNodeID = nodeID
                    break
                end
            end

            assert(purchaseNodeID, "expected a staged purchase candidate")
            assert(C_Traits.PurchaseRank(configID, purchaseNodeID))
            assert(C_Traits.ConfigHasStagedChanges(configID), "staged purchases should become visible")

            local purchases = C_Traits.GetStagedChanges(configID)
            assert(purchases and tContains(purchases, purchaseNodeID), "purchase node should be listed")

            local costs = C_Traits.GetStagedChangesCost(configID)
            assert(costs and costs[1] and costs[1].ID and costs[1].amount, "staged purchase costs should include trait currency rows")

            return purchaseNodeID, costs[1].ID, costs[1].amount
            "#,
        )
        .unwrap();

    assert!(purchase_node > 0);
    assert!(cost_id > 0, "expected a staged trait currency cost id");
    assert!(
        cost_amount > 0,
        "expected staged purchase costs to consume talent currency"
    );
}

#[test]
fn test_staged_changes_expose_refunds() {
    let env = env_with_active_config();
    if FOREVER {
        let mut state = env.state().borrow_mut();
        let talents = &mut state.talents;
        let config = talents.active_config_id;
        talents.set_node_rank(PALADIN_NODE_ID as u32, 1);
        let saved = talents.config_states[&config].clone();
        talents.committed_config_states.insert(config, saved);
    }
    let refund_node: i32 = env
        .eval(
            r#"
            local configID = ACTIVE_CONFIG
            local treeID = C_Traits.GetConfigInfo(configID).treeIDs[1]

            for _, nodeID in ipairs(C_Traits.GetTreeNodes(treeID)) do
                local nodeInfo = C_Traits.GetNodeInfo(configID, nodeID)
                if nodeInfo and nodeInfo.canRefundRank and nodeInfo.ranksPurchased > 0 then
                    assert(C_Traits.RefundRank(configID, nodeID))
                    assert(C_Traits.ConfigHasStagedChanges(configID), "staged refunds should become visible")

                    local _, refunds = C_Traits.GetStagedChanges(configID)
                    assert(refunds and tContains(refunds, nodeID), "refund node should be listed")
                    return nodeID
                end
            end

            error("expected a staged refund candidate")
            "#,
        )
        .unwrap();

    assert!(refund_node > 0);
}

// Camelot class trees have no selection nodes; its only multi-entry
// node 110298 belongs to the Legacy adventure tree, not a combat loadout.
#[cfg(not(feature = "client-wowforever"))]
#[test]
fn test_staged_changes_expose_selection_swaps() {
    let env = env_with_active_config();
    crate::common::learn_hero_talents(&env);
    let swap_node: i32 = env
        .eval(
            r#"
            local configID = ACTIVE_CONFIG
            local treeID = C_Traits.GetConfigInfo(configID).treeIDs[1]

            for _, nodeID in ipairs(C_Traits.GetTreeNodes(treeID)) do
                local nodeInfo = C_Traits.GetNodeInfo(configID, nodeID)
                if nodeInfo and nodeInfo.ranksPurchased and nodeInfo.ranksPurchased > 0 and nodeInfo.entryIDs and #nodeInfo.entryIDs > 1 and nodeInfo.activeEntry and nodeInfo.activeEntry.entryID then
                    for _, entryID in ipairs(nodeInfo.entryIDs) do
                        if entryID ~= nodeInfo.activeEntry.entryID then
                            assert(C_Traits.SetSelection(configID, nodeID, entryID))
                            assert(C_Traits.ConfigHasStagedChanges(configID), "staged selection swaps should become visible")

                            local _, _, swaps = C_Traits.GetStagedChanges(configID)
                            assert(swaps and tContains(swaps, nodeID), "selection swap node should be listed")
                            return nodeID
                        end
                    end
                end
            end

            error("expected a staged selection swap candidate")
            "#,
        )
        .unwrap();

    assert!(swap_node > 0);
}

// ============================================================================
// C_SpecializationInfo.SetSpecialization — cast-based flow
// ============================================================================

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn c_spec_set_specialization_starts_cast_and_defers_active_index() {
    let env = env();
    env.state().borrow_mut().player.active_spec_index = 1;

    let ok: bool = env
        .eval("return C_SpecializationInfo.SetSpecialization(2)")
        .unwrap();
    assert!(ok, "SetSpecialization should return true");

    let state = env.state().borrow();
    assert_eq!(
        state.player.pending_spec_change,
        Some(2),
        "pending_spec_change should be queued"
    );
    assert_eq!(
        state.player.active_spec_index, 1,
        "active_spec_index must NOT change until cast completes \
         (otherwise the UI's grey overlay never clears)"
    );
    assert!(
        state.casting.is_some(),
        "a cast must be in flight so the UI's PLAYER_SPECIALIZATION_CHANGED \
         dismissal path runs"
    );
}

#[test]
fn c_spec_set_specialization_same_spec_is_noop() {
    let env = env();
    let index = if FOREVER { 1 } else { 2 };
    env.state().borrow_mut().player.active_spec_index = index;

    let ok: bool = env
        .eval(&format!(
            "return C_SpecializationInfo.SetSpecialization({index})"
        ))
        .unwrap();
    assert!(ok);

    let state = env.state().borrow();
    assert_eq!(state.player.pending_spec_change, None);
    assert!(state.casting.is_none());
}

#[cfg(feature = "client-wowforever")]
#[test]
fn camelot_rejects_secondary_specialization_without_starting_cast() {
    let env = env();
    for class in [2, 8] {
        env.exec(&format!("A_Admin.SetPlayerClass({class})"))
            .unwrap();
        let ok: bool = env
            .eval("return C_SpecializationInfo.SetSpecialization(2)")
            .unwrap();
        assert!(!ok);
        let state = env.state().borrow();
        assert_eq!(state.player.active_spec_index, 1);
        assert_eq!(state.player.pending_spec_change, None);
        assert!(state.casting.is_none());
    }
}
