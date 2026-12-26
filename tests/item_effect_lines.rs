//! The lines of the item effects in the tooltip of an item.
//! See `docs/specs/tooltip-item-use-line.md`.

use wow_ui_sim::lua_api::WowLuaEnv;

/// Holy Spring Water, a flare gun with ten charges, and the recipe of a potion.
const PROBE: &str = r#"
    WATER, FLARE, RECIPE = 737, 8051, 2553
    BLESSING = "Use: Blessing from the Holy Spring of Stranglethorn Vale."
    A_Admin.SetManualClock(1000)
    A_Admin.ClearBags()

    function check(actual, expected)
        assert(actual == expected, tostring(actual) .. " is not " .. tostring(expected))
    end
    -- The line with this start, and its place.
    function find(data, start)
        for index, line in ipairs(data.lines) do
            if line.leftText and line.leftText:sub(1, #start) == start then
                return line, index
            end
        end
    end
    function units(first, first_count, second, second_count)
        local text = first:format(first_count)
        return second and text .. TIME_UNIT_DELIMITER .. second:format(second_count) or text
    end
"#;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create env");
    run(&env, PROBE);
    env
}

#[track_caller]
fn run(env: &WowLuaEnv, script: &str) {
    if let Err(error) = env.exec(script) {
        panic!("{script}: {error}");
    }
}

/// VERIFIED on Retail and Mists (clean room answer 310, A, B and D).
#[test]
fn a_use_line_has_label_description_and_total_cooldown_in_green() {
    run(
        &env(),
        r#"
        local line = find(C_TooltipInfo.GetItemByID(WATER), "Use:")
        local total = ITEM_COOLDOWN_TOTAL:format(units(MINUTES_ABBR, 5))
        check(line.leftText, BLESSING .. " " .. total)
        check(line.wrapText, true)
        check(line.leftColor.r, 0)
        check(line.leftColor.g, 1)
        "#,
    );
}

/// VERIFIED on Retail (answer 310, F), INFERRED on PTR and Forever.
#[test]
fn a_use_line_has_the_type_and_the_spell_of_its_effect() {
    let (line_type, spell) = if cfg!(modern_retail_api) {
        ("44", "3591")
    } else {
        ("0", "nil")
    };
    let script = r#"
        local line = find(C_TooltipInfo.GetItemByID(WATER), "Use:")
        check(line.type, LINE_TYPE)
        check(line.spellID, SPELL)
    "#;
    run(
        &env(),
        &script
            .replace("LINE_TYPE", line_type)
            .replace("SPELL", spell),
    );
}

/// VERIFIED on Retail and Mists (answer 312, B). INFERRED: PTR and Forever show the seconds as
/// Retail, the original clients as Mists.
#[test]
fn an_owned_item_shows_its_remaining_cooldown_cut_to_two_units() {
    let env = env();
    let after_a_minute = if cfg!(modern_retail_api) {
        "MINUTES_ABBR, 1, SECONDS_ABBR, 0"
    } else {
        "MINUTES_ABBR, 1"
    };
    let cases = [
        ("0.4", "SECONDS_ABBR, 0"),
        ("1.5", "SECONDS_ABBR, 1"),
        ("45", "SECONDS_ABBR, 45"),
        ("60.4", after_a_minute),
        ("90", "MINUTES_ABBR, 1, SECONDS_ABBR, 30"),
        ("3630", "HOURS_ABBR, 1, SECONDS_ABBR, 30"),
        ("129600", "DAYS_ABBR, 1, HOURS_ABBR, 12"),
    ];
    run(&env, "A_Admin.AddBagItem(0, 1, WATER, 1)");
    for (seconds, units) in cases {
        run(
            &env,
            &format!(
                r#"
                A_Admin.SetItemCooldown(WATER, {seconds})
                local data = C_TooltipInfo.GetBagItem(0, 1)
                local expected = ITEM_COOLDOWN_TIME:format(units({units}))
                local line, place = find(data, ITEM_COOLDOWN_TIME:sub(1, 8))
                check(line and line.leftText, expected)
                local _, use = find(data, "Use:")
                assert(use < place)
                assert(not find(C_TooltipInfo.GetItemByID(WATER), ITEM_COOLDOWN_TIME:sub(1, 8)))
                "#
            ),
        );
    }
}

/// VERIFIED on Retail and Mists (answers 309, B and 310, C).
#[test]
fn the_charges_follow_the_line_of_their_effect() {
    run(
        &env(),
        r#"
        local data = C_TooltipInfo.GetItemByID(FLARE)
        local _, use = find(data, "Use: Shoots a flare into the air")
        check(data.lines[use + 1].leftText, (ITEM_SPELL_CHARGES:gsub("%%d", "10")))
        "#,
    );
}

/// VERIFIED on Retail and Mists (answer 310, A, B and E): one line with the description of the
/// item, in white for a spell that makes an item. Era and Anniversary have a use effect here.
#[test]
fn a_recipe_shows_what_it_teaches_once() {
    let env = env();
    run(
        &env,
        r#"
        data = C_TooltipInfo.GetItemByID(RECIPE)
        local count = 0
        for _, entry in ipairs(data.lines) do
            if entry.leftText and entry.leftText:find("Teaches you", 1, true) then
                count = count + 1
                line = entry
            end
        end
        check(count, 1)
        check(line.leftText, "Use: Teaches you how to make an Elixir of Minor Agility.")
        "#,
    );
    let red = if cfg!(any(feature = "client-era", feature = "client-anniversary")) {
        0
    } else {
        1
    };
    run(&env, &format!("check(line.leftColor.r, {red})"));
}

/// VERIFIED on Retail and Mists (answer 310, A): label by trigger, and no line without a
/// description. The descriptions of these spells are known on these clients.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever",
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn an_effect_without_use_has_the_label_of_its_trigger() {
    let (item, text) = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        (7005, "Equip: +4 Skinning Skill.")
    } else {
        (17193, "Chance on hit: Hurls a fiery ball")
    };
    run(
        &env(),
        &format!(
            r#"
            local data = C_TooltipInfo.GetItemByID({item})
            assert(find(data, "{text}"))
            assert(not find(data, "Use:"))
            "#
        ),
    );
}

/// VERIFIED on Retail and Mists (answer 310, C): the sockets come before the effects.
#[cfg(modern_retail_api)]
#[test]
fn the_effects_follow_the_sockets() {
    run(
        &env(),
        r#"
        A_Admin.AddBagItem(0, 1, WATER, 1)
        A_Admin.SetItemTooltipSocketProjection(0, 1, {{socketType = "Red"}, {socketType = "Blue"}})
        A_Admin.SetItemCooldown(WATER, 45)
        local data = C_TooltipInfo.GetBagItem(0, 1)
        local _, use = find(data, "Use:")
        check(data.lines[use - 2].socketType, "Red")
        check(data.lines[use - 1].socketType, "Blue")
        check(data.lines[use + 1].leftText, ITEM_COOLDOWN_TIME:format(units(SECONDS_ABBR, 45)))
        "#,
    );
}
