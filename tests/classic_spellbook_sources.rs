//! The class sources of the Classic spell queries, with classes other than the default
//! paladin. See `docs/specs/spell-usability.md`.
#![cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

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

/// 114154 names Ardent Defender (31850, a paladin spell) or Divine Protection.
/// 394062 has a Thunder Clap (6343) sentence for a player who knows it.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_description_conditional_reads_the_spells_of_the_active_class() {
    let env = env(WARRIOR);
    run(
        &env,
        r#"
        local text = C_Spell.GetSpellDescription(114154)
        assert(text:find("Divine Protection", 1, true), text)
        assert(not text:find("Ardent Defender", 1, true), text)
        text = C_Spell.GetSpellDescription(394062)
        assert(text:find("Thunder Clap affects", 1, true), text)
        A_Admin.SetPlayerClass(8)
        text = C_Spell.GetSpellDescription(394062)
        assert(not text:find("Thunder Clap affects", 1, true), text)
    "#,
    );
}

#[cfg(not(feature = "client-mists"))]
mod class_table_book {
    use super::{MAGE, env, run};

    /// The legacy spell name of a book slot.
    const LEGACY_NAME: &str = if cfg!(feature = "client-wrath") {
        "legacyName = GetSpellName"
    } else {
        "legacyName = GetSpellBookItemName"
    };

    /// `data/spellbook/{era,wrath}.tsv`: a mage has Arcane, Fire and Frost; 133 is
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
            assert(legacyName(slot, "spell") == "Fireball", legacyName(slot, "spell"))
        "#,
        );
    }
}

#[cfg(feature = "client-mists")]
mod mists {
    use super::{MAGE, env, run};

    /// `tab(name)` gives the slot of each spell of a tab, its offSpecID and its specID.
    const HELPERS: &str = r#"
        function tab(wanted)
            for index = 1, GetNumSpellTabs() do
                local name, icon, offset, count, _, offSpecID, _, specID = GetSpellTabInfo(index)
                if name == wanted then
                    local slots = {}
                    for slot = offset + 1, offset + count do
                        local kind, id = GetSpellBookItemInfo(slot, "spell")
                        assert(kind == "SPELL", kind)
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

    #[test]
    fn legacy_tabs_hold_the_class_and_specializations_of_a_mage() {
        run(
            &mage(2),
            r#"
            local name, icon, offset = GetSpellTabInfo(1)
            assert(name == "General" and icon == 133741 and offset == 0, name)
            assert(GetSpellBookItemName(1, "spell") == "Auto Attack")
            assert(tab("Paladin") == nil and tab("Protection") == nil)
            assert(tab("General")[6603])
            local class, classOffSpec, classSpec = tab("Mage")
            assert(classOffSpec == 0 and classSpec == 0)
            local fire, fireOffSpec, fireSpec = tab("Fire")
            assert(fireOffSpec == 0 and fireSpec == 63)
            local frost, frostOffSpec, frostSpec = tab("Frost")
            assert(frostOffSpec == 64 and frostSpec == 64)
            assert(fire[133] and fire[108853] and frost[116])
            local spellName, _, id = GetSpellBookItemName(fire[108853], "spell")
            assert(spellName == "Inferno Blast" and id == 108853, spellName)
            assert(GetSpellBookItemTexture(fire[108853], "spell") == 610633)
            assert(GetSpecsForSpell(108853) == "Fire")
            assert(GetSpecsForSpell(fire[108853], "spell") == "Fire")
            assert(GetSpecsForSpell(116) == "Frost")
            assert(GetSpecsForSpell(6603) == nil)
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
            assert(names.General and names.Mage and names.Fire and names.Frost)
            assert(not names.Paladin and names.Frost.offSpecID == 64)
            local slot = C_SpellBook.FindSpellBookSlotForSpell(108853)
            assert(slot > names.Fire.itemIndexOffset)
            assert(C_SpellBook.GetSpellBookItemName(slot, bank) == "Inferno Blast")
            assert(C_SpellBook.GetSpellBookItemInfo(slot, bank).spellID == 108853)
            assert(C_SpellBook.IsSpellKnown(108853) and IsSpellKnown(108853))
            assert(not C_SpellBook.IsSpellKnown(116) and not IsSpellKnown(116))
            local function displays(specID, spell)
                for _, id in ipairs(C_SpecializationInfo.GetSpellsDisplay(specID)) do
                    if id == spell then return true end
                end
                return false
            end
            assert(displays(63, 108853) and displays(64, 116))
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
                table.insert(seen, IsSpellKnown(85256) and onBar(85256))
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
            assert(IsSpellKnown(2136) and not IsSpellKnown(108853))
            assert(tab("Mage")[2136])
            A_Admin.SetPlayerLevel(24)
            assert(IsSpellKnown(108853) and not IsSpellKnown(2136))
            assert(C_SpellBook.FindSpellBookSlotForSpell(2136) == nil)
            SetSpecialization(3)
            assert(IsSpellKnown(2136) and not IsSpellKnown(108853))
            A_Admin.SetSpec(2)
            assert(IsSpellKnown(108853) and not IsSpellKnown(2136))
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
            assert(IsSpellKnown(105361) and tab("Paladin")[105361])
            A_Admin.SetPlayerLevel(24)
            assert(IsSpellKnown(31801) and tab("Paladin")[31801])
            assert(not IsSpellKnown(105361) and not C_SpellBook.IsSpellKnown(105361))
            assert(C_SpellBook.FindSpellBookSlotForSpell(105361) == nil)
        "#,
        );
    }
}
