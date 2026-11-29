use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

#[derive(Clone, Copy, Debug)]
pub struct ThreatEntry {
    pub is_tanking: bool,
    pub status: u8,
    pub scaled_percent: f64,
    pub raw_percent: f64,
    pub threat_value: f64,
    pub percentage_of_lead: f64,
}

/// Simulator palette. The initial colors preserve the previous scenario, not native evidence.
#[derive(Clone, Debug)]
pub(crate) struct ThreatStatusPalette([[f64; 3]; 4]);

impl Default for ThreatStatusPalette {
    fn default() -> Self {
        Self([
            [0.69, 0.69, 0.69],
            [1.0, 1.0, 0.47],
            [1.0, 0.6, 0.0],
            [1.0, 0.0, 0.0],
        ])
    }
}

pub(crate) fn register_api(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "UnitDetailedThreatSituation", detailed)?;
    LuaApiMut::register_function(lua, "UnitThreatPercentageOfLead", percentage_of_lead)?;
    LuaApiMut::register_function(lua, "UnitThreatSituation", situation)?;
    LuaApiMut::register_function(lua, "GetThreatStatusColor", get_threat_status_color)?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    {
        LuaApiMut::register_function(lua, "IsThreatWarningEnabled", is_threat_warning_enabled)?;
        LuaApiMut::register_function(
            lua,
            "UnitHasEffectivelyTankAura",
            unit_has_effectively_tank_aura,
        )?;
    }
    Ok(())
}

fn modern_threat_contract() -> bool {
    cfg!(any(
        feature = "client-retail",
        feature = "client-wowforever"
    ))
}

fn get_threat_status_color(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let color = match value {
        Val::Num(n) if (0.0..=3.0).contains(&n) && n.fract() == 0.0 => {
            Some(borrow_state(state)?.threat_palette.0[n as usize])
        }
        _ => None,
    };
    let Some(color) = color else {
        state.push(Val::Nil);
        return Ok(1);
    };
    for component in color {
        state.push(Val::Num(component));
    }
    Ok(3)
}

fn set_threat_status_color(state: &mut LuaState) -> LuaResult<u32> {
    let status = f64::from_stack(state, 1)?;
    let color = [
        f64::from_stack(state, 2)?,
        f64::from_stack(state, 3)?,
        f64::from_stack(state, 4)?,
    ];
    if !(0.0..=3.0).contains(&status)
        || status.fract() != 0.0
        || !color.iter().all(|value| (0.0..=1.0).contains(value))
    {
        return Err(rilua::runtime_error(
            "threat palette requires status 0–3 and RGB components 0–1",
        ));
    }
    borrow_state_mut(state)?.threat_palette.0[status as usize] = color;
    Ok(0)
}

fn threat_entry(state: &LuaState) -> LuaResult<Option<ThreatEntry>> {
    let unit = threat_unit(state, 1)?;
    let mob = threat_unit(state, 2)?;
    Ok(borrow_state(state)?.unit_threats.get(&(unit, mob)).copied())
}

fn threat_unit(state: &LuaState, index: i32) -> LuaResult<String> {
    if modern_threat_contract() {
        String::from_stack(state, index)
    } else {
        Ok(Option::<String>::from_stack(state, index)?.unwrap_or_default())
    }
}

fn detailed(state: &mut LuaState) -> LuaResult<u32> {
    let entry = threat_entry(state)?;
    let Some(entry) = entry else {
        // Preserve the existing legacy empty-scenario tuple.
        if !modern_threat_contract() {
            state.push(Val::Bool(false));
            for _ in 0..4 {
                state.push(Val::Num(0.0));
            }
            return Ok(5);
        }
        return Ok(0);
    };
    state.push(Val::Bool(entry.is_tanking));
    state.push(Val::Num(entry.status as f64));
    state.push(Val::Num(entry.scaled_percent));
    state.push(Val::Num(entry.raw_percent));
    state.push(Val::Num(entry.threat_value));
    Ok(5)
}

fn situation(state: &mut LuaState) -> LuaResult<u32> {
    let unit = threat_unit(state, 1)?;
    let mob = Option::<String>::from_stack(state, 2)?;
    let status = {
        let sim = borrow_state(state)?;
        sim.unit_threats
            .iter()
            .filter(|((candidate, target), _)| {
                candidate == &unit && mob.as_ref().is_none_or(|mob| mob == target)
            })
            .map(|(_, entry)| entry.status)
            .max()
    };
    if let Some(status) = status {
        state.push(Val::Num(status as f64));
        Ok(1)
    } else if !modern_threat_contract() {
        state.push(Val::Nil);
        Ok(1)
    } else {
        Ok(0)
    }
}

fn percentage_of_lead(state: &mut LuaState) -> LuaResult<u32> {
    let entry = threat_entry(state)?;
    let Some(entry) = entry else {
        if !modern_threat_contract() {
            state.push(Val::Num(0.0));
            return Ok(1);
        }
        return Ok(0);
    };
    state.push(Val::Num(entry.percentage_of_lead));
    Ok(1)
}

// INFERRED (R88dz (native evidence pending)): absent host input means no effective tank aura.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn unit_has_effectively_tank_aura(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?;
    let active = match unit {
        Some(unit) => borrow_state(state)?
            .unit_effectively_tank_auras
            .get(&unit)
            .copied()
            .unwrap_or(false),
        None => false,
    };
    state.push(Val::Bool(active));
    Ok(1)
}

// INFERRED (R88dz (native evidence pending)): threatWarning gates threat UI by group and instance state.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn is_threat_warning_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = {
        let sim = borrow_state(state)?;
        let in_instance = sim.world.in_instance;
        let in_group = sim.party_group_active;
        match sim
            .cvars
            .cached_integer("threatWarning")
            .unwrap_or_default()
        {
            1 => in_instance,
            2 => in_group || in_instance,
            3 => true,
            _ => false,
        }
    };
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn set_threat(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let mob = String::from_stack(state, 2)?;
    let status = i32::from_stack(state, 3)?;
    let scaled_percent = f64::from_stack(state, 4)?;
    let raw_percent = f64::from_stack(state, 5)?;
    let threat_value = f64::from_stack(state, 6)?;
    let is_tanking = bool::from_stack(state, 7)?;
    let percentage_of_lead = f64::from_stack(state, 8)?;
    if !(0..=3).contains(&status) {
        return Err(rilua::LuaError::Runtime(rilua::RuntimeError {
            message: "threat status must be between 0 and 3".into(),
            level: 1,
            traceback: vec![],
        }));
    }
    borrow_state_mut(state)?.unit_threats.insert(
        (unit, mob),
        ThreatEntry {
            is_tanking,
            status: status as u8,
            scaled_percent,
            raw_percent,
            threat_value,
            percentage_of_lead,
        },
    );
    Ok(0)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn set_effectively_tank_aura(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let active = bool::from_stack(state, 2)?;
    borrow_state_mut(state)?
        .unit_effectively_tank_auras
        .insert(unit, active);
    Ok(0)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    let builder = builder
        .set_function("SetUnitThreatSituation", set_threat)?
        .set_function("SetThreatStatusColor", set_threat_status_color)?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    let builder = builder.set_function("SetUnitEffectivelyTankAura", set_effectively_tank_aura)?;
    Ok(builder)
}

#[cfg(test)]
#[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn installs_unit_threat_defaults() {
        let env = WowLuaEnv::new().expect("lua env should initialize");

        let result: String = env
            .eval(
                r#"
                local isTanking, status, scaledPercent, rawPercent, threatValue =
                    UnitDetailedThreatSituation("player", "target")
                if isTanking ~= false or status ~= 0 or scaledPercent ~= 0 or rawPercent ~= 0 or threatValue ~= 0 then
                    return "detailed"
                end
                if UnitThreatPercentageOfLead("player", "target") ~= 0 then return "lead" end
                local r, g, b = GetThreatStatusColor(3)
                if r ~= 1 or g ~= 0 or b ~= 0 then return "color" end
                if GetThreatStatusColor(99) ~= nil then return "unknown-color" end
                return "ok"
                "#,
            )
            .expect("unit threat defaults probe should run");

        assert_eq!(result, "ok");
    }
}
