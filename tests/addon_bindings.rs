//! The `Bindings.xml` of an addon directory declares the addon's actions. A key whose action no
//! loaded file declares is not bound.

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(not(feature = "client-wrath"))]
fn game_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("fresh pre-addon environment");
    env.set_display_size(1920.0, 1080.0).expect("display input");
    crate::edit_mode_restart::load_whole_game_ui(&env);
    env
}

fn action_of(env: &WowLuaEnv, key: &str) -> String {
    env.eval(&format!("return GetBindingAction('{key}')"))
        .expect("read the binding")
}

#[test]
fn an_unlisted_binding_file_declares_the_action_of_a_default_key() {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    let directory = tempfile::tempdir().expect("temporary addon directory");
    let toc = directory.path().join("UnlistedBindings.toc");
    std::fs::write(
        directory.path().join("Bindings.xml"),
        r#"<Bindings><Binding name="TARGETSELF">BoundRuns = (BoundRuns or 0) + 1</Binding></Bindings>"#,
    )
    .expect("write binding file");
    std::fs::write(&toc, "## AllowLoad: 1\n").expect("write TOC");
    assert_eq!(action_of(&env, "F1"), "");

    load_addon(&env.loader_env(), &toc).expect("load the addon");

    assert_eq!(action_of(&env, "F1"), "TARGETSELF");
    env.send_key_press("F1", None).expect("F1 key press");
    assert_eq!(env.eval::<i32>("return BoundRuns").unwrap(), 1);
}

/// `Blizzard_GroupFinder_VanillaStyle` loads at `PLAYER_ENTERING_WORLD`; Bindings_Camelot.xml does
/// not declare TOGGLEGROUPFINDER.
#[cfg(feature = "client-wowforever")]
#[test]
fn l_opens_the_group_finder_of_the_load_on_demand_addon() {
    test_timeout! {
        let env = game_env();
        assert_eq!(action_of(&env, "L"), "TOGGLEGROUPFINDER");
        env.exec("assert(not LFGParentFrame:IsShown(), 'group finder starts closed')")
            .expect("closed group finder");

        env.send_key_press("L", None).expect("L key press");

        env.exec("assert(LFGParentFrame:IsShown(), 'L opens the group finder')")
            .expect("L runs the body of the addon");
    }
}

#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
#[test]
fn a_does_nothing_where_no_file_declares_its_action() {
    test_timeout! {
        let env = game_env();
        env.state().borrow_mut().lua_errors.clear();

        env.send_key_press("A", None).expect("A key press");

        assert_eq!(action_of(&env, "A"), "");
        let errors = env.state().borrow().lua_errors.clone();
        assert!(errors.is_empty(), "{errors:?}");
    }
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_load_on_demand_addon_declares_its_actions_when_it_loads() {
    test_timeout! {
        let env = game_env();
        env.exec(
            "assert(not C_AddOns.IsAddOnLoaded('Blizzard_Commentator')); \
             assert(SetBinding('CTRL-F9', 'COMMENTATORRESET'))",
        )
        .expect("bind before the addon loads");
        env.send_key_press("CTRL-F9", None).expect("undeclared action");

        env.exec(
            "assert(C_AddOns.LoadAddOn('Blizzard_Commentator')); \
             CommentatorResets = 0; \
             Commentator.Reset = function() CommentatorResets = CommentatorResets + 1 end",
        )
        .expect("load the addon");
        env.send_key_press("CTRL-F9", None).expect("declared action");

        assert_eq!(env.eval::<i32>("return CommentatorResets").unwrap(), 1);
    }
}
