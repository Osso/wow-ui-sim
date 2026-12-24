use super::{open_env, run};

/// The seeded paladin knows Sense Undead.
#[test]
fn the_tracking_button_follows_the_chosen_spell() {
    let env = open_env();
    run(
        &env,
        r#"
        function hover()
            GameTooltip:Hide()
            MiniMapTrackingButton:GetScript('OnEnter')(MiniMapTrackingButton)
            assert(GameTooltip:IsShown())
        end
        local none = [[Interface\Minimap\Tracking\None]]
        assert(GetNumTrackingTypes() == 1, GetNumTrackingTypes())
        local name, texture, active, category = GetTrackingInfo(1)
        assert(name == GetSpellInfo(5502) and active == false and category == 'spell')
        assert(texture:find([[^Interface\Icons\]]), texture)
        assert(GetTrackingTexture() == none)
        hover()
        assert(GameTooltip:NumLines() == 1, GameTooltip:NumLines())
        assert(GameTooltipTextLeft1:GetText() == MINIMAP_TRACKING_TOOLTIP_NONE)

        SetTracking(1)
        assert(select(3, GetTrackingInfo(1)) and GetTrackingTexture() == texture)
        assert(MiniMapTrackingIcon:GetTexture() == texture)

        -- The button shines for a new icon only.
        local shines = 0
        hooksecurefunc('MiniMapTrackingShineFadeIn', function() shines = shines + 1 end)
        SetTracking(1)
        MiniMapTracking_Update()
        assert(shines == 0, shines)
        SetTracking(nil)
        SetTracking(1)
        assert(shines == 2, shines)
        hover()
        assert(select(2, GameTooltip:GetSpell()) == 5502)

        SetTracking(2)
        assert(GetTrackingTexture() == texture)
        SetTracking(nil)
        assert(GetTrackingTexture() == none and not select(3, GetTrackingInfo(1)))
        "#,
    );
}
