//! The form, page and stealth conditions of `SecureCmdOptionParse`.
//! See `docs/specs/macro-form-conditions.md`.

use wow_ui_sim::lua_api::WowLuaEnv;

fn player(class: i32) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create env");
    env.exec(&format!(
        "A_Admin.SetPlayerLevel(60) A_Admin.SetPlayerClass({class})"
    ))
    .expect("set the class");
    env
}

#[track_caller]
fn check(env: &WowLuaEnv, conditions: &[(&str, bool)]) {
    for (condition, expected) in conditions {
        let lua = format!("return SecureCmdOptionParse('[{condition}]yes;no')");
        let actual: String = env.eval(&lua).expect("parse the option");
        assert_eq!(actual == "yes", *expected, "[{condition}]");
    }
}

#[test]
fn stance_and_form_read_the_active_form() {
    check(
        &player(4),
        &[
            ("stance", false),
            ("nostance", true),
            ("form:0", true),
            ("stance:1/2", false),
        ],
    );
    // The list has three stances on every client. `[stance]` reads the position in the list; the
    // stances of Retail and PTR have no form ID.
    let env = player(1);
    env.exec("CastShapeshiftForm(2)").expect("enter a stance");
    check(
        &env,
        &[
            ("stance", true),
            ("noform", false),
            ("form:2", true),
            ("stance:1/2", true),
            ("stance:1/3", false),
            ("nostance:1", true),
            ("nostance:2", false),
        ],
    );
}

#[test]
fn actionbar_reads_the_page() {
    let env = player(1);
    check(&env, &[("actionbar:1", true), ("bar:2", false)]);
    env.exec("local change = ChangeActionBarPage or C_ActionBar.SetActionBarPage; change(2)")
        .expect("change the page");
    check(
        &env,
        &[
            ("bar:2", true),
            ("actionbar:1/2", true),
            ("nobar:2", false),
            ("noactionbar:1", true),
        ],
    );
}

#[test]
fn bonusbar_reads_the_offset() {
    // Stealth has offset 1 on every client.
    let env = player(4);
    check(
        &env,
        &[
            ("bonusbar", false),
            ("nobonusbar", true),
            ("bonusbar:0", false),
            ("bonusbar:1", false),
        ],
    );
    env.exec("CastShapeshiftForm(1)").expect("enter stealth");
    check(
        &env,
        &[
            ("bonusbar", false),
            ("nobonusbar", true),
            ("bonusbar:1", true),
            ("bonusbar:2/1", true),
            ("bonusbar:2/3", false),
            ("nobonusbar:1", false),
        ],
    );
}

#[test]
fn stealth_reads_the_stealth_form() {
    let env = player(4);
    check(&env, &[("stealth", false), ("nostealth", true)]);
    env.exec("assert(not IsStealthed()) CastShapeshiftForm(1) assert(IsStealthed())")
        .expect("enter stealth");
    check(&env, &[("stealth", true), ("nostealth", false)]);
}
