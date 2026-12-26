//! Spell lookup facade over generated DB2 exports plus simulator-required
//! supplement rows.
//!
//! Blizzard UI does not define spell names in Lua. Retail resolves these
//! through client spell data, while the simulator keeps a compact generated
//! spell table. Supplement rows cover valid client spell IDs that addon Lua
//! references but the compact table does not currently include.

use crate::spells::{self, SpellInfo};

const SUPPLEMENTAL_SPELLS: &[(u32, SpellInfo)] = &[
    (430, spell("Drink", 136175, 11)),
    (1064, spell("Chain Heal", 136042, 1)),
    (2006, spell("Resurrection", 135955, 5)),
    (2008, spell("Ancestral Spirit", 136077, 5)),
    (7328, spell("Redemption", 135955, 5)),
    (20484, spell("Rebirth", 136080, 5)),
    (20707, spell("Soulstone", 136210, 5)),
    // Mists 5.5.4.70268 SpellName/Spell/SpellMisc/SpellEffect rows: the pet's basic attack.
    #[cfg(feature = "client-mists")]
    (
        16827,
        SpellInfo {
            name: "Claw",
            subtext: "Basic Attack",
            icon_file_data_id: 132140,
            school_mask: 1,
            implicit_target: 6,
            attributes_9: Some(0),
        },
    ),
    // Native wowf 1.60.1.70685 SpellName/Spell/SpellMisc/SpellEffect rows,
    // using DifficultyID=0 and EffectIndex=0 for addon name-keyed lookups.
    #[cfg(feature = "client-wowforever")]
    (
        24705,
        SpellInfo {
            name: "Invocation of the Wickerman",
            subtext: "",
            icon_file_data_id: 135462,
            school_mask: 1,
            implicit_target: 21,
            attributes_9: None,
        },
    ),
    #[cfg(feature = "client-wowforever")]
    (
        30754,
        SpellInfo {
            name: "Cenarion Favor",
            subtext: "",
            icon_file_data_id: 136086,
            school_mask: 1,
            implicit_target: 25,
            attributes_9: None,
        },
    ),
    // Exact Camelot recipe spells for the original asynchronous crafting loader.
    // See data/db2/wowforever-1.60.1.70707/crafting-output-provenance.json.
    #[cfg(feature = "client-wowforever")]
    (
        2660,
        SpellInfo {
            name: "Rough Sharpening Stone",
            subtext: "",
            icon_file_data_id: 136192,
            school_mask: 1,
            implicit_target: 1,
            attributes_9: Some(0),
        },
    ),
    #[cfg(feature = "client-wowforever")]
    (
        2662,
        SpellInfo {
            name: "Copper Chain Pants",
            subtext: "",
            icon_file_data_id: 136192,
            school_mask: 1,
            implicit_target: 1,
            attributes_9: Some(0),
        },
    ),
    (52042, spell("Healing Stream Totem", 136243, 13)),
    (73920, spell("Healing Rain", 136037, 1)),
    (108280, spell("Healing Tide Totem", 538569, 13)),
    // VERIFIED Retail 70783 GuildPerkSpells joined to SpellName, SpellMisc
    // and SpellEffect. See data/db2/retail-12.1.5.70783/guild-perks.provenance.json.
    #[cfg(feature = "retail-12-1-5")]
    (78633, retail_perk_spell("Mount Up", 413588)),
    #[cfg(feature = "retail-12-1-5")]
    (83944, retail_perk_spell("Hasty Hearth", 413582)),
    #[cfg(feature = "retail-12-1-5")]
    (83950, retail_perk_spell("The Quick and the Dead", 413591)),
    #[cfg(feature = "retail-12-1-5")]
    (83951, retail_perk_spell("Guild Mail", 413580)),
    #[cfg(feature = "retail-12-1-5")]
    (83958, retail_perk_spell("Mobile Banking", 413587)),
    (114083, spell("Restorative Mists", 237590, 1)),
    // VERIFIED Retail 70783 SpellName row 119467 (Battle Pet Training),
    // the Pet Journal slot-1 unlock spell (Blizzard_PetCollection.lua:8).
    // No SpellMisc/SpellEffect row is pinned locally; use the generator's
    // missing-field representation (icon 136243 per
    // src/bin/wow_cli/gen_spells.rs:214-218, target 0), not invented data.
    #[cfg(feature = "retail-12-1-5")]
    (119467, spell("Battle Pet Training", 136243, 0)),
    (114911, spell("Ancestral Guidance", 538564, 1)),
    (50769, spell("Revive", 132132, 5)),
    (61999, spell("Raise Ally", 136143, 5)),
    (115178, spell("Resuscitate", 132132, 5)),
    (132403, spell("Shield of the Righteous", 236265, 2)),
    (132404, spell("Shield Block", 236171, 34)),
    (167152, spell("Refreshment", 589068, 0)),
    (170906, spell("Food & Drink", 132161, 7)),
    (43182, spell("Drink", 132989, 13)),
    (172786, spell("Drink", 132805, 1)),
    (192081, spell("Ironfur", 1378702, 1)),
    (195181, spell("Bone Shield", 458717, 1)),
    (197995, spell("Wellspring", 893778, 1)),
    (203819, spell("Demon Spikes", 1344645, 1)),
    (207778, spell("Downpour", 1698701, 6)),
    (215479, spell("Shuffle", 642416, 1)),
    (212036, spell("Mass Resurrection", 413586, 6)),
    (212040, spell("Revitalize", 132125, 6)),
    (212048, spell("Ancestral Vision", 237576, 6)),
    (212051, spell("Reawaken", 1056569, 6)),
    (212056, spell("Absolution", 1030102, 6)),
    (308433, spell("Food & Drink", 132805, 1)),
    (322118, spell("Invoke Yu'lon, the Jade Serpent", 877514, 1)),
    (369162, spell("Drink", 136243, 0)),
    (377509, spell("Dream Projection", 136243, 34)),
    (382311, spell("Ancestral Awakening", 237571, 5)),
    (361178, spell("Mass Return", 4622473, 6)),
    (361227, spell("Return", 4622472, 5)),
    (391054, spell("Intercession", 4726195, 5)),
    (
        395296,
        SpellInfo {
            name: "Ebon Might",
            subtext: "Black",
            icon_file_data_id: 5061347,
            school_mask: 12,
            implicit_target: 1,
            attributes_9: None,
        },
    ),
    (456574, spell("Cinder Nectar", 132805, 1)),
    (461063, spell("Quiet Contemplation", 1499566, 1)),
    (
        1247917,
        SpellInfo {
            name: "Clear Current Transmogrifications",
            subtext: "",
            icon_file_data_id: 7539422,
            school_mask: 1,
            implicit_target: 1,
            attributes_9: None,
        },
    ),
];

const fn spell(name: &'static str, icon_file_data_id: u32, implicit_target: u8) -> SpellInfo {
    SpellInfo {
        name,
        subtext: "",
        icon_file_data_id,
        school_mask: 0,
        implicit_target,
        attributes_9: None,
    }
}

#[cfg(feature = "retail-12-1-5")]
const fn retail_perk_spell(name: &'static str, icon_file_data_id: u32) -> SpellInfo {
    SpellInfo {
        name,
        subtext: "",
        icon_file_data_id,
        school_mask: 1,
        implicit_target: 1,
        attributes_9: Some(0),
    }
}

pub fn get_spell(id: u32) -> Option<&'static SpellInfo> {
    spells::get_spell(id).or_else(|| supplemental_spell(id))
}

/// One bit for each spell ID, set for the IDs of the client's `SpellName` table.
/// Generated by `tools/gen_cast_times.py`.
#[cfg(feature = "client-retail")]
static SPELL_IDS: &[u8] = include_bytes!("../data/spell_ids/retail.bin");
#[cfg(feature = "client-ptr")]
static SPELL_IDS: &[u8] = include_bytes!("../data/spell_ids/ptr.bin");
#[cfg(feature = "client-wowforever")]
static SPELL_IDS: &[u8] = include_bytes!("../data/spell_ids/wowforever.bin");
#[cfg(feature = "client-wrath")]
static SPELL_IDS: &[u8] = include_bytes!("../data/spell_ids/wrath.bin");
#[cfg(feature = "client-mists")]
static SPELL_IDS: &[u8] = include_bytes!("../data/spell_ids/mists.bin");
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
static SPELL_IDS: &[u8] = include_bytes!("../data/spell_ids/era.bin");

/// Whether the client has the spell, also when the simulator has no record of it.
pub fn spell_exists(id: u32) -> bool {
    has_bit(SPELL_IDS, id) || get_spell(id).is_some()
}

/// Read a set of spell IDs with one bit for each ID; bit 0 of byte 0 is ID 0.
pub(crate) fn has_bit(set: &[u8], id: u32) -> bool {
    set.get(id as usize / 8)
        .is_some_and(|&bits| bits & (1u8 << (id % 8)) != 0)
}

/// The name of a spell that an item casts or teaches.
pub(crate) fn item_spell_name(id: u32) -> Option<&'static str> {
    use sim_data_profile::item_effects::ITEM_SPELL_NAMES;
    let index = ITEM_SPELL_NAMES
        .binary_search_by_key(&id, |&(spell, _)| spell)
        .ok()?;
    Some(ITEM_SPELL_NAMES[index].1)
}

pub fn get_spell_name(id: u32) -> Option<&'static str> {
    if let Some(spell) = get_spell(id) {
        return Some(spell.name);
    }
    if crate::client_profile::ACTIVE.uses_retail_model() {
        if let Some(name) = sim_data::spell_name_overrides_retail::get_spell_name(id) {
            return Some(name);
        }
    }
    // Recipe IDs exposed by the modeled trade-skill catalog also identify spells.
    let recipe_id = i32::try_from(id).ok()?;
    crate::lua_api::globals::profession_data::get_recipe(recipe_id).map(|recipe| recipe.name)
}

#[cfg(test)]
mod tests {
    use super::get_spell;

    #[test]
    fn brown_horse_has_catalog_spell_metadata() {
        let spell = get_spell(458).expect("Brown Horse must have generated spell backing");
        assert_eq!(spell.name, "Brown Horse");
        assert_eq!(spell.icon_file_data_id, 132261);
    }
}

fn supplemental_spell(id: u32) -> Option<&'static SpellInfo> {
    SUPPLEMENTAL_SPELLS
        .iter()
        .find_map(|(spell_id, spell)| (*spell_id == id).then_some(spell))
}
