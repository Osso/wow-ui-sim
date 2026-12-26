//! The order of `SetWatchedFactionIndex` and its answer, for the classic clients. VERIFIED for
//! Mists (clean room answer 175), INFERRED for Wrath, Era and Anniversary.

use super::event_log;
use wow_ui_sim::lua_api::WowLuaEnv;

/// The watched faction and the number of `UPDATE_FACTION` events since the setter was called.
type Observation = (String, usize);

/// Rows 2 and 3 of the list are factions; row 1 is a header without reputation.
pub fn assert_the_watch_changes_after_the_setter(env: &WowLuaEnv) {
    event_log::install(env);
    let [second, third] = [2, 3].map(|index| row_name(env, index));
    let nothing = String::new();

    let steps = watch(env, "SetWatchedFactionIndex(2)");
    assert_eq!(steps, [(nothing.clone(), 0), (second.clone(), 1)]);
    let steps = watch(env, "SetWatchedFactionIndex(3)");
    assert_eq!(steps, [(second, 0), (third.clone(), 1)]);
    let steps = watch(env, "SetWatchedFactionIndex(3)");
    assert_eq!(steps, [(third.clone(), 0), (third.clone(), 0)], "no change");

    for index in [0, 1, 999, -1] {
        let clear = format!("SetWatchedFactionIndex({index})");
        let steps = watch(env, &clear);
        let expected = [(third.clone(), 0), (nothing.clone(), 1)];
        assert_eq!(steps, expected, "index {index} clears the watch");
        let steps = watch(env, &clear);
        let expected = [(nothing.clone(), 0), (nothing.clone(), 0)];
        assert_eq!(steps, expected, "index {index} without a watch");
        // The second call still sees the old faction. Its answer is no change.
        env.exec("SetWatchedFactionIndex(3)")
            .expect("first request");
        let steps = watch(env, "SetWatchedFactionIndex(3)");
        assert_eq!(steps, [(nothing.clone(), 0), (third.clone(), 1)]);
    }
}

pub fn assert_the_setter_checks_its_argument(env: &WowLuaEnv) {
    env.exec(
        r#"
        for _, argument in ipairs({'text', {}, true}) do
            local ok, message = pcall(SetWatchedFactionIndex, argument)
            assert(not ok and message:find('Usage: SetWatchedFactionIndex', 1, true), message)
        end
        assert(not pcall(SetWatchedFactionIndex), 'the index is required')
        "#,
    )
    .expect("usage errors");
}

/// Make the call, then observe directly after it and after the queue ran.
fn watch(env: &WowLuaEnv, call: &str) -> [Observation; 2] {
    event_log::take(env);
    env.exec(&format!("assert(select('#', {call}) == 0)"))
        .expect("the setter returns no values");
    let watched = watched_name(env);
    let events = event_log::take(env);
    let direct = events.iter().filter(|event| *event == "UPDATE_FACTION");
    let direct = (watched, direct.count());
    let answered = event_log::count_after_pass(env, "UPDATE_FACTION");
    [direct, (watched_name(env), answered)]
}

fn row_name(env: &WowLuaEnv, index: i32) -> String {
    env.eval(&format!("return (GetFactionInfo({index}))"))
        .expect("the name of the row")
}

/// The name of the row with the `isWatched` flag, or an empty string.
fn watched_name(env: &WowLuaEnv) -> String {
    env.eval(
        r#"
        for index = 1, GetNumFactions() do
            if select(12, GetFactionInfo(index)) then return (GetFactionInfo(index)) end
        end
        return ''
        "#,
    )
    .expect("the watched row")
}
