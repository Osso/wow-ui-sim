//! `Enum` and `Constants` of Retail, PTR and Forever against the documentation and the capture.
#![cfg(any(
    all(feature = "client-retail", feature = "retail-12-1-5"),
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

/// Run `body` for the `Enum` and `Constants` of the ordinary and the secure environment.
fn check_both_environments(body: &str) {
    WowLuaEnv::new()
        .unwrap()
        .exec(&format!(
            r#"
            for _, env in ipairs({{ _G, __secureenv }}) do
                local Enum, Constants = env.Enum, env.Constants
                {body}
            end
            "#
        ))
        .unwrap();
}

#[test]
fn documented_enums_have_exactly_the_documented_members() {
    // ExpansionLandingPageConstantsDocumentation.lua, HousingUIDocumentation.lua.
    check_both_environments(
        r#"
        local function assertExactly(name, expected)
            local count = 0
            for member, value in pairs(Enum[name]) do
                assert(expected[member] == value, name .. "." .. member)
                count = count + 1
            end
            assert(count == Enum[name .. "Meta"].NumValues, name .. " count")
        end
        assertExactly("ExpansionLandingPageType", { None = 0, Midnight = 1 })
        assertExactly("HousingItemToastType",
            { Room = 0, Fixture = 1, Customization = 2, Decor = 3, HouseType = 4 })
        "#,
    );
}

#[test]
fn enum_metadata_keeps_the_unsigned_maximum() {
    check_both_environments(
        r#"
        assert(Enum.ChatToxityFilterOptOutMeta.MaxValue == 4294967295)
        assert(Enum.CombatLogObjectMeta.MaxValue == 2147483648)
        "#,
    );
}

#[test]
fn documentation_adds_absent_enums_and_constants() {
    check_both_environments(
        r#"
        assert(Enum.AutoCompleteEntryFlagMeta.MaxValue == 256)
        assert(Constants.CAAConstants.CAASamePercentThrottleTime == 10)
        assert(Constants.CAAConstants.CAAPulsePlayerHealthPercentDefault == 0)
        assert(Constants.CAAConstants.CAAEnabledDefault == false)
        "#,
    );
}

#[test]
fn documentation_does_not_replace_a_captured_constant() {
    // The documentation shows these two unsigned.
    check_both_environments(
        r#"
        assert(Constants.CombatLogObjectMasks.COMBATLOG_OBJECT_SPECIAL_MASK == -65536)
        assert(Constants.CombatLogObjectTargetMasks.COMBATLOG_OBJECT_RAID_MASK == -1)
        "#,
    );
}

#[test]
fn the_capture_gives_the_constants_that_the_documentation_cannot_express() {
    check_both_environments(
        r#"
        local weapons = Constants.ITEM_WEAPON_SUBCLASSConstants
        assert(weapons.ITEM_WEAPON_SUBCLASS_MASK == 2097151)
        assert(weapons.ITEM_WEAPON_SUBCLASS_IS2HWEAPON_MASK == 1049954)
        assert(Constants.HousingConsts.NeighborhoodNameMinCharacters == 3)
        assert(Constants.HousingConsts.NeighborhoodNameMaxCharacters == 50)
        "#,
    );
    // The Retail capture has 5, the PTR and Forever captures have 9.
    let slots = if cfg!(feature = "client-retail") {
        5
    } else {
        9
    };
    check_both_environments(&format!(
        "assert(Constants.InventoryConstants.NumAccountBankSlots == {slots})"
    ));
}

#[test]
fn a_constant_that_the_client_does_not_have_is_nil() {
    check_both_environments(
        r#"
        assert(Constants.InventoryConstants.NumBankBagSlots == nil)
        assert(Constants.InventoryConstants.NumGenericBankSlots == nil)
        assert(Constants.QuestInfoLuaConsts == nil, "name of the documentation")
        assert(Constants.AbsentConsts == nil, "a read makes no table")
        "#,
    );
}

#[test]
fn enums_without_documentation_follow_the_capture() {
    check_both_environments(
        r#"
        assert(Enum.HousingDecorModelType.M3 == 3)
        assert(Enum.HousingDecorModelTypeMeta.NumValues == 4)
        assert(Enum.ItemModification.RedirectedBaseStats == 64)
        assert(Enum.ItemCreationContext.BonusRoll_5 == 191)
        "#,
    );
}

#[test]
fn metadata_of_a_64_bit_flag_enum_is_text() {
    check_both_environments(
        r#"
        for _, name in ipairs({ "AccountStateLoadedFlags", "CreateAllAccountData" }) do
            local meta = Enum[name .. "Meta"]
            assert(meta.MinValue == "0x0000000000000000", name .. " minimum")
            assert(meta.MaxValue == "0x0000400000000000", name .. " maximum")
            assert(meta.NumValues == "0x0000000000000030", name .. " count")
        end
        "#,
    );
}

/// Not in wowless of these clients. All but the two `Forbidden*` enums were in a live 12.0 client.
#[test]
fn enums_that_the_client_removed_are_absent() {
    check_both_environments(
        r#"
        local removed = [[
            AssertDomain BattlePetAbilityFlag BattlePetAbilitySlot BattlePetAbilityTargets
            BattlePetAbilityTurnFlag BattlePetAbilityTurnType BattlePetAbilityType
            BattlePetEffectFlags BattlePetEffectParamType BattlePetEvent BattlePetNpcEmote
            BattlePetNpcTeamFlag BattlePetSpeciesFlags BattlePetStateFlag BattlePetTypes
            BattlePetVisualFlag BattlePetVisualRange BattlepetDbFlags BattlepetDeletedReason
            BattlepetSlotLockCheat ChatMessagingLockdownReason ClientDebugAISpellReadyStatus
            DungeonEncounterFlags DungeonEncounterTriggerType DungeonEncounterXCreatureFlags
            EncounterEventFlags ErrorDomain ForbiddenAspectInheritance
            ForbiddenScriptObjectAspect PetbattleAuraStateFlags PetbattleCheatFlags
            PetbattleEffectFlags PetbattleEffectType PetbattleEnviros
            PetbattleInputMoveMsgDebugFlag PetbattleMoveType PetbattlePboid PetbattlePetStatus
            PetbattlePlayer PetbattlePlayerInputFlags PetbattleResult PetbattleSlotAbility
            PetbattleSlotResult PetbattleTrapstatus PetbattleType RolodexContextIDType
        ]]
        for name in removed:gmatch("%S+") do
            assert(Enum[name] == nil and Enum[name .. "Meta"] == nil, name)
        end
        assert(Enum.GameRule.NoMultiboxing == nil)
        "#,
    );
}

#[test]
fn numeric_globals_follow_the_capture() {
    let values = if cfg!(feature = "client-retail") {
        "10, 11, 4, 7"
    } else if cfg!(feature = "client-ptr") {
        "10, 11, 5, 9"
    } else {
        "0, 1, 5, 9"
    };
    let check = format!(
        r#"
        local previous, levels, stats, results = {values}
        assert(LE_EXPANSION_LEVEL_PREVIOUS == previous, "previous expansion")
        assert(NUM_LE_EXPANSION_LEVELS == levels, "expansions")
        assert(NUM_LE_UNIT_STATS == stats, "stats")
        assert(NUM_LE_CHARACTER_UNDELETE_RESULTS == results, "undelete results")
        for _, name in ipairs({{
            "LE_FRAME_TUTORIAL_LINK_TRANSMOG_OUTFIT", "NUM_LE_AUTOCOMPLETE_PRIORITYS",
            "LE_SCRIPT_BINDING_TYPE_EXTRINSIC", "NUM_LE_SCRIPT_BINDING_TYPES",
        }}) do
            assert(_G[name] == nil, name)
        end
        "#
    );
    WowLuaEnv::new().unwrap().exec(&check).unwrap();
}

#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
#[test]
fn discord_ids_are_text() {
    check_both_environments(
        r#"
        for _, kind in ipairs({ "Channel", "Guild", "", "Lobby", "Member", "Message" }) do
            local name = "Discord" .. kind .. "ID"
            assert(Enum[name].InvalidDiscordID == "0x0000000000000000", name)
            local meta = Enum[name .. "Meta"]
            assert(meta.MinValue == "0x0000000000000000", name)
            assert(meta.MaxValue == "0x0000000000000000", name)
            assert(meta.NumValues == "0x0000000000000001", name)
        end
        "#,
    );
}

#[test]
fn a_documented_enum_starts_with_its_documented_members() {
    // CooldownViewerSettingsConstants.lua adds the two Hidden members later;
    // `secure_capsule` checks them after the login.
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(Enum.CooldownViewerCategory.HiddenActive == nil)
        assert(Enum.CooldownViewerCategory.HiddenPassive == nil)
        assert(Enum.CooldownViewerCategory.Essential == 0)
        assert(Enum.ExpansionLandingPageType.WarWithin == nil, "undocumented member")
        "#,
    )
    .unwrap();
}
