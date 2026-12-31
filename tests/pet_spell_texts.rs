//! The text of a pet spell on the pet bar: the words of the client and the spell power of the pet.

use crate::common::env_with_shared_xml;
use wow_ui_sim::lua_api::WowLuaEnv;

/// The text of Firebolt on the pet bar.
fn firebolt(env: &WowLuaEnv) -> String {
    env.eval(
        r#"
        local tooltip = PetTextTooltip
            or CreateFrame('GameTooltip', 'PetTextTooltip', UIParent, 'GameTooltipTemplate')
        tooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        tooltip:SetPetAction(1)
        local text
        for index = 1, tooltip:NumLines() do
            local line = _G['PetTextTooltipTextLeft' .. index]:GetText() or ''
            if line:find('damage to a target') then text = line:match('^Deals [^.]+%.') end
        end
        return text or 'no text'
        "#,
    )
    .unwrap()
}

#[test]
fn firebolt_shows_the_spell_power_of_the_pet() {
    let env = env_with_shared_xml();
    env.exec(
        r#"
        A_Admin.SetPet({ icon = 'icon', name = 'Imp', level = 20, healthMax = 100 })
        A_Admin.SetPetSpells('[{"spellId": 3110, "name": "Firebolt", "icon": 135809}]')
        A_Admin.SetPetActionSlot(1, 'Firebolt', 'icon', 3110)
        "#,
    )
    .unwrap();
    let with_power = |power| {
        env.state().borrow_mut().pet.spell_bonus_damage = Some(power);
        firebolt(&env)
    };
    let (weak, strong) = (with_power(0.0), with_power(1000.0));
    assert!(weak.starts_with("Deals "), "{weak}");
    if cfg!(feature = "retail-12-1-5") {
        assert_eq!(weak, "Deals 0 Fire damage to a target.");
        assert_eq!(strong, "Deals 400 Fire damage to a target.");
    } else {
        assert_eq!(
            weak != strong,
            cfg!(feature = "client-wowforever"),
            "{weak} {strong}"
        );
    }
}
