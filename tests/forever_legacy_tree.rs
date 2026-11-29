#![cfg(feature = "client-wowforever")]

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;

#[test]
fn legacy_tree_selection_instantiates_database_nodes() {
    with_blizzard_addon_startup_shape(&["Blizzard_LegacySystem"], &[], |env, _| {
        env.exec(TREE_SELECTION).unwrap();
    });
}

const TREE_SELECTION: &str = r#"
    LegacySystemFrame:SelectPage(3)
    ShowUIPanel(LegacySystemFrame)
    local panel = LegacySystemFrame.TreePage.LegacyTreeTraitPanel
    assert(panel:IsVisible())
    assert(C_Traits.GetMaxAvailableTraitCurrency(4225, false) == 65)
    assert(C_Traits.GetMaxAvailableTraitCurrency(4225, true) == 16)
    local priorNode
    for _, input in ipairs({{1,1187,110284},{2,1188,110296},{3,1189,110309}}) do
        EventRegistry:TriggerEvent('Legacy.SelectTree', input[1])
        assert(panel:GetConfigID(), 'no config for tree '..input[2])
        assert(panel:GetTalentTreeID() == input[2])
        local button = panel:GetTalentButtonByNodeID(input[3])
        assert(button and button:IsVisible(), 'database node is not visible: '..input[3])
        if priorNode then assert(not panel:GetTalentButtonByNodeID(priorNode)) end
        priorNode = input[3]
        assert(panel.SpentPointsFrame.Text:GetText() == '0')
        assert(panel.treeCurrencyInfo[1].traitCurrencyID == 4225)
        A_Admin.SetTalentRank(input[3], 1)
        panel:UpdateTreeCurrencyInfo()
        assert(panel.SpentPointsFrame.Text:GetText() == '1')
    end
"#;
