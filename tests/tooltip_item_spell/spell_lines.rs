use super::*;

fn d56_tooltip_data() -> bool {
    matches!(
        wow_ui_sim::client_profile::ACTIVE,
        wow_ui_sim::client_profile::ClientProfile::Retail
            | wow_ui_sim::client_profile::ClientProfile::Ptr
    )
}

fn packed_tooltip_color(color: (f32, f32, f32)) -> (f32, f32, f32) {
    let pack = |v: f32| (v * 255.0).round() * (1.0_f32 / 255.0);
    (pack(color.0), pack(color.1), pack(color.2))
}

/// A part of the text of Shield of the Righteous (53600).
#[cfg(not(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
)))]
const SHIELD_TEXT: &str = if cfg!(feature = "client-mists") {
    "physical damage you take by 30%"
} else if cfg!(feature = "client-wrath") {
    "your block value plus an additional 390"
} else {
    "Armor by"
};

/// The color of a piece of the left text; without its own color it has that of the row.
fn segment_rgb(
    line: &wow_ui_sim::lua_api::tooltip::TooltipLine,
    segment: &wow_ui_sim::widget::TextSegment,
) -> (f32, f32, f32) {
    let own = segment.color.map(|color| (color.r, color.g, color.b));
    own.unwrap_or(line.left_color)
}

/// A spell with numbers and without a color code in the text of the client, and a part of its text.
/// On Mists the text of Shield of the Righteous has a white title of the client.
#[cfg(not(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
)))]
const UNCOLORED_SPELL: (u32, &str) = if cfg!(feature = "client-mists") {
    (85256, "deal 275% weapon damage plus")
} else {
    (53600, SHIELD_TEXT)
};

/// Shield of the Righteous (53600) came with Wrath of the Lich King.
#[cfg(not(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
)))]
#[test]
fn test_set_spell_by_id_get_left_line_uses_tooltip_line_color() {
    let env = env_with_owned_tooltip();

    env.exec("GameTooltip:SetSpellByID(53600)").unwrap();

    let (line_index, expected_color) = {
        let state = env.state().borrow();
        let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
        let td = state.tooltips.get(&gt_id).unwrap();
        let description_index = td
            .lines
            .iter()
            .position(|line| line.left_text.contains(SHIELD_TEXT))
            .expect("Shield of the Righteous tooltip should include its description")
            + 1;
        (
            description_index,
            td.lines[description_index - 1].left_color,
        )
    };
    let actual_color: (f32, f32, f32) = env
        .eval(&format!(
            "local line = GameTooltip:GetLeftLine({line_index}); return line:GetTextColor()"
        ))
        .unwrap();

    assert!(
        (actual_color.0 - expected_color.0).abs() < 0.01
            && (actual_color.1 - expected_color.1).abs() < 0.01
            && (actual_color.2 - expected_color.2).abs() < 0.01,
        "GetLeftLine should apply tooltip line color; expected rgb=({:.3},{:.3},{:.3}), got rgb=({:.3},{:.3},{:.3})",
        expected_color.0,
        expected_color.1,
        expected_color.2,
        actual_color.0,
        actual_color.1,
        actual_color.2
    );
}

#[cfg(not(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
)))]
#[test]
fn test_set_spell_by_id_get_left_line_does_not_invent_value_color_segments() {
    let env = env_with_owned_tooltip();

    let (spell, text) = UNCOLORED_SPELL;
    env.exec(&format!("GameTooltip:SetSpellByID({spell})"))
        .unwrap();

    let line_index = {
        let state = env.state().borrow();
        let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
        let td = state.tooltips.get(&gt_id).unwrap();
        let line_index = td
            .lines
            .iter()
            .position(|line| line.left_text.contains(text))
            .expect("the spell tooltip should include its description");
        line_index + 1
    };
    env.exec(&format!("GameTooltip:GetLeftLine({line_index})"))
        .unwrap();
    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let td = state.tooltips.get(&gt_id).unwrap();
    let left_line_id = td.left_line_ids[line_index - 1];
    let line_frame = state.widgets.get(left_line_id).unwrap();
    assert!(
        line_frame.text_segments.is_empty(),
        "rendered numeric values should not invent inline color segments"
    );
}

#[cfg(not(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
)))]
#[test]
fn test_add_line_does_not_invent_processing_info_value_color_segments() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    crate::common::load_color_globals(&env);

    let (spell, text) = UNCOLORED_SPELL;
    env.exec(&format!("A_Admin.SetActionSlot(5, {spell})"))
        .unwrap();
    env.exec(
        r#"
        local info = { tooltipData = C_TooltipInfo.GetAction(5) }
        GameTooltip.processingInfo = info
        GameTooltip:ClearLines()
        for _, lineData in ipairs(info.tooltipData.lines) do
            local color = lineData.leftColor or NORMAL_FONT_COLOR
            local r, g, b = color:GetRGB()
            GameTooltip:AddLine(lineData.leftText, r, g, b, lineData.wrapText)
        end
        GameTooltip.processingInfo = nil
        "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let td = state.tooltips.get(&gt_id).unwrap();
    let description_line = td
        .lines
        .iter()
        .find(|line| line.left_text.contains(text))
        .expect("action tooltip should include the description of the spell");
    assert!(
        description_line.left_segments.is_empty(),
        "data-handler tooltip should not invent color segments for resolved numeric values"
    );
}

#[test]
fn test_add_line_preserves_processing_info_inline_colors() {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_color_globals(&env);
    env.exec(&format!("D56 = {}", d56_tooltip_data())).unwrap();

    env.exec(
        r#"
        local info = {
            tooltipData = {
                lines = {
                    {
                        leftText = "Requires Clearcasting",
                        leftColor = NORMAL_FONT_COLOR,
                        leftColorSegments = {
                            { text = "Requires ", color = NORMAL_FONT_COLOR },
                            { text = "Clearcasting", color = HIGHLIGHT_FONT_COLOR },
                        },
                    },
                },
            },
        }
        if D56 then
            -- D56 stores inline markup, not synthetic color arrays.
            info.tooltipData.lines[1].leftText = 'Requires |cnHIGHLIGHT_FONT_COLOR:Clearcasting|r'
            info.tooltipData.lines[1].leftColorSegments = nil
        end
        GameTooltip.processingInfo = info
        GameTooltip:ClearLines()
        local lineData = info.tooltipData.lines[1]
        local r, g, b = lineData.leftColor:GetRGB()
        GameTooltip:AddLine(lineData.leftText, r, g, b, lineData.wrapText)
        GameTooltip.processingInfo = nil
        "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let td = state.tooltips.get(&gt_id).unwrap();
    let line = td.lines.first().unwrap();
    let highlighted = line
        .left_segments
        .iter()
        .find(|segment| segment.text == "Clearcasting")
        .expect("AddLine should preserve explicit processingInfo color segments");

    let color = segment_rgb(line, highlighted);
    assert!(
        (color.0 - 1.0).abs() < 0.01
            && (color.1 - 1.0).abs() < 0.01
            && (color.2 - 1.0).abs() < 0.01,
        "explicit highlighted segment should stay white, got rgb=({:.3},{:.3},{:.3})",
        color.0,
        color.1,
        color.2
    );
}

// Native 3.3.5a 12340 CGTooltip::SetSpell (Tooltip.cpp:3302–3305)
// sends the complete parsed description to one AddLine call.
#[test]
fn test_set_spell_by_id_applies_full_line_inline_color_markup() {
    let env = env_with_owned_tooltip();
    crate::common::load_color_globals(&env);
    // Only Retail and PTR have a color in the text of 5143. The quality 1 is white.
    let (spell_id, code, white) = if cfg!(feature = "client-mists") {
        (35395, "|cFFFFFFFF", "Weakened Blows")
    } else if cfg!(feature = "client-wowforever") {
        (1247427, "|cnIQ1:", "\r\n- 20 Copper Ore\r\n- 20 Tin Ore")
    } else {
        (5143, "|cFFFFFFFF", "Requires Clearcasting")
    };
    // No text of Era has a color, and no text of Wrath a white one: the host gives the text.
    if cfg!(any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    )) {
        let text = format!("Launches Arcane Missiles.\r\n\r\n{code}{white}|r");
        let mut state = env.state().borrow_mut();
        let input = state.spell_tooltip_inputs.entry(spell_id).or_default();
        input.description = Some(text);
    }
    env.exec(&format!("GameTooltip:SetSpellByID({spell_id})"))
        .unwrap();
    let description: String = env
        .eval(&format!("return C_Spell.GetSpellDescription({spell_id})"))
        .unwrap();
    assert!(description.contains(&format!("{code}{white}|r")));
    let expected = description.replace(code, "").replace("|r", "");
    let base: (f32, f32, f32) = env.eval("return NORMAL_FONT_COLOR:GetRGB()").unwrap();
    let state = env.state().borrow();
    let td = state
        .tooltips
        .get(&state.widgets.get_id_by_name("GameTooltip").unwrap())
        .unwrap();
    let line = td
        .lines
        .iter()
        .find(|line| line.left_text.contains(white))
        .unwrap();
    if d56_tooltip_data() {
        assert_eq!(line.left_text, description);
        assert_eq!(
            wow_ui_sim::render::strip_wow_markup(&line.left_text),
            expected.replace("\r\n", "\n"),
            "one drawn break for CR LF"
        );
        assert_eq!(line.left_color, packed_tooltip_color(base));
    } else {
        assert_eq!(line.left_text, expected);
        assert_eq!(line.left_color, base);
    }
    let segment = line
        .left_segments
        .iter()
        .find(|segment| segment.text == white)
        .expect("white inline segment");
    let color = segment_rgb(line, segment);
    assert!(
        (color.0 - 1.0).abs() < 0.01
            && (color.1 - 1.0).abs() < 0.01
            && (color.2 - 1.0).abs() < 0.01
    );
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn test_set_spell_by_id_applies_named_inline_color_markup() {
    let env = env_with_owned_tooltip();
    crate::common::load_color_globals(&env);
    env.exec("GameTooltip:SetSpellByID(448287)").unwrap();
    let description: String = env
        .eval("return C_Spell.GetSpellDescription(448287)")
        .unwrap();
    assert!(description.starts_with("|cnGREEN_FONT_COLOR:Season 1|r"));
    let expected_text = description
        .replace("|cnGREEN_FONT_COLOR:", "")
        .replace("|cnWHITE_FONT_COLOR:", "")
        .replace("|r", "")
        .replace("\r\n", "\n");
    let expected: (f32, f32, f32) = env.eval("return GREEN_FONT_COLOR:GetRGB()").unwrap();
    let state = env.state().borrow();
    let td = state
        .tooltips
        .get(&state.widgets.get_id_by_name("GameTooltip").unwrap())
        .unwrap();
    let line = td
        .lines
        .iter()
        .find(|line| line.left_text.contains("Season 1"))
        .unwrap();
    if d56_tooltip_data() {
        assert_eq!(line.left_text, description);
        assert_eq!(
            wow_ui_sim::render::strip_wow_markup(&line.left_text),
            expected_text
        );
        let base: (f32, f32, f32) = env.eval("return NORMAL_FONT_COLOR:GetRGB()").unwrap();
        assert_eq!(line.left_color, packed_tooltip_color(base));
    } else {
        assert_eq!(line.left_text, expected_text);
        assert_eq!(line.left_color, expected);
    }
    let segment = line
        .left_segments
        .iter()
        .find(|segment| segment.text == "Season 1")
        .expect("green inline segment");
    let color = segment_rgb(line, segment);
    assert!(
        (color.0 - expected.0).abs() < 0.01
            && (color.1 - expected.1).abs() < 0.01
            && (color.2 - expected.2).abs() < 0.01
    );
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn test_set_spell_by_id_preserves_partial_inline_color_segments() {
    let env = env_with_owned_tooltip();

    env.exec("GameTooltip:SetSpellByID(1223268)").unwrap();

    let state = env.state().borrow();
    let gt_id = state.widgets.get_id_by_name("GameTooltip").unwrap();
    let td = state.tooltips.get(&gt_id).unwrap();
    let line = td
        .lines
        .iter()
        .find(|line| line.left_text.contains("Scale of the Earth-Warder"))
        .expect("tooltip should include the partially colored description line");
    let highlighted = line
        .left_segments
        .iter()
        .find(|segment| segment.text == "Scale of the Earth-Warder")
        .expect("partial inline color markup should create a segment for the highlighted text");

    assert!(
        line.left_segments.len() > 1,
        "partial inline color markup should split the line into colored runs, got {}",
        line.left_segments.len()
    );
    let color = segment_rgb(line, highlighted);
    assert!(
        (color.0 - 1.0).abs() < 0.01
            && (color.1 - 0.8).abs() < 0.01
            && (color.2 - 0.6).abs() < 0.01,
        "highlighted segment should use |cFFFFCC99 color, got rgb=({:.3},{:.3},{:.3})",
        color.0,
        color.1,
        color.2
    );
}

#[test]
fn test_set_spell_by_id_makes_tooltip_visible() {
    let env = env_with_owned_tooltip();

    let initially_visible: bool = env.eval("return GameTooltip:IsVisible()").unwrap();
    assert!(!initially_visible);

    env.exec("GameTooltip:SetSpellByID(19750)").unwrap();

    let visible: bool = env.eval("return GameTooltip:IsVisible()").unwrap();
    assert!(visible, "SetSpellByID should make tooltip visible");
}

#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn test_set_spell_by_id_fires_on_tooltip_set_spell() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        _G.spell_set_count = 0
        GameTooltip:SetScript("OnTooltipSetSpell", function()
            _G.spell_set_count = _G.spell_set_count + 1
        end)
        GameTooltip:SetSpellByID(19750)
    "#,
    )
    .unwrap();

    let count: i32 = env.eval("return _G.spell_set_count").unwrap();
    assert_eq!(count, 1, "OnTooltipSetSpell should fire once");
}

#[test]
fn test_get_spell_returns_spell_data_after_set() {
    let env = env_with_owned_tooltip();

    env.exec("GameTooltip:SetSpellByID(19750)").unwrap();

    let name: String = env
        .eval("local name, id = (GameTooltip.GetSpell or TooltipUtil.GetDisplayedSpell)(GameTooltip); return name")
        .unwrap();
    assert_eq!(name, "Flash of Light");

    let id: i32 = env
        .eval("local name, id = (GameTooltip.GetSpell or TooltipUtil.GetDisplayedSpell)(GameTooltip); return id")
        .unwrap();
    assert_eq!(id, 19750);
}

#[test]
fn test_get_spell_returns_nil_when_no_spell() {
    let env = env_with_owned_tooltip();

    let is_nil: bool = env
        .eval("local name, id = (GameTooltip.GetSpell or TooltipUtil.GetDisplayedSpell)(GameTooltip); return name == nil and id == nil")
        .unwrap();
    assert!(
        is_nil,
        "GetSpell should return nil,nil when no spell is set"
    );
}

/// The original data handler of Retail, PTR and Forever keeps its data after `ClearLines`; the
/// tooltip calls `ClearHandlerInfo` when it hides.
#[test]
fn test_clear_lines_clears_spell_id() {
    let env = env_with_owned_tooltip();

    env.exec(
        r#"
        GameTooltip:SetSpellByID(19750)
        GameTooltip:ClearLines()
        assert(GameTooltip:NumLines() == 0)
        if GameTooltip.ClearHandlerInfo then
            assert(select(2, TooltipUtil.GetDisplayedSpell(GameTooltip)) == 19750)
            GameTooltip:ClearHandlerInfo()
        end
    "#,
    )
    .unwrap();

    let is_nil: bool = env
        .eval("return (GameTooltip.GetSpell or TooltipUtil.GetDisplayedSpell)(GameTooltip) == nil")
        .unwrap();
    assert!(is_nil, "ClearLines should clear spell_id");
}

/// Spell 3 has no description. Its cost and its cast time are in the tables
/// of all clients.
#[test]
fn an_unused_spell_shows_its_name_cost_and_cast_time() {
    env_with_owned_tooltip()
        .exec(
            r#"
            local getSpell = GameTooltip.GetSpell or TooltipUtil.GetDisplayedSpell
            for _, show in ipairs({
                function() GameTooltip:SetSpellByID(3) end,
                function() GameTooltip:SetHyperlink("spell:3") end,
            }) do
                GameTooltip:ClearLines()
                show()
                local name, id = getSpell(GameTooltip)
                assert(name == "Word of Mass Recall (OLD)" and id == 3, tostring(name))
                assert(GameTooltip:NumLines() == 3, GameTooltip:NumLines())
                assert(GameTooltip:GetLeftLine(1):GetText() == name)
                assert(GameTooltip:GetLeftLine(2):GetText() == MANA_COST:format(10))
                assert(GameTooltip:GetLeftLine(3):GetText() == SPELL_CAST_TIME_SEC:format(20))
            end
            "#,
        )
        .unwrap();
}

#[test]
fn test_set_spell_by_id_unknown_spell_is_noop() {
    let env = env_with_owned_tooltip();

    env.exec("GameTooltip:SetSpellByID(999999999)").unwrap();

    let count: i32 = env.eval("return GameTooltip:NumLines()").unwrap();
    assert_eq!(count, 0, "Unknown spell should not add lines");
}

/// The spell has the subtext `Rank 2` in the tables of the client. The spells of Mists have no rank.
#[cfg(not(feature = "client-mists"))]
#[test]
fn a_spell_shows_its_subtext_on_request_and_on_a_button() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    let is_modern = cfg!(any(feature = "client-retail", feature = "client-ptr"));
    let spell = if is_modern { 231055 } else { 205 };
    for (shows_subtext, expected) in [(true, "Rank 2"), (false, "")] {
        let right: String = env
            .eval(&format!(
                "return C_TooltipInfo.GetSpellByID({spell}, false, {shows_subtext}).lines[1].rightText or ''"
            ))
            .unwrap();
        assert_eq!(right, expected);
    }
    for mode in [0, 1] {
        env.exec(&format!(
            r#"
            SetCVar("UberTooltips", "{mode}")
            A_Admin.SetActionSlot(1, {spell})
            local name = C_TooltipInfo.GetAction(1).lines[1]
            assert(name.rightText == "Rank 2", tostring(name.rightText))
            assert(math.abs(name.rightColor.r - 0.5) < 0.01, name.rightColor.r)
            "#
        ))
        .unwrap();
    }
}
