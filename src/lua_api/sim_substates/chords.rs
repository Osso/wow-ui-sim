//! Modifier keys and the chords that bindings are looked up with
//! (clean-room answer 173).

use std::cmp::Reverse;
use std::collections::HashSet;

use super::{Keybindings, ModifierKeys};

/// The chord modifiers, in the order a chord names them.
const MODIFIERS: [&str; 3] = ["ALT", "CTRL", "SHIFT"];
/// The two keys of each of `MODIFIERS`.
const SIDES: [[&str; 2]; 3] = [["LALT", "RALT"], ["LCTRL", "RCTRL"], ["LSHIFT", "RSHIFT"]];
/// Among lookup subsets of one size, SHIFT goes before CTRL, and CTRL before ALT.
const RANKS: [u8; 3] = [4, 2, 1];

impl ModifierKeys {
    /// Set the modifier of `key` from the pressed keys. `false` when `key` is
    /// no modifier key.
    pub(crate) fn follow_key(&mut self, key: &str, pressed: &HashSet<String>) -> bool {
        let Some(class) = key.strip_prefix(['L', 'R']) else {
            return false;
        };
        let held = match class {
            "SHIFT" => &mut self.shift,
            "CTRL" => &mut self.control,
            "ALT" => &mut self.alt,
            "META" => &mut self.meta,
            _ => return false,
        };
        *held = ["L", "R"]
            .iter()
            .any(|side| pressed.contains(&format!("{side}{class}")));
        true
    }
}

/// A key and the modifiers held with it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BindingChord {
    /// Per `MODIFIERS`: the side-specific name of a held one, or the general
    /// name when no key of it is pressed.
    modifiers: [Option<&'static str>; 3],
    key: String,
}

impl BindingChord {
    /// A modifier key does not count its own modifier. With both sides held,
    /// the left one names it.
    pub(crate) fn new(key: &str, held: ModifierKeys, pressed: &HashSet<String>) -> Self {
        let token = |index: usize, down: bool| {
            let own = key.strip_prefix(['L', 'R']) == Some(MODIFIERS[index]);
            let side = SIDES[index]
                .into_iter()
                .find(|side| pressed.contains(*side));
            (down && !own).then(|| side.unwrap_or(MODIFIERS[index]))
        };
        Self {
            modifiers: [
                token(0, held.alt),
                token(1, held.control),
                token(2, held.shift),
            ],
            key: key.to_string(),
        }
    }

    pub(crate) fn key(&self) -> &str {
        &self.key
    }

    /// Chord texts in lookup order: the largest subsets of the held modifiers
    /// first, each with the sides and then without.
    fn candidates(&self) -> Vec<String> {
        let held: u8 = (0..3)
            .filter(|&index| self.modifiers[index].is_some())
            .map(|index| RANKS[index])
            .sum();
        let mut subsets: Vec<u8> = (0..8).filter(|subset| subset & !held == 0).collect();
        subsets.sort_by_key(|&subset| (Reverse(subset.count_ones()), subset));
        subsets
            .into_iter()
            .flat_map(|subset| self.forms(subset))
            .collect()
    }

    fn forms(&self, subset: u8) -> Vec<String> {
        let sided = self.text(subset, |index| {
            self.modifiers[index].unwrap_or(MODIFIERS[index])
        });
        let general = self.text(subset, |index| MODIFIERS[index]);
        if sided == general {
            vec![general]
        } else {
            vec![sided, general]
        }
    }

    fn text<'a>(&'a self, subset: u8, name: impl Fn(usize) -> &'a str) -> String {
        (0..3)
            .filter(|&index| subset & RANKS[index] != 0)
            .map(name)
            .chain([self.key.as_str()])
            .collect::<Vec<_>>()
            .join("-")
    }
}

/// `text` with its modifiers in chord order, so that `CTRL-ALT-X` and
/// `ALT-CTRL-X` name one chord.
fn ordered_chord_text(text: &str) -> String {
    let mut modifiers = [None; 3];
    let mut key = text;
    while let Some((head, rest)) = key.split_once('-') {
        let index = (0..3).find(|&index| head == MODIFIERS[index] || SIDES[index].contains(&head));
        match index {
            Some(index) if modifiers[index].is_none() && !rest.is_empty() => {
                modifiers[index] = Some(head);
                key = rest;
            }
            _ => break,
        }
    }
    modifiers
        .into_iter()
        .flatten()
        .chain([key])
        .collect::<Vec<_>>()
        .join("-")
}

impl Keybindings {
    /// The actions that a press of `chord` can run, in lookup order, each with
    /// the chord that found it. A chord gives one action: its override, else its
    /// normal binding. When that action cannot run, for example an undeclared
    /// command, the lookup goes on with fewer modifiers, not with the binding
    /// under the override (VERIFIED, request 185).
    pub(crate) fn actions_for_chord(
        &self,
        chord: &BindingChord,
        mouselooking: bool,
    ) -> Vec<(String, String)> {
        chord
            .candidates()
            .into_iter()
            .filter_map(|candidate| {
                let action = self.action_of_chord(&candidate, mouselooking)?.to_string();
                Some((candidate, action))
            })
            .collect()
    }

    /// While mouse look is active its override wins (INFERRED, clean-room 549).
    fn action_of_chord(&self, chord: &str, mouselooking: bool) -> Option<&str> {
        let names = |key: &str| ordered_chord_text(key) == chord;
        let mut look_overrides = self.mouselook_overrides.iter();
        if mouselooking && let Some((_, action)) = look_overrides.find(|(key, _)| names(key)) {
            return Some(action);
        }
        let winner = self
            .overrides
            .iter()
            .filter(|entry| names(&entry.key))
            .max_by_key(|entry| entry.is_priority);
        match winner {
            Some(entry) => Some(&entry.action),
            None => self
                .bindings()
                .find(|(key, _)| names(key))
                .map(|(_, action)| action),
        }
    }
}
