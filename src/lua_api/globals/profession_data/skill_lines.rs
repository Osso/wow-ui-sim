//! The skill lines of the professions and the ranks of the character in them.
//!
//! Every profession query reads its rank with `line_rank`. See `docs/specs/client-item-tables.md`.

use super::{PROFESSIONS, ProfessionInfo, flagged_category, learned_recipe_lines};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::state_types::crafting::CraftingState;
use std::cmp::Reverse;
use std::sync::LazyLock;

/// A `SkillLine` record of category 11: a profession, or its line for one expansion.
struct SkillLineRow {
    id: i32,
    parent_id: i32,
    tier: i32,
    name: &'static str,
}

/// The records of category 11 in record order. PTR has the Retail table (INFERRED). Empty on the
/// clients without lines for expansions.
static PROFESSION_ROWS: LazyLock<Vec<SkillLineRow>> = LazyLock::new(|| {
    let table = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => {
            include_str!("../../../../data/skill_lines/retail.tsv")
        }
        ClientProfile::WowForever => include_str!("../../../../data/skill_lines/wowforever.tsv"),
        _ => "",
    };
    let rows = table.lines().filter(|row| !row.starts_with('#'));
    rows.map(parse_row).collect()
});

fn parse_row(row: &'static str) -> SkillLineRow {
    let fields: Vec<&'static str> = row.split('\t').collect();
    let [id, parent_id, tier, name] = fields[..] else {
        panic!("skill line row: {row}");
    };
    let number = |text: &str| -> i32 { text.parse().expect("skill line number") };
    SkillLineRow {
        id: number(id),
        parent_id: number(parent_id),
        tier: number(tier),
        name,
    }
}

/// All lines of `GetAllProfessionTradeSkillLines`, also those the character has not learned.
///
/// VERIFIED on Retail and Forever (clean-room answer 165): the records of category 11 without
/// another filter. INFERRED: the record order. Empty on the other clients.
pub fn all_line_ids() -> Vec<i32> {
    PROFESSION_ROWS.iter().map(|row| row.id).collect()
}

/// The name of a line, also of a profession that the simulator has no recipes for.
pub fn line_name(id: i32) -> Option<&'static str> {
    let row = PROFESSION_ROWS.iter().find(|row| row.id == id);
    row.map(|row| row.name)
        .or_else(|| find_line(id).map(|line| line.name))
}

/// The professions whose lines for expansions have rows in `CraftingOrder`: Blacksmithing,
/// Leatherworking, Alchemy, Tailoring, Engineering, Enchanting, Jewelcrafting and Inscription.
/// VERIFIED on Retail (answer 656, Q10), INFERRED on PTR. Forever has no such table.
const ORDER_PROFESSIONS: &[i32] = &[164, 165, 171, 197, 202, 333, 755, 773];

pub fn has_crafting_orders(line_id: i32) -> bool {
    matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr)
        && PROFESSION_ROWS
            .iter()
            .any(|row| row.id == line_id && ORDER_PROFESSIONS.contains(&row.parent_id))
}

/// A profession, or its line for one expansion.
#[derive(Clone, Copy)]
pub struct ProfessionLine {
    pub base: &'static ProfessionInfo,
    pub id: i32,
    pub name: &'static str,
    /// `SkillLine.ParentTierIndex`: 0 for a profession, higher for a newer expansion.
    pub tier: i32,
}

impl ProfessionLine {
    pub fn of_base(base: &'static ProfessionInfo) -> Self {
        Self {
            base,
            id: base.skill_line_id,
            name: base.name,
            tier: 0,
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
    let mut lines: Vec<ProfessionLine> = PROFESSION_ROWS
        .iter()
        .filter(|row| row.parent_id == base.skill_line_id)
        .map(|row| ProfessionLine {
            base,
            id: row.id,
            name: row.name,
            tier: row.tier,
        })
        .collect();
    lines.sort_by_key(|line| Reverse(line.tier));
    lines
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

/// The line that gives a profession its rank and its last name in `GetProfessionInfo`.
///
/// VERIFIED on Retail and Forever (clean-room answer 159, A.1): the first line with a rank stays,
/// unless its tier is less than the tier of the profession, which is 0 here. This is not a search for
/// the newest line. INFERRED: the native order of the lines is the order of `child_lines`, newest first.
pub fn ranked_child(
    crafting: &CraftingState,
    base: &'static ProfessionInfo,
) -> Option<ProfessionLine> {
    known_child_lines(crafting, base).next()
}

fn known_child_lines(
    crafting: &CraftingState,
    base: &'static ProfessionInfo,
) -> impl Iterator<Item = ProfessionLine> {
    let lines = child_lines(base).into_iter();
    lines.filter(move |line| own_rank(crafting, line.id).current > 0)
}

/// The lines that `GetChildProfessionInfos` lists. VERIFIED on Forever (clean-room answer 233, b):
/// a line with rank 0 is left out. INFERRED: the other clients list each line.
pub fn listed_child_lines(
    crafting: &CraftingState,
    base: &'static ProfessionInfo,
) -> Vec<ProfessionLine> {
    if cfg!(feature = "client-wowforever") {
        known_child_lines(crafting, base).collect()
    } else {
        child_lines(base)
    }
}

/// The profession and its lines for expansions that have a rank. VERIFIED on Retail (clean-room
/// answer 166): the category list starts from these lines.
pub fn learned_line_ids(crafting: &CraftingState, base: &'static ProfessionInfo) -> Vec<i32> {
    let children = known_child_lines(crafting, base).map(|line| line.id);
    std::iter::once(base.skill_line_id)
        .filter(|&id| line_rank(crafting, id).current > 0)
        .chain(children)
        .collect()
}

/// The child line of a profession that is opened, or `None` without a candidate.
///
/// VERIFIED on Retail and Forever, INFERRED on PTR (clean-room answers 232 and 233, d): a candidate
/// has a tier above 0 and a learned recipe, or a rank and a first category with the progress bar
/// flag. The saved line wins if it is a candidate, else the first line with the highest tier.
pub fn opened_child(
    crafting: &CraftingState,
    base: &'static ProfessionInfo,
) -> Option<ProfessionLine> {
    let recipe_lines = learned_recipe_lines(crafting);
    let is_candidate = |line: &ProfessionLine| {
        recipe_lines.contains(&line.id)
            || (own_rank(crafting, line.id).current > 0 && flagged_category(line.id).is_some())
    };
    let candidates: Vec<ProfessionLine> = child_lines(base)
        .into_iter()
        .filter(|line| line.tier > 0 && is_candidate(line))
        .collect();
    let saved = crafting.saved_child_lines.get(&base.skill_line_id);
    let saved = candidates.iter().find(|line| Some(&line.id) == saved);
    saved.copied().or_else(|| {
        candidates
            .into_iter()
            .reduce(|kept, line| if line.tier > kept.tier { line } else { kept })
    })
}

/// The rank of the character in a line. A profession has the rank of its `ranked_child`.
pub fn line_rank(crafting: &CraftingState, id: i32) -> LineRank {
    let child = PROFESSIONS
        .iter()
        .find(|base| base.skill_line_id == id)
        .and_then(|base| ranked_child(crafting, base));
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
    fn a_profession_follows_its_first_line_with_a_rank() {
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
