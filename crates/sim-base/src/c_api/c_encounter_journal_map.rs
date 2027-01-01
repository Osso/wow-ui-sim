#[derive(Clone, Copy, Debug)]
pub struct EncounterJournalMapEncounter {
    pub encounter_id: u32,
    pub map_x: f64,
    pub map_y: f64,
    pub completed: bool,
}
