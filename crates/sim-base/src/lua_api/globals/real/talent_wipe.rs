pub struct Offer {
    pub cost: i64,
    pub talent_set: u32,
}

#[derive(Default)]
pub struct TalentWipe {
    pub offer: Option<Offer>,
    pub trainer_in_range: bool,
}
