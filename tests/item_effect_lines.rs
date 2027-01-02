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
    env.publish_tooltip_getters_for_tests();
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

/// An item with only an own cooldown, and its minutes.
const OWN_COOLDOWN: (u32, u32) = if cfg!(feature = "client-wowforever") {
    (1912, 30)
} else {
    (1933, 5)
};

/// The end of the "Use:" line of the item.
fn check_total(item: u32, total: &str) {
    let script = format!(
        r#"
        local line = find(C_TooltipInfo.GetItemByID({item}), "Use:")
        local _, _, text = line.leftText:find("(%([^()]* Cooldown%))$")
        check(text, {total})
        "#
    );
    run(&env(), &script);
}

/// VERIFIED on Retail and Mists (answer 316), INFERRED on the other clients. The own time of
/// the Staff of Conjuring (1933) is 5 minutes; it has no category. Forever has no such item; the
/// item 1912 there has 30 minutes and no category.
#[test]
fn the_total_is_the_own_cooldown_of_the_item() {
    let (item, minutes) = OWN_COOLDOWN;
    check_total(
        item,
        &format!("ITEM_COOLDOWN_TOTAL:format(units(MINUTES_ABBR, {minutes}))"),
    );
}

/// The same answer: Thunderstrike (17074) has only a category time, of one minute.
#[test]
fn the_category_time_of_the_item_gives_no_total() {
    // Forever has no Thunderstrike. Its Slumber Sand (3434) has the same times.
    let item = if cfg!(feature = "client-wowforever") {
        3434
    } else {
        17074
    };
    check_total(item, "nil");
}

/// The same answer: item 22589 has no time, and its spell 28148 has an own cooldown.
#[test]
fn an_item_without_times_shows_the_cooldown_of_its_spell() {
    check_total(22589, "ITEM_COOLDOWN_TOTAL:format(units(MINUTES_ABBR, 1))");
}

/// The same answer: the own time 0 of the potion (118) hides its category time. The category time
/// counts in the row of the remaining cooldown. Retail and PTR have an own time of 5 minutes.
#[test]
fn a_potion_has_no_total_and_shows_its_running_cooldown() {
    let env = env();
    run(
        &env,
        r#"
        A_Admin.SetPlayerLevel(60)
        A_Admin.AddBagItem(0, 1, 118, 5)
        local remaining = ITEM_COOLDOWN_TIME:sub(1, 8)
        assert(not find(C_TooltipInfo.GetBagItem(0, 1), remaining))
        C_Container.UseContainerItem(0, 1)
        data = C_TooltipInfo.GetBagItem(0, 1)
        assert(find(data, remaining), "the category cooldown runs")
        "#,
    );
    if !cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        run(
            &env,
            r#"
            for _, line in ipairs(data.lines) do
                assert(not (line.leftText or ""):find(" Cooldown)", 1, true), line.leftText)
            end
            "#,
        );
    }
}

/// VERIFIED on Retail and Mists (answers 313, A and 316): the time of Hearthstone. Retail and PTR
/// have it only in the charges of the spell.
#[test]
fn the_recharge_of_the_spell_gives_no_total() {
    let total = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        "nil"
    } else if cfg!(any(feature = "client-mists", feature = "client-wrath")) {
        "ITEM_COOLDOWN_TOTAL:format(units(MINUTES_ABBR, 30))"
    } else {
        "ITEM_COOLDOWN_TOTAL:format(units(HOURS_ABBR, 1))"
    };
    check_total(6948, total);
}

/// INFERRED (answer 313, D): the spell of the staff 1933 waits for the global cooldown, that of the
/// water does not.
#[test]
fn a_global_cooldown_alone_gives_a_remaining_row() {
    let env = env();
    run(&env, &format!("STAFF = {}", OWN_COOLDOWN.0));
    run(
        &env,
        r#"
        A_Admin.AddBagItem(0, 1, STAFF, 1)
        A_Admin.AddBagItem(0, 2, WATER, 1)
        A_Admin.SetGCD(1.5)
        local line = find(C_TooltipInfo.GetBagItem(0, 1), ITEM_COOLDOWN_TIME:sub(1, 8))
        check(line and line.leftText, ITEM_COOLDOWN_TIME:format(units(SECONDS_ABBR, 1)))
        assert(not find(C_TooltipInfo.GetBagItem(0, 2), ITEM_COOLDOWN_TIME:sub(1, 8)))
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

/// VERIFIED on Retail and Forever (answer 699), INFERRED on PTR: behind what the recipe teaches stand the
/// rows of the item that it makes, then the reagents.
#[cfg(modern_retail_api)]
#[test]
fn a_recipe_shows_the_item_that_it_makes_and_the_reagents() {
    run(
        &env(),
        r#"
        -- Pattern: Fine Leather Boots, with 7 Light Leather and 2 Coarse Thread.
        local PATTERN, BOOTS = 2406, 2307
        local data = C_TooltipInfo.GetItemByID(PATTERN)
        local _, index = find(data, "Use:")
        index = index + 1
        local boots = C_TooltipInfo.GetItemByID(BOOTS).lines
        check(boots[1].leftText, "Fine Leather Boots")
        for row, line in ipairs(boots) do
            if line.type ~= Enum.TooltipDataLineType.SellPrice then
                check(data.lines[index].leftText, (row == 1 and "\n" or "") .. line.leftText)
                check(data.lines[index].type, line.type)
                index = index + 1
            end
        end
        check(data.lines[index].leftText, ITEM_REQ_SKILL:format("Light Leather (7), Coarse Thread (2)"))
        check(data.lines[index].wrapText, true)
        check(data.lines[index].leftColor.g, 1)
        check(data.id, PATTERN)
        "#,
    );
}

/// VERIFIED on Retail (answer 699): a required slot shows its name. INFERRED: the flag 4 marks it.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_recipe_shows_the_name_of_a_required_slot() {
    run(
        &env(),
        r#"
        local lines = C_TooltipInfo.GetItemByID(191545).lines
        local reagents
        for _, line in ipairs(lines) do
            if line.leftText and line.leftText:find(", Spark", 1, true) then
                reagents = line.leftText
            end
        end
        assert(reagents and reagents:find("%(4%), .*%(6%), .*%(6%), Spark$"), tostring(reagents))
        "#,
    );
}

/// VERIFIED on Retail and Mists (answer 310, A): label by trigger. Trigger 5 has no label (Mists).
#[test]
fn an_effect_without_use_has_the_label_of_its_trigger() {
    let (item, text) = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        (7005, "Equip: +4 Skinning Skill.")
    } else if cfg!(feature = "client-mists") {
        (7005, "+10 Skinning; does not need to be equipped.")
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

/// VERIFIED on Retail (answer 310, D), INFERRED on PTR: some spells hide the total. The own time of
/// Mote of Air (22572) is half a second, which would give a text.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_spell_that_hides_its_total_has_no_cooldown_text() {
    run(
        &env(),
        r#"
        local line = find(C_TooltipInfo.GetItemByID(22572), "Use:")
        check(line.leftText, "Use: Turn ten Motes of Air into Primal Air.")
        "#,
    );
}

/// VERIFIED on Retail (answer 310, A), INFERRED on PTR: mount equipment (168416) without a total
/// cooldown has no label.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn mount_equipment_has_no_use_label() {
    run(
        &env(),
        r#"
        local data = C_TooltipInfo.GetItemByID(168416)
        assert(find(data, "Equip in your mount equipment slot"))
        assert(not find(data, "Use:"))
        "#,
    );
}

/// VERIFIED on Retail and PTR (answer 378, b): the contract (92049) adds the tooltip of Arcane Brilliance (133533) behind
/// one row with a space. VERIFIED on Mists: it adds none.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists"
))]
#[test]
fn an_item_adds_the_tooltip_that_its_spell_asks_for() {
    let script = r#"
        local data = C_TooltipInfo.GetItemByID(92049)
        local line, place = find(data, "Use: Hire a mage")
        assert(line, "no line of the effect")
        assert(not line.leftText:find("$", 1, true), line.leftText)
        local side, blank, name = unpack(data.lines, place + 1, place + 3)
        check(side and side.leftText, SIDE)
        check(blank and blank.leftText, BLANK)
        check(name and name.leftText, NAME)
        check(#data.lines > place + 3, HAS_DETAILS)
    "#;
    // The player is on the other side, so Retail and PTR show the side of the item after its effects.
    let (side, blank, name, has_details) = if cfg!(feature = "client-mists") {
        ("nil", "nil", "nil", "false")
    } else {
        (
            "ITEM_REQ_HORDE",
            "\" \"",
            "C_Spell.GetSpellName(133533)",
            "true",
        )
    };
    run(
        &env(),
        &script
            .replace("SIDE", side)
            .replace("BLANK", blank)
            .replace("NAME", name)
            .replace("HAS_DETAILS", has_details),
    );
}

/// VERIFIED on Mists (answer 310, A): the text of a glyph (40896) comes from the client strings.
#[cfg(feature = "client-mists")]
#[test]
fn a_glyph_shows_that_it_teaches_the_glyph() {
    run(
        &env(),
        r#"
        local line = find(C_TooltipInfo.GetItemByID(40896), "Use:")
        check(line and line.leftText, ITEM_SPELL_TRIGGER_ONUSE .. " " .. ITEM_GLYPH_ONUSE)
        "#,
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

/// The description of the spell at this level of the player contains the text.
#[cfg(any(modern_retail_api, feature = "client-mists"))]
#[track_caller]
fn check_description(level: u32, spell: u32, expected: &str) {
    let env = env();
    run(&env, &format!("A_Admin.SetPlayerLevel({level})"));
    // The spell power of the expected amounts. A new level calculates the attributes again.
    #[cfg(feature = "client-wowforever")]
    {
        env.state().borrow_mut().player.stats.intellect = 100.0;
    }
    let script = format!(
        r#"
        local text = C_Spell.GetSpellDescription({spell})
        assert(text:find("{expected}", 1, true), text)
        "#
    );
    run(&env, &script);
}

/// VERIFIED on Retail (clean room answer 322, F1 and F2), INFERRED on PTR.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_spell_text_has_the_amount_for_the_level_of_the_player() {
    check_description(90, 16629, "85,635 arcane damage");
    check_description(90, 390580, "60 Fire damage");
    // 400 * 0.25 in `${.../5*18}`, calculated from the rows.
    check_description(90, 430, "Restores 360 mana over 18 sec.");
}

/// The Stillstone Frog Trap (218106) has the same amount at each level. The number is calculated from
/// its row with answer 322, B.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn an_item_line_has_the_scaled_amount_of_its_spell() {
    run(
        &env(),
        r#"
        for _, line in ipairs(C_TooltipInfo.GetItemByID(218106).lines) do
            if (line.leftText or ""):find("10,394 physical damage", 1, true) then return end
        end
        error("no line with the amount")
        "#,
    );
}

/// VERIFIED on Forever (answer 322, C): the amount per level (1.5) counts from level 12
/// to 17, and spell 16629 has
/// the attribute that keeps the amount of its row. The spell power 100 adds 71.4 to 547 (answer 355), and at
/// level 60 a tenth of it, because the rank stops at level 17 (answer 360, e).
#[cfg(feature = "client-wowforever")]
#[test]
fn a_spell_text_has_the_amount_for_the_level_of_the_player() {
    check_description(1, 547, "Heals a friendly target for 190 to 215.");
    check_description(60, 547, "Heals a friendly target for 133 to 158.");
    check_description(60, 16629, "525 to 675 arcane damage");
}

/// VERIFIED (answer 355, 1c): the text and `GetSpellBonusDamage` use the same spell power.
#[cfg(feature = "client-wowforever")]
#[test]
fn a_spell_text_uses_the_spell_power_of_the_lua_function() {
    run(
        &env(),
        r#"
        A_Admin.SetPlayerLevel(1)
        local bonus = GetSpellBonusDamage(3) * 0.429
        local expected = ("%d to %d Fire damage"):format(14 + bonus, math.ceil(22 + bonus))
        assert(bonus > 0 and C_Spell.GetSpellDescription(133):find(expected, 1, true), expected)
        "#,
    );
}

/// VERIFIED rules and rows of Mists (answer 323, A); the numbers are calculated from them. The spell
/// power 100 adds 150 to Fireball.
#[cfg(feature = "client-mists")]
#[test]
fn a_spell_text_has_the_amount_for_the_level_of_the_player() {
    check_description(1, 133, "160 to 162 Fire damage");
    check_description(90, 133, "1,524 to 1,898 Fire damage");
    // 200 * 0.25 in `${.../5*18}`.
    check_description(90, 430, "Restores 180 mana over 18 sec.");
}
