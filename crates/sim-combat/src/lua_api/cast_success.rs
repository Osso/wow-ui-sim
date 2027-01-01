/// Explicit host snapshot. Secrecy and instantness describe this cast, not all casts
/// of the spell. `caster_is_player` includes aliases of the local player.
#[derive(Clone, Debug)]
pub struct CastSuccess {
    pub unit: String,
    pub caster_is_player: bool,
    pub cast_guid: String,
    pub spell_id: u32,
    pub cast_bar_id: Option<u32>,
    pub instant: bool,
    pub spell_is_secret: bool,
}
