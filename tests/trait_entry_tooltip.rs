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
            if line.leftColor then color = ('%.2f %.2f %.2f'):format(line.leftColor:GetRGB()) end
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
        assert(('%.2f %.2f %.2f'):format(line.leftColor:GetRGB()) == '1.00 0.82 0.00')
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
        let env = env();
        has_lines_of_spell(&env, 102_433, 391_142);
        env.exec(
            r#"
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

    /// The host has the texts of the ranks.
    #[test]
    fn the_rank_changes_only_the_description() {
        let env = env();
        for (rank, text) in [(1, "First"), (2, "Second")] {
            env.state()
                .borrow_mut()
                .trait_rank_descriptions
                .insert((102_430, rank), text.to_owned());
        }
        env.exec(
            r#"
            local first, second = Trait(102430, 1), Trait(102430, 2)
            AssertSame(Trait(102430), first)
            assert(table.remove(first):find('34|First|', 1, true))
            assert(table.remove(second):find('34|Second|', 1, true))
            AssertSame(first, second)
            assert(#first >= 3, 'the rows of the spell stay')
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

#[test]
fn an_unknown_entry_has_no_data() {
    env()
        .exec("assert(C_TooltipInfo.GetTraitEntry(999999999, 1) == nil)")
        .unwrap();
}
