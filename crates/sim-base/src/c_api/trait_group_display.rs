//! WM101 Forever trait-group display records, supplied in provider order.
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct GroupDisplayRow {
    pub group_id: i32,
    pub skill_line_id: i32,
    pub order_index: i32,
}

#[derive(Clone, Debug)]
pub struct SkillLineDisplay {
    pub name: String,
    pub icon: u32,
}

#[derive(Clone, Debug, Default)]
pub struct GroupDisplayState {
    pub rows_by_tree: HashMap<i32, Vec<GroupDisplayRow>>,
    pub skill_lines: HashMap<i32, SkillLineDisplay>,
}
