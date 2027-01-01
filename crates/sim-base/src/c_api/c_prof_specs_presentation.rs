//! Profession specialization text and per-line reminders (R88h136).

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Presentation {
    pub path_descriptions: HashMap<i32, String>,
    pub perk_descriptions: HashMap<i32, String>,
    pub sources: HashMap<(i32, i32), String>,
}
