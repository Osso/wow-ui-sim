//! A secure UI start leaves the Blizzard frame fields secure, with and without
//! a bundled addon: no simulator code tags them.

#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use selected_game_ui::{load_selected_game_ui, load_selected_game_ui_with};
use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

/// Remember the Blizzard frames, then load a bundled addon.
fn load_bundled_addon(env: &WowLuaEnv) {
    remember_frames(env);
    let toc = std::path::Path::new(env!("WOW_UI_SIM_TEST_SOURCE_ROOT"))
        .join("Interface/AddOns/SimCommands/SimCommands.toc");
    load_addon(&env.loader_env(), &toc).expect("SimCommands loads");
}

fn remember_frames(env: &WowLuaEnv) {
    env.exec(
        r#"
        BlizzardFrames = {}
        local frame = EnumerateFrames()
        while frame do
            table.insert(BlizzardFrames, frame)
            frame = EnumerateFrames(frame)
        end
        "#,
    )
    .unwrap();
}

/// The first tagged fields of the remembered frames, one `frame.key=source` a line.
fn tagged_fields(env: &WowLuaEnv) -> String {
    env.eval(
        r#"
        assert(#BlizzardFrames > 100, 'the Blizzard UI did not load')
        local tagged = {}
        for _, frame in ipairs(BlizzardFrames) do
            for key in pairs(frame) do
                local secure, source = issecurevariable(frame, key)
                if not secure and #tagged < 40 then
                    local name = frame.GetDebugName and frame:GetDebugName()
                    table.insert(tagged,
                        tostring(name) .. '.' .. tostring(key) .. '=' .. tostring(source))
                end
            end
        end
        return table.concat(tagged, '\n')
        "#,
    )
    .unwrap()
}

#[test]
fn start_without_addons_keeps_blizzard_frame_fields_secure() {
    let env = load_selected_game_ui("", &[]);
    remember_frames(&env);
    assert_eq!(tagged_fields(&env), "", "tagged Blizzard frame fields");
}

#[test]
fn start_with_a_bundled_addon_keeps_blizzard_frame_fields_secure() {
    let env = load_selected_game_ui_with("", &[], load_bundled_addon);
    assert_eq!(tagged_fields(&env), "", "tagged Blizzard frame fields");
}

#[test]
fn addon_action_button_keeps_inherited_textures_secure() {
    let env = load_selected_game_ui("", &[]);
    env.exec(
        r#"
        local function create()
            return CreateFrame('CheckButton', 'FieldActionButton', UIParent,
                'ActionBarButtonTemplate')
        end
        debug.setobjecttaint(create, 'FieldAddon')
        local button = create()
        for _, key in ipairs({ 'NormalTexture', 'PushedTexture', 'HighlightTexture',
            'CheckedTexture' }) do
            assert(button[key], key .. ' is missing')
            local secure, source = issecurevariable(button, key)
            assert(secure, key .. ' tagged by ' .. tostring(source))
        end
        "#,
    )
    .unwrap();
}

/// The error window writes its entry as the handler runs, with the source of the failing addon
/// (wowless: "FrameXML handler runs with the erroring taint").
#[test]
fn error_window_entry_of_an_addon_error_has_the_addon_taint() {
    let env = load_selected_game_ui("", &[]);
    env.exec(
        r#"
        local marker = 'error window taint'
        local function fail() securecallfunction(error, marker, 0) end
        debug.setobjecttaint(fail, 'FieldAddon')
        assert(securecall(pcall, fail))
        local entries = 0
        for key in pairs(ScriptErrorsFrame.seen) do
            if key:sub(1, #marker + 1) == marker .. '\n' then
                entries = entries + 1
                local secure, source = issecurevariable(ScriptErrorsFrame.seen, key)
                assert(not secure and source == 'FieldAddon', tostring(source))
            end
        end
        assert(entries == 1, 'entries: ' .. entries)
        assert(issecure())
        "#,
    )
    .unwrap();
}
