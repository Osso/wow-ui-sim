//! The cooldown swipe of the stock action buttons on Mists, Era and Anniversary.
//! `ActionButton.lua` sets it only while `C_ActionBar.GetActionCooldown` is active.
#![cfg(classic_client_api)]

use std::time::Duration;
use wow_ui_sim::lua_api::WowLuaEnv;

const PALADIN: i32 = 2;

/// Shown state and duration in milliseconds of the swipe of an action button.
fn swipe(env: &WowLuaEnv, button: u32) -> (bool, f64) {
    env.eval(&format!(
        "local c = ActionButton{button}.cooldown \
         return c:IsShown(), (select(2, c:GetCooldownTimes()))"
    ))
    .unwrap()
}

fn is_active(env: &WowLuaEnv, slot: u32) -> bool {
    env.eval(&format!(
        "local info = C_ActionBar.GetActionCooldown({slot}) \
         assert(info.isActive == (info.startTime ~= 0 and info.duration ~= 0)) \
         return info.isActive"
    ))
    .unwrap()
}

/// The stock button reads its cooldown again.
fn refresh(env: &WowLuaEnv) {
    env.fire_event("ACTIONBAR_UPDATE_COOLDOWN").unwrap();
}

/// INFERRED: `isActive` is also true during the global cooldown.
#[test]
fn a_cast_shows_the_swipe_until_the_cooldown_ends() {
    let env = crate::classic_bags_bank::classic_env();
    env.state().borrow_mut().player.class_index = PALADIN;
    env.exec("A_Admin.SetActionSlot(1, 19750) A_Admin.SetActionSlot(12, 642)")
        .unwrap();
    refresh(&env);
    assert!(!is_active(&env, 1) && !is_active(&env, 12));
    assert_eq!((swipe(&env, 1).0, swipe(&env, 12).0), (false, false));

    env.exec("UseAction(12)").unwrap();
    refresh(&env);
    assert!(is_active(&env, 1) && is_active(&env, 12));
    let (global, own) = (swipe(&env, 1), swipe(&env, 12));
    assert!(global.0 && own.0, "both swipes are shown");
    assert!(global.1 > 0.0 && global.1 < own.1, "{global:?} {own:?}");

    env.state().borrow_mut().start_time -= Duration::from_secs(600);
    refresh(&env);
    assert!(!is_active(&env, 1) && !is_active(&env, 12));
    assert_eq!((swipe(&env, 1).0, swipe(&env, 12).0), (false, false));
}
