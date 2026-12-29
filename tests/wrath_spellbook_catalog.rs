//! The original Wrath SpellBookFrame shows the class spells of the player.
#![cfg(feature = "client-wrath")]

use crate::common;

use wow_ui_sim::lua_api::WowLuaEnv;

fn paladin_env() -> WowLuaEnv {
    let env = common::panel_fixtures::setup_env();
    env.exec("A_Admin.SetPlayerRace(0) A_Admin.SetPlayerClass(2) A_Admin.SetPlayerLevel(70)")
        .expect("human paladin");
    env
}

#[test]
fn tabs_and_buttons_show_the_paladin_spells() {
    paladin_env()
        .exec(
            r#"
            local names = {}
            for tab = 1, GetNumSpellTabs() do names[tab] = GetSpellTabInfo(tab) end
            assert(table.concat(names, ",") == "General,Holy,Protection,Retribution",
                table.concat(names, ","))

            SetCVar("ShowAllSpellRanks", "0")
            if not SpellBookFrame:IsShown() then ToggleSpellBook(BOOKTYPE_SPELL) end
            SpellBookSkillLineTab2:Click()
            local seen = {}
            for button = 1, SPELLS_PER_PAGE do
                local text = _G["SpellButton" .. button .. "SpellName"]
                if text:IsVisible() then
                    seen[text:GetText()] = _G["SpellButton" .. button .. "SubSpellName"]:GetText() or ""
                    assert(_G["SpellButton" .. button .. "IconTexture"]:GetTexture())
                end
            end
            assert(seen["Consecration"] == "Rank 6", "highest rank: " .. tostring(seen["Consecration"]))
            assert(seen["Cleanse"] == "", "a spell without rank")
            assert(not seen["Fireball"], "no spell of another class")
            "#,
        )
        .expect("spellbook content");
}

#[test]
fn slot_queries_and_tooltip_use_the_same_spell() {
    paladin_env()
        .exec(
            r#"
            local slot
            for index = 1, 300 do
                local name, rank = GetSpellName(index, "spell")
                if name == "Holy Light" and rank == "Rank 1" then slot = index end
            end
            assert(slot, "Holy Light is in the book")
            assert(GetSpellLink(slot, "spell"):find("spell:635|h[Holy Light]", 1, true))
            assert(not IsPassiveSpell(slot, "spell"))
            local name, rank, icon = GetSpellInfo(635)
            assert(name == "Holy Light" and rank == "Rank 1" and icon == GetSpellTexture(slot, "spell"))
            assert(select(2, GetSpellInfo("Holy Light")) == "Rank 11", "a name gives the highest rank")
            local highest = C_Spell.GetSpellInfo("Holy Light").spellID
            assert(select(2, GetSpellInfo(highest)) == "Rank 11", highest)
            assert(C_Spell.GetSpellInfo("Holy Light(Rank 1)").spellID == 635)
            assert(C_Spell.GetSpellInfo("Frostbolt") == nil)

            GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
            GameTooltip:SetSpell(slot, "spell")
            assert(GameTooltipTextLeft1:GetText() == "Holy Light")
            assert(GameTooltipTextRight1:GetText() == "Rank 1")
            local cost = C_Spell.GetSpellPowerCost(635)[1].cost
            assert(cost > 0 and GameTooltipTextLeft2:GetText() == format(MANA_COST, cost))
            assert(GameTooltipTextRight2:GetText() == "40 yd range")
            assert(GameTooltipTextLeft3:GetText() == "2.5 sec cast")
            assert(GameTooltipTextLeft4:GetText() == "Heals a friendly target for 53 to 64.")

            for index = 1, 300 do
                if GetSpellName(index, "spell") == "Hammer of Justice" then slot = index end
            end
            GameTooltip:SetSpell(slot, "spell")
            assert(GameTooltipTextLeft1:GetText() == "Hammer of Justice")
            assert(GameTooltipTextLeft3:GetText() == "Instant cast", GameTooltipTextLeft3:GetText())
            assert(GameTooltipTextRight3:GetText() == "1 min cooldown", GameTooltipTextRight3:GetText())

            PickupSpell(slot, "spell")
            assert(GetCursorInfo() == "spell")
            ClearCursor()
            "#,
        )
        .expect("spell queries");
}

#[test]
fn class_race_and_level_select_the_spells() {
    paladin_env()
        .exec(
            r#"
            assert(IsSpellKnown(31801) and not IsSpellKnown(53736), "Alliance seal")
            assert(IsSpellKnown(20599) and not IsSpellKnown(20594), "human racial")
            A_Admin.SetPlayerLevel(1)
            assert(IsSpellKnown(635) and not IsSpellKnown(639), "level 1")
            A_Admin.LearnSpell(2575)
            A_Admin.SetPlayerClass(8)
            assert(IsSpellKnown(133) and not IsSpellKnown(635), "mage")
            assert(IsSpellKnown(2575), "a spell outside the catalog stays")
            assert(select(4, GetSpellTabInfo(1)) > 0)
            "#,
        )
        .expect("spell membership");
}
