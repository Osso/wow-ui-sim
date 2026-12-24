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
        assert(GameTooltipTextLeft1:GetText() == PET_ACTION_ATTACK)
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
