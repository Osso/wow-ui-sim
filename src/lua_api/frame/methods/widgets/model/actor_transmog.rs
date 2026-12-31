//! INFERRED non-rendered actor preview state of each client but Wrath. Retail and Forever
//! FrameAPIModelSceneFrameActorDocumentation.lua:87–116,272–289,325–343,377.
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, create_table, frame_id_from_stack,
    table_get_static, table_set_num,
};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};
use sim_widget::widget::ModelWidgetState;

// INVSLOT_LAST_EQUIPPED = INVSLOT_TABARD (Constants.lua:155); ranged = 18.
const LAST_SLOT: usize = 19;
const RANGED_SLOT: usize = 18;

pub(super) fn register(state: &mut LuaState, index: GcRef<Table>) -> LuaResult<()> {
    let methods: &[(&str, rilua::RustFn)] = &[
        ("GetItemTransmogInfo", get_preview),
        ("GetItemTransmogInfoList", get_preview_list),
        ("SetItemTransmogInfo", set_preview),
        ("UndressSlot", undress_slot),
        ("Dress", dress),
        ("DressPlayerSlot", dress_player_slot),
        ("SetSheathedCategory", set_sheathe_category),
    ];
    for &(name, function) in methods {
        table_set_rust_fn(state, index, name, function)?;
    }
    Ok(())
}

pub(super) fn clear_preview(model: &mut ModelWidgetState) {
    model.item_transmog = Default::default();
    model.sheathe_categories = Default::default();
}

pub(super) fn dress_by_unit(state: &mut LuaState, actor: u64, unit: Option<&str>) -> LuaResult<()> {
    let sheathed = matches!(stack_val(state, 3), Val::Bool(true));
    let auto_dress = matches!(stack_val(state, 4), Val::Bool(true));
    let mut host = borrow_state_mut(state)?;
    let items = if unit == Some("player") && auto_dress {
        player_appearances(&host)
    } else {
        Default::default()
    };
    if let Some(frame) = host.widgets.get_mut_visual(actor) {
        let model = frame.model_state_mut();
        clear_preview(model);
        model.item_transmog = items;
        model.sheathed = sheathed;
    }
    Ok(())
}

fn player_appearances(host: &crate::lua_api::SimState) -> [[i32; 3]; LAST_SLOT] {
    let mut items = [[0; 3]; LAST_SLOT];
    for (&slot, item) in &host.player.equipped_items {
        if let (Some(index), Some(info)) = (slot_index(slot as usize), item.applied_transmog) {
            items[index] = [
                info.appearance_id,
                info.secondary_appearance_id,
                info.illusion_id,
            ];
        }
    }
    items
}

/// INFERRED: the preview takes the appearances of the equipment of the player.
fn dress(state: &mut LuaState) -> LuaResult<u32> {
    let actor = frame_id_from_stack(state, 1)?;
    let mut host = borrow_state_mut(state)?;
    let items = player_appearances(&host);
    if let Some(frame) = host.widgets.get_mut_visual(actor) {
        frame.model_state_mut().item_transmog = items;
    }
    Ok(0)
}

fn dress_player_slot(state: &mut LuaState) -> LuaResult<u32> {
    let actor = frame_id_from_stack(state, 1)?;
    if let Some(index) = slot_index(u32::from_stack(state, 2)? as usize) {
        let items = player_appearances(&*borrow_state(state)?);
        update_preview(state, actor, index, items[index])?;
    }
    Ok(0)
}

fn slot_index(slot: usize) -> Option<usize> {
    (1..=LAST_SLOT).contains(&slot).then(|| slot - 1)
}

fn row(state: &mut LuaState, values: [i32; 3]) -> LuaResult<Val> {
    let global = Val::Table(state.global);
    let util = table_get_static(state, global, "ItemUtil");
    let create = table_get_static(state, util, "CreateItemTransmogInfo");
    let args = values.map(|id| Val::Num(f64::from(id)));
    call_function_state(state, create, &args)
}

fn preview_items(state: &LuaState, actor: u64) -> LuaResult<[[i32; 3]; LAST_SLOT]> {
    Ok(borrow_state(state)?
        .widgets
        .get(actor)
        .ok_or_else(|| runtime_error("unknown model actor"))?
        .model_state()
        .item_transmog)
}

fn get_preview(state: &mut LuaState) -> LuaResult<u32> {
    let actor = frame_id_from_stack(state, 1)?;
    let slot = u32::from_stack(state, 2)? as usize;
    let Some(index) = slot_index(slot) else {
        return Ok(0);
    };
    let values = preview_items(state, actor)?[index];
    let value = row(state, values)?;
    state.push(value);
    Ok(1)
}

fn get_preview_list(state: &mut LuaState) -> LuaResult<u32> {
    let actor = frame_id_from_stack(state, 1)?;
    let items = preview_items(state, actor)?;
    let array = create_table(state);
    let Val::Table(table) = array else {
        unreachable!()
    };
    for (index, values) in items.into_iter().enumerate() {
        let value = row(state, values)?;
        table_set_num(state, table, (index + 1) as f64, value);
    }
    state.push(array);
    Ok(1)
}

fn read_preview_info(state: &mut LuaState) -> LuaResult<[i32; 3]> {
    let info = stack_val(state, 2);
    let mut ids = [0; 3];
    for (index, key) in ["appearanceID", "secondaryAppearanceID", "illusionID"]
        .into_iter()
        .enumerate()
    {
        let Val::Num(id) = table_get_static(state, info, key) else {
            return Err(runtime_error("expected ItemTransmogInfo"));
        };
        ids[index] = id as i32;
    }
    Ok(ids)
}

fn set_preview(state: &mut LuaState) -> LuaResult<u32> {
    let actor = frame_id_from_stack(state, 1)?;
    let ids = read_preview_info(state)?;
    // Camelot Transmog.lua:1473–1486 uses nil specifically for ranged preview.
    let slot = Option::<u32>::from_stack(state, 3)?.map_or(RANGED_SLOT, |slot| slot as usize);
    let result = if let Some(index) = slot_index(slot) {
        update_preview(state, actor, index, ids)?;
        0 // ItemTryOnReason.Success (UIModelInfoSharedDocumentation.lua:13)
    } else {
        2
    }; // NotEquippable
    state.push(Val::Num(f64::from(result)));
    Ok(1)
}

fn update_preview(state: &mut LuaState, actor: u64, index: usize, ids: [i32; 3]) -> LuaResult<()> {
    let mut host = borrow_state_mut(state)?;
    let frame = host
        .widgets
        .get_mut_visual(actor)
        .ok_or_else(|| runtime_error("unknown model actor"))?;
    frame.model_state_mut().item_transmog[index] = ids;
    Ok(())
}

fn undress_slot(state: &mut LuaState) -> LuaResult<u32> {
    let actor = frame_id_from_stack(state, 1)?;
    if let Some(index) = slot_index(u32::from_stack(state, 2)? as usize) {
        update_preview(state, actor, index, [0; 3])?;
    }
    Ok(0)
}

fn set_sheathe_category(state: &mut LuaState) -> LuaResult<u32> {
    let actor = frame_id_from_stack(state, 1)?;
    let index = slot_index(u32::from_stack(state, 2)? as usize);
    let category = i32::from_stack(state, 3)?;
    if let (Some(index), Some(frame)) = (
        index,
        borrow_state_mut(state)?.widgets.get_mut_visual(actor),
    ) {
        frame.model_state_mut().sheathe_categories[index] = category;
    }
    Ok(0)
}
