//! Unused retail member absence; no native parity claim.
#![cfg(feature = "client-retail")]

pub(crate) const RETIREMENT_ASSERTIONS: &str = r#"
assert(rawget(C_QuestOffer, 'GetHideRequiredItemsOnTurnIn') == nil)
assert(C_QuestOffer.GetHideRequiredItemsOnTurnIn == nil)
assert(C_QuestOffer.GetHideRequiredItemsOnTurnIn == nil)
"#;

#[test]
fn patch_10_0_7_unused_members_stay_absent() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.exec(RETIREMENT_ASSERTIONS).unwrap();
}
