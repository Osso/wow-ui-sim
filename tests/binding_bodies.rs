//! Every key binding of the client's own binding files runs. See
//! `docs/specs/named-binding-dispatch.md`.

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

/// Presses and releases every command of the key binding panel. The body of a missing function
/// gives a Lua error with the command in front.
const RUN_EVERY_BINDING: &str = r#"
    local commands, failures, current = {}, {}, nil
    for index = 1, GetNumBindings() do
        local command = GetBinding(index)
        if command and not command:find("^HEADER") then table.insert(commands, command) end
    end
    seterrorhandler(function(message)
        table.insert(failures, current .. ": " .. tostring(message))
    end)
    for _, command in ipairs(commands) do
        for _, phase in ipairs({ "down", "up" }) do
            current = command .. " " .. phase
            RunBinding(command, phase)
        end
    end
    return #commands, table.concat(failures, "\n")
"#;

#[test]
fn every_binding_of_the_client_runs() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML"]);
    // The communities window makes its table of seen applicants on this event.
    env.fire_event_with_args("ADDON_LOADED", &[env.lua_string("Blizzard_Communities")])
        .expect("ADDON_LOADED");

    let (commands, failures): (i32, String) = env.eval(RUN_EVERY_BINDING).expect("bindings");

    assert!(commands > 200, "{commands} commands");
    assert_eq!(failures, "");
}

/// The camera has no 3D world here, but its commands exist on each client.
#[test]
fn a_camera_binding_does_nothing() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML"]);
    env.exec("assert(select('#', SetView(2)) == 0); SaveView(2); ResetView(2); MoveViewInStart(1)")
        .expect("camera commands");
}

#[test]
fn the_walk_key_changes_the_speed_of_the_player() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML"]);
    env.exec(
        r##"
        MoveForwardStart()
        local run = GetUnitSpeed("player")
        RunBinding("TOGGLERUN", "down")
        assert(GetUnitSpeed("player") < run)
        RunBinding("TOGGLERUN", "down")
        assert(GetUnitSpeed("player") == run)
        local isWrath = select(4, GetBuildInfo()) == 30300
        assert(select("#", GetUnitSpeed("player")) == (isWrath and 1 or 4))
        "##,
    )
    .expect("walk key");
}
