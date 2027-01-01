#[cfg(modern_retail_api)]
#[derive(Debug, Default, Clone, Copy)]
pub struct PetCombatStats {
    pub melee_crit: f64,
    pub spell_crit: f64,
    pub dodge: f64,
    pub melee_hit: f64,
    pub spell_hit: f64,
}
