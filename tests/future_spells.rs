//! Spells of the book that the player learns later (`docs/specs/spell-usability.md`).
#![cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

/// `future` has the future rows of the book in order, and `known` the other ones.
const ROWS: &str = r#"
    Book, Bank = C_SpellBook, Enum.SpellBookSpellBank.Player
    function ReadBook()
        future, known = {}, {}
        for index = 1, Book.GetNumSpellBookSkillLines() do
            local line = Book.GetSpellBookSkillLineInfo(index)
            local last
            for slot = line.itemIndexOffset + 1, line.itemIndexOffset + line.numSpellBookItems do
                local info = Book.GetSpellBookItemInfo(slot, Bank)
                info.slot, info.level = slot, Book.GetSpellBookItemLevelLearned(slot, Bank)
                local isFuture = info.itemType == Enum.SpellBookItemType.FutureSpell
                assert(not isFuture or not info.isOffSpec, info.spellID)
                if isFuture then
                    assert(not last or last.level <= info.level, "by level: " .. info.name)
                    last = info
                else
                    assert(not last, "a known spell after a future one: " .. info.name)
                end
                if info.itemType ~= Enum.SpellBookItemType.Flyout then
                    table.insert(isFuture and future or known, info)
                end
            end
        end
    end
"#;

/// Retail starts at the highest level, and Forever hides the future spells.
fn env_at_level_20() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(ROWS).unwrap();
    #[cfg(feature = "client-wowforever")]
    env.exec("SetCVar('spellBookHideFutureSpells', 0)").unwrap();
    env.exec("A_Admin.SetPlayerLevel(20); ReadBook()").unwrap();
    env
}

#[test]
fn a_spell_above_the_level_of_the_player_is_a_future_row() {
    env_at_level_20()
        .exec(
            r#"
            assert(#future > 0 and #known > 0, #future .. " and " .. #known)
            for _, info in ipairs(future) do
                local id = info.spellID
                assert(info.level > 20, id .. " at " .. info.level)
                assert(not Book.IsSpellKnown(id) and not Book.IsSpellInSpellBook(id), id)
                assert(not Book.FindSpellBookSlotForSpell(id, true, false, false, true), id)
                assert(Book.FindSpellBookSlotForSpell(id, true, false, true, true) == info.slot, id)
            end
            local level, later = 20, {}
            for _, info in ipairs(future) do
                level, later[info.spellID] = math.max(level, info.level), true
            end
            A_Admin.SetPlayerLevel(level)
            ReadBook()
            local learned = 0
            for _, info in ipairs(known) do
                if later[info.spellID] and not info.isOffSpec then
                    learned = learned + 1
                    assert(Book.IsSpellKnown(info.spellID), info.spellID)
                    assert(Book.IsSpellInSpellBook(info.spellID), info.spellID)
                end
            end
            assert(learned > 0 and #future == 0, learned .. " learned at " .. level)
            "#,
        )
        .unwrap();
}

#[test]
fn a_future_spell_is_not_cast_from_the_book() {
    env_at_level_20()
        .exec(
            r#"
            A_Admin.SetPlayerPower(100000, 100000, 0)
            for _, info in ipairs(future) do
                Book.CastSpellBookItem(info.slot, Bank)
                assert(not UnitCastingInfo("player") and not UnitChannelInfo("player"), info.spellID)
                assert(C_Spell.GetSpellCooldown(info.spellID).duration == 0, info.spellID)
            end
            "#,
        )
        .unwrap();
}

/// The client compares all ranks in the tab, also the future ones (clean room answers 272 and 705).
#[cfg(feature = "client-wowforever")]
#[test]
fn a_future_rank_makes_the_known_rank_a_low_one() {
    env_at_level_20()
        .exec(
            r#"
            -- Hammer of Justice, ranks 1 and 2 (level 24), and the last one.
            local KNOWN, LATER, LAST = 853, 5588, 10308
            local function low(id)
                local slot = assert(Book.FindSpellBookSlotForSpell(id, true, true, true), id)
                return Book.IsSpellBookItemLowRank(slot, Bank)
            end
            assert(low(KNOWN) and low(LATER) and not low(LAST))
            assert(C_Spell.GetSpellInfo("Hammer of Justice").spellID == KNOWN)
            SetCVar("spellBookHideFutureSpells", 1)
            assert(not low(KNOWN))
            "#,
        )
        .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn the_book_has_future_spells_only_without_the_cvar_that_hides_them() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(ROWS).unwrap();
    env.exec(
        r#"
        A_Admin.SetPlayerLevel(20)
        assert(GetCVarDefault("spellBookHideFutureSpells") == "1")
        ReadBook()
        local count = #known
        assert(count > 0 and #future == 0, #future)
        local changes = 0
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("SPELLS_CHANGED")
        frame:SetScript("OnEvent", function() changes = changes + 1 end)
        SetCVar("spellBookHideFutureSpells", 0)
        ReadBook()
        assert(#known == count and #future > 0 and changes == 1, changes)
        "#,
    )
    .unwrap();
}

/// A known later rank excludes the earlier ones, over more than one rank.
#[cfg(feature = "client-wowforever")]
#[test]
fn an_earlier_rank_of_a_known_spell_is_no_future_row() {
    env_at_level_20()
        .exec(
            r#"
            local function has(id) return Book.FindSpellBookSlotForSpell(id, true, true, true) ~= nil end
            -- Heroic Strike, ranks 1 to 4. The data links each rank to the one before it.
            A_Admin.SetPlayerClass(1)
            local function rows()
                local found = {}
                for _, id in ipairs({78, 284, 285, 1608}) do found[#found + 1] = tostring(has(id)) end
                return table.concat(found, " ")
            end
            for _, id in ipairs({78, 284, 285}) do A_Admin.UnlearnSpell(id) end
            assert(rows() == "true true true true", rows())
            A_Admin.LearnSpell(285)
            assert(rows() == "false false true true", rows())
            "#,
        )
        .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn the_original_book_shows_the_level_of_a_future_spell() {
    let env = crate::common::forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(
        r#"
        local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
        if popup then popup:GetButton2():Click() end
        A_Admin.SetManualClock(100)
        SetCVar('spellBookHideFutureSpells', 0)
        SetCVar('ShowAllSpellRanks', 1)
        A_Admin.SetPlayerLevel(20)
        A_Admin.SetPlayerPower(100000, 100000, 0)
        PlayerSpellsUtil.ToggleSpellBookFrame(); A_Admin.AdvanceTime(.6)
        local book = PlayerSpellsFrame.SpellBookFrame
        local function row(id, knownOnly)
            local item = book:GoToSpell(id, knownOnly); A_Admin.AdvanceTime(.6)
            assert(item and item:IsVisible(), 'no row: ' .. id)
            return item
        end
        -- Hammer of Justice, rank 2, and a rank that the player could learn now.
        local item = row(5588, false)
        assert(item.RequiredLevel:IsShown())
        assert(item.RequiredLevel:GetText() == SPELLBOOK_AVAILABLE_AT:format(24), item.RequiredLevel:GetText())
        assert(item.Button.Icon:IsDesaturated())
        item.Button:Click()
        assert(C_Spell.GetSpellCooldown(5588).duration == 0, 'a click must not cast')
        item = row(853, true)
        assert(not item.RequiredLevel:IsShown() and not item.Button.Icon:IsDesaturated())
        A_Admin.UnlearnSpell(853); A_Admin.AdvanceTime(.6)
        item = row(853, false)
        assert(item.RequiredLevel:GetText() == SPELLBOOK_TRAINABLE, item.RequiredLevel:GetText())
        "#,
    )
    .unwrap();
}

#[test]
fn the_book_has_the_order_of_the_client() {
    env_at_level_20()
        .exec(
            r#"
            local function key(info)
                local later = info.itemType == Enum.SpellBookItemType.FutureSpell
                local rank = tonumber((info.subName or ""):match("^Rank (%d+)$")) or 0
                local level = info.level > 20 and info.level or 0
                return string.format("%d %03d %d %s\1%03d", later and 1 or 0, level,
                    info.isPassive and 1 or 0, info.name, rank)
            end
            local count, passives = 0, 0
            for index = 1, Book.GetNumSpellBookSkillLines() do
                local line = Book.GetSpellBookSkillLineInfo(index)
                local last
                local isProfession = line.name == "Mining" or line.name == "Blacksmithing"
                for slot = line.itemIndexOffset + 1, line.itemIndexOffset + line.numSpellBookItems do
                    local info = Book.GetSpellBookItemInfo(slot, Bank)
                    info.level = Book.GetSpellBookItemLevelLearned(slot, Bank)
                    local this = key(info)
                    assert(isProfession or not last or last <= this, this)
                    last, count = this, count + 1
                    passives = passives + (info.isPassive and 1 or 0)
                end
            end
            assert(count > 20 and passives > 1, count .. " and " .. passives)
            "#,
        )
        .unwrap();
}
