//! Integration tests for the `CopyToClipboard(text, removeMarkup?)` global.
//!
//! Drives `Blizzard_APIDocumentation/Blizzard_APIDocumentation.lua`
//! (`APIDocumentationMixin:HandleCopyAPI` at line 66 calls
//! `CopyToClipboard(clipboardString)` after the user runs
//! `/api copyapi <name>`).

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[test]
fn copy_to_clipboard_records_plain_text_and_returns_its_bytes() {
    let env = env();
    let length: usize = env
        .eval(r#"return CopyToClipboard("GetTime() — returns elapsedSeconds: number")"#)
        .unwrap();
    assert_eq!(length, "GetTime() — returns elapsedSeconds: number".len());
    let sim = env.state().borrow();
    assert_eq!(
        sim.clipboard.last_text.as_deref(),
        Some("GetTime() — returns elapsedSeconds: number"),
        "plain string must round-trip into the simulator clipboard slot",
    );
    assert!(
        !sim.clipboard.last_remove_markup,
        "default removeMarkup is false when arg #2 is omitted",
    );
}

#[test]
fn copy_to_clipboard_overwrites_previous_capture() {
    let env = env();
    env.eval::<()>(
        r#"
        CopyToClipboard("first")
        CopyToClipboard("second")
        "#,
    )
    .unwrap();
    assert_eq!(
        env.state().borrow().clipboard.last_text.as_deref(),
        Some("second"),
        "only the latest CopyToClipboard payload is retained",
    );
}

#[test]
fn copy_to_clipboard_strips_markup_when_requested() {
    let env = env();
    env.eval::<()>(
        r#"
        CopyToClipboard("|cFFFFD200GetTime|r — |Hapidoc:default:GetTime|h[link]|h", true)
        "#,
    )
    .unwrap();
    let sim = env.state().borrow();
    assert_eq!(
        sim.clipboard.last_text.as_deref(),
        Some("GetTime — [link]"),
        "removeMarkup=true must drop |c…|r color codes and the |H…|h/|h hyperlink wrappers, leaving the visible link label",
    );
    assert!(
        sim.clipboard.last_remove_markup,
        "the requested removeMarkup flag must be recorded",
    );
}

#[test]
fn copy_to_clipboard_keeps_markup_when_flag_false() {
    let env = env();
    env.eval::<()>(r#"CopyToClipboard("|cFFFFD200kept|r", false)"#)
        .unwrap();
    let sim = env.state().borrow();
    assert_eq!(
        sim.clipboard.last_text.as_deref(),
        Some("|cFFFFD200kept|r"),
        "markup must be preserved verbatim when removeMarkup is explicitly false",
    );
    assert!(
        !sim.clipboard.last_remove_markup,
        "the explicit false flag must be recorded",
    );
}

/// Clean-room 429.
#[test]
fn copy_to_clipboard_returns_the_bytes_of_the_copied_text() {
    env()
        .exec(
            r##"
            local function check(expected, text, flag)
                assert(select("#", CopyToClipboard(text, flag)) == 1)
                local length = CopyToClipboard(text, flag)
                assert(length == expected, string.format("%q gives %s", text, tostring(length)))
            end
            check(0, "")
            check(0, "", true)
            check(3, "abc", true)
            check(7, "h\195\169\240\159\152\128", true)
            check(3, "|cffff0000h\195\169|r", true)
            check(3, "a||b", true)
            check(4, "a||b")
            check(4, "a||b", false)
            check(3, "a||b", 0)
            check(3, "x\r\ny", true)
            check(4, "x\r\ny")
            check(3, "x\ry", true)
            check(3, "x|ny", true)
            check(2, "ab\0cd")
            check(2, 42)
            "##,
        )
        .unwrap();
}

#[test]
fn copy_to_clipboard_refuses_a_text_of_another_type() {
    let env = env();
    env.exec(
        r##"
        CopyToClipboard("before")
        local usage = "Usage: local length = CopyToClipboard(text [, removeMarkup])"
        assert(not pcall(CopyToClipboard), "missing")
        for _, text in ipairs({ true, false, {} }) do
            local ok, message = pcall(CopyToClipboard, text)
            assert(not ok and message:find(usage, 1, true), tostring(message))
        end
        local ok, message = pcall(CopyToClipboard, nil, true)
        assert(not ok and message:find(usage, 1, true), tostring(message))
        "##,
    )
    .unwrap();
    assert_eq!(
        env.state().borrow().clipboard.last_text.as_deref(),
        Some("before")
    );
}

#[test]
fn copy_to_clipboard_removes_only_the_markup_of_the_client() {
    let env = env();
    // Clean-room 426. `|A`, `|K`, `|W`, `|4`, unknown and incomplete codes stay.
    let cases = [
        ("2 |4day:days;", "2 |4day:days;"),
        ("a|A:atlas:16:16|ab", "a|A:atlas:16:16|ab"),
        (r"a|TInterface\X:16|tb", "ab"),
        ("|Hitem:1|h[Name]|h", "[Name]"),
        ("|cnRED_FONT_COLOR:red|r |cff00ff00green|r", "red green"),
        ("a|Kq1|kb |Wwrap|w", "a|Kq1|kb |Wwrap|w"),
        ("a|nb\nc\rd\r\ne", "a\nb\nc\nd\ne"),
        ("a||b ||cff00ff00", "a|b |cff00ff00"),
        ("a|TInterface b", "a|TInterface b"),
        ("a|Hitem:1 b", "a|Hitem:1 b"),
        ("a|cff00 b|x", "a|cff00 b|x"),
    ];
    for (text, copied) in cases {
        // Rust and Lua write these escapes in the same way.
        env.exec(&format!("CopyToClipboard({text:?}, true)"))
            .unwrap();
        assert_eq!(
            env.state().borrow().clipboard.last_text.as_deref(),
            Some(copied),
            "{text:?}"
        );
    }
}
