//! Talent tooltip text and chat link.

use super::{ClassicTalentState, Ranks, catalog};

/// Name, rank, the current rank text and the next rank text.
pub(crate) fn tooltip_lines(
    talents: &ClassicTalentState,
    group: u32,
    talent_id: u32,
) -> Option<Vec<String>> {
    let (_, talent) = catalog::find_talent(talent_id)?;
    let rank = talents.rank(group, talent_id, Ranks::Preview);
    let mut lines = vec![
        talent.name.to_string(),
        format!("Rank {rank}/{}", talent.max_rank()),
    ];
    lines.extend(talent.description(rank.max(1)));
    if rank > 0 && rank < talent.max_rank() {
        lines.push("Next rank:".to_string());
        lines.extend(talent.description(rank + 1));
    }
    Some(lines)
}

/// Legacy talent chat link; the second field is the zero-based learned rank.
pub(crate) fn talent_link(
    talents: &ClassicTalentState,
    group: u32,
    talent_id: u32,
) -> Option<String> {
    let (_, talent) = catalog::find_talent(talent_id)?;
    let rank = i64::from(talents.rank(group, talent_id, Ranks::Learned)) - 1;
    Some(format!(
        "|cff4e96f7|Htalent:{talent_id}:{rank}|h[{}]|h|r",
        talent.name
    ))
}
