use std::collections::BTreeMap;

// LootHistoryDocumentation.lua:138–143 assigns this state to the Pass group.
const PASS: u8 = 5;

#[derive(Clone, Debug, Default)]
pub struct LootHistoryState {
    encounters: BTreeMap<i32, Encounter>,
}

#[derive(Clone, Debug)]
pub(super) struct Encounter {
    pub id: i32,
    pub name: String,
    pub start_time: f64,
    pub duration: f64,
    pub drops: BTreeMap<i32, DropObservation>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Reply {
    #[serde(rename = "encounterID")]
    pub encounter_id: i32,
    pub encounter_name: String,
    pub start_time: f64,
    pub duration: f64,
    pub drop: DropReply,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct DropReply {
    #[serde(rename = "lootListID")]
    pub loot_list_id: i32,
    pub item_hyperlink: String,
    pub player_roll_state: u8,
}

#[derive(Clone, Debug)]
pub(super) struct DropObservation {
    pub id: i32,
    pub item_hyperlink: String,
    pub player_roll_state: u8,
    pub start_time: f64,
    pub duration: f64,
}

impl LootHistoryState {
    pub(super) fn put(&mut self, reply: Reply) {
        let encounter = self
            .encounters
            .entry(reply.encounter_id)
            .or_insert_with(|| Encounter {
                id: reply.encounter_id,
                name: reply.encounter_name.clone(),
                start_time: reply.start_time,
                duration: reply.duration,
                drops: BTreeMap::new(),
            });
        encounter.name = reply.encounter_name;
        encounter.start_time = reply.start_time;
        encounter.duration = reply.duration;
        let drop = DropObservation {
            id: reply.drop.loot_list_id,
            item_hyperlink: reply.drop.item_hyperlink,
            player_roll_state: reply.drop.player_roll_state,
            start_time: reply.start_time,
            duration: reply.duration,
        };
        encounter.drops.insert(drop.id, drop);
    }

    pub(super) fn has_encounters(&self) -> bool {
        !self.encounters.is_empty()
    }

    pub(super) fn encounter(&self, id: i32) -> Option<&Encounter> {
        self.encounters.get(&id)
    }

    pub(super) fn sorted_encounters(&self) -> Vec<&Encounter> {
        let mut encounters: Vec<_> = self.encounters.values().collect();
        encounters.sort_by(|a, b| b.start_time.total_cmp(&a.start_time));
        encounters
    }
}

impl Encounter {
    pub(super) fn sorted_drops(&self) -> Vec<&DropObservation> {
        let mut drops: Vec<_> = self.drops.values().collect();
        drops.sort_by_key(|drop| drop.player_roll_state == PASS);
        drops
    }
}

impl Reply {
    pub(super) fn is_valid(&self) -> bool {
        let valid_window = self.start_time >= 0.0 && self.duration >= 0.0;
        let valid_choice = self.drop.player_roll_state <= PASS;
        let has_identity = !self.encounter_name.is_empty() && !self.drop.item_hyperlink.is_empty();
        valid_window && valid_choice && has_identity
    }
}
