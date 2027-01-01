pub struct Tab {
    pub class_id: u32,
    pub name: &'static str,
    pub background: &'static str,
    pub icon: u32,
    pub talents: Vec<Talent>,
}

pub struct Talent {
    pub id: u32,
    pub tier: u32,
    pub column: u32,
    pub icon: u32,
    pub name: &'static str,
    /// One spell per rank; the length is the maximum rank.
    pub spells: Vec<u32>,
    /// `(talent ID, required rank)`.
    pub prerequisites: Vec<(u32, u32)>,
    pub descriptions: Vec<&'static str>,
}

impl Talent {
    pub fn max_rank(&self) -> u32 {
        self.spells.len() as u32
    }

    pub fn description(&self, rank: u32) -> Option<String> {
        let text = self.descriptions.get(rank.checked_sub(1)? as usize)?;
        Some(text.replace("\\n", "\n"))
    }
}
