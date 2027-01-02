//! The record of a spell. See `docs/specs/client-spell-table.md`.

/// Values of the client. A spell without a value has an empty text or 0.
#[derive(Debug, Clone, Copy)]
pub struct SpellInfo {
    pub name: &'static str,
    pub subtext: &'static str,
    /// 0: the spell has no icon.
    pub icon_file_data_id: u32,
    pub school_mask: u32,
    /// The first target of the first effect: 1 is the caster, 6 an enemy, 21 an ally, 25 any unit.
    pub implicit_target: u8,
}

/// The row of the client table. `None`: the client does not have the spell.
pub fn get_spell(id: u32) -> Option<SpellInfo> {
    let row = sim_data_profile::spell_table::client_table().row(id)?;
    Some(SpellInfo {
        name: row.name,
        subtext: row.subtext,
        icon_file_data_id: row.icon,
        school_mask: row.school_mask.into(),
        implicit_target: row.implicit_target,
    })
}
