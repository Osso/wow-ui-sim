//! Documented client functions that need only the state of the simulator.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::game_data::RACE_DATA;

fn run(env: &WowLuaEnv, code: &str) {
    env.exec(code).unwrap_or_else(|error| panic!("{error}"));
}

#[test]
fn a_measured_call_gives_its_results_and_then_the_measurement() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        local function work(first, second, third)
            C_AddOnProfiler.AddMeasuredCallEvent("start")
            local kept = {}
            for index = 1, 1000 do kept[index] = { index } end
            C_AddOnProfiler.AddMeasuredCallEvent("end")
            Kept = kept
            return third, second, first
        end
        local a, b, c, measured = C_AddOnProfiler.MeasureCall(work, 1, nil, 3)
        assert(a == 3 and b == nil and c == 1)
        assert(measured.elapsedMilliseconds > 0)
        assert(math.abs(measured.elapsedTicks / C_AddOnProfiler.GetTicksPerSecond() * 1000
            - measured.elapsedMilliseconds) < 0.001)
        assert(#measured.events == 2)
        assert(measured.events[1].name == "start" and measured.events[2].name == "end")
        assert(measured.events[2].elapsedTicks >= measured.events[1].elapsedTicks)
        C_AddOnProfiler.AddMeasuredCallEvent("outside")
        assert(#measured.events == 2)
    "#,
    );
}

#[test]
fn an_error_in_a_measured_call_goes_to_the_caller() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        local ok, message = pcall(C_AddOnProfiler.MeasureCall, function() error("broken", 0) end)
        assert(not ok and message == "broken", message)
        local measured = C_AddOnProfiler.MeasureCall(function() end)
        assert(#measured.events == 0)
    "#,
    );
}

fn select_race(env: &WowLuaEnv, file_name: &str, sex: i32) {
    let race = RACE_DATA.iter().position(|race| race.1 == file_name);
    let mut sim = env.state().borrow_mut();
    sim.player.race_index = race.expect("race");
    sim.player.sex = sex;
}

#[test]
fn the_character_data_is_the_race_of_the_player() {
    let env = WowLuaEnv::new().expect("create environment");
    select_race(&env, "Human", 3);
    run(
        &env,
        r#"
        local data = C_PlayerInfo.GetPlayerCharacterData()
        assert(data.name == "Human" and data.fileName == "Human", data.name)
        assert(data.createScreenIconAtlas == "charactercreate-humans" and data.sex == 1)
        assert(data.alternateFormRaceData == nil)
    "#,
    );
    select_race(&env, "Worgen", 2);
    run(
        &env,
        r#"
        local data = C_PlayerInfo.GetPlayerCharacterData()
        assert(data.fileName == "Worgen" and data.sex == 0)
        local form = data.alternateFormRaceData
        assert(form.raceID == 23 and form.fileName == "Human", form.raceID)
        assert(form.createScreenIconAtlas == "charactercreate-humans")
    "#,
    );
}

#[test]
fn a_tower_layer_gives_the_text_of_its_row_lock() {
    let env = WowLuaEnv::new().expect("create environment");
    run(&env, "assert(IsJailersTowerLayerTimeLocked(8) == nil)");
    env.state().borrow_mut().torghast.third_row_locked = true;
    run(
        &env,
        r#"
        assert(IsJailersTowerLayerTimeLocked(6) == nil)
        assert(IsJailersTowerLayerTimeLocked(7) == JAILERS_TOWER_LAYER_PICKER_THIRD_ROW_LOCKED)
        assert(IsJailersTowerLayerTimeLocked(7) ~= nil)
    "#,
    );
}

#[test]
fn a_graphics_restart_sends_its_event_after_the_call() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("GX_RESTARTED")
        frame:SetScript("OnEvent", function() Restarted = true end)
        RestartGx()
        assert(not Restarted)
    "#,
    );
    env.process_timers().expect("timers");
    run(&env, "assert(Restarted)");
}

#[test]
fn fixed_answers_of_the_english_client() {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        assert(DoesCurrentLocaleSellExpansionLevels() == true)
        assert(C_LegendaryCrafting.GetRuneforgeLegendaryCraftSpellID() == 288097)
        assert(IsMovieReadable(-1) == false)
    "#,
    );
}
