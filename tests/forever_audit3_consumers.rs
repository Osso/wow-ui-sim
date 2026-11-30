#![cfg(feature = "client-wowforever")]

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;

#[test]
fn legacy_reward_fill_uses_the_track_extent() {
    with_blizzard_addon_startup_shape(&["Blizzard_LegacySystem"], &[], |env, _| {
        env.exec(LEGACY_FILL).unwrap();
    });
}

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
