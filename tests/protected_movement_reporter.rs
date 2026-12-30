#![cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-mists"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

// Clean-room 2026-12-20 item 14: the report is named at the Lua call site.
#[test]
fn movement_reports_named_pcall_and_unnamed_invocations() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(MOVEMENT_NAMES).unwrap();
    assert!(!env.state().borrow().player.movement.moving);
}

const MOVEMENT_NAMES: &str = r#"
    local events = {}
    local frame = CreateFrame('Frame')
    frame:RegisterEvent('ADDON_ACTION_FORBIDDEN')
    frame:SetScript('OnEvent', function(_, _, source, name)
        events[#events + 1] = {source, name}
    end)
    local function check(wanted, action)
        debug.setobjecttaint(action, 'LaneIMovement')
        action()
        local event = table.remove(events, 1)
        assert(event and event[1] == 'LaneIMovement' and event[2] == wanted,
            event and event[2] or 'no report')
    end
    local namedMovement = MoveForwardStart
    local function getMovement() return MoveForwardStart end
    check('namedMovement()', function() namedMovement() end)
    check('UNKNOWN()', function() assert(pcall(MoveForwardStart)) end)
    check('MoveForwardStart()', function() return MoveForwardStart() end)
    check('CameraOrSelectOrMoveStart()', function() CameraOrSelectOrMoveStart() end)
    check('UNKNOWN()', function() assert(pcall(CameraOrSelectOrMoveStart)) end)
    check('TogglePVP()', function() C_PvP.TogglePVP() end)
    check('UNKNOWN()', function() (getMovement())() end)
    assert(#events == 0)
"#;

#[test]
fn all_vehicle_aim_hold_verbs_report_the_lua_callsite() {
    WowLuaEnv::new().unwrap().exec(VEHICLE_NAMES).unwrap();
}

const VEHICLE_NAMES: &str = r#"
    local reported
    local frame = CreateFrame('Frame')
    frame:RegisterEvent('ADDON_ACTION_FORBIDDEN')
    frame:SetScript('OnEvent', function(_, _, source, name)
        assert(source == 'LaneIVehicle')
        reported = name
    end)
    for _, name in ipairs({ 'VehicleAimUpStart', 'VehicleAimUpStop',
                            'VehicleAimDownStart', 'VehicleAimDownStop' }) do
        local aimAlias = assert(_G[name])
        local function named() aimAlias() end
        local function throughPcall() assert(pcall(aimAlias)) end
        debug.setobjecttaint(named, 'LaneIVehicle')
        debug.setobjecttaint(throughPcall, 'LaneIVehicle')
        reported = nil
        named()
        assert(reported == 'aimAlias()', name .. ': ' .. tostring(reported))
        reported = nil
        throughPcall()
        assert(reported == 'UNKNOWN()', name .. ': ' .. tostring(reported))
    end
"#;
