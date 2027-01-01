/// Whether the lowercase text is a unit token, also one without a unit. INFERRED: the tokens of the
/// unit filter, the soft targets, `cursor` (a macro names it) and `target` after a token.
pub fn is_unit_token(text: &str) -> bool {
    is_valid_unit_filter(text)
        || matches!(
            text,
            "cursor"
                | "questnpc"
                | "softenemy"
                | "softfriend"
                | "softinteract"
                | "anyenemy"
                | "anyfriend"
        )
        || text.strip_suffix("target").is_some_and(is_unit_token)
}

pub fn is_valid_unit_filter(unit: &str) -> bool {
    #[cfg(feature = "client-mists")]
    if matches!(unit, "boss6" | "boss7" | "boss8") {
        return false;
    }

    // `targettarget` and `focustarget` are the only compound tokens that are
    // proven native (VERIFIED, Mists 70631 and Retail 70688).
    matches!(
        unit,
        "player"
            | "pet"
            | "vehicle"
            | "target"
            | "focus"
            | "mouseover"
            | "npc"
            | "none"
            | "targettarget"
            | "focustarget"
    ) || has_numbered_unit_prefix(unit)
}

fn has_numbered_unit_prefix(unit: &str) -> bool {
    const PREFIXES: &[&str] = &[
        "party",
        "partypet",
        "raid",
        "raidpet",
        "boss",
        "arena",
        "arenapet",
        "nameplate",
    ];
    PREFIXES
        .iter()
        .any(|prefix| has_numeric_suffix(unit, prefix))
}

fn has_numeric_suffix(unit: &str, prefix: &str) -> bool {
    let Some(suffix) = unit.strip_prefix(prefix) else {
        return false;
    };
    !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit())
}
