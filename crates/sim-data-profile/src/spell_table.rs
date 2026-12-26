//! The name and the icon of each spell of the active client, written by
//! `tools/gen_spell_table.py`. That file has the layout. Lookups search the bytes; nothing is
//! loaded at start.

const HEADER_BYTES: usize = 8;
const WORD_BYTES: usize = 4;
const ICON_INDEX_BYTES: usize = 2;

#[cfg(all(feature = "profile-retail", not(feature = "client-ptr")))]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/spells_retail.bin");
#[cfg(feature = "client-ptr")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/spells_ptr.bin");
#[cfg(feature = "client-wowforever")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/spells_wowforever.bin");
#[cfg(feature = "client-mists")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/spells_mists.bin");
#[cfg(feature = "client-wrath")]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/spells_wrath.bin");
// The Anniversary client is the same 1.15.9 product and build as Era.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
static CLIENT_BYTES: &[u8] = include_bytes!("../data/spells_era.bin");

/// Icon 0: the client has none for the spell. The name can be empty.
#[derive(Debug, PartialEq, Eq)]
pub struct SpellRow {
    pub name: &'static str,
    pub icon: u32,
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
        let names = icon_indexes + spells * ICON_INDEX_BYTES;
        let icon = self.u16_at(icon_indexes + index * ICON_INDEX_BYTES);
        Some(SpellRow {
            name: self.name(names + self.u32_at(offsets + index * WORD_BYTES) as usize),
            icon: self.u32_at(icons + usize::from(icon) * WORD_BYTES),
        })
    }

    /// The name from the byte offset to the next zero byte.
    fn name(self, start: usize) -> &'static str {
        let name = std::ffi::CStr::from_bytes_until_nul(&self.bytes[start..]);
        name.expect("a zero byte ends each spell name")
            .to_str()
            .expect("spell names are UTF-8")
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

    fn row(name: &'static str, icon: u32) -> Option<SpellRow> {
        Some(SpellRow { name, icon })
    }

    #[test]
    fn a_row_has_the_name_and_the_icon_of_the_generator() {
        assert_eq!(FIXTURE.row(4), row("No Misc Row", 0));
        assert_eq!(FIXTURE.row(7), row("Fireball", 135812));
        assert_eq!(FIXTURE.row(20), row("", 136243));
        assert_eq!(FIXTURE.row(300), row("Fireball", 11));
        assert_eq!(FIXTURE.row(44511), row("No Icon", 0));
        assert_eq!(FIXTURE.row(70000), row("Épée", 135812));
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
            include_str!("../data/spells_ptr.provenance.json")
        } else if cfg!(feature = "client-wowforever") {
            include_str!("../data/spells_wowforever.provenance.json")
        } else if cfg!(feature = "client-mists") {
            include_str!("../data/spells_mists.provenance.json")
        } else if cfg!(feature = "client-wrath") {
            include_str!("../data/spells_wrath.provenance.json")
        } else if cfg!(any(feature = "client-era", feature = "client-anniversary")) {
            include_str!("../data/spells_era.provenance.json")
        } else {
            include_str!("../data/spells_retail.provenance.json")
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
            assert_eq!(client_table().row(133), row("Fireball", 135812));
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
            for row in rows {
                without_name += usize::from(row.name.is_empty());
                without_icon += usize::from(row.icon == 0);
            }
            assert_eq!(without_name, provenance_number("without_name"));
            assert_eq!(without_icon, provenance_number("without_icon"));
        }
    }
}
