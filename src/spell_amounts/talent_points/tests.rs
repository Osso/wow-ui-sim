use super::*;

/// The points of definition 134447 of Forever, and points with an equal rank as in 107449 of Retail.
#[test]
fn a_line_holds_its_ends() {
    let points = [(1.0, 3.0), (2.0, 6.0), (4.0, 12.0)];
    let at = |rank| curve_value("0", &points, rank);
    assert_eq!(
        [0.0, 1.0, 2.0, 3.0, 4.0, 5.0].map(at),
        [3.0, 3.0, 6.0, 9.0, 12.0, 12.0]
    );
    let equal = [(1.0, 10.0), (1.0, 15.0), (2.0, 30.0)];
    assert_eq!(curve_value("0", &equal, 1.0), 15.0);
}

/// Answer 441: 197/99 and 392/99. Behind the last point the value goes down again.
#[test]
fn a_bezier_curve_does_not_hold_its_end() {
    let points = [(0.0, 0.0), (0.0, 99.0), (99.0, 99.0)];
    let at = |rank| curve_value("2", &points, rank);
    for (rank, expected) in [(0.0, 0.0), (1.0, 197.0 / 99.0), (2.0, 392.0 / 99.0)] {
        assert!((at(rank) - expected).abs() < 1e-5, "{rank}: {}", at(rank));
    }
    assert_eq!(at(99.0), 99.0);
    assert!(at(100.0) < 99.0);
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_row_sets_or_multiplies_an_amount() {
    assert_eq!(change(107_442, 2, 1), Some(Change::Set(0.0)));
    assert_eq!(change(107_442, 2, 2), Some(Change::Set(100.0)));
    assert_eq!(change(107_442, 1, 2), None);
    assert_eq!(change(85_239, 1, 2), Some(Change::Multiply(2.0)));
    // Points only at the ranks 0 and 2.
    assert_eq!(change(117_325, 1, 1), Some(Change::Multiply(1.5)));
}

#[cfg(feature = "client-wowforever")]
#[test]
fn a_row_sets_an_amount() {
    assert_eq!(change(134_447, 1, 2), Some(Change::Set(6.0)));
    assert_eq!(change(134_447, 2, 2), None);
}

/// Each row of the file can be read.
#[test]
fn all_rows_have_a_change() {
    for row in TALENT_POINTS.lines() {
        let (key, _) = row.split_once('\t').expect("key");
        let Some(AmountKey::Effect(definition, effect)) = AmountKey::parse(key) else {
            panic!("{row}");
        };
        assert!(change(definition, effect, 1).is_some(), "{row}");
    }
    let has_talents = crate::client_profile::ACTIVE.shares_retail_12_api();
    assert_eq!(!TALENT_POINTS.is_empty(), has_talents);
}
