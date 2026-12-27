//! Integration tests for Blizzard_ZoneAbility and the C_ZoneAbility stub.
//!
//! Only Retail, PTR and Forever ship Blizzard_ZoneAbility.
#![cfg(modern_retail_api)]

use crate::common::panel_fixtures::started_panel_env as setup_env;

/// Skyward Ascent. Forever has no such spell, so Lay on Hands fills the row there. The stock
/// frame hides a spell that is on an active action bar, as Divine Shield is by default.
const ZONE_SPELL_ID: i64 = if cfg!(feature = "client-wowforever") {
    633
} else {
    372610
};

const SEEDED_ZONE_ABILITY_LUA: &str = r#"
                debug.getregistry().__wow_C_ZoneAbility_state.activeAbilities = {
                    {
                        zoneAbilityID = 1,
                        uiPriority = 1,
                        spellID = {ZONE_SPELL_ID},
                        textureKit = nil,
                        tutorialText = "Skyward Ascent",
                    },
                }

                ZoneAbilityFrame:UpdateDisplayedZoneAbilities()

                local buttonCount = 0
                local spellID = 0
                local iconTexture
                for button in ZoneAbilityFrame.SpellButtonContainer:EnumerateActive() do
                    buttonCount = buttonCount + 1
                    spellID = button:GetSpellID() or 0
                    iconTexture = button.Icon:GetTexture()
                end

                return ZoneAbilityFrame:IsShown() == true,
                    ExtraAbilityContainer:IsShown() == true,
                    buttonCount,
                    spellID,
                    iconTexture ~= nil and iconTexture ~= ""
                "#;

#[test]
fn zone_ability_frame_displays_seeded_active_ability() {
    test_timeout! {
        let env = setup_env();
        let (frame_shown, container_shown, button_count, spell_id, icon_present): (
            bool,
            bool,
            i64,
            i64,
            bool,
        ) = env
            .eval(&SEEDED_ZONE_ABILITY_LUA.replace("{ZONE_SPELL_ID}", &ZONE_SPELL_ID.to_string()))
            .unwrap();

        assert!(frame_shown, "ZoneAbilityFrame should show for an active ability");
        assert!(
            container_shown,
            "ExtraAbilityContainer should show when a zone ability is active"
        );
        assert_eq!(button_count, 1, "exactly one zone ability button should be active");
        assert_eq!(spell_id, ZONE_SPELL_ID, "zone ability button should keep the seeded spell ID");
        assert!(
            icon_present,
            "zone ability button should resolve a visible icon texture"
        );
    }
}
