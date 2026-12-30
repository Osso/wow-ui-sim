#[cfg(any(modern_retail_api, feature = "client-mists"))]
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(any(modern_retail_api, feature = "client-mists"))]
fn env() -> WowLuaEnv {
    crate::common::env_with_tooltip_data()
}

#[cfg(any(modern_retail_api, feature = "client-mists"))]
const TALENT_SPELL_PAIRS: &[(u32, u32)] = if cfg!(feature = "client-wowforever") {
    &[(134816, 5923), (134817, 1224553)]
} else if cfg!(feature = "client-mists") {
    // Repentance and Blinding Light, by the talent IDs of `C_SpecializationInfo.GetTalentInfo`.
    &[(17575, 20066), (17577, 115750)]
} else {
    &[(122583, 467911)]
};

/// The Classic clients have no `C_TooltipInfo.GetTalent`.
#[cfg(modern_retail_api)]
#[test]
fn c_tooltip_info_talent_reuses_spell_tooltips() {
    let env = env();
    for &(definition, spell) in TALENT_SPELL_PAIRS {
        let (talent_name, talent_desc, spell_name, spell_desc): (String, String, String, String) =
            env.eval(&format!(
                r#"
            local talentTip = C_TooltipInfo.GetTalent({definition})
            local spellTip = C_TooltipInfo.GetSpellByID({spell})
            return talentTip.lines[1].leftText,
                   talentTip.lines[#talentTip.lines].leftText,
                   spellTip.lines[1].leftText,
                   spellTip.lines[#spellTip.lines].leftText
            "#
            ))
            .unwrap();
        assert_eq!(talent_name, spell_name);
        assert_eq!(talent_desc, spell_desc);
    }
}

/// Era and Anniversary pass the talent ID of their own talent window, Wrath its tab and index.
#[cfg(any(modern_retail_api, feature = "client-mists"))]
#[test]
fn game_tooltip_set_talent_populates_spell_lines() {
    let env = env();
    env.publish_tooltip_getters_for_tests();
    for &(definition, spell) in TALENT_SPELL_PAIRS {
        env.exec(&format!(
            "GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE'); GameTooltip:SetTalent({definition})"
        ))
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

/// The name that the stock window of the client reads for a talent.
#[cfg(vanilla_client_api)]
const TALENT_NAME: &str = "local function talent_name(tab, index)
    local query = { specializationIndex = tab, talentIndex = index }
    return C_SpecializationInfo.GetTalentInfo(query).name
end";
#[cfg(feature = "client-wrath")]
const TALENT_NAME: &str = "local function talent_name(tab, index)
    return (GetTalentInfo(tab, index))
end";

/// BLIZZARD: Blizzard_TalentUI/Classic/Blizzard_TalentUI.lua, PlayerTalentFrameTalent_OnEnter.
#[cfg(any(vanilla_client_api, feature = "client-wrath"))]
#[test]
fn a_talent_button_of_the_stock_window_shows_its_talent() {
    test_timeout! {
        let env = crate::common::panel_fixtures::started_panel_env();
        env.exec(&format!("{TALENT_NAME}\n{}", include_str!("tooltip_talent/stock_hover.lua")))
            .unwrap();
    }
}
