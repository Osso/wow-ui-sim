#![cfg(feature = "client-wowforever")]

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;

#[test]
fn class_talents_show_camelot_class_backdrop_and_tree() {
    with_blizzard_addon_startup_shape(&["Blizzard_PlayerSpells"], &[], |env, _| {
        env.exec(CLASS_TALENTS).unwrap();
    });
}

const CLASS_TALENTS: &str = r#"
    for _, input in ipairs({{2,1486,1100,105320,'talent-background-paladin'}, {8,1482,1112,105762,'talent-background-mage'}}) do
        A_Admin.SetPlayerClass(input[1])
        PlayerSpellsUtil.ToggleClassTalentFrame()
        local panel = PlayerSpellsFrame.TalentsFrame
        assert(panel:IsVisible())
        assert(panel:GetSpecID() == input[2], 'wrong Camelot specialization')
        assert(panel:GetTalentTreeID() == input[3], 'wrong Camelot class tree')
        assert(panel.specBackgrounds[1]:GetAtlas() == input[5], 'wrong backdrop')
        local node = panel:GetTalentButtonByNodeID(input[4])
        assert(node and node:IsVisible(), 'missing Camelot class node')
        assert(not panel.HeroTalentsContainer:IsVisible(), 'no hero subtree exists in pinned Camelot catalog')
        assert(select('#', C_ClassTalents.GetHeroTalentSpecsForClassSpec(panel:GetConfigID(), input[2])) == 0)
        HideUIPanel(PlayerSpellsFrame)
    end
"#;
