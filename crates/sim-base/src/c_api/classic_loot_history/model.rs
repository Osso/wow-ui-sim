//! The rows of the loot history and the rules that sort and remove them.

use std::cmp::Reverse;
use std::collections::VecDeque;
use std::time::Instant;

const NEED: i32 = 1;
const GREED: i32 = 2;

#[derive(Debug, Clone)]
pub struct ClassicLootHistory {
    /// Newest first.
    pub rows: Vec<HistoryRow>,
    pub items_to_save: f64,
    pub seconds_to_save: f64,
    /// Rolls whose `START_LOOT_ROLL` waits for the end of an active roll.
    pub waiting: VecDeque<i32>,
}

impl Default for ClassicLootHistory {
    fn default() -> Self {
        Self {
            rows: Vec::new(),
            items_to_save: 10.0,
            seconds_to_save: 600.0,
            waiting: VecDeque::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct HistoryRow {
    pub roll_id: i32,
    /// Absent until the client has the item data.
    pub item_link: Option<String>,
    pub started_at: Instant,
    pub is_done: bool,
    pub is_currency: bool,
    /// Start order while the roll is open; see [`HistoryRow::complete`].
    pub players: Vec<HistoryPlayer>,
}

#[derive(Debug, Clone)]
pub struct HistoryPlayer {
    /// Absent when the client does not know the name.
    pub name: Option<String>,
    pub class_file: &'static str,
    pub roll_type: Option<i32>,
    pub roll: i32,
    pub is_winner: bool,
    pub is_me: bool,
}

impl HistoryRow {
    /// The Lua index of the winner.
    pub fn winner_position(&self) -> Option<usize> {
        let position = self.players.iter().position(|player| player.is_winner)?;
        Some(position + 1)
    }

    /// End the roll. The order becomes: the player; need, greed, all other types; the higher
    /// roll; the start order.
    pub fn complete(&mut self, winner: Option<usize>) {
        if let Some(player) = winner.and_then(|index| self.players.get_mut(index)) {
            player.is_winner = true;
        }
        self.is_done = true;
        self.players.sort_by_key(|player| {
            let kind = match player.roll_type {
                Some(NEED) => 0,
                Some(GREED) => 1,
                _ => 2,
            };
            (!player.is_me, kind, Reverse(player.roll))
        });
    }
}

impl ClassicLootHistory {
    /// A new roll for the same item replaces its old row.
    pub fn add(&mut self, row: HistoryRow) {
        self.rows.retain(|old| old.roll_id != row.roll_id);
        self.rows.insert(0, row);
    }

    /// Remove the oldest rows that are too many and also too old.
    pub fn expire(&mut self, now: Instant) -> bool {
        let before = self.rows.len();
        while self.rows.len() as f64 > self.items_to_save
            && self.rows.last().is_some_and(|row| {
                now.duration_since(row.started_at).as_secs_f64() >= self.seconds_to_save
            })
        {
            self.rows.pop();
        }
        self.rows.len() < before
    }

    pub fn position(&self, roll_id: i32) -> Option<usize> {
        self.rows.iter().position(|row| row.roll_id == roll_id)
    }
}
