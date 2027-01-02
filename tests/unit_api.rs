//! Tests for unit API functions (unit_api.rs).

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

// ============================================================================
// UnitRace
// ============================================================================

#[test]
fn test_unit_race_returns_name_and_file() {
    let env = env();
    let (name, file): (String, String) = env.eval("return UnitRace('player')").unwrap();
    assert_eq!(name, "Human");
    assert_eq!(file, "Human");
}

/// Clean-room answer 697: a creature without a race gives no values, not the race of the player.
#[test]
fn unit_race_of_a_target_is_the_race_of_that_unit() {
    let env = env();
    env.exec(
        r##"
        A_Admin.SetTarget("Boar", 10, 1, true)
        assert(select("#", UnitRace("target")) == 0, "a creature without a race")
        A_Admin.SetTarget("Birch", 70, 11, false)
        local name, file, id = UnitRace("target")
        assert(name == "Night Elf" and file == "NightElf" and id == 4, "the race of a player")
        "##,
    )
    .unwrap();
    env.state()
        .borrow_mut()
        .current_target
        .as_mut()
        .unwrap()
        .race_index = Some(8);
    env.exec(r#"assert(select(3, UnitRace("target")) == 10, "the ID of a blood elf")"#)
        .unwrap();
    {
        let mut sim = env.state().borrow_mut();
        let target = sim.current_target.as_mut().unwrap();
        target.is_player = false;
    }
    env.exec(
        r##"
        local name, file, id = UnitRace("target")
        assert(name == "Birch" and file == "BloodElf" and id == 10, "a creature gives its own name")
        "##,
    )
    .unwrap();
}

// ============================================================================
// UnitSex
// ============================================================================

#[test]
fn test_unit_sex_returns_male() {
    let env = env();
    let sex: i32 = env.eval("return UnitSex('player')").unwrap();
    assert_eq!(sex, 2);
}

// ============================================================================
// UnitClass
// ============================================================================

#[test]
fn test_unit_class_returns_three_values() {
    let env = env();
    let (name, file, id): (String, String, i32) = env.eval("return UnitClass('player')").unwrap();
    assert_eq!(name, "Paladin");
    assert_eq!(file, "PALADIN");
    assert_eq!(id, 2);
}

// ============================================================================
// UnitClassBase
// ============================================================================

#[test]
fn test_unit_class_base_returns_file_name() {
    let env = env();
    let file: String = env.eval("return UnitClassBase('player')").unwrap();
    assert_eq!(file, "PALADIN");
}

/// The classes of the active client in enumeration order: ID, English name, token.
/// Mists, Era, Anniversary: `ChrClasses`. Wrath: `CLASS_SORT_ORDER` (FrameXML/Constants.lua:71-82).
fn classes() -> Vec<(i32, &'static str, &'static str)> {
    let last_id = if cfg!(modern_retail_api) { 13 } else { 11 };
    let missing: &[i32] = if cfg!(vanilla_client_api) {
        &[6, 10]
    } else if cfg!(feature = "client-wrath") {
        &[10]
    } else {
        &[]
    };
    [
        (1, "Warrior", "WARRIOR"),
        (2, "Paladin", "PALADIN"),
        (3, "Hunter", "HUNTER"),
        (4, "Rogue", "ROGUE"),
        (5, "Priest", "PRIEST"),
        (6, "Death Knight", "DEATHKNIGHT"),
        (7, "Shaman", "SHAMAN"),
        (8, "Mage", "MAGE"),
        (9, "Warlock", "WARLOCK"),
        (10, "Monk", "MONK"),
        (11, "Druid", "DRUID"),
        (12, "Demon Hunter", "DEMONHUNTER"),
        (13, "Evoker", "EVOKER"),
    ]
    .into_iter()
    .filter(|(id, _, _)| *id <= last_id && !missing.contains(id))
    .collect()
}

// ============================================================================
// GetNumClasses
// ============================================================================

#[test]
fn test_get_num_classes() {
    let env = env();
    let num: i32 = env.eval("return GetNumClasses()").unwrap();
    assert_eq!(num as usize, classes().len());
}

// ============================================================================
// GetClassInfo
// ============================================================================

#[test]
fn test_get_class_info_warrior() {
    let env = env();
    let (name, file, id): (String, String, i32) = env.eval("return GetClassInfo(1)").unwrap();
    assert_eq!(name, "Warrior");
    assert_eq!(file, "WARRIOR");
    assert_eq!(id, 1);
}

#[cfg(modern_retail_api)]
#[test]
fn test_get_class_info_evoker() {
    let env = env();
    let (name, file, id): (String, String, i32) = env.eval("return GetClassInfo(13)").unwrap();
    assert_eq!(name, "Evoker");
    assert_eq!(file, "EVOKER");
    assert_eq!(id, 13);
}

#[cfg(not(vanilla_client_api))]
#[test]
fn test_get_class_info_death_knight() {
    let env = env();
    let (name, file, id): (String, String, i32) = env.eval("return GetClassInfo(6)").unwrap();
    assert_eq!(name, "Death Knight");
    assert_eq!(file, "DEATHKNIGHT");
    assert_eq!(id, 6);
}

#[cfg(any(modern_retail_api, feature = "client-mists"))]
#[test]
fn test_get_class_info_unknown_index() {
    let env = env();
    let unknown: bool = env.eval("return GetClassInfo(99) == nil").unwrap();
    assert!(unknown);
}

#[cfg(not(any(modern_retail_api, feature = "client-mists")))]
#[test]
fn test_get_class_info_after_the_last_class_returns_nothing() {
    let count: i32 = env()
        .eval("return select('#', GetClassInfo(GetNumClasses() + 1))")
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn test_get_class_info_all_classes() {
    let env = env();
    for (index, (class_id, exp_name, exp_file)) in (1..).zip(classes()) {
        let (name, file, id): (String, String, i32) =
            env.eval(&format!("return GetClassInfo({index})")).unwrap();
        assert_eq!(
            (id, name.as_str(), file.as_str()),
            (class_id, exp_name, exp_file)
        );
    }
}

// ============================================================================
// LocalizedClassList
// ============================================================================

#[test]
fn test_localized_class_list() {
    let env = env();
    let warrior: String = env.eval("return LocalizedClassList()['WARRIOR']").unwrap();
    assert_eq!(warrior, "Warrior");
}

/// `name=TOKEN` of every entry of the class table that `call` returns, sorted.
fn class_entries(env: &WowLuaEnv, call: &str) -> String {
    env.eval(&format!(
        "local rows = {{}} for token, name in pairs({call}) do rows[#rows + 1] = name .. '=' .. token end \
         table.sort(rows) return table.concat(rows, ',')"
    ))
    .unwrap()
}

fn expected_class_entries() -> String {
    let mut rows: Vec<String> = classes()
        .iter()
        .map(|(_, name, token)| format!("{name}={token}"))
        .collect();
    rows.sort();
    rows.join(",")
}

#[test]
fn test_localized_class_list_all_entries() {
    assert_eq!(
        class_entries(&env(), "LocalizedClassList()"),
        expected_class_entries()
    );
}

#[cfg(not(modern_retail_api))]
#[test]
fn fill_localized_class_list_adds_the_classes_of_the_client() {
    let env = env();
    for call in [
        "FillLocalizedClassList({}, false)",
        "FillLocalizedClassList({}, true)",
        "FillLocalizedClassList({})",
    ] {
        assert_eq!(
            class_entries(&env, call),
            expected_class_entries(),
            "{call}"
        );
    }
    env.exec(
        "local names = {OTHER = 'kept'} \
         assert(FillLocalizedClassList(names) == names and names.OTHER == 'kept') \
         assert(not pcall(FillLocalizedClassList))",
    )
    .unwrap();
}

// ============================================================================
// UnitName
// ============================================================================

#[test]
fn test_unit_name_player() {
    let env = env();
    let matches: bool = env
        .eval("local n = UnitName('player'); return n == UnitName('player')")
        .unwrap();
    assert!(
        matches,
        "UnitName('player') should return a consistent name"
    );
    let name: String = env.eval("return UnitName('player')").unwrap();
    assert!(!name.is_empty(), "Player name should not be empty");
}

#[test]
fn test_unit_pvp_name_player_matches_unit_name() {
    let env = env();
    let pvp_name: String = env.eval("return UnitPVPName('player')").unwrap();
    let name: String = env.eval("return UnitName('player')").unwrap();
    assert_eq!(pvp_name, name);
}

#[test]
fn unit_name_without_a_unit_is_a_usage_error() {
    env()
        .exec(
            r#"
            local ok, message = pcall(UnitName)
            assert(not ok and message:find("(Usage: local unitName, unitServer = UnitName(unit))", 1, true), message)
            "#,
        )
        .unwrap();
}

#[test]
fn test_unit_name_no_target() {
    env()
        .exec(
            r##"
            for _, unit in ipairs({ "target", "completeandutternonsense" }) do
                local name, server = UnitName(unit)
                assert(name == nil and server == nil and select("#", UnitName(unit)) == 2, unit)
            end
            "##,
        )
        .unwrap();
}

#[test]
fn test_unit_name_realm_is_nil() {
    let env = env();
    let is_nil: bool = env
        .eval("local n, r = UnitName('player'); return r == nil")
        .unwrap();
    assert!(is_nil);
}

// ============================================================================
// UnitNameUnmodified
// ============================================================================

#[test]
fn test_unit_name_unmodified_player() {
    let env = env();
    let same: bool = env
        .eval("return UnitNameUnmodified('player') == UnitName('player')")
        .unwrap();
    assert!(same, "UnitNameUnmodified should match UnitName for player");
}

#[test]
fn test_unit_name_unmodified_no_target() {
    env()
        .exec(
            r##"
            for _, unit in ipairs({ "target", "completeandutternonsense" }) do
                local name, server = UnitNameUnmodified(unit)
                assert(name == nil and server == nil and select("#", UnitNameUnmodified(unit)) == 2, unit)
            end
            "##,
        )
        .unwrap();
}

// ============================================================================
// UnitFullName
// ============================================================================

#[test]
fn test_unit_full_name_player() {
    let env = env();
    let (name, realm): (String, String) = env.eval("return UnitFullName('player')").unwrap();
    let player_name: String = env.eval("return UnitName('player')").unwrap();
    assert_eq!(name, player_name);
    let expected_realm = if cfg!(feature = "client-wowforever") {
        ""
    } else {
        "SimRealm"
    };
    assert_eq!(realm, expected_realm);
}

/// INFERRED for each client from the native functions of Retail and Mists (clean room answer 532).
#[test]
fn identity_queries_of_a_unit_that_does_not_exist() {
    env()
        .exec(
            r#"
            local function check(name, count, expected)
                local query = _G[name]
                for _, unit in ipairs({'target', 'focus', 'party1', 'pet', 'none', 'foo', ''}) do
                    assert(not UnitExists(unit), unit)
                    local label = name .. ' ' .. unit
                    assert(select('#', query(unit)) == count, label .. ' count')
                    assert(query(unit) == expected, label .. ' ' .. tostring((query(unit))))
                    assert(select(2, query(unit)) == nil, label .. ' second result')
                end
            end
            check('UnitName', 2, nil)
            check('UnitNameUnmodified', 2, nil)
            check('UnitFullName', 2, nil)
            check('UnitPVPName', 1, '')
            check('UnitClass', 0, nil)
            check('UnitClassBase', 0, nil)
            check('UnitRace', 0, nil)
            check('UnitSex', 1, nil)
            check('UnitLevel', 1, 0)
            "#,
        )
        .expect("queries without a unit");
}

// ============================================================================
// UnitGUID
// ============================================================================

#[test]
fn test_unit_guid_player() {
    let env = env();
    let guid: String = env.eval("return UnitGUID('player')").unwrap();
    assert_eq!(guid, "Player-1-00000001");
}

#[test]
fn test_unit_guid_missing_target_and_focus_by_default() {
    let env = env();
    let (target, focus): (Option<String>, Option<String>) = env
        .eval("return UnitGUID('target'), UnitGUID('focus')")
        .unwrap();
    assert_eq!(target, None);
    assert_eq!(focus, None);
}

#[test]
fn test_unit_guid_target_and_focus_clear_after_valid_assignment() {
    let env = env();
    env.eval::<()>(
        "A_Admin.SetTarget('Hogger', 11, 1, true); A_Admin.SetFocus('Thrall', 70, 7, false)",
    )
    .unwrap();
    let (target, focus): (Option<String>, Option<String>) = env
        .eval("return UnitGUID('target'), UnitGUID('focus')")
        .unwrap();
    assert!(
        target
            .as_deref()
            .is_some_and(|guid| guid.starts_with("Creature-"))
    );
    assert!(
        focus
            .as_deref()
            .is_some_and(|guid| guid.starts_with("Player-"))
    );
    env.eval::<()>("A_Admin.ClearTarget(); A_Admin.ClearFocus()")
        .unwrap();
    let (target, focus): (Option<String>, Option<String>) = env
        .eval("return UnitGUID('target'), UnitGUID('focus')")
        .unwrap();
    assert_eq!(target, None);
    assert_eq!(focus, None);
}

#[test]
fn test_unit_guid_unknown_tokens_do_not_show_frame() {
    let env = env();
    let (arena_guid, invalid_guid, arena_shown, invalid_shown, player_shown): (
        Option<String>, Option<String>, bool, bool, bool,
    ) = env
        .eval(
            r#"
            local frame = CreateFrame('Frame')
            frame:SetShown(UnitGUID('arena1'))
            local arenaShown = frame:IsShown()
            frame:SetShown(UnitGUID('not-a-unit'))
            local invalidShown = frame:IsShown()
            frame:SetShown(UnitGUID('player'))
            return UnitGUID('arena1'), UnitGUID('not-a-unit'), arenaShown, invalidShown, frame:IsShown()
            "#,
        )
        .unwrap();
    assert_eq!(arena_guid, None);
    assert_eq!(invalid_guid, None);
    assert!(!arena_shown);
    assert!(!invalid_shown);
    assert!(player_shown);
}

#[test]
fn test_unit_guid_party_member() {
    let env = env();
    let guid: String = env
        .eval(
            r#"
            A_Admin.SetPartySize(1)
            return UnitGUID('party1')
            "#,
        )
        .unwrap();
    assert_eq!(guid, "Player-0000-00000002");
}

#[test]
fn test_unit_guid_party_member_disappears_after_roster_shrink() {
    let env = env();
    env.eval::<()>("A_Admin.SetPartySize(2)").unwrap();
    let (party1, party2): (Option<String>, Option<String>) = env
        .eval("return UnitGUID('party1'), UnitGUID('party2')")
        .unwrap();
    assert_eq!(party1.as_deref(), Some("Player-0000-00000002"));
    assert_eq!(party2.as_deref(), Some("Player-0000-00000003"));
    env.eval::<()>("A_Admin.SetPartySize(1)").unwrap();
    let (party1_after, party2_after): (Option<String>, Option<String>) = env
        .eval("return UnitGUID('party1'), UnitGUID('party2')")
        .unwrap();
    assert_eq!(party1_after, party1);
    assert_eq!(party2_after, None);
}

#[test]
fn test_unit_creature_id_target_from_guid() {
    let env = env();
    env.eval::<()>("A_Admin.SetTarget('Hogger', 11, 1, true)")
        .unwrap();

    let creature_id: i32 = env.eval("return UnitCreatureID('target')").unwrap();
    let player_creature_id: Option<i32> = env.eval("return UnitCreatureID('player')").unwrap();
    assert_eq!(creature_id, 0);
    assert_eq!(player_creature_id, None);
}

// ============================================================================
// UnitLevel / UnitEffectiveLevel
// ============================================================================

/// Forever, Era and Anniversary end at level 60, below the usual seeded level.
const SEEDED_PLAYER_LEVEL: i32 = if cfg!(any(
    feature = "client-wowforever",
    feature = "client-era",
    feature = "client-anniversary"
)) {
    60
} else {
    70
};

#[test]
fn test_unit_level() {
    let env = env();
    let level: i32 = env.eval("return UnitLevel('player')").unwrap();
    assert_eq!(level, SEEDED_PLAYER_LEVEL);
}

#[test]
fn test_unit_effective_level() {
    let env = env();
    let level: i32 = env.eval("return UnitEffectiveLevel('player')").unwrap();
    assert_eq!(level, SEEDED_PLAYER_LEVEL);
}

// ============================================================================
// UnitExists
// ============================================================================

#[test]
fn test_unit_exists_player() {
    let env = env();
    let exists: bool = env.eval("return UnitExists('player')").unwrap();
    assert!(exists);
}

#[test]
fn test_unit_exists_no_target() {
    let env = env();
    let exists: bool = env.eval("return UnitExists('target')").unwrap();
    assert!(!exists, "No target should exist by default");
}

#[test]
fn test_unit_exists_target_after_targeting() {
    let env = env();
    env.eval::<()>("TargetUnit('player')").unwrap();
    let exists: bool = env.eval("return UnitExists('target')").unwrap();
    assert!(exists, "Target should exist after TargetUnit");
}

#[test]
fn test_unit_exists_pet_after_summoning() {
    let env = env();
    env.state().borrow_mut().pet.icon = Some("Interface\\Icons\\Ability_Hunter_Pet_Wolf".into());
    let exists: bool = env.eval("return UnitExists('pet')").unwrap();
    assert!(exists);
}

#[test]
fn test_unit_exists_party_member() {
    let env = env();
    let exists: bool = env
        .eval(
            r#"
            A_Admin.SetPartySize(4)
            return UnitExists('party1')
            "#,
        )
        .unwrap();
    assert!(
        exists,
        "party1 should exist after the admin group roster is activated"
    );
}

#[test]
fn test_unit_exists_unknown() {
    let env = env();
    let exists: bool = env.eval("return UnitExists('nobody')").unwrap();
    assert!(!exists);
}

// ============================================================================
// UnitFactionGroup
// ============================================================================

#[test]
fn test_unit_faction_group_player() {
    let env = env();
    let (english, localized): (String, String) =
        env.eval("return UnitFactionGroup('player')").unwrap();
    assert_eq!(english, "Alliance");
    assert_eq!(localized, "Alliance");
}

// ============================================================================
// Unit state functions
// ============================================================================

#[test]
fn test_unit_is_dead_or_ghost() {
    let env = env();
    let val: bool = env.eval("return UnitIsDeadOrGhost('player')").unwrap();
    assert!(!val);
}

#[test]
fn test_unit_is_dead() {
    let env = env();
    let val: bool = env.eval("return UnitIsDead('player')").unwrap();
    assert!(!val);
}

#[test]
fn test_unit_is_ghost() {
    let env = env();
    let val: bool = env.eval("return UnitIsGhost('player')").unwrap();
    assert!(!val);
}

#[test]
fn test_unit_is_afk() {
    let env = env();
    let val: bool = env.eval("return UnitIsAFK('player')").unwrap();
    assert!(!val);
}

#[test]
fn test_unit_is_dnd() {
    let env = env();
    let val: bool = env.eval("return UnitIsDND('player')").unwrap();
    assert!(!val);
}

#[test]
fn test_unit_is_connected() {
    let env = env();
    let val: bool = env.eval("return UnitIsConnected('player')").unwrap();
    assert!(val);
}

#[test]
fn test_unit_is_player_true() {
    let env = env();
    let val: bool = env.eval("return UnitIsPlayer('player')").unwrap();
    assert!(val);
}

#[test]
fn test_unit_is_player_false() {
    let env = env();
    let val: bool = env.eval("return UnitIsPlayer('target')").unwrap();
    assert!(!val);
}

#[test]
fn test_unit_player_controlled() {
    let env = env();
    let player: bool = env.eval("return UnitPlayerControlled('player')").unwrap();
    let pet: bool = env.eval("return UnitPlayerControlled('pet')").unwrap();
    let target: bool = env.eval("return UnitPlayerControlled('target')").unwrap();
    assert!(player);
    assert!(pet);
    assert!(!target);
}

#[test]
fn test_unit_is_tap_denied() {
    let env = env();
    let val: bool = env.eval("return UnitIsTapDenied('target')").unwrap();
    assert!(!val);
}

#[test]
fn test_unit_is_enemy() {
    let env = env();
    let val: bool = env.eval("return UnitIsEnemy('player', 'target')").unwrap();
    assert!(!val);
}

#[test]
fn test_unit_is_friend() {
    let env = env();
    env.exec("TargetUnit('player')").unwrap();
    let val: bool = env.eval("return UnitIsFriend('player', 'target')").unwrap();
    assert!(val);
}

#[test]
fn test_unit_can_attack() {
    let env = env();
    let val: bool = env
        .eval("return UnitCanAttack('player', 'target')")
        .unwrap();
    assert!(!val);
}

#[test]
fn test_unit_can_assist() {
    let env = env();
    env.exec("TargetUnit('player')").unwrap();
    let val: bool = env
        .eval("return UnitCanAssist('player', 'target')")
        .unwrap();
    assert!(val);
}

#[test]
fn test_unit_is_unit_same() {
    let env = env();
    let val: bool = env.eval("return UnitIsUnit('player', 'player')").unwrap();
    assert!(val);
}

#[test]
fn test_unit_is_unit_different() {
    let env = env();
    let val: bool = env.eval("return UnitIsUnit('player', 'target')").unwrap();
    assert!(!val);
}

#[test]
fn test_unit_is_unit_target_and_focus_alias_player_symmetrically() {
    let env = env();
    env.eval::<()>("TargetUnit('player'); FocusUnit('target')")
        .unwrap();
    let (player_guid, target_guid, focus_guid): (String, String, String) = env
        .eval("return UnitGUID('player'), UnitGUID('target'), UnitGUID('focus')")
        .unwrap();
    assert_eq!(target_guid, player_guid);
    assert_eq!(focus_guid, player_guid);
    for (lhs, rhs) in [
        ("player", "target"),
        ("target", "player"),
        ("player", "focus"),
        ("focus", "player"),
        ("target", "focus"),
        ("focus", "target"),
    ] {
        let same: bool = env
            .eval(&format!("return UnitIsUnit('{lhs}', '{rhs}')"))
            .unwrap();
        assert!(same, "{lhs} and {rhs} share modeled identity");
    }
}

#[test]
fn test_unit_is_unit_retarget_and_clear_change_alias_identity() {
    let env = env();
    env.eval::<()>("TargetUnit('player'); FocusUnit('target')")
        .unwrap();
    env.eval::<()>("A_Admin.SetTarget('Hogger', 11, 1, true)")
        .unwrap();
    let (target_guid, focus_guid, same, target_is_player, focus_is_player): (
        String,
        String,
        bool,
        bool,
        bool,
    ) = env
        .eval("return UnitGUID('target'), UnitGUID('focus'), UnitIsUnit('target', 'focus'), UnitIsUnit('target', 'player'), UnitIsUnit('focus', 'player')")
        .unwrap();
    assert_ne!(target_guid, focus_guid);
    assert!(!same);
    assert!(!target_is_player);
    assert!(focus_is_player);

    env.eval::<()>("A_Admin.ClearTarget(); A_Admin.ClearFocus()")
        .unwrap();
    let (target_guid, focus_guid, target_same, focus_same): (
        Option<String>,
        Option<String>,
        bool,
        bool,
    ) = env
        .eval("return UnitGUID('target'), UnitGUID('focus'), UnitIsUnit('target', 'player'), UnitIsUnit('focus', 'player')")
        .unwrap();
    assert_eq!(target_guid, None);
    assert_eq!(focus_guid, None);
    assert!(!target_same);
    assert!(!focus_same);
}

#[test]
fn test_unit_is_unit_party_alias_disappears_after_roster_shrink() {
    let env = env();
    env.eval::<()>("A_Admin.SetPartySize(2); TargetUnit('party2'); FocusUnit('target')")
        .unwrap();
    let (party_guid, target_guid, focus_guid): (String, String, String) = env
        .eval("return UnitGUID('party2'), UnitGUID('target'), UnitGUID('focus')")
        .unwrap();
    assert_eq!(party_guid, target_guid);
    assert_eq!(party_guid, focus_guid);
    let (target_same, focus_same): (bool, bool) = env
        .eval("return UnitIsUnit('party2', 'target'), UnitIsUnit('focus', 'party2')")
        .unwrap();
    assert!(target_same);
    assert!(focus_same);

    env.eval::<()>("A_Admin.SetPartySize(1)").unwrap();
    let (party_guid, target_guid, focus_guid, target_same, focus_same): (
        Option<String>,
        String,
        String,
        bool,
        bool,
    ) = env
        .eval("return UnitGUID('party2'), UnitGUID('target'), UnitGUID('focus'), UnitIsUnit('party2', 'target'), UnitIsUnit('focus', 'party2')")
        .unwrap();
    assert_eq!(party_guid, None);
    assert_eq!(target_guid, focus_guid);
    assert!(!target_same);
    assert!(!focus_same);
}

#[test]
fn test_unit_is_unit_absent_tokens_never_compare_equal() {
    let env = env();
    for expression in [
        "UnitIsUnit('target', 'target')",
        "UnitIsUnit('focus', 'focus')",
        "UnitIsUnit('target', 'focus')",
        "UnitIsUnit('party1', 'party1')",
        "UnitIsUnit(nil, nil)",
        "UnitIsUnit(nil, 'player')",
        "UnitIsUnit('player', nil)",
    ] {
        let same: bool = env.eval(&format!("return {expression}")).unwrap();
        assert!(!same, "{expression} has no pair of existing identities");
    }
    let unknown: Option<bool> = env.eval("return UnitIsUnit('unknown', 'unknown')").unwrap();
    #[cfg(modern_retail_api)]
    assert_eq!(
        unknown, None,
        "the modern clients deny non-comparable tokens"
    );
    #[cfg(not(modern_retail_api))]
    assert_eq!(
        unknown,
        Some(false),
        "older profiles retain boolean semantics"
    );
}

#[test]
fn test_unit_is_visible() {
    let env = env();
    let val: bool = env.eval("return UnitIsVisible('player')").unwrap();
    assert!(val);
}

#[test]
fn test_unit_in_range() {
    let env = env();
    let (in_range, checked): (bool, bool) = env.eval("return UnitInRange('player')").unwrap();
    assert!(in_range);
    assert!(checked);
}

// ============================================================================
// Group/party functions
// ============================================================================

#[test]
fn test_unit_in_party() {
    let env = env();
    let val: bool = env.eval("return UnitInParty('player')").unwrap();
    assert!(!val);
}

#[test]
fn test_unit_in_raid() {
    let env = env();
    let absent: bool = env.eval("return UnitInRaid('player') == nil").unwrap();
    assert!(absent);
}

#[test]
fn test_unit_is_group_leader() {
    let env = env();
    let val: bool = env.eval("return UnitIsGroupLeader('player')").unwrap();
    assert!(!val);
}

#[test]
fn test_unit_is_group_assistant() {
    let env = env();
    let val: bool = env.eval("return UnitIsGroupAssistant('player')").unwrap();
    assert!(!val);
}

// ============================================================================
// Health/Power functions
// ============================================================================

/// The start character: a paladin at level 70, or 60 on the clients with the original world. The mana
/// is the base mana of the client, the health a scenario value.
const START_HEALTH: i32 = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
    100_000
} else if cfg!(any(feature = "client-wrath", feature = "client-mists")) {
    9_000
} else {
    3_500
};
const START_MANA: i32 = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
    30_000
} else if cfg!(feature = "client-mists") {
    1_760
} else if cfg!(feature = "client-wrath") {
    2_953
} else {
    1_512
};

/// A level change sends the events of both pools.
#[test]
fn a_new_level_changes_the_health_and_the_mana_of_the_player() {
    env()
        .exec(
            r#"
            local seen = {}
            local listener = CreateFrame("Frame")
            for _, event in ipairs({"UNIT_HEALTH", "UNIT_MAXHEALTH", "UNIT_MAXPOWER", "UNIT_POWER_UPDATE"}) do
                listener:RegisterEvent(event)
            end
            listener:SetScript("OnEvent", function(_, event, unit)
                if unit == "player" then seen[event] = (seen[event] or 0) + 1 end
            end)
            local mana = UnitPowerMax("player")
            A_Admin.SetPlayerLevel(20)
            assert(UnitPowerMax("player") < mana and UnitPower("player") == UnitPowerMax("player"))
            assert(UnitHealth("player") == UnitHealthMax("player"))
            assert(seen.UNIT_MAXPOWER == 1 and seen.UNIT_POWER_UPDATE == 1)
            A_Admin.SetPlayerLevel(20)
            assert(seen.UNIT_MAXPOWER == 1, "the same level sends nothing")
            "#,
        )
        .unwrap();
}

#[test]
fn test_unit_health() {
    let env = env();
    let hp: i32 = env.eval("return UnitHealth('player')").unwrap();
    assert_eq!(hp, START_HEALTH);
}

#[test]
fn test_unit_health_max() {
    let env = env();
    let hp: i32 = env.eval("return UnitHealthMax('player')").unwrap();
    assert_eq!(hp, START_HEALTH);
}

#[test]
fn test_unit_power() {
    let env = env();
    let power: i32 = env.eval("return UnitPower('player')").unwrap();
    assert_eq!(power, START_MANA);
}

#[test]
fn test_unit_power_with_type() {
    let env = env();
    let power: i32 = env.eval("return UnitPower('player', 0)").unwrap();
    assert_eq!(power, START_MANA);
}

#[test]
fn test_unit_power_max() {
    let env = env();
    let power: i32 = env.eval("return UnitPowerMax('player')").unwrap();
    assert_eq!(power, START_MANA);
}

#[test]
fn test_unit_power_type() {
    let env = env();
    let (power_type, token): (i32, String) = env.eval("return UnitPowerType('player')").unwrap();
    assert_eq!(power_type, 0);
    assert_eq!(token, "MANA");
}

#[test]
fn test_unit_get_incoming_heals() {
    let env = env();
    let val: i32 = env.eval("return UnitGetIncomingHeals('player')").unwrap();
    assert_eq!(val, 0);
}

#[test]
fn test_unit_get_total_absorbs() {
    let env = env();
    let val: i32 = env.eval("return UnitGetTotalAbsorbs('player')").unwrap();
    assert_eq!(val, 0);
}

#[test]
fn test_unit_get_total_heal_absorbs() {
    let env = env();
    let val: i32 = env
        .eval("return UnitGetTotalHealAbsorbs('player')")
        .unwrap();
    assert_eq!(val, 0);
}

// ============================================================================
// Threat functions
// ============================================================================

#[test]
fn test_unit_threat_situation() {
    let env = env();
    let is_nil: bool = env
        .eval("return UnitThreatSituation('player', 'target') == nil")
        .unwrap();
    assert!(is_nil);
}

/// Both pinned UnitDocumentation.lua entries declare `MayReturnNothing = true`
/// (Retail :1058, Forever :1086); the threat model publishes only supplied
/// entries. Other profiles keep the temporary inert default.
#[test]
fn test_unit_detailed_threat_situation() {
    let modeled = cfg!(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever"
    ));
    let supply = if modeled {
        "A_Admin.SetUnitThreatSituation('player', 'target', 0, 0, 0, 0, false, 0)"
    } else {
        ""
    };
    let (unsupplied_count, is_tanking, status): (i32, bool, i32) = env()
        .eval(&format!(
            "local count = select('#', UnitDetailedThreatSituation('player', 'target'))\n\
             {supply}\n\
             local a, b = UnitDetailedThreatSituation('player', 'target')\n\
             return count, a, b"
        ))
        .unwrap();
    assert_eq!(unsupplied_count, if modeled { 0 } else { 5 });
    assert!(!is_tanking);
    assert_eq!(status, 0);
}

// ============================================================================
// Classification functions
// ============================================================================

#[test]
fn test_unit_classification() {
    let env = env();
    let val: String = env.eval("return UnitClassification('target')").unwrap();
    assert_eq!(val, "normal");
}

#[test]
fn test_unit_creature_type() {
    let env = env();
    env.exec(
        r#"
        assert(UnitCreatureType("pet") == nil and UnitCreatureType("target") == nil)
        local pet = { icon = "icon", name = "Fang", level = 10, healthMax = 100 }
        A_Admin.SetPet(pet)
        assert(UnitCreatureType("pet") == nil)
        pet.creatureTypeID = 1
        A_Admin.SetPet(pet)
        assert(UnitCreatureType("pet") == "Beast" and UnitCreatureType("player") == "Humanoid")
        pet.creatureTypeID = 99
        assert(not pcall(A_Admin.SetPet, pet))
        "#,
    )
    .unwrap();
}

#[test]
fn test_unit_creature_family() {
    let env = env();
    let is_nil: bool = env
        .eval("return UnitCreatureFamily('target') == nil")
        .unwrap();
    assert!(is_nil);
}

// ============================================================================
// Casting functions
// ============================================================================

#[test]
fn test_unit_casting_info() {
    let env = env();
    let is_nil: bool = env.eval("return UnitCastingInfo('player') == nil").unwrap();
    assert!(is_nil);
}

#[test]
fn test_unit_channel_info() {
    let env = env();
    let is_nil: bool = env.eval("return UnitChannelInfo('player') == nil").unwrap();
    assert!(is_nil);
}

// ============================================================================
// GetWeaponEnchantInfo (Wrath: tests/wrath_weapon_enchants.rs)
// ============================================================================

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_get_weapon_enchant_info() {
    let env = env();
    let (has_mh, mh_exp, mh_charges, mh_id): (bool, i32, i32, i32) = env
        .eval("local a, b, c, d = GetWeaponEnchantInfo(); return a, b, c, d")
        .unwrap();
    assert!(!has_mh);
    assert_eq!(mh_exp, 0);
    assert_eq!(mh_charges, 0);
    assert_eq!(mh_id, 0);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_get_weapon_enchant_info_offhand() {
    let env = env();
    let (has_oh, oh_exp, oh_charges, oh_id): (bool, i32, i32, i32) = env
        .eval(
            r#"
            local a, b, c, d, e, f, g, h = GetWeaponEnchantInfo()
            return e, f, g, h
            "#,
        )
        .unwrap();
    assert!(!has_oh);
    assert_eq!(oh_exp, 0);
    assert_eq!(oh_charges, 0);
    assert_eq!(oh_id, 0);
}

// ============================================================================
// UnitBattlePetSpeciesID
// ============================================================================

#[cfg(all(modern_retail_api, not(feature = "client-wowforever")))]
#[test]
fn battle_pet_species_comes_from_the_summoned_pet_and_from_the_creature() {
    let env = env();
    env.exec(
        r#"
        assert(UnitBattlePetSpeciesID('player') == nil)
        assert(UnitBattlePetSpeciesID('pet') == nil)
        local pet = C_PetJournal.GetOwnedPetIDs()[1]
        C_PetJournal.SummonPetByGUID(pet)
        assert(UnitBattlePetSpeciesID('pet') == (C_PetJournal.GetPetInfoByPetID(pet)))
        "#,
    )
    .unwrap();
    env.exec("A_Admin.SetTarget('Critter', 1, 1, true)")
        .unwrap();
    // `BattlePetSpecies` 1387 has the creature 77221; 448 is no pet.
    for (creature, species) in [(77_221, Some(1387)), (448, None)] {
        {
            let mut sim = env.state().borrow_mut();
            let target = sim
                .current_target
                .as_mut()
                .expect("the target of the line above");
            target.guid = format!("Creature-0-1-2-3-{creature}-000001");
        }
        let found: Option<i32> = env.eval("return UnitBattlePetSpeciesID('target')").unwrap();
        assert_eq!(found, species, "creature {creature}");
    }
}
