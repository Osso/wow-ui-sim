//! Integration tests for spell lookup and related C_Spell queries.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn spell_subtext_returns_catalog_text_and_distinguishes_empty_from_unknown() {
    let env = env();
    env.exec(
        r#"
        local getSubtext = assert(rawget(C_Spell, "GetSpellSubtext"))
        assert(getSubtext(395296) == "Black")
        A_Admin.LearnSpell(395296)
        assert(getSubtext("ebon might(Black)") == "Black")
        assert(getSubtext(C_Spell.GetSpellLink(395296)) == "Black")
        assert(getSubtext("Brown Horse") == "")
        assert(select('#', getSubtext(458)) == 1)
        assert(select('#', getSubtext(999999999)) == 0)
        assert(select('#', getSubtext("Ebon Might(Unknown)")) == 0)
        "#,
    )
    .unwrap();
}

/// 395296 is a Retail row with the subtext "Black"; no Classic client has it.
#[cfg(classic_client_api)]
#[test]
fn spell_subtext_does_not_show_a_retail_row_on_classic() {
    let env = env();
    env.exec(
        r#"
        assert(select('#', C_Spell.GetSpellSubtext(395296)) == 0)
        assert(select('#', C_Spell.GetSpellSubtext(999999999)) == 0)
        "#,
    )
    .unwrap();
}

/// A name finds the spells of the player only; an ID or a link is not limited.
#[cfg(feature = "client-wowforever")]
#[test]
fn spell_subtext_by_id_and_link_reads_all_forever_spells() {
    let env = env();
    env.exec(
        r#"
        local getSubtext = assert(rawget(C_Spell, "GetSpellSubtext"))
        assert(getSubtext(467) == "Rank 1")
        assert(getSubtext(C_Spell.GetSpellLink(467)) == "Rank 1")
        assert(select('#', getSubtext(395296)) == 0, "395296 is a spell of Retail")
        assert(select('#', getSubtext(458)) == 1 and getSubtext(458) == "")
        assert(select('#', getSubtext(999999999)) == 0)
        assert(select('#', getSubtext("Thorns(Rank 1)")) == 0)
        "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn spell_subtext_returns_rank_from_forever_spell_data() {
    let env = env();
    env.exec(
        r#"
        local getSubtext = assert(C_Spell.GetSpellSubtext)
        assert(getSubtext(467) == "Rank 1")
        assert(getSubtext(782) == "Rank 2")
        assert(select('#', getSubtext("Thorns")) == 0, "a paladin has no Thorns")
        A_Admin.SetPlayerClass(11)
        A_Admin.SetPlayerLevel(20)
        assert(getSubtext("Thorns(Rank 1)") == "Rank 1")
        assert(getSubtext("Thorns(Rank 2)") == "Rank 2")
        assert(getSubtext("thorns") == "Rank 2", "the highest rank of a level 20 druid")
        assert(select('#', getSubtext("Thorns(Rank 3)")) == 0, "rank 3 needs level 24")
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
fn formatted_player_attack_power_damage(env: &WowLuaEnv, formula: &str) -> String {
    let lua = format!("local ap = UnitAttackPower('player') return {formula}");
    shown_number(env.eval(&lua).unwrap())
}

/// The damage of Avenger's Shield (31935) in the text. Retail and PTR: 2 times the attack power. Wrath: 440 to 536 in the
/// row, and 0.07 of the holy spell power (school 2) and of the attack power, as the text says.
#[cfg(not(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-mists",
    feature = "client-wowforever"
)))]
pub(crate) fn avengers_shield_damage(env: &WowLuaEnv) -> String {
    let number = |lua: &str| env.eval::<f64>(lua).unwrap();
    let attack_power = number("return (UnitAttackPower('player'))");
    if !cfg!(feature = "client-wrath") {
        return shown_number(attack_power * 2.0);
    }
    let bonus = 0.07 * (number("return GetSpellBonusDamage(2)") + attack_power);
    let [low, high] = [440.0, 536.0].map(|limit| shown_number(limit + bonus));
    format!("{low} to {high}")
}

/// VERIFIED (clean room answers 317, 319): a `${...}` is rounded below 1000; from 1000 it is cut and
/// has groups if `breakUpLargeNumbers` is on, as it is by default except on Wrath and Era.
pub(crate) fn shown_number(value: f64) -> String {
    let has_groups = !cfg!(any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    ));
    match value {
        ..1_000.0 => format!("{value:.0}"),
        _ if has_groups => format!("{},{:03}", value as i64 / 1_000, value as i64 % 1_000),
        _ => (value as i64).to_string(),
    }
}

const HAS_RETAIL_SPELLS: bool = cfg!(any(feature = "client-retail", feature = "client-ptr"));

#[test]
fn pinned_mount_and_mining_spells_keep_their_names_icons_and_descriptions() {
    // The text of Forever, Wrath, Era and Anniversary has a second sentence.
    let speed = if cfg!(not(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-mists"
    ))) {
        "  This is a very fast mount."
    } else {
        ""
    };
    let palomino = format!(
        "{{23227, 'Swift Palomino', 132261, 'Summons and dismisses a rideable Swift Palomino.{speed}'}}"
    );
    let mut rows = vec![palomino.as_str()];
    if HAS_RETAIL_SPELLS {
        rows.extend([
            "{171851, 'Garn Nighthowl', 132224, 'Summons and dismisses your Garn Nighthowl.'}",
            "{171850, 'Llothien Prowler', 1338908, 'Summons and dismisses your Llothien Prowler.'}",
            "{2656, 'Mining Journal', 4625105, 'Access info about mining skills, deposits, and specializations. Also manage your mining equipment.'}",
        ]);
    } else {
        rows.push(
            "{2656, 'Smelting', 135811, 'Allows the miner to turn ore into metal bars.  This skill requires a forge.'}",
        );
    }
    env()
        .exec(&format!(
            r#"
        for _, row in ipairs({{{}}}) do
            local info = assert(C_Spell.GetSpellInfo(row[1]), row[2])
            assert(info.spellID == row[1] and info.name == row[2], row[2])
            assert(info.iconID == row[3], row[2] .. ': icon')
            assert(not row[4] or C_Spell.GetSpellDescription(row[1]) == row[4], row[2] .. ': description')
        end
    "#,
            rows.join(",")
        ))
        .unwrap();
}

// ── GetSpellInfo ─────────────────────────────────────────────────────────────

#[test]
fn test_get_spell_info_known_returns_table() {
    let env = env();
    // Spell 116 = Frostbolt
    let name: String = env
        .eval("local info = C_Spell.GetSpellInfo(116); return info.name")
        .unwrap();
    assert_eq!(name, "Frostbolt");
}

#[test]
fn test_get_spell_info_has_required_fields() {
    let env = env();
    let (icon, spell_id, cast_time): (i64, i64, f64) = env
        .eval(
            "local info = C_Spell.GetSpellInfo(116)
             return info.iconID, info.spellID, info.castTime",
        )
        .unwrap();
    assert!(icon > 0, "iconID should be nonzero, got {icon}");
    assert_eq!(spell_id, 116);
    // SpellMisc and SpellCastTimes of the client (data/blizzard/cast_times).
    let expected = if cfg!(feature = "client-mists") {
        2000.0
    } else if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        1750.0
    } else {
        1500.0
    };
    assert_eq!(cast_time, expected);
}

/// 395296 (Ebon Might) came with a Retail expansion; 999999999 is no spell.
#[test]
fn a_spell_that_the_client_does_not_have_gives_no_value() {
    let missing = if HAS_RETAIL_SPELLS {
        "{999999999}"
    } else {
        "{999999999, 395296}"
    };
    // Wrath has no GetSpellSubtext.
    let subtext = if cfg!(feature = "client-wrath") {
        ""
    } else {
        r#""GetSpellSubtext","#
    };
    env()
        .exec(&format!(
            r#"
            for _, id in ipairs({missing}) do
                for _, query in ipairs({{
                    "GetSpellInfo", "GetSpellName", "GetSpellTexture", "GetSpellLink",
                    {subtext} "GetSpellDescription",
                }}) do
                    assert(select('#', C_Spell[query](id)) == 0, query .. " " .. id)
                end
                assert(not C_Spell.DoesSpellExist(id) and not C_Spell.IsSpellDataCached(id))
            end
            "#
        ))
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn test_get_spell_info_ebon_might_self_buff() {
    env()
        .exec(
            r#"
            local info = C_Spell.GetSpellInfo(395296)
            assert(info.name == "Ebon Might" and info.iconID == 5061347)
            "#,
        )
        .unwrap();
}

/// The global `GetSpellInfo` and `GetSpellLink`: VERIFIED for Mists, INFERRED for the others
/// (clean-room answers 294 and 295).
#[cfg(any(classic_client_api, feature = "client-wrath"))]
#[test]
fn the_globals_give_no_info_and_an_empty_link_for_a_missing_spell() {
    env()
        .exec(
            r#"
            assert(select('#', GetSpellInfo(395296)) == 0)
            local link = GetSpellLink(395296)
            assert(link == "", tostring(link))
            "#,
        )
        .unwrap();
}

/// Spell 44511 has a name and no icon (clean-room answer 295). Era and Forever do not have it.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists",
    feature = "client-wrath"
))]
#[test]
fn a_spell_without_an_icon_has_no_icon_value() {
    env()
        .exec(
            r#"
            local info = C_Spell.GetSpellInfo(44511)
            assert(info.name == "Spell School")
            assert(info.iconID == nil and info.originalIconID == nil)
            assert(C_Spell.GetSpellTexture(44511) == nil)
            assert(C_Spell.GetSpellLink(44511))
            "#,
        )
        .unwrap();
}

/// Spell 230508 has an empty name and no `SpellMisc` row (clean-room answer 294).
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_spell_with_an_empty_name_exists() {
    env()
        .exec(
            r#"
            assert(C_Spell.GetSpellInfo(230508).name == "")
            assert(select('#', C_Spell.GetSpellName(230508)) == 0)
            assert(C_Spell.GetSpellLink(230508):find("|h[]|h", 1, true))
            assert(C_Spell.DoesSpellExist(230508))
            "#,
        )
        .unwrap();
}

#[test]
fn an_unused_spell_has_the_data_of_the_client() {
    let icon = if cfg!(any(
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    )) {
        136235
    } else {
        136243
    };
    env()
        .exec(&format!(
            r#"
            local name = "Word of Mass Recall (OLD)"
            local info = C_Spell.GetSpellInfo(3)
            assert(info.name == name and info.spellID == 3)
            assert(info.iconID == {icon} and info.originalIconID == {icon}, info.iconID)
            assert(C_Spell.GetSpellName(3) == name)
            assert(C_Spell.GetSpellTexture(3) == {icon})
            assert(C_Spell.GetSpellLink(3):find("|Hspell:3|h[" .. name .. "]|h", 1, true))
            assert(C_Spell.DoesSpellExist(3) and C_Spell.IsSpellDataCached(3))
            "#
        ))
        .unwrap();
}

/// Wrath finds a name in the slots of its book, which this spell does not have.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_learned_spell_without_a_simulator_record_is_found_by_name() {
    env()
        .exec(
            r#"
            assert(C_Spell.GetSpellInfo("Healing Potion") == nil)
            A_Admin.LearnSpell(439)
            assert(C_Spell.GetSpellInfo("Healing Potion").spellID == 439)
            "#,
        )
        .unwrap();
}

/// The event comes inside the call, also for a missing spell, and no text event follows: the
/// simulator has all data from the start (clean-room answers 296 and 297).
#[cfg(spell_display_api)]
#[test]
fn a_load_request_gives_its_result_at_once() {
    env()
        .exec(
            r#"
            local results = {}
            local listener = CreateFrame("Frame")
            listener:RegisterEvent("SPELL_DATA_LOAD_RESULT")
            listener:RegisterEvent("SPELL_TEXT_UPDATE")
            listener:SetScript("OnEvent", function(_, event, id, success)
                table.insert(results, ("%s %d %s"):format(event, id, tostring(success)))
            end)
            C_Spell.RequestLoadSpellData(3)
            C_Spell.RequestLoadSpellData(999999999)
            C_Spell.GetSpellDescription(3)
            C_Spell.GetSpellSubtext(3)
            assert(table.concat(results, ", ") ==
                "SPELL_DATA_LOAD_RESULT 3 true, SPELL_DATA_LOAD_RESULT 999999999 false")
            "#,
        )
        .unwrap();
}

/// Spells that addons ask for: the client has the name, or it does not have the spell.
#[test]
fn spell_info_has_the_names_that_addons_ask_for() {
    let retail = HAS_RETAIL_SPELLS;
    let mists = retail || cfg!(feature = "client-mists");
    let wrath = mists || cfg!(feature = "client-wrath");
    let forever = retail || cfg!(feature = "client-wowforever");
    let soulstone = if mists {
        "Soulstone"
    } else {
        "Soulstone Resurrection"
    };
    let env = env();
    for (id, name, exists) in [
        (377509, "Dream Projection", retail),
        (170906, "Food & Drink", retail),
        (172786, "Drink", retail),
        (308433, "Food & Drink", retail),
        (369162, "Drink", retail),
        (456574, "Cinder Nectar", retail),
        (461063, "Quiet Contemplation", retail),
        (361227, "Return", retail),
        (391054, "Intercession", retail),
        (167152, "Refreshment", forever),
        (132403, "Shield of the Righteous", mists),
        (132404, "Shield Block", mists),
        (115178, "Resuscitate", mists),
        (52042, "Healing Stream Totem", wrath),
        (43182, "Drink", wrath),
        (61999, "Raise Ally", wrath),
        (430, "Drink", true),
        (20484, "Rebirth", true),
        (2006, "Resurrection", true),
        (2008, "Ancestral Spirit", true),
        (20707, soulstone, true),
    ] {
        let found: String = env
            .eval(&format!(
                "local info = C_Spell.GetSpellInfo({id}); return info and info.name or ''"
            ))
            .unwrap();
        assert_eq!(found, if exists { name } else { "" }, "spell {id}");
    }
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_supplemental_spell_info_preserves_catalog_metadata() {
    for (id, name, icon, target) in [
        (24705, "Invocation of the Wickerman", 135462, 21),
        (30754, "Cenarion Favor", 136086, 25),
    ] {
        let spell = wow_ui_sim::spell_lookup::get_spell(id).expect("native spell must resolve");
        assert_eq!(spell.name, name);
        assert_eq!(spell.subtext, "");
        assert_eq!(spell.icon_file_data_id, icon);
        assert_eq!(spell.school_mask, 1);
        assert_eq!(spell.implicit_target, target);
    }
    let env = env();
    env.exec(
        r#"
        for _, expected in ipairs({
            {24705, 'Invocation of the Wickerman', 135462},
            {30754, 'Cenarion Favor', 136086},
        }) do
            local info = C_Spell.GetSpellInfo(expected[1])
            assert(info.name == expected[2] and info.spellID == expected[1])
            assert(info.iconID == expected[3])
            assert(C_Spell.GetSpellPowerCost(expected[1]) == nil)
            assert(C_Spell.GetSpellTexture(expected[1]) == expected[3])
        end
        assert(C_Spell.GetSpellInfo(999999999) == nil)
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_supplemental_spell_info_supports_installed_wowhead_lookup() {
    use std::path::{Path, PathBuf};
    use wow_ui_sim::screen::ScreenKind;
    use wow_ui_sim::toc::TocFile;

    let Some(addon_dir) = std::env::var_os("WOWHEAD_LOOTER_PATH").map(PathBuf::from) else {
        eprintln!(
            "skipping installed Wowhead consumer: set WOWHEAD_LOOTER_PATH to the addon directory"
        );
        return;
    };
    let toc_path = wow_ui_sim::loader::find_toc_file(&addon_dir)
        .expect("installed Wowhead addon must have a profile-selected TOC");
    let toc = TocFile::from_file(&toc_path).expect("parse selected Wowhead TOC");
    assert_eq!(
        toc_path.file_name().and_then(|s| s.to_str()),
        Some("+Wowhead_Looter.toc")
    );
    assert_eq!(
        toc.metadata.get("Interface").map(String::as_str),
        Some("16001")
    );
    assert!(toc.allows_screen(ScreenKind::Game));
    let index = toc
        .files
        .iter()
        .position(|p| p == Path::new("Wowhead_Looter.xml"))
        .expect("selected TOC must include the original XML");
    assert!(
        toc.file_screen_allows[index]
            .as_deref()
            .is_none_or(|screen| screen.eq_ignore_ascii_case("game"))
    );
    let xml = std::fs::read_to_string(addon_dir.join("Wowhead_Looter.xml")).unwrap();
    assert!(xml.contains("<Script file=\"Wowhead_Looter.lua\" />"));
    let source = std::fs::read_to_string(addon_dir.join("Wowhead_Looter.lua")).unwrap();
    let start = source
        .find("local GetSpellInfo = GetSpellInfo or function(spell)")
        .expect("original native spell wrapper must exist");
    let table_start = source[start..].find("local WL_REP_MODS = {").unwrap() + start;
    let end = table_start + source[table_start..].find("\n};").unwrap() + 3;
    let original = &source[start..end];
    assert!(original.contains("[GetSpellInfo(24705)]"));
    assert!(original.contains("[GetSpellInfo(30754)]"));
    let chunk = format!("{original}\nreturn WL_REP_MODS");
    let mut separator = String::from("=");
    while chunk.contains(&format!("]{separator}]")) {
        separator.push('=');
    }
    let env = env();
    env.exec(&format!(
        "WowheadReputationSpellMap = assert(loadstring([{separator}[{chunk}]{separator}], '@+Wowhead_Looter/Wowhead_Looter.lua'))()"
    )).expect("unchanged selected reputation table must have non-nil distinct spell-name keys");
    env.exec(
        r#"
        local map = WowheadReputationSpellMap
        assert(map['Invocation of the Wickerman'][2] == 0.1)
        assert(map['Cenarion Favor'][2] == 0.25)
        local count = 0
        for name in pairs(map) do
            assert(type(name) == 'string')
            count = count + 1
        end
        assert(count == 2, 'constant spell names must not collapse the original keys')
        local first = C_Spell.GetSpellInfo(24705)
        local second = C_Spell.GetSpellInfo(30754)
        assert(first.name == 'Invocation of the Wickerman' and first.spellID == 24705)
        assert(second.name == 'Cenarion Favor' and second.spellID == 30754)
        assert(GetSpellInfo == nil, 'the add-on used its own wrapper')
        assert(C_Spell.GetSpellInfo(999999999) == nil)
    "#,
    )
    .unwrap();
}

#[test]
fn test_get_spell_info_unknown_returns_nil() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_Spell.GetSpellInfo(999999999) == nil")
        .unwrap();
    assert!(is_nil);
}

#[test]
fn test_get_spell_info_original_icon_matches_icon() {
    let env = env();
    let matches: bool = env
        .eval(
            "local info = C_Spell.GetSpellInfo(116)
             return info.iconID == info.originalIconID",
        )
        .unwrap();
    assert!(matches);
}

/// Avenger's Shield came with The Burning Crusade.
#[cfg(not(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-mists",
    feature = "client-wowforever"
)))]
#[test]
fn test_get_spell_description_resolves_spell_placeholders() {
    let env = env();
    let damage = avengers_shield_damage(&env);
    let desc: String = env
        .eval("return C_Spell.GetSpellDescription(31935)")
        .unwrap();

    assert!(
        desc.contains(&format!("{damage} Holy damage")),
        "spell description should resolve AP-scaled damage placeholders: expected {damage}, got: {desc}"
    );
    assert!(
        !desc.contains('$'),
        "spell description should not expose raw Blizzard placeholders, got: {desc}"
    );
}

/// Eye Beam is a Demon Hunter spell.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn test_get_spell_description_resolves_named_dmg_variable() {
    let env = env();
    let eye_beam_damage = formatted_player_attack_power_damage(&env, "ap * 0.4026 * 10");
    let desc: String = env
        .eval("return C_Spell.GetSpellDescription(198013)")
        .unwrap();

    assert!(
        desc.contains(&format!("{eye_beam_damage} Chaos damage")),
        "spell description should resolve $<dmg> variables from SimC formulas, got: {desc}"
    );
    assert!(
        !desc.contains("$<dmg>"),
        "spell description should not expose raw $<dmg> placeholders, got: {desc}"
    );
}

/// The text of the client, not the one of the shared Retail extract.
#[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
#[test]
fn consecration_has_the_text_of_the_client() {
    let env = env();
    let desc: String = env
        .eval("return C_Spell.GetSpellDescription(26573)")
        .unwrap();
    let start = if cfg!(feature = "client-mists") {
        "Consecrates the land beneath you, causing "
    } else if cfg!(vanilla_client_api) {
        "Consecrates the land beneath Paladin, doing 64 Holy damage over 8 sec to enemies who enter the area."
    } else if cfg!(feature = "client-wrath") {
        "Consecrates the land beneath the Paladin, doing "
    } else {
        "Consecrates the land beneath the Paladin, doing 16 Holy damage over 8 sec to enemies who \
         enter the area. The first 4 enemies who enter the area will take an additional "
    };
    assert!(desc.starts_with(start), "{desc}");
    assert!(!desc.contains(['$', '#']), "{desc}");
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn test_get_spell_description_resolves_consecration_dmg_expression() {
    let env = env();
    let consecration_damage = formatted_player_attack_power_damage(&env, "ap * 0.05 * 12 * 1.05");
    let desc: String = env
        .eval("return C_Spell.GetSpellDescription(26573)")
        .unwrap();

    assert!(
        desc.contains(&format!("{consecration_damage} Holy damage")),
        "Consecration should resolve nested $<dmg> expression; expected {consecration_damage}, got: {desc}"
    );
    assert!(
        !desc.contains("Radiant"),
        "Consecration should choose the inactive Burning Crusade false branch, got: {desc}"
    );
    assert!(
        !desc.contains("$<dmg>") && !desc.contains("${"),
        "Consecration should not expose raw expression placeholders, got: {desc}"
    );
    assert!(
        desc.contains("Limit 1."),
        "Consecration should use its area-trigger limit value, got: {desc}"
    );
}

#[test]
fn test_get_spell_description_resolves_hammer_of_justice_duration() {
    let env = env();
    let desc: String = env.eval("return C_Spell.GetSpellDescription(853)").unwrap();

    let expected = if cfg!(feature = "client-wrath") {
        "Stuns the target for 3 sec and interrupts non-player spellcasting for 3 sec."
    } else if cfg!(any(vanilla_client_api, feature = "client-wowforever")) {
        "Stuns the target for 3 sec."
    } else {
        "Stuns the target for 6 sec."
    };
    assert_eq!(desc, expected);
}

#[test]
fn test_get_spell_description_resolves_main_action_bar_durations() {
    let env = env();
    // Hand of Reckoning, Ardent Defender, Guardian of Ancient Kings, Divine Shield.
    const ALL: &str = "62124, 31850, 86659, 642";
    let (ids, expected) = if HAS_RETAIL_SPELLS {
        (ALL, vec!["for 6", "for 12", "for 8", "for 8"])
    } else if cfg!(feature = "client-mists") {
        (ALL, vec!["for 3", "for 10", "for 12", "for 8"])
    } else if cfg!(feature = "client-wrath") {
        ("642", vec!["for 12"])
    } else {
        ("642", vec!["for 10"])
    };
    let duration_snippets: Vec<String> = env
        .eval(&format!(
            r#"
            local snippets = {{}}
            for _, spellID in ipairs({{{ids}}}) do
                local desc = C_Spell.GetSpellDescription(spellID)
                table.insert(snippets, string.match(desc, "for %d+"))
            end
            return snippets
            "#
        ))
        .unwrap();

    assert_eq!(duration_snippets, expected);
}

// ui-fix-81 (retail-visible-ui-62 rank 1): other-spell amount, radius and
// duration tokens must resolve from generated SpellEffect/SpellMisc data
// instead of leaking raw database tokens.
#[cfg(feature = "client-retail")]
#[test]
fn test_get_spell_description_resolves_other_spell_tokens() {
    let env = env();
    env.exec("A_Admin.LearnSpell(116)").unwrap();
    let frostbolt: String = env.eval("return C_Spell.GetSpellDescription(116)").unwrap();
    assert!(
        frostbolt.contains("slowing movement speed by 50% for 8 sec."),
        "Frostbolt chilled tokens must resolve: {frostbolt}"
    );
    assert!(
        !frostbolt.contains("228597s1")
            && !frostbolt.contains("205708s1")
            && !frostbolt.contains("s1%"),
        "Frostbolt must not leak raw tokens: {frostbolt}"
    );
    let divine_protection: String = env.eval("return C_Spell.GetSpellDescription(498)").unwrap();
    assert!(
        divine_protection.contains("by 20% for 8 sec."),
        "Divine Protection amounts must resolve: {divine_protection}"
    );
    assert!(
        !divine_protection.contains("s1%") && !divine_protection.contains("$d"),
        "Divine Protection must not leak tokens: {divine_protection}"
    );
    env.exec("A_Admin.LearnSpell(1246769)").unwrap();
    let frostbolt_learned: String = env.eval("return C_Spell.GetSpellDescription(116)").unwrap();
    assert!(
        frostbolt_learned.contains("Applies 1 stack of Freezing."),
        "active Shatter aura must select its branch: {frostbolt_learned}"
    );
    assert!(
        !frostbolt_learned.contains("?a1254512") && !frostbolt_learned.contains("1246769s1"),
        "Frostbolt aura branch must not leak tokens: {frostbolt_learned}"
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn test_original_spell_tooltip_resolves_token_descriptions() {
    let env = crate::common::env_with_tooltip_data();
    for (spell_id, snippet) in [
        (116, "slowing movement speed by 50%"),
        (498, "by 20% for 8 sec."),
        (45438, "for 10 sec,"),
        (190319, "critical strike chance by 100%"),
    ] {
        env.exec(&format!("GameTooltip:SetSpellByID({spell_id})"))
            .unwrap();
        let lines: Vec<String> = env
            .eval(
                "local lines = {} for i = 1, GameTooltip:NumLines() do lines[i] = GameTooltipTextLeft1:GetText() end return lines",
            )
            .unwrap_or_default();
        let _ = lines;
        let text: String = env
            .eval(&format!(
                "local t = '' for i = 1, GameTooltip:NumLines() do t = t .. (GameTooltip:GetLeftLine(i):GetText() or '') .. ' ' end return t"
            ))
            .unwrap();
        assert!(
            text.contains(snippet),
            "original tooltip for {spell_id} must contain {snippet:?}: {text}"
        );
        for token in [
            "228597s1",
            "205708s1",
            "382292s1",
            "?a1254512",
            "@spellicon",
            "$s1",
            "$a1",
        ] {
            assert!(
                !text.contains(token),
                "original tooltip for {spell_id} must not leak {token:?}: {text}"
            );
        }
    }
}

// ── GetSpellCooldown ─────────────────────────────────────────────────────────

#[test]
fn test_get_spell_cooldown_returns_table() {
    let env = env();
    let is_table: bool = env
        .eval("return type(C_Spell.GetSpellCooldown(3)) == 'table'")
        .unwrap();
    assert!(is_table);
}

#[test]
fn test_get_spell_cooldown_no_cooldown_has_zero_duration() {
    let env = env();
    let duration: f64 = env
        .eval(
            "local info = C_Spell.GetSpellCooldown(3)
             return info.duration",
        )
        .unwrap();
    assert!(
        (duration - 0.0).abs() < 0.01,
        "fresh spell should have duration 0, got {duration}"
    );
}

#[test]
fn test_get_spell_cooldown_is_enabled_true() {
    let env = env();
    let enabled: bool = env
        .eval(
            "local info = C_Spell.GetSpellCooldown(3)
             return info.isEnabled",
        )
        .unwrap();
    assert!(enabled);
}

#[test]
fn test_get_spell_cooldown_mod_rate_is_one() {
    let env = env();
    let mod_rate: f64 = env
        .eval(
            "local info = C_Spell.GetSpellCooldown(3)
             return info.modRate",
        )
        .unwrap();
    assert!((mod_rate - 1.0).abs() < 0.001);
}

#[test]
fn test_get_spell_cooldown_active_after_set() {
    let env = env();
    let (duration, is_active): (f64, bool) = env
        .eval(
            "A_Admin.SetSpellCooldown(42, 8.0)
             local info = C_Spell.GetSpellCooldown(42)
             return info.duration, info.isActive",
        )
        .unwrap();
    assert!(
        (duration - 8.0).abs() < 0.01,
        "cooldown duration should be 8.0, got {duration}"
    );
    assert!(is_active, "isActive should be true when duration > 0");
}

// ── Empty count domains ──────────────────────────────────────────────────────

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_spell_count_missing_data_matches_epoch_domains() {
    let env = env();
    let cast_count: i64 = env.eval("return C_Spell.GetSpellCastCount(116)").unwrap();
    assert_eq!(cast_count, 0);
    // Every client that declares the display count returns the documented string.
    let display_count: String = env
        .eval("return C_Spell.GetSpellDisplayCount(116, 99)")
        .unwrap();
    assert_eq!(display_count, "");
}

#[cfg(classic_client_api)]
#[test]
fn classic_spell_counts_read_the_modeled_values() {
    let env = env();
    {
        let mut state = env.state().borrow_mut();
        state.spell_cast_counts.insert(116, 3);
        state.spell_max_cumulative_aura_applications.insert(116, 5);
    }
    let counts: (i64, String, i64, i64) = env
        .eval(
            r#"
            return C_Spell.GetSpellCastCount(116), C_Spell.GetSpellDisplayCount(116),
                C_Spell.GetSpellMaxCumulativeAuraApplications(116),
                C_Spell.GetSpellMaxCumulativeAuraApplications(133)
            "#,
        )
        .unwrap();
    assert_eq!(counts, (3, "3".to_string(), 5, 0));
}

// ── GetMountFromSpell ─────────────────────────────────────────────────────────

#[test]
#[cfg(not(modern_retail_api))]
fn test_get_mount_from_spell_known_mount_spell() {
    let env = env();
    // Mount ID 6 ("Brown Horse") uses spell_id 458 in state_defaults.rs
    let mount_id: i64 = env.eval("return C_Spell.GetMountFromSpell(458)").unwrap();
    assert_eq!(mount_id, 6);
}

#[test]
#[cfg(not(modern_retail_api))]
fn test_get_mount_from_spell_unknown_returns_nil() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_Spell.GetMountFromSpell(999999) == nil")
        .unwrap();
    assert!(is_nil);
}

// ── GetVisibilityInfo ─────────────────────────────────────────────────────────

#[cfg(all(feature = "client-retail", feature = "retail-12-1-5"))]
#[test]
fn test_get_visibility_info_is_registered() {
    let env = env();
    let is_function: bool = env
        .eval("return type(C_Spell.GetVisibilityInfo) == 'function'")
        .unwrap();
    assert!(is_function, "Retail registers C_Spell.GetVisibilityInfo");
}

// ── IsPriorityAura ────────────────────────────────────────────────────────────

/// Rejuvenation has the bit on Retail and PTR, Ambition on Forever, Era and Anniversary. No spell has it
/// on Mists and Wrath.
#[test]
fn a_priority_aura_has_the_bit_of_the_spell_record() {
    let env = env();
    let on_mainline = cfg!(any(feature = "client-retail", feature = "client-ptr"));
    let on_others = cfg!(any(
        feature = "client-wowforever",
        feature = "client-era",
        feature = "client-anniversary"
    ));
    for (spell, expected) in [
        (0, false),
        (133, false),
        (774, on_mainline),
        (1_232_043, on_others),
    ] {
        let result: bool = env
            .eval(&format!("return C_Spell.IsPriorityAura({spell})"))
            .unwrap();
        assert_eq!(result, expected, "{spell}");
    }
}

// ── IsSpellPassive ───────────────────────────────────────────────────────────

#[cfg(all(feature = "client-retail", feature = "retail-12-1-5"))]
#[test]
fn test_is_spell_passive_returns_false_for_zero_id() {
    let env = env();
    let result: bool = env.eval("return C_Spell.IsSpellPassive(0)").unwrap();
    assert!(!result);
}

// ── IsSelfBuff ────────────────────────────────────────────────────────────────

#[test]
fn test_is_self_buff_true_for_self_target_spell() {
    let env = env();
    // Keen Edge on Retail and PTR, or Divine Shield: implicit_target=1 (self).
    let spell = if HAS_RETAIL_SPELLS { 1272138 } else { 642 };
    let result: bool = env
        .eval(&format!("return C_Spell.IsSelfBuff({spell})"))
        .unwrap();
    assert!(result, "spell with implicit_target=1 should be a self-buff");
}

#[test]
fn test_is_self_buff_false_for_enemy_spell() {
    let env = env();
    // Spell 116 "Frostbolt" has implicit_target=6 (enemy)
    let result: bool = env.eval("return C_Spell.IsSelfBuff(116)").unwrap();
    assert!(!result, "enemy-targeted spell should not be a self-buff");
}

#[test]
fn test_is_self_buff_false_for_unknown_spell() {
    let env = env();
    let result: bool = env.eval("return C_Spell.IsSelfBuff(999999999)").unwrap();
    assert!(!result);
}

// ── IsSpellUsable ─────────────────────────────────────────────────────────────

#[test]
fn test_is_spell_usable_false_for_unknown_spell() {
    let env = env();
    let (usable, insufficient): (bool, bool) = env
        .eval(
            "local u, ip = C_Spell.IsSpellUsable(999999999)
             return u, ip",
        )
        .unwrap();
    assert!(!usable, "unknown spell should not be usable");
    assert!(!insufficient);
}

#[test]
fn test_is_spell_usable_true_for_known_spell() {
    let env = env();
    // Divine Shield has spell data; a spell without data is not usable.
    env.state().borrow_mut().known_spells.insert(642);
    let (usable, insufficient): (bool, bool) = env
        .eval(
            "local u, ip = C_Spell.IsSpellUsable(642)
             return u, ip",
        )
        .unwrap();
    assert!(usable, "known spell should be usable");
    assert!(!insufficient);
}

// ── TargetSpell stubs ─────────────────────────────────────────────────────────

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_target_spell_is_enchanting_false() {
    let env = env();
    let result: bool = env
        .eval("return C_Spell.TargetSpellIsEnchanting()")
        .unwrap();
    assert!(!result);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_target_spell_jumps_upgrade_track_false() {
    let env = env();
    let result: bool = env
        .eval("return C_Spell.TargetSpellJumpsUpgradeTrack()")
        .unwrap();
    assert!(!result);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_target_spell_replaces_bonus_tree_false() {
    let env = env();
    let result: bool = env
        .eval("return C_Spell.TargetSpellReplacesBonusTree()")
        .unwrap();
    assert!(!result);
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn a_spell_without_a_description_has_no_description_value() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        -- "Opening" (3365) has a row in the spell table of each client, but no description.
        assert(C_Spell.DoesSpellExist(3365))
        assert(C_Spell.GetSpellName(3365) ~= nil)
        assert(select('#', C_Spell.GetSpellDescription(3365)) == 0)
        assert(#C_Spell.GetSpellDescription(8690) > 0)
        "#,
    )
    .unwrap();
}
