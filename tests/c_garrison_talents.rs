//! Integration tests for the `C_Garrison.GetTalentUnlockWorldQuest` probe plus the
//! `GetGarrisonTalentCostString` global helper.
//!
//! Drives `Blizzard_AnimaDiversionUI/AnimaDiversionDataProvider.lua`
//! (`AnimaDiversionPinMixin:HaveEnoughAnimaToActivate` reads
//! `talentInfo.researchCurrencyCosts`,
//! `RefreshTooltip` reads the unlock-quest id) and
//! `vendor/wow-ui-source/Interface/AddOns/Blizzard_FrameXMLUtil/Mainline/GarrisonBaseUtils.lua`
//! (`GetGarrisonTalentCostString`).
#![cfg(modern_retail_api)]

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

fn seed_two_talents(env: &WowLuaEnv) {
    env.exec(r#"A_Admin.SetGarrisonTalentProgress([[{"observedAt":0,"talents":{},"unlockWorldQuests":{"202":67890}}]])"#).unwrap();
}

#[test]
fn get_talent_unlock_world_quest_returns_seeded_id() {
    let env = env();
    seed_two_talents(&env);
    let quest_id: f64 = env
        .eval("return C_Garrison.GetTalentUnlockWorldQuest(202)")
        .unwrap();
    assert_eq!(
        quest_id as i64, 67890,
        "unlock world quest id must round-trip the seeded value"
    );
}

#[test]
fn get_talent_unlock_world_quest_returns_nil_when_absent() {
    let env = env();
    seed_two_talents(&env);
    let kind: String = env
        .eval("return type(C_Garrison.GetTalentUnlockWorldQuest(201))")
        .unwrap();
    assert_eq!(
        kind, "nil",
        "talents without an unlock quest must return nil; the API is documented as MayReturnNothing"
    );
}

#[test]
fn cost_string_joins_seeded_rows_with_color_code() {
    let env = env();
    let formatted: String = env
        .eval(
            r#"
            local info = {researchCurrencyCosts = {
                {currencyType = 1820, currencyQuantity = 1500},
                {currencyType = 1822, currencyQuantity = 25},
            }}
            return GetGarrisonTalentCostString(info, false, "|cFFFFFFFF")
            "#,
        )
        .unwrap();
    assert_eq!(
        formatted, "|cFFFFFFFF1500|T1820:14|t|r |cFFFFFFFF25|T1822:14|t|r",
        "two-row cost string must concatenate with the supplied color prefix and reset suffix"
    );
}

#[test]
fn cost_string_omits_color_when_unset() {
    let env = env();
    let formatted: String = env
        .eval(
            r#"
            local info = {researchCurrencyCosts = {{currencyType = 1820, currencyQuantity = 500}}}
            return GetGarrisonTalentCostString(info, false)
            "#,
        )
        .unwrap();
    assert_eq!(
        formatted, "500|T1820:14|t",
        "missing color code arg must produce the bare quantity/icon glyph"
    );
}

#[test]
fn cost_string_abbreviates_when_requested() {
    let env = env();
    let formatted: String = env
        .eval(
            r#"
            local info = {researchCurrencyCosts = {
                {currencyType = 1820, currencyQuantity = 1500},
                {currencyType = 1822, currencyQuantity = 25},
            }}
            return GetGarrisonTalentCostString(info, true)
            "#,
        )
        .unwrap();
    assert!(
        formatted.contains("1.5k|T1820:14|t"),
        "abbreviated cost must collapse 1500 → 1.5k; got {formatted}"
    );
    assert!(
        formatted.contains("25|T1822:14|t"),
        "small quantities must stay un-abbreviated; got {formatted}"
    );
}

#[test]
fn cost_string_returns_nil_for_empty_cost_list() {
    let env = env();
    let kind: String = env
        .eval(
            r#"
            return type(GetGarrisonTalentCostString({researchCurrencyCosts = {}}, false))
            "#,
        )
        .unwrap();
    assert_eq!(
        kind, "nil",
        "empty cost list must return nil so callers can branch on missing data"
    );
}
