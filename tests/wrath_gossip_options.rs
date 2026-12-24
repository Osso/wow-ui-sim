//! Wrath gossip options through the original `GossipFrame.lua`.
#![cfg(feature = "client-wrath")]

#[path = "common/wrath_full_ui.rs"]
mod wrath_full_ui;

use wow_ui_sim::c_api::c_gossip_dialog::{GossipOptionConfirmation, GossipOptionRequest};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::GossipOption;

fn option(id: u32, name: &str, icon: u32) -> GossipOption {
    GossipOption {
        gossip_option_id: id,
        order_index: id,
        name: name.into(),
        icon,
        ..GossipOption::default()
    }
}

fn gossip_env() -> WowLuaEnv {
    let env = wrath_full_ui::load_original_wrath_startup();
    env.exec("A_Admin.OpenQuestNpc()").unwrap();
    env.state().borrow_mut().gossip.options = vec![
        option(40, "Show me your goods.", 132_060),
        option(50, "Reset my talents.", 132_059),
    ];
    env.exec("GossipFrameUpdate()").unwrap();
    env
}

#[test]
fn options_show_their_names_and_icons_and_select_by_position() {
    let env = gossip_env();
    env.exec(
        r#"
        -- Button 1 is the offered quest, button 2 the spacer.
        assert(GossipTitleButton3:GetText() == "Show me your goods.")
        assert(GossipTitleButton3GossipIcon:GetTexture():find("vendorGossipIcon", 1, true))
        assert(GossipTitleButton4GossipIcon:GetTexture():find("unlearnGossipIcon", 1, true))
        GossipTitleButton4:Click()
        "#,
    )
    .unwrap();

    let sim = env.state().borrow();
    let requests = &sim.gossip.option_actions.requests;
    assert!(matches!(
        requests.as_slice(),
        [GossipOptionRequest::Select { option_id: 50, .. }]
    ));
}

#[test]
fn a_confirmation_popup_accepts_the_same_position() {
    let env = gossip_env();
    env.state()
        .borrow_mut()
        .gossip
        .option_actions
        .confirmations
        .insert(
            50,
            GossipOptionConfirmation {
                text: "Do you want to unlearn your talents?".into(),
                cost: 10_000,
            },
        );
    env.exec(
        r#"
        GossipTitleButton4:Click()
        assert(StaticPopup_Visible("GOSSIP_CONFIRM"))
        StaticPopup1Button1:Click()
        "#,
    )
    .unwrap();

    let sim = env.state().borrow();
    assert!(matches!(
        sim.gossip.option_actions.requests.as_slice(),
        [GossipOptionRequest::Select {
            option_id: 50,
            confirmed: Some(true),
            ..
        }]
    ));
}
