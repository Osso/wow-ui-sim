//! The name, the icon and some attributes of each spell of the active client, written by
//! `tools/gen_spell_table.py`. That file has the layout. Lookups search the bytes; nothing is
//! loaded at start.

const HEADER_BYTES: usize = 12;
const WORD_BYTES: usize = 4;
const INDEX_BYTES: usize = 2;
const DETAIL_BYTES: usize = 11;

#[cfg(all(feature = "profile-retail", not(feature = "client-ptr")))]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/spells_retail.bin");
#[cfg(feature = "client-ptr")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/spells_ptr.bin");
#[cfg(feature = "client-wowforever")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/spells_wowforever.bin");
#[cfg(feature = "client-mists")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/spells_mists.bin");
#[cfg(feature = "client-wrath")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/spells_wrath.bin");
// The Anniversary client is the same 1.15.9 product and build as Era.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/blizzard/spells_era.bin");

/// One attribute of a spell. The values are those of the generator.
#[derive(Clone, Copy, Debug)]
#[repr(u32)]
pub enum SpellFlag {
    Passive = 1,
    TradeSpell = 2,
    RangedAutoAttack = 4,
    /// The target mask has the corpse of a player that the caster can assist.
    CorpseAlly = 8,
    /// The target mask has the corpse of a player that the caster cannot assist.
    CorpseEnemy = 16,
    /// The target mask has a dead unit, and the spell cannot have a living one.
    DeadUnit = 32,
    /// `Attributes_2` bit 0: the spell can have a dead unit of its target types. INFERRED name.
    AllowsDeadTarget = 64,
    /// The target mask has an ally, a party member or a raid member.
    FriendlyUnit = 128,
    /// The target mask has an enemy.
    EnemyUnit = 256,
    /// The target mask has any unit.
    AnyUnit = 512,
    /// The class of the spell. A spell without `Harmful` and `Helpful` is neither.
    Harmful = 1024,
    Helpful = 2048,
    /// The class for `IsHarmfulAction`, which is a different one on Retail, PTR and Forever.
    HarmfulAction = 4096,
    FriendlyAction = 8192,
    /// `IsHarmfulAction` reads the spell in each kind of slot, also in a macro.
    AttackAction = 16384,
    /// `Attributes_2` value 32: the client repeats the cast, as Auto Shot and Shoot.
    AutoRepeat = 32768,
    /// The target mask has an item that the player has.
    Item = 65536,
    /// The target mask has the ID of an item: the upgrade of an heirloom.
    ItemId = 131072,
    /// `Attributes_4` value 0x8000: no text finds the spell, and it has no row in the book.
    NotFoundByName = 262144,
    /// `Attributes_7` value 0x10000: the spell has no row in the book.
    NoBookRow = 524288,
    /// The target mask has a place on the ground.
    Place = 1048576,
}

/// Icon 0: the client has none for the spell. The name can be empty. The other values are 0 or
/// empty where the client has none.
#[derive(Debug, PartialEq, Eq)]
pub struct SpellRow {
    pub name: &'static str,
    pub icon: u32,
    pub subtext: &'static str,
    pub school_mask: u8,
    /// `ImplicitTarget_0` of the first effect.
    pub implicit_target: u8,
    flags: u32,
    /// The size of the effect list: the highest effect index, from 1.
    pub effect_count: u8,
}

impl SpellRow {
    pub fn has(&self, flag: SpellFlag) -> bool {
        self.flags & flag as u32 != 0
    }
}

#[derive(Clone, Copy)]
pub struct SpellTable {
    bytes: &'static [u8],
}

/// The table of the active client.
pub fn client_table() -> SpellTable {
    SpellTable {
        bytes: CLIENT_BYTES,
    }
}

impl SpellTable {
    /// `None`: the client does not have the spell.
    pub fn row(self, id: u32) -> Option<SpellRow> {
        let index = self.find(id)?;
        let spells = self.spell_count();
        let offsets = HEADER_BYTES + spells * WORD_BYTES;
        let icons = offsets + spells * WORD_BYTES;
        let icon_indexes = icons + self.icon_count() * WORD_BYTES;
        let detail_indexes = icon_indexes + spells * INDEX_BYTES;
        let details = detail_indexes + spells * INDEX_BYTES;
        let texts = details + self.detail_count() * DETAIL_BYTES;
        let text = |offset| self.text(texts + self.u32_at(offset) as usize);
        let icon = usize::from(self.u16_at(icon_indexes + index * INDEX_BYTES));
        let detail_index = usize::from(self.u16_at(detail_indexes + index * INDEX_BYTES));
        let detail = details + detail_index * DETAIL_BYTES;
        Some(SpellRow {
            name: text(offsets + index * WORD_BYTES),
            icon: self.u32_at(icons + icon * WORD_BYTES),
            subtext: text(detail),
            school_mask: self.bytes[detail + 4],
            implicit_target: self.bytes[detail + 5],
            flags: self.u32_at(detail + 6),
            effect_count: self.bytes[detail + 10],
        })
    }

    /// The text from the byte offset to the next zero byte.
    fn text(self, start: usize) -> &'static str {
        let text = std::ffi::CStr::from_bytes_until_nul(&self.bytes[start..]);
        text.expect("a zero byte ends each text")
            .to_str()
            .expect("the texts are UTF-8")
    }

    /// Position of the spell in the ascending IDs.
    fn find(self, id: u32) -> Option<usize> {
        let (mut low, mut high) = (0, self.spell_count());
        while low < high {
            let middle = low + (high - low) / 2;
            match self.u32_at(HEADER_BYTES + middle * WORD_BYTES).cmp(&id) {
                std::cmp::Ordering::Less => low = middle + 1,
                std::cmp::Ordering::Greater => high = middle,
                std::cmp::Ordering::Equal => return Some(middle),
            }
        }
        None
    }

    fn spell_count(self) -> usize {
        self.u32_at(0) as usize
    }

    fn icon_count(self) -> usize {
        self.u32_at(WORD_BYTES) as usize
    }

    fn detail_count(self) -> usize {
        self.u32_at(2 * WORD_BYTES) as usize
    }

    fn u32_at(self, offset: usize) -> u32 {
        let bytes = &self.bytes[offset..offset + WORD_BYTES];
        u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])
    }

    fn u16_at(self, offset: usize) -> u16 {
        u16::from_le_bytes([self.bytes[offset], self.bytes[offset + 1]])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `tools/test_gen_spell_table.py` has the rows of this file.
    const FIXTURE: SpellTable = SpellTable {
        bytes: include_bytes!("../testdata/spells_fixture.bin"),
    };

    const ENEMY: u32 = 256 + 1024 + 4096;
    const FRIEND: u32 = 2048 + 8192;
    const ANY_FRIEND: u32 = FRIEND + 128 + 512;
    const LAST_ROW_FLAGS: u32 = 2 + 64 + ANY_FRIEND + 16384;

    #[test]
    fn a_row_has_the_values_of_the_generator() {
        let rows = [
            (4, "No Misc Row", 0, "", [0, 0], 8, 0),
            (7, "Fireball", 135812, "Rank 1", [4, 6], ENEMY + 65536, 2),
            (20, "", 136243, "", [2, 0], 4 + 16 + 32 + 16384 + 32768, 0),
            (300, "Fireball", 11, "Rank 1", [16, 0], 1 + ANY_FRIEND, 0),
            (
                44511,
                "No Icon",
                0,
                "",
                [0, 121],
                7 + FRIEND + 131072 + 262144,
                1,
            ),
            (70000, "Épée", 135812, "Rang 1", [1, 25], LAST_ROW_FLAGS, 3),
        ];
        for (id, name, icon, subtext, [school_mask, implicit_target], flags, effect_count) in rows {
            let expected = SpellRow {
                name,
                icon,
                subtext,
                school_mask,
                implicit_target,
                flags,
                effect_count,
            };
            assert_eq!(FIXTURE.row(id), Some(expected), "spell {id}");
        }
    }

    #[test]
    fn each_flag_is_one_attribute() {
        let has = |id, flag| FIXTURE.row(id).unwrap().has(flag);
        assert!(has(300, SpellFlag::Passive) && !has(300, SpellFlag::TradeSpell));
        assert!(has(70000, SpellFlag::TradeSpell) && !has(70000, SpellFlag::Passive));
        assert!(has(20, SpellFlag::RangedAutoAttack) && !has(20, SpellFlag::Passive));
        assert!(has(4, SpellFlag::CorpseAlly) && !has(4, SpellFlag::CorpseEnemy));
        assert!(has(20, SpellFlag::CorpseEnemy) && has(20, SpellFlag::DeadUnit));
        assert!(has(70000, SpellFlag::AllowsDeadTarget) && !has(300, SpellFlag::AllowsDeadTarget));
        assert!(has(300, SpellFlag::FriendlyUnit) && !has(20, SpellFlag::FriendlyUnit));
        assert!(has(7, SpellFlag::EnemyUnit) && !has(300, SpellFlag::EnemyUnit));
        assert!(has(300, SpellFlag::AnyUnit) && !has(7, SpellFlag::AnyUnit));
        assert!(has(7, SpellFlag::Harmful) && !has(300, SpellFlag::Harmful));
        assert!(has(300, SpellFlag::Helpful) && !has(7, SpellFlag::Helpful));
        assert!(has(7, SpellFlag::HarmfulAction) && !has(300, SpellFlag::HarmfulAction));
        assert!(has(300, SpellFlag::FriendlyAction) && !has(7, SpellFlag::FriendlyAction));
        assert!(has(20, SpellFlag::AttackAction) && !has(7, SpellFlag::AttackAction));
        assert!(has(7, SpellFlag::Item) && !has(44511, SpellFlag::Item));
        assert!(has(44511, SpellFlag::ItemId) && !has(7, SpellFlag::ItemId));
        assert!(has(44511, SpellFlag::NotFoundByName) && !has(7, SpellFlag::NotFoundByName));
        assert!(has(20, SpellFlag::AutoRepeat) && !has(7, SpellFlag::AutoRepeat));
    }

    #[test]
    fn a_missing_spell_has_no_row() {
        for id in [0, 5, 299, 70001, u32::MAX] {
            assert_eq!(FIXTURE.row(id), None, "spell {id}");
        }
    }

    /// The committed table of the active client.
    #[cfg(any(
        feature = "profile-retail",
        feature = "client-ptr",
        feature = "client-wowforever",
        feature = "client-mists",
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    mod client {
        use super::*;

        const PROVENANCE: &str = if cfg!(feature = "client-ptr") {
            include_str!("../data/blizzard/spells_ptr.provenance.json")
        } else if cfg!(feature = "client-wowforever") {
            include_str!("../data/blizzard/spells_wowforever.provenance.json")
        } else if cfg!(feature = "client-mists") {
            include_str!("../data/blizzard/spells_mists.provenance.json")
        } else if cfg!(feature = "client-wrath") {
            include_str!("../data/blizzard/spells_wrath.provenance.json")
        } else if cfg!(any(feature = "client-era", feature = "client-anniversary")) {
            include_str!("../data/blizzard/spells_era.provenance.json")
        } else {
            include_str!("../data/blizzard/spells_retail.provenance.json")
        };

        /// The number after `"key": ` in the provenance file.
        fn provenance_number(key: &str) -> usize {
            let (_, rest) = PROVENANCE.split_once(&format!("\"{key}\": ")).unwrap();
            let digits = rest.split(|c: char| !c.is_ascii_digit()).next();
            digits.unwrap().parse().unwrap()
        }

        fn spell_ids() -> Vec<u32> {
            let table = client_table();
            (0..table.spell_count())
                .map(|index| table.u32_at(HEADER_BYTES + index * WORD_BYTES))
                .collect()
        }

        #[test]
        fn the_table_has_its_first_and_its_common_spells() {
            assert_eq!(client_table().row(1).unwrap().name, "Word of Recall (OLD)");
            let fireball = client_table().row(133).unwrap();
            assert_eq!((fireball.name, fireball.icon), ("Fireball", 135812));
            assert_eq!((fireball.school_mask, fireball.implicit_target), (4, 6));
            assert_eq!(client_table().row(u32::MAX), None);
        }

        /// A search needs ascending IDs, and the generator counts what the reader finds.
        #[test]
        fn the_reader_finds_each_spell_of_the_generator() {
            let ids = spell_ids();
            assert_eq!(ids.len(), provenance_number("spells"));
            assert!(ids.is_sorted_by(|left, right| left < right));
            let rows = ids.iter().map(|&id| client_table().row(id).unwrap());
            let (mut without_name, mut without_icon) = (0, 0);
            let (mut with_subtext, mut passive) = (0, 0);
            let (mut harmful, mut helpful, mut auto_repeat) = (0, 0, 0);
            for row in rows {
                without_name += usize::from(row.name.is_empty());
                without_icon += usize::from(row.icon == 0);
                with_subtext += usize::from(!row.subtext.is_empty());
                passive += usize::from(row.has(SpellFlag::Passive));
                harmful += usize::from(row.has(SpellFlag::Harmful));
                helpful += usize::from(row.has(SpellFlag::Helpful));
                auto_repeat += usize::from(row.has(SpellFlag::AutoRepeat));
            }
            assert_eq!(without_name, provenance_number("without_name"));
            assert_eq!(without_icon, provenance_number("without_icon"));
            assert_eq!(with_subtext, provenance_number("with_subtext"));
            assert_eq!(passive, provenance_number("passive"));
            assert_eq!(harmful, provenance_number("harmful"));
            assert_eq!(helpful, provenance_number("helpful"));
            assert_eq!(auto_repeat, provenance_number("auto_repeat"));
        }
    }
}
