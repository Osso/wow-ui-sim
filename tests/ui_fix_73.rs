#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn replay(env: &WowLuaEnv, input: &str, script: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(&[input, script].join("\n")).unwrap();
}

const CALENDAR: &str = include_str!("fixtures/ui_fix_73/calendar.lua");

prefork_full_ui_case! {
fn calendar_name_repeated_sort(env: &WowLuaEnv) {
    replay(env, r#"local header,low,high='Name','Aria','Zora'
        local invites='[{"inviteId":"1","name":"Zora","className":"Warrior","guid":"Player-1-00000001","inviteStatus":5},{"inviteId":"2","name":"Aria","className":"Mage","guid":"Player-1-00000002","inviteStatus":1}]'"#, CALENDAR);
}
}

prefork_full_ui_case! {
fn calendar_status_repeated_sort(env: &WowLuaEnv) {
    replay(env, r#"local header,low,high='Status','Bryn','Rhea'
        local invites='[{"inviteId":"1","name":"Rhea","className":"Warrior","guid":"Player-1-00000001","inviteStatus":4},{"inviteId":"2","name":"Bryn","className":"Mage","guid":"Player-1-00000002","inviteStatus":2}]'"#, CALENDAR);
}
}
