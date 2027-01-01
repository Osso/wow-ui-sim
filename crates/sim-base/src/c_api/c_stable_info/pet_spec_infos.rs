/// Complete declared fields copied from a simulator-supplied observation.
#[derive(Clone, Debug)]
pub struct PetSpecInfo {
    pub spec_id: f64,
    pub spec_index: u32,
    pub specialization_name: String,
}

#[cfg(feature = "retail-12-1-5")]
pub(super) fn spec_abilities(id: f64) -> Vec<f64> {
    // INFERRED pair assignments; IDs are in the Retail spellbook and
    // ChrSpecialization pet catalogs. Do not reuse the prior spec's spells.
    let spells: &[u32] = match id as u32 {
        74 | 535 => &[264663, 264667],
        79 | 536 => &[264656, 53271],
        81 | 537 => &[264662, 388035],
        _ => &[],
    };
    spells.iter().copied().map(f64::from).collect()
}
