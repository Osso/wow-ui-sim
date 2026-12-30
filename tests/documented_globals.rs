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
