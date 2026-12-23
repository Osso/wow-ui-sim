//! Wrath consumers listen to the roster events from before Mists, not `GROUP_ROSTER_UPDATE`.

/// Events that follow `event`. INFERRED: both roster events follow each group change.
pub(crate) fn followers(event: &str) -> &'static [&'static str] {
    match event {
        "GROUP_ROSTER_UPDATE" => &["PARTY_MEMBERS_CHANGED", "RAID_ROSTER_UPDATE"],
        _ => &[],
    }
}
