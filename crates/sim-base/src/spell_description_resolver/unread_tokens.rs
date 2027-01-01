//! The tokens of a text without a value. VERIFIED (answer 383): the raw token stays, the rest of the text is read, and
//! the reader of the text reports a failure. Each caller decides what to do with it.

use std::cell::Cell;

/// The causes that a text has.
#[derive(Default)]
pub struct Failures {
    pub client: Cell<bool>,
    pub simulator: Cell<bool>,
}
