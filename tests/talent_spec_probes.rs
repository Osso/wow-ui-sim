//! Integration tests for legacy talent/skill probe and spell-tab globals.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

// ── Talent tab / talent info ──────────────────────────────────────────────────

#[test]
#[cfg(not(modern_retail_api))]
fn get_num_talent_tabs_counts_the_classic_talent_trees() {
    let env = env();
    let n: i32 = env.eval("return GetNumTalentTabs()").unwrap();
    // The Paladin has three talent trees on the clients with talent trees.
    let expected = if cfg!(any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    )) {
        3
    } else {
        0
    };
    assert_eq!(n, expected);
}

/// Wrath FrameXML/TalentFrameBase.lua:163 reads the talent rows by tab and index.
#[cfg(feature = "client-wrath")]
#[test]
fn wrath_talent_info_returns_the_first_holy_talent() {
    env()
        .exec(
            r#"
            local name, _, tier, column, rank, maxRank = GetTalentInfo(1, 1)
            assert(name == "Spiritual Focus", tostring(name))
            assert(tier == 1 and column == 2 and rank == 0 and maxRank == 5)
            "#,
        )
        .unwrap();
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wrath")))]
#[test]
#[cfg(not(modern_retail_api))]
fn get_talent_info_returns_nil() {
    let env = env();
    let v: Option<String> = env.eval("return GetTalentInfo(1, 1)").unwrap();
    assert_eq!(v, None);
}

#[cfg(feature = "retail-12-1-5")]
fn load_original_specialization_addon(env: &WowLuaEnv) {
    let ui = wow_ui_sim::client_profile::blizzard_ui_addons_dir_under(std::path::Path::new(env!(
        "WOW_UI_SIM_TEST_SOURCE_ROOT"
    )));
    let toc = wow_ui_sim::loader::discover_blizzard_addons_for_screen(
        &ui,
        wow_ui_sim::screen::ScreenKind::Game,
    )
    .into_iter()
    .find(|(name, _)| name == "Blizzard_DeprecatedSpecialization")
    .map(|(_, path)| path)
    .expect("selected Game screen specialization addon");
    wow_ui_sim::loader::load_addon(&env.loader_env(), &toc)
        .expect("selected specialization addon should load");
}

// Forever does not load the stock alias of Retail and PTR.
#[cfg(not(feature = "client-wowforever"))]
#[test]
fn specialization_talent_info_uses_distinct_queries() {
    let env = env();
    #[cfg(feature = "retail-12-1-5")]
    load_original_specialization_addon(&env);

    let results: (Option<String>, Option<String>) = env
        .eval("return GetTalentInfo(1, 1, 1, false, nil), GetTalentInfo(2, 3, 1, false, nil)")
        .expect("talent owner should accept both distinct query shapes");
    assert_eq!(results, (None, None));
}

#[cfg(modern_retail_api)]
#[test]
fn get_talent_info_by_specialization_returns_nil() {
    let env = env();
    let v: Option<String> = env
        .eval("return GetTalentInfoBySpecialization(1, 1, 1)")
        .unwrap();
    assert_eq!(v, None);
}

// ── Spellbook tabs ────────────────────────────────────────────────────────────

#[test]
fn get_num_spell_book_skill_lines_returns_seeded_lines() {
    let env = env();
    let n: i32 = env
        .eval("return C_SpellBook.GetNumSpellBookSkillLines()")
        .unwrap();
    // Era, Wrath and Forever: General, the three class tabs and two professions,
    // without the class tab of the clients with specializations.
    let expected = if cfg!(any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    )) {
        6
    } else {
        7
    };
    assert_eq!(n, expected);
}

/// Name, offset and size of line 2, then the line of Retribution and its specialization.
/// Retail and PTR have the authored paladin book. The other books are the class
/// tables of `data/spellbook/` for the seeded human paladin: level 60 (Era,
/// Anniversary, Forever) or 70 (Wrath, Mists). Era, Forever and Wrath tabs have no
/// specialization ID. The Mists class line has 28 known spells and the 5 spells above
/// level 70, which the client lists as FUTURESPELL (answer 193).
fn seeded_paladin_lines() -> (&'static str, i32, i32, i32, Option<i32>) {
    if cfg!(feature = "client-wrath") {
        ("Holy", 10, 60, 4, None)
    } else if cfg!(any(feature = "client-era", feature = "client-anniversary")) {
        ("Holy", 9, 75, 4, None)
    } else if cfg!(feature = "client-wowforever") {
        ("Holy", 8, 71, 4, None)
    } else if cfg!(feature = "client-mists") {
        ("Paladin", 7, 33, 5, Some(70))
    } else {
        ("Paladin", 3, 25, 5, Some(70))
    }
}

#[test]
fn get_spell_book_skill_line_info_returns_class_and_spec_data() {
    let env = env();
    let (second_name, second_offset, second_size, retribution_line, retribution_spec) =
        seeded_paladin_lines();
    let (name, offset, num_spells, spec_name, spec_id): (String, i32, i32, String, Option<i32>) =
        env.eval(&format!(
            r#"
            local second = C_SpellBook.GetSpellBookSkillLineInfo(2)
            local spec = C_SpellBook.GetSpellBookSkillLineInfo({retribution_line})
            return second.name, second.itemIndexOffset, second.numSpellBookItems,
                spec.name, spec.specID
        "#
        ))
        .unwrap();
    assert_eq!(name, second_name);
    assert_eq!(offset, second_offset);
    assert_eq!(num_spells, second_size);
    assert_eq!(spec_name, "Retribution");
    assert_eq!(spec_id, retribution_spec);
}

#[test]
fn get_spell_book_skill_line_info_nil_for_out_of_range_index() {
    let env = env();
    let v: Option<String> = env
        .eval("return C_SpellBook.GetSpellBookSkillLineInfo(9999)")
        .unwrap();
    assert_eq!(v, None);
}

#[test]
fn get_specialization_info_for_class_id_stops_after_class_specs() {
    let env = env();
    let (first_spec_id, fourth_spec_id): (i32, Option<i32>) = env
        .eval("return GetSpecializationInfoForClassID(2, 1), GetSpecializationInfoForClassID(2, 4)")
        .unwrap();

    assert_eq!(
        first_spec_id,
        if cfg!(feature = "client-wowforever") {
            1486
        } else {
            65
        }
    );
    assert_eq!(fourth_spec_id, None);
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn specialization_class_id_selects_class_without_mutating_player() {
    let env = env();
    env.state().borrow_mut().player.class_index = 2;
    env.state().borrow_mut().player.active_spec_index = 3;
    env.exec(
        r#"
        local function check(classID, expectedID, expectedName)
            local function query()
                return C_SpecializationInfo.GetSpecializationInfo(1, false, false, nil, nil, nil, classID)
            end
            assert(select('#', query()) == 10)
            local id, name, description, icon, role, stat, points, background, preview, unlocked = query()
            assert(id == expectedID and name == expectedName)
            assert(type(description) == 'string' and type(icon) == 'number')
            assert(type(role) == 'string' and type(stat) == 'number')
            assert(points == 0 and background == nil and preview == 0 and unlocked == true)
        end
        check(8, 62, 'Arcane')
        check(2, 65, 'Holy')
        check(8, 62, 'Arcane')
        assert(C_SpecializationInfo.GetSpecializationInfo(1) == 65)
        assert(C_SpecializationInfo.GetSpecializationInfo(1, false, false, nil, nil, nil, nil) == 65)
        for _, index in ipairs({ 0, 99 }) do
            assert(select('#', C_SpecializationInfo.GetSpecializationInfo(index)) == 10)
            local id, name, _, _, _, stat, points, _, preview, unlocked = C_SpecializationInfo.GetSpecializationInfo(index)
            assert(id == 0 and name == nil and stat == nil)
            assert(points == 0 and preview == 0 and unlocked == true)
        end
        assert(C_SpecializationInfo.GetSpecialization() == 3)
        "#,
    )
    .unwrap();
    let state = env.state().borrow();
    assert_eq!(state.player.class_index, 2);
    assert_eq!(state.player.active_spec_index, 3);
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn specialization_class_id_invalid_explicit_selection_returns_default_tuple() {
    let env = env();
    env.exec(
        r#"
        local function check(index, classID)
            local function query()
                return C_SpecializationInfo.GetSpecializationInfo(index, false, false, nil, nil, nil, classID)
            end
            assert(select('#', query()) == 10)
            local id, name, description, icon, role, stat, points, background, preview, unlocked = query()
            assert(id == 0 and name == nil and description == nil and icon == nil)
            assert(role == nil and stat == nil and points == 0)
            assert(background == nil and preview == 0 and unlocked == true)
        end
        check(1, 999)
        check(1, 0)
        check(1, -1)
        check(1, 8.5)
        check(0, 8)
        check(-1, 8)
        check(4, 8)
        check(1.5, 8)
        "#,
    )
    .unwrap();
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn specialization_class_id_cooldown_viewer_uses_cross_class_tag() {
    let env = env();
    env.state().borrow_mut().player.class_index = 2;
    let addons = wow_ui_sim::client_profile::blizzard_ui_addons_dir_under(std::path::Path::new(
        env!("WOW_UI_SIM_TEST_SOURCE_ROOT"),
    ));
    for file in [
        "CooldownViewerSettingsConstants.lua",
        "CooldownViewerUtil.lua",
    ] {
        let source = std::fs::read_to_string(addons.join("Blizzard_CooldownViewer").join(file))
            .expect("cached Blizzard CooldownViewer source");
        env.exec(&source)
            .expect("unmodified CooldownViewer source loads");
    }
    let mage: String = env
        .eval("return CooldownViewerUtil.GetClassAndSpecTagText(81)")
        .unwrap();
    let paladin: String = env
        .eval("return CooldownViewerUtil.GetClassAndSpecTagText(21)")
        .unwrap();
    assert_eq!(mage, "Mage - Arcane");
    assert_eq!(paladin, "Paladin - Holy");
}

#[cfg(not(feature = "retail-12-0-0"))]
#[test]
fn specialization_class_id_preserves_non_retail_player_selection() {
    let env = env();
    env.state().borrow_mut().player.class_index = 2;
    let id: i32 = env
        .eval(
            "return C_SpecializationInfo.GetSpecializationInfo(1, false, false, nil, nil, nil, 8)",
        )
        .unwrap();
    assert_eq!(
        id,
        if cfg!(feature = "client-wowforever") {
            1486
        } else {
            65
        }
    );
}

// ── Arena opponent spec ───────────────────────────────────────────────────────

#[test]
fn get_arena_opponent_spec_zero() {
    let env = env();
    let spec_id: i32 = env.eval("return GetArenaOpponentSpec(1)").unwrap();
    assert_eq!(spec_id, 0);
}

// ── Skill lines (legacy) ──────────────────────────────────────────────────────

/// The value of our temporary defaults, not of a client. Mists gives one selected header for
/// the stock `Classic/SkillFrame.lua:290`, the other clients give none. UNVERIFIED: no evidence
/// was found for the real result of `GetNumSkillLines` or `GetSelectedSkill`.
#[cfg(not(modern_retail_api))]
const DEFAULT_SKILL_LINES: i32 = if cfg!(feature = "client-mists") { 1 } else { 0 };

#[test]
#[cfg(not(modern_retail_api))]
fn get_num_skill_lines_gives_the_default_count() {
    let env = env();
    let n: i32 = env.eval("return GetNumSkillLines()").unwrap();
    assert_eq!(n, DEFAULT_SKILL_LINES);
}

/// The name of the one default header of Mists; UNVERIFIED like `DEFAULT_SKILL_LINES`.
#[test]
#[cfg(not(modern_retail_api))]
fn get_skill_line_info_gives_the_default_line() {
    let env = env();
    let v: Option<String> = env.eval("return GetSkillLineInfo(1)").unwrap();
    assert_eq!(
        v.as_deref(),
        cfg!(feature = "client-mists").then_some("Weapon Skills")
    );
}

#[test]
#[cfg(not(modern_retail_api))]
fn get_selected_skill_gives_the_default_line() {
    let env = env();
    let n: i32 = env.eval("return GetSelectedSkill()").unwrap();
    assert_eq!(n, DEFAULT_SKILL_LINES);
}

#[cfg(modern_retail_api)]
#[test]
fn the_tier_globals_have_no_talent_data() {
    env()
        .exec(
            r##"
            assert(GetNumUnspentTalents() == 0)
            local function row(...)
                return select("#", ...), ...
            end
            local count, available, column, level = row(GetTalentTierInfo(1, 1))
            assert(count == 3 and available == false and column == 0 and level == 0)
            count, available, column, level = row(GetTalentTierInfo("8", 1, false, "player"))
            assert(count == 3 and available == false and column == 0 and level == nil)
            assert(select("#", GetTalentTierInfo(1)) == 0)
            assert(select("#", GetTalentTierInfo(1, 0)) == 0)
            assert(select("#", GetTalentTierInfo(1, nil, true, "target")) == 3)
            local ok, message = pcall(GetTalentTierInfo)
            assert(not ok and message:find("Usage: GetTalentTierInfo(tier)", 1, true), message)
            ok, message = pcall(GetTalentTierInfo, 1, 3)
            assert(not ok and message:find("Invalid specGroupIndex parameter! Usage: GetTalentInfo(tier, column", 1, true), message)
            "##,
        )
        .unwrap();
}
