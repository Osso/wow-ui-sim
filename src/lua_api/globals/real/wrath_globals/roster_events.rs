//! Client 3.3.5a has the roster events from before Mists and no `GROUP_ROSTER_UPDATE`.

/// The events that Wrath sends in place of `event`. INFERRED: both follow each group change.
pub(crate) fn replacements(event: &str) -> Option<&'static [&'static str]> {
    (event == "GROUP_ROSTER_UPDATE").then_some(&["PARTY_MEMBERS_CHANGED", "RAID_ROSTER_UPDATE"])
}
