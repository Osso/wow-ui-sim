//! The skill lines of the professions and the ranks of the character in them.
//!
//! Every profession query reads its rank with `line_rank`. See `docs/specs/client-item-tables.md`.

use super::{PROFESSIONS, ProfessionInfo};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::state_types::crafting::CraftingState;
use sim_data::profession_spec_reminders::SKILL_LINES;

/// INFERRED: these clients open a profession with the line of one expansion. The Forever window
/// shows the base line.
pub const SELECTS_CHILD_LINES: bool = matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr);

/// (line, base line, name) of the `SkillLine` table of Forever, build 1.60.1.70707.
const FOREVER_CHILD_LINES: [(i32, i32, &str); 2] =
    [(2938, 164, "Blacksmithing"), (2946, 186, "Mining")];

/// A profession, or its line for one expansion.
#[derive(Clone, Copy)]
pub struct ProfessionLine {
    pub base: &'static ProfessionInfo,
    pub id: i32,
    pub name: &'static str,
}

impl ProfessionLine {
    pub fn of_base(base: &'static ProfessionInfo) -> Self {
        Self {
            base,
            id: base.skill_line_id,
            name: base.name,
        }
    }

    /// The profession of the line of an expansion.
    pub fn parent(&self) -> Option<&'static ProfessionInfo> {
        (self.id != self.base.skill_line_id).then_some(self.base)
    }

    /// `Khaz Algar` for the line `Khaz Algar Blacksmithing`; empty for a profession. This is the
    /// string of `SkillLine.ExpansionNameSharedStringID`, also for the line `Blacksmithing` of
    /// Forever.
    pub fn expansion_name(&self) -> &'static str {
        if self.parent().is_none() {
            return "";
        }
        let expansion = self.name.strip_suffix(self.base.name).unwrap_or(self.name);
        match expansion.trim_end() {
            "" => self.name,
            expansion => expansion,
        }
    }
}

/// The lines of the expansions, newest first. Empty on a client with one line for a profession.
pub fn child_lines(base: &'static ProfessionInfo) -> Vec<ProfessionLine> {
    let line = |id, name| ProfessionLine { base, id, name };
    let parent = base.skill_line_id;
    match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => SKILL_LINES
            .iter()
            .filter(|row| row.parent_id as i32 == parent)
            .map(|row| line(row.id as i32, row.name))
            .collect(),
        ClientProfile::WowForever => FOREVER_CHILD_LINES
            .iter()
            .filter(|row| row.1 == parent)
            .map(|row| line(row.0, row.2))
            .collect(),
        _ => Vec::new(),
    }
}

pub fn find_line(id: i32) -> Option<ProfessionLine> {
    PROFESSIONS.iter().find_map(|base| {
        std::iter::once(ProfessionLine::of_base(base))
            .chain(child_lines(base))
            .find(|line| line.id == id)
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineRank {
    pub current: i32,
    pub maximum: i32,
}

/// (line, rank, maximum) of the new character: simulator state, no client data.
const START_RANKS: &[(i32, i32, i32)] = &[
    // Blacksmithing on Retail and PTR.
    (2907, 80, 100),
    (2872, 60, 100),
    (2822, 90, 100),
    (2751, 50, 100),
    (2437, 100, 175),
    (2454, 45, 100),
    (2472, 60, 100),
    (2473, 75, 75),
    (2474, 75, 75),
    (2475, 75, 75),
    (2476, 75, 75),
    (2477, 300, 300),
    // Mining on Retail and PTR.
    (2916, 90, 100),
    (2881, 60, 100),
    (2833, 90, 100),
    (2761, 50, 100),
    (2565, 100, 175),
    (2566, 45, 100),
    (2567, 60, 100),
    (2568, 75, 75),
    (2569, 75, 75),
    (2570, 75, 75),
    (2571, 75, 75),
    (2572, 300, 300),
    // Forever.
    (2938, 80, 100),
    (2946, 90, 100),
    // Mining on the Classic clients.
    (186, 90, 150),
];

/// The other professions of the Classic clients: a journeyman.
const JOURNEYMAN: LineRank = LineRank {
    current: 80,
    maximum: 150,
};

fn own_rank(crafting: &CraftingState, id: i32) -> LineRank {
    if let Some(rank) = crafting.skill_ranks.get(&id) {
        return *rank;
    }
    START_RANKS
        .iter()
        .find(|row| row.0 == id)
        .map_or(JOURNEYMAN, |&(_, current, maximum)| LineRank {
            current,
            maximum,
        })
}

/// The newest line of an expansion that the character has learned.
pub fn newest_known_child(
    crafting: &CraftingState,
    base: &'static ProfessionInfo,
) -> Option<ProfessionLine> {
    let mut lines = child_lines(base).into_iter();
    lines.find(|line| own_rank(crafting, line.id).current > 0)
}

/// The rank of the character in a line. INFERRED: a profession with lines for expansions has the
/// rank of the newest one that the character knows.
pub fn line_rank(crafting: &CraftingState, id: i32) -> LineRank {
    let child = PROFESSIONS
        .iter()
        .find(|base| base.skill_line_id == id)
        .and_then(|base| newest_known_child(crafting, base));
    own_rank(crafting, child.map_or(id, |line| line.id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_of_an_expansion_has_a_start_rank() {
        for line in PROFESSIONS.iter().flat_map(child_lines) {
            assert!(
                START_RANKS.iter().any(|row| row.0 == line.id),
                "{}",
                line.id
            );
            assert_eq!(find_line(line.id).map(|found| found.name), Some(line.name));
            assert!(!line.expansion_name().is_empty());
        }
    }

    #[test]
    fn a_profession_follows_its_newest_known_line() {
        let mut crafting = CraftingState::default();
        let lines = child_lines(&PROFESSIONS[0]);
        let [newest, older, ..] = lines.as_slice() else {
            return;
        };
        let unlearned = LineRank {
            current: 0,
            maximum: 0,
        };
        crafting.skill_ranks.insert(newest.id, unlearned);
        assert_eq!(line_rank(&crafting, 164), line_rank(&crafting, older.id));
        assert_eq!(line_rank(&crafting, newest.id), unlearned);
    }
}
