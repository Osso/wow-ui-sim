//! Integration tests for `src/lua_api/globals/real/mouse_probes.rs`.

use std::path::PathBuf;

use wow_ui_sim::lua_api::WowLuaEnv;

fn source_path(relative_path: &str) -> PathBuf {
    PathBuf::from(env!("WOW_UI_SIM_TEST_SOURCE_ROOT")).join(relative_path)
}

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

// ── GetCursorPosition ─────────────────────────────────────────────────────────

#[test]
fn get_cursor_position_defaults_to_zero() {
    let env = env();
    let (x, y): (f64, f64) = env.eval("return GetCursorPosition()").unwrap();
    assert_eq!(x, 0.0);
    assert_eq!(y, 0.0);
}

#[test]
fn get_cursor_position_reads_mouse_position() {
    let env = env();
    env.set_screen_size(1600.0, 1200.0);
    env.state()
        .borrow_mut()
        .set_mouse_position(Some((320.5, 240.25)));
    let (x, y): (f64, f64) = env.eval("return GetCursorPosition()").unwrap();
    assert!((x - 320.5).abs() < 1e-3);
    assert!((y - 959.75).abs() < 1e-3);
}

#[test]
fn get_cursor_position_flips_renderer_y_to_lua_screen_y() {
    let env = env();
    {
        let mut state = env.state().borrow_mut();
        state.screen_height = 768.0;
        state.set_mouse_position(Some((12.0, 24.0)));
    }

    let (x, y): (f64, f64) = env.eval("return GetCursorPosition()").unwrap();
    assert_eq!(x, 12.0);
    assert_eq!(y, 744.0);
}

// ── GetMouseFoci ─────────────────────────────────────────────────────────────

#[test]
fn get_mouse_focus_nil_when_no_hovered_frame() {
    let env = env();
    let v: Option<String> = env.eval("return GetMouseFoci()[1]").unwrap();
    assert_eq!(v, None);
}

#[test]
fn get_mouse_focus_returns_hovered_frame_userdata() {
    let env = env();
    let frame_id: i64 = env
        .eval(r#"local f = CreateFrame("Frame", "MouseFocusTestFrame"); return f:GetID()"#)
        .unwrap();

    {
        let mut st = env.state().borrow_mut();
        let id = st
            .widgets
            .get_id_by_name("MouseFocusTestFrame")
            .expect("test frame should exist");
        st.hovered_frame = Some(id);
        let _ = frame_id; // silence unused when GetID returned 0
    }

    let name: String = env.eval("return GetMouseFoci()[1]:GetName()").unwrap();
    assert_eq!(name, "MouseFocusTestFrame");
}

// ── IsMouseButtonDown ────────────────────────────────────────────────────────

/// The original `/click` command (`SlashCommands.lua`) finds its target with this query.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn get_click_frame_finds_a_frame_by_its_global_and_own_name() {
    env()
        .exec(
            r#"
            local button = CreateFrame("Button", "ClickFrameButton", UIParent)
            local check = CreateFrame("CheckButton", "ClickFrameCheck", UIParent)
            CreateFrame("Frame", "ClickFramePlain", UIParent)
            assert(GetClickFrame("ClickFrameButton") == button)
            assert(GetClickFrame("ClickFrameCheck") == check)
            assert(GetClickFrame("ClickFramePlain") == ClickFramePlain)
            assert(GetClickFrame("ClickFrameAbsent") == nil)
            assert(GetClickFrame("clickframeplain") == nil, "the case counts")

            ClickFrameAnonymous = CreateFrame("Frame")
            assert(GetClickFrame("ClickFrameAnonymous") == nil, "a frame without a name")
            ClickFrameAlias = button
            assert(GetClickFrame("ClickFrameAlias") == nil, "another own name")
            UIParent:CreateTexture("ClickFrameTexture")
            assert(GetClickFrame("ClickFrameTexture") == nil, "a texture is no frame")

            local cleared = CreateFrame("Frame", "ClickFrameCleared")
            ClickFrameCleared = nil
            assert(GetClickFrame("ClickFrameCleared") == nil, "no global")
            ClickFrameCleared = cleared
            assert(GetClickFrame("ClickFrameCleared") == cleared)
            ClickFrameCleared = nil
            assert(GetClickFrame("ClickFrameCleared") == cleared, "a found frame stays")

            local ok, message = pcall(GetClickFrame)
            assert(not ok and message:find('Usage: GetClickFrame("name")', 1, true), message)
            "#,
        )
        .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn get_click_frame_forgets_the_frames_of_the_old_environment() {
    let mut env = env();
    env.exec(
        r#"
        for _, name in ipairs({"ClickFrameAgain", "ClickFrameGone"}) do
            local button = CreateFrame("Button", name, UIParent)
            assert(GetClickFrame(name) == button, name)
        end
        ReloadUI()
        "#,
    )
    .unwrap();
    assert!(env.service_reload(&mut None).unwrap());

    // The other buttons come first, so they can take the old IDs of the two names.
    env.exec(
        r#"
        for _ = 1, 10 do CreateFrame("Button", nil, UIParent) end
        local button = CreateFrame("Button", "ClickFrameAgain", UIParent)
        assert(GetClickFrame("ClickFrameAgain") == button, "the new frame")
        assert(GetClickFrame("ClickFrameGone") == nil, "a frame of the old environment")
        "#,
    )
    .unwrap();
}

#[test]
fn is_mouse_button_down_defaults_false() {
    let env = env();
    let (any, left, right, middle, button4): (bool, bool, bool, bool, bool) = env
        .eval(
            r#"
            return IsMouseButtonDown(),
                   IsMouseButtonDown("LeftButton"),
                   IsMouseButtonDown("RightButton"),
                   IsMouseButtonDown("MiddleButton"),
                   IsMouseButtonDown("Button4")
            "#,
        )
        .unwrap();
    assert!(!any);
    assert!(!left);
    assert!(!right);
    assert!(!middle);
    assert!(!button4);
}

#[test]
fn is_mouse_button_down_reads_named_button_state() {
    let env = env();
    {
        let mut state = env.state().borrow_mut();
        let _ = state.set_mouse_button_down("LeftButton", true);
    }

    let (any, left, right, unknown): (bool, bool, bool, bool) = env
        .eval(
            r#"
            return IsMouseButtonDown(),
                   IsMouseButtonDown("LeftButton"),
                   IsMouseButtonDown("RightButton"),
                   IsMouseButtonDown("NoSuchButton")
            "#,
        )
        .unwrap();
    assert!(any);
    assert!(left);
    assert!(!right);
    assert!(!unknown);
}

#[test]
fn mouse_probe_globals_live_under_real_globals_boundary() {
    assert!(
        !source_path("src/lua_api/globals/mouse_probes.rs").exists()
            && !source_path("crates").read_dir().unwrap().any(|dir| dir
                .unwrap()
                .path()
                .join("src/lua_api/globals/mouse_probes.rs")
                .exists()),
        "mouse probe globals are modeled through simulator input state and belong under globals::real",
    );
    assert!(
        source_path("crates/sim-frames/src/lua_api/globals/real/mouse_probes.rs").exists(),
        "mouse probe globals should stay classified as real modeled Lua globals",
    );
}
