//! The spells that the active specialization replaces. See `docs/specs/spell-overrides.md`.

use crate::lua_api::SimState;
use crate::lua_api::globals::missing_surface::traits::player_spec_id;
use std::sync::LazyLock;

const ROWS: &str =
    include_str!("../../../../data/blizzard/db2/retail-12.1.5.70783/SpecializationSpells.csv");

pub struct SpecializationOverride {
    spec_id: u32,
    pub base: u32,
    pub replacement: u32,
}

static OVERRIDES: LazyLock<Vec<SpecializationOverride>> =
    LazyLock::new(|| ROWS.lines().skip(1).filter_map(parse).collect());

/// Most rows replace no spell. The first column is a text that can have commas.
fn parse(row: &'static str) -> Option<SpecializationOverride> {
    let mut fields = row
        .rsplit(',')
        .map(|field| field.parse::<u32>().expect("number"));
    let (_display_order, base) = (fields.next()?, fields.next()?);
    let (replacement, spec_id) = (fields.next()?, fields.next()?);
    (base != 0).then_some(SpecializationOverride {
        spec_id,
        base,
        replacement,
    })
}

/// The rows of Retail and PTR. UNKNOWN: the rows of Forever, whose table could not be read.
pub fn active_overrides(
    sim: &SimState,
) -> impl Iterator<Item = &'static SpecializationOverride> + use<> {
    let spec_id = crate::client_profile::ACTIVE
        .uses_retail_model()
        .then(|| player_spec_id(sim))
        .flatten();
    OVERRIDES
        .iter()
        .filter(move |found| Some(found.spec_id) == spec_id)
}
