//! Read-only descriptor tables from the pinned 70391 exports.

use sim_base::c_api::item_descriptor::tables::columns;
pub(super) use sim_base::c_api::item_descriptor::tables::curve;
pub(super) use sim_base::c_api::item_descriptor::tables::curve_value;
use sim_base::c_api::item_descriptor::tables::number;
use sim_base::c_api::item_descriptor::tables::unsigned;
use std::collections::HashMap;
use std::sync::OnceLock;
const GEM_PROPERTIES: &str =
    include_str!("../../../../../data/item-descriptor/70391/gem-properties.tsv");
const SPELL_ENCHANTMENTS: &str =
    include_str!("../../../../../data/item-descriptor/70391/spell-enchantments.tsv");
const LEVEL_DELTAS: &str =
    include_str!("../../../../../data/db2/70391/ItemBonusListLevelDelta.csv");

/// WM97 DQ4: `GemProperties` row selected by `ItemSparse.Gem_properties`.
pub(super) struct GemProperty {
    pub enchant_id: u32,
    /// `GemProperties.Type`; not an enum, only the exact values are meaningful.
    pub kind: u32,
}

struct GemTable(HashMap<u32, GemProperty>);

static GEM_TABLE: OnceLock<GemTable> = OnceLock::new();

pub(super) fn gem_properties(id: u32) -> Option<&'static GemProperty> {
    let table = GEM_TABLE.get_or_init(|| {
        GemTable(
            GEM_PROPERTIES
                .lines()
                .skip(1)
                .map(|line| {
                    let mut fields = columns(line);
                    let id = unsigned(fields.next());
                    let entry = GemProperty {
                        enchant_id: unsigned(fields.next()),
                        kind: unsigned(fields.next()),
                    };
                    (id, entry)
                })
                .collect(),
        )
    });
    table.0.get(&id)
}

/// One of the three `SpellItemEnchantment` effect positions kept by the export.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct EnchantEffect {
    pub kind: u8,
    pub arg: i32,
    pub points_min: i32,
}

pub(super) struct SpellEnchantment {
    pub effects: [EnchantEffect; 3],
}

/// The first line of the export: the columns of one effect stand together.
const ENCHANTMENT_COLUMNS: &str = "ID\tEffect_0\tEffectArg_0\tEffectPointsMin_0\
    \tEffect_1\tEffectArg_1\tEffectPointsMin_1\tEffect_2\tEffectArg_2\tEffectPointsMin_2";

struct EnchantTable(HashMap<u32, SpellEnchantment>);

static ENCHANT_TABLE: OnceLock<EnchantTable> = OnceLock::new();

pub(super) fn spell_enchantment(id: u32) -> Option<&'static SpellEnchantment> {
    let table = ENCHANT_TABLE.get_or_init(|| {
        let mut lines = SPELL_ENCHANTMENTS.lines();
        assert_eq!(
            lines.next(),
            Some(ENCHANTMENT_COLUMNS),
            "spell-enchantments.tsv has other columns than its reader"
        );
        EnchantTable(lines.map(enchantment_row).collect())
    });
    table.0.get(&id)
}

fn enchantment_row(line: &str) -> (u32, SpellEnchantment) {
    let mut fields = columns(line);
    let id = unsigned(fields.next());
    let effects = std::array::from_fn(|_| EnchantEffect {
        kind: number(fields.next()) as u8,
        arg: number(fields.next()),
        points_min: number(fields.next()),
    });
    (id, SpellEnchantment { effects })
}

struct LevelDeltaTable(HashMap<i32, u32>);

static LEVEL_DELTA_TABLE: OnceLock<LevelDeltaTable> = OnceLock::new();

/// WM104: exact lookup on `ItemLevelDelta`; the matching row's `ID` is a bonus list.
pub(super) fn level_delta_list(delta: i32) -> Option<u32> {
    let table = LEVEL_DELTA_TABLE.get_or_init(|| {
        LevelDeltaTable(
            LEVEL_DELTAS
                .lines()
                .skip(1)
                .filter_map(|line| {
                    let mut fields = line.split(',');
                    let delta = fields.next()?.parse().ok()?;
                    let id = fields.next()?.parse().ok()?;
                    Some((delta, id))
                })
                .collect(),
        )
    });
    table.0.get(&delta).copied()
}
