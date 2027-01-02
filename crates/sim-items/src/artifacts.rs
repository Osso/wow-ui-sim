//! The Legion artifacts of the client tables (`data/blizzard/artifacts.tsv`) and the view of an artifact item.

use crate::c_api::c_tooltip_info_artifact_power::{maximum_rank, power_record, rank_spell};
use crate::c_api::socket_types::socket_type_name;
use crate::items::ItemInfo;
use crate::lua_api::state::ArtifactInfo;
use sim_base::lua_api::sim_substates::viewed_artifact::{
    ArtifactAppearanceInfo, ArtifactAppearanceSetInfo, ArtifactArtInfo, ArtifactPowerInfo,
    ColorRgb, RelicSlotInfo, ViewedArtifactState,
};
use std::collections::HashMap;
use std::sync::LazyLock;

const TABLE: &str = include_str!("../../../data/blizzard/artifacts.tsv");

const FLAG_GOLD_MEDAL: u32 = 0x1;
const FLAG_START: u32 = 0x2;
const FLAG_FINAL: u32 = 0x4;
const FLAG_HIDDEN: u32 = 0x8;
const APPEARANCE_FLAG_DEFAULT: u32 = 0x1;
const APPEARANCE_FLAG_UNOBTAINABLE: u32 = 0x8;
/// The only category that the client does not disable.
const ENABLED_CATEGORY: i32 = 2;
/// The cost without purchased ranks: first row of `gametables/artifactlevelxp.txt`, equal for both tiers.
const FIRST_RANK_COST: i32 = 100;
/// The first of the two tiers that the stock window compares with (`Blizzard_ArtifactPerks.lua:289`).
pub const FIRST_TIER: i32 = 1;

#[derive(Default)]
struct Artifact {
    art: ArtifactArtInfo,
    specialization: u32,
    category: i32,
    sets: Vec<ArtifactAppearanceSetInfo>,
    appearances: Vec<Appearance>,
    powers: Vec<(u32, (f32, f32))>,
}

struct Appearance {
    info: ArtifactAppearanceInfo,
    modifier: i32,
    item_appearances: [i32; 2],
    default: bool,
}

#[derive(Default)]
struct Catalog {
    artifacts: HashMap<u32, Artifact>,
    links: HashMap<i32, Vec<i32>>,
}

static CATALOG: LazyLock<Catalog> = LazyLock::new(read_catalog);

fn read_catalog() -> Catalog {
    let mut catalog = Catalog::default();
    let mut current = 0;
    for line in TABLE.lines().filter(|line| !line.starts_with('#')) {
        let cells: Vec<&str> = line.split('\t').collect();
        match cells[0] {
            "artifact" => {
                current = number(cells[1]);
                catalog.artifacts.insert(current, read_artifact(&cells));
            }
            "link" => add_link(&mut catalog.links, number(cells[1]), number(cells[2])),
            _ => {
                let artifact = catalog.artifacts.entry(current).or_default();
                read_part(artifact, &cells);
            }
        }
    }
    catalog
}

fn number<T: std::str::FromStr>(cell: &str) -> T {
    let parsed = cell.parse().ok();
    parsed.expect("number of artifacts.tsv")
}

fn add_link(links: &mut HashMap<i32, Vec<i32>>, from: i32, to: i32) {
    links.entry(from).or_default().push(to);
    links.entry(to).or_default().push(from);
}

/// A signed `AARRGGBB` number of the client tables.
fn color(cell: &str) -> ColorRgb {
    let [_, r, g, b] = number::<i32>(cell)
        .to_be_bytes()
        .map(|part| f32::from(part) / 255.0);
    ColorRgb { r, g, b }
}

fn read_artifact(cells: &[&str]) -> Artifact {
    Artifact {
        art: ArtifactArtInfo {
            title_name: cells[2].to_string(),
            title_color: color(cells[3]),
            bar_connected_color: color(cells[4]),
            bar_disconnected_color: color(cells[5]),
            ui_model_scene_id: number(cells[9]),
            spell_visual_kit_id: number(cells[10]),
            texture_kit: cells[11].to_string(),
        },
        specialization: number(cells[6]),
        category: number(cells[8]),
        ..Artifact::default()
    }
}

fn read_part(artifact: &mut Artifact, cells: &[&str]) {
    match cells[0] {
        "set" => artifact.sets.push(read_set(cells)),
        "appearance" => {
            let set = artifact.sets.last_mut().expect("set above the appearance");
            set.num_appearances += 1;
            artifact
                .appearances
                .push(read_appearance(cells, set.set_id));
        }
        "power" => artifact
            .powers
            .push((number(cells[1]), (number(cells[2]), number(cells[3])))),
        _ => {}
    }
}

fn read_set(cells: &[&str]) -> ArtifactAppearanceSetInfo {
    ArtifactAppearanceSetInfo {
        set_id: number(cells[1]),
        name: cells[2].to_string(),
        description: cells[3].to_string(),
        num_appearances: 0,
    }
}

fn read_appearance(cells: &[&str], set_id: i32) -> Appearance {
    let flags: u32 = number(cells[11]);
    let unlock_condition: u32 = number(cells[4]);
    Appearance {
        info: ArtifactAppearanceInfo {
            set_id,
            appearance_id: number(cells[1]),
            name: cells[2].to_string(),
            display_index: number(cells[3]),
            unlocked: unlock_condition == 0,
            failure_description: None,
            ui_camera_id: number(cells[12]),
            alt_hand_camera_id: None,
            swatch_color: color(cells[6]),
            model_saturation: number(cells[7]),
            model_opacity: number(cells[8]),
            obtainable: flags & APPEARANCE_FLAG_UNOBTAINABLE == 0,
        },
        modifier: number(cells[5]),
        item_appearances: [number(cells[9]), number(cells[10])],
        default: flags & APPEARANCE_FLAG_DEFAULT != 0,
    }
}

/// The view of an artifact item without purchased ranks, power and relics. `None` for another item.
pub fn view(item_id: u32, item: &ItemInfo, equipped: bool) -> Option<ViewedArtifactState> {
    let artifact = CATALOG.artifacts.get(&item.artifact_id)?;
    Some(ViewedArtifactState {
        info: Some(artifact_info(item_id, item, artifact)),
        art_info: artifact.art.clone(),
        is_viewed_equipped: equipped,
        is_disabled: is_disabled(artifact),
        powers: artifact.powers.iter().filter_map(power_info).collect(),
        power_links: artifact
            .powers
            .iter()
            .filter_map(|(id, _)| CATALOG.links.get_key_value(&(*id as i32)))
            .map(|(id, links)| (*id, links.clone()))
            .collect(),
        appearance_sets: artifact.sets.clone(),
        appearances: appearances_by_place(artifact),
        appearances_by_id: artifact
            .appearances
            .iter()
            .map(|entry| (entry.info.appearance_id, entry.info.clone()))
            .collect(),
        relic_slots: relic_slots(item),
        ..ViewedArtifactState::default()
    })
}

/// The specialization that the artifact is for, `None` without one.
pub fn required_specialization(artifact_id: u32) -> Option<u32> {
    let artifact = CATALOG.artifacts.get(&artifact_id)?;
    (artifact.specialization != 0).then_some(artifact.specialization)
}

/// Whether the client has disabled the artifact.
pub fn is_disabled_artifact(artifact_id: u32) -> bool {
    let artifact = CATALOG.artifacts.get(&artifact_id);
    artifact.is_some_and(is_disabled)
}

fn is_disabled(artifact: &Artifact) -> bool {
    artifact.category != ENABLED_CATEGORY
}

fn artifact_info(item_id: u32, item: &ItemInfo, artifact: &Artifact) -> ArtifactInfo {
    let shown = artifact.appearances.iter().find(|entry| entry.default);
    ArtifactInfo {
        item_id: item_id as i32,
        alt_item_id: 0,
        name: item.name.to_string(),
        icon: item.icon_file_data_id.to_string(),
        total_xp: 0,
        points_spent: 0,
        quality: i32::from(item.quality),
        artifact_appearance_id: shown.map_or(0, |entry| entry.info.appearance_id),
        appearance_mod_id: shown.map_or(0, |entry| entry.modifier),
        item_appearance_id: shown.map_or(0, |entry| entry.item_appearances[0]),
        alt_item_appearance_id: shown.map_or(0, |entry| entry.item_appearances[1]),
        alt_on_top: false,
        tier: FIRST_TIER,
        maxed: false,
        disabled: is_disabled(artifact),
        category: artifact.category,
    }
}

fn power_info(&(id, position): &(u32, (f32, f32))) -> Option<(i32, ArtifactPowerInfo)> {
    let power = power_record(id as i32)?;
    if power.flags & FLAG_HIDDEN != 0 {
        return None;
    }
    let is_start = power.flags & FLAG_START != 0;
    let info = ArtifactPowerInfo {
        spell_id: rank_spell(id as i32, 1).map_or(0, |spell| spell as i32),
        cost: FIRST_RANK_COST,
        max_rank: maximum_rank(&power, FIRST_TIER) as i32,
        prereqs_met: is_start,
        is_start,
        is_gold_medal: power.flags & FLAG_GOLD_MEDAL != 0,
        is_final: power.flags & FLAG_FINAL != 0,
        tier: power.tier as i32 + FIRST_TIER,
        position,
        ..ArtifactPowerInfo::default()
    };
    Some((id as i32, info))
}

/// The appearances by the place of their set and their place in the set, both from 1.
fn appearances_by_place(artifact: &Artifact) -> HashMap<(i32, i32), ArtifactAppearanceInfo> {
    let mut places = HashMap::new();
    for (set, index) in artifact.sets.iter().zip(1..) {
        let members = artifact
            .appearances
            .iter()
            .filter(|entry| entry.info.set_id == set.set_id);
        places.extend(
            members
                .zip(1..)
                .map(|(entry, place)| ((index, place), entry.info.clone())),
        );
    }
    places
}

fn relic_slots(item: &ItemInfo) -> Vec<RelicSlotInfo> {
    item.socket_types
        .iter()
        .filter(|kind| **kind != 0)
        .map(|kind| RelicSlotInfo {
            slot_type: socket_type_name(*kind).to_string(),
            ..RelicSlotInfo::default()
        })
        .collect()
}
