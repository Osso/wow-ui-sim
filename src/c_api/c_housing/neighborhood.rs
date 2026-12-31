//! Host-supplied cornerstone interaction and neighborhood observations.

use super::current_house::{HouseInfo, encode_house_info};
use super::plot_purchase::PlotOffer;
use crate::c_api::{global_val, helpers::ensure_namespace};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, create_string, create_table, table_set,
    table_set_num,
};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val, runtime_error};

/// `Enum.HousingPlotOwnerType`: None and Self.
const PLOT_WITHOUT_OWNER: i32 = 0;
const PLOT_OF_PLAYER: i32 = 3;

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct NeighborhoodState {
    cornerstone: Option<Cornerstone>,
    can_return_after_visit: bool,
    is_owner: bool,
    plots: Vec<Plot>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Cornerstone {
    house: HouseInfo,
    neighborhood: NeighborhoodInfo,
    purchase_mode: i32,
    discounted_move_price: f64,
    move_cooldown_time: f64,
    previous_house_identifier: String,
    cant_purchase_reason: i32,
    plot_available: bool,
    plot_owned: bool,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NeighborhoodInfo {
    neighborhood_type: i32,
    neighborhood_owner_type: i32,
    neighborhood_name: String,
    #[serde(rename = "neighborhoodGUID")]
    neighborhood_guid: String,
    #[serde(rename = "ownerGUID")]
    owner_guid: String,
    suggestion_reason: Option<i32>,
    owner_name: Option<String>,
    location_name: Option<String>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Plot {
    #[serde(rename = "plotID")]
    plot_id: i32,
    #[serde(rename = "plotDataID")]
    plot_data_id: i32,
    name: String,
    x: f64,
    y: f64,
    owner_type: i32,
    plot_cost: Option<f64>,
    owner_name: Option<String>,
}

impl NeighborhoodState {
    #[cfg(modern_retail_api)]
    pub(super) fn has_plot(&self, plot_id: i32) -> bool {
        self.plots.iter().any(|plot| plot.plot_id == plot_id)
    }

    pub(super) fn offered_plot(&self) -> Option<PlotOffer> {
        let stone = self.cornerstone.as_ref()?;
        let mut house = stone.house.clone();
        house.neighborhood_name = Some(stone.neighborhood.neighborhood_name.clone());
        house.neighborhood_guid = Some(stone.neighborhood.neighborhood_guid.clone());
        Some(PlotOffer {
            neighborhood_guid: stone.neighborhood.neighborhood_guid.clone(),
            plot_id: house.plot_id as i32,
            purchase_price: house.plot_cost.unwrap_or_default(),
            move_price: stone.discounted_move_price,
            previous_house: stone.previous_house_identifier.clone(),
            house,
        })
    }

    pub(super) fn occupy_plot(&mut self, plot_id: i32, owner: String) {
        self.set_plot_owner(plot_id, PLOT_OF_PLAYER, Some(owner));
        if let Some(stone) = self.cornerstone.as_mut()
            && stone.house.plot_id as i32 == plot_id
        {
            stone.plot_available = false;
            stone.plot_owned = true;
        }
    }

    pub(crate) fn vacate_plot(&mut self, plot_id: i32) {
        self.set_plot_owner(plot_id, PLOT_WITHOUT_OWNER, None);
    }

    fn set_plot_owner(&mut self, plot_id: i32, owner_type: i32, owner_name: Option<String>) {
        if let Some(plot) = self.plots.iter_mut().find(|plot| plot.plot_id == plot_id) {
            plot.owner_type = owner_type;
            plot.owner_name = owner_name;
        }
    }

    pub(super) fn cornerstone_is_open(&self, plot_id: i32) -> bool {
        self.cornerstone
            .as_ref()
            .is_some_and(|stone| stone.house.plot_id as i32 == plot_id)
    }

    pub(super) fn close_cornerstone(&mut self) {
        self.cornerstone = None;
    }

    pub(crate) fn set_owner(&mut self, is_owner: bool) {
        self.is_owner = is_owner;
    }
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_HousingNeighborhood")?;
    let methods: &[(&str, RustFn)] = &[
        ("CanReturnAfterVisitingHouse", can_return),
        ("GetCornerstoneHouseInfo", house_info),
        ("GetCornerstoneNeighborhoodInfo", neighborhood_info),
        ("GetCornerstonePurchaseMode", purchase_mode),
        ("GetDiscountedMovePrice", move_price),
        ("GetMoveCooldownTime", move_cooldown),
        ("GetNeighborhoodMapData", map_data),
        ("GetNeighborhoodPlotName", plot_name),
        ("GetPreviousHouseIdentifier", previous_house),
        ("HasPermissionToPurchase", purchase_reason),
        ("IsNeighborhoodOwner", is_owner),
        ("IsPlotAvailableForPurchase", plot_available),
        ("IsPlotOwnedByPlayer", plot_owned),
        ("OnCornerstoneClosed", close_cornerstone),
    ];
    for &(name, method) in methods {
        table_set_rust_fn_static(state, ns, name, method)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetHousingNeighborhoodState", supply)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let observation: NeighborhoodState = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("invalid neighborhood observation: {error}")))?;
    borrow_state_mut(state)?.housing.neighborhood = observation;
    Ok(0)
}

fn project(state: &mut LuaState, getter: impl FnOnce(&NeighborhoodState) -> Val) -> LuaResult<u32> {
    let value = getter(&borrow_state(state)?.housing.neighborhood);
    state.push(value);
    Ok(1)
}

fn project_cornerstone(
    state: &mut LuaState,
    getter: impl FnOnce(&Cornerstone) -> Val,
) -> LuaResult<u32> {
    project(state, |n| n.cornerstone.as_ref().map_or(Val::Nil, getter))
}

fn can_return(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |n| Val::Bool(n.can_return_after_visit))
}

fn is_owner(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |n| Val::Bool(n.is_owner))
}

fn plot_available(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |n| {
        Val::Bool(n.cornerstone.as_ref().is_some_and(|c| c.plot_available))
    })
}

fn plot_owned(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |n| {
        Val::Bool(n.cornerstone.as_ref().is_some_and(|c| c.plot_owned))
    })
}

fn purchase_mode(state: &mut LuaState) -> LuaResult<u32> {
    project_cornerstone(state, |c| Val::Num(c.purchase_mode.into()))
}

fn move_price(state: &mut LuaState) -> LuaResult<u32> {
    project_cornerstone(state, |c| Val::Num(c.discounted_move_price))
}

fn move_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    project_cornerstone(state, |c| Val::Num(c.move_cooldown_time))
}

fn purchase_reason(state: &mut LuaState) -> LuaResult<u32> {
    project_cornerstone(state, |c| Val::Num(c.cant_purchase_reason.into()))
}

fn house_info(state: &mut LuaState) -> LuaResult<u32> {
    let info = borrow_state(state)?
        .housing
        .neighborhood
        .cornerstone
        .as_ref()
        .map(|c| c.house.clone());
    let value = info.map_or(Val::Nil, |h| encode_house_info(state, h));
    state.push(value);
    Ok(1)
}

fn neighborhood_info(state: &mut LuaState) -> LuaResult<u32> {
    let info = borrow_state(state)?
        .housing
        .neighborhood
        .cornerstone
        .as_ref()
        .map(|c| c.neighborhood.clone());
    let value = info.map_or(Val::Nil, |n| encode_neighborhood(state, n));
    state.push(value);
    Ok(1)
}

fn encode_neighborhood(state: &mut LuaState, n: NeighborhoodInfo) -> Val {
    let row = create_table(state);
    table_set(
        state,
        row,
        "neighborhoodType",
        Val::Num(n.neighborhood_type.into()),
    );
    table_set(
        state,
        row,
        "neighborhoodOwnerType",
        Val::Num(n.neighborhood_owner_type.into()),
    );
    for (key, value) in [
        ("neighborhoodName", Some(n.neighborhood_name)),
        ("neighborhoodGUID", Some(n.neighborhood_guid)),
        ("ownerGUID", Some(n.owner_guid)),
        ("ownerName", n.owner_name),
        ("locationName", n.location_name),
    ] {
        set_text(state, row, key, value);
    }
    if let Some(reason) = n.suggestion_reason {
        table_set(state, row, "suggestionReason", Val::Num(reason.into()));
    }
    row
}

fn set_text(state: &mut LuaState, row: Val, key: &str, text: Option<String>) {
    if let Some(text) = text {
        let value = create_string(state, &text);
        table_set(state, row, key, value);
    }
}

fn previous_house(state: &mut LuaState) -> LuaResult<u32> {
    let name = borrow_state(state)?
        .housing
        .neighborhood
        .cornerstone
        .as_ref()
        .map(|c| c.previous_house_identifier.clone());
    let value = name.map_or(Val::Nil, |name| create_string(state, &name));
    state.push(value);
    Ok(1)
}

fn plot_name(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let name = borrow_state(state)?
        .housing
        .neighborhood
        .plots
        .iter()
        .find(|p| p.plot_id == id)
        .map(|p| p.name.clone())
        .unwrap_or_default();
    let value = create_string(state, &name);
    state.push(value);
    Ok(1)
}

fn close_cornerstone(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .housing
        .neighborhood
        .close_cornerstone();
    Ok(0)
}

fn map_data(state: &mut LuaState) -> LuaResult<u32> {
    let plots = borrow_state(state)?.housing.neighborhood.plots.clone();
    let Val::Table(rows) = create_table(state) else {
        unreachable!()
    };
    state.push(Val::Table(rows)); // Rooted while CreateVector2D runs Lua.
    for (index, plot) in plots.into_iter().enumerate() {
        let row = encode_plot(state, plot)?;
        table_set_num(state, rows, (index + 1) as f64, row);
    }
    Ok(1)
}

fn encode_plot(state: &mut LuaState, plot: Plot) -> LuaResult<Val> {
    let saved_top = state.top;
    let row = create_table(state);
    state.push(row);
    let factory = global_val(state, "CreateVector2D");
    let position = call_function_state(state, factory, &[Val::Num(plot.x), Val::Num(plot.y)]);
    state.top = saved_top;
    let position = position?;
    table_set(state, row, "mapPosition", position);
    table_set(state, row, "plotID", Val::Num(plot.plot_id.into()));
    table_set(state, row, "plotDataID", Val::Num(plot.plot_data_id.into()));
    table_set(state, row, "ownerType", Val::Num(plot.owner_type.into()));
    if let Some(cost) = plot.plot_cost {
        table_set(state, row, "plotCost", Val::Num(cost));
    }
    set_text(state, row, "ownerName", plot.owner_name);
    Ok(row)
}

#[cfg(test)]
mod tests {
    use super::{Plot, borrow_state_mut};
    use crate::lua_api::WowLuaEnv;
    use rilua::LuaApiMut;

    fn plot(id: i32) -> Plot {
        Plot {
            plot_id: id,
            plot_data_id: id + 100,
            name: format!("Plot {id}"),
            x: f64::from(id) / 10.0,
            y: 0.5,
            owner_type: 0,
            plot_cost: None,
            owner_name: None,
        }
    }

    #[test]
    fn plot_rows_survive_a_full_collection_in_create_vector_2d() {
        let env = WowLuaEnv::new().unwrap();
        borrow_state_mut(env.rilua_mut().state_mut())
            .unwrap()
            .housing
            .neighborhood
            .plots = vec![plot(1), plot(2)];
        env.exec(
            r#"
            CreateVector2D = function(x, y) return { x = x, y = y } end
            -- A full collection at every check of the VM.
            collectgarbage("setpause", 0) collectgarbage("setstepmul", 0) collectgarbage("collect")
            local rows = C_HousingNeighborhood.GetNeighborhoodMapData()
            assert(#rows == 2)
            for id, row in ipairs(rows) do
                assert(row.plotID == id and row.plotDataID == id + 100)
                assert(row.mapPosition.x == id / 10 and row.mapPosition.y == 0.5)
            end
            "#,
        )
        .unwrap();
    }
}
