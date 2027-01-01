use super::{Reader, references};
pub(super) use sim_base::spell_description_resolver::unread_tokens::Failures;

/// Why a token has no value.
#[derive(Clone, Copy)]
pub(super) enum Cause {
    /// The token fails in the client too.
    Client,
    /// GAP (LATER): the client has a value, or it is not known that the token fails there. The text leaves the token
    /// out and counts as complete, because an addon has a text in the client. The tests have the number of these texts.
    Simulator,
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

#[cfg(test)]
mod tests;
