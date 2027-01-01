// Retail 70783 and Forever 70707 QuestSessionConstantsDocumentation.lua:13–16.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Command {
    #[default]
    None = 0,
    Start = 1,
    Stop = 2,
    Active = 3,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    None,
    Eligible,
    Waiting,
    Member,
    Owner,
}

#[derive(Clone, Debug, Default)]
pub struct QuestSession {
    pub phase: Phase,
    pub pending: Command,
    pub enabled: bool,
    pub begin_details: Option<BeginDetails>,
    pub begin_response: Option<bool>,
}

#[derive(Clone, Debug)]
pub struct BeginDetails {
    pub name: String,
    pub guid: String,
}

impl QuestSession {
    pub fn exists(&self) -> bool {
        matches!(self.phase, Phase::Waiting | Phase::Member | Phase::Owner)
    }

    pub fn joined(&self) -> bool {
        matches!(self.phase, Phase::Member | Phase::Owner)
    }

    pub fn can_start(&self) -> bool {
        self.enabled && self.phase == Phase::Eligible && self.pending == Command::None
    }

    pub fn can_stop(&self) -> bool {
        self.enabled && self.phase == Phase::Owner && self.pending == Command::None
    }

    // INFERRED (R88h144): the native offer tests Start, then Stop, then joined.
    pub fn available(&self) -> Command {
        if !self.enabled {
            return Command::None;
        }
        if self.can_start() {
            Command::Start
        } else if self.can_stop() {
            Command::Stop
        } else if self.joined() {
            Command::Active
        } else {
            Command::None
        }
    }
}
