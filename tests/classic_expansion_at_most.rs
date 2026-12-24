#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn classic_expansion_comparison_preserves_distinct_current_level() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(GetClassicExpansionLevel() == 0)
        assert(GetExpansionLevel() == 0)
        assert(LE_EXPANSION_LEVEL_CURRENT == 0)
        assert(ClassicExpansionAtLeast(0) == true)
        assert(ClassicExpansionAtMost(0) == true)
        for _, level in ipairs({0.5, 1, 4, 10.5, 11}) do
            assert(ClassicExpansionAtMost(level) == true)
            assert(ClassicExpansionAtLeast(level) == false)
        end
        assert(ClassicExpansionAtMost(-1) == false)
        assert(select('#', ClassicExpansionAtMost(8)) == 1)
        assert(type(ClassicExpansionAtMost(8)) == 'boolean')
    "#,
    )
    .unwrap();
}

#[test]
fn classic_expansion_predicate_matches_bigwigs_forever_branch() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local isSpecBased = ClassicExpansionAtLeast(LE_EXPANSION_MISTS_OF_PANDARIA)
        assert(isSpecBased == false)
        local version = select(4, GetBuildInfo())
        if version > 16000 and version < 20000 then
            isSpecBased = false
        end
        assert(isSpecBased == false)
        assert(ClassicExpansionAtMost(LE_EXPANSION_SHADOWLANDS) == true)
        assert(ClassicExpansionAtMost(LE_EXPANSION_CATACLYSM) == true)
        local branch = ClassicExpansionAtMost(LE_EXPANSION_CATACLYSM) and 'pre-cata' or 'forever'
        assert(branch == 'pre-cata')
    "#,
    )
    .unwrap();
}

#[test]
fn classic_expansion_at_most_retains_existing_bootstrap_and_rejects_bad_arguments() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(not pcall(ClassicExpansionAtMost))
        assert(not pcall(ClassicExpansionAtMost, nil))
        for _, value in ipairs({'8', true, {}, function() end}) do
            assert(not pcall(ClassicExpansionAtMost, value))
        end
        assert(ClassicExpansionAtMost(secretwrap(10.5)) == true)
        assert(not pcall(ClassicExpansionAtMost, secretwrap('8')))
        local secretEight = secretwrap(8)
        local function taintedCaller()
            local ok, err = pcall(ClassicExpansionAtMost, secretEight)
            assert(not ok and err:find('untainted caller', 1, true))
            assert(ClassicExpansionAtMost(10) == true)
        end
        debug.setobjecttaint(taintedCaller, 'ClassicExpansionProbe')
        taintedCaller()
    "#,
    )
    .unwrap();
    env.loader_env().restore_post_cleanup_globals().unwrap();
    env.exec(
        "assert(GetClassicExpansionLevel() == 0 and ClassicExpansionAtLeast(0) and ClassicExpansionAtMost(10))",
    )
    .unwrap();
}
