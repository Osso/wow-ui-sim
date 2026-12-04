#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::c_api::c_gossip_dialog::{GossipOptionConfirmation, GossipOptionRequest};
use wow_ui_sim::lua_api::{WowLuaEnv, state::GossipOption};

fn option(id: u32, order_index: u32, name: &str) -> GossipOption {
    GossipOption {
        gossip_option_id: id,
        order_index,
        name: name.into(),
        icon: 134400,
        ..Default::default()
    }
}

fn supply_dialog(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    sim.gossip.active = true;
    sim.gossip.options = vec![option(82, 9, "Archive"), option(17, 6, "Docks")];
    for id in [82, 17] {
        sim.gossip.option_actions.confirmations.insert(
            id,
            GossipOptionConfirmation {
                text: format!("Confirm option {id}"),
                cost: id * 10,
            },
        );
    }
}

fn assert_selections(env: &WowLuaEnv) {
    let sim = env.state().borrow();
    let requests = sim.gossip.option_actions.requests.as_slice();
    assert!(
        matches!(requests, [
        GossipOptionRequest::Select {option_id: 82, text: Some(first), confirmed: Some(true)},
        GossipOptionRequest::Select {option_id: 17, text: Some(second), confirmed: Some(true)},
    ] if first.is_empty() && second.is_empty()),
        "{requests:?}"
    );
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_gossip_option_button_and_confirmation(env: &WowLuaEnv) {
    supply_dialog(env);
    env.exec(ORIGINAL_SELECTION).unwrap();
    assert_selections(env);
}
}

#[cfg(feature = "client-retail")]
const ORIGINAL_SELECTION: &str = r#"
    local confirmations = {}
    local f = CreateFrame('Frame')
    f:RegisterEvent('GOSSIP_CONFIRM')
    f:SetScript('OnEvent', function(_, _, id, text, cost)
        confirmations[#confirmations + 1] = {id, text, cost}
    end)
    local button = CreateFrame('Button', nil, GossipFrame, 'GossipTitleOptionButtonTemplate')
    for i, option in ipairs(C_GossipInfo.GetOptions()) do
        button:Setup(option)
        button:Click()
        local info = assert(confirmations[i], 'the native button did not request confirmation')
        assert(info[1] == option.gossipOptionID and info[2] == 'Confirm option ' .. info[1])
        assert(info[3] == info[1] * 10)
        StaticPopupDialogs.GOSSIP_CONFIRM.OnAccept(nil, {optionID = info[1]})
    end
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_torghast_picker_refreshes_option_rows(env: &WowLuaEnv) {
    supply_dialog(env);
    env.exec("assert(C_AddOns.LoadAddOn('Blizzard_TorghastLevelPicker')); TorghastLevelPickerFrame:Show()").unwrap();
    for (id, name) in [(234, "Upper reaches"), (678, "Coldheart")]{
        env.state().borrow_mut().gossip.option_actions.refresh_reply = Some(vec![option(id, 1, name)]);
        let row: (i32, String) = env.eval(PICKER_REFRESH).unwrap();
        assert_eq!(row, (id as i32, name.to_owned()));
    }
    assert_eq!(env.state().borrow().gossip.option_actions.requests.len(), 2);
}
}

#[cfg(feature = "client-retail")]
const PICKER_REFRESH: &str = r#"
    local picker = TorghastLevelPickerFrame
    picker:OnEvent('UNIT_PHASE')
    return picker.gossipOptions[1].gossipOptionID, picker.gossipOptions[1].name
"#;

#[test]
fn gossip_selection_and_refresh_distinguish_option_id_order_and_availability() {
    let env = WowLuaEnv::new().unwrap();
    supply_dialog(&env);
    env.exec(
        r#"
        C_GossipInfo.SelectOptionByIndex(82, '', true)
        C_GossipInfo.SelectOptionByIndex(9, '', true)
        C_GossipInfo.SelectOption(6, '', true)
        C_GossipInfo.SelectOption(17, '', true)
    "#,
    )
    .unwrap();
    assert_selections(&env);
    env.state().borrow_mut().gossip.option_actions.refresh_reply =
        Some(vec![option(123, 2, "Port")]);
    env.exec(
        r#"
        C_GossipInfo.RefreshOptions()
        assert(#C_GossipInfo.GetOptions() == 1 and C_GossipInfo.GetOptions()[1].name == 'Port')
        C_GossipInfo.CloseGossip()
        C_GossipInfo.RefreshOptions()
        assert(#C_GossipInfo.GetOptions() == 0)
    "#,
    )
    .unwrap();
    assert_eq!(env.state().borrow().gossip.option_actions.requests.len(), 3);
}
