//! The totem bar accepts only the totems of each slot (docs/specs/multi-cast-totems.md).

use crate::common::event_log;
use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

fn totem_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        "A_Admin.SetMultiCastTotemSpells(1, 3599, 8181); A_Admin.SetMultiCastTotemSpells(2, 2484)",
    )
    .unwrap();
    event_log::install(&env);
    env
}

fn slot_change(action: u32) -> String {
    let slot = if ACTIVE == ClientProfile::Wrath {
        0
    } else {
        action
    };
    format!("ACTIONBAR_SLOT_CHANGED|{slot}")
}

#[test]
fn a_totem_slot_and_its_actions_name_the_same_spells() {
    totem_env()
        .exec(
            r##"
            for _, slot in ipairs({ 1, 133, 137, 141, "133" }) do
                local first, second, third = GetMultiCastTotemSpells(slot)
                assert(first == 3599 and second == 8181 and third == nil, slot)
            end
            assert(GetMultiCastTotemSpells(134) == 2484)
            for _, slot in ipairs({ 0, 3, 5, 132, 145 }) do
                assert(select("#", GetMultiCastTotemSpells(slot)) == 0, slot)
            end
            "##,
        )
        .unwrap();
}

#[test]
fn a_changed_totem_action_is_announced_once() {
    let env = totem_env();
    env.exec("SetMultiCastSpell(133, 3599)").unwrap();
    assert_eq!(event_log::take(&env), [slot_change(133)]);
    env.fire_on_update(0.01).unwrap();
    let updates = event_log::take(&env);
    let cooldowns = updates
        .iter()
        .filter(|line| *line == "ACTIONBAR_UPDATE_COOLDOWN");
    assert_eq!(cooldowns.count(), 1);

    env.exec("SetMultiCastSpell(133, 3599); SetMultiCastSpell(12, 3599)")
        .unwrap();
    assert_eq!(event_log::take(&env), Vec::<String>::new());
    assert_eq!(env.state().borrow().action_bars.get(&133), Some(&3599));

    env.exec("SetMultiCastSpell(133)").unwrap();
    assert_eq!(event_log::take(&env), [slot_change(133)]);
    assert_eq!(env.state().borrow().action_bars.get(&133), None);
}

#[test]
fn a_totem_of_another_slot_is_refused_with_a_message() {
    let env = totem_env();
    env.exec("SetMultiCastSpell(134, 3599)").unwrap();
    let events = event_log::take(&env);
    assert_eq!(events.len(), 1, "{events:?}");
    assert!(events[0].starts_with("UI_ERROR_MESSAGE|"), "{events:?}");
    assert!(
        events[0].ends_with("|Only Earth Totem spells can go in that slot."),
        "{events:?}"
    );
    assert_eq!(env.state().borrow().action_bars.get(&134), None);
    env.exec(
        r#"
        local ok, message = pcall(SetMultiCastSpell, {}, {})
        assert(not ok and message:find("Usage: SetMultiCastSpell(slot, spellID)", 1, true), message)
        "#,
    )
    .unwrap();
}
