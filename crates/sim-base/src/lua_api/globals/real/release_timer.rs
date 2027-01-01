//! Spirit-release timer (`GetReleaseTimeRemaining`, PlayerScriptDocumentation.lua:
//! Retail :766, PTR :965, Forever :955, Mists/Era/Anniversary :378; one
//! non-nilable number).
//!
//! `A_Admin.SetReleaseTimeRemaining(seconds)` supplies the timer the server
//! starts at death: a positive number of seconds, `-1` for a death without a
//! release timer (the `DEATH_RELEASE_NOTIMER` branch of the DEATH dialog), or
//! `0` to clear it. INFERRED R88g9 (native evidence pending): a positive timer
//! counts down on the simulation clock, rounds up to whole seconds and stops
//! at 0; without a supplied timer the result is 0, the value the Lua fallback
//! reported before this model.
//!
//! `HasNoReleaseAura` (PlayerScriptDocumentation.lua: Retail :1015, Forever
//! :1222, Mists/Era/Anniversary :455; `hasCannotReleaseEffect`, `longestDuration`,
//! `hasUntilCancelledDuration`) reads the cannot-release effect supplied by
//! `A_Admin.SetNoReleaseAura(seconds)`: positive seconds, `-1` for an
//! until-cancelled effect, or `0` to clear it. INFERRED R88g9 (native evidence
//! pending): a timed effect counts down on the simulation clock and ends at 0;
//! an until-cancelled effect reports a duration of 0.

use std::time::Instant;

/// Supplied release timer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ReleaseTimer {
    /// Dead without an automatic release timer (`-1`).
    Untimed,
    /// Automatic release at this simulation-clock instant.
    Until(Instant),
}
