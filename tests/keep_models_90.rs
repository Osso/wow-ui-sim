//! keep-models-90: Rust-backed C_Reputation predicates through the
//! original ReputationFrame consumer (ToggleCharacter opener).
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::c_api::c_reputation::FactionParagonInfo;
use wow_ui_sim::lua_api::WowLuaEnv;

fn panel_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.set_screen_size(1024.0, 768.0);
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    env
}

fn open_reputation(env: &WowLuaEnv) {
    env.exec("ToggleCharacter('ReputationFrame')").unwrap();
}

fn seed(env: &WowLuaEnv) {
    {
        let mut sim = env.state().borrow_mut();
        sim.faction_paragon.insert(
            2590,
            FactionParagonInfo {
                current_value: 1500,
                threshold: 10000,
                reward_quest_id: 90001,
                has_reward_pending: true,
                too_low_level_for_paragon: false,
                paragon_storage_level: 2,
            },
        );
        let mut low = sim.faction_paragon.get(&2590).unwrap().clone();
        low.too_low_level_for_paragon = true;
        sim.faction_paragon.insert(2570, low);
        sim.major_factions.entry(2590).or_default().faction_id = 2590;
    }
    env.exec(
        "A_Admin.SetReputationFactions({{factionID=2590,name='Council',\
         description='d',reaction=6,currentReactionThreshold=0,\
         nextReactionThreshold=12000,currentStanding=8200,isChild=true,\
         isAccountWide=true},{factionID=2570,name='Hallowfall',\
         description='d',reaction=7,currentReactionThreshold=0,\
         nextReactionThreshold=21000,currentStanding=4500,isChild=true}})",
    )
    .unwrap();
}

#[test]
fn reputation_predicates_agree_with_supplied_paragon_and_major_state() {
    let env = panel_env();
    seed(&env);
    open_reputation(&env);
    let result: String = env
        .eval(
            r#"
            if not ReputationFrame:IsVisible() then return "panel_hidden" end
            if not C_Reputation.IsFactionParagon(2590) then return "paragon_missing" end
            if C_Reputation.IsFactionParagon(72) then return "paragon_false_positive" end
            if not C_Reputation.IsFactionParagonForCurrentPlayer(2590) then
                return "paragon_player_missing" end
            if C_Reputation.IsFactionParagonForCurrentPlayer(2570) then
                return "paragon_player_low_level_leaked" end
            if not C_Reputation.IsMajorFaction(2590) then return "major_missing" end
            if C_Reputation.IsMajorFaction(72) then return "major_false_positive" end
            local v, t, q, p, low = C_Reputation.GetFactionParagonInfo(2590)
            if v ~= 1500 or t ~= 10000 or q ~= 90001 or p ~= true or low ~= false then
                return "paragon_info_mismatch" end
            if select('#', C_Reputation.GetFactionParagonInfo(2590)) ~= 6 then
                return "paragon_info_arity" end
            if select('#', C_Reputation.GetFactionParagonInfo(72)) ~= 0 then
                return "paragon_info_unknown_arity" end
            return "ok" "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[test]
fn reputation_predicates_reject_constant_producers() {
    let env = panel_env();
    seed(&env);
    open_reputation(&env);
    let result: String = env
        .eval(
            r#"
            local seen = {}
            for _, id in ipairs({2590, 2570, 72, 999999}) do
                seen[#seen + 1] = tostring(C_Reputation.IsFactionParagon(id))
                    .. "/" .. tostring(C_Reputation.IsFactionParagonForCurrentPlayer(id))
                    .. "/" .. tostring(C_Reputation.IsMajorFaction(id))
            end
            local joined = table.concat(seen, ",")
            if joined ~= "true/true/true,false/false/false,false/false/false,false/false/false" then
                return "matrix=" .. joined end
            return "ok" "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[test]
fn reputation_index_zero_and_bad_args_error_without_crashing() {
    let env = panel_env();
    seed(&env);
    open_reputation(&env);
    let result: String = env
        .eval(
            r#"
            local function errors(fn) return not pcall(fn) end
            if not errors(function() C_Reputation.ExpandFactionHeader(0) end) then
                return "expand_zero_ok" end
            if not errors(function() C_Reputation.CollapseFactionHeader(0) end) then
                return "collapse_zero_ok" end
            C_Reputation.SetSelectedFaction(0)
            if C_Reputation.GetSelectedFaction() ~= 0 then return "select_zero" end
            C_Reputation.SetWatchedFactionByIndex(0)
            if C_Reputation.GetWatchedFactionData() ~= nil then
                return "watch_zero" end
            if not errors(function() C_Reputation.ToggleFactionAtWar(0) end) then
                return "toggle_zero_ok" end
            if not errors(function() return C_Reputation.IsMajorFaction() end) then
                return "major_noarg_ok" end
            if not errors(function() return C_Reputation.IsFactionParagon('x') end) then
                return "paragon_badarg_ok" end
            if not errors(function() return C_Reputation.GetFactionParagonInfo() end) then
                return "paragon_info_noarg_ok" end
            return "ok" "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[test]
fn reputation_predicates_are_rust_producers_not_lua() {
    let env = panel_env();
    let result: String = env
        .eval(
            r#"
            for _, name in ipairs({"IsFactionParagon",
                "IsFactionParagonForCurrentPlayer", "IsMajorFaction",
                "GetFactionParagonInfo"}) do
                local info = debug.getinfo(C_Reputation[name], "S")
                if not info or info.source == "=(string)" then
                    return "lua_producer=" .. name end
            end
            return "ok" "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}
