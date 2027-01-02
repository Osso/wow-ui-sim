//! Health-prediction objects own input values and clamp configuration.
//! `UnitGetDetailedHealPrediction` fills the same values. See `docs/specs/heal-prediction.md`.

pub fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    let source = include_str!("heal_prediction.lua");
    #[cfg(any(
        feature = "retail-12-0-5",
        feature = "client-wowforever",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    let source = format!("{source}\n{}", include_str!("heal_prediction_12_0_1.lua"));
    let source = format!("{source}\n{}", include_str!("heal_prediction_factory.lua"));
    lua.exec(&source)?;
    Ok(())
}
