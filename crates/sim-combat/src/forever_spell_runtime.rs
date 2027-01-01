use sim_base::forever_spell_runtime::catalog;
pub fn initialize() -> Result<(), String> {
    catalog().map(|_| ())
}
pub fn description(id: u32) -> Option<&'static str> {
    catalog()
        .unwrap_or_else(|e| panic!("{e}"))
        .descriptions
        .get(&id)
        .copied()
}
