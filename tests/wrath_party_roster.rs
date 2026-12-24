//! Wrath party frames follow a group change through the original `PartyMemberFrame.lua`.
#![cfg(feature = "client-wrath")]

#[path = "common/wrath_full_ui.rs"]
mod wrath_full_ui;

#[test]
fn party_frames_follow_the_party_size() {
    let env = wrath_full_ui::load_original_wrath_startup();
    env.exec(
        r#"
        A_Admin.SetPartySize(2)
        assert(PartyMemberFrame1:IsShown() and PartyMemberFrame2:IsShown())
        assert(not PartyMemberFrame3:IsShown())
        assert(PartyMemberFrame1Name:GetText() == UnitName("party1"))
        A_Admin.SetPartySize(0)
        assert(not PartyMemberFrame1:IsShown())
        "#,
    )
    .unwrap();
}
