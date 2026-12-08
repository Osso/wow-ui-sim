//! Best-guess Azerite ring catalog, supplied by the scenario host.
use super::{build_selection_key, resolve_location_item_id};
use crate::c_api::helpers::set_table_array;
use crate::c_api::item_spell::parse_item_id_key;
use crate::c_api::tooltip_power_catalog_data::AZERITE_POWER_SPELLS;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_table, create_table_with_fields,
};
use crate::lua_api::state::{AzeriteEmpoweredItemState, AzeriteEmpoweredSelectionKey, SimState};
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use crate::lua_bridge::TableBuilder;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use std::collections::HashMap;

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Catalog {
    pub items: HashMap<i32, HashMap<i32, Vec<Tier>>>,
    pub powers: HashMap<i32, Power>,
    pub heart_power_level: i32,
    pub heart_equipped: bool,
}

impl Catalog {
    pub(crate) fn spell_for_power(&self, power_id: i32) -> Option<u32> {
        let key = u32::try_from(power_id).ok()?;
        if let Some(power) = self.powers.get(&power_id) {
            return u32::try_from(power.spell_id).ok();
        }
        let index = AZERITE_POWER_SPELLS
            .binary_search_by_key(&key, |&(id, _)| id)
            .ok()?;
        Some(AZERITE_POWER_SPELLS[index].1)
    }
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tier {
    #[serde(rename = "azeritePowerIDs")]
    pub azerite_power_ids: Vec<i32>,
    pub unlock_level: i32,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Power {
    #[serde(rename = "spellID")]
    pub spell_id: i32,
    pub specs: Vec<Spec>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Spec {
    #[serde(rename = "classID")]
    pub class_id: i32,
    #[serde(rename = "specID")]
    pub spec_id: i32,
}

pub(super) fn register(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    for (name, method) in [
        (
            "CanSelectPower",
            can_select as fn(&mut LuaState) -> LuaResult<u32>,
        ),
        ("GetAllTierInfo", tiers_for_location),
        ("GetAllTierInfoByItemID", tiers_for_item),
        ("GetPowerInfo", power_info),
        ("GetSpecsForPower", specs_for_power),
        ("HasAnyUnselectedPowers", has_unselected),
        ("HasBeenViewed", has_been_viewed),
        ("IsAzeritePreviewSourceDisplayable", preview_displayable),
        ("IsPowerSelected", power_selected),
        ("SetHasBeenViewed", mark_viewed),
    ] {
        table_set_rust_fn_static(state, ns, name, method)?;
    }
    Ok(())
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        builder.set_function("SetAzeriteEmpoweredCatalog", supply_catalog)
    } else {
        Ok(builder)
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn supply_catalog(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let catalog: Catalog = serde_json::from_str(&json)
        .map_err(|e| runtime_error(format!("SetAzeriteEmpoweredCatalog: {e}")))?;
    let mut host = borrow_state_mut(state)?;
    host.azerite_empowered.empowered_items = catalog.items.keys().copied().collect();
    host.azerite_empowered.heart_equipped = catalog.heart_equipped;
    host.azerite_empowered.catalog = catalog;
    Ok(0)
}

fn item_tiers(host: &SimState, item: i32, class: i32) -> &[Tier] {
    host.azerite_empowered
        .catalog
        .items
        .get(&item)
        .and_then(|classes| classes.get(&class))
        .map_or(&[], Vec::as_slice)
}

fn read_item_and_class(state: &mut LuaState) -> LuaResult<(i32, i32)> {
    let value = stack_val(state, 1);
    let item = parse_item_id_key(state, value)
        .and_then(|id| i32::try_from(id).ok())
        .ok_or_else(|| runtime_error("expected item ID or link"))?;
    let class = Option::<i32>::from_stack(state, 2)?
        .unwrap_or(borrow_state(state)?.player.class_index as i32);
    Ok((item, class))
}

fn tiers_for_item(state: &mut LuaState) -> LuaResult<u32> {
    let (item, class) = read_item_and_class(state)?;
    let tiers = item_tiers(&*borrow_state(state)?, item, class).to_vec();
    push_tiers(state, &tiers)
}

fn tiers_for_location(state: &mut LuaState) -> LuaResult<u32> {
    let item = resolve_location_item_id(state, 1);
    let tiers = {
        let host = borrow_state(state)?;
        item.map_or_else(Vec::new, |id| {
            item_tiers(&host, id, host.player.class_index as i32).to_vec()
        })
    };
    push_tiers(state, &tiers)
}

fn push_tiers(state: &mut LuaState, tiers: &[Tier]) -> LuaResult<u32> {
    let array = create_table(state);
    state.push(array);
    for (i, tier) in tiers.iter().enumerate() {
        let powers = create_table(state);
        for (j, power) in tier.azerite_power_ids.iter().enumerate() {
            set_table_array(state, powers, j as i64 + 1, Val::Num(f64::from(*power)));
        }
        let row = create_table_with_fields(
            state,
            &[
                ("azeritePowerIDs", powers),
                ("unlockLevel", Val::Num(f64::from(tier.unlock_level))),
            ],
        );
        set_table_array(state, array, i as i64 + 1, row);
    }
    Ok(1)
}

fn preview_displayable(state: &mut LuaState) -> LuaResult<u32> {
    let (item, class) = read_item_and_class(state)?;
    let present = !item_tiers(&*borrow_state(state)?, item, class).is_empty();
    state.push(Val::Bool(present));
    Ok(1)
}

fn power_info(state: &mut LuaState) -> LuaResult<u32> {
    let power = i32::from_stack(state, 1)?;
    let spell = borrow_state(state)?
        .azerite_empowered
        .catalog
        .spell_for_power(power);
    let Some(spell) = spell else {
        return Ok(0);
    };
    let row = create_table_with_fields(
        state,
        &[
            ("azeritePowerID", Val::Num(f64::from(power))),
            ("spellID", Val::Num(f64::from(spell))),
        ],
    );
    state.push(row);
    Ok(1)
}

fn specs_for_power(state: &mut LuaState) -> LuaResult<u32> {
    let power = i32::from_stack(state, 1)?;
    let specs = borrow_state(state)?
        .azerite_empowered
        .catalog
        .powers
        .get(&power)
        .map(|p| p.specs.clone());
    let Some(specs) = specs else {
        return Ok(0);
    };
    let array = create_table(state);
    state.push(array);
    for (i, spec) in specs.iter().enumerate() {
        let row = create_table_with_fields(
            state,
            &[
                ("classID", Val::Num(f64::from(spec.class_id))),
                ("specID", Val::Num(f64::from(spec.spec_id))),
            ],
        );
        set_table_array(state, array, i as i64 + 1, row);
    }
    Ok(1)
}

fn selections<'a>(
    model: &'a AzeriteEmpoweredItemState,
    key: &AzeriteEmpoweredSelectionKey,
) -> &'a [i32] {
    model.selections.get(key).map_or(&[], Vec::as_slice)
}

fn power_selected(state: &mut LuaState) -> LuaResult<u32> {
    let key = build_selection_key(state, 1);
    let power = i32::from_stack(state, 2)?;
    let yes = key.is_some_and(|k| {
        borrow_state(state)
            .is_ok_and(|host| selections(&host.azerite_empowered, &k).contains(&power))
    });
    state.push(Val::Bool(yes));
    Ok(1)
}

fn has_unselected(state: &mut LuaState) -> LuaResult<u32> {
    let key = build_selection_key(state, 1);
    let yes = if let Some(key) = key {
        let host = borrow_state(state)?;
        let model = &host.azerite_empowered;
        let selected = selections(model, &key);
        model.heart_equipped
            && item_tiers(&host, key.item_id, host.player.class_index as i32)
                .iter()
                .any(|tier| {
                    tier.unlock_level <= model.catalog.heart_power_level
                        && !tier
                            .azerite_power_ids
                            .iter()
                            .any(|id| selected.contains(id))
                })
    } else {
        false
    };
    state.push(Val::Bool(yes));
    Ok(1)
}

fn can_select(state: &mut LuaState) -> LuaResult<u32> {
    let key = build_selection_key(state, 1);
    let power = i32::from_stack(state, 2)?;
    let allowed = if let Some(key) = key {
        can_select_power(&*borrow_state(state)?, &key, power)
    } else {
        false
    };
    state.push(Val::Bool(allowed));
    Ok(1)
}

pub(super) fn can_select_power(
    host: &SimState,
    key: &AzeriteEmpoweredSelectionKey,
    power: i32,
) -> bool {
    let model = &host.azerite_empowered;
    if !model.heart_equipped {
        return false;
    }
    let selected = selections(model, key);
    item_tiers(host, key.item_id, host.player.class_index as i32)
        .iter()
        .any(|tier| {
            tier.unlock_level <= model.catalog.heart_power_level
                && tier.azerite_power_ids.contains(&power)
                && !tier
                    .azerite_power_ids
                    .iter()
                    .any(|id| selected.contains(id))
        })
}

fn has_been_viewed(state: &mut LuaState) -> LuaResult<u32> {
    let key = build_selection_key(state, 1);
    let yes = key.is_some_and(|k| {
        borrow_state(state).is_ok_and(|host| host.azerite_empowered.viewed.contains(&k))
    });
    state.push(Val::Bool(yes));
    Ok(1)
}

fn mark_viewed(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(key) = build_selection_key(state, 1) {
        let mut host = borrow_state_mut(state)?;
        if host
            .azerite_empowered
            .empowered_items
            .contains(&key.item_id)
        {
            host.azerite_empowered.viewed.insert(key);
        }
    }
    Ok(0)
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn azerite_catalog_tracks_rings_and_distinct_items() {
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.exec(r#"
        local _, _, class = UnitClass('player')
        local a, b = {equipmentSlotIndex=1}, {equipmentSlotIndex=3}
        A_Admin.EquipItem(1, 221125); A_Admin.EquipItem(3, 221140)
        A_Admin.SetAzeriteEmpoweredCatalog(string.format('{"heartEquipped":true,"heartPowerLevel":15,"items":{"221125":{"%d":[{"azeritePowerIDs":[10,11],"unlockLevel":5}]},"221140":{"%d":[{"azeritePowerIDs":[20],"unlockLevel":25}]}},"powers":{"10":{"spellID":123,"specs":[{"classID":%d,"specID":70}]},"20":{"spellID":456,"specs":[]}}}', class,class,class))
        assert(C_AzeriteEmpoweredItem.GetAllTierInfo(a)[1].unlockLevel==5)
        assert(C_AzeriteEmpoweredItem.GetAllTierInfoByItemID(221140,class)[1].unlockLevel==25)
        assert(C_AzeriteEmpoweredItem.GetPowerInfo(10).spellID==123 and C_AzeriteEmpoweredItem.GetPowerInfo(20).spellID==456)
        assert(#C_AzeriteEmpoweredItem.GetSpecsForPower(10)==1 and #C_AzeriteEmpoweredItem.GetSpecsForPower(20)==0)
        assert(C_AzeriteEmpoweredItem.IsAzeritePreviewSourceDisplayable(221125,class) and not C_AzeriteEmpoweredItem.IsAzeritePreviewSourceDisplayable(221125,class+100))
        assert(C_AzeriteEmpoweredItem.CanSelectPower(a,10) and not C_AzeriteEmpoweredItem.CanSelectPower(b,20))
        assert(C_AzeriteEmpoweredItem.HasAnyUnselectedPowers(a) and not C_AzeriteEmpoweredItem.HasAnyUnselectedPowers(b))
        C_AzeriteEmpoweredItem.SetHasBeenViewed(a)
        assert(C_AzeriteEmpoweredItem.HasBeenViewed(a) and not C_AzeriteEmpoweredItem.HasBeenViewed(b))
        assert(C_AzeriteEmpoweredItem.SelectPower(a,10))
        assert(C_AzeriteEmpoweredItem.IsPowerSelected(a,10) and not C_AzeriteEmpoweredItem.IsPowerSelected(a,11))
        assert(not C_AzeriteEmpoweredItem.CanSelectPower(a,11) and not C_AzeriteEmpoweredItem.HasAnyUnselectedPowers(a))
        assert(not C_AzeriteEmpoweredItem.HasAnyUnselectedPowers(b) and not C_AzeriteEmpoweredItem.SelectPower(b,20))
    "#).unwrap();
}
