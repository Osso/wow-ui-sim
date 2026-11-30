#![cfg(feature = "client-wowforever")]

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;

#[test]
fn legacy_reward_fill_uses_the_track_extent() {
    with_blizzard_addon_startup_shape(&["Blizzard_LegacySystem"], &[], |env, _| {
        env.exec(LEGACY_FILL).unwrap();
    });
}

#[test]
fn focus_frame_responds_to_admin_selection_and_clear() {
    with_blizzard_addon_startup_shape(&["Blizzard_UnitFrame"], &[], |env, _| {
        env.exec(FOCUS_SELECTION).unwrap();
    });
}

const FOCUS_SELECTION: &str = r#"
    local label = FocusFrame.TargetFrameContent.TargetFrameContentMain.Name
    assert(not UnitExists('focus') and not FocusFrame:IsShown())
    for _, input in ipairs({{'Jaina', 20, 8, false}, {'Hogger', 11, 1, true}}) do
        A_Admin.SetFocus(unpack(input))
        assert(UnitExists('focus') and UnitName('focus') == input[1])
        assert(FocusFrame:IsVisible(), 'positive focus selection must show the original frame')
        assert(label:IsVisible() and label:GetText() == input[1])
        A_Admin.ClearFocus()
        assert(not UnitExists('focus') and not FocusFrame:IsShown())
    end
"#;

const LEGACY_FILL: &str = r#"
    local faction = Constants.LegacyConsts.LEGACY_REWARD_TRACK_FACTION_ID
    local page = LegacySystemFrame.RewardTrackPage
    for _, input in ipairs({{15, 12}, {25, 38}}) do
        A_Admin.SetMajorFactionRenown(faction, input[1], 90)
        LegacySystemFrame:SelectPage(1)
        ShowUIPanel(LegacySystemFrame)
        local bar = page.LegacyRewardProgressBar
        assert(bar:IsVisible() and bar:GetValue() == input[2])
        local minValue, maxValue = bar:GetMinMaxValues()
        assert(minValue == 0 and maxValue == 100)
        local _, _, barWidth, barHeight = bar:GetRect()
        local _, _, textureWidth, textureHeight = bar:GetStatusBarTexture():GetRect()
        assert(barWidth == 850 and barHeight > 0)
        assert(textureWidth == barWidth and textureHeight == barHeight,
            ('fill source %sx%s is smaller than track %sx%s'):format(textureWidth, textureHeight, barWidth, barHeight))
        HideUIPanel(LegacySystemFrame)
    end
"#;
