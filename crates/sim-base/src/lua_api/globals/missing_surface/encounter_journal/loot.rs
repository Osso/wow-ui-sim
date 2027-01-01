use crate::encounter_journal_data as data;

/// An entry of the loot list: one item, and the encounters that drop it.
pub struct LootRow {
    pub item_id: u32,
    pub encounters: Vec<u32>,
}

/// INFERRED: an item has the place of its first encounter.
pub fn one_row_per_item(loot: &[&data::Loot]) -> Vec<LootRow> {
    let mut rows: Vec<LootRow> = Vec::new();
    let mut places = std::collections::HashMap::new();
    for entry in loot {
        let place = *places.entry(entry.item_id).or_insert(rows.len());
        if place == rows.len() {
            rows.push(LootRow {
                item_id: entry.item_id,
                encounters: Vec::new(),
            });
        }
        let encounters = &mut rows[place].encounters;
        if !encounters.contains(&entry.encounter_id) {
            encounters.push(entry.encounter_id);
        }
    }
    rows
}

pub fn drops_at(loot: &data::Loot, difficulty: u32) -> bool {
    difficulty == 0
        || loot.difficulty_mask == 0
        || loot.difficulty_mask & (1 << difficulty.saturating_sub(1)) != 0
}

/// The items of an instance at a difficulty, each one once.
pub fn instance_loot(instance_id: u32, difficulty: u32) -> Vec<u32> {
    let loot: Vec<&data::Loot> = data::encounters_for_instance(instance_id)
        .into_iter()
        .flat_map(|encounter| data::loot_for_encounter(encounter.id))
        .filter(|loot| drops_at(loot, difficulty))
        .collect();
    let rows = one_row_per_item(&loot);
    rows.into_iter().map(|row| row.item_id).collect()
}
