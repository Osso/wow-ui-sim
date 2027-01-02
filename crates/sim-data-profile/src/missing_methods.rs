//! Native widget methods that an object of the simulator is known not to have.
//!
//! `data/project/missing_methods/<client>.txt` has the rows of `tests/method_diff_coverage.rs`.
//! `data/project/widget_method_corrections.tsv` has methods that the wowless data gives to a type
//! but the supported client build does not have. Wrath has no lists.

use crate::native_widget::NativeWidget;
use crate::widget_methods::WIDGETS;
use std::collections::{BTreeMap, BTreeSet};

const CORRECTIONS: &str = include_str!("../data/project/widget_method_corrections.tsv");

/// The profile name in the corrections, and the rows of the active client.
#[cfg(feature = "profile-retail")]
const LISTS: (&str, &str) = (
    "retail",
    include_str!("../data/project/missing_methods/retail.txt"),
);
#[cfg(feature = "client-ptr")]
const LISTS: (&str, &str) = (
    "ptr",
    include_str!("../data/project/missing_methods/ptr.txt"),
);
#[cfg(feature = "client-wowforever")]
const LISTS: (&str, &str) = (
    "wowforever",
    include_str!("../data/project/missing_methods/wowforever.txt"),
);
#[cfg(feature = "client-mists")]
const LISTS: (&str, &str) = (
    "mists",
    include_str!("../data/project/missing_methods/mists.txt"),
);
#[cfg(feature = "client-era")]
const LISTS: (&str, &str) = (
    "era",
    include_str!("../data/project/missing_methods/era.txt"),
);
// Anniversary uses the native lists of Era.
#[cfg(feature = "client-anniversary")]
const LISTS: (&str, &str) = (
    "era",
    include_str!("../data/project/missing_methods/anniversary.txt"),
);
#[cfg(not(any(
    feature = "profile-retail",
    feature = "client-ptr",
    feature = "client-wowforever",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
)))]
const LISTS: (&str, &str) = ("", "");

/// The `Type:Method` rows of native methods that the simulator does not have.
pub fn known_rows() -> impl Iterator<Item = &'static str> {
    LISTS.1.lines()
}

/// Each type with the methods that the wowless data lists and its objects do not have.
pub fn absent_from_objects() -> BTreeMap<&'static str, BTreeSet<&'static str>> {
    let mut absent: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
    for row in known_rows() {
        let (widget, method) = row.split_once(':').expect("a row is Type:Method");
        absent.entry(widget).or_default().insert(method);
    }
    for (corrected, method) in corrections() {
        for widget in WIDGETS.iter().filter(|widget| inherits(widget, corrected)) {
            absent.entry(widget.name).or_default().insert(method);
        }
    }
    absent
}

fn corrections() -> impl Iterator<Item = (&'static str, &'static str)> {
    CORRECTIONS.lines().skip(1).filter_map(|line| {
        let mut fields = line.split('\t');
        let profile = fields.next()?;
        let row = (fields.next()?, fields.next()?);
        (profile == LISTS.0).then_some(row)
    })
}

fn inherits(widget: &NativeWidget, name: &str) -> bool {
    widget.name == name
        || widget
            .parents
            .iter()
            .filter_map(|parent| NativeWidget::find(parent))
            .any(|parent| inherits(parent, name))
}

#[cfg(all(test, feature = "profile-retail"))]
mod tests {
    use super::absent_from_objects;

    #[test]
    fn a_correction_applies_to_each_type_that_inherits_the_corrected_type() {
        let absent = absent_from_objects();
        assert!(absent["Button"].contains("FocusEnter"));
        assert!(absent["Minimap"].contains("SetUsingSoftCursor"));
        assert!(!absent["Button"].contains("SetUsingSoftCursor"));
    }
}
