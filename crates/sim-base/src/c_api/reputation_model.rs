pub const fn active() -> bool {
    use crate::client_profile::ACTIVE;
    ACTIVE.shares_retail_12_api()
}

/// Whether the reputation list of the client is in `SimState.reputation`. Wrath, Era and
/// Anniversary have it in `SimState.factions`.
pub const fn holds_list() -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    active() || matches!(ACTIVE, ClientProfile::Mists)
}

#[derive(Clone, Debug, Default)]
pub struct ReputationFaction {
    pub faction_id: i32,
    pub name: Option<String>,
    pub description: Option<String>,
    pub reaction: i32,
    pub bottom: i32,
    pub top: i32,
    pub standing: i32,
    pub at_war: bool,
    pub can_toggle_at_war: bool,
    pub is_child: bool,
    pub is_header: bool,
    pub is_header_with_rep: bool,
    pub is_collapsed: bool,
    pub has_bonus_rep_gain: bool,
    pub can_set_inactive: bool,
    pub is_account_wide: bool,
    pub is_inactive: bool,
    pub reputation_index: Option<i32>,
    /// Mists list only: header order and the last result of `GetFactionInfo`.
    pub is_special_header: bool,
    pub header_sort_value: i32,
    pub can_be_lfg_bonus: bool,
}

#[derive(Debug)]
pub struct ReputationModel {
    /// Explicit host inputs. Order and group headers are supplied by the host.
    pub factions: Vec<ReputationFaction>,
    /// Explicit host input, separately from the visible list.
    pub guild: Option<ReputationFaction>,
    pub selected_faction_id: Option<i32>,
    pub watched_faction_id: Option<i32>,
    pub sort_type: i32,
    pub show_legacy: bool,
    /// Mists list only: the client makes the Inactive header itself.
    pub inactive_header_collapsed: bool,
    /// INFERRED: host observations independent of the visible faction list.
    pub paragon: super::c_reputation::ParagonState,
}

impl Default for ReputationModel {
    fn default() -> Self {
        Self {
            factions: Vec::new(),
            guild: None,
            selected_faction_id: None,
            watched_faction_id: None,
            sort_type: 0,
            // Preserve the existing simulator preference, not native evidence.
            show_legacy: true,
            inactive_header_collapsed: false,
            paragon: Default::default(),
        }
    }
}

impl ReputationModel {
    // INFERRED: an ordinary supplied header owns following child rows.
    pub fn visible_indices(&self) -> impl Iterator<Item = usize> + '_ {
        let mut collapsed = false;
        self.grouped_indices().into_iter().filter_map(move |i| {
            let row = &self.factions[i];
            if row.is_header {
                collapsed = row.is_collapsed;
            }
            (row.is_header || !row.is_child || !collapsed).then_some(i)
        })
    }

    // INFERRED: an explicitly supplied Inactive heading owns inactive child
    // rows. Keep the supplied active-group order for a later reactivation.
    fn grouped_indices(&self) -> Vec<usize> {
        let Some(header) = self
            .factions
            .iter()
            .position(|row| row.is_header && row.name.as_deref() == Some("Inactive"))
        else {
            return (0..self.factions.len()).collect();
        };
        let end = header
            + 1
            + self.factions[header + 1..]
                .iter()
                .take_while(|row| row.is_child && !row.is_header)
                .count();
        let (mut retained, moved): (Vec<_>, Vec<_>) = (0..self.factions.len()).partition(|&i| {
            let row = &self.factions[i];
            (header..end).contains(&i) || !row.is_child || row.is_header || !row.is_inactive
        });
        let insertion = retained.partition_point(|&i| i < end);
        retained.splice(insertion..insertion, moved);
        retained
    }

    pub fn position(&self, index: i32) -> Option<usize> {
        self.visible_indices().nth(usize::try_from(index).ok()?)
    }

    pub fn faction(&self, id: i32) -> Option<&ReputationFaction> {
        self.factions.iter().find(|row| {
            row.faction_id == id && (!row.is_header || row.is_header_with_rep || id <= 0)
        })
    }
}
