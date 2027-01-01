//! Host-authored cast completion inputs; no spell classification is inferred.

use super::WowLuaEnv;
use crate::Result;
use rilua::Val;
pub use sim_combat::lua_api::cast_success::CastSuccess;

impl WowLuaEnv {
    /// Publish one host completion through the real synchronous event dispatcher.
    /// This does not synthesize a cast, its effects, or secret payload wrappers.
    pub fn fire_cast_success(&self, input: &CastSuccess) -> Result<()> {
        let suppress = !input.caster_is_player && input.instant && input.spell_is_secret;
        if suppress {
            return Ok(());
        }
        let args = [
            self.lua_string(&input.unit),
            self.lua_string(&input.cast_guid),
            Val::Num(f64::from(input.spell_id)),
            input
                .cast_bar_id
                .map_or(Val::Nil, |id| Val::Num(f64::from(id))),
        ];
        self.fire_event_with_args("UNIT_SPELLCAST_SUCCEEDED", &args)
    }
}
