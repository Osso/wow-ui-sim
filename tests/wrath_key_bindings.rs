//! The original Wrath key binding panel lists the client's commands and changes keys.
#![cfg(feature = "client-wrath")]

use crate::common;

fn panel_env() -> wow_ui_sim::lua_api::WowLuaEnv {
    let env = common::panel_fixtures::setup_env();
    env.exec(
        r#"
        KeyBindingFrame_LoadUI()
        ShowUIPanel(KeyBindingFrame)
        function row(command)
            for index = 1, GetNumBindings() do
                if GetBinding(index) == command then return index end
            end
        end
        "#,
    )
    .expect("key binding panel");
    env
}

#[test]
fn panel_lists_headers_commands_and_keys() {
    panel_env()
        .exec(
            r#"
            assert(GetBinding(1) == "HEADER_MOVEMENT" and GetBinding(2) == "MOVEANDSTEER")
            assert(KeyBindingFrameBinding1Header:GetText() == BINDING_HEADER_MOVEMENT, "header text")
            assert(KeyBindingFrameBinding3Description:GetText() == BINDING_NAME_MOVEFORWARD, "command text")
            assert(not row("TOGGLETRIS"), "hidden command")
            SetBinding("F7", "MOVEFORWARD")
            local command, key = GetBinding(row("MOVEFORWARD"))
            assert(command == "MOVEFORWARD" and key == "F7")
            KeyBindingFrame_Update()
            assert(KeyBindingFrameBinding3Key1Button:GetText() == "F7", "visible key")
            "#,
        )
        .expect("rows");
}

#[test]
fn click_and_key_press_bind_a_command() {
    panel_env()
        .exec(
            r#"
            KeyBindingFrameBinding3Key1Button:Click()
            KeyBindingFrame_OnKeyDown(KeyBindingFrame, "F7")
            assert(GetBindingAction("F7") == "MOVEFORWARD" and GetBindingByKey("F7") == "MOVEFORWARD")
            assert(GetBindingByKey("CTRL-ALT-F7") == nil)
            "#,
        )
        .expect("bind");
}

#[test]
fn character_bindings_are_a_second_set() {
    panel_env()
        .exec(
            r#"
            assert(GetCurrentBindingSet() == 1)
            SetBinding("F7", "MOVEFORWARD")
            SaveBindings(2)
            assert(GetCurrentBindingSet() == 2)
            LoadBindings(1)
            assert(GetBindingByKey("F7") ~= "MOVEFORWARD" and GetCurrentBindingSet() == 2)
            LoadBindings(2)
            assert(GetBindingByKey("F7") == "MOVEFORWARD")
            SaveBindings(1)
            assert(GetCurrentBindingSet() == 1)
            "#,
        )
        .expect("binding sets");
}

#[test]
fn movement_commands_of_the_client_run() {
    let env = panel_env();
    env.exec(
        r#"
        SetBinding("F7", "TOGGLEAUTORUN")
        SetBinding("F8", "SITORSTAND")
        -- The open panel has the keyboard and takes every key.
        HideUIPanel(KeyBindingFrame)
        "#,
    )
    .expect("bind");
    env.send_key_press("F8", None).expect("sit");
    assert!(env.state().borrow().player.movement.sitting);
    env.send_key_press("F7", None).expect("run");
    assert!(env.state().borrow().player.movement.moving);
}

#[test]
fn a_vehicle_shows_its_seats_and_its_pitch() {
    let env = common::panel_fixtures::setup_env();
    env.exec(
        r#"
        A_Admin.SetVehicleUIIndicator(40, { background = 252256, seats = {
            { seat = 1, x = 0.5, y = 0.25 }, { seat = 2, x = 0.3, y = 0.75 } } })
        A_Admin.EnterVehicle({ indicatorID = 40, vehicleGUID = "0xF150008126000001",
            playerSeat = 1, showVehicleFrame = true, mayChooseExit = true, hidesPetFrame = false,
            hasComboPoints = false, hasPitch = true,
            pitch = { flags = 64, radians = 0, minRadians = 0, maxRadians = 1, radiansPerSecond = 1 },
            seats = {
                { controlType = "Root", ejectable = false, canSwitch = true, nextSeat = 2 },
                { controlType = "None", ejectable = false, canSwitch = true, previousSeat = 1 },
            } })
        assert(VehicleMenuBar:IsShown() and VehicleMenuBar.currPitchVisible, "vehicle bar")
        assert(VehicleSeatIndicator.currSkin == 40, "indicator")
        assert(VehicleSeatIndicatorButton1PlayerIcon:IsShown(), "first seat")

        RunBinding("VEHICLENEXTSEAT", "down")
        assert(VehicleSeatIndicatorButton2PlayerIcon:IsShown(), "second seat")

        local function marker() return (select(5, VehicleMenuBarPitchSliderMarker:GetPoint(1))) end
        VehicleAimRequestNormAngle(1)
        local top = marker()
        RunBinding("VEHICLEAIMDECREMENT", "down")
        assert(marker() < top, "one step down")
        "#,
    )
    .expect("vehicle");
    assert_eq!(
        common::panel_fixtures::recorded_lua_errors(&env),
        Vec::<String>::new()
    );
}

#[test]
fn the_stock_binding_of_the_left_button_clicks_the_world() {
    let env = panel_env();
    env.exec(
        r#"
        clicks = {}
        hooksecurefunc("CameraOrSelectOrMoveStart", function() table.insert(clicks, "start") end)
        hooksecurefunc("CameraOrSelectOrMoveStop", function() table.insert(clicks, "stop") end)
        RunBinding("CAMERAORSELECTORMOVE", "down")
        RunBinding("CAMERAORSELECTORMOVE", "up")
        assert(table.concat(clicks, ",") == "start,stop", table.concat(clicks, ","))
        "#,
    )
    .expect("world click");
}
