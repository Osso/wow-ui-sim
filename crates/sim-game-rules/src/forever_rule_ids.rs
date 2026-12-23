//! Game rule ids that the Forever client accepts.

/// Inclusive ranges, VERIFIED on Forever 1.60.1.70707 (item 73, addendum).
const ACCEPTED: &[(i32, i32)] = &[
    (1, 5),
    (7, 14),
    (16, 23),
    (25, 94),
    (98, 109),
    (112, 116),
    (119, 119),
    (129, 133),
    (135, 135),
    (137, 137),
    (139, 140),
    (142, 142),
    (145, 151),
    (153, 157),
    (159, 165),
    (169, 169),
    (172, 174),
    (177, 177),
    (180, 182),
    (190, 190),
    (195, 195),
    (197, 197),
    (199, 200),
    (206, 206),
    (209, 209),
    (211, 211),
    (213, 214),
    (216, 216),
    (228, 228),
    (237, 237),
    (241, 244),
    (247, 247),
    (249, 249),
    (251, 253),
    (255, 255),
];

pub fn forever_accepts_rule_id(id: i32) -> bool {
    ACCEPTED
        .iter()
        .any(|&(first, last)| (first..=last).contains(&id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forever_accepts_169_rule_ids() {
        let accepted = (-1..=300).filter(|&id| forever_accepts_rule_id(id)).count();
        assert_eq!(accepted, 169);
        for id in [1, 89, 90, 112, 174, 177, 180, 181, 182, 190, 255] {
            assert!(forever_accepts_rule_id(id), "{id}");
        }
        for id in [
            i32::MIN,
            0,
            6,
            15,
            24,
            95,
            111,
            189,
            191,
            254,
            256,
            i32::MAX,
        ] {
            assert!(!forever_accepts_rule_id(id), "{id}");
        }
    }
}
