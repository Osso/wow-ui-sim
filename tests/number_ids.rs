//! Numbers as spell and item IDs (clean room answers 347, part 3, and 348; spec spell-identifier-resolver).
#![cfg(any(modern_retail_api, feature = "client-mists"))]

use wow_ui_sim::lua_api::WowLuaEnv;

/// Numbers that are no ID after the truncation to int32. The third one is not spell 6603.
const NO_ID: &str = "{-1, -1.5, 4294967296 + 6603, 2147483648, 1e300, 0/0, math.huge, -math.huge}";

fn run(script: &str) {
    let env = WowLuaEnv::new().unwrap();
    env.exec(&script.replace("NO_ID", NO_ID)).unwrap();
}

#[test]
fn a_spell_identifier_is_truncated_and_has_no_range_error() {
    run(r#"
        for _, spell in ipairs({6603, 6603.9, "6603", "6603.9"}) do
            assert(C_Spell.DoesSpellExist(spell) == true, spell)
            assert(C_Spell.GetSpellInfo(spell).spellID == 6603, spell)
        end
        for index, spell in ipairs(NO_ID) do
            assert(C_Spell.DoesSpellExist(spell) == false, index)
            assert(select('#', C_Spell.GetSpellInfo(spell)) == 0, index)
            assert(select('#', C_Spell.GetSpellCooldown(spell)) == 0, index)
            assert(C_Spell.IsSpellUsable(spell) == false, index)
            assert(C_Spell.IsSpellPassive(spell) == false, index)
        end
    "#);
}

#[test]
fn a_plain_spell_id_is_truncated_and_has_a_range_error() {
    run(r#"
        local usages = {
            IsSelfBuff = "Usage: local hasSelfEffectsOnly = C_Spell.IsSelfBuff(spellID)",
            IsExternalDefensive =
                "Usage: local isExternalDefensive = C_Spell.IsExternalDefensive(spellID)",
            CancelSpellByID = "Usage: C_Spell.CancelSpellByID(spellID)",
        }
        local range = "outside of expected range -2147483648 to 2147483647 - "
        for name, usage in pairs(usages) do
            for _, spell in ipairs({6603.9, "6603", -1, -2147483648, 2147483647}) do
                local ok, message = pcall(C_Spell[name], spell)
                assert(ok, message)
            end
            for _, spell in ipairs({2147483648, 0/0, -math.huge, {}, true, print, "x"}) do
                local ok, message = pcall(C_Spell[name], spell)
                local text = "bad argument #1 to '" .. name .. "' (" .. range .. usage .. ")"
                assert(not ok and message:find(text, 1, true), message)
            end
        end
        assert(C_Spell.IsSelfBuff(-1) == false)
        assert(C_Spell.IsSelfBuff(430.9) == C_Spell.IsSelfBuff(430))
    "#);
}

#[cfg(modern_retail_api)]
#[test]
fn a_plain_spell_id_is_not_a_name() {
    run(r#"
        for _, name in ipairs({"IsSelfBuff", "IsExternalDefensive", "CancelSpellByID",
            "GetItemModifiedAppearancesApplied"}) do
            assert(not pcall(C_Spell[name], "Auto Attack"), name)
        end
        assert(#C_Spell.GetItemModifiedAppearancesApplied(-1) == 0)
    "#);
}

/// UNKNOWN on Mists.
#[cfg(modern_retail_api)]
#[test]
fn an_item_info_is_truncated_and_has_no_range_error() {
    run(r#"
        for _, item in ipairs({6948, 6948.9, "6948", "6948.9"}) do
            assert(C_Item.GetItemInfoInstant(item) == 6948, item)
            assert(C_Item.DoesItemExistByID(item) == true, item)
        end
        for index, item in ipairs({-1, 4294967296 + 6948, 2147483648, 0/0, math.huge}) do
            assert(select('#', C_Item.GetItemInfoInstant(item)) == 0, index)
            assert(C_Item.DoesItemExistByID(item) == false, index)
        end
    "#);
}
