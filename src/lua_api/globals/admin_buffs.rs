//! Rilua A_Admin handlers — Buffs.
//!
//! Extracted from rilua_admin_extras.rs per the 750-line file cap and to keep
//! each sub-module focused on a single concern. The parent entry
//! point in admin.rs imports these as pub(super) and weaves
//! them into the A_Admin TableBuilder chain.

use super::admin::{AdminAuraInput, build_admin_aura, build_admin_buff, opt_string_stack};
use crate::lua_api::game_data::AuraIcon;
use crate::lua_api::globals::real::shapeshift::change_form;
use crate::lua_api::methods::{borrow_state_mut, create_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::SimState;
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

// ── Buffs ─────────────────────────────────────────────────────────────────────

/// Read a numeric or string icon. Preserve non-numeric texture paths.
fn icon_string_from_stack(state: &mut LuaState, index: i32) -> LuaResult<String> {
    let icon = if let Ok(icon) = String::from_stack(state, index) {
        icon
    } else {
        let icon = f64::from_stack(state, index)?;
        format!("{}", icon as i64)
    };
    Ok(icon)
}

/// Fire `UNIT_AURA` for the player with a full-update payload, matching the
/// event listeners in Blizzard's BuffFrame/DebuffFrame which ignore the event
/// unless `unitAuraUpdateInfo` reports changed auras.
fn fire_player_unit_aura(state: &mut LuaState) -> LuaResult<()> {
    let info = crate::c_api::unit_aura_access::full_update_payload(state, "player")?;
    let unit = create_string(state, "player");
    fire_named_event_state(state, "UNIT_AURA", &[unit, info]);
    Ok(())
}

/// The active form follows its buff.
fn change_buffs(state: &mut LuaState, change: impl FnOnce(&mut SimState)) -> LuaResult<()> {
    change_form(state, |sim| {
        change(sim);
        sim.follow_form_buffs();
    })?;
    fire_player_unit_aura(state)
}

pub(super) fn add_buff(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = i32::from_stack(state, 1)?;
    let name = String::from_stack(state, 2)?;
    let icon = icon_string_from_stack(state, 3)?;
    let duration = f64::from_stack(state, 4)?;
    let stacks = i32::from_stack(state, 5)?;
    let caster = opt_string_stack(state, 6, "player");
    change_buffs(state, |sim| {
        let mut buff = build_admin_buff(sim, spell_id, name, icon, duration, stacks);
        buff.is_from_player_or_player_pet = caster == "player" || caster == "pet";
        buff.source_unit = caster;
        sim.player.buffs.push(buff);
    })?;
    Ok(0)
}

pub(super) fn add_debuff(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = i32::from_stack(state, 1)?;
    let name = String::from_stack(state, 2)?;
    let icon = icon_string_from_stack(state, 3)?;
    let duration = f64::from_stack(state, 4)?;
    let stacks = i32::from_stack(state, 5)?;
    let dispel_type = match opt_string_stack(state, 6, "") {
        s if s.is_empty() => None,
        s => Some(s),
    };
    {
        let mut st = borrow_state_mut(state)?;
        let is_helpful = false;
        let debuff = build_admin_aura(
            &st,
            AdminAuraInput {
                spell_id,
                name,
                icon: AuraIcon::FileId(icon.parse::<i32>().unwrap_or(0)),
                duration,
                stacks,
                is_helpful,
                dispel_type,
            },
        );
        st.player.buffs.push(debuff);
    }
    fire_player_unit_aura(state)?;
    Ok(0)
}

pub(super) fn remove_buff(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = i32::from_stack(state, 1)?;
    change_buffs(state, |sim| {
        sim.player.buffs.retain(|a| a.spell_id != spell_id);
    })?;
    Ok(0)
}

pub(super) fn clear_buffs(state: &mut LuaState) -> LuaResult<u32> {
    change_buffs(state, |sim| sim.player.buffs.clear())?;
    Ok(0)
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    const ADD_DEBUFF: &str = r#"A_Admin.ClearBuffs(); A_Admin.AddDebuff(589, "Shadow Word: Pain", "136207", 30, 1, "Magic")"#;

    #[test]
    fn add_debuff_populates_player_harmful_aura_queries() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(ADD_DEBUFF).unwrap();
        env.exec(
            r#"
            local aura = C_UnitAuras.GetAuraDataByIndex("player", 1, "HARMFUL")
            assert(aura.name == "Shadow Word: Pain" and aura.dispelName == "Magic")
            "#,
        )
        .unwrap();
    }

    /// Wrath `FrameXML/BuffFrame.lua:125` reads `name, rank, texture, count, debuffType, ...`;
    /// the other Classic clients have no `rank`.
    #[cfg(not(modern_retail_api))]
    #[test]
    fn add_debuff_populates_unit_debuff() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(ADD_DEBUFF).unwrap();
        let dispel_index = if cfg!(feature = "client-wrath") { 5 } else { 4 };
        env.exec(&format!(
            r#"
            local fields = {{UnitDebuff("player", 1)}}
            assert(fields[1] == "Shadow Word: Pain" and fields[{dispel_index}] == "Magic")
            "#
        ))
        .unwrap();
    }
}
