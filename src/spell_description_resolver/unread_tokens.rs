//! The tokens of a text without a value. VERIFIED (answer 383): the raw token stays, the rest of the text is read, and
//! the reader of the text reports a failure. Each caller decides what to do with it.

use std::cell::Cell;

use super::{Reader, references};

/// Why a token has no value.
#[derive(Clone, Copy)]
pub(super) enum Cause {
    /// The token fails in the client too.
    Client,
    /// GAP (LATER): the client has a value, or it is not known that the token fails there. The text counts as
    /// complete, because an addon has a text in the client. The tests have the number of these texts.
    Simulator,
}

/// The causes that a text has.
#[derive(Default)]
pub(super) struct Failures {
    pub client: Cell<bool>,
    pub simulator: Cell<bool>,
}

/// Reports `token`, the text behind a `$` without a value.
pub(super) fn report(reader: &Reader, token: &str) {
    let Some(failures) = reader.failures else {
        return;
    };
    match cause(token) {
        Cause::Client => failures.client.set(true),
        Cause::Simulator => failures.simulator.set(true),
    }
}

/// `#<name>` and `#{...}` are the marks of `tools/spell_conditions.py` for a variable that the spell does not define and
/// for an expression with one.
fn cause(token: &str) -> Cause {
    let fails = match token.strip_prefix('@') {
        Some(name) => references::fails_in_client(name),
        None => token.starts_with("#<") || token.starts_with("#{"),
    };
    if fails {
        Cause::Client
    } else {
        Cause::Simulator
    }
}

#[cfg(all(
    test,
    any(
        feature = "retail-12-1-5",
        feature = "client-mists",
        feature = "client-wowforever"
    )
))]
mod tests;
