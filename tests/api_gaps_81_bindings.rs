#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::globals::real::vehicle_seats::VehiclePitch;

const VEHICLE_FIXTURE: &str = r#"
    A_Admin.SetVehicleUIIndicator(81, {background = 252256, seats = {
        {seat=1, x=.2, y=.25}, {seat=2, x=.3, y=.75}, {seat=3, x=.4, y=.25},
        {seat=4, x=.5, y=.75}, {seat=5, x=.6, y=.25},
    }})
    function Gap81Enter(seat)
        A_Admin.EnterVehicle({indicatorID=81, vehicleGUID='Vehicle-0-1-1-1-33062-0000000001',
            playerSeat=seat, showVehicleFrame=true, mayChooseExit=true, hasPitch=true,
            hidesPetFrame=false, hasComboPoints=false, seats={
            {controlType='Root', ejectable=false, canSwitch=true},
            {controlType='Child', occupant='Passenger', ejectable=false, canSwitch=true},
            {controlType='None', ejectable=false, canSwitch=false},
            {controlType='Child', ejectable=false, canSwitch=true},
            {controlType='None', ejectable=false, canSwitch=true},
        }})
    end
"#;

fn run_binding(env: &WowLuaEnv, command: &str, phase: &str) {
    let state = env.state();
    let before = state.borrow().lua_error_records.len();
    env.exec(&format!("RunBinding('{command}', '{phase}')")).unwrap();
    let sim = state.borrow();
    assert_eq!(sim.lua_error_records.len(), before, "{command} {phase}: {:?}", &sim.lua_error_records[before..]);
}

fn seat_cycle(env: &WowLuaEnv, command: &str, cases: [(u8, u8); 2]) {
    env.exec(VEHICLE_FIXTURE).unwrap();
    for (from, to) in cases {
        env.exec(&format!("Gap81Enter({from})")).unwrap();
        let icon = |seat| env.eval::<bool>(&format!("return VehicleSeatIndicator.buttons[{seat}].PlayerIcon:IsShown()")).unwrap();
        assert!(icon(from) && !icon(to), "indicator starts in seat {from}");
        run_binding(env, command, "down");
        assert!(icon(to) && !icon(from), "indicator moves from {from} to {to}");
    }
}

prefork_full_ui_case! {
fn next_vehicle_seat_skips_unavailable_seats_and_wraps(env: &WowLuaEnv) {
    seat_cycle(env, "VEHICLENEXTSEAT", [(1, 4), (5, 1)]);
}
}

prefork_full_ui_case! {
fn previous_vehicle_seat_skips_unavailable_seats_and_wraps(env: &WowLuaEnv) {
    seat_cycle(env, "VEHICLEPREVSEAT", [(4, 1), (1, 5)]);
}
}

const PITCH_OBSERVERS: &str = r#"
    local pitch = OverrideActionBar.pitchFrame
    Gap81PitchEvents = {}
    local observer = CreateFrame('Frame')
    observer:RegisterEvent('VEHICLE_ANGLE_UPDATE')
    observer:SetScript('OnEvent', function(_, _, normalized, radians)
        Gap81PitchEvents[#Gap81PitchEvents + 1] = {normalized, radians}
    end)
    function Gap81AssertPitch(normalized, radians)
        local last = Gap81PitchEvents[#Gap81PitchEvents]
        assert(last and math.abs(last[1] - normalized) < 1e-6, 'normalized pitch event')
        assert(math.abs(last[2] - radians) < 1e-6, 'radian pitch event')
        local _, relative, _, _, y = pitch.PitchMarker:GetPoint()
        assert(relative == pitch.PitchOverlay, 'original pitch marker anchor')
        assert(math.abs(y - (normalized * (pitch.PitchOverlay:GetHeight() - 35) + 14)) < 1e-5, 'original pitch marker position')
    end
"#;

fn init_pitch(env: &WowLuaEnv) {
    env.exec(VEHICLE_FIXTURE).unwrap();
    env.exec(PITCH_OBSERVERS).unwrap();
    env.exec("A_Admin.SetManualClock(100)").unwrap();
}

fn supply_pitch(env: &WowLuaEnv, normalized: f64, held: Option<&str>) {
    env.exec("Gap81Enter(1); wipe(Gap81PitchEvents)").unwrap();
    env.state().borrow_mut().vehicle_seats.pitch = Some(VehiclePitch {
        normalized,
        minimum_radians: -0.4,
        maximum_radians: 0.6,
        normalized_per_second: 0.2,
        up_held: held == Some("up"),
        down_held: held == Some("down"),
    });
}

fn assert_pitch(env: &WowLuaEnv, expected: f64) {
    let radians = expected - 0.4;
    env.exec(&format!("Gap81AssertPitch({expected}, {radians})")).unwrap();
}

fn step_pitch(env: &WowLuaEnv, command: &str, values: [(f64, f64); 2]) {
    init_pitch(env);
    for (initial, expected) in values {
        supply_pitch(env, initial, None);
        run_binding(env, command, "down");
        assert_pitch(env, expected);
    }
}

prefork_full_ui_case! {
fn vehicle_aim_increment_moves_and_caps_the_pitch_marker(env: &WowLuaEnv) {
    step_pitch(env, "VEHICLEAIMINCREMENT", [(0.4, 0.5), (0.95, 1.0)]);
}
}

prefork_full_ui_case! {
fn vehicle_aim_decrement_moves_and_caps_the_pitch_marker(env: &WowLuaEnv) {
    step_pitch(env, "VEHICLEAIMDECREMENT", [(0.4, 0.3), (0.05, 0.0)]);
}
}

fn advance(env: &WowLuaEnv, elapsed: f64) {
    env.exec(&format!("A_Admin.AdvanceTime({elapsed})")).unwrap();
}

fn start_pitch(env: &WowLuaEnv, command: &str, expected: [f64; 2]) {
    init_pitch(env);
    for (elapsed, expected) in [0.5, 1.25].into_iter().zip(expected) {
        supply_pitch(env, 0.5, None);
        run_binding(env, command, "down");
        advance(env, elapsed);
        assert_pitch(env, expected);
    }
}

prefork_full_ui_case! {
fn holding_vehicle_aim_up_moves_the_pitch_marker_over_time(env: &WowLuaEnv) {
    start_pitch(env, "VEHICLEAIMUP", [0.6, 0.75]);
}
}

prefork_full_ui_case! {
fn holding_vehicle_aim_down_moves_the_pitch_marker_over_time(env: &WowLuaEnv) {
    start_pitch(env, "VEHICLEAIMDOWN", [0.4, 0.25]);
}
}

fn stop_pitch(env: &WowLuaEnv, command: &str, direction: &str, other: &str) {
    init_pitch(env);
    for held in [direction, other] {
        supply_pitch(env, 0.5, Some(held));
        run_binding(env, command, "up");
        advance(env, 0.5);
        if held == direction {
            let events: u32 = env.eval("return #Gap81PitchEvents").unwrap();
            assert_eq!(events, 0, "released direction must not change pitch");
        } else {
            assert_pitch(env, if held == "up" { 0.6 } else { 0.4 });
        }
    }
}

prefork_full_ui_case! {
fn releasing_vehicle_aim_up_stops_only_upward_pitch(env: &WowLuaEnv) {
    stop_pitch(env, "VEHICLEAIMUP", "up", "down");
}
}

prefork_full_ui_case! {
fn releasing_vehicle_aim_down_stops_only_downward_pitch(env: &WowLuaEnv) {
    stop_pitch(env, "VEHICLEAIMDOWN", "down", "up");
}
}

const ENEMY_POOL: &str = r#"
    ClearTarget()
    A_Admin.SetEnemyPool({name='Creature'}, {name='Enemy One'}, {name='Enemy Two'}, {name='Dead Player'})
"#;

fn supply_enemy_players(env: &WowLuaEnv) {
    env.exec(ENEMY_POOL).unwrap();
    let state = env.state();
    let mut sim = state.borrow_mut();
    for (unit, guid) in sim.enemy_pool[1..].iter_mut().zip(["Player-0000-00000001", "Player-0000-00000002", "Player-0000-00000003"]) {
        unit.is_player = true;
        unit.guid = guid.into();
    }
    sim.enemy_pool[3].health = 0;
}

prefork_full_ui_case! {
fn hostile_player_bindings_cycle_live_players_in_both_directions(env: &WowLuaEnv) {
    supply_enemy_players(env);
    for (command, expected) in [("TARGETNEARESTENEMYPLAYER", "Enemy One"), ("TARGETPREVIOUSENEMYPLAYER", "Enemy Two"), ("TARGETNEARESTENEMYPLAYER", "Enemy One")] {
        run_binding(env, command, "down");
        let selected: String = env.eval("return UnitName('target')").unwrap();
        assert_eq!(selected, expected);
    }
}
}

prefork_full_ui_case! {
fn walk_run_binding_toggles_ground_speed_without_changing_run_capability(env: &WowLuaEnv) {
    env.exec("A_Admin.SetMoving(true)").unwrap();
    for (walk, run) in [(2.0, 8.0), (3.5, 12.0)] {
        let state = env.state();
        state.borrow_mut().player.movement_speeds.walk = Some(walk);
        state.borrow_mut().player.movement_speeds.run = run;
        for expected in [walk, run] {
            run_binding(env, "TOGGLERUN", "down");
            let (current, maximum): (f64, f64) = env.eval("local a,b = GetUnitSpeed('player'); return a,b").unwrap();
            assert_eq!((current, maximum), (expected, run));
        }
    }
}
}
