#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/visible_ui_17.rs"]
mod shared;

#[test]
fn original_duel_command_submits_distinct_named_opponents() {
    let env = shared::startup();
    env.exec(PARTY).unwrap();
    let mut opponents = Vec::new();
    for (name, token) in [("Thrynn", "party1"), ("Alyth", "party2")] {
        env.exec(&format!("local name={name:?}\n{DUEL}")).unwrap();
        opponents.push(
            env.eval::<String>(&format!("return UnitGUID({token:?})"))
                .unwrap(),
        );
        assert_eq!(
            env.state().borrow().interaction_dialogs.outgoing_duel_guids,
            opponents
        );
    }
}

/// The stock unit menu calls `StartDuel(contextData.unit, true)`.
#[test]
fn a_unit_token_names_the_opponent() {
    let env = shared::startup();
    env.exec(PARTY).unwrap();
    env.exec("StartDuel('party2', true); StartDuel('target', true); StartDuel('player', true)")
        .unwrap();
    let guids = env
        .eval::<String>("return UnitGUID('party2') .. ' ' .. UnitGUID('party1')")
        .unwrap();
    let challenged = env
        .state()
        .borrow()
        .interaction_dialogs
        .outgoing_duel_guids
        .join(" ");
    assert_eq!(challenged, guids);
}

const PARTY: &str = r#"
assert(C_AddOns.IsAddOnLoaded('Blizzard_ChatFrameBase'))
A_Admin.SetPartySize(2)
A_Admin.SetPartyMember(1,'Thrynn',1,20)
A_Admin.SetPartyMember(2,'Alyth',2,21)
TargetUnit('party1')
assert(UnitGUID('party1')~=UnitGUID('party2'))
"#;

const DUEL: &str = r#"
local command='/duel '..name
ChatFrameUtil.OpenChat(command,ChatFrame1)
A_Admin.AdvanceTime(.6)
local edit=assert(ChatFrameUtil.GetActiveWindow())
assert(edit:IsVisible() and edit:GetText()==command)
edit:GetScript('OnEnterPressed')(edit)
A_Admin.AdvanceTime(.6)
assert(edit:GetText()=='','duel draft did not clear')
assert(not StaticPopup_FindVisible('DUEL_REQUESTED'),'outgoing request opened the incoming dialog')
"#;
