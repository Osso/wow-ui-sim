use std::time::Instant;

/// The active macro record of the native client.
#[derive(Default)]
pub struct MacroRun {
    /// `StopMacro` clears it, also while the line that called it still runs.
    pub active: bool,
    /// One-based index of the macro; `None` for the text of `RunMacroText`.
    pub macro_id: Option<u32>,
    /// The mouse button that the caller of the macro gave.
    pub button: Option<String>,
    /// End of the time limit of the outermost macro.
    pub deadline: Option<Instant>,
    /// Whether a line has sent a spell with a global cooldown.
    pub global_cooldown_used: bool,
}

impl MacroRun {
    pub fn is_active(&self) -> bool {
        self.active
    }
}
