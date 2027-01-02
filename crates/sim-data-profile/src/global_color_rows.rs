//! The GlobalColor rows that `|cn` markup names on the selected client.

/// Row names of the item qualities 0..=8.
pub const QUALITY_COLOR_TAGS: [&str; 9] = [
    "ITEM_POOR_COLOR",
    "ITEM_STANDARD_COLOR",
    "ITEM_GOOD_COLOR",
    "ITEM_SUPERIOR_COLOR",
    "ITEM_EPIC_COLOR",
    "ITEM_LEGENDARY_COLOR",
    "ITEM_ARTIFACT_COLOR",
    "ITEM_SCALING_STAT_COLOR",
    "ITEM_WOW_TOKEN_COLOR",
];

/// Wrath 3.3.5a has no GlobalColor rows here.
pub const CLIENT_HAS_COLOR_ROWS: bool = !cfg!(feature = "client-wrath");

/// Packed `AARRGGBB` word of the row `name`, case-sensitive. The first row of a
/// name counts.
pub fn global_color_word(name: &str) -> Option<u32> {
    static ROWS: std::sync::LazyLock<std::collections::HashMap<&'static str, u32>> =
        std::sync::LazyLock::new(|| {
            let mut rows = std::collections::HashMap::new();
            for (name, word) in client_rows() {
                rows.entry(name).or_insert(word);
            }
            rows
        });
    ROWS.get(name).copied()
}

#[cfg(not(feature = "client-wowforever"))]
fn client_rows() -> impl Iterator<Item = (&'static str, u32)> {
    crate::global_colors::GLOBAL_COLORS
        .iter()
        .map(|row| (row.base_tag, row.packed_color))
}

#[cfg(feature = "client-wowforever")]
fn client_rows() -> impl Iterator<Item = (&'static str, u32)> {
    include_str!("../../../data/blizzard/db2/wowforever-1.60.1.70707/GlobalColor.tsv")
        .lines()
        .skip(1)
        .map(|row| {
            let mut fields = row.split('\t').skip(1);
            let name = fields.next().expect("GlobalColor name");
            let word = fields.next().expect("GlobalColor word");
            (name, word.parse().expect("valid GlobalColor word"))
        })
}
