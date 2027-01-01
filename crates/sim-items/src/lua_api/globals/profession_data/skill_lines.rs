//! The skill lines of the professions and the ranks of the character in them.
//!
//! Every profession query reads its rank with `line_rank`. See `docs/specs/client-item-tables.md`.

use super::ProfessionInfo;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::state_types::crafting::CraftingState;
pub use sim_base::lua_api::globals::profession_data::skill_lines::LineRank;
use sim_base::lua_api::globals::profession_data::skill_lines::PROFESSION_ROWS;
pub use sim_base::lua_api::globals::profession_data::skill_lines::ProfessionLine;
pub use sim_base::lua_api::globals::profession_data::skill_lines::child_lines;
pub use sim_base::lua_api::globals::profession_data::skill_lines::find_line;
use sim_base::lua_api::globals::profession_data::skill_lines::known_child_lines;
pub use sim_base::lua_api::globals::profession_data::skill_lines::line_rank;
pub use sim_base::lua_api::globals::profession_data::skill_lines::ranked_child;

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
