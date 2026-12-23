//! Exact source-ID lookup with authenticated secret-selector access.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{
    borrow_state, create_string, create_table, table_set, val_to_string,
};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

use super::AppearanceSourceInfo;

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "GetAppearanceSourceInfo",
        get_appearance_source_info,
    )?;
    table_set_rust_fn_static(state, namespace, "IsNewAppearance", is_new_appearance)?;
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
            | crate::client_profile::ClientProfile::Mists
    ) {
        register_source_details(state, namespace)?;
    }
    Ok(())
}

fn register_source_details(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    // Retail TransmogItemsDocumentation.lua:60,598,630; Forever:60,599,631.
    table_set_rust_fn_static(state, namespace, "GetSourceIcon", source_icon)?;
    table_set_rust_fn_static(state, namespace, "GetSourceItemID", source_item_id)?;
    table_set_rust_fn_static(state, namespace, "ClearNewAppearance", clear_new_appearance)
}

fn source_icon(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_source_id(state)?;
    let record = {
        let sim = borrow_state(state)?;
        super::read_source_info(&sim, id)
    };
    let Some(record) = record else {
        return Ok(0);
    };
    state.push(Val::Num(record.icon as f64));
    Ok(1)
}

fn source_item_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_source_id(state)?;
    let record = {
        let sim = borrow_state(state)?;
        super::read_source_info(&sim, id)
    };
    let item = record
        .and_then(|row| crate::c_api::item_descriptor::parse_bounded_item_link(&row.item_link));
    let Some(item) = item else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(item.descriptor.item_id)));
    Ok(1)
}

fn clear_new_appearance(state: &mut LuaState) -> LuaResult<u32> {
    let visual_id = read_source_id(state)?;
    let matching_sources = {
        let sim = borrow_state(state)?;
        sim.transmog_new_sources
            .iter()
            .copied()
            .filter(|id| {
                super::read_source_info(&sim, *id)
                    .is_some_and(|row| row.item_appearance_id == visual_id)
            })
            .collect::<Vec<_>>()
    };
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    for source in matching_sources {
        sim.transmog_new_sources.remove(&source);
    }
    Ok(0)
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn supplied_transmog_source_details_and_new_visuals() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.AddTransmogAppearance(990001, 1, 6948)
        local a = C_TransmogCollection.GetLatestAppearance()
        A_Admin.AddTransmogAppearance(990002, 4, 7005)
        local b = C_TransmogCollection.GetLatestAppearance()
        assert(a ~= b)
        assert(C_TransmogCollection.GetSourceItemID(990001) == 6948)
        assert(C_TransmogCollection.GetSourceItemID(990002) == 7005)
        local _, _, _, _, _, _, _, _, _, iconA = C_Item.GetItemInfo(6948)
        local _, _, _, _, _, _, _, _, _, iconB = C_Item.GetItemInfo(7005)
        assert(iconA and iconB and iconA ~= iconB)
        assert(C_TransmogCollection.GetSourceIcon(990001) == iconA)
        assert(C_TransmogCollection.GetSourceIcon(990002) == iconB)
        A_Admin.SetNewTransmogSources('[990001,990002]')
        assert(C_TransmogCollection.IsNewAppearance(a) and C_TransmogCollection.IsNewAppearance(b))
        C_TransmogCollection.ClearNewAppearance(a)
        assert(not C_TransmogCollection.IsNewAppearance(a) and C_TransmogCollection.IsNewAppearance(b))
        C_TransmogCollection.ClearNewAppearance(b)
        assert(not C_TransmogCollection.IsNewAppearance(b))
    "#).unwrap();
}

fn is_new_appearance(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let number = match value {
        Val::Num(number) => Some(number),
        Val::Str(_) => val_to_string(state, value).and_then(|s| s.trim().parse::<f64>().ok()),
        _ => None,
    }
    .filter(|n| n.is_finite() && *n >= f64::from(i32::MIN) && *n <= f64::from(i32::MAX))
    .ok_or_else(|| rilua::runtime_error("IsNewAppearance requires a numeric visualID"))?;
    let visual_id = number as i32;
    let sim = borrow_state(state)?;
    let is_new = sim.transmog_new_sources.iter().any(|id| {
        super::read_source_info(&sim, *id)
            .is_some_and(|source| source.item_appearance_id == i64::from(visual_id))
    });
    drop(sim);
    state.push(Val::Bool(is_new));
    Ok(1)
}

pub(crate) fn read_source_id(state: &LuaState) -> LuaResult<i64> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    read_numeric_source_id(value)
}

fn read_numeric_source_id(value: Val) -> LuaResult<i64> {
    let Val::Num(number) = value else {
        return Err(rilua::runtime_error(
            "itemModifiedAppearanceID requires a number",
        ));
    };
    // Reject non-integral/out-of-range keys rather than truncating into another record.
    if !number.is_finite()
        || number.fract() != 0.0
        || number < i64::MIN as f64
        || number >= -(i64::MIN as f64)
    {
        return Err(rilua::runtime_error(
            "itemModifiedAppearanceID requires an integer representable as i64",
        ));
    }
    Ok(number as i64)
}

fn read_appearance_source_id(state: &LuaState) -> LuaResult<i64> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    if ACTIVE != ClientProfile::Retail || !matches!(value, Val::Str(_)) {
        return read_numeric_source_id(value);
    }
    // R88h242: Retail receives a numeric string, checks its signed 32-bit
    // range, then truncates toward zero. Leave the shared numeric reader alone.
    val_to_string(state, value)
        .and_then(|text| text.trim().parse::<f64>().ok())
        .filter(|number| (f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(number))
        .map(|number| i64::from(number as i32))
        .ok_or_else(|| {
            rilua::runtime_error("itemModifiedAppearanceID requires a numeric source ID")
        })
}

fn get_appearance_source_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_appearance_source_id(state)?;
    let record = {
        let sim = borrow_state(state)?;
        super::read_source_info(&sim, id)
    };
    let Some(record) = record else { return Ok(0) };
    let table = build_source_table(state, &record);
    state.push(table);
    Ok(1)
}

pub(crate) fn build_source_table(state: &mut LuaState, record: &AppearanceSourceInfo) -> Val {
    let table = create_table(state);
    for (key, value) in [
        ("category", record.category as f64),
        ("itemAppearanceID", record.item_appearance_id as f64),
        ("icon", record.icon as f64),
        ("itemSubclass", record.item_subclass as f64),
    ] {
        table_set(state, table, key, Val::Num(value));
    }
    for (key, value) in [
        ("canHaveIllusion", record.can_have_illusion),
        ("isCollected", record.is_collected),
        (
            "ignoreModelAttachmentChecksForIllusion",
            record.ignore_model_attachment_checks_for_illusion,
        ),
    ] {
        table_set(state, table, key, Val::Bool(value));
    }
    for (key, value) in [
        ("itemLink", record.item_link.as_str()),
        ("transmoglink", record.transmoglink.as_str()),
    ] {
        let value = create_string(state, value);
        table_set(state, table, key, value);
    }
    if let Some(source_type) = record.source_type {
        table_set(state, table, "sourceType", Val::Num(source_type as f64));
    }
    table
}
