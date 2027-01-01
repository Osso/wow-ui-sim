#[derive(Debug, Clone, Default)]
pub struct MonumentState {
    /// One-based API indices address this zero-based catalog.
    pub trophies: Vec<MonumentTrophy>,
    pub saved_id: Option<u32>,
    pub preview_id: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct MonumentTrophy {
    pub id: u32,
    pub name: Option<String>,
    pub lock_code: i32,
    pub lock_reason: u32,
}
