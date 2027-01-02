//! Tests for profession spells exposed through C_Spell and C_SpellBook.

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "client-retail")]
const READ_BLACKSMITHING_SELECTION: &str = r#"
    local slot = assert(C_SpellBook.FindSpellBookSlotForSpell(2018, true))
    local parent = CreateFrame("Frame")
    parent.spellOffset = slot - 1
    local button = CreateFrame("CheckButton", nil, parent)
    button:SetID(1)
    ProfessionSpellButtonMixin.UpdateSelection(button)
    return button:GetChecked()
"#;

#[cfg(feature = "client-retail")]
#[test]
fn professions_book_checks_only_the_open_profession() {
    with_blizzard_addon_startup_shape(&["Blizzard_ProfessionsBook"], &[], |env, loaded| {
        assert!(loaded.iter().any(|name| name == "Blizzard_ProfessionsBook"));
        let checked = [164, 186].map(|skill_line| {
            env.state().borrow_mut().crafting.active_base_profession_id = Some(skill_line);
            env.eval::<bool>(READ_BLACKSMITHING_SELECTION)
                .expect("original profession selection update")
        });
        assert_eq!(checked, [true, false]);
    });
}

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[cfg(feature = "client-retail")]
#[test]
fn professions_book_selection_consumer_preserves_invalid_slot_state() {
    test_timeout! {
    with_blizzard_addon_startup_shape(&["Blizzard_ProfessionsBook"], &[], |env, loaded| {
        assert!(loaded.iter().any(|name| name == "Blizzard_ProfessionsBook"));
        let checked: bool = env
            .eval(
                r#"
                local parent = { spellOffset = 0 }
                local button = { checked = true }
                function button:GetID() return 0 end
                function button:GetParent() return parent end
                function button:SetChecked(value) self.checked = value end
                ProfessionSpellButtonMixin.UpdateSelection(button)
                return button.checked
                "#,
            )
            .expect("the original ProfessionSpellButtonMixin consumer should run");

        // Preservation only: the original consumer at Blizzard_ProfessionsBook.lua:285
        // uses the return as a condition, so zero results and false both leave it unchecked.
        assert!(!checked);
    });
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn professions_book_selection_consumer_preserves_positive_out_of_range_slot() {
    test_timeout! {
    with_blizzard_addon_startup_shape(&["Blizzard_ProfessionsBook"], &[], |env, loaded| {
        assert!(loaded.iter().any(|name| name == "Blizzard_ProfessionsBook"));
        let checked: bool = env
            .eval(
                r##"
                local slot = 1
                while C_SpellBook.GetSpellBookItemInfo(slot, Enum.SpellBookSpellBank.Player) do
                    slot = slot + 1
                end
                assert(slot <= 1024)
                local parent = { spellOffset = 0 }
                local button = { checked = true, slot = slot }
                function button:GetID() return self.slot end
                function button:GetParent() return parent end
                function button:SetChecked(value) self.checked = value end
                ProfessionSpellButtonMixin.UpdateSelection(button)
                return button.checked
                "##,
            )
            .expect("the original ProfessionSpellButtonMixin consumer should run");

        // Preservation only: `UpdateSelection` uses the return as a condition.
        assert!(!checked);
    });
    }
}

#[test]
fn test_blacksmithing_spell_exists() {
    let env = env();
    let name: String = env.eval("return C_Spell.GetSpellInfo(2018).name").unwrap();
    assert_eq!(name, "Blacksmithing");
}

#[test]
fn test_smelt_copper_spell_exists() {
    let env = env();
    let name: String = env.eval("return C_Spell.GetSpellInfo(2657).name").unwrap();
    assert_eq!(name, "Smelt Copper");
}

#[test]
fn test_mining_spell_exists() {
    let env = env();
    let name: String = env.eval("return C_Spell.GetSpellInfo(2575).name").unwrap();
    assert_eq!(name, "Mining");
}

#[test]
fn test_mining_passive_spell_exists() {
    let env = env();
    let name: String = env.eval("return C_Spell.GetSpellInfo(2576).name").unwrap();
    assert_eq!(name, "Mining");
}

#[test]
fn test_blacksmithing_skill_line_in_spellbook() {
    let env = env();
    let name: String = env
        .eval(
            r#"
            local n = C_SpellBook.GetNumSpellBookSkillLines()
            for i = 1, n do
                local info = C_SpellBook.GetSpellBookSkillLineInfo(i)
                if info.name == "Blacksmithing" then return info.name end
            end
            return ""
            "#,
        )
        .unwrap();
    assert_eq!(name, "Blacksmithing");
}

#[test]
fn test_mining_skill_line_in_spellbook() {
    let env = env();
    let name: String = env
        .eval(
            r#"
            local n = C_SpellBook.GetNumSpellBookSkillLines()
            for i = 1, n do
                local info = C_SpellBook.GetSpellBookSkillLineInfo(i)
                if info.name == "Mining" then return info.name end
            end
            return ""
            "#,
        )
        .unwrap();
    assert_eq!(name, "Mining");
}

#[cfg(feature = "client-mists")]
#[test]
fn test_legacy_spell_tabs_expose_backing_skill_lines() {
    let env = env();
    let (tab_count, tab_name, item_offset, item_count): (i32, String, i32, i32) = env
        .eval(
            r#"
            local name, _, itemOffset, itemCount = GetSpellTabInfo(1)
            return GetNumSpellTabs(), name or "", itemOffset or -1, itemCount or -1
            "#,
        )
        .unwrap();

    assert!(tab_count > 1, "legacy spell tabs should expose skill lines");
    assert_eq!(tab_name, "General");
    assert_eq!(item_offset, 0);
    assert!(item_count > 0, "first spell tab should contain spells");
}

#[cfg(feature = "client-mists")]
#[test]
fn test_legacy_spellbook_item_globals_return_mists_shape() {
    let env = env();
    let (slot_type, action_id, name, spell_id, texture, spell_info_name, spell_texture, is_passive): (
        String,
        i32,
        String,
        i32,
        i32,
        String,
        i32,
        bool,
    ) = env
        .eval(
            r#"
            local slotType, actionID = GetSpellBookItemInfo(1, BOOKTYPE_SPELL)
            local name, _, spellID = GetSpellBookItemName(1, BOOKTYPE_SPELL)
            local texture = GetSpellBookItemTexture(1, BOOKTYPE_SPELL)
            local spellInfoName = GetSpellInfo(spellID)
            local _, spellTexture = GetSpellTexture(spellID)
            local isPassive = IsPassiveSpell(1, BOOKTYPE_SPELL)
            return slotType or "", actionID or 0, name or "", spellID or 0,
                texture or 0, spellInfoName or "", spellTexture or 0, isPassive
            "#,
        )
        .unwrap();

    assert_eq!(slot_type, "SPELL");
    assert_eq!(action_id, 6603);
    assert_eq!(name, "Auto Attack");
    assert_eq!(spell_id, 6603);
    assert!(texture > 0, "legacy texture should be a file data id");
    assert_eq!(spell_info_name, "Auto Attack");
    assert_eq!(
        spell_texture, texture,
        "legacy spell texture should match the spellbook item texture"
    );
    assert!(!is_passive);
}

#[cfg(feature = "client-mists")]
#[test]
fn legacy_spellbook_item_info_has_classic_shape() {
    let env = env();
    let has_retail_info: bool = env
        .eval(
            r#"
            local _, _, spellInfo = GetSpellBookItemInfo(1, BOOKTYPE_SPELL)
            return spellInfo ~= nil
            "#,
        )
        .unwrap();

    assert!(
        !has_retail_info,
        "legacy GetSpellBookItemInfo should not expose retail spellInfo"
    );
}

#[test]
fn test_spellbook_item_info_blacksmithing_slot() {
    let env = env();
    let (name, spell_id): (String, i32) = env
        .eval(
            r#"
            local n = C_SpellBook.GetNumSpellBookSkillLines()
            for i = 1, n do
                local line = C_SpellBook.GetSpellBookSkillLineInfo(i)
                if line.name == "Blacksmithing" then
                    local slot = line.itemIndexOffset + 1
                    local info = C_SpellBook.GetSpellBookItemInfo(slot)
                    return info.name, info.spellID
                end
            end
            return "", 0
            "#,
        )
        .unwrap();
    assert_eq!(name, "Blacksmithing");
    assert_eq!(spell_id, 2018);
}

/// The attribute 4:0x8000 of Mining (2576) hides its row on Retail and PTR; Forever does not have it.
#[test]
fn the_mining_line_shows_the_passive_rank_only_on_forever() {
    env()
        .exec(&format!(
            r#"
            local rows = {{}}
            for i = 1, C_SpellBook.GetNumSpellBookSkillLines() do
                local line = C_SpellBook.GetSpellBookSkillLineInfo(i)
                if line.name == "Mining" then
                    for j = 1, line.numSpellBookItems do
                        local info = C_SpellBook.GetSpellBookItemInfo(line.itemIndexOffset + j)
                        rows[info.spellID] = info
                    end
                end
            end
            assert(rows[2656] and C_SpellBook.IsSpellKnown(2576))
            local passive = rows[2576]
            assert((passive ~= nil) == {})
            assert(not passive or (passive.name == "Mining" and passive.isPassive))
            "#,
            cfg!(feature = "client-wowforever")
        ))
        .expect("the rows of the Mining line");
}

#[cfg(feature = "client-retail")]
#[test]
fn profession_book_displays_owned_action_spells() {
    with_blizzard_addon_startup_shape(&["Blizzard_ProfessionsBook"], &[], |env, _| {
        env.exec(
            r#"
            ProfessionsBookFrame:Show()
            local first, second = GetProfessions()
            FormatProfession(PrimaryProfession1, first)
            FormatProfession(PrimaryProfession2, second)
            local smith, mine = PrimaryProfession1, PrimaryProfession2
            assert(smith.SpellButton1:IsVisible())
            assert(smith.SpellButton1.spellString:GetText() == 'Blacksmithing')
            assert(not smith.SpellButton2:IsShown())
            assert(mine.SpellButton1:IsVisible() and mine.SpellButton2:IsVisible())
            assert(mine.SpellButton1.spellString:GetText() == 'Mining')
            assert(mine.SpellButton2.spellString:GetText() == 'Mining Journal')
        "#,
        )
        .unwrap();
    });
}
