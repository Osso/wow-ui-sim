//! UI-fix-84: Retail ordinary item tooltips publish the trigger-0 `Use:`
//! line for stocked consumables, with the live bind location substituted
//! for `$z`, exactly once across the bag and toy routes.
//!
//! Evidence: audit retail-visible-ui-65 REPORT §1 (VERIFIED through the
//! original `GameTooltip` setters at `3b19d7fe71`); native reply
//! (2026-12-12) VERIFIED Retail 70688 tooltip callers select the first
//! nonzero SpellID with TriggerType 0, DB2 6948 -> 8690 with a literal
//! `$z`, and a separate `QueryToyTooltip` path from the ordinary item
//! request. Label/colour/placement and the `$z` destination are INFERRED
//! (existing Forever composition), pending native evidence.
//!
//! Original consumer: `Blizzard_SharedXMLGame/Tooltip/TooltipDataHandler.lua`
//! `SetBagItem = "GetBagItem"` / `SetItemByID = "GetItemByID"`, rendered by
//! `GameTooltipDataMixin` in `Blizzard_GameTooltip/Mainline/GameTooltip.lua`.
#![cfg(all(feature = "gui", feature = "client-retail"))]

#[path = "tooltip_full_env_helpers.rs"]
mod tooltip_full_env_helpers;

use tooltip_full_env_helpers::setup_full_env;
use wow_ui_sim::lua_api::state::ToyData;

const HELPERS: &str = r#"
    local function linesOf(tip)
        local data = assert(tip:GetPrimaryTooltipData(), 'tooltip data must publish')
        local texts = {}
        for index, line in ipairs(data.lines) do
            texts[index] = line.leftText
            assert(line.leftText ~= 'No description available.',
                'no generic placeholder line may publish')
        end
        return data, texts
    end

    local function countUseLines(texts, description)
        local count = 0
        for _, text in ipairs(texts) do
            if text == 'Use: ' .. description then
                count = count + 1
            end
        end
        return count
    end

    local function countPlainLines(texts, description)
        local count = 0
        for _, text in ipairs(texts) do
            if text == description then
                count = count + 1
            end
        end
        return count
    end

    local function joined(texts)
        return table.concat(texts, ' | ')
    end
"#;

const SECOND_SENTENCE: &str =
    "Speak to an Innkeeper in a different place to change your home location.";

fn expected_description(bind_location: &str) -> String {
    format!("Returns you to {bind_location}. {SECOND_SENTENCE}")
}

fn seed_collected_hearthstone_toy(env: &wow_ui_sim::lua_api::WowLuaEnv) {
    env.state().borrow_mut().world.toys.push(ToyData {
        item_id: 6948,
        name: "Hearthstone".to_string(),
        icon: 134414,
        is_collected: true,
        is_usable: true,
    });
}

#[test]
fn retail_bag_and_by_id_item_tooltips_publish_one_live_use_line_at_two_bind_locations() {
    let env = setup_full_env();
    env.exec(HELPERS).unwrap();
    for bind_location in ["Stormwind City", "Razor Hill"] {
        let description = expected_description(bind_location);
        env.exec(&format!(
            r#"
            A_Admin.SetBindLocation({bind_location:?})
            assert(GetBindLocation() == {bind_location:?}, 'live bind location must apply')
            A_Admin.ClearBags()
            A_Admin.AddBagItem(0, 1, 6948, 1)
            GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')

            GameTooltip:SetBagItem(0, 1)
            local _, bagTexts = linesOf(GameTooltip)
            assert(countUseLines(bagTexts, {description:?}) == 1,
                'bag route must publish exactly one live Use line: ' .. joined(bagTexts))
            assert(countPlainLines(bagTexts, {description:?}) == 0,
                'bag route must not also publish the bare description: ' .. joined(bagTexts))

            GameTooltip:SetItemByID(6948)
            local _, byIdTexts = linesOf(GameTooltip)
            assert(countUseLines(byIdTexts, {description:?}) == 1,
                'by-ID route must publish exactly one live Use line: ' .. joined(byIdTexts))
            "#
        ))
        .unwrap();
    }
}

#[test]
fn retail_toy_route_publishes_the_use_description_exactly_once() {
    let env = setup_full_env();
    env.exec(HELPERS).unwrap();
    let description = expected_description("Stormwind City");
    env.exec(&format!(
        r#"
        assert(GetBindLocation() == 'Stormwind City', 'default bind location')
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')

        GameTooltip:SetToyByItemID(6948)
        local toyData, toyTexts = linesOf(GameTooltip)
        assert(toyData.id == 6948, 'toy route identity')
        local occurrences = countUseLines(toyTexts, {description:?})
            + countPlainLines(toyTexts, {description:?})
        assert(occurrences == 1,
            'toy route must publish the description exactly once: ' .. joined(toyTexts))
        assert(toyTexts[#toyTexts] == 'Use: ' .. {description:?}
            or toyTexts[#toyTexts] == {description:?},
            'toy route keeps its description as the closing line: ' .. joined(toyTexts))
        "#
    ))
    .unwrap();
}

#[test]
fn retail_collected_toy_tooltip_keeps_its_distinct_toy_text() {
    let env = setup_full_env();
    seed_collected_hearthstone_toy(&env);
    env.exec(HELPERS).unwrap();
    let description = expected_description("Stormwind City");
    env.exec(&format!(
        r#"
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
        GameTooltip:SetToyByItemID(6948)
        local data, texts = linesOf(GameTooltip)
        assert(data.type == 19,
            'collected toy route keeps toy type 19: ' .. tostring(data.type))
        assert(texts[1] == 'Hearthstone', 'collected toy name line: ' .. joined(texts))
        assert(countPlainLines(texts, {description:?}) == 1,
            'collected toy effect line must keep the bare description: ' .. joined(texts))
        assert(countUseLines(texts, {description:?}) == 0,
            'collected toy route must not gain the ordinary Use label: ' .. joined(texts))
        "#
    ))
    .unwrap();
}

#[test]
fn retail_nonuse_and_empty_description_items_publish_no_use_line() {
    let env = setup_full_env();
    env.exec(HELPERS).unwrap();
    env.exec(
        r#"
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0, 1, 7005, 1)
        A_Admin.AddBagItem(0, 2, 159, 1)
        GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')

        for _, itemID in ipairs({7005, 159}) do
            GameTooltip:SetItemByID(itemID)
            local data, texts = linesOf(GameTooltip)
            for _, text in ipairs(texts) do
                assert(not text:find('Use:', 1, true),
                    'item ' .. itemID .. ' must not publish a Use line: ' .. joined(texts))
            end
            assert(data.id == itemID, 'item identity ' .. itemID)
        end

        GameTooltip:SetBagItem(0, 1)
        local _, knifeTexts = linesOf(GameTooltip)
        for _, text in ipairs(knifeTexts) do
            assert(not text:find('Use:', 1, true),
                'bag route for 7005 must not publish a Use line: ' .. joined(knifeTexts))
        end
        "#,
    )
    .unwrap();
}

#[test]
fn retail_hearthstone_spell_description_substitutes_the_live_bind_location() {
    let env = setup_full_env();
    for bind_location in ["Stormwind City", "Razor Hill"] {
        let expected = expected_description(bind_location);
        let description: String = env
            .eval(&format!(
                r#"
                A_Admin.SetBindLocation({bind_location:?})
                return C_Spell.GetSpellDescription(8690)
                "#
            ))
            .unwrap();
        assert_eq!(description, expected, "live $z substitution");
        assert!(
            !description.contains("$z") && !description.contains("to z."),
            "template token must not leak: {description}"
        );
    }
}
