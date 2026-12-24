//! Pet action, possession and totem tooltips of the original frames of Mists, Era and Anniversary.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;

/// `hover(widget)` runs the stock `OnEnter` on a hidden tooltip.
const HOVER: &str = r#"
    spellScripts = 0
    GameTooltip:HookScript('OnTooltipSetSpell', function() spellScripts = spellScripts + 1 end)
    function hover(widget)
        GameTooltip:Hide()
        widget:GetScript('OnEnter')(widget)
    end
"#;

fn run(env: &WowLuaEnv, script: &str) {
    env.exec(script).unwrap();
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

#[test]
fn a_pet_bar_button_shows_a_command_and_a_spell() {
    let env = classic_env();
    env.exec(HOVER).unwrap();
    run(
        &env,
        r#"
        SetCVar('UberTooltips', '1')
        A_Admin.SetPet({ icon = 'Interface/Icons/Ability_Hunter_Pet_Wolf', name = 'Rex',
            level = 12, health = 300, healthMax = 400 })
        A_Admin.SetPetActionSlot(4, 'Fireball', 'Interface/Icons/Spell_Fire_FlameBolt', 133)

        hover(PetActionButton1)
        assert(GameTooltip:NumLines() == 2, GameTooltip:NumLines())
        assert(GameTooltipTextLeft1:GetText() == PET_ACTION_ATTACK)
        assert(GameTooltipTextLeft2:GetText() == PET_ACTION_ATTACK_TOOLTIP)
        -- A command returns false, so the button does not repeat the hover.
        assert(PetActionButton1.UpdateTooltip == nil and spellScripts == 0)

        hover(PetActionButton4)
        assert(GameTooltip:IsShown() and spellScripts == 1, spellScripts)
        assert(select(2, GameTooltip:GetSpell()) == 133)
        assert(PetActionButton4.UpdateTooltip == PetActionButton4.OnEnter)

        -- An empty or invalid slot returns false and keeps the content.
        local title = GameTooltipTextLeft1:GetText()
        assert(GameTooltip:SetPetAction(5) == false)
        assert(GameTooltip:SetPetAction(11) == false)
        assert(GameTooltip:SetPetAction(0) == false)
        assert(GameTooltipTextLeft1:GetText() == title and spellScripts == 1)
        "#,
    );
}

#[test]
fn the_possess_bar_shows_the_supplied_spell_and_its_tooltip() {
    let env = classic_env();
    env.exec(HOVER).unwrap();
    run(
        &env,
        r#"
        SetCVar('UberTooltips', '1')
        assert(not PossessActionBar:IsShown())
        assert(select('#', GetPossessInfo(1)) == 3 and select(3, GetPossessInfo(1)) == false)
        A_Admin.SetPossessActionSlot(1, 'Interface/Icons/Spell_Fire_FlameBolt', 133, true)
        A_Admin.SetPossessActionSlot(2, 'Interface/Icons/Spell_Shadow_SacrificialShield', 133, true)
        A_Admin.SetPossessBarVisible(true)
        assert(PossessActionBar:IsShown() and PossessButton1:IsShown())
        -- GetTexture returns the file ID, so compare with a texture of the same path.
        local expected = UIParent:CreateTexture()
        expected:SetTexture('Interface/Icons/Spell_Fire_FlameBolt')
        assert(expected:GetTexture() and PossessButton1.icon:GetTexture() == expected:GetTexture())
        assert(select(2, GetPossessInfo(1)) == 133)

        hover(PossessButton1)
        assert(GameTooltip:IsShown() and select(2, GameTooltip:GetSpell()) == 133)
        hover(PossessButton2)
        assert(GameTooltipTextLeft1:GetText() == CANCEL)

        A_Admin.SetPossessBarVisible(false)
        assert(not PossessActionBar:IsShown())
        "#,
    );
}

#[cfg(feature = "client-mists")]
#[test]
fn a_totem_button_shows_the_totem_and_its_remaining_time() {
    let env = classic_env();
    env.exec(HOVER).unwrap();
    run(
        &env,
        r#"
        A_Admin.SetManualClock(100)
        A_Admin.SetTotem(1, { name = 'Searing Totem', startTime = 100, duration = 60,
            icon = 135825, modRate = 1, spellID = 3599, cannotDismiss = false })
        local button = CreateFrame('Button', 'TotemProbe', UIParent, 'TotemButtonTemplate')
        button.slot = 1
        hover(button)
        assert(GameTooltip:IsShown() and GameTooltip:NumLines() == 2)
        assert(GameTooltipTextLeft1:GetText() == 'Searing Totem')
        assert(GameTooltipTextLeft2:GetText() == format(SPELL_TIME_REMAINING_SEC, 60))
        -- An empty or invalid slot returns nothing and keeps the content.
        assert(select('#', GameTooltip:SetTotem(2)) == 0)
        GameTooltip:SetTotem(6)
        assert(GameTooltipTextLeft1:GetText() == 'Searing Totem')
        "#,
    );
}
