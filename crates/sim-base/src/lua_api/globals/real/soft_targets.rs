//! The soft units that the client selects by itself. See `docs/specs/soft-targets.md`.

use super::input_mode::is_using_gamepad;
use crate::lua_api::SimState;
use crate::lua_api::globals::targeting_verbs::unit_record;
use rilua::LuaResult;

/// Each kind has the token of an existing unit, such as `target`, `party1` or `enemy1`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoftTargets {
    pub enemy: Option<String>,
    pub friend: Option<String>,
    pub interact: Option<String>,
}

impl SoftTargets {
    /// The unit behind a soft token; `None` for another token and without a soft unit.
    pub fn unit(&self, token: &str) -> Option<&str> {
        let kinds = [
            ("softenemy", &self.enemy),
            ("softfriend", &self.friend),
            ("softinteract", &self.interact),
        ];
        let (_, unit) = kinds
            .into_iter()
            .find(|(name, _)| name.eq_ignore_ascii_case(token))?;
        unit.as_deref()
    }

    /// The candidates that the client settings and the kind of the unit allow.
    pub fn allowed(self, sim: &SimState) -> LuaResult<Self> {
        let has_locked_target = sim.current_target.is_some() && !sim.target_is_loose;
        if has_locked_target && setting(sim, "SoftTargetWithLocked") == 0 {
            return Ok(Self::default());
        }
        // `Enum.SoftTargetEnableFlags`: gamepad 1, keyboard and mouse 2.
        let mode = if is_using_gamepad(sim)? { 1 } else { 2 };
        let choose = |unit: Option<String>, name: &str, fits: fn(bool) -> bool| {
            unit.filter(|unit| {
                setting(sim, name) & mode != 0
                    && unit_record(sim, unit).is_some_and(|found| fits(found.is_enemy))
            })
        };
        Ok(Self {
            enemy: choose(self.enemy, "SoftTargetEnemy", |is_enemy| is_enemy),
            friend: choose(self.friend, "SoftTargetFriend", |is_enemy| !is_enemy),
            interact: choose(self.interact, "SoftTargetInteract", |_| true),
        })
    }

    /// The soft unit that `SoftTargetForce` makes the target: bit 1 the enemy, then bit 2 the friend.
    pub fn promoted(&self, sim: &SimState) -> Option<String> {
        let force = setting(sim, "SoftTargetForce");
        let enemy = self.enemy.as_ref().filter(|_| force & 1 != 0);
        let friend = self.friend.as_ref().filter(|_| force & 2 != 0);
        enemy.or(friend).cloned()
    }
}

fn setting(sim: &SimState, name: &str) -> u32 {
    let value = sim.cvars.get(name);
    value.and_then(|value| value.parse().ok()).unwrap_or(0)
}
