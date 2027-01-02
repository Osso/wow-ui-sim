//! The class sources of the Classic spell queries, with classes other than the default
//! paladin. See `docs/specs/spell-usability.md`.
#![cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "client-mists")]
#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

const MAGE: &str = "A_Admin.SetPlayerClass(8)";
const WARRIOR: &str = "A_Admin.SetPlayerClass(1)";

fn env(setup: &str) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create env");
    run(&env, setup);
    env
}

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).expect("spellbook script");
}

#[test]
fn a_class_race_or_level_change_sends_spells_changed() {
    run(
        &env(""),
        r#"
        local seen = 0
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("SPELLS_CHANGED")
        frame:SetScript("OnEvent", function() seen = seen + 1 end)
        A_Admin.SetPlayerClass(8)
        assert(seen == 1, "class: " .. seen)
        A_Admin.SetPlayerRace(2)
        assert(seen == 2, "race: " .. seen)
        A_Admin.SetPlayerLevel(30)
        assert(seen == 3, "level: " .. seen)
    "#,
    );
}

/// Charge (100) roots its target for a warrior who knows Warbringer (103828), else it stuns:
/// `$?s103828[rooting][stunning]` in the text of the client.
#[cfg(feature = "client-mists")]
#[test]
fn a_description_conditional_reads_the_spells_of_the_active_class() {
    let env = env(WARRIOR);
    run(
        &env,
        r#"
        local text = C_Spell.GetSpellDescription(100)
        assert(text:find("Charge to an enemy, stunning it for 1.50 sec.", 1, true), text)
        A_Admin.LearnSpell(103828)
        text = C_Spell.GetSpellDescription(100)
        assert(text:find("Charge to an enemy, rooting it for 4 sec and", 1, true), text)
    "#,
    );
}

#[cfg(not(feature = "client-mists"))]
mod class_table_book {
    use super::{MAGE, WARRIOR, env, run};

    /// The legacy spell name of a book slot.
    const LEGACY_NAME: &str = if cfg!(feature = "client-wrath") {
        "legacyName = GetSpellName"
    } else {
        "legacyName = GetSpellBookItemName"
    };

    /// `data/blizzard/spellbook/{era,wrath}.tsv`: a mage has Arcane, Fire and Frost; 133 is
    /// Fireball and 635 is the paladin's Holy Light.
    #[test]
    fn c_spell_book_and_the_legacy_slots_read_the_mage_table() {
        let env = env(MAGE);
        run(&env, LEGACY_NAME);
        run(
            &env,
            r#"
            local bank = Enum.SpellBookSpellBank.Player
            local lines = {}
            for index = 1, C_SpellBook.GetNumSpellBookSkillLines() do
                table.insert(lines, C_SpellBook.GetSpellBookSkillLineInfo(index).name)
            end
            local names = table.concat(lines, ",")
            assert(names == "General,Arcane,Fire,Frost,Blacksmithing,Mining", names)
            assert(C_SpellBook.FindSpellBookSlotForSpell(635) == nil)
            local slot = C_SpellBook.FindSpellBookSlotForSpell(133)
            assert(C_SpellBook.GetSpellBookItemName(slot, bank) == "Fireball")
            -- General of the legacy book also has profession spells: the slots differ.
            local _, _, offset, count = GetSpellTabInfo(GetNumSpellTabs())
            local legacy = {}
            for index = 1, offset + count do legacy[legacyName(index, "spell")] = true end
            assert(legacy["Fireball"] and not legacy["Holy Light"])
        "#,
        );
    }

    #[cfg(any(feature = "client-era", feature = "client-anniversary"))]
    #[test]
    fn is_spell_hidden_gives_nothing_for_an_empty_slot() {
        run(
            &env(MAGE),
            r#"
            local _, _, offset, count = GetSpellTabInfo(GetNumSpellTabs())
            assert(IsSpellHidden(offset + count, "spell") == false)
            assert(IsSpellHidden("Fireball") == false)
            for _, slot in ipairs({0, offset + count + 1}) do
                assert(select('#', IsSpellHidden(slot, "spell")) == 0)
            end
            assert(not pcall(IsSpellHidden))
        "#,
        );
    }

    /// The event that the stock spellbook flashes a tab for.
    const LEARNED_EVENT: &str = if cfg!(feature = "client-wrath") {
        "learnedEvent = 'LEARNED_SPELL_IN_TAB'"
    } else {
        "learnedEvent = 'LEARNED_SPELL_IN_SKILL_LINE'"
    };

    /// The tab names, the offset of each tab and its slot count. The offsets have no gap.
    const TABS: &str = r#"
        function tabs()
            local names, offsets, counts, total = {}, {}, {}, 0
            for index = 1, GetNumSpellTabs() do
                local name, _, offset, count = GetSpellTabInfo(index)
                assert(offset == total, name .. " " .. offset)
                names[index], offsets[name], counts[name] = name, offset, count
                total = total + count
            end
            return table.concat(names, ","), offsets, counts
        end
        learnedTab = nil
        local frame = CreateFrame("Frame")
        frame:RegisterEvent(learnedEvent)
        frame:SetScript("OnEvent", function(_, _, first, second)
            learnedTab = second or first
        end)
    "#;

    /// INFERRED rule of Wrath, Era and Anniversary: General, then each class line with a
    /// known spell. 71 is in Protection, 78 in Arms and 6673 in Fury.
    #[test]
    fn a_class_line_has_a_tab_from_its_first_known_spell() {
        let env = env(WARRIOR);
        run(&env, LEARNED_EVENT);
        run(&env, TABS);
        env.state().borrow_mut().known_spells.clear();
        run(
            &env,
            r#"
            assert(tabs() == "General", tabs())
            assert(select(3, GetSpellTabInfo(2)) == 0 and select(4, GetSpellTabInfo(2)) == 0)
            A_Admin.LearnSpell(71)
            local names, before = tabs()
            assert(names == "General,Protection" and learnedTab == 2, names)
            A_Admin.LearnSpell(78)
            local names, after = tabs()
            assert(names == "General,Arms,Protection" and learnedTab == 2, names)
            assert(after.Protection == before.Protection + 1)
            A_Admin.LearnSpell(6673)
            assert(tabs() == "General,Arms,Fury,Protection" and learnedTab == 3, tabs())
            A_Admin.UnlearnSpell(78)
            assert(tabs() == "General,Fury,Protection", tabs())
        "#,
        );
    }

    /// Mining is a profession spell; the legacy book has no profession tab.
    #[test]
    fn a_class_change_rebuilds_the_tabs_and_general_holds_professions() {
        let env = env(WARRIOR);
        run(&env, LEARNED_EVENT);
        run(&env, TABS);
        run(
            &env,
            r#"
            local names, _, before = tabs()
            assert(names == "General,Arms,Fury,Protection", names)
            A_Admin.LearnSpell(2575)
            local _, _, after = tabs()
            assert(after.General == before.General + 1 and after.Arms == before.Arms)
            assert(learnedTab == 1, learnedTab)
            A_Admin.SetPlayerClass(8)
            assert(tabs() == "General,Arcane,Fire,Frost", tabs())
        "#,
        );
    }
}

#[cfg(feature = "client-mists")]
mod mists {
    use super::{MAGE, env, run};

    /// `tab(name)` gives the slot of each spell of a tab, its offSpecID, its specID and
    /// its index. Only a spell above the player level is `FUTURESPELL`, never off spec.
    const HELPERS: &str = r#"
        function tab(wanted)
            for index = 1, GetNumSpellTabs() do
                local name, icon, offset, count, _, offSpecID, _, specID = GetSpellTabInfo(index)
                if name == wanted then
                    local slots = {}
                    for slot = offset + 1, offset + count do
                        local kind, id = GetSpellBookItemInfo(slot, "spell")
                        local level = GetSpellAvailableLevel(slot, "spell")
                        if kind == "FUTURESPELL" then
                            assert(offSpecID == 0 and level > UnitLevel("player"), id)
                        else
                            assert(kind == "SPELL" and level == 0, kind)
                        end
                        slots[id] = slot
                    end
                    return slots, offSpecID, specID, index
                end
            end
        end
    "#;

    fn mage(spec: u8) -> wow_ui_sim::lua_api::WowLuaEnv {
        let env = env(HELPERS);
        run(&env, &format!("{MAGE}\nA_Admin.SetSpec({spec})"));
        env
    }

    /// A level 10 Fire mage. `book(tab, id)` gives the kind and the available level of a
    /// spell, after a check that `C_SpellBook` says the same.
    const LOW_LEVEL: &str = r#"
        A_Admin.SetPlayerLevel(10)
        function book(wanted, id)
            local slot = assert(tab(wanted)[id], wanted .. " lacks " .. id)
            local kind = GetSpellBookItemInfo(slot, "spell")
            local bank = Enum.SpellBookSpellBank.Player
            local itemType = kind == "SPELL" and Enum.SpellBookItemType.Spell
                or Enum.SpellBookItemType.FutureSpell
            assert(C_SpellBook.GetSpellBookItemInfo(slot, bank).itemType == itemType, id)
            assert(C_SpellBook.GetSpellBookItemType(slot, bank) == itemType, id)
            return kind, GetSpellAvailableLevel(slot, "spell")
        end
        function holds(wanted, id, expectedKind, expectedLevel)
            local kind, level = book(wanted, id)
            assert(kind == expectedKind and level == expectedLevel,
                id .. ": " .. kind .. " " .. level)
        end
    "#;

    #[test]
    fn a_spell_above_the_level_is_a_future_spell_outside_off_specializations() {
        let env = mage(2);
        run(&env, LOW_LEVEL);
        run(
            &env,
            r#"
            holds("Fire", 2136, "SPELL", 0)
            holds("Fire", 11366, "SPELL", 0)
            holds("Fire", 133, "FUTURESPELL", 12)
            holds("Fire", 108853, "FUTURESPELL", 24)
            holds("Fire", 42955, "FUTURESPELL", 38)
            holds("Frost", 116, "SPELL", 0)
            holds("Frost", 84714, "SPELL", 0)
            assert(C_SpellBook.IsSpellKnown(2136))
            for _, id in ipairs({ 133, 108853, 42955, 116 }) do
                assert(not C_SpellBook.IsSpellKnown(id), id)
            end
            for slot = 1, 120 do
                local kind, id = GetActionInfo(slot)
                assert(kind ~= "spell" or C_SpellBook.IsSpellKnown(id), "bar: " .. tostring(id))
            end
            assert(GetSpellLevelLearned(2136) == 5 and GetSpellLevelLearned(133) == 12)
            assert(C_Spell.GetSpellLevelLearned(84714) == 62)
            assert(GetSpellLevelLearned(999999) == 0)
        "#,
        );
    }

    /// Portal trainers teach each mage of the faction; a death knight gets Death Gate at the end
    /// of his start zone. Pig (28272) and Ancient Dalaran (120145) come from items.
    #[test]
    fn the_active_tab_holds_the_taught_spells_of_the_faction() {
        let env = mage(2);
        run(
            &env,
            r#"
            A_Admin.SetPlayerLevel(90)
            local alliance = { 3561, 3562, 32271, 33690, 49359, 88342, 88345, 132621 }
            local horde = { 3567, 3563, 32272, 35715, 49358, 88344, 88346, 132627 }
            local function check(race, present, absent)
                A_Admin.SetPlayerRace(race)
                local slots = tab("Fire")
                for _, id in ipairs(present) do
                    assert(slots[id] and C_SpellBook.IsSpellKnown(id), race .. " lacks " .. id)
                end
                for _, id in ipairs(absent) do
                    assert(not slots[id] and not C_SpellBook.IsSpellKnown(id), race .. " has " .. id)
                end
                assert(slots[53140] and slots[53142], "Dalaran")
                assert(not slots[28272] and not slots[120145], "spells of items")
            end
            check(0, alliance, horde) -- Human
            check(1, horde, alliance) -- Orc
            A_Admin.SetPlayerClass(6)
            assert(tab((GetSpellTabInfo(2)))[50977], "Death Gate")
        "#,
        );
    }

    /// Dodge 81, Block 107, Attack 88163 and Demonic Fury 109145 have Attributes[4] 0x8000
    /// (clean-room answer 274). A player who has them sees them in no tab.
    #[test]
    fn a_hidden_spell_is_known_and_in_no_tab() {
        run(
            &env("A_Admin.SetPlayerClass(1)"),
            r#"
            local bank = Enum.SpellBookSpellBank.Player
            local hidden = { [81] = "Dodge", [107] = "Block", [88163] = "Attack", [109145] = "Demonic Fury" }
            local function check()
                local slots = 0
                for index = 1, GetNumSpellTabs() do
                    local _, _, offset, count = GetSpellTabInfo(index)
                    for slot = offset + 1, offset + count do
                        local _, id = GetSpellBookItemInfo(slot, "spell")
                        assert(not hidden[id], id)
                        assert(C_SpellBook.GetSpellBookItemInfo(slot, bank).spellID == id, id)
                        slots = slots + 1
                    end
                end
                assert(slots > 50, slots)
            end
            check()
            assert(C_SpellBook.IsSpellKnown(81) and C_SpellBook.IsSpellKnown(107) and C_SpellBook.IsSpellKnown(88163))
            A_Admin.UnlearnSpell(107)
            A_Admin.LearnSpell(107)
            A_Admin.LearnSpell(109145)
            check()
            for id, name in pairs(hidden) do
                assert(C_SpellBook.IsSpellKnown(id) and C_SpellBook.FindSpellBookSlotForSpell(id) == nil, id)
                assert(C_Spell.GetSpellName(id) == name and C_Spell.GetSpellTexture(id), id)
            end
        "#,
        );
    }

    /// `finds(name, id)`: every query by name finds this spell. `misses(name)`: none finds any
    /// and each has the return values of clean-room answer 276, part E.
    const NAME_QUERIES: &str = r##"
        A_Admin.SetPlayerClass(1)
        A_Admin.SetPlayerLevel(70)
        A_Admin.SetSpec(1)
        CreateMacro("Named", 134400, "/say a")
        local function macroSpell(name)
            EditMacro("Named", "Named", 134400, "/cast " .. name)
            return GetMacroSpell("Named")
        end
        function finds(name, id)
            assert(select(7, GetSpellInfo(name)) == id, name)
            assert(C_Spell.GetSpellInfo(name).spellID == id, name)
            assert(select(2, GetSpellTexture(name)) == select(2, GetSpellTexture(id)), name)
            assert(IsPassiveSpell(name) == IsPassiveSpell(id), name)
            assert(C_Spell.DoesSpellExist(name), name)
            -- One value, which is nil: these spells have an enemy as the unit, or no range.
            assert(select("#", IsSpellInRange(name, "player")) == 1, name)
            assert(IsSpellInRange(name, "player") == nil, name)
            assert(macroSpell(name) == id, name)
        end
        function misses(name)
            assert(GetSpellInfo(name) == nil and C_Spell.GetSpellInfo(name) == nil, name)
            assert(select("#", GetSpellTexture(name)) == 2, name)
            assert(GetSpellTexture(name) == nil and select(2, GetSpellTexture(name)) == nil, name)
            assert(select("#", IsPassiveSpell(name)) == 0 and C_Spell.DoesSpellExist(name) == false, name)
            assert(not IsUsableSpell(name), name)
            assert(select("#", IsSpellInRange(name, "player")) == 0, name)
            assert(macroSpell(name) == nil, name)
        end
    "##;

    /// Clean-room answer 275: a level 70 Arms warrior. An ID is never blocked.
    #[test]
    fn a_query_by_name_finds_only_known_spells_that_are_not_hidden() {
        let env = env(NAME_QUERIES);
        run(
            &env,
            r#"
            finds("Charge", 100)
            finds("mortal strike", 12294)
            finds("Auto Attack", 6603)
            assert(IsUsableSpell(6673) and IsUsableSpell("Battle Shout"))
            misses("Heroic Leap") -- level 85
            misses("Bloodthirst") -- Fury
            misses("Crusader Strike") -- paladin
            for id, name in pairs({ [81] = "Dodge", [107] = "Block", [88163] = "Attack" }) do
                assert(C_SpellBook.IsSpellKnown(id), id)
                misses(name)
            end
            for _, id in ipairs({ 6544, 23881, 35395, 81, 88163 }) do
                assert(C_Spell.GetSpellInfo(id).spellID == id and C_Spell.DoesSpellExist(id), id)
                assert(select(7, GetSpellInfo(id)) == id, id)
            end
        "#,
        );
    }

    /// Answer 275: the hidden 109145 does not hide the known 104315 of the same name.
    #[test]
    fn a_hidden_spell_leaves_its_name_to_another_known_spell() {
        run(
            &env(NAME_QUERIES),
            r#"
            A_Admin.LearnSpell(109145)
            misses("Demonic Fury")
            A_Admin.LearnSpell(104315)
            finds("Demonic Fury", 104315)
        "#,
        );
    }

    /// 81 is Dodge. No trainer of this client has rows; the subtext is that of the spell book.
    #[test]
    fn a_book_spell_has_the_subtext_of_its_row() {
        run(
            &env(""),
            r#"assert(C_Spell.GetSpellSubtext(81) == "Passive", C_Spell.GetSpellSubtext(81))"#,
        );
    }

    /// Answer 275: the client never puts a hidden spell on the bar by itself.
    #[test]
    fn the_seeded_warrior_bar_has_no_hidden_spell_and_no_gap() {
        run(
            &env(NAME_QUERIES),
            r#"
            for slot = 1, 12 do
                local kind, id = GetActionInfo(slot)
                assert(kind == "spell" and C_SpellBook.IsSpellKnown(id), slot)
                assert(id ~= 88163, slot)
            end
            assert(not HasAction(13))
        "#,
        );
    }

    /// Clean-room answer 274: in each tab, spells above the player level go last by level;
    /// active spells stand before passive ones, both by name. The Fire mage gets Fireball
    /// 133 at level 12 and has Pyroblast 11366 at 10; Frostbolt 116 is off spec.
    #[test]
    fn a_tab_has_active_then_passive_then_later_spells_at_each_level() {
        let env = mage(2);
        run(
            &env,
            r#"
            local function check(wanted)
                local active, passive, later = 0, 0, 0
                local _, _, _, index = tab(wanted)
                local _, _, offset, count = GetSpellTabInfo(index)
                local line = C_SpellBook.GetSpellBookSkillLineInfo(index)
                assert(line.itemIndexOffset == offset and line.numSpellBookItems == count, wanted)
                local lastLevel, lastPassive, lastName = 0, false, ""
                for slot = offset + 1, offset + count do
                    local name, _, id = GetSpellBookItemName(slot, "spell")
                    assert(C_SpellBook.FindSpellBookSlotForSpell(id) == slot, name)
                    local isPassive, level = IsPassiveSpell(id), GetSpellLevelLearned(id)
                    if level <= UnitLevel("player") then level = 0 end
                    assert(level >= lastLevel, name .. " is after a later spell")
                    if level > lastLevel then lastPassive, lastName = false, "" end
                    assert(isPassive or not lastPassive, name .. " is after a passive spell")
                    if isPassive ~= lastPassive then lastName = "" end
                    assert(name >= lastName, name .. " is after " .. lastName)
                    lastLevel, lastPassive, lastName = level, isPassive, name
                    if level > 0 then later = later + 1
                    elseif isPassive then passive = passive + 1
                    else active = active + 1 end
                end
                return active, passive, later
            end
            local function checkAll(level)
                A_Admin.SetPlayerLevel(level)
                local active, passive, later = 0, 0, 0
                for _, name in ipairs({ "General", "Fire", "Arcane", "Frost" }) do
                    local a, p, l = check(name)
                    active, passive, later = active + a, passive + p, later + l
                end
                return active, passive, later
            end
            local _, passive, later = checkAll(10)
            assert(passive > 0 and later > 10, passive .. " " .. later)
            assert(tab("Fire")[133] > tab("Fire")[11366])
            checkAll(12)
            assert(tab("Fire")[133] < tab("Fire")[11366])
            local active, passive, later = checkAll(90)
            assert(active > 10 and passive > 10 and later == 0, later)
        "#,
        );
    }

    #[test]
    fn a_future_spell_is_not_castable_by_id_or_slot() {
        let env = mage(2);
        run(
            &env,
            r##"
            A_Admin.SetPlayerLevel(37)
            local sent, failed = {}, {}
            local frame = CreateFrame("Frame")
            frame:RegisterEvent("UNIT_SPELLCAST_SENT")
            frame:RegisterEvent("UNIT_SPELLCAST_FAILED")
            frame:SetScript("OnEvent", function(_, event, ...)
                local sentEvent = event == "UNIT_SPELLCAST_SENT"
                table.insert(sentEvent and sent or failed, (select(sentEvent and 4 or 3, ...)))
            end)
            local slot = tab("Fire")[42955]
            CastSpellByID(42955)
            CastSpell(slot, "spell")
            C_SpellBook.CastSpellBookItem(slot, Enum.SpellBookSpellBank.Player)
            -- CastSpellByID of an unknown spell sends no event (clean room answer 287).
            assert(#sent == 0 and #failed == 2 and failed[1] == 42955, #sent .. " " .. #failed)
            A_Admin.SetPlayerLevel(38)
            CastSpellByID(42955)
            assert(#sent == 1 and sent[1] == 42955, #sent .. " " .. #failed)
        "##,
        );
    }

    /// Vendor `Mists/SpellBookFrame.lua` writes the level of a future spell and of an
    /// off-specialization spell above the player level.
    #[test]
    fn the_spell_book_window_says_at_which_level_a_spell_is_available() {
        let env = super::selected_game_ui::load_selected_game_ui("", &["Blizzard_UIPanels_Game"]);
        run(&env, HELPERS);
        run(
            &env,
            r#"
            A_Admin.SetPlayerClass(8)
            A_Admin.SetSpec(2)
            A_Admin.SetPlayerLevel(10)
            ToggleSpellBook("spell")
            local function levelText(tabName, spellName)
                local _, _, _, index = tab(tabName)
                _G["SpellBookSkillLineTab" .. index]:Click()
                while SpellBookPrevPageButton:IsEnabled() do SpellBookPrevPageButton:Click() end
                while true do
                    for i = 1, SPELLS_PER_PAGE do
                        local button = _G["SpellButton" .. i]
                        if button.SpellName:IsShown() and button.SpellName:GetText() == spellName then
                            local text = button.RequiredLevelString
                            return text:IsShown() and text:GetText()
                        end
                    end
                    assert(SpellBookNextPageButton:IsEnabled(), spellName .. " has no button")
                    SpellBookNextPageButton:Click()
                end
            end
            assert(levelText("Fire", "Fireball") == "Level 12")
            assert(levelText("Fire", "Pyroblast") == false)
            assert(levelText("Frost", "Frostbolt") == "Level 12")
        "#,
        );
        let errors = env.state().borrow().lua_errors.clone();
        assert!(errors.is_empty(), "Lua errors: {errors:?}");
    }

    /// Clean room answer 640: General, the active specialization, the others in class order. The
    /// class has a tab only without a specialization; there the other tabs are INFERRED.
    #[test]
    fn the_active_specialization_takes_the_place_of_the_class_tab() {
        const NAMES: &str = r#"
            function names()
                local list = {}
                for index = 1, 4 do list[index] = GetSpellTabInfo(index) end
                return table.concat(list, ",")
            end
        "#;
        let env = env(HELPERS);
        run(&env, NAMES);
        run(
            &env,
            r#"
            A_Admin.SetPlayerClass(2)
            A_Admin.SetSpec(2)
            assert(names() == "General,Protection,Holy,Retribution", names())
            -- Divine Shield is a class spell.
            assert(tab("Protection")[642] and tab("Protection")[31935])
            assert(not tab("Holy")[642])
            A_Admin.SetSpec(3)
            assert(names() == "General,Retribution,Holy,Protection", names())
            assert(tab("Retribution")[642] and not tab("Protection")[642])
            -- Whirlwind is in the rows of two specializations of the warrior.
            A_Admin.SetPlayerClass(1)
            assert(strjoin(",", GetSpecsForSpell(1680)) == "Arms,Fury")
        "#,
        );
        env.state().borrow_mut().player.active_spec_index = 0;
        run(
            &env,
            r#"assert(names() == "General,Warrior,Arms,Fury", names())"#,
        );
    }

    #[test]
    fn legacy_tabs_hold_the_specializations_of_a_mage() {
        run(
            &mage(2),
            r#"
            local name, icon, offset = GetSpellTabInfo(1)
            assert(name == "General" and icon == 133741 and offset == 0, name)
            assert(GetSpellBookItemName(1, "spell") == "Auto Attack")
            assert(tab("Paladin") == nil and tab("Protection") == nil)
            assert(tab("General")[6603])
            assert(tab("Mage") == nil)
            local fire, fireOffSpec, fireSpec = tab("Fire")
            assert(fireOffSpec == 0 and fireSpec == 63)
            local frost, frostOffSpec, frostSpec = tab("Frost")
            assert(frostOffSpec == 64 and frostSpec == 64)
            assert(fire[133] and fire[108853] and fire[42955] and frost[116])
            local spellName, _, id = GetSpellBookItemName(fire[108853], "spell")
            assert(spellName == "Inferno Blast" and id == 108853, spellName)
            assert(GetSpellBookItemTexture(fire[108853], "spell") == 610633)
            assert(GetSpecsForSpell(108853) == "Fire")
            assert(GetSpecsForSpell(fire[108853], "spell") == "Fire")
            assert(GetSpecsForSpell(116) == "Frost")
            assert(GetSpecsForSpell(6603) == nil)
            assert(GetSpecsForSpell(fire[42955], "spell") == nil, "a class spell")
            assert(IsPassiveSpell(114664) and not IsPassiveSpell(108853))
        "#,
        );
    }

    #[test]
    fn c_spell_book_and_spec_display_read_the_same_mage_book() {
        run(
            &mage(2),
            r#"
            local bank = Enum.SpellBookSpellBank.Player
            local names = {}
            for index = 1, C_SpellBook.GetNumSpellBookSkillLines() do
                local line = C_SpellBook.GetSpellBookSkillLineInfo(index)
                names[line.name] = line
            end
            assert(names.General and not names.Mage and names.Fire and names.Frost)
            assert(not names.Paladin and names.Frost.offSpecID == 64)
            local slot = C_SpellBook.FindSpellBookSlotForSpell(108853)
            assert(slot > names.Fire.itemIndexOffset)
            assert(C_SpellBook.GetSpellBookItemName(slot, bank) == "Inferno Blast")
            assert(C_SpellBook.GetSpellBookItemInfo(slot, bank).spellID == 108853)
            assert(C_SpellBook.IsSpellKnown(108853))
            assert(not C_SpellBook.IsSpellKnown(116))
            local function displays(specID, spell)
                for _, id in ipairs(C_SpecializationInfo.GetSpellsDisplay(specID)) do
                    if id == spell then return true end
                end
                return false
            end
            assert(displays(63, 108853) and displays(64, 116) and not displays(63, 42955))
            assert(C_SpecializationInfo.GetSpellsDisplay(66) == nil)
        "#,
        );
    }

    /// The in-game path and the host path. The seeded paladin bar holds Avenger's
    /// Shield (31935) with Protection and Templar's Verdict (85256) with Retribution.
    #[test]
    fn a_specialization_change_sends_spells_changed_after_the_spells_and_the_bar() {
        run(
            &env(""),
            r#"
            local function onBar(spell)
                for slot = 1, 12 do
                    local kind, id = GetActionInfo(slot)
                    if kind == "spell" and id == spell then return true end
                end
                return false
            end
            assert(onBar(31935) and not onBar(85256))
            local seen = {}
            local frame = CreateFrame("Frame")
            frame:RegisterEvent("SPELLS_CHANGED")
            frame:SetScript("OnEvent", function()
                table.insert(seen, C_SpellBook.IsSpellKnown(85256) and onBar(85256))
            end)
            SetSpecialization(3)
            assert(#seen == 1 and seen[1], "in game: " .. #seen)
            A_Admin.SetSpec(2)
            assert(#seen == 2 and not seen[2], "host: " .. #seen)
            assert(onBar(31935) and not onBar(85256))
        "#,
        );
    }

    /// SpecializationSpells.OverridesSpellID: Inferno Blast (level 24) over Fire Blast.
    #[test]
    fn a_specialization_spell_removes_the_spell_that_it_overrides() {
        run(
            &mage(2),
            r#"
            A_Admin.SetPlayerLevel(23)
            assert(C_SpellBook.IsSpellKnown(2136) and not C_SpellBook.IsSpellKnown(108853))
            assert(tab("Fire")[2136])
            A_Admin.SetPlayerLevel(24)
            assert(C_SpellBook.IsSpellKnown(108853) and not C_SpellBook.IsSpellKnown(2136))
            assert(C_SpellBook.FindSpellBookSlotForSpell(2136) == nil)
            SetSpecialization(3)
            assert(C_SpellBook.IsSpellKnown(2136) and not C_SpellBook.IsSpellKnown(108853))
            A_Admin.SetSpec(2)
            assert(C_SpellBook.IsSpellKnown(108853) and not C_SpellBook.IsSpellKnown(2136))
        "#,
        );
    }

    /// `A_Admin.LearnSpell` removes a replaced spell, as the class kit does.
    #[test]
    fn a_learned_spell_removes_the_spell_that_it_overrides() {
        run(
            &mage(2),
            r#"
            A_Admin.SetPlayerLevel(23)
            assert(C_SpellBook.IsSpellKnown(2136) and not C_SpellBook.IsSpellKnown(108853))
            A_Admin.LearnSpell(108853)
            assert(C_SpellBook.IsSpellKnown(108853) and not C_SpellBook.IsSpellKnown(2136))
        "#,
        );
    }

    /// 108853 (Inferno Blast) replaces 2136 (Fire Blast). No other slot changes.
    #[test]
    fn a_learned_replacement_takes_the_slot_of_the_replaced_spell() {
        run(
            &mage(2),
            r#"
            A_Admin.SetPlayerLevel(23)
            PickupSpell(2136)
            PlaceAction(30)
            local before = {}
            for slot = 1, 120 do before[slot] = select(2, GetActionInfo(slot)) end
            assert(before[30] == 2136, tostring(before[30]))
            A_Admin.LearnSpell(108853)
            for slot = 1, 120 do
                local expected = before[slot]
                if expected == 2136 then expected = 108853 end
                assert(select(2, GetActionInfo(slot)) == expected, slot)
            end
        "#,
        );
    }

    /// SkillLineAbility.SupercedesSpell: Seal of Truth (level 24) over Seal of Command.
    #[test]
    fn a_superceding_spell_removes_the_old_spell() {
        run(
            &env(HELPERS),
            r#"
            A_Admin.SetPlayerClass(2)
            A_Admin.SetPlayerLevel(23)
            assert(C_SpellBook.IsSpellKnown(105361) and tab("Protection")[105361])
            A_Admin.SetPlayerLevel(24)
            assert(C_SpellBook.IsSpellKnown(31801) and tab("Protection")[31801])
            assert(not C_SpellBook.IsSpellKnown(105361))
            assert(C_SpellBook.FindSpellBookSlotForSpell(105361) == nil)
        "#,
        );
    }
}
