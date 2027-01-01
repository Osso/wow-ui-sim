#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
pub(crate) use sim_quests::c_api::c_encounter_journal_difficulty::get_base_difficulty_id;
pub(crate) use sim_quests::c_api::c_encounter_journal_difficulty::register;
pub(crate) use sim_quests::c_api::c_encounter_journal_difficulty::register_admin;
