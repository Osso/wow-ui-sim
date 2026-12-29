//! R81 Retail 70688: VERIFIED outer composition; host inputs stand in for UNKNOWN helpers.
//!
//! Only `Blizzard_GameTooltip/Mainline/GameTooltip.lua` gives `GameTooltip` the Lua accessors.
//! The tooltip of the other clients has the native methods.
#![cfg(modern_retail_api)]

use wow_ui_sim::c_api::spell_tooltip::SpellTooltipInput;
use wow_ui_sim::lua_api::WowLuaEnv;

#[path = "tooltip_full_env_helpers.rs"]
mod tooltip_full_env_helpers;

fn consumer_env() -> WowLuaEnv {
    let env = tooltip_full_env_helpers::setup_full_env();
    env.exec(
        r#"
        assert(debug.getinfo(GameTooltip.SetSpellByID).what == 'Lua', 'original Blizzard accessor')
        assert(GameTooltip.GetProcessingTooltipInfo ~= nil, 'original TooltipDataHandler')
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
    "#,
    )
    .unwrap();
    env
}

fn seed(env: &WowLuaEnv, id: u32, input: SpellTooltipInput) {
    env.state()
        .borrow_mut()
        .spell_tooltip_inputs
        .insert(id, input);
}

#[test]
fn r81_spell_override_and_hyperlink_keep_distinct_identity_and_cost_range() {
    let env = consumer_env();
    seed(
        &env,
        19750,
        SpellTooltipInput {
            resolved_spell_id: Some(642),
            cost: Some("source cost".into()),
            ranges: vec!["source range".into()],
            ..Default::default()
        },
    );
    seed(
        &env,
        642,
        SpellTooltipInput {
            cost: Some("effective cost".into()),
            ranges: vec!["effective range".into()],
            ..Default::default()
        },
    );
    // R81 Q1: direct getter resolves overrides; a link keeps its parsed spell, not suppressing cost/range.
    env.exec(r#"
        local direct = C_TooltipInfo.GetSpellByID(19750)
        local link = C_TooltipInfo.GetHyperlink('spell:19750')
        assert(direct.id == 642 and link.id == 19750, 'R81 routing')
        assert(direct.lines[2].leftText == 'effective cost' and direct.lines[2].rightText == 'effective range')
        assert(link.lines[2].leftText == 'source cost' and link.lines[2].rightText == 'source range')
        GameTooltip:SetSpellByID(19750)
        assert(GameTooltip:GetSpell() == C_Spell.GetSpellName(642))
        assert(GameTooltipTextLeft2:GetText() == 'effective cost')
        GameTooltip:SetHyperlink('spell:19750')
        assert(GameTooltip:GetSpell() == C_Spell.GetSpellName(19750))
        assert(GameTooltipTextLeft2:GetText() == 'source cost')
        assert(GameTooltipTextRight2:GetText() == 'source range')
    "#).unwrap();
}

#[test]
fn r81_spell_details_follow_verified_order_and_side_publication() {
    let env = consumer_env();
    seed(
        &env,
        19750,
        SpellTooltipInput {
            overrides_spell_id: 642,
            azerite_annotation: Some("host essence".into()),
            cost: Some("host cost".into()),
            ranges: vec!["near".into(), "far".into()],
            cast_ms: Some(1500),
            ..Default::default()
        },
    );
    // R81 Q1 ordinary-path bullets: replacement, Azerite, highlighted cost/ranges, cast.
    env.exec(r#"
        local t = C_TooltipInfo.GetSpellByID(19750)
        assert(t.lines[2].leftText == format(REPLACES_SPELL, C_Spell.GetSpellName(642)), 'R81 replacement')
        assert(t.lines[2].type == 0 and t.lines[2].rightText == nil and t.lines[2].wrapText == nil)
        local r,g,b = t.lines[2].leftColor:GetRGB()
        local nr,ng,nb = NORMAL_FONT_COLOR:GetRGB()
        assert(math.abs(r-nr)<0.005 and math.abs(g-ng)<0.005 and math.abs(b-nb)<0.005)
        assert(t.lines[3].leftText == 'host essence' and t.lines[3].rightText == nil)
        -- Clean room answer 321, F1: the last range is beside the cost.
        assert(t.lines[4].leftText == '' and t.lines[4].rightText == 'near')
        assert(t.lines[5].leftText == 'host cost' and t.lines[5].rightText == 'far')
        assert(t.lines[6].leftText == format(SPELL_CAST_TIME_SEC, 1.5))
        for i=4,6 do
            assert(t.lines[i].type == 0)
            local r,g,b = t.lines[i].leftColor:GetRGB()
            assert(r > 0.99 and g > 0.99 and b > 0.99)
        end
        GameTooltip:SetSpellByID(19750)
        assert(GameTooltipTextRight4:GetText() == 'near')
        assert(GameTooltipTextLeft5:GetText() == 'host cost' and GameTooltipTextRight5:GetText() == 'far')
    "#).unwrap();
    seed(
        &env,
        19750,
        SpellTooltipInput {
            cost: Some(String::new()),
            ranges: vec![String::new(), "range only".into()],
            ..Default::default()
        },
    );
    // R81 Q2 zero/empty bullet: zero override has no replacement; empty buffers add no text.
    // The client table gives the cast time of Flash of Light.
    env.exec(
        r#"
        local t = C_TooltipInfo.GetSpellByID(19750)
        assert(t.lines[2].leftText == 'range only' and t.lines[2].rightText == '')
        assert(t.lines[3].leftText == format(SPELL_CAST_TIME_SEC, 1.5))
        assert(#t.lines == 4)
        GameTooltip:SetSpellByID(19750)
        assert(GameTooltipTextLeft2:GetText() == 'range only')
    "#,
    )
    .unwrap();
}

#[test]
fn r81_spell_cast_uses_localized_threshold_and_instant() {
    let env = consumer_env();
    // The empty texts hide the cost and the range of the client table. Their entry stays in the data and has no
    // row (clean room answer 400).
    // R81 Q2 cast-time bullet: SEC below 60000; MIN at/above. Not a live cast formula.
    for (ms, token, value) in [
        (59999, "SPELL_CAST_TIME_SEC", 59.999),
        (60000, "SPELL_CAST_TIME_MIN", 1.0),
        (120000, "SPELL_CAST_TIME_MIN", 2.0),
    ] {
        seed(
            &env,
            19750,
            SpellTooltipInput {
                cost: Some(String::new()),
                ranges: vec![String::new()],
                cast_ms: Some(ms),
                ..Default::default()
            },
        );
        env.exec(&format!("local t=C_TooltipInfo.GetSpellByID(19750); assert(t.lines[3].leftText == format({token}, {value}), 'R81 cast threshold'); GameTooltip:SetSpellByID(19750); assert(GameTooltipTextLeft2:GetText()==t.lines[3].leftText)")).unwrap();
    }
    // Clean room answer 314, A3. Without an input the client table gives the time.
    for (ms, text) in [
        (None, "format(SPELL_CAST_TIME_SEC, 1.5)"),
        (Some(0), "SPELL_CAST_TIME_INSTANT"),
        (Some(-1), "SPELL_CAST_TIME_INSTANT"),
    ] {
        seed(
            &env,
            19750,
            SpellTooltipInput {
                cost: Some(String::new()),
                ranges: vec![String::new()],
                cast_ms: ms,
                ..Default::default()
            },
        );
        env.exec(&format!(
            "local t = C_TooltipInfo.GetSpellByID(19750); assert(#t.lines == 4 and t.lines[3].leftText == {text}, t.lines[3].leftText)"
        ))
        .unwrap();
    }
}

#[test]
fn r81_spell_range_and_cast_skip_masks() {
    let env = consumer_env();
    // R81 Q3 range/cast skip bullets, supplied as native attribute groups, not inferred DB2 mappings.
    // The bits that hide the cast row or its text come from the client data:
    // `tests/tooltip_spell_cooldown_lines.rs`.
    for (mode, a0, a3, effect, header, range, cast) in [
        (0, 0, 0, 0, false, true, true),
        (1, 0, 0, 0, false, false, false),
        (0, 4, 0, 0, false, false, true),
        (0, 1024, 0, 0, false, false, true),
        (0, 0, 1073741824, 0, false, false, true),
        (0, 0, 0, 47, false, true, false),
        (0, 0, 0, 78, false, true, false),
        (0, 0, 0, 0, true, true, false),
    ] {
        seed(
            &env,
            19750,
            SpellTooltipInput {
                mode,
                attributes_0: Some(a0),
                attributes_3: Some(a3),
                first_effect_kind: Some(effect),
                alternate_header: header,
                ranges: vec!["host range".into()],
                cast_ms: Some(1500),
                ..Default::default()
            },
        );
        env.exec(&format!(
            r#"
            local t=C_TooltipInfo.GetSpellByID(19750)
            local range,cast=false,false
            for _,line in ipairs(t.lines) do
                range=range or line.leftText=='host range' or line.rightText=='host range'
                cast=cast or line.leftText==format(SPELL_CAST_TIME_SEC,1.5)
            end
            assert(range=={range} and cast=={cast}, 'R81 skip masks')
        "#
        ))
        .unwrap();
    }
}

#[test]
fn r81_spell_unknown_outputs_are_omitted_and_action_has_no_guessed_key() {
    let env = consumer_env();
    // The client table gives the cooldown; no native support for fixed binding mapping.
    env.state().borrow_mut().action_bars.insert(5, 642);
    // Divine Shield costs 75 mana on Forever and nothing on Retail and PTR.
    let cost_rows = i32::from(cfg!(feature = "client-wowforever"));
    env.exec(&format!("COST_ROWS = {cost_rows}")).unwrap();
    env.exec(
        r#"
        local t=C_TooltipInfo.GetSpellByID(642)
        assert(#t.lines == 4, 'unseeded spell details omitted')
        assert(t.lines[2].leftText == (COST_ROWS == 0 and '' or MANA_COST:format(75)), t.lines[2].leftText)
        local cast = t.lines[3]
        assert(cast.leftText == SPELL_CAST_TIME_INSTANT_NO_MANA, cast.leftText)
        assert(cast.rightText == SPELL_RECAST_TIME_MIN:format(5), cast.rightText)
        for _,line in ipairs(C_TooltipInfo.GetAction(5).lines) do
            assert(not line.leftText:find('Key bound') and line.leftText~='Not bound')
        end
        GameTooltip:SetSpellByID(642)
        -- PTR loads the vendor `Blizzard_PTRFeedback` (`## OnlyBetaAndPTR`): its spell post-call
        -- adds a blank line and a report line (`Blizzard_PTRFeedback_Frames.lua:1149-1152`).
        local report = C_AddOns.IsAddOnLoaded('Blizzard_PTRFeedback')
        assert(GameTooltip:NumLines() == (report and 5 or 3) + COST_ROWS)
        if report then
            assert(GameTooltip:GetLeftLine(4 + COST_ROWS):GetText() == ' ')
            -- `Bindings.xml` of that addon binds the report action to F6 (`default="F6"`).
            assert(GameTooltip:GetLeftLine(5 + COST_ROWS):GetText():find('Press F6 to submit an issue for this Spell', 1, true))
        end
    "#,
    )
    .unwrap();
}

/// Clean room answer 400: the entry of the costs and the range is in the data also without texts, and a
/// tooltip has no row for an entry without a text.
#[test]
fn a_spell_without_a_cost_and_a_range_has_an_empty_entry_and_no_row_for_it() {
    const ATTACK: u32 = 6603;
    /// Passive: "Increases swim speed by 15%."
    const SWIM_SPEED: u32 = 8747;
    /// `8-25 yd range` without a cost.
    const CHARGE: u32 = 100;
    const FLASH_OF_LIGHT: u32 = 19750;
    let env = consumer_env();
    let only_a_cost = SpellTooltipInput {
        cost: Some("host cost".into()),
        ranges: vec![String::new()],
        ..Default::default()
    };
    seed(&env, FLASH_OF_LIGHT, only_a_cost);
    // PTR loads `Blizzard_PTRFeedback`, whose spell post-call adds two rows.
    env.exec(
        r#"
        REPORT_ROWS = C_AddOns.IsAddOnLoaded('Blizzard_PTRFeedback') and 2 or 0
        function IsWhite(color)
            local r, g, b = color:GetRGB()
            return r > 0.99 and g > 0.99 and b > 0.99
        end
        "#,
    )
    .unwrap();
    for (spell_id, left) in [
        (ATTACK, ""),
        (SWIM_SPEED, ""),
        (CHARGE, "8-25 yd range"),
        (FLASH_OF_LIGHT, "host cost"),
    ] {
        env.exec(&format!(
            r#"
            local lines = C_TooltipInfo.GetSpellByID({spell_id}).lines
            local entry = lines[2]
            assert(entry.leftText == '{left}' and entry.rightText == '', '{spell_id}: ' .. entry.leftText)
            assert(entry.type == 0 and not entry.wrapText)
            assert(IsWhite(entry.leftColor) and IsWhite(entry.rightColor))
            local empty = entry.leftText == '' and 1 or 0
            GameTooltip:SetSpellByID({spell_id})
            local rows = GameTooltip:NumLines() - REPORT_ROWS
            assert(rows == #lines - empty, '{spell_id}: ' .. rows .. ' rows, ' .. #lines .. ' entries')
            local second = lines[2 + empty]
            assert(rows == 1 or GameTooltipTextLeft2:GetText() == second.leftText, '{spell_id}')
            "#
        ))
        .unwrap();
    }
    let attack_rows = if cfg!(feature = "client-wowforever") {
        1
    } else {
        2
    };
    env.exec(&format!(
        "GameTooltip:SetSpellByID({ATTACK}) assert(GameTooltip:NumLines() - REPORT_ROWS == {attack_rows})"
    ))
    .unwrap();
}
