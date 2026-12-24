use super::{open_env, run};

#[test]
fn a_pet_bar_button_and_a_totem_button_show_their_tooltips() {
    let env = open_env();
    run(
        &env,
        r#"
        SetCVar('UberTooltips', '1')
        A_Admin.SetPet({ icon = 'Interface/Icons/Ability_Hunter_Pet_Wolf', name = 'Rex',
            level = 12, health = 300, healthMax = 400 })
        GameTooltip:Hide()
        PetActionButton1:GetScript('OnEnter')(PetActionButton1)
        -- PetActionBarFrame.lua:329 adds the key.
        local key = GetBindingText(GetBindingKey('BONUSACTIONBUTTON1'), 'KEY_')
        assert(GameTooltipTextLeft1:GetText()
            == PET_ACTION_ATTACK .. NORMAL_FONT_COLOR_CODE .. ' (' .. key .. ')' .. FONT_COLOR_CODE_CLOSE)
        assert(GameTooltip:SetPetAction(5) == false)

        A_Admin.SetManualClock(100)
        A_Admin.SetTotem(1, { name = 'Searing Totem', startTime = 100, duration = 60,
            icon = 135825, modRate = 1, spellID = 3599, cannotDismiss = false })
        GameTooltip:Hide()
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        GameTooltip:SetTotem(1)
        assert(GameTooltipTextLeft1:GetText() == 'Searing Totem')
        assert(GameTooltipTextLeft2:GetText() == format(SPELL_TIME_REMAINING_SEC, 60))
        "#,
    );
}

#[test]
fn the_possess_bar_shows_the_supplied_spell_and_its_tooltip() {
    let env = open_env();
    run(
        &env,
        r#"
        SetCVar('UberTooltips', '1')
        assert(not PossessBarFrame:IsShown())
        A_Admin.SetPossessActionSlot(1, 'Interface/Icons/Spell_Fire_FlameBolt', 133, true)
        A_Admin.SetPossessActionSlot(2, 'Interface/Icons/Spell_Shadow_SacrificialShield', 133, true)
        A_Admin.SetPossessBarVisible(true)
        assert(PossessBarFrame:IsShown() and PossessButton1:IsShown())
        assert(select(2, GetPossessInfo(1)) == GetSpellInfo(133))

        GameTooltip:Hide()
        PossessButton1:GetScript('OnEnter')(PossessButton1)
        assert(GameTooltip:IsShown() and select(2, GameTooltip:GetSpell()) == 133)

        A_Admin.SetPossessBarVisible(false)
        assert(not PossessBarFrame:IsShown())
        "#,
    );
}
