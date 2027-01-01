#[derive(Default)]
pub struct ReincarnationState {
    pub active: bool,
    pub character: Option<ReincarnatingCharacter>,
}

pub struct ReincarnatingCharacter {
    pub guid: String,
    pub name: String,
    pub class_name: String,
    pub level: u32,
}

impl ReincarnationState {
    /// INFERRED: a start always replaces the active character. Forever
    /// consumers and the Forever lifecycle test require replacement; the
    /// base Lua first-start-wins rule has no selected consumer.
    pub fn start(&mut self, character: ReincarnatingCharacter) {
        self.active = true;
        self.character = Some(character);
    }

    pub fn stop(&mut self) -> bool {
        let was_active = self.active;
        self.active = false;
        self.character = None;
        was_active
    }
}
