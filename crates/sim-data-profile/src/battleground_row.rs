/// A listed `BattlemasterList` row with the first map of `BattlemasterListXMap`.
pub struct BattlegroundRow {
    pub id: u32,
    pub map_id: u32,
    pub name: &'static str,
    pub game_type: &'static str,
    pub short_description: &'static str,
    pub long_description: &'static str,
    pub max_players: u32,
    /// File ID; zero when the table has none.
    pub icon: u32,
    /// `PlayerCondition` ID; zero when the row has none. Not evaluated.
    pub player_condition: u32,
    /// Lowest and highest level of each bracket that can enter.
    pub entry_levels: &'static [(i32, i32)],
}

/// A `BattlemasterList` row that the war games list of Mists can show.
pub struct WarGameRow {
    pub id: u32,
    pub is_arena: bool,
    pub name: &'static str,
    pub short_description: &'static str,
    pub long_description: &'static str,
    pub min_players: i32,
    pub max_players: i32,
    /// File ID; zero when the table has none.
    pub icon: u32,
    /// Lowest and highest level of each bracket.
    pub levels: &'static [(i32, i32)],
}
