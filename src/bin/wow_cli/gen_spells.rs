//! Generator for spell_descriptions.rs and spell_effects.rs from WoW CSV exports.
//!
//! Reads from `--csv-dir`, else from the folder in `WOW_SIM_CSV_DIR`:
//!   - Spell.csv (ID, NameSubtext_lang, Description_lang, ...)
//!   - SpellEffect.csv (ID, ..., DifficultyID[2], EffectIndex[3], Effect[4], SpellID[36])
//!
//! Generates: crates/sim-data/data/blizzard/spell_descriptions.rs, or with `--spell-effects-only`
//! crates/sim-data/data/blizzard/spell_effects.rs. `tools/gen_spell_table.py` writes the other spell values.

use super::csv_util::read_csv_records;
use super::csv_util::{escape_str, parse_csv_line, wow_data_dir};
use std::collections::{BTreeSet, HashMap};
use std::fs::File;
use std::io::{BufReader, Write};
use std::path::{Path, PathBuf};

const SPELL_DESCRIPTION_COLUMN: usize = 2;

#[derive(clap::Args)]
pub struct Options {
    /// Generate only the required spells' first-effect values.
    #[arg(long)]
    spell_effects_only: bool,
    /// Explicit CSV directory; without it `WOW_SIM_CSV_DIR` names the folder.
    #[arg(long)]
    csv_dir: Option<PathBuf>,
}

pub fn run(options: Options) -> Result<(), Box<dyn std::error::Error>> {
    let wow_data = options.csv_dir.clone().map_or_else(wow_data_dir, Ok)?;
    if options.spell_effects_only {
        let required_ids = collect_required_spell_ids(&wow_data)?;
        let source_path = wow_data.join("SpellEffect.csv");
        let effects = load_spell_effect_0(&source_path, &required_ids)?;
        generate_spell_effect_0_table(&effects, &required_ids, &source_path)?;
        return Ok(());
    }
    let descriptions = load_spell_descriptions(&wow_data.join("Spell.csv"))?;
    println!("Spell (descriptions): {} entries", descriptions.len());
    let required_ids = collect_required_spell_ids(&wow_data)?;
    generate_spell_descriptions(&descriptions, &required_ids)?;
    Ok(())
}

fn generate_spell_descriptions(
    descriptions: &HashMap<u32, String>,
    required_ids: &BTreeSet<u32>,
) -> Result<(), Box<dyn std::error::Error>> {
    let descriptions_path = Path::new("crates/sim-data/data/blizzard/spell_descriptions.rs");
    let mut desc_out = File::create(descriptions_path)?;
    let description_count = write_spell_descriptions(&mut desc_out, descriptions, required_ids)?;
    println!("Generated {} compact spell descriptions", description_count);
    println!("Output: {}", descriptions_path.display());
    Ok(())
}

fn write_spell_descriptions(
    out: &mut File,
    spell_descriptions: &HashMap<u32, String>,
    include_ids: &BTreeSet<u32>,
) -> Result<u32, Box<dyn std::error::Error>> {
    write_spell_description_header(out)?;
    let (builder, count) = build_spell_description_map(spell_descriptions, include_ids);
    write_spell_description_lookup(out, builder)?;
    Ok(count)
}

fn write_spell_description_header(out: &mut File) -> std::io::Result<()> {
    writeln!(
        out,
        "//! Auto-generated compact spell descriptions used by tooltip APIs."
    )?;
    writeln!(
        out,
        "//! Contains only spell IDs referenced by trait data and the minimal spell table."
    )?;
    writeln!(
        out,
        "//! Do not edit manually - regenerate with: wow-cli generate spells"
    )?;
    writeln!(out)?;
    Ok(())
}

fn build_spell_description_map(
    spell_descriptions: &HashMap<u32, String>,
    include_ids: &BTreeSet<u32>,
) -> (phf_codegen::Map<u32>, u32) {
    let mut builder = phf_codegen::Map::new();
    let mut count = 0u32;
    for spell_id in include_ids {
        let Some(description) = spell_descriptions.get(spell_id) else {
            continue;
        };
        builder.entry(*spell_id, &format!("\"{}\"", escape_str(description)));
        count += 1;
    }
    (builder, count)
}

fn write_spell_description_lookup(
    out: &mut File,
    builder: phf_codegen::Map<u32>,
) -> std::io::Result<()> {
    writeln!(
        out,
        "pub static SPELL_DESCRIPTIONS: phf::Map<u32, &'static str> = {};",
        builder.build()
    )?;
    writeln!(out)?;
    writeln!(
        out,
        "pub fn get_spell_description(id: u32) -> Option<&'static str> {{"
    )?;
    writeln!(out, "    SPELL_DESCRIPTIONS.get(&id).copied()")?;
    writeln!(out, "}}")?;
    Ok(())
}

fn load_spell_descriptions(
    path: &Path,
) -> Result<HashMap<u32, String>, Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut map = HashMap::new();

    for line in read_csv_records(reader)?.into_iter().skip(1) {
        let fields = parse_csv_line(&line);
        if fields.len() > SPELL_DESCRIPTION_COLUMN
            && let Ok(id) = fields[0].parse::<u32>()
        {
            let value = &fields[SPELL_DESCRIPTION_COLUMN];
            if !value.is_empty() {
                map.insert(id, value.clone());
            }
        }
    }
    Ok(map)
}

/// Collect all spell IDs the simulator actually needs.
///
/// Sources:
/// - `crates/sim-data/data/blizzard/traits.rs`: spell_id, overrides_spell_id, visible_spell_id, override_icon fields
/// - `src/lua_api/globals/spellbook_data.rs`: spell(N) and passive(N) calls
/// - Seeded mount catalog: every summon spell, regardless of collection/usability
/// - Hardcoded baseline: action bar spells, trinket/item procs not covered elsewhere
/// - Addon compatibility: spell names that installed addons index directly during load
fn collect_required_spell_ids(
    wow_data: &Path,
) -> Result<BTreeSet<u32>, Box<dyn std::error::Error>> {
    let trait_ids = collect_ids_from_file(
        "crates/sim-data/data/blizzard/traits.rs",
        &[
            "spell_id: ",
            "overrides_spell_id: ",
            "visible_spell_id: ",
            "override_icon: ",
        ],
    )?;
    let spellbook_ids = collect_ids_from_file(
        "crates/sim-base/src/lua_api/globals/spellbook_data.rs",
        &["spell(", "passive("],
    )?;
    let mount_ids: BTreeSet<u32> = wow_ui_sim::lua_api::SimState::default()
        .world
        .mounts
        .iter()
        .map(|mount| mount.spell_id)
        .collect();
    let baseline_ids: BTreeSet<u32> = BASELINE_SPELL_IDS.iter().copied().collect();
    let addon_compat_ids: BTreeSet<u32> = ADDON_COMPAT_SPELL_IDS.iter().copied().collect();

    println!(
        "Required spell IDs: {} (traits: {}, spellbook: {}, mounts: {}, baseline: {}, addon compat: {})",
        trait_ids.len()
            + spellbook_ids.len()
            + mount_ids.len()
            + baseline_ids.len()
            + addon_compat_ids.len(),
        trait_ids.len(),
        spellbook_ids.len(),
        mount_ids.len(),
        baseline_ids.len(),
        addon_compat_ids.len(),
    );

    let mut all = trait_ids;
    all.extend(&spellbook_ids);
    all.extend(&mount_ids);
    all.extend(&baseline_ids);
    all.extend(&addon_compat_ids);
    // Everything that teleports: the use spells of toys and teleport items,
    // and the teleport spells on class skill lines.
    all.extend(super::gen_teleport_selection::collect(wow_data).spells);
    // Spell text for the Azerite, conduit and artifact-power tooltip getters.
    all.extend(collect_power_catalog_spell_ids(wow_data)?);
    println!("Required spell IDs (deduplicated): {}", all.len());
    Ok(all)
}

/// Spell IDs referenced by the Azerite, conduit and artifact-power catalog rows
/// that `C_TooltipInfo` getters select. The tables are additive inputs: a missing
/// file contributes nothing, so a data directory without them still regenerates.
fn collect_power_catalog_spell_ids(
    wow_data: &Path,
) -> Result<BTreeSet<u32>, Box<dyn std::error::Error>> {
    let mut ids = BTreeSet::new();
    for (table, columns) in power_catalog_tables() {
        let added = collect_table_spell_ids(&mut ids, wow_data, table, columns)?;
        println!("{table}.csv: {added} spell IDs");
    }
    Ok(ids)
}

/// Table and the columns that hold its spell IDs, in the pinned 70391 layout.
fn power_catalog_tables() -> &'static [(&'static str, &'static [&'static str])] {
    &[
        ("AzeritePower", &["SpellID"]),
        ("SoulbindConduitRank", &["SpellID"]),
        ("ArtifactPowerRank", &["SpellID"]),
        (
            "AzeriteEssencePower",
            &[
                "MajorPowerDescription",
                "MinorPowerDescription",
                "MajorPowerActual",
                "MinorPowerActual",
            ],
        ),
    ]
}

/// Add every nonzero spell ID in `columns` of `table`. Columns are addressed by
/// header name so a reordered export cannot silently select the wrong field.
fn collect_table_spell_ids(
    ids: &mut BTreeSet<u32>,
    wow_data: &Path,
    table: &str,
    columns: &[&str],
) -> Result<usize, Box<dyn std::error::Error>> {
    let path = wow_data.join(format!("{table}.csv"));
    let Ok(file) = File::open(&path) else {
        return Ok(0);
    };
    let records = read_csv_records(BufReader::new(file))?;
    let mut records = records.iter();
    let header = records
        .next()
        .ok_or_else(|| format!("{table}.csv is empty"))?;
    let header = parse_csv_line(header);
    let indexes = columns
        .iter()
        .map(|column| {
            header
                .iter()
                .position(|name| name == column)
                .ok_or_else(|| format!("{table}.csv has no {column} column"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut added = 0;
    for record in records {
        let fields = parse_csv_line(record);
        for &index in &indexes {
            let spell_id = fields
                .get(index)
                .and_then(|value| value.parse::<u32>().ok())
                .unwrap_or(0);
            if spell_id != 0 && ids.insert(spell_id) {
                added += 1;
            }
        }
    }
    Ok(added)
}

// Garn Nighthowl (171851) remains a catalog spell after the demo mount changed.
const BASELINE_SPELL_IDS: &[u32] = &[
    100, 116, 2018, 2575, 2576, 2657, 171851, 372610, 395296, 1230084, 1232418, 1232421, 1234430,
    1242031, 1247534, 1272143, 1279510,
];

/// Retail addons sometimes build lookup tables keyed by localized spell names
/// during file load, so `C_Spell.GetSpellInfo` must know these IDs before any
/// character spellbook or trait data references them.
const ADDON_COMPAT_SPELL_IDS: &[u32] = &[
    // Wowhead_Looter.lua: reputation modifiers keyed by localized spell names.
    24705, 30754, // Cell/Defaults/Indicator_DefaultSpells.lua
    430, 1064, 73920, 108280, 52042, 197995, 114911, 382311, 207778, 114083, 377509, 322118,
    170906, 167152, 43182, 172786, 308433, 369162, 456574, 461063, 195181, 203819, 192081, 215479,
    132403, 132404, // Cell/Defaults/ClickCasting_DefaultSpells.lua
    61999, 20484, 50769, 212040, 361227, 361178, 115178, 212051, 391054, 7328, 212056, 2006,
    212036, 2008, 212048, 20707,
    // QuickRoute/Data/TeleportItems.lua: teleports the effect rule cannot
    // see -- a housing teleport off any class line, summons and scripted
    // returns (Cantrips, Mole Machine, Return to Camp) and the Death Gate,
    // which opens a portal object rather than teleporting the caster.
    1233637, 255661, 265225, 312372, 50977,
];

fn collect_ids_from_file(
    path: &str,
    markers: &[&str],
) -> Result<BTreeSet<u32>, Box<dyn std::error::Error>> {
    let src = std::fs::read_to_string(path)?;
    let mut ids = BTreeSet::new();
    for marker in markers {
        collect_number_literals_after(&src, marker, &mut ids);
    }
    Ok(ids)
}

fn collect_number_literals_after(src: &str, marker: &str, out: &mut BTreeSet<u32>) {
    let mut rest = src;
    while let Some(idx) = rest.find(marker) {
        rest = &rest[idx + marker.len()..];
        let digits_len = rest.bytes().take_while(|b| b.is_ascii_digit()).count();
        if digits_len == 0 {
            continue;
        }
        if let Ok(id) = rest[..digits_len].parse::<u32>()
            && id != 0
        {
            out.insert(id);
        }
        rest = &rest[digits_len..];
    }
}

fn load_spell_effect_0(
    path: &Path,
    required_ids: &BTreeSet<u32>,
) -> Result<HashMap<u32, u32>, Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut effects = HashMap::new();

    for (index, line) in read_csv_records(reader)?.into_iter().enumerate() {
        if index == 0 {
            continue;
        }
        let fields = parse_csv_line(&line);
        if fields.len() < 37 {
            continue;
        }
        if fields[2].parse::<u32>().unwrap_or(1) != 0
            || fields[3].parse::<u32>().unwrap_or(999) != 0
        {
            continue;
        }
        let Ok(spell_id) = fields[36].parse::<u32>() else {
            continue;
        };
        if !required_ids.contains(&spell_id) {
            continue;
        }
        let effect = fields[4].parse::<u32>()?;
        effects.entry(spell_id).or_insert(effect);
    }
    Ok(effects)
}

fn generate_spell_effect_0_table(
    effects: &HashMap<u32, u32>,
    required_ids: &BTreeSet<u32>,
    source_path: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut builder = phf_codegen::Map::new();
    let mut count = 0;
    for &spell_id in required_ids {
        let Some(effect) = effects.get(&spell_id) else {
            continue;
        };
        builder.entry(spell_id, &effect.to_string());
        count += 1;
    }

    let output_path = Path::new("crates/sim-data/data/blizzard/spell_effects.rs");
    let mut out = File::create(output_path)?;
    let source_hash = spell_effect_csv_hash(source_path)?;
    writeln!(
        out,
        "//! Auto-generated first-effect values for required spells."
    )?;
    writeln!(
        out,
        "//! SpellEffect.csv build 12.1.5.70391, locale enUS, fetched 2026-11-01; sha256={source_hash}"
    )?;
    writeln!(out, "//! Includes DifficultyID=0 and EffectIndex=0 only.")?;
    writeln!(
        out,
        "//! Do not edit manually - regenerate with: wow-cli generate spells --spell-effects-only"
    )?;
    writeln!(out)?;
    writeln!(
        out,
        "pub static SPELL_EFFECT_0: phf::Map<u32, u32> = {};",
        builder.build()
    )?;
    writeln!(out)?;
    writeln!(
        out,
        "pub fn spell_effect_0(spell_id: u32) -> Option<u32> {{"
    )?;
    writeln!(out, "    SPELL_EFFECT_0.get(&spell_id).copied()")?;
    writeln!(out, "}}")?;
    println!("Generated {} required spell effect rows", count);
    println!("Output: {}", output_path.display());
    Ok(())
}

fn spell_effect_csv_hash(path: &Path) -> Result<String, Box<dyn std::error::Error>> {
    use sha2::{Digest, Sha256};
    Ok(format!("{:x}", Sha256::digest(std::fs::read(path)?)))
}

#[cfg(test)]
mod tests {
    use super::{collect_power_catalog_spell_ids, load_spell_descriptions};
    use std::collections::BTreeSet;
    use std::io::Write;

    #[test]
    fn power_catalog_tables_contribute_their_spell_columns() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("AzeritePower.csv"),
            "ID,SpellID,ItemBonusListID,SpecSetID,Flags\n1,55564,0,0,0\n2,0,0,0,0\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("SoulbindConduitRank.csv"),
            "ID,RankIndex,SpellID,AuraPointsOverride,SoulbindConduitID\n1,0,340706,0,5\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("ArtifactPowerRank.csv"),
            "ID,RankIndex,SpellID,ItemBonusListID,AuraPointsOverride,ArtifactPowerID\n1,0,19434,0,0,7\n",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("AzeriteEssencePower.csv"),
            "ID,SourceAlliance_lang,SourceHorde_lang,AzeriteEssenceID,Tier,MajorPowerDescription,MinorPowerDescription,MajorPowerActual,MinorPowerActual\n5,,,,1,293019,294668,293019,0\n",
        )
        .unwrap();

        let ids = collect_power_catalog_spell_ids(dir.path()).unwrap();
        assert_eq!(ids, BTreeSet::from([19434, 55564, 293019, 294668, 340706]));
    }

    #[test]
    fn power_catalog_missing_column_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("AzeritePower.csv"), "ID,Spell\n1,55564\n").unwrap();

        let error = collect_power_catalog_spell_ids(dir.path())
            .unwrap_err()
            .to_string();
        assert!(error.contains("AzeritePower.csv"), "{error}");
        assert!(error.contains("SpellID"), "{error}");
    }

    // Other clients replace the mounts that they do not have.
    #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
    #[test]
    fn required_spells_include_the_seeded_mount_catalog() {
        let dir = tempfile::tempdir().unwrap();
        let required = super::collect_required_spell_ids(dir.path()).unwrap();
        let expected = BTreeSet::from([
            458, 2656, 23227, 23338, 40192, 61425, 72286, 93326, 122708, 171850, 171851, 264058,
        ]);
        assert!(expected.is_subset(&required));
    }

    #[test]
    fn spell_descriptions_preserve_embedded_crlf() {
        let mut csv = tempfile::NamedTempFile::new().unwrap();
        csv.write_all(b"ID,Subtext,Description\r\n7,,\"First line\r\n\r\nLast, \"\"quoted\"\" line\"\r\n8,,After\r\n")
            .unwrap();
        let descriptions = load_spell_descriptions(csv.path()).unwrap();
        assert_eq!(descriptions.len(), 2);
        assert_eq!(descriptions[&7], "First line\r\n\r\nLast, \"quoted\" line");
        assert_eq!(descriptions[&8], "After");
    }
}
