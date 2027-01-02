//! Where the client registers a kept name that the wowless list does not have.

use crate::native_keep::KEEP_NAMES;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Registration {
    /// Only on the login and character screens.
    Glue,
    /// Only in the game.
    Game,
    Both,
    /// Not examined: the name stays for the reason in the list.
    Unverified,
}

/// The registration of a kept name.
pub fn registration(name: &str) -> Option<Registration> {
    let index = KEEP_NAMES
        .binary_search_by_key(&name, |entry| entry.0)
        .ok()?;
    Some(KEEP_NAMES[index].1)
}

/// Each name that only one kind of screen has, and whether that is the login and character screens.
pub fn single_screen_names() -> impl Iterator<Item = (&'static str, bool)> {
    KEEP_NAMES
        .iter()
        .filter(|entry| matches!(entry.1, Registration::Glue | Registration::Game))
        .map(|entry| (entry.0, entry.1 == Registration::Glue))
}
