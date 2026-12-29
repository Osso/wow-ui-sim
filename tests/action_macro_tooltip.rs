//! Simulator assumptions for macro directives, not native macro evaluation.
use wow_ui_sim::lua_api::WowLuaEnv;
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
use wow_ui_sim::lua_api::state::ToyData;

#[test]
fn explicit_macro_icon_is_returned_by_both_action_texture_queries_after_edit() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        local first = "Interface\\Icons\\INV_Misc_QuestionMark"
        local second = "Interface\\Icons\\INV_Misc_Star_01"
        local id = CreateMacro("IconProbe", first, "/say x")
        A_Admin.SetMacroActionSlot(171, id)
        local kind, actual = GetActionInfo(171)
        assert(kind == "macro" and actual == id)
        assert(HasAction(171) and C_ActionBar.HasAction(171))
        assert(GetActionTexture(171) == first, "legacy macro texture must match stored icon")
        assert(C_ActionBar.GetActionTexture(171) == first, "C_ActionBar macro texture must match stored icon")

        EditMacro(id, nil, second, nil)
        assert(GetActionTexture(171) == second, "legacy macro texture must reflect edit")
        assert(C_ActionBar.GetActionTexture(171) == second, "C_ActionBar macro texture must reflect edit")
    "#).unwrap();
}

#[test]
fn macro_icon_queries_follow_move_clear_delete_and_empty_icon() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local icon = "Interface\\Icons\\INV_Misc_QuestionMark"
        local id = CreateMacro("IconProbe", icon, "/say x")
        A_Admin.SetMacroActionSlot(171, id)
        PickupAction(171)
        assert(not HasAction(171) and not C_ActionBar.HasAction(171), "pickup must clear source")
        assert(GetActionTexture(171) == nil and C_ActionBar.GetActionTexture(171) == nil, "source textures must clear")
        PlaceAction(172)
        assert(HasAction(172) and C_ActionBar.HasAction(172), "place must populate destination")
        assert(GetActionInfo(172) == "macro", "destination must remain a macro")
        assert(GetActionTexture(172) == icon, "legacy destination texture must follow macro")
        assert(C_ActionBar.GetActionTexture(172) == icon, "C_ActionBar destination texture must follow macro")

        A_Admin.ClearActionSlot(172)
        assert(not HasAction(172) and not C_ActionBar.HasAction(172))
        assert(GetActionTexture(172) == nil and C_ActionBar.GetActionTexture(172) == nil)

        A_Admin.SetMacroActionSlot(171, id)
        DeleteMacro(id)
        assert(not HasAction(171) and not C_ActionBar.HasAction(171))
        assert(GetActionTexture(171) == nil and C_ActionBar.GetActionTexture(171) == nil)

        local empty = CreateMacro("EmptyIconProbe", "", "/say x")
        A_Admin.SetMacroActionSlot(171, empty)
        assert(HasAction(171) and C_ActionBar.HasAction(171))
        assert(GetActionInfo(171) == "macro")
        assert(GetActionTexture(171) == nil and C_ActionBar.GetActionTexture(171) == nil)
    "#,
    )
    .unwrap();
}

#[test]
fn spell_action_texture_queries_remain_nonempty_and_equal() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetActionSlot(171, 853)
        assert(HasAction(171) and C_ActionBar.HasAction(171))
        assert(GetActionInfo(171) == "spell")
        local texture = GetActionTexture(171)
        assert(type(texture) == "string" and texture ~= "")
    "#,
    )
    .unwrap();
    // The stock Wrath files have no C_ActionBar.
    #[cfg(not(feature = "client-wrath"))]
    env.exec("assert(C_ActionBar.GetActionTexture(171) == GetActionTexture(171))")
        .unwrap();
}

/// The macro command words are the strings of the client's GlobalStrings table. Sources, in
/// `crates/sim-data-profile/data/`: `global_strings_retail.rs` (12.1.5.70448),
/// `global_strings_ptr.rs` (12.1.7.70493), `global_strings_wowforever.rs` (1.60.1.70707),
/// `global_strings_mists.rs` (5.5.4.70268), `global_strings_classic.rs` (Era 1.15.9.70003;
/// Anniversary INFERRED same) and `global_strings.rs` for Wrath (CSV export, build unknown;
/// the Wrath vendor `FrameXML/GlobalStrings.lua` has the same values).
#[test]
fn slash_command_words_are_the_strings_of_the_client() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(SLASH_CAST3 == "/cast" and SLASH_CAST4 == "/spell", SLASH_CAST3)
        assert(SLASH_USE1 == "/use" and SLASH_CASTRANDOM1 == "/castrandom")
    "#,
    )
    .unwrap();
}

/// Clean room answer 242 section 7: the values of a macro on Retail, PTR and Forever.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn macro_action_info_names_what_the_macro_shows() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        A_Admin.SetPlayerClass(2)
        local id = CreateMacro("Shows", "134400", "/say x", false)
        A_Admin.SetMacroActionSlot(171, id)
        local function Info(body)
            EditMacro(id, "Shows", "134400", body)
            assert(select('#', GetActionInfo(171)) == 3, body)
            local kind, value, subtype = GetActionInfo(171)
            assert(kind == "macro", body)
            return value, subtype
        end
        local function Expect(body, value, subtype)
            local actual, actualSubtype = Info(body)
            assert(actual == value and actualSubtype == subtype,
                body .. ": " .. tostring(actual) .. " " .. tostring(actualSubtype))
        end
        for _, body in ipairs({"/cast Flash of Light", "#showtooltip\n/cast Flash of Light"}) do
            local spell, subtype = Info(body)
            assert(subtype == "spell" and C_Spell.GetSpellName(spell) == "Flash of Light", body)
        end
        -- The value of an item or a mount is the zero-based slot: 170 for slot 171.
        Expect("/use item:6948", 170, "item")
        Expect("/castrandom item:6948, item:19168", 170, "item")
        -- An item without a spell, a macro with nothing and an unknown name.
        Expect("/equip item:19168", id, "")
        Expect("/say x", id, "")
        Expect("#showtooltip No Such Spell\n/cast Flash of Light", id, "")
        -- A spell that the player does not know (clean room answer 241 section 4).
        Expect("/cast Frostbolt", id, "")
    "##,
    )
    .unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
const MOUNT_MACRO_HELPERS: &str = r##"
        id = CreateMacro("Ride", "134400", "/say x", false)
        A_Admin.SetMacroActionSlot(171, id)
        function Expect(text, value, subtype)
            EditMacro(id, "Ride", "134400", "/cast " .. text)
            local _, actual, actualSubtype = GetActionInfo(171)
            assert(actual == value and actualSubtype == subtype,
                text .. ": " .. tostring(actual) .. " " .. tostring(actualSubtype))
        end
        function Mount(mountID)
            local name, spell, _, _, _, _, _, _, _, _, collected =
                C_MountJournal.GetMountInfoByID(mountID)
            return name, spell, collected
        end
"##;

/// Clean room answer 248: the spell of a collected mount of the journal is a known name, and
/// no book spell. A mount that is not collected is not known.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn a_collected_mount_is_a_known_spell_name() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(MOUNT_MACRO_HELPERS).unwrap();
    env.exec(if cfg!(feature = "client-wowforever") {
        "MISSING = 69"
    } else {
        "MISSING = 1039"
    })
    .unwrap();
    env.exec(
        r##"
        local horse, horseSpell, hasHorse = Mount(6)
        local missing, _, hasMissing = Mount(MISSING)
        assert(hasHorse and not hasMissing, horse .. ", " .. missing)
        -- The value of a mount is the zero-based slot: 170 for slot 171.
        Expect(horse, 170, "MOUNT")
        Expect("!" .. horse:lower() .. "()", 170, "MOUNT")
        Expect(missing, id, "")
        assert(not C_SpellBook.IsSpellInSpellBook(horseSpell))
        A_Admin.UncollectMount(6)
        Expect(horse, id, "")
        A_Admin.CollectMount(6)
        Expect(horse, 170, "MOUNT")
    "##,
    )
    .unwrap();
}

/// Forever: the spell that a bare name gives the seeded level 60 paladin, from the ranks of
/// `data/spellbook/wowforever.tsv` (DB2 1.60.1.70707) and the rule of clean room answer 243
/// section 4, the highest number in the subtext: Flash of Light Rank 6 and Hammer of Justice
/// Rank 4.
#[cfg(feature = "client-wowforever")]
const PALADIN_NAME_SPELLS: &str = "FLASH, HAMMER = 19943, 10308";
/// Retail: one paladin spell per name. The IDs and names are in
/// `data/db2/retail-12.1.5.70783/SpellName.csv`. PTR has no SpellName table here: INFERRED same.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
const PALADIN_NAME_SPELLS: &str = "FLASH, HAMMER = 19750, 853";

/// A paladin with the macro `Heal` on action slot 171. `Data` checks the values that the data
/// of each macro slot has. `Shown` checks the nested block of the shown spell or item and
/// gives the text of the line after it. `Cast` gives the spell that `/cast text` names.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn macro_tooltip_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(PALADIN_NAME_SPELLS).unwrap();
    env.exec(
        r##"
        A_Admin.SetPlayerClass(2)
        ID = CreateMacro("Heal", "134400", "/say x", false)
        A_Admin.SetMacroActionSlot(171, ID)
        function Data(body)
            EditMacro(ID, "Heal", "134400", body)
            local data = assert(C_TooltipInfo.GetAction(171), body)
            assert(data.type == 25 and data.id == ID,
                body .. ": " .. tostring(data.type) .. " " .. tostring(data.id))
            assert(type(data.dataInstanceID) == "number", body)
            assert(data.guid == nil and data.hyperlink == nil and data.overrideItemLevel == nil, body)
            return data
        end
        function Shown(body, tooltipType, tooltipID)
            local lines = Data(body).lines
            local nested = lines[1]
            assert(nested.type == 19 and nested.leftText == "",
                body .. ": " .. tostring(nested.type) .. " " .. tostring(nested.leftText))
            assert(nested.tooltipType == tooltipType and nested.tooltipID == tooltipID,
                body .. ": " .. tostring(nested.tooltipType) .. " " .. tostring(nested.tooltipID))
            return lines[2].leftText
        end
        function Cast(text)
            EditMacro(ID, "Heal", "134400", "/cast " .. text)
            local _, value, subtype = GetActionInfo(171)
            return subtype == "spell" and value or nil
        end
        function NameOnly(body)
            local lines = Data(body).lines
            assert(#lines == 1 and lines[1].leftText == "Heal", body .. ": " .. lines[1].leftText)
            local color = lines[1].leftColor
            assert(color.r == 1 and color.g == 1 and color.b == 1, body)
        end
        "##,
    )
    .unwrap();
    env
}

/// The icon and the cooldown of a macro follow its result, not its first cast line.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn macro_icon_and_cooldown_follow_the_result() {
    macro_tooltip_env()
        .exec(
            r##"
        local function Shows(body)
            EditMacro(ID, "Heal", "134400", body)
            local _, spell, subtype = GetActionInfo(171)
            assert(subtype == "spell", body)
            return spell
        end
        local hammer = Shows("/cast Hammer of Justice")
        local flash = Shows("/cast Flash of Light")
        C_Spell.PickupSpell(flash)
        PlaceAction(172)
        ClearCursor()
        A_Admin.SetSpellCooldown(flash, 20)
        local function Expect(body, spell, duration)
            assert(Shows(body) == spell, body)
            local info = C_ActionBar.GetActionCooldown(171)
            assert(info.duration == duration, body .. ": " .. info.duration)
            local object = C_ActionBar.GetActionCooldownDuration(171)
            assert(object:GetTotalDuration() == duration, body)
        end
        Expect("/cast Flash of Light", flash, 20)
        assert(GetActionTexture(171) == GetActionTexture(172), GetActionTexture(171))
        Expect("#showtooltip Flash of Light\n/cast Hammer of Justice", flash, 20)
        Expect("/cast Hammer of Justice", hammer, 0)
        Expect("#showtooltip Hammer of Justice\n/cast Flash of Light", hammer, 0)
    "##,
        )
        .unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn macro_tooltip_shows_the_spell_or_item_of_the_command_lines() {
    macro_tooltip_env()
        .exec(
            r##"
        local flash = C_Spell.GetSpellName(19750)
        local hammer = C_Spell.GetSpellName(853)
        local hearthstone = C_Item.GetItemInfo(6948)
        assert(Shown("#showtooltip\n/cast " .. flash, 1, FLASH) == flash)
        local choice = "#showtooltip\n/cast [combat] " .. flash .. "; " .. hammer
        assert(Shown(choice, 1, HAMMER) == hammer)
        assert(Shown("#showtooltip\n/use item:6948", 0, 6948) == hearthstone)
        assert(Shown("#showtooltip item:6948", 0, 6948) == hearthstone)
        -- Only a macro of the re-evaluated kind has dynamic data.
        assert(Data(choice).hasDynamicData == true)
        assert(Data("/say x").hasDynamicData == nil)
        "##,
        )
        .unwrap();
}

/// A macro whose result is an item has the icon, tooltip, action values and cooldown of the
/// item. Item data: Hearthstone is item 6948 with icon 134414 (`INV_Misc_Rune_01`) and a use
/// spell.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn a_macro_of_an_item_shows_the_item() {
    macro_tooltip_env()
        .exec(
            r##"
        A_Admin.AddBagItem(0, 1, 6948, 1)
        assert(Shown("#showtooltip\n/use Hearthstone", 0, 6948) == "Hearthstone")
        local kind, value, subtype = GetActionInfo(171)
        -- The value of an item is the zero-based slot: 170 for slot 171.
        assert(kind == "macro" and value == 170 and subtype == "item", tostring(value))
        local icon = GetActionTexture(171)
        assert(icon:lower():find("inv_misc_rune_01", 1, true), icon)
        assert(C_ActionBar.GetActionCooldown(171).duration == 0)
        A_Admin.SetItemCooldown(6948, 30)
        local info = C_ActionBar.GetActionCooldown(171)
        assert(info.duration == 30, info.duration)
        "##,
        )
        .unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn macro_tooltip_is_the_name_without_showtooltip_or_a_result() {
    macro_tooltip_env()
        .exec(
            r##"
        local flash = C_Spell.GetSpellName(19750)
        NameOnly("/cast " .. flash)
        NameOnly("#show " .. flash .. "\n/cast " .. flash)
        NameOnly("#showtooltip")
        NameOnly("#showtooltip No Such Spell\n/cast " .. flash)
        "##,
        )
        .unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn macro_tooltip_shows_a_spell_only_when_the_player_knows_it() {
    macro_tooltip_env()
        .exec(
            r##"
        local frostbolt = C_Spell.GetSpellName(116)
        local body = "#showtooltip\n/cast " .. frostbolt
        NameOnly(body)
        A_Admin.LearnSpell(116)
        assert(Shown(body, 1, 116) == frostbolt)
        "##,
        )
        .unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn macro_tooltip_shows_an_equipment_set_and_a_collected_toy() {
    let env = macro_tooltip_env();
    env.state().borrow_mut().world.toys.push(ToyData {
        item_id: 6948,
        name: "Hearthstone".to_string(),
        icon: 134414,
        is_collected: true,
        is_usable: true,
    });
    env.exec(
        r##"
        A_Admin.EquipItem(1, 12640)
        C_EquipmentSet.CreateEquipmentSet("Tank", 132089)
        local set = C_EquipmentSet.GetEquipmentSetID("Tank")
        assert(Shown("#showtooltip\n/equipset Tank", 14, set ~= 0 and set or nil) == "Tank")
        assert(Shown("#showtooltip\n/use item:6948", 19, 6948) == "Hearthstone")
        "##,
    )
    .unwrap();
}

/// Clean room answer 243 section 3: these clients have no `ATTACK` branch.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn the_attack_spell_is_a_spell_like_any_other() {
    macro_tooltip_env()
        .exec(
            r##"
        local attack = C_Spell.GetSpellName(6603)
        NameOnly("/cast " .. attack)
        assert(Shown("#showtooltip\n/cast " .. attack, 1, 6603) == attack)
        A_Admin.SetActionSlot(172, 6603)
        local data = C_TooltipInfo.GetAction(172)
        assert(data.type == 1 and data.lines[1].leftText == attack, tostring(data.lines[1].leftText))
        "##,
        )
        .unwrap();
}

/// Answer 399: Forever has no text for this spell. The rows are the ones of the screen, not the data lines.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn the_attack_spell_shows_its_name_and_the_text_of_the_client() {
    let has_text = !cfg!(feature = "client-wowforever");
    let env = macro_tooltip_env();
    crate::common::add_tooltip_data_setters(&env);
    env.exec(&format!("HAS_TEXT = {has_text}")).unwrap();
    env.exec(
        r##"
        local name, text = C_Spell.GetSpellName(6603), C_Spell.GetSpellDescription(6603)
        assert((text ~= "") == HAS_TEXT, tostring(text))
        A_Admin.SetActionSlot(172, 6603)
        for _, show in ipairs({ { "SetAction", 172 }, { "SetSpellByID", 6603 } }) do
            GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
            GameTooltip[show[1]](GameTooltip, show[2])
            assert(GameTooltipTextLeft1:GetText() == name, show[1])
            assert(GameTooltip:NumLines() == (HAS_TEXT and 2 or 1), show[1] .. GameTooltip:NumLines())
            assert(not HAS_TEXT or GameTooltipTextLeft2:GetText() == text, show[1])
        end
        "##,
    )
    .unwrap();
}

/// Clean room answer 243 section 4. Of two spells of one name, the higher number in the
/// subtext is first.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn macro_name_lookup_removes_one_mark_and_reads_the_subtext() {
    macro_tooltip_env()
        .exec(
            r##"
        A_Admin.SetPet({ icon = 'icon', name = 'Wolf', level = 10, healthMax = 100 })
        A_Admin.SetPetSpells('[{"spellId": 2649, "name": "Growl", "subtext": "Rank 1", "icon": 132270},'
            .. '{"spellId": 17253, "name": "Growl", "subtext": "Rank 2", "icon": 132270}]')
        assert(Cast("Growl") == 17253)
        assert(Cast("!growl") == 17253)
        assert(Cast("!!Growl") == nil)
        assert(Cast("Growl()") == 17253)
        assert(Cast("growl(rank 1)") == 2649)
        assert(Cast("Growl (Rank 1)") == nil)
        assert(Cast("Growl(Rank 3)") == nil)
        "##,
        )
        .unwrap();
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn macro_name_lookup_puts_pet_spells_last_and_names_passives() {
    macro_tooltip_env()
        .exec(
            r##"
        local flash = C_Spell.GetSpellName(19750)
        local own = Cast(flash)
        assert(own)
        A_Admin.SetPet({ icon = 'icon', name = 'Wolf', level = 10, healthMax = 100 })
        A_Admin.SetPetSpells('[{"spellId": 2649, "name": "Flash of Light", "subtext": "Rank 99", "icon": 132270},'
            .. '{"spellId": 17253, "name": "Growl", "icon": 132270, "passive": true},'
            .. '{"spellId": 3716, "name": "Growl", "icon": 132270}]')
        assert(Cast(flash) == own, tostring(Cast(flash)))
        -- The spell without a subtext wins over the passive one, which arrived first.
        assert(Cast("Growl") == 3716)
        assert(Cast("Growl(" .. SPELL_PASSIVE .. ")") == 17253)
        "##,
        )
        .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn macro_name_lookup_gives_the_highest_known_rank() {
    macro_tooltip_env()
        .exec(
            r##"
        A_Admin.SetPlayerLevel(30)
        A_Admin.LearnSpell(19939)
        A_Admin.LearnSpell(19750)
        assert(Cast("Flash of Light") == 19939, tostring(Cast("Flash of Light")))
        assert(Cast("Flash of Light(Rank 1)") == 19750)
        assert(Cast("Flash of Light(Rank 3)") == nil)
        "##,
        )
        .unwrap();
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn action_macro_tooltip_tracks_edits_and_directive_boundaries() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r##"
        local id = CreateMacro("Probe", "icon", "/say hello")
        A_Admin.SetMacroActionSlot(171, id)
        local kind, actual = GetActionInfo(171)
        assert(kind == "macro" and actual == id)
        assert(HasAction(171) and C_ActionBar.HasAction(171))
        assert(C_ActionBar.IsMacroActionWithShowTooltip(171) == false)
        for _, body in ipairs({"#showtooltip", "  #showtooltip spell", "/say x\r\n\t#showtooltip\t[help] spell"}) do
            EditMacro(id, nil, nil, body)
            assert(C_ActionBar.IsMacroActionWithShowTooltip(171) == true, body)
        end
        for _, body in ipairs({"", "#show", "#showtooltipExtra", "#showtooltip:foo", "#SHOWTOOLTIP", "/say #showtooltip", "#showtooltip[help]"}) do
            EditMacro("Probe", nil, nil, body)
            assert(C_ActionBar.IsMacroActionWithShowTooltip(171) == false, body)
        end
        EditMacro(id, nil, nil, "#showtooltip")
        assert(C_ActionBar.IsMacroActionWithShowTooltip(171))
        PickupMacro(id)
        RunMacro(id)
        DeleteMacro(id)
        assert(not HasAction(171))
        assert(C_ActionBar.IsMacroActionWithShowTooltip(171) == false)
        local replacement = CreateMacro("Replacement", "icon", "/say no directive")
        assert(replacement == id)
        assert(not HasAction(171))
        A_Admin.SetMacroActionSlot(171, replacement)
        assert(C_ActionBar.IsMacroActionWithShowTooltip(171) == false)
    "##).unwrap();
    assert!(env.state().borrow().cursor_item.is_none());
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn action_macro_tooltip_slot_mutations_clear_old_associations() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().action_outfits.insert(173, 17);
    env.exec(
        r##"
        local id = CreateMacro("Move", "icon", "#showtooltip")
        assert(C_ActionBar.IsMacroActionWithShowTooltip(173) == false)
        A_Admin.SetMacroActionSlot(171, id)
        PickupAction(173); PlaceAction(171); ClearCursor()
        assert(GetActionInfo(171) == "outfit")
        assert(C_ActionBar.IsMacroActionWithShowTooltip(171) == false)
        A_Admin.SetMacroActionSlot(171, id)
        PickupAction(171); PlaceAction(173)
        assert(not HasAction(171))
        assert(GetActionInfo(173) == "macro")
        assert(C_ActionBar.IsMacroActionWithShowTooltip(173))
        A_Admin.SetActionSlot(173, 123)
        assert(GetActionInfo(173) == "spell")
        assert(C_ActionBar.IsMacroActionWithShowTooltip(173) == false)
        PickupMacro(id); PlaceAction(171)
        PickupAction(171, true); PlaceAction(172)
        assert(C_ActionBar.IsMacroActionWithShowTooltip(171))
        assert(C_ActionBar.IsMacroActionWithShowTooltip(172))
        PickupAction(171); PlaceAction(173)
        assert(not HasAction(171))
        assert(C_ActionBar.IsMacroActionWithShowTooltip(173))
        C_Spell.PickupSpell(456); PlaceAction(172); ClearCursor()
        assert(C_ActionBar.IsMacroActionWithShowTooltip(172) == false)
        A_Admin.ClearActionSlot(173)
        assert(C_ActionBar.IsMacroActionWithShowTooltip(173) == false)
        A_Admin.SetMacroActionSlot(171, id)
        A_Admin.ClearActionBars()
        assert(not HasAction(171))
        assert(C_ActionBar.IsMacroActionWithShowTooltip(171) == false)
        assert(not pcall(A_Admin.SetMacroActionSlot, 171, 9999))
        assert(not pcall(A_Admin.SetMacroActionSlot, 0, id))
        assert(not pcall(C_ActionBar.IsMacroActionWithShowTooltip, 0))
    "##,
    )
    .unwrap();
}

retail_12_1_0_ptr_bootstrap_fixture! {
    #[test]
    fn action_macro_tooltip_query_absent_on_retail() {
        let env = WowLuaEnv::new().unwrap();
        env.exec("assert(C_ActionBar.IsMacroActionWithShowTooltip == nil)")
            .unwrap();
        wow_ui_sim::ptr::compat_bootstrap::apply_post_load(&env);
        env.exec("assert(C_ActionBar.IsMacroActionWithShowTooltip == nil)")
            .unwrap();
    }
}
