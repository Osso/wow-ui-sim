//! Health-prediction objects own input values and clamp configuration.
//! UnitGetDetailedHealPrediction populates the same value fields from unit vitals.

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    let source = format!(
        "{}\n{}\n{}",
        include_str!("heal_prediction.lua"),
        include_str!("heal_prediction_12_0_1.lua"),
        include_str!("heal_prediction_factory.lua")
    );
    lua.exec(&source)?;
    Ok(())
}
