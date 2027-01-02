//! The duration, specialization, level, profession, disenchant, PvP level, socket, random enchantment
//! and legacy rows of an item tooltip. See `docs/specs/tooltip-item-condition-rows.md`.
#![cfg(modern_retail_api)]

use wow_ui_sim::lua_api::WowLuaEnv;

const HELPERS: &str = r#"
    function item(id) return C_TooltipInfo.GetItemByID(id) end
    function link(text) return C_TooltipInfo.GetHyperlink("item:" .. text) end
    function find(data, text)
        for index, line in ipairs(data.lines) do
            if line.leftText == text then return index, line end
        end
    end
    function expectRow(data, text, color, lineType)
        local index, line = find(data, text)
        assert(index, "no row " .. text)
        local shown = {line.leftColor:GetRGB()}
        for channel, value in ipairs({color:GetRGB()}) do -- a row has 8 bits for a channel
            assert(math.abs(shown[channel] - value) < 1 / 255, "color of " .. text)
        end
        assert(line.type == (lineType or 0), "type of " .. text)
        return index, line
    end
    function expectNone(data, text) assert(not find(data, text), "row " .. text) end
"#;

fn env() -> WowLuaEnv {
    let env = crate::common::env_with_tooltip_data();
    env.exec(HELPERS).unwrap();
    env
}

fn check(body: &str) {
    env().exec(body).unwrap();
}

#[test]
fn an_item_with_a_limited_time_shows_its_duration() {
    let (item, minutes) = if cfg!(feature = "client-wowforever") {
        (1164, 5)
    } else {
        (4986, 30)
    };
    check(&format!(
        r#"
        expectRow(item({item}), ITEM_DURATION_MIN:format({minutes}), HIGHLIGHT_FONT_COLOR)
        for _, line in ipairs(item(6948).lines) do assert(not line.leftText:find("^Duration")) end
    "#
    ));
}

#[cfg(feature = "retail-12-0-5")]
#[test]
fn an_artifact_names_its_specialization_to_another_one() {
    const RETRIBUTION_INDEX: i32 = 3;
    let env = env();
    env.exec(
        r#"
        ashbringer = 120978
        text = ITEM_REQ_SPECIALIZATION:format("Retribution")
        local _, line = expectRow(item(ashbringer), text, RED_FONT_COLOR, 43)
        assert(line.requirementType == 13 and line.usable == false and line.specID == 70)
    "#,
    )
    .unwrap();
    env.state().borrow_mut().player.active_spec_index = RETRIBUTION_INDEX;
    env.exec("expectNone(item(ashbringer), text)").unwrap();
}

#[cfg(feature = "retail-12-0-5")]
#[test]
fn a_level_that_the_player_has_stays_only_on_an_item_that_he_can_give_away() {
    check(
        r#"
        expectNone(item(19019), ITEM_MIN_LEVEL:format(25))
        local _, line = expectRow(item(52306), ITEM_MIN_LEVEL:format(29), HIGHLIGHT_FONT_COLOR, 43)
        assert(line.requirementType == 5 and line.level == 29 and line.maxLevel == nil)
    "#,
    );
}

#[cfg(feature = "retail-12-0-5")]
#[test]
fn an_heirloom_shows_the_levels_that_it_scales_with() {
    check(
        r#"
        local function shows(data, current)
            local text = ITEM_LEVEL_RANGE_CURRENT:format(1, 29, current)
            local _, line = expectRow(data, text, HIGHLIGHT_FONT_COLOR, 43)
            assert(line.requirementType == 5 and line.level == 1 and line.maxLevel == 29)
        end
        shows(item(93860), UnitLevel("player"))
        shows(link("93860::::::::20"), 20)
        shows(link("93860::::::::90"), 29)
        shows(link("93860::::::::20::::0:1:9:33"), 33)
    "#,
    );
}

/// Jewelcrafting is not a profession of the simulator, but PTR has a list of skills.
#[cfg(feature = "client-ptr")]
#[test]
fn only_a_player_with_the_profession_sees_what_it_makes_of_the_item() {
    check(
        r#"
        local JEWELCRAFTING = 755
        expectNone(item(2770), ITEM_PROSPECTABLE)
        A_Admin.SetSkillLines({{skillID = JEWELCRAFTING, name = "Jewelcrafting", rank = 1, maxRank = 75}})
        expectRow(item(2770), ITEM_PROSPECTABLE, HIGHLIGHT_FONT_COLOR)
        expectNone(item(6948), ITEM_PROSPECTABLE)
    "#,
    );
}

#[test]
fn a_waiting_disenchant_spell_marks_the_items_that_it_takes() {
    let item = if cfg!(feature = "client-wowforever") {
        763
    } else {
        221_125
    };
    check(&format!(
        r#"
        local DISENCHANT, MAGIC_ITEM = 13262, {item}
        expectNone(item(MAGIC_ITEM), ITEM_DISENCHANT_ANY_SKILL)
        A_Admin.LearnSpell(DISENCHANT)
        CastSpellByID(DISENCHANT)
        assert(SpellIsTargeting())
        expectRow(item(MAGIC_ITEM), ITEM_DISENCHANT_ANY_SKILL, CONTEXT_FEEDBACK_COLOR)
        expectRow(item(6948), ITEM_DISENCHANT_NOT_DISENCHANTABLE, RED_FONT_COLOR, 41)
        SpellStopTargeting()
        expectNone(item(6948), ITEM_DISENCHANT_NOT_DISENCHANTABLE)
    "#
    ));
}

#[cfg(feature = "retail-12-0-5")]
#[test]
fn a_bonus_list_for_pvp_shows_the_item_level_there() {
    check(
        r#"
        local data = link("6948::::::::1::::1:8976")
        local index, line = expectRow(data, PVP_ITEM_LEVEL_TOOLTIP:format(72), CreateColor(0, 1, 0))
        assert(line.wrapText and data.lines[index + 1].leftText == " " and data.lines[index + 1].type == 1)
        expectNone(item(6948), line.leftText)
    "#,
    );
}

#[cfg(feature = "retail-12-0-5")]
#[test]
fn only_an_owned_item_offers_its_sockets() {
    check(
        r#"
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0, 1, 21846, 1)
        expectRow(C_TooltipInfo.GetBagItem(0, 1), ITEM_SOCKETABLE, CreateColor(0, 1, 0))
        expectNone(item(21846), ITEM_SOCKETABLE)
    "#,
    );
}

#[test]
fn random_stats_are_open_until_a_copy_has_them() {
    let (item, copies) = if cfg!(feature = "client-wowforever") {
        (280_306, "")
    } else {
        (
            52_306,
            r#"expectRow(link("52306::::::::1::::1:3407"), ITEM_RANDOM_ENCHANT, CreateColor(0, 1, 0))"#,
        )
    };
    check(&format!(
        r#"
        expectRow(item({item}), ITEM_RANDOM_ENCHANT, CreateColor(0, 1, 0))
        expectNone(link("{item}::::::::1"), ITEM_RANDOM_ENCHANT)
        {copies}
    "#
    ));
}

#[cfg(feature = "retail-12-0-5")]
#[test]
fn an_old_item_says_that_its_effects_are_inactive() {
    check(
        r#"
        local _, line = expectRow(item(19951), ITEM_LEGACY_INACTIVE_EFFECTS, ITEM_WOW_TOKEN_COLOR)
        assert(line.wrapText)
        expectNone(item(6948), ITEM_LEGACY_INACTIVE_EFFECTS)
    "#,
    );
}

/// The player is a Protection paladin. Only an item of a quest names the specializations.
#[cfg(feature = "retail-12-0-5")]
#[test]
fn a_quest_item_names_the_other_specializations_that_it_is_for() {
    check(
        r#"
        local QUEST = 99001
        A_Admin.SetQuestLogEntry(QUEST, "Reward", false)
        local function reward(id)
            A_Admin.SetQuestLogRewardItems(QUEST, {{itemID = id, name = "x", texture = "t", count = 1, quality = 1, isUsable = true}})
            return C_TooltipInfo.GetQuestLogItem("reward", 1, QUEST)
        end
        local function shows(id, text)
            local data = reward(id)
            local index, line = expectRow(data, text, NORMAL_FONT_COLOR)
            assert(line.wrapText and data.lines[index - 1].leftText == " " and data.lines[index - 1].type == 1)
            expectNone(item(id), text)
        end
        shows(25, FOR_SPECIALIZATION:format("Holy"))
        shows(647, FOR_OR_SPECIALIZATIONS:format("Holy", "Retribution"))
        for _, line in ipairs(reward(36).lines) do assert(not line.leftText:find("specialization")) end
    "#,
    );
}
