#[cfg(not(vanilla_client_api))]
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(not(vanilla_client_api))]
fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[cfg(not(vanilla_client_api))]
const TALENT_SPELL_PAIRS: &[(u32, u32)] = if cfg!(feature = "client-wowforever") {
    &[(134816, 5923), (134817, 1224553)]
} else {
    &[(122583, 467911)]
};

/// The Classic clients have no `C_TooltipInfo.GetTalent`.
#[cfg(modern_retail_api)]
#[test]
fn c_tooltip_info_talent_reuses_spell_tooltips() {
    let env = env();
    for &(definition, spell) in TALENT_SPELL_PAIRS {
        // R81 Q3: preserve description index 3 with explicit alternate helper text.
        env.state()
            .borrow_mut()
            .spell_tooltip_inputs
            .entry(spell)
            .or_default()
            .alternate_cast_text = Some("host alternate".into());
        let (talent_name, talent_desc, spell_name, spell_desc): (String, String, String, String) =
            env.eval(&format!(
                r#"
            local talentTip = C_TooltipInfo.GetTalent({definition})
            local spellTip = C_TooltipInfo.GetSpellByID({spell})
            return talentTip.lines[1].leftText,
                   talentTip.lines[3].leftText,
                   spellTip.lines[1].leftText,
                   spellTip.lines[3].leftText
            "#
            ))
            .unwrap();
        assert_eq!(talent_name, spell_name);
        assert_eq!(talent_desc, spell_desc);
    }
}

/// Era and Anniversary pass the talent ID of their own talent window.
#[cfg(not(vanilla_client_api))]
#[test]
fn game_tooltip_set_talent_populates_spell_lines() {
    let env = env();
    for &(definition, spell) in TALENT_SPELL_PAIRS {
        env.exec(&format!("GameTooltip:SetTalent({definition})"))
            .unwrap();
        let expected_name: String = env
            .eval(&format!(
                "return C_TooltipInfo.GetSpellByID({spell}).lines[1].leftText"
            ))
            .unwrap();
        let state = env.state().borrow();
        let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
        let tooltip = state
            .tooltips
            .get(&gt_id)
            .expect("tooltip data should exist");
        assert_eq!(tooltip.lines[0].left_text, expected_name);
    }
}

/// BLIZZARD: Blizzard_TalentUI/Classic/Blizzard_TalentUI.lua, PlayerTalentFrameTalent_OnEnter.
#[cfg(vanilla_client_api)]
#[test]
fn a_talent_button_of_the_stock_window_shows_its_talent() {
    test_timeout! {
        let env = crate::common::panel_fixtures::started_panel_env();
        env.exec(include_str!("tooltip_talent/vanilla_hover.lua")).unwrap();
    }
}
