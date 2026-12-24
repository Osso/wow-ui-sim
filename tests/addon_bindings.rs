//! The `Bindings.xml` of an addon directory declares the addon's actions. `GetBindingAction`
//! reports no key for an action that no loaded file declares.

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

/// Write `<root>/<name>` with `probe.lua` and the binding file.
#[cfg(not(feature = "client-wrath"))]
fn write_addon(
    root: &std::path::Path,
    name: &str,
    declarations: &str,
    lua: &str,
) -> std::path::PathBuf {
    let directory = root.join(name);
    std::fs::create_dir(&directory).expect("addon directory");
    let toc = directory.join(format!("{name}.toc"));
    std::fs::write(&toc, format!("## Title: {name}\nprobe.lua\n")).expect("write TOC");
    std::fs::write(directory.join("probe.lua"), lua).expect("write Lua file");
    std::fs::write(
        directory.join("Bindings.xml"),
        format!("<Bindings>{declarations}</Bindings>"),
    )
    .expect("write binding file");
    toc
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn bindings_load_after_the_toc_files_and_before_addon_loaded() {
    let root = tempfile::tempdir().expect("temporary addon directory");
    write_addon(
        root.path(),
        "BindingOrder",
        r#"<Binding name="TARGETSELF">return</Binding>"#,
        r#"
        atFileTime = GetBindingAction('F1')
        local frame = CreateFrame('Frame')
        frame:RegisterEvent('ADDON_LOADED')
        frame:SetScript('OnEvent', function(_, _, name)
            if name == 'BindingOrder' then atAddonLoaded = GetBindingAction('F1') end
        end)
        "#,
    );
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.state().borrow_mut().addon_base_paths = vec![root.path().to_path_buf()];

    env.exec("assert(C_AddOns.LoadAddOn('BindingOrder'))")
        .expect("load the addon");

    env.exec("assert(atFileTime == '' and atAddonLoaded == 'TARGETSELF', atAddonLoaded)")
        .expect("the binding file loads between the TOC files and ADDON_LOADED");
}

/// Two addons that declare TARGETSELF. The second body does not compile: its load succeeds only
/// if the body is not compiled.
#[cfg(not(feature = "client-wrath"))]
fn declare_one_action_twice(root: &std::path::Path) -> (std::path::PathBuf, std::path::PathBuf) {
    let first = write_addon(
        root,
        "FirstDeclaration",
        r#"<Binding name="TARGETSELF">FirstRuns = (FirstRuns or 0) + 1</Binding>"#,
        "",
    );
    let second = write_addon(
        root,
        "SecondDeclaration",
        r#"<Binding name="TARGETSELF">not Lua ((</Binding>"#,
        "",
    );
    (first, second)
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_first_declaration_of_an_action_wins() {
    let root = tempfile::tempdir().expect("temporary addon directory");
    let (first, second) = declare_one_action_twice(root.path());
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    let rows_before: i32 = env.eval("return GetNumBindings()").unwrap();
    load_addon(&env.loader_env(), &first).expect("load the first addon");

    load_addon(&env.loader_env(), &second).expect("load the second addon");

    assert_eq!(
        env.eval::<i32>("return GetNumBindings()").unwrap(),
        rows_before + 1
    );
    env.send_key_press("F1", None).expect("F1 key press");
    assert_eq!(env.eval::<i32>("return FirstRuns").unwrap(), 1);
    assert!(env.state().borrow().lua_errors.is_empty());
}

#[cfg(not(feature = "client-wrath"))]
const COLLECT_BINDING_WARNINGS: &str = r#"
    BINDING_WARNINGS = {}
    local listener = CreateFrame('Frame')
    listener:RegisterEvent('LUA_WARNING')
    listener:SetScript('OnEvent', function(_, _, ...)
        if tostring((...)):find('^Binding ') then
            BINDING_WARNINGS[#BINDING_WARNINGS + 1] = { n = select('#', ...), ... }
        end
    end)
"#;

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_second_declaration_queues_one_lua_warning() {
    let root = tempfile::tempdir().expect("temporary addon directory");
    let (first, second) = declare_one_action_twice(root.path());
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.exec(COLLECT_BINDING_WARNINGS).expect("listener");

    load_addon(&env.loader_env(), &first).expect("load the first addon");
    load_addon(&env.loader_env(), &second).expect("load the second addon");
    env.exec("assert(#BINDING_WARNINGS == 0, 'the warning is queued')")
        .expect("no delivery at the check");
    env.fire_on_update(0.01).expect("deliver the warnings");

    let message = format!(
        "Binding TARGETSELF was attempted to be loaded more than once. Source: {}",
        second.with_file_name("Bindings.xml").display()
    );
    env.exec(&format!(
        "local w = BINDING_WARNINGS
         assert(#w == 1 and w[1].n == 1 and w[1][1] == [==[{message}]==], w[1] and w[1][1])"
    ))
    .expect("one LUA_WARNING with one string");
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_default_key_of_an_undeclared_action_keeps_only_the_key_of_the_action() {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");

    env.exec(
        r#"
        assert(GetBindingAction('F1') == '')
        assert(GetBindingKey('TARGETSELF') == 'F1', 'the default table keeps the key')
        SetBinding('F9', 'SPELL Fireball')
        assert(GetBindingAction('F9') == 'SPELL Fireball', 'no declaration needed')
        "#,
    )
    .expect("an undeclared action has a key and the key has no action");
}

/// `Blizzard_PTRFeedback/Bindings.xml` binds F6 with `default`.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn an_xml_default_takes_a_key_of_another_action_but_stays_out_of_its_default() {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");

    crate::common::declare_bindings(
        &env,
        r#"<Binding name="TARGETSELF">return</Binding>
           <Binding name="MYACTION" default="F1">return</Binding>"#,
    );

    env.exec(
        r#"
        assert(GetBindingAction('F1') == 'MYACTION')
        assert(GetBindingKey('TARGETSELF') == nil)
        LoadBindings(0)
        assert(GetBindingAction('F1') == 'TARGETSELF', 'the default table keeps the first action')
        assert(GetBindingKey('MYACTION') == nil)
        "#,
    )
    .expect("the key is taken in the active bindings only");
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn an_xml_default_of_a_free_key_is_in_the_default_table() {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.exec("SetBinding('F10', 'BOUNDACTION')")
        .expect("bind first");

    crate::common::declare_bindings(
        &env,
        r#"<Binding name="MYACTION" default="ALT-F9">return</Binding>
           <Binding name="BOUNDACTION" default="ALT-F11">return</Binding>"#,
    );

    env.exec(
        r#"
        assert(GetBindingAction('ALT-F9') == 'MYACTION')
        local first, second = GetBindingKey('BOUNDACTION')
        assert(first == 'F10' and second == nil, 'an action with a key does not get the default')
        assert(GetBindingAction('ALT-F11') == '')
        LoadBindings(0)
        assert(GetBindingAction('ALT-F9') == 'MYACTION')
        assert(GetBindingAction('ALT-F11') == 'BOUNDACTION')
        "#,
    )
    .expect("the default table has both keys");
}

/// The binding file loads again after a reload; its `default` must not replace the user's set.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_reload_keeps_the_saved_keys_against_the_xml_defaults() {
    const FILE: &str = r#"<Binding name="MOVEDACTION" default="ALT-F9">return</Binding>
        <Binding name="FREEDACTION" default="ALT-F11">return</Binding>"#;
    let mut env = WowLuaEnv::new().expect("WowLuaEnv init");
    crate::common::declare_bindings(&env, FILE);
    env.exec("SetBinding('ALT-F9', 'SPELL Fireball'); SetBinding('ALT-F11'); SaveBindings(1)")
        .expect("rebind one default, unbind the other and save");

    env.exec("ReloadUI()").expect("request the reload");
    assert!(env.service_reload(&mut None).expect("reload"));
    crate::common::declare_bindings(&env, FILE);

    env.exec(
        r#"
        assert(GetBindingAction('ALT-F9') == 'SPELL Fireball', 'the user key stays')
        assert(GetBindingKey('MOVEDACTION') == nil)
        assert(GetBindingAction('ALT-F11') == '', 'the unbound key stays unbound')
        assert(GetBindingKey('FREEDACTION') == nil)
        LoadBindings(0)
        assert(GetBindingAction('ALT-F9') == 'MOVEDACTION', 'the default table is intact')
        assert(GetBindingAction('ALT-F11') == 'FREEDACTION')
        "#,
    )
    .expect("saved bindings survive the reload");
}

/// VERIFIED (request 185): a later `default` assigns its key through the normal setter when its
/// action has no key, and the saved record of that key is applied after that.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_later_default_replaces_an_unsaved_binding_but_not_a_saved_one() {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.exec("SetBinding('ALT-F9', 'SPELL Fireball')")
        .expect("bind without saving");
    crate::common::declare_bindings(
        &env,
        r#"<Binding name="MYACTION" default="ALT-F9">return</Binding>"#,
    );
    env.exec("assert(GetBindingAction('ALT-F9') == 'MYACTION')")
        .expect("the default replaces the unsaved binding");

    env.exec("SetBinding('ALT-F11', 'SPELL Fireball'); SaveBindings(1)")
        .expect("bind and save");
    crate::common::declare_bindings(
        &env,
        r#"<Binding name="OTHERACTION" default="ALT-F11">return</Binding>"#,
    );
    env.exec(
        r#"
        assert(GetBindingAction('ALT-F11') == 'SPELL Fireball')
        assert(GetBindingKey('OTHERACTION') == nil)
        "#,
    )
    .expect("the saved record comes after the default");
}

/// A saved `NONE` and the saved keys of the user, over a reload (request 185).
/// `CTRL-F10` has no default record, so it comes after the XML default (answer 189).
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_reload_keeps_a_saved_none_and_the_saved_keys() {
    const FILE: &str = r#"<Binding name="TARGETSELF">TargetUnit('player')</Binding>
        <Binding name="MYACTION" default="ALT-F9">MyRuns = (MyRuns or 0) + 1</Binding>"#;
    let mut env = WowLuaEnv::new().expect("WowLuaEnv init");
    crate::common::declare_bindings(&env, FILE);
    env.exec("SetBinding('F1', 'NONE'); SetBinding('CTRL-F10', 'MYACTION'); SaveBindings(1)")
        .expect("unbind F1, add a second key and save");

    // The reloaded UI reads its files before the saved sets are loaded (answer 189).
    env.set_reload_loader(|env, _| {
        crate::common::declare_bindings(env, FILE);
        Ok(())
    });
    env.exec("ReloadUI()").expect("request the reload");
    assert!(env.service_reload(&mut None).expect("reload"));

    env.send_key_press("F1", None).expect("press F1");
    env.send_key_press("CTRL-F10", None)
        .expect("press CTRL-F10");
    env.send_key_press("ALT-F9", None).expect("press ALT-F9");
    env.exec(
        r#"
        assert(not UnitExists('target'), 'F1 stays unbound')
        assert(MyRuns == 2, tostring(MyRuns))
        assert(GetBindingAction('F1') == '' and GetBindingKey('NONE') == nil)
        assert(not SetBinding('F1', 'ABSENT'), 'the saved NONE keeps its flag')
        local first, second = GetBindingKey('MYACTION')
        assert(first == 'ALT-F9' and second == 'CTRL-F10', tostring(first) .. tostring(second))
        "#,
    )
    .expect("the saved set survives the reload");
}
