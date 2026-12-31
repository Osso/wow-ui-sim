//! The customization choices that the account has seen, in the session directory. The client also keeps them
//! in an account file with this name (clean-room answer 356, 5).

use crate::fs_atomic::write_atomic;
use crate::lua_api::state::SimState;
use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};

fn path(session: &Path) -> PathBuf {
    session.join("flagged-cache-account.txt")
}

/// One choice ID in each line; an empty line has none. No file: nothing was seen.
fn read(path: &Path) -> io::Result<HashSet<i32>> {
    let text = match std::fs::read_to_string(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(HashSet::new()),
        text => text?,
    };
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| line.parse().map_err(io::Error::other))
        .collect()
}

pub(crate) fn load(session: &Path) -> HashSet<i32> {
    let path = path(session);
    read(&path).unwrap_or_else(|error| {
        eprintln!("[seen choices] cannot read {}: {error}", path.display());
        HashSet::new()
    })
}

/// Adds the choices to the file. A file that cannot be read stays as it is.
fn save(session: &Path, choices: &HashSet<i32>) -> io::Result<()> {
    let path = path(session);
    let mut all: Vec<_> = read(&path)?.union(choices).copied().collect();
    all.sort_unstable();
    let lines: String = all.iter().map(|choice| format!("{choice}\n")).collect();
    write_atomic(&path, lines.as_bytes())
}

/// `SaveSeenChoices`. The client writes its file later, when the character leaves the realm (answer 356, 5);
/// the simulator has no such end for a closed window.
pub(crate) fn save_marked(sim: &mut SimState) {
    sim.barber_shop.save_marked_choices();
    if let Err(error) = save(&sim.session_wtf_path, &sim.barber_shop.seen_choices) {
        eprintln!("[seen choices] not saved: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_choices_are_seen_after_a_restart() {
        let session = tempfile::tempdir().unwrap();
        let start = || SimState::with_session_wtf_path(session.path().to_path_buf());
        for (marked, seen) in [(7, vec![7]), (3, vec![3, 7])] {
            let mut sim = start();
            sim.barber_shop.marked_choices.insert(marked);
            save_marked(&mut sim);
            assert_eq!(start().barber_shop.seen_choices, seen.into_iter().collect());
        }
        let mut sim = start();
        sim.barber_shop.marked_choices.insert(9);
        drop(sim);
        assert_eq!(start().barber_shop.seen_choices, [3, 7].into());
    }

    #[test]
    fn an_empty_line_has_no_choice() {
        let session = tempfile::tempdir().unwrap();
        std::fs::write(path(session.path()), "3\n\n7\r\n \n").unwrap();
        save(session.path(), &[5].into()).unwrap();
        assert_eq!(load(session.path()), [3, 5, 7].into());
    }

    #[test]
    fn an_unreadable_file_is_not_overwritten() {
        let session = tempfile::tempdir().unwrap();
        let file = path(session.path());
        std::fs::write(&file, "not a choice\n").unwrap();
        assert!(load(session.path()).is_empty());
        assert!(save(session.path(), &[7].into()).is_err());
        assert_eq!(std::fs::read_to_string(file).unwrap(), "not a choice\n");
    }
}
