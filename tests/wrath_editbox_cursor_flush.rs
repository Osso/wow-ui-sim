//! Original Wrath DebugTools consumer across a real layer tick; no seeded cursor fields.
#![cfg(feature = "client-wrath")]

use std::cell::RefCell;
use std::rc::Rc;

use sha2::{Digest, Sha256};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::font::WowFontSystem;
use wow_ui_sim::screen::ScreenKind;

const SCROLLING_SHA256: &str = "d975f94a6d7deb8895a8ab47a2b6975cca4fd9e45f67cc15c54c8e100b37427e";

fn assert_original_consumers(toc: &std::path::Path) {
    for (name, digest) in [
        ("UIPanelTemplates.lua", SCROLLING_SHA256),
        (
            "../AddOns/Blizzard_DebugTools/Blizzard_DebugTools.lua",
            "bbacf3103785ff4609e2e55daeb73d23ae87195a27080ae3a9ce1b18e8816af8",
        ),
    ] {
        let path = toc.parent().unwrap().join(name);
        let bytes = std::fs::read(&path).expect("unchanged original consumer");
        assert_eq!(
            format!("{:x}", Sha256::digest(bytes)),
            digest,
            "{}",
            path.display()
        );
    }
}

fn load_original_startup() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Wrath environment");
    env.set_screen_size(1600.0, 1200.0);
    env.set_screen_mode(ScreenKind::Game);
    let fonts = WowFontSystem::new_without_casc();
    assert!(fonts.font_system.db().faces().next().is_some(), "font face");
    env.set_font_system(Rc::new(RefCell::new(fonts)));
    let toc = wow_ui_sim::client_profile::blizzard_ui_framexml_toc().expect("Wrath cache");
    assert_original_consumers(&toc);
    let ui = wow_ui_sim::paths::default_blizzard_ui_addons_path().expect("Wrath addons");
    env.state().borrow_mut().addon_base_paths = vec![ui.clone()];
    wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).expect("original FrameXML");
    for addon in
        wow_ui_sim::loader::discover_blizzard_startup_addons_for_screen(&ui, ScreenKind::Game)
    {
        wow_ui_sim::loader::load_startup_addon(
            &env.loader_env(),
            &addon.toc_path,
            addon.kind,
            None,
        )
        .expect("original startup addon");
    }
    wow_ui_sim::startup::collect_lua_error_startup(&env);
    assert_no_errors(&env, "stock startup");
    env
}

fn assert_no_errors(env: &WowLuaEnv, boundary: &str) {
    let state = env.state().borrow();
    assert!(
        state.lua_errors.is_empty(),
        "{boundary}: {:?}",
        state.lua_errors
    );
}

fn load_original_debugtools(env: &WowLuaEnv) {
    env.exec("assert(C_AddOns.LoadAddOn('Blizzard_DebugTools'))")
        .expect("SETUP: load original demand-loaded DebugTools");
    assert_no_errors(env, "original DebugTools setup");
}

#[test]
fn original_wrath_debugtools_repeated_update_after_realistic_layer_tick() {
    let env = load_original_startup();
    load_original_debugtools(&env);
    env.exec(
        r#"
        assert(not ScriptErrorsFrame:IsShown())
        ScriptErrorsFrame_OnError('Wrath deferred cursor follow-up')
        assert(ScriptErrorsFrame:IsShown())
        -- Original OnShow has called ScriptErrorsFrame_Update's changed branch.
        "#,
    )
    .expect("first original DebugTools update");
    assert_no_errors(&env, "first original DebugTools update");

    // Real frame/layer work between original updates; no direct flush or seeding.
    env.fire_on_update(0.016)
        .expect("eligible edit-box layer tick");
    assert_no_errors(&env, "original OnUpdate plus deferred presentation");

    env.exec(
        r#"
        local box = ScriptErrorsFrameScrollFrameText
        local text = box:GetText()
        assert(type(text) == 'string' and #text > 0)
        box:SetText(text)
        ScriptErrorsFrame_Update()
        assert(type(box.cursorOffset) == 'number', 'cursorOffset='..tostring(box.cursorOffset))
        assert(type(box.cursorHeight) == 'number', 'cursorHeight='..tostring(box.cursorHeight))
        ScriptErrorsFrame:Hide()
        "#,
    )
    .expect("second original DebugTools update after layer tick");
    assert_no_errors(&env, "repeated original DebugTools update after tick");
}
