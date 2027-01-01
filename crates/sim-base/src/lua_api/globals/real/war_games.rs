use sim_data_profile::battleground_row::WarGameRow;

/// The rows of the last `UpdateWarGamesList` and what the player did with the list.
#[derive(Default)]
pub struct WarGames {
    pub rows: Vec<&'static WarGameRow>,
    battlegrounds_collapsed: bool,
    arenas_collapsed: bool,
    pub selected_id: Option<u32>,
}

#[derive(Clone, Copy)]
pub enum Line {
    Header { is_arena: bool, collapsed: bool },
    Row(&'static WarGameRow),
}

impl WarGames {
    pub fn lines(&self) -> Vec<Line> {
        let groups = [
            (false, self.battlegrounds_collapsed),
            (true, self.arenas_collapsed),
        ];
        groups
            .into_iter()
            .flat_map(|(is_arena, collapsed)| self.group_lines(is_arena, collapsed))
            .collect()
    }

    fn group_lines(&self, is_arena: bool, collapsed: bool) -> Vec<Line> {
        let rows = self.rows.iter().copied();
        let rows = rows.filter(|row| row.is_arena == is_arena);
        let mut lines: Vec<_> = rows.map(Line::Row).collect();
        if !lines.is_empty() {
            lines.insert(
                0,
                Line::Header {
                    is_arena,
                    collapsed,
                },
            );
        }
        if collapsed {
            lines.truncate(1);
        }
        lines
    }

    pub fn line(&self, index: i32) -> Option<Line> {
        let row = usize::try_from(index).ok()?.checked_sub(1)?;
        self.lines().get(row).copied()
    }

    /// Index of the selected row in the visible list; 0 without one.
    pub fn selected_index(&self) -> usize {
        self.lines()
            .iter()
            .position(|line| matches!(line, Line::Row(row) if Some(row.id) == self.selected_id))
            .map_or(0, |position| position + 1)
    }

    pub fn set_collapsed(&mut self, index: i32, collapsed: bool) {
        match self.line(index) {
            Some(Line::Header { is_arena: true, .. }) => self.arenas_collapsed = collapsed,
            Some(Line::Header { .. }) => self.battlegrounds_collapsed = collapsed,
            _ => {}
        }
    }
}
