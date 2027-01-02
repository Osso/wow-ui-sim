//! R82 Q1/Q2/Q3 (70688): substring dispatch, quantity and bounded unknowns.
#[path = "tooltip_full_env_helpers.rs"]
mod tooltip_full_env_helpers;

tooltip_selection_getters_fixture! {
    #[cfg(modern_retail_api)]
    #[test]
    fn tooltip_hyperlink_r82_raw_and_coloured_currency_omit_top_level_quantity() {
        let env = tooltip_full_env_helpers::load_full_env_without_post_load();
        env.exec(r#"
            -- R82 Q1 marker search; Q2 currency quantity defaults to zero, no /100.
            for _, link in ipairs({'currency:1792:1234', '|cff00ff00|Hcurrency:1792:1234|h[Points]|h|r', 'prefix currency:1792:1234'}) do
                local data = C_TooltipInfo.GetHyperlink(link)
                assert(data and data.id == 1792 and data.quantity == nil and data.dataInstanceID ~= nil, 'currency payload identity')
                assert(data.lines[1] and data.lines[1].type == 0, 'currency title line type')
                GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
                GameTooltip:SetHyperlink(link)
                local shown = GameTooltip:GetPrimaryTooltipData()
                assert(shown and shown.id == 1792 and shown.quantity == nil, 'accessor currency payload must omit quantity')
            end
            assert(C_TooltipInfo.GetHyperlink('currency:1792').quantity == nil)
            assert(C_TooltipInfo.GetHyperlink('currency:0x700:0x4D2').quantity == nil)
        "#).unwrap();
    }

    #[cfg(modern_retail_api)]
    #[test]
    fn tooltip_hyperlink_r82_spell_wrapper_values_do_not_replace_spell_identity() {
        let env = tooltip_full_env_helpers::load_full_env_without_post_load();
        env.exec(r#"
            for _, case in ipairs({
                {'spell:19750', 101, 202, 19750},
                {'|cff00ff00|Hspell:53563:7|h[spell]|h|r', -303, 404, 53563},
            }) do
                local data = C_TooltipInfo.GetHyperlink(case[1], case[2], case[3])
                assert(data and data.id == case[4], 'wrapper values must not replace the parsed spell ID')
            end
        "#).unwrap();
    }

    #[cfg(modern_retail_api)]
    #[test]
    fn tooltip_hyperlink_r82_marker_priority_precedes_text_position() {
        let env = tooltip_full_env_helpers::load_full_env_without_post_load();
        env.exec(r#"
            -- R82 Q1: item is searched before currency, independent of location.
            local data = C_TooltipInfo.GetHyperlink('currency:1792:20 text item:6948:0:0:0:0:0:0:0:50:1:0:2:0:0:0:0:0::0')
            assert(data and data.type == Enum.TooltipDataType.Item and data.id == 6948,
                'the Hearthstone item must win over the earlier currency marker')
            GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
            GameTooltip:SetHyperlink('prefix spell:19750')
            local shown = GameTooltip:GetPrimaryTooltipData()
            assert(shown and shown.id == 19750, 'raw substring spell route missing')
        "#).unwrap();
    }

    #[cfg(modern_retail_api)]
    #[test]
    fn tooltip_hyperlink_r82_no_producer_markers_do_not_fall_through() {
        let env = tooltip_full_env_helpers::load_full_env_without_post_load();
        env.exec(r#"
            -- R82 Q1: these four markers call no producer; battlepet is not a branch.
            -- Check no fabricated populated data, not UNKNOWN native Lua miss arity.
            for _, tag in ipairs({'urlIndex', 'storecategory', 'perksactivity', 'initiativetask', 'battlepet', 'battle-pet'}) do
                local data = C_TooltipInfo.GetHyperlink(tag .. ':1')
                assert(not (type(data) == 'table' and data.lines and #data.lines > 0), tag .. ' invented rows')
            end
            -- R82 Q2/Q3: unit object lookup is UNKNOWN, not a player-name guess.
            local data = C_TooltipInfo.GetHyperlink('unit:Player-1-00000001')
            assert(not (type(data) == 'table' and data.lines and #data.lines > 0), 'unit rows are unmodelled')
        "#).unwrap();
    }
    #[cfg(modern_retail_api)]
    #[test]
    fn tooltip_hyperlink_r82_trade_returns_false() {
        let env = tooltip_full_env_helpers::load_full_env_without_post_load();
        env.exec(r#"
            -- R82 Q1: trade submits a request and returns false in the service.
            assert(C_TooltipInfo.GetHyperlink('trade:Player-1-00000001:2259:1') == false)
        "#).unwrap();
    }

    // The client tables of Forever have no artifact and none of its spells.
    #[cfg(not(feature = "client-wowforever"))]
    #[test]
    fn tooltip_hyperlink_r82_apower_rank_colour_uses_adjusted_bonus() {
        let env = tooltip_full_env_helpers::load_full_env_without_post_load();
        env.state().borrow_mut().hyperlink_tooltip.artifact_display.insert(41,
            wow_ui_sim::c_api::c_tooltip_info_hyperlink::inputs::ArtifactDisplay {
                normal_maximum: 3, rank_limit: 6, use_normal_maximum: false,
            });
        env.exec(r#"
            -- R82 Q3 apower: rank line type 0, followed by type-1 blank.
            -- Fixture row 41 is INFERRED 70391 data. No assertion of catalog text or catalog numeric values.
            GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
            for _, case in ipairs({{'apower:41:1:1', HIGHLIGHT_FONT_COLOR, 1, 3}, {'apower:41:2:1', INCREASE_STAT_COLOR, 1, 2}, {'apower:41:1:0', INCREASE_STAT_COLOR, 0, 2}, {'apower:41:1:2', INCREASE_STAT_COLOR, 2, 4}}) do
                GameTooltip:SetHyperlink(case[1])
                local data = GameTooltip:GetPrimaryTooltipData()
                assert(data and data.lines and data.lines[2], 'apower prefix missing')
                -- Preservation only: do not publish the old guessed Spell identity.
                assert(data.type == nil, 'apower identity remains UNKNOWN')
                assert(data.lines[1].type == 0 and data.lines[2].type == 0 and data.lines[3].type == 1)
                assert(data.lines[2].leftText == TOOLTIP_TALENT_RANK:format(case[3],case[4]), 'R82b rank operands')
                local colour = data.lines[2].leftColor
                assert(math.abs(colour.r-case[2].r)<0.005 and math.abs(colour.g-case[2].g)<0.005 and math.abs(colour.b-case[2].b)<0.005, 'bonus colour')
            end
        "#).unwrap();
    }

    // The client tables of Forever have no conduit and none of its spells.
    #[cfg(not(feature = "client-wowforever"))]
    #[test]
    fn tooltip_hyperlink_r82_conduit_clamps_rank_and_suppresses_soulbound() {
        let env = tooltip_full_env_helpers::load_full_env_without_post_load();
        env.exec(r#"
            -- R82 Q2/Q3 mode 1, signed clamp, descriptor prefix, no soulbound row.
            -- Fixture conduit 5 is INFERRED 70391 data, not native 70688 proof.
            for _, rank in ipairs({0,1,-1}) do
                GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
                GameTooltip:SetHyperlink('conduit:5:' .. rank)
                local data = GameTooltip:GetPrimaryTooltipData()
                assert(data and data.lines and #data.lines >= 3, 'conduit prefix missing')
                assert(data.lines[1].type == 0)
                local hasLevel = false
                for _, line in ipairs(data.lines) do
                    assert(line.leftText ~= ITEM_SOULBOUND, 'link mode must suppress soulbound')
                    if line.type == 31 then hasLevel = type(line.itemLevel) == 'number' end
                end
                assert(hasLevel, 'conduit item-level metadata missing')
            end
        "#).unwrap();
    }

    #[test]
    fn tooltip_hyperlink_r82_essence_uses_supplied_rank_spell_selection() {
        use wow_ui_sim::c_api::c_tooltip_info_hyperlink::inputs::EssenceSpells;
        let env = tooltip_full_env_helpers::load_full_env_without_post_load();
        env.state().borrow_mut().hyperlink_tooltip.essence_spells.insert((7,1), EssenceSpells {
            main_spell_id: 19750, passive_spell_id: 642,
            main_heading: "Supplied main power".into(), passive_heading: "Supplied passive power".into(),
        });
        env.exec(r#"
            -- R82 Q2/Q3 mode 2: identity and main/passive ordering, no source/next rank.
            GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
            GameTooltip:SetHyperlink('azessence:7:0')
            local data = GameTooltip:GetPrimaryTooltipData()
            assert(data and data.type == 8 and data.id == 7)
            assert(data.lines[1].leftText == 'Supplied main power')
            assert(data.lines[2].leftText == C_Spell.GetSpellName(19750))
            local passive
            for i,line in ipairs(data.lines) do
                if line.leftText == 'Supplied passive power' then passive = i end
            end
            assert(passive and passive > 2)
            assert(data.lines[passive+1].leftText == C_Spell.GetSpellName(642))
        "#).unwrap();
    }

    #[test]
    fn tooltip_hyperlink_r82_quest_shows_its_title_its_state_and_its_text() {
        let env = tooltip_full_env_helpers::load_full_env_without_post_load();
        let id = 89992;
        let text = "Bring the supplied text to the tooltip.".to_string();
        env.state().borrow_mut().quest_log_entries.objective_narratives.insert(id, text.clone());
        env.exec(&format!(r#"
            -- R82 Q3 quest prefix: a supplied quest without objectives.
            A_Admin.SetQuestLogEntry({id}, 'Supplied hyperlink quest', false)
            GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
            GameTooltip:SetHyperlink('quest:{id}')
            local data = GameTooltip:GetPrimaryTooltipData()
            assert(data and data.type == 23 and data.id == {id})
            -- Clean room answer 681-8.
            local wanted = {{ 'Supplied hyperlink quest', QUEST_TOOLTIP_ACTIVE, ' ', '{text}' }}
            assert(#data.lines == #wanted, #data.lines)
            for index, line in ipairs(data.lines) do
                assert(line.type == 0 and line.leftText == wanted[index], line.leftText)
            end
            local function has_color(line, color)
                return line.leftColor:GenerateHexColor() == color:GenerateHexColor()
            end
            assert(has_color(data.lines[2], FRIENDLY_STATUS_COLOR))
            assert(has_color(data.lines[4], HIGHLIGHT_FONT_COLOR) and data.lines[4].wrapText)

            local function objective(text, optional)
                return {{ text = text, type = 'event', finished = false, numFulfilled = 0, numRequired = 1,
                    optional = optional }}
            end
            A_Admin.SetQuestObjectives({id}, {{ objective('Find the gate'), objective('Ring the bell', true) }})
            local lines = C_TooltipInfo.GetHyperlink('quest:{id}').lines
            assert(lines[#lines - 1].leftText == ' - Find the gate', lines[#lines - 1].leftText)
            local optional = OPTIONAL_QUEST_OBJECTIVE_DESCRIPTION:format('Ring the bell')
            assert(lines[#lines].leftText == ' - ' .. optional, lines[#lines].leftText)
            assert(C_QuestLog.GetQuestObjectives({id})[2].text == optional and not C_QuestLog.IsComplete({id}))
            local done = objective('Find the gate')
            done.finished, done.numFulfilled = true, 1
            A_Admin.SetQuestObjectives({id}, {{ done, objective('Ring the bell', true) }})
            assert(C_QuestLog.IsComplete({id}), 'an optional objective does not hold the quest')
        "#)).unwrap();
    }

    #[cfg(feature = "client-retail")]
    #[test]
    fn tooltip_hyperlink_r82_pvptal_uses_primary_spell_without_annotation() {
        use wow_ui_sim::c_api::c_tooltip_info_pvp_talent::PvpTalentTooltipRecord;
        let env = tooltip_full_env_helpers::load_full_env_without_post_load();
        env.state().borrow_mut().pvp_talent_tooltip.catalog.insert(9001,PvpTalentTooltipRecord {
            spell_id:19750, overrides_spell_id:1459, level_required:99,
            grant_rejected_by_item:true, ..Default::default()
        });
        env.exec(r#"
            -- R82 Q2/Q3: primary row spell, secondaryFlag=true suppresses annotation.
            GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
            GameTooltip:SetHyperlink('pvptal:9001')
            local data = GameTooltip:GetPrimaryTooltipData()
            local spell = C_TooltipInfo.GetHyperlink('spell:19750')
            assert(data and data.id == 19750 and #data.lines == #spell.lines)
            for i,line in ipairs(data.lines) do
                assert(line.leftText == spell.lines[i].leftText)
            end
        "#).unwrap();
    }

}

#[test]
fn tooltip_hyperlink_r82_parses_item_request_fields_without_owned_identity() {
    use wow_ui_sim::c_api::c_tooltip_info_hyperlink::parse::{HyperlinkRequest, parse};
    // R82 Q2 item layout and separate wrapper fields; no semantic names inferred.
    let text = "item:25:11:12:13:14:15:16:17:50:2:0:3:2:5809:5810:2:9:70:10:80:2:101:102:1:103:0:Player-1-ABC:99";
    let HyperlinkRequest::Item(request) = parse(text, Some(21), Some(22), true, 7).unwrap() else {
        panic!("item request");
    };
    assert_eq!(request.link.descriptor.item_id, 25);
    assert_eq!(request.link.enchant_id, 11);
    assert_eq!(request.link.socket_item_ids, [12, 13, 14]);
    assert_eq!(request.link.fourth_gem_scalar, 15);
    assert_eq!(request.link.link_level, 50);
    assert_eq!(request.link.request_context, 2);
    assert_eq!(request.link.upgrade_mask, 0);
    let bonus = request.link.descriptor.bonus_context.unwrap();
    assert_eq!(bonus.creation_context, 3);
    assert_eq!(bonus.bonus_list_ids, [5809, 5810]);
    assert_eq!(
        request
            .link
            .descriptor
            .modifiers
            .iter()
            .map(|m| (m.key, m.value))
            .collect::<Vec<_>>(),
        [(9, 70), (10, 80)]
    );
    assert_eq!(
        request.link.socket_bonus_groups,
        [vec![101, 102], vec![103], vec![]]
    );
    assert_eq!(request.link.crafter_guid, "Player-1-ABC");
    assert_eq!(request.link.trailing_scalar, 99);
    assert_eq!(
        (
            request.optional_arg1,
            request.optional_arg2,
            request.hide_vendor_price
        ),
        (21, 22, true)
    );
    let HyperlinkRequest::Item(default) = parse(text, None, None, false, 7).unwrap() else {
        panic!("default item");
    };
    assert_eq!((default.optional_arg1, default.optional_arg2), (0, 7));
}

#[test]
fn tooltip_hyperlink_r82_spell_difficulty_is_not_rank() {
    use wow_ui_sim::c_api::c_tooltip_info_hyperlink::parse::{HyperlinkRequest, parse};
    // R82 Q2: mode 0, link, no ordinary overrides, difficulty -1 by default.
    for (text, difficulty) in [
        ("spell:19750", -1),
        ("|cff00ff00|Hspell:19750:23|h[spell]|h|r", 23),
    ] {
        let HyperlinkRequest::Spell(request) = parse(text, Some(31), Some(32), false, 9).unwrap()
        else {
            panic!("spell request");
        };
        assert_eq!(request.spell_id, 19750);
        assert_eq!(request.difficulty, difficulty);
        assert_eq!(request.mode, 0);
        assert!(request.is_link);
        assert!(!request.resolve_overrides);
        assert_eq!((request.optional_arg1, request.optional_arg2), (31, 32));
    }
}

#[test]
fn tooltip_hyperlink_r82_rank_inputs_and_marker_inventory() {
    use wow_ui_sim::c_api::c_tooltip_info_hyperlink::parse::{
        HyperlinkRequest, MARKERS, Marker, parse,
    };
    // R82 Q1: exactly 22 routes. Neither battle-pet spelling is in this chain.
    assert_eq!(MARKERS.len(), 22);
    assert!(parse("battlepet:1", None, None, false, 0).is_none());
    assert!(parse("battle-pet:1", None, None, false, 0).is_none());
    for (marker, tag) in MARKERS {
        let suffix = match marker {
            Marker::Item => "25:0:0:0:0:0:0:0:50:1:0:2:0:0:0:0:0::0",
            Marker::Trade => "Player-1-1:2:3",
            // R82 Q1 VERIFIED (70688): `keystone` carries eight scalars.
            Marker::Keystone => "1:2:3:4:5:6:7:8",
            _ => "1:2:3",
        };
        assert!(
            parse(&format!("prefix {tag}{suffix}"), None, None, false, 0).is_some(),
            "{tag}"
        );
    }
    // R82 Q2: essence rank is unsigned, conduit rank is signed-clamped.
    assert_eq!(
        parse("azessence:1:-1", None, None, false, 0),
        Some(HyperlinkRequest::AzeriteEssence {
            id: 1,
            rank: u32::MAX
        })
    );
    assert_eq!(
        parse("conduit:1:-1", None, None, false, 0),
        Some(HyperlinkRequest::Conduit { id: 1, rank: 1 })
    );
    assert_eq!(
        parse("apower:41:258:259", None, None, false, 0),
        Some(HyperlinkRequest::ArtifactPower {
            id: 41,
            base: 2,
            total: 3
        })
    );
}

#[test]
fn tooltip_hyperlink_r82b_artifact_display_math_uses_explicit_context() {
    use wow_ui_sim::c_api::c_tooltip_info_hyperlink::{
        inputs::ArtifactDisplay, parse::artifact_ranks,
    };
    let mut display = ArtifactDisplay {
        normal_maximum: 3,
        rank_limit: 6,
        use_normal_maximum: false,
    };
    // R82b: zero displays zero but looks up rank 1. Max adjusts by total-base.
    let ranks = artifact_ranks(0, 0, 0, &display);
    assert_eq!(
        (
            ranks.displayed_total,
            ranks.lookup_rank,
            ranks.displayed_maximum
        ),
        (0, 1, 3)
    );
    let ranks = artifact_ranks(0, 1, 3, &display);
    assert_eq!(
        (
            ranks.displayed_total,
            ranks.displayed_maximum,
            ranks.adjusted_bonus
        ),
        (3, 5, 2)
    );
    assert_eq!(artifact_ranks(0, 0, 8, &display).displayed_maximum, 6);
    assert_eq!(artifact_ranks(64, 0, 8, &display).displayed_total, 1);
    assert_eq!(artifact_ranks(16, 1, 2, &display).adjusted_bonus, 0);
    assert_eq!(artifact_ranks(16, 2, 1, &display).adjusted_bonus, u32::MAX);
    display.use_normal_maximum = true;
    assert_eq!(artifact_ranks(0, 1, 3, &display).displayed_maximum, 3);
}

tooltip_selection_getters_fixture! {
    #[cfg(modern_retail_api)]
    #[test]
    fn tooltip_hyperlink_achievement_unknown_guid_omits_retrieving_data() {
        let env = tooltip_full_env_helpers::load_full_env_without_post_load();
        // Retail seeds ids 8/6 (Level 30/10); Forever seeds only its Camelot
        // CHALLENGES catalog (776 Explore Elwynn Forest, 684 Conqueror of the
        // Lair), so unknown Retail ids miss there. Keep the Retail links and
        // use real Forever catalog ids on WowForever.
        let lua = if wow_ui_sim::client_profile::ACTIVE
            == wow_ui_sim::client_profile::ClientProfile::WowForever
        {
            ACHIEVEMENT_UNKNOWN_GUID_FOREVER_LUA
        } else {
            ACHIEVEMENT_UNKNOWN_GUID_LUA
        };
        env.exec(lua).unwrap();
    }
}

#[cfg(modern_retail_api)]
const ACHIEVEMENT_UNKNOWN_GUID_LUA: &str = r#"
    for _, link in ipairs({
        'achievement:8:7654321:0:0:0:0:0:0:0',
        'achievement:8:0:0:0:0:0:0:0:0',
        'achievement:6:7654321:1:3:7:2026:0:0:0',
    }) do
        local data = C_TooltipInfo.GetHyperlink(link)
        assert(data and data.lines and #data.lines >= 1, link)
        for _, line in ipairs(data.lines) do
            assert(line.leftText ~= RETRIEVING_DATA, link)
        end
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        GameTooltip:SetHyperlink(link)
        assert(GameTooltip:IsVisible(), link)
        for i = 1, GameTooltip:NumLines() do
            assert(_G['GameTooltipTextLeft' .. i]:GetText() ~= RETRIEVING_DATA, link)
        end
    end
"#;

#[cfg(modern_retail_api)]
const ACHIEVEMENT_UNKNOWN_GUID_FOREVER_LUA: &str = r#"
    for _, case in ipairs({
        {'achievement:776:7654321:0:0:0:0:0:0:0', 776, 'Explore Elwynn Forest'},
        {'achievement:776:0:0:0:0:0:0:0:0', 776, 'Explore Elwynn Forest'},
        {'achievement:684:7654321:1:3:7:2026:0:0:0', 684, 'Conqueror of the Lair'},
    }) do
        local link, id, title = case[1], case[2], case[3]
        local data = C_TooltipInfo.GetHyperlink(link)
        assert(data and data.lines and #data.lines >= 1, link .. ': tooltip payload missing')
        assert(data.id == id, link .. ': tooltip id must be ' .. id .. ', got ' .. tostring(data.id))
        assert(data.lines[1].leftText == title, link .. ': payload title must be ' .. title .. ', got ' .. tostring(data.lines[1].leftText))
        for _, line in ipairs(data.lines) do
            assert(line.leftText ~= RETRIEVING_DATA, link .. ': payload must omit RETRIEVING_DATA')
        end
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        GameTooltip:SetHyperlink(link)
        assert(GameTooltip:IsVisible(), link .. ': widget must be visible')
        assert(_G['GameTooltipTextLeft1']:GetText() == title, link .. ': widget title must be ' .. title .. ', got ' .. tostring(_G['GameTooltipTextLeft1']:GetText()))
        for i = 1, GameTooltip:NumLines() do
            assert(_G['GameTooltipTextLeft' .. i]:GetText() ~= RETRIEVING_DATA, link .. ': widget line ' .. i .. ' must omit RETRIEVING_DATA')
        end
    end
"#;
