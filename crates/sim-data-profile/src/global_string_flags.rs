//! `GlobalStrings.Flags & 3` of the active client's table: 1 = Game, 2 = Glue.
//!
//! The data files list only the names whose bits are not 1; regenerate them with
//! `tools/gen_global_strings_flags.py`. Wrath and the historical Retail epochs
//! have no flags.

use std::collections::HashMap;
use std::sync::LazyLock;

#[cfg(all(feature = "retail-12-1-5", not(feature = "client-ptr")))]
const DATA: Option<&str> = Some(include_str!(
    "../data/blizzard/global_strings_flags/retail.tsv"
));
#[cfg(feature = "client-ptr")]
const DATA: Option<&str> = Some(include_str!(
    "../data/blizzard/global_strings_flags/ptr.tsv"
));
#[cfg(feature = "client-wowforever")]
const DATA: Option<&str> = Some(include_str!(
    "../data/blizzard/global_strings_flags/wowforever.tsv"
));
#[cfg(feature = "client-mists")]
const DATA: Option<&str> = Some(include_str!(
    "../data/blizzard/global_strings_flags/mists.tsv"
));
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
const DATA: Option<&str> = Some(include_str!(
    "../data/blizzard/global_strings_flags/era.tsv"
));
#[cfg(not(any(
    feature = "retail-12-1-5",
    feature = "client-ptr",
    feature = "client-wowforever",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
)))]
const DATA: Option<&str> = None;

static EXCEPTIONS: LazyLock<Option<HashMap<&str, u8>>> = LazyLock::new(|| DATA.map(parse));

fn rows(data: &str) -> impl Iterator<Item = &str> {
    data.lines().filter(|line| !line.starts_with('#'))
}

fn parse(data: &'static str) -> HashMap<&'static str, u8> {
    rows(data)
        .map(|row| {
            let (name, bits) = row.split_once('\t').expect("flags row is NAME<tab>bits");
            (name, bits.parse().expect("flags bits are a number"))
        })
        .collect()
}

/// Whether the active client's table has flags.
pub fn has_flags() -> bool {
    DATA.is_some()
}

/// Screen bits of one GlobalStrings row; `None` where the table has no flags.
pub fn flags_of(name: &str) -> Option<u8> {
    let exceptions = EXCEPTIONS.as_ref()?;
    Some(exceptions.get(name).copied().unwrap_or(1))
}

#[cfg(all(test, not(feature = "client-wrath")))]
mod tests {
    use super::*;

    #[test]
    fn every_flags_row_names_one_global_string() {
        let data = DATA.unwrap();
        let parsed = parse(data);
        assert_eq!(parsed.len(), rows(data).count(), "duplicate flags row");
        for (name, bits) in parsed {
            assert!(
                crate::global_strings::GLOBAL_STRINGS.contains_key(name),
                "{name}"
            );
            assert!(matches!(bits, 0 | 2 | 3), "{name}: {bits}");
        }
    }
}
