#![cfg(feature = "client-wowforever")]

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;

#[test]
fn legacy_reward_cards_show_catalog_items_and_earned_states() {
    with_blizzard_addon_startup_shape(&["Blizzard_LegacySystem"], &[], |env, _| {
        env.exec(REWARD_CARDS).unwrap();
    });
}

const REWARD_CARDS: &str = r#"
    local faction = Constants.LegacyConsts.LEGACY_REWARD_TRACK_FACTION_ID
    local page = LegacySystemFrame.RewardTrackPage
    for _, level in ipairs({15, 25}) do
        A_Admin.SetMajorFactionRenown(faction, level, 90)
        LegacySystemFrame:SelectPage(1)
        ShowUIPanel(LegacySystemFrame)
        assert(page:IsVisible(), 'reward track page is visible')
        assert(page.Points:GetText() == tostring(level), 'renown points text')
        local cards = page.LegacyRewardProgressFrame:GetElements()
        assert(#cards == 4, 'expected four database reward milestones')
        assert(cards[1].Level:GetText() == '15' and cards[2].Level:GetText() == '25', 'visible reward card levels')
        assert(cards[1].Icon:GetTexture() == 135614 and cards[2].Icon:GetTexture() == 294471, 'visible reward item icons')
        assert(cards[1].EarnedCheckmark:IsShown(), 'first reward earned')
        assert(cards[2].EarnedCheckmark:IsShown() == (level == 25), 'second reward earned state')
        HideUIPanel(LegacySystemFrame)
    end
"#;
