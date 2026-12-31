//! `C_TooltipInfo.GetTraitEntry`: VERIFIED on Retail, INFERRED on PTR and Forever (clean room answer 401).
//! See `docs/specs/tooltip-spell-composition.md`.
#![cfg(modern_retail_api)]

use crate::common::env_with_tooltip_data;
use wow_ui_sim::lua_api::WowLuaEnv;

/// `Trait(entry, rank)` and `Spell(id)` give the lines of the data as texts; the color is that of the left text.
const LINES_LUA: &str = r#"
    local function texts(data)
        assert(data.type == Enum.TooltipDataType.Spell)
        local lines = {}
        for index, line in ipairs(data.lines) do
            local color = 'none'
            local left = line.leftColor
            if left then color = ('%.2f %.2f %.2f'):format(left.r, left.g, left.b) end
            lines[index] = table.concat({
                line.type, tostring(line.leftText), tostring(line.rightText), tostring(line.wrapText), color
            }, '|')
        end
        return lines
    end
    function Trait(entryID, rank) return texts(C_TooltipInfo.GetTraitEntry(entryID, rank)) end
    function Spell(spellID) return texts(C_TooltipInfo.GetSpellByID(spellID)) end
    function AssertSame(found, expected)
        found, expected = table.concat(found, '\n'), table.concat(expected, '\n')
        assert(found == expected, 'found:\n' .. found .. '\nexpected:\n' .. expected)
    end
    function WithoutName(spellID)
        local lines = Spell(spellID)
        assert(table.remove(lines, 1):find(C_Spell.GetSpellName(spellID), 1, true))
        return lines
    end
"#;

fn env() -> WowLuaEnv {
    let env = env_with_tooltip_data();
    env.exec(LINES_LUA).unwrap();
    env
}

fn has_lines_of_spell(env: &WowLuaEnv, entry_id: u32, spell_id: u32) {
    env.exec(&format!(
        "AssertSame(Trait({entry_id}, 1), WithoutName({spell_id}))"
    ))
    .unwrap();
}

/// The one line of a trait without a spell.
fn has_only_the_text(env: &WowLuaEnv, entry_id: u32, text: &str) {
    env.exec(&format!(
        r#"
        local data = C_TooltipInfo.GetTraitEntry({entry_id}, 1)
        assert(data.type == nil and data.id == nil, data.type)
        local lines = data.lines
        assert(#lines == 1, #lines)
        local line = lines[1]
        assert(line.type == 0 and line.wrapText == true and line.leftText == {text:?}, line.leftText)
        assert((line.rightText or '') == '')
        local color = line.leftColor
        assert(('%.2f %.2f %.2f'):format(color.r, color.g, color.b) == '1.00 0.82 0.00')
        "#
    ))
    .unwrap();
}

#[cfg(not(feature = "client-wowforever"))]
mod retail {
    use super::{env, has_lines_of_spell, has_only_the_text};

    /// Blessed Hammer in the place of Crusader Strike.
    #[test]
    fn an_active_trait_has_the_replaced_spell_and_the_rows_of_its_spell() {
        env()
            .exec(
                r#"
                local lines = Trait(102430, 1)
                local replaced = table.remove(lines, 1)
                local text = REPLACES_SPELL:format(C_Spell.GetSpellName(35395))
                assert(replaced:find('0|' .. text .. '|', 1, true) == 1, replaced)
                AssertSame(lines, WithoutName(204019))
                assert(lines[1]:find(' Mana', 1, true), lines[1])
                "#,
            )
            .unwrap();
    }

    #[test]
    fn a_passive_trait_has_an_empty_entry_and_the_passive_line() {
        env()
            .exec(
                r#"
            local found, spell = Trait(102433, 2), WithoutName(391142)
            table.remove(found)
            table.remove(spell)
            AssertSame(found, spell)
            local lines = C_TooltipInfo.GetTraitEntry(102433).lines
            assert(#lines == 3, #lines)
            assert(lines[1].leftText == '' and lines[1].rightText == '')
            assert(lines[2].type == 33 and lines[2].leftText == SPELL_PASSIVE)
            assert(lines[3].type == 34 and lines[3].wrapText)
            "#,
            )
            .unwrap();
    }

    #[test]
    fn the_visible_spell_is_before_the_spell() {
        has_lines_of_spell(&env(), 102_568, 216_331);
    }

    /// Holy Armaments, whose text has the names and the texts of two other spells.
    #[test]
    fn the_text_of_the_definition_replaces_only_the_description() {
        env()
            .exec(
                r#"
                local lines, spell = Trait(117882, 1), WithoutName(432459)
                local own = table.remove(lines)
                table.remove(spell)
                AssertSame(lines, spell)
                assert(own:find('34|Will the Light to coalesce', 1, true) == 1, own)
                for spellID, words in pairs({ [432496] = 'gain an absorb shield for 15.0% of', [432502] = 'have a chance to deal ' }) do
                    local name = own:find('|cffffffff' .. C_Spell.GetSpellName(spellID) .. '|r: ', 1, true)
                    assert(name and own:find(words, name, true), own)
                end
                assert(not own:find('$@spell', 1, true), own)
                "#,
            )
            .unwrap();
    }

    /// Zealot's Paragon. A missing rank, 0 and a negative rank are the rank 1.
    #[test]
    fn the_rank_changes_only_the_amounts_of_the_description() {
        env()
            .exec(
                r#"
                local first, second = Trait(102433, 1), Trait(102433, 2)
                AssertSame(Trait(102433), first)
                AssertSame(Trait(102433, 0), first)
                AssertSame(Trait(102433, -1), first)
                AssertSame(Trait(102433, 3), second)
                local low, high = table.remove(first), table.remove(second)
                assert(low:find('34|', 1, true) == 1 and low:find('deal 5% additional damage', 1, true), low)
                assert(high:find('34|', 1, true) == 1 and high:find('deal 10% additional damage', 1, true), high)
                AssertSame(first, second)
                assert(#first == 2, 'the rows of the spell stay')
                "#,
            )
            .unwrap();
    }

    #[test]
    fn the_description_of_a_trait_has_the_amounts_of_its_rank() {
        env()
            .exec(
                r#"
                local text = C_Traits.GetTraitDescription
                assert(text(102433, 1):find('deal 5% additional damage', 1, true), text(102433, 1))
                assert(text(102433, 2):find('deal 10% additional damage', 1, true), text(102433, 2))
                assert(text(102433, 0) == text(102433, 1))
                assert(not pcall(text, 102433, -1) and not pcall(text, 102433))
                "#,
            )
            .unwrap();
    }

    /// Zealot's Paragon, node 81471 of the Protection tree.
    #[test]
    fn the_tooltip_of_a_spell_has_the_committed_rank_of_its_talent() {
        env()
            .exec(
                r#"
                local function check(percent)
                    local lines, part = Spell(391142), ('deal %d%% additional damage'):format(percent)
                    assert(lines[#lines]:find(part, 1, true), lines[#lines])
                    local text = C_Spell.GetSpellDescription(391142)
                    assert(text:find('deal 10% additional damage', 1, true), text)
                end
                A_Admin.SetPlayerClass(2)
                A_Admin.SetSpec(2)
                check(10)
                A_Admin.SetTalentRank(81471, 1)
                check(10)
                assert(C_Traits.CommitConfig(C_ClassTalents.GetActiveConfigID()))
                check(5)
                "#,
            )
            .unwrap();
    }

    /// The definition of 102568 has the spell 394088 and the visible spell 216331.
    #[test]
    fn the_description_of_a_trait_is_that_of_its_spell_or_its_own_text() {
        env()
            .exec(
                r#"
                local found = C_Traits.GetTraitDescription(102568, 1)
                assert(found == C_Spell.GetSpellDescription(394088), found)
                assert(found ~= C_Spell.GetSpellDescription(216331), found)
                local own = C_Traits.GetTraitDescription(117882, 1)
                assert(own:find('Will the Light to coalesce', 1, true) == 1 and not own:find('$', 1, true), own)
                "#,
            )
            .unwrap();
    }

    /// The text of 96281, spell 390236, names a variable that the client data does not have. VERIFIED (answer 383): the
    /// trait keeps the token, and the spell getter has no text.
    #[test]
    fn a_trait_keeps_a_token_without_a_value() {
        env()
            .exec(
                r#"
                local text = C_Traits.GetTraitDescription(96281, 1)
                assert(text:find('they explode in viscera dealing $<damage> Shadow damage', 1, true), text)
                assert((C_Spell.GetSpellDescription(390236) or '') == '')
                "#,
            )
            .unwrap();
    }

    /// The stock Lua reads the type of the data for its callbacks.
    #[test]
    fn the_stock_tooltip_shows_data_without_a_type() {
        env()
            .exec(
                r#"
                GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')
                GameTooltip:SetText('Title')
                GameTooltip:AppendInfo('GetTraitEntry', 24464, 1)
                assert(GameTooltip:NumLines() == 2 and GameTooltip:IsShown())
                assert((TooltipUtil.GetDisplayedSpell(GameTooltip)) == nil)
                "#,
            )
            .unwrap();
    }

    #[test]
    fn a_trait_without_a_spell_has_one_line() {
        let env = env();
        let text = "Gain 5% Breakthrough chance with Potion Experimentation.";
        has_only_the_text(&env, 24_464, text);
        has_only_the_text(&env, 117_591, "");
        // This one names only a spell that it replaces.
        has_only_the_text(&env, 132_277, "");
    }
}

/// The definitions of this client have no text and no replaced spell.
#[cfg(feature = "client-wowforever")]
#[test]
fn a_trait_has_the_rows_of_its_spell_or_one_empty_line() {
    let env = env();
    has_lines_of_spell(&env, 129_384, 408_521);
    has_only_the_text(&env, 128_620, "");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn each_rank_has_its_amount() {
    env()
        .exec(
            r#"
            for rank = 1, 5 do
                local part = ('Agility by %d%%'):format(3 * rank)
                local lines, text = Trait(129646, rank), C_Traits.GetTraitDescription(129646, rank)
                assert(lines[#lines]:find(part, 1, true), lines[#lines])
                assert(text:find(part, 1, true), text)
            end
            "#,
        )
        .unwrap();
}

#[test]
fn an_unknown_entry_has_no_data() {
    env()
        .exec("assert(C_TooltipInfo.GetTraitEntry(999999999, 1) == nil)")
        .unwrap();
}
