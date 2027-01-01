use std::collections::BTreeMap;

#[derive(Default)]
pub struct SavedLoadouts {
    pub rows: BTreeMap<i32, SavedLoadout>,
    pub pending_reply: Option<i32>,
}

pub struct SavedLoadout {
    pub name: String,
    pub spec_id: u32,
    pub uses_shared_action_bars: bool,
}

impl SavedLoadouts {
    pub fn ids_for_spec(&self, spec_id: u32) -> impl Iterator<Item = i32> + '_ {
        self.rows.iter().filter_map(move |(&id, row)| {
            (row.spec_id == spec_id && Some(id) != self.pending_reply).then_some(id)
        })
    }

    pub(crate) fn spec_for_id(&self, id: i32) -> Option<u32> {
        self.rows.get(&id).map(|row| row.spec_id)
    }
}
