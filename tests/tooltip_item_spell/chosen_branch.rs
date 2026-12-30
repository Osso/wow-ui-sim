//! Complete spell tooltips whose description has a condition (`docs/specs/tooltip-item-use-line.md`).

use wow_ui_sim::lua_api::WowLuaEnv;

/// The empty entry of the costs and the range (`docs/specs/spell-tooltip-cost.md`).
#[cfg(modern_retail_api)]
const NO_COST_AND_RANGE: &str = "|";

/// All rows of `C_TooltipInfo.GetSpellByID` as `left|right`.
fn rows(env: &WowLuaEnv, spell_id: u32) -> Vec<String> {
    env.publish_tooltip_getters_for_tests();
    let text: String = env
        .eval(&format!(
            r#"
            local rows = {{}}
            for index, line in ipairs(C_TooltipInfo.GetSpellByID({spell_id}).lines) do
                rows[index] = line.leftText .. "|" .. (line.rightText or "")
            end
            return table.concat(rows, "\1")
            "#
        ))
        .unwrap();
    text.split('\u{1}').map(str::to_owned).collect()
}

#[cfg(feature = "client-retail")]
#[test]
fn the_specialization_selects_the_barrier() {
    const MAGE: i32 = 8;
    let env = crate::common::env_with_tooltip_data();
    env.state().borrow_mut().player.class_index = MAGE;
    for (spec, barrier) in [(1, "Prismatic"), (2, "Blazing"), (3, "Ice")] {
        env.state().borrow_mut().player.active_spec_index = spec;
        let description = format!("Casting {barrier} Barrier removes all snare effects.|");
        let expected = [
            "Energized Barriers|",
            NO_COST_AND_RANGE,
            "Passive|",
            &description,
        ];
        assert_eq!(rows(&env, 386828), expected, "specialization {spec}");
    }
}

/// The text of spell 401678 on the item Wind Sculpted Stone. The upper case color code stays in the text.
#[cfg(feature = "client-retail")]
#[test]
fn an_item_shows_the_text_behind_an_empty_condition() {
    let env = crate::common::env_with_tooltip_data();
    let text: String = env
        .eval(
            r#"
            for _, line in ipairs(C_TooltipInfo.GetItemByID(204030).lines) do
                if line.leftText:find("rallies the wind", 1, true) then return line.leftText end
            end
            return "no line"
            "#,
        )
        .unwrap();
    let start = "Equip: |CFF20ff20Moving rallies the wind to your side, granting ";
    let amount = text
        .strip_prefix(start)
        .and_then(|rest| rest.strip_suffix(" Speed stacking up to 5 times."));
    assert!(
        amount.is_some_and(|amount| amount.parse::<u32>().is_ok()),
        "{text}"
    );
}

/// The item Blood Knight's Armor Kit, spell 1243979.
#[cfg(feature = "retail-12-1-5")]
const ENCHANT_ITEM: (u32, &str) = (
    244642,
    "Use: Apply a Blood Knight's Armor Kit to your leg armor, permanently increasing its Agility or Strength by 32. \
     Additionally, the item also gains 16 armor.",
);
/// The item Enchant Cloak - Lesser Protection, spell 13421.
#[cfg(feature = "client-wowforever")]
const ENCHANT_ITEM: (u32, &str) = (
    273483,
    "Use: Permanently enchant a cloak to increase armor by 20.",
);

#[cfg(modern_retail_api)]
#[test]
fn an_item_shows_the_amounts_of_its_enchant() {
    let (item, expected) = ENCHANT_ITEM;
    let env = crate::common::env_with_tooltip_data();
    let text: String = env
        .eval(&format!(
            r#"
            for _, line in ipairs(C_TooltipInfo.GetItemByID({item}).lines) do
                if line.leftText:find("Use:", 1, true) then return line.leftText end
            end
            return "no line"
            "#
        ))
        .unwrap();
    assert!(text.starts_with(expected), "{text}");
}

/// The text of spell 1315084 on its item: the stored maximum item level of the enchant.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn an_item_shows_the_item_level_limit_of_its_enchant() {
    let env = crate::common::env_with_tooltip_data();
    let text: String = env
        .eval(
            r#"
            local lines = {}
            for index, line in ipairs(C_TooltipInfo.GetItemByID(283998).lines) do
                lines[index] = line.leftText
            end
            return table.concat(lines, "\n")
            "#,
        )
        .unwrap();
    let limit = "Cannot be applied to items higher than level 344.";
    assert!(text.contains(limit), "{text}");
}

/// The spells 44582 (`$pri`), 9783 (`$ctrmax2067`) and 389405 (`${$ec2s1/-60000}`) on their items.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn an_item_shows_the_player_values_and_the_calculations_of_its_enchant() {
    let env = crate::common::env_with_tooltip_data();
    for (item, expected) in [
        (38973, " by 6. Cannot be applied"),
        (7969, "Must be level "),
        (
            199948,
            "Hearthstone by 3 minutes while in the Dragon Isles.",
        ),
    ] {
        let text: String = env
            .eval(&format!(
                r#"
                for _, line in ipairs(C_TooltipInfo.GetItemByID({item}).lines) do
                    if line.leftText:find("Use:", 1, true) then return line.leftText end
                end
                return "no line"
                "#
            ))
            .unwrap();
        assert!(text.contains(expected) && !text.contains('$'), "{text}");
    }
}

#[cfg(feature = "client-mists")]
#[test]
fn a_known_spell_selects_the_finishing_move() {
    const ENVENOM: u32 = 32645;
    let env = crate::common::env_with_tooltip_data();
    let expected = |finisher: &str| {
        let description = format!(
            "Your {finisher} refreshes your Slice and Dice duration to its 5 combo point maximum.|"
        );
        ["Cut to the Chase|".to_owned(), description]
    };
    assert_eq!(rows(&env, 51667), expected("Eviscerate"));
    env.state().borrow_mut().known_spells.insert(ENVENOM);
    assert_eq!(rows(&env, 51667), expected("Envenom"));
}

#[cfg(feature = "client-wowforever")]
#[test]
fn an_aura_and_a_known_spell_select_the_parts_of_tigers_fury() {
    const ENERGY_TALENT: u32 = 417046;
    let env = crate::common::env_with_tooltip_data();
    // The line has the color of the client text as a segment, without the code in the text.
    let form_color = || -> String {
        env.eval(
            r#"
            local segment = C_TooltipInfo.GetSpellByID(5217).lines[4].leftColorSegments[1]
            assert(segment.text == "Requires Cat Form", segment.text)
            local color = segment.color
            return ("%02X%02X%02X"):format(
                color.r * 255 + 0.5, color.g * 255 + 0.5, color.b * 255 + 0.5)
            "#,
        )
        .unwrap()
    };
    let expected = |energy: &str| {
        let description = format!(
            "Requires Cat Form\r\nIncreases Physical damage done by 15% for 6 sec{energy}.|"
        );
        [
            "Tiger's Fury|".to_owned(),
            NO_COST_AND_RANGE.to_owned(),
            "Instant|30 sec cooldown".to_owned(),
            description,
        ]
    };
    assert_eq!(rows(&env, 5217), expected(""));
    assert_eq!(form_color(), "FF2020");
    env.exec("A_Admin.AddBuff(768, 'Cat Form', 132115, 0, 0, 'player')")
        .unwrap();
    assert_eq!(rows(&env, 5217), expected(""));
    assert_eq!(form_color(), "FFFFFF");
    env.state().borrow_mut().known_spells.insert(ENERGY_TALENT);
    let energy = ", and instantly grants 60 Energy";
    assert_eq!(rows(&env, 5217), expected(energy));
}
