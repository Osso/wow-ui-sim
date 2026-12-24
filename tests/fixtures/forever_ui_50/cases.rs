fn run_ui(inputs: &str, scenario: &str) {
    let env = crate::common::forever_game_env();
    env.exec("A_Admin.SetManualClock(100)").unwrap();
    env.exec(&format!(
        "local function tick() for _ = 1, 12 do A_Admin.AdvanceTime(0.05) end end\n{inputs}\n{scenario}"
    ))
    .unwrap();
}

const MAIL: &str = include_str!("mail.lua");
const CURRENCY: &str = include_str!("currency.lua");
const PARTY: &str = include_str!("party.lua");
const PORTRAIT: &str = include_str!("portrait.lua");

#[test]
fn mail_cancel_does_not_send_the_sword() {
    run_ui("local id, count = 19168, 1", MAIL);
}

#[test]
fn mail_cancel_does_not_send_the_bars() {
    run_ui("local id, count = 2840, 8", MAIL);
}

#[test]
fn collapse_keeps_honor_details() {
    run_ui(
        "local id, quantity, title = 1792, 123, 'Honor Points'",
        CURRENCY,
    );
}

#[test]
fn collapse_keeps_undermine_real_details() {
    run_ui(
        "local id, quantity, title = 3469, 456, 'Tarnished Undermine Real'",
        CURRENCY,
    );
}

#[test]
fn slash_promote_refreshes_first_member_badge() {
    run_ui("local chosen = 1", PARTY);
}

#[test]
fn slash_promote_refreshes_second_member_badge() {
    run_ui("local chosen = 2", PARTY);
}

#[test]
fn rare_classification_refreshes_current_target() {
    run_ui(
        "local npc, kind, art, ornament, mana = 'Feral Surveyor', 'rare', 'Rare', true, true",
        PORTRAIT,
    );
}

#[test]
fn minus_classification_refreshes_current_target() {
    run_ui(
        "local npc, kind, art, ornament, mana = 'Crag Crawler', 'minus', 'MinusMob', false, false",
        PORTRAIT,
    );
}
