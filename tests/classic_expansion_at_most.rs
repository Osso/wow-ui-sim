//! `ClassicExpansionAtLeast` and `ClassicExpansionAtMost` on the examined clients (answer 413).
#![cfg(not(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
)))]

use wow_ui_sim::lua_api::WowLuaEnv;

/// Retail, PTR and Forever do not compare the level.
#[test]
#[cfg(not(feature = "client-mists"))]
fn mainline_clients_are_at_least_each_expansion() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        for _, level in ipairs({0, 0.5, 4, 10, 11, '8', 4294967295}) do
            assert(ClassicExpansionAtLeast(level) == true, level)
            assert(ClassicExpansionAtMost(level) == false, level)
        end
        assert(select('#', ClassicExpansionAtMost(8)) == 1)
    "#,
    )
    .unwrap();
}

#[test]
#[cfg(feature = "client-mists")]
fn mists_compares_the_whole_level_with_its_own() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        for level, results in pairs({[0] = {true, false}, [3.9] = {true, false}, [4] = {true, true},
            [4.9] = {true, true}, ['4'] = {true, true}, [5] = {false, true},
            [4294967295] = {false, true}}) do
            assert(ClassicExpansionAtLeast(level) == results[1], level)
            assert(ClassicExpansionAtMost(level) == results[2], level)
        end
    "#,
    )
    .unwrap();
}

/// BigWigs asks for Mists first and corrects the result with the interface version.
#[test]
#[cfg(feature = "client-wowforever")]
fn classic_expansion_predicate_matches_bigwigs_forever_branch() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local isSpecBased = ClassicExpansionAtLeast(LE_EXPANSION_MISTS_OF_PANDARIA)
        assert(isSpecBased == true)
        local version = select(4, GetBuildInfo())
        if version > 16000 and version < 20000 then
            isSpecBased = false
        end
        assert(isSpecBased == false)
        assert(ClassicExpansionAtMost(LE_EXPANSION_CATACLYSM) == false)
    "#,
    )
    .unwrap();
}

#[test]
fn a_wrong_level_is_an_argument_error() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        for name, result in pairs({ClassicExpansionAtLeast = 'isAtLeast',
            ClassicExpansionAtMost = 'isAtMost'}) do
            local usage = 'Usage: local ' .. result .. ' = ' .. name .. '(expansionLevel)'
            local range = '(outside of expected range 0 to 4294967295 - ' .. usage .. ')'
            local ok, message = pcall(_G[name])
            assert(not ok and message:find('(' .. usage .. ')', 1, true), message)
            for _, value in ipairs({-1, 4294967296, 0 / 0, 'x', true, {}}) do
                ok, message = pcall(_G[name], value)
                assert(not ok and message:find(range, 1, true), message)
            end
        end
    "#,
    )
    .unwrap();
}

#[test]
#[cfg(feature = "client-wowforever")]
fn a_secret_level_needs_an_untainted_caller() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(ClassicExpansionAtMost(secretwrap(10.5)) == false)
        assert(not pcall(ClassicExpansionAtMost, secretwrap('8')))
        local secretEight = secretwrap(8)
        local function taintedCaller()
            local ok, err = pcall(ClassicExpansionAtMost, secretEight)
            assert(not ok and err:find('untainted execution', 1, true), err)
            assert(ClassicExpansionAtMost(10) == false)
        end
        debug.setobjecttaint(taintedCaller, 'ClassicExpansionProbe')
        taintedCaller()
    "#,
    )
    .unwrap();
}

#[test]
fn the_comparison_survives_the_environment_cleanup() {
    let env = WowLuaEnv::new().unwrap();
    env.loader_env().restore_post_cleanup_globals().unwrap();
    env.exec("assert(ClassicExpansionAtLeast(0) == true and ClassicExpansionAtMost(0) == false)")
        .unwrap();
}
