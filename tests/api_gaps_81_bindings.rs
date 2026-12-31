#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

const VEHICLE_FIXTURE: &str = r#"
    A_Admin.SetVehicleUIIndicator(227, {background = 252256, seats = {
        {seat=1, x=.2, y=.25}, {seat=4, x=.5, y=.75},
    }})
    function Gap81Enter(seat, pitch)
        if UnitUsingVehicle('player') then VehicleExit() end
        A_Admin.EnterVehicle({indicatorID=227, vehicleGUID='Vehicle-0-1-1-1-33062-0000000001',
            playerSeat=seat, showVehicleFrame=true, mayChooseExit=true, hasPitch=true,
            hidesPetFrame=false, hasComboPoints=false, pitch=pitch, seats={
            {controlType='Root', ejectable=false, canSwitch=true, nextSeat=4},
            {controlType='Child', ejectable=false, canSwitch=true, nextSeat=1},
            {controlType='None', ejectable=false, canSwitch=true, previousSeat=4},
            {controlType='Child', ejectable=false, canSwitch=true, previousSeat=1},
        }})
    end
    function Gap81AssertSeat(seat)
        local _, occupant = UnitVehicleSeatInfo('player', seat)
        assert(occupant == UnitName('player'), 'virtual seat ' .. seat .. ' owns the player')
        local buttons = VehicleSeatIndicator.buttons
        assert(buttons[1].PlayerIcon:IsShown() == (seat == 1), 'first button represents seat 1')
        assert(buttons[2].PlayerIcon:IsShown() == (seat == 4), 'second button represents seat 4')
    end
"#;

fn run_binding(env: &WowLuaEnv, command: &str, phase: &str) {
    let state = env.state();
    let before = state.borrow().lua_error_records.len();
    env.exec(&format!("RunBinding('{command}', '{phase}')"))
        .unwrap();
    let sim = state.borrow();
    assert_eq!(
        sim.lua_error_records.len(),
        before,
        "{command} {phase}: {:?}",
        &sim.lua_error_records[before..]
    );
}

fn seat_cycle(env: &WowLuaEnv, command: &str, cases: [(u8, u8); 2]) {
    env.exec(VEHICLE_FIXTURE).unwrap();
    for (from, to) in cases {
        env.exec(&format!("Gap81Enter({from}); Gap81AssertSeat({from})"))
            .unwrap();
        run_binding(env, command, "down");
        env.exec(&format!("Gap81AssertSeat({to})")).unwrap();
    }
}

prefork_full_ui_case! {
fn next_vehicle_seat_applies_the_supplied_forward_outcome(env: &WowLuaEnv) {
    seat_cycle(env, "VEHICLENEXTSEAT", [(1, 4), (2, 1)]);
    env.exec("Gap81Enter(1); VehicleSeatIndicator.buttons[2]:Click('LeftButton'); Gap81AssertSeat(4)").unwrap();
}
}

prefork_full_ui_case! {
fn previous_vehicle_seat_applies_the_supplied_reverse_outcome(env: &WowLuaEnv) {
    seat_cycle(env, "VEHICLEPREVSEAT", [(4, 1), (3, 4)]);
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

fn supply_pitch(env: &WowLuaEnv, flags: u32, radians: f64, held: Option<&str>) {
    env.exec(&format!(
        "Gap81Enter(4, {{flags={flags}, minRadians=-0.8, maxRadians=1.2, \
         radians={radians}, radiansPerSecond=0.4}}); wipe(Gap81PitchEvents)"
    ))
    .unwrap();
    if let Some(held) = held {
        let mut sim = env.state().borrow_mut();
        sim.vehicle_seats.aim_up_held = held == "up";
        sim.vehicle_seats.aim_down_held = held == "down";
    }
}

fn assert_pitch(env: &WowLuaEnv, normalized: f64, radians: f64) {
    env.exec(&format!("Gap81AssertPitch({normalized}, {radians})"))
        .unwrap();
}

fn assert_row_pitch(env: &WowLuaEnv, normalized: f64) {
    assert_pitch(env, normalized, 2.0 * normalized - 0.8);
}

const ROW_PITCH_LIMITS: u32 = 64;
const FIXED_LIMIT: f64 = std::f32::consts::FRAC_PI_2 as f64;

fn step_pitch(env: &WowLuaEnv, command: &str, values: [(u32, f64, f64, f64); 3]) {
    init_pitch(env);
    for (flags, initial, normalized, radians) in values {
        supply_pitch(env, flags, initial, None);
        run_binding(env, command, "down");
        assert_pitch(env, normalized, radians);
    }
}

prefork_full_ui_case! {
fn vehicle_aim_increment_moves_and_caps_the_pitch_marker(env: &WowLuaEnv) {
    step_pitch(env, "VEHICLEAIMINCREMENT", [
        (ROW_PITCH_LIMITS, 0.0, 0.45, 0.1),
        (ROW_PITCH_LIMITS, 1.17, 1.0, 1.2),
        (0, 1.52, 1.0, FIXED_LIMIT),
    ]);
}
}

prefork_full_ui_case! {
fn vehicle_aim_decrement_moves_and_caps_the_pitch_marker(env: &WowLuaEnv) {
    step_pitch(env, "VEHICLEAIMDECREMENT", [
        (ROW_PITCH_LIMITS, 0.0, 0.35, -0.1),
        (ROW_PITCH_LIMITS, -0.77, 0.0, -0.8),
        (0, -1.52, 0.0, -FIXED_LIMIT),
    ]);
}
}

fn advance(env: &WowLuaEnv, elapsed: f64) {
    env.exec(&format!("A_Admin.AdvanceTime({elapsed})"))
        .unwrap();
}

fn start_pitch(env: &WowLuaEnv, command: &str, expected: [f64; 2]) {
    init_pitch(env);
    for (elapsed, expected) in [0.5, 1.25].into_iter().zip(expected) {
        supply_pitch(env, ROW_PITCH_LIMITS, 0.2, None);
        run_binding(env, command, "down");
        advance(env, elapsed);
        assert_row_pitch(env, expected);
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
        supply_pitch(env, ROW_PITCH_LIMITS, 0.2, Some(held));
        run_binding(env, command, "up");
        advance(env, 0.5);
        if held == direction {
            let events: i32 = env.eval("return #Gap81PitchEvents").unwrap();
            assert_eq!(events, 0, "released direction must not change pitch");
        } else {
            assert_row_pitch(env, if held == "up" { 0.6 } else { 0.4 });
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

prefork_full_ui_case! {
fn aim_inputs_count_before_the_vehicle_and_do_not_clear_each_other(env: &WowLuaEnv) {
    init_pitch(env);
    env.exec("VehicleAimUpStart()").unwrap();
    supply_pitch(env, ROW_PITCH_LIMITS, 0.2, None);
    advance(env, 0.5);
    assert_row_pitch(env, 0.6);
    env.exec("wipe(Gap81PitchEvents); VehicleAimDownStart()").unwrap();
    advance(env, 0.5);
    let events: i32 = env.eval("return #Gap81PitchEvents").unwrap();
    assert_eq!(events, 0, "both directions are held");
    env.exec("VehicleAimDownStop()").unwrap();
    advance(env, 0.25);
    assert_row_pitch(env, 0.65);
}
}

const ENEMY_POOL: &str = r#"
    ClearTarget()
    A_Admin.SetEnemyPool({name='Creature'}, {name='Enemy One'}, {name='Enemy Two'}, {name='Enemy Three'})
"#;

fn supply_enemy_players(env: &WowLuaEnv) {
    env.exec(ENEMY_POOL).unwrap();
    let state = env.state();
    let mut sim = state.borrow_mut();
    // The group has the low numbers, and a target is found by its GUID.
    for (unit, guid) in sim.enemy_pool[1..].iter_mut().zip([
        "Player-0000-00000A01",
        "Player-0000-00000A02",
        "Player-0000-00000A03",
    ]) {
        unit.is_player = true;
        unit.guid = guid.into();
    }
}

prefork_full_ui_case! {
fn hostile_player_bindings_use_both_directions_in_the_supplied_order(env: &WowLuaEnv) {
    supply_enemy_players(env);
    env.exec("TargetNearestEnemy(); assert(UnitName('target') == 'Creature'); ClearTarget()")
        .unwrap();
    for (command, expected) in [
        ("TARGETNEARESTENEMYPLAYER", "Enemy One"),
        ("TARGETNEARESTENEMYPLAYER", "Enemy Two"),
        ("TARGETPREVIOUSENEMYPLAYER", "Enemy One"),
        ("TARGETNEARESTENEMYPLAYER", "Enemy Two"),
        ("TARGETNEARESTENEMYPLAYER", "Enemy Three"),
        ("TARGETPREVIOUSENEMYPLAYER", "Enemy Two"),
    ] {
        run_binding(env, command, "down");
        let selected: String = env.eval("return UnitName('target')").unwrap();
        assert_eq!(selected, expected);
    }
}
}

fn supply_target_world(env: &WowLuaEnv, positions: [[f32; 3]; 3]) {
    use wow_ui_sim::lua_api::state::{NearestTargetUnit, NearestTargetWorld};
    supply_enemy_players(env);
    let state = env.state();
    let mut sim = state.borrow_mut();
    sim.player.facing = Some(0.0);
    let candidates = sim.enemy_pool[1..]
        .iter()
        .cloned()
        .zip(positions)
        .map(|(unit, position)| NearestTargetUnit {
            unit,
            position,
            creature_type_flags: 0,
            is_ghost: false,
            feigning_death: false,
            can_attack: true,
            can_assist: false,
        })
        .collect();
    sim.nearest_target_world = Some(NearestTargetWorld {
        origin: [0.0; 3],
        candidates,
    });
}

fn selected_by_binding(env: &WowLuaEnv, command: &str) -> String {
    run_binding(env, command, "down");
    env.eval("return UnitName('target') or '<none>'").unwrap()
}

prefork_full_ui_case! {
fn target_direction_takes_the_nearest_enemy_inside_the_cone(env: &WowLuaEnv) {
    supply_target_world(env, [[2.0, 0.0, 0.0], [6.0, -6.0, 0.0], [3.0, -3.0, 0.0]]);
    let target = |call: &str| -> String {
        env.exec(&format!("ClearTarget(); {call}")).unwrap();
        env.eval("return UnitName('target') or '<none>'").unwrap()
    };
    // The direction turns clockwise from the x axis. Enemy One is nearer, but outside the cone.
    assert_eq!(target("TargetDirectionEnemy(math.pi / 4)"), "Enemy Three");
    assert_eq!(target("TargetDirectionEnemy(0)"), "<none>", "the first choice is held");
    let next = |direction: &str| target(&format!("TargetDirectionFinished(); {direction}"));
    assert_eq!(next("TargetDirectionEnemy(0)"), "Enemy One");
    assert_eq!(next("TargetDirectionEnemy(-math.pi / 4)"), "Enemy One", "all are outside the cone");
    assert_eq!(next("TargetDirectionFriend(0)"), "<none>");
}
}

prefork_full_ui_case! {
fn hostile_player_binding_ranks_cone_before_squared_distance(env: &WowLuaEnv) {
    let mut observed = Vec::new();
    env.exec("A_Admin.SetManualClock(100)").unwrap();
    for positions in [
        [[0.0, 4.0, 0.0], [30.0, 0.0, 0.0], [2.0, 0.0, 52.0]],
        [[2.0, 0.0, 9.0], [0.0, 11.0, 0.0], [6.0, 0.0, 0.0]],
    ] {
        advance(env, 10.0);
        supply_target_world(env, positions);
        observed.push(selected_by_binding(env, "TARGETNEARESTENEMYPLAYER"));
    }
    assert_eq!(observed, ["Enemy Two", "Enemy Three"]);
}
}

prefork_full_ui_case! {
fn hostile_player_reverse_binding_reuses_order_until_three_seconds(env: &WowLuaEnv) {
    let mut observed = Vec::new();
    env.exec("A_Admin.SetManualClock(100)").unwrap();
    for elapsed in [2.999, 3.0] {
        advance(env, 10.0);
        supply_target_world(env, [[1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [3.0, 0.0, 0.0]]);
        assert_eq!(selected_by_binding(env, "TARGETNEARESTENEMYPLAYER"), "Enemy One");
        env.state().borrow_mut().nearest_target_world.as_mut().unwrap().candidates[1].position[0] = 0.5;
        advance(env, elapsed);
        observed.push(selected_by_binding(env, "TARGETPREVIOUSENEMYPLAYER"));
    }
    assert_eq!(observed, ["Enemy Three", "Enemy Two"]);
}
}

prefork_full_ui_case! {
fn fresh_reverse_binding_uses_native_small_list_tie_order(env: &WowLuaEnv) {
    env.exec("A_Admin.SetManualClock(100)").unwrap();
    for (count, next) in [(2, "Enemy One"), (3, "Enemy Three")] {
        advance(env, 10.0);
        supply_target_world(env, [[4.0, 0.0, 0.0]; 3]);
        env.state().borrow_mut().nearest_target_world.as_mut().unwrap().candidates.truncate(count);
        assert_eq!(selected_by_binding(env, "TARGETPREVIOUSENEMYPLAYER"), "Enemy Two");
        assert_eq!(selected_by_binding(env, "TARGETNEARESTENEMYPLAYER"), next);
    }
}
}

fn exclude_nearest_units(env: &WowLuaEnv, feign: bool) {
    let state = env.state();
    let mut sim = state.borrow_mut();
    let candidates = &mut sim.nearest_target_world.as_mut().unwrap().candidates;
    if feign {
        candidates[0].creature_type_flags = 1;
        candidates[1].feigning_death = true;
    } else {
        candidates[1].creature_type_flags = 1;
        candidates[2].unit.health = 0;
    }
}

prefork_full_ui_case! {
fn hostile_binding_skips_flagged_creatures_and_dead_or_feigning_units(env: &WowLuaEnv) {
    env.exec("A_Admin.SetManualClock(100)").unwrap();
    for (feign, expected) in [(true, "Enemy Three"), (false, "Enemy One")] {
        advance(env, 10.0);
        supply_target_world(env, [[3.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]]);
        exclude_nearest_units(env, feign);
        assert_eq!(selected_by_binding(env, "TARGETNEARESTENEMYPLAYER"), expected);
    }
}
}

prefork_full_ui_case! {
fn hostile_bindings_skip_ghosts_with_positive_health(env: &WowLuaEnv) {
    env.exec("A_Admin.SetManualClock(100)").unwrap();
    let mut observed = Vec::new();
    for (binding, ghost, positions) in [
        ("TARGETPREVIOUSENEMY", 0, [[1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [3.0, 0.0, 0.0]]),
        ("TARGETNEARESTENEMYPLAYER", 2, [[2.0, 0.0, 0.0], [3.0, 0.0, 0.0], [1.0, 0.0, 0.0]]),
    ] {
        advance(env, 10.0);
        supply_target_world(env, positions);
        env.state().borrow_mut().nearest_target_world.as_mut().unwrap().candidates[ghost].is_ghost = true;
        observed.push(selected_by_binding(env, binding));
    }
    assert_eq!(observed, ["Enemy Two", "Enemy One"]);
}
}

fn supply_friendly_world(env: &WowLuaEnv) {
    supply_target_world(env, [[1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [3.0, 0.0, 0.0]]);
    let state = env.state();
    let mut sim = state.borrow_mut();
    let candidates = &mut sim.nearest_target_world.as_mut().unwrap().candidates;
    for (candidate, name) in candidates.iter_mut().zip(["Fallen", "Guard", "Scout"]) {
        candidate.unit.name = name.into();
        candidate.unit.is_enemy = false;
        candidate.unit.reaction = 5;
        candidate.can_assist = true;
        candidate.can_attack = false;
    }
    candidates[0].unit.health = 0;
    candidates[1].unit.is_player = false;
}

prefork_full_ui_case! {
fn friendly_bindings_require_living_assistable_units_and_check_player_category(env: &WowLuaEnv) {
    supply_friendly_world(env);
    let first = selected_by_binding(env, "TARGETNEARESTFRIEND");
    let player = selected_by_binding(env, "TARGETPREVIOUSFRIENDPLAYER");
    assert_eq!([first, player], ["Guard", "Scout"]);
}
}

fn assert_ground_speed(env: &WowLuaEnv, expected: f64, run: f64) {
    let observed = env
        .eval::<(f64, f64)>("local current, run = GetUnitSpeed('player'); return current, run")
        .unwrap();
    assert_eq!(observed, (expected, run));
}

fn toggle_walk(env: &WowLuaEnv) {
    run_binding(env, "TOGGLERUN", "down");
}

const WALK_MODE_PRIORITY: &str = r#"
    A_Admin.SetSwimming(true)
    assert(GetUnitSpeed('player') == 4.722222, 'swimming overrides walk')
    A_Admin.SetFlying(true)
    assert(GetUnitSpeed('player') == 7, 'flight overrides swimming and walk')
    A_Admin.SetFlying(false)
    A_Admin.SetSwimming(false)
    assert(GetUnitSpeed('player') == 2.5, 'ground walk survives mode changes')
"#;

prefork_full_ui_case! {
fn walk_run_binding_toggles_ground_speed_without_changing_run_capability(env: &WowLuaEnv) {
    env.exec("A_Admin.SetMoving(true)").unwrap();
    assert_ground_speed(env, 7.0, 7.0);
    env.exec("A_Admin.SetMoving(false)").unwrap();
    toggle_walk(env);
    assert_ground_speed(env, 0.0, 7.0);
    env.exec("A_Admin.SetMoving(true)").unwrap();
    assert_ground_speed(env, 2.5, 7.0);
    env.exec(WALK_MODE_PRIORITY).unwrap();
    toggle_walk(env);
    for (walk, run, expected) in [(2.0, 8.0, 2.0), (3.5, 12.0, 3.5), (14.0, 12.0, 12.0)] {
        let state = env.state();
        state.borrow_mut().player.movement_speeds.walk = walk.into();
        state.borrow_mut().player.movement_speeds.run = run;
        toggle_walk(env);
        assert_ground_speed(env, expected, run);
        toggle_walk(env);
        assert_ground_speed(env, run, run);
    }
}
}
