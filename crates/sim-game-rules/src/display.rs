//! R60 display rows are host input, never fabricated by the display queries.

use std::collections::HashMap;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct GameModeRow {
    pub glue_screen_name: String,
    pub logo: i32,
    pub logo_height: i32,
    pub logo_vertical_offset: i32,
    pub logo_shrunken_height: i32,
    pub logo_uses_dark_backdrop: bool,
    pub character_create_extra_height: i32,
    pub character_create_outer_border: i32,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct GameModeDisplayState {
    pub rows: HashMap<i32, GameModeRow>,
    pub promo_global_strings: HashMap<i32, String>,
    temporary_override: Option<i32>,
}

impl GameModeDisplayState {
    /// Bounded host counterpart of the native auto-connect selection path.
    pub fn set_temporary_override(&mut self, record: i32) {
        self.temporary_override = Some(record);
    }

    /// Native ClearRealmList lifecycle effect; not a fabricated Lua API.
    pub fn clear_realm_list(&mut self) {
        self.temporary_override = None;
    }

    /// A selected override takes precedence over the persisted record, even if
    /// the override has no row. Only read the persisted record when this is absent.
    pub fn temporary_override(&self) -> Option<i32> {
        self.temporary_override
    }

    pub fn glue_screen_name(&self, record: Option<i32>) -> Option<&str> {
        record
            .and_then(|id| self.rows.get(&id))
            .map(|row| row.glue_screen_name.as_str())
            .filter(|name| !name.is_empty())
    }

    pub fn display_info(&self, record: Option<i32>) -> Option<&GameModeRow> {
        let id = record.filter(|id| *id != 0)?;
        self.rows.get(&id)
    }

    pub(super) fn replace_glue_screen_override(&mut self, mode: i32, glue: Option<String>) {
        self.clear_realm_list();
        if let Some(glue_screen_name) = glue {
            self.rows.entry(mode).or_default().glue_screen_name = glue_screen_name;
            self.set_temporary_override(mode);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_override_and_clear_preserve_rows() {
        let mut display = GameModeDisplayState::default();
        assert_eq!(display.temporary_override(), None);
        assert_eq!(display.display_info(None), None);
        display.rows.insert(
            7,
            GameModeRow {
                logo: 123,
                ..Default::default()
            },
        );

        display.set_temporary_override(8);
        assert_eq!(display.temporary_override(), Some(8));
        assert_eq!(display.display_info(display.temporary_override()), None);

        display.replace_glue_screen_override(7, Some("mode-seven".into()));
        let selected = display.temporary_override();
        assert_eq!(selected, Some(7));
        assert_eq!(display.glue_screen_name(selected), Some("mode-seven"));
        assert_eq!(
            display.display_info(selected).map(|row| row.logo),
            Some(123)
        );

        display.clear_realm_list();
        assert_eq!(display.temporary_override(), None);
        assert_eq!(display.glue_screen_name(Some(7)), Some("mode-seven"));
    }

    #[test]
    fn zero_record_has_a_glue_screen_but_no_display_info() {
        let mut display = GameModeDisplayState::default();
        display.replace_glue_screen_override(0, Some("zero-row".into()));
        let selected = display.temporary_override();
        assert_eq!(selected, Some(0));
        assert_eq!(display.glue_screen_name(selected), Some("zero-row"));
        assert_eq!(display.display_info(selected), None);
    }
}
