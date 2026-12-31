//! A_Admin vehicle inputs. EnterVehicle dispatches UNIT_ENTERED_VEHICLE with the
//! VehicleDocumentation payload order: unit, showVehicleFrame, isControlSeat,
//! vehicleUIIndicatorID, vehicleGUID, mayChooseExit, hasPitch. Wrath has its own order.

use super::{VehicleIndicator, VehicleSeat};
use crate::lua_api::globals::real::admin_fields as fields;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
#[cfg(not(feature = "client-wowforever"))]
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::{borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

const INDICATOR_API: &str = "A_Admin.SetVehicleUIIndicator";
const ENTER_API: &str = "A_Admin.EnterVehicle";
const CONTROL_TYPES: [&str; 3] = ["None", "Root", "Child"];

/// `A_Admin.SetVehicleUIIndicator(id, {background=fileID, seats={{seat=, x=, y=}}})`.
pub(crate) fn admin_set_vehicle_ui_indicator(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let table = info_table(state, INDICATOR_API)?;
    let background = fields::unsigned(state, table, INDICATOR_API, "background")?;
    let mut seats = Vec::new();
    for row in fields::table_array(state, table, INDICATOR_API, "seats")? {
        seats.push((
            fields::unsigned(state, row, INDICATOR_API, "seat")?,
            fields::finite(state, row, INDICATOR_API, "x")?,
            fields::finite(state, row, INDICATOR_API, "y")?,
        ));
    }
    let indicator = VehicleIndicator { background, seats };
    borrow_state_mut(state)?
        .vehicle_seats
        .indicators
        .insert(id, indicator);
    Ok(0)
}

fn info_table(state: &LuaState, api: &str) -> LuaResult<Val> {
    match stack_val(state, 2) {
        table @ Val::Table(_) => Ok(table),
        _ => Err(runtime_error(format!("{api} expects an info table"))),
    }
}

fn read_seat(state: &mut LuaState, row: Val) -> LuaResult<VehicleSeat> {
    let control_type = fields::string(state, row, ENTER_API, "controlType")?;
    if !CONTROL_TYPES.contains(&control_type.as_str()) {
        return Err(runtime_error(format!(
            "{ENTER_API} controlType must be None, Root or Child"
        )));
    }
    let occupant = fields::optional_string(state, row, ENTER_API, "occupant")?;
    let server = fields::optional_string(state, row, ENTER_API, "server")?;
    Ok(VehicleSeat {
        control_type,
        occupant: occupant.map(|name| (name, server.unwrap_or_default())),
        ejectable: fields::boolean(state, row, ENTER_API, "ejectable")?,
        can_switch: fields::boolean(state, row, ENTER_API, "canSwitch")?,
        #[cfg(not(feature = "client-wowforever"))]
        next_seat: read_seat_outcome(state, row, "nextSeat")?,
        #[cfg(not(feature = "client-wowforever"))]
        previous_seat: read_seat_outcome(state, row, "previousSeat")?,
    })
}

#[cfg(not(feature = "client-wowforever"))]
fn read_seat_outcome(state: &mut LuaState, row: Val, key: &str) -> LuaResult<Option<usize>> {
    if table_get(state, row, key) == Val::Nil {
        return Ok(None);
    }
    let seat = fields::unsigned(state, row, ENTER_API, key)?;
    if seat == 0 {
        return Err(runtime_error(format!(
            "{ENTER_API} {key} must be a positive seat index"
        )));
    }
    Ok(Some(seat as usize))
}

struct Entry {
    seats: Vec<VehicleSeat>,
    player_seat: usize,
    indicator: u32,
    guid: String,
    show_frame: bool,
    #[cfg(not(feature = "client-wrath"))]
    may_choose_exit: bool,
    #[cfg(not(feature = "client-wrath"))]
    has_pitch: bool,
    pitch: Option<super::VehiclePitch>,
    hides_pet_frame: bool,
    has_combo_points: bool,
}

fn read_entry(state: &mut LuaState, table: Val) -> LuaResult<Entry> {
    let seats = read_seats(state, table)?;
    let player_seat = fields::unsigned(state, table, ENTER_API, "playerSeat")? as usize;
    if !(1..=seats.len()).contains(&player_seat) || seats[player_seat - 1].occupant.is_some() {
        return Err(runtime_error(format!(
            "{ENTER_API} playerSeat must name an empty seat"
        )));
    }
    let has_pitch = fields::boolean(state, table, ENTER_API, "hasPitch")?;
    Ok(Entry {
        seats,
        player_seat,
        indicator: fields::unsigned(state, table, ENTER_API, "indicatorID")?,
        guid: fields::string(state, table, ENTER_API, "vehicleGUID")?,
        show_frame: fields::boolean(state, table, ENTER_API, "showVehicleFrame")?,
        #[cfg(not(feature = "client-wrath"))]
        may_choose_exit: fields::boolean(state, table, ENTER_API, "mayChooseExit")?,
        #[cfg(not(feature = "client-wrath"))]
        has_pitch,
        pitch: if has_pitch {
            super::pitch::read_pitch(state, table)?
        } else {
            None
        },
        hides_pet_frame: fields::boolean(state, table, ENTER_API, "hidesPetFrame")?,
        has_combo_points: fields::boolean(state, table, ENTER_API, "hasComboPoints")?,
    })
}

fn read_seats(state: &mut LuaState, table: Val) -> LuaResult<Vec<VehicleSeat>> {
    let seats = fields::table_array(state, table, ENTER_API, "seats")?
        .into_iter()
        .map(|row| read_seat(state, row))
        .collect::<LuaResult<Vec<_>>>()?;
    #[cfg(not(feature = "client-wowforever"))]
    if seats.iter().any(|seat| {
        seat.next_seat
            .into_iter()
            .chain(seat.previous_seat)
            .any(|index| index > seats.len())
    }) {
        return Err(runtime_error(format!(
            "{ENTER_API} nextSeat and previousSeat must name supplied seats"
        )));
    }
    Ok(seats)
}

/// Seats the player, mirrors the vehicle flags and dispatches UNIT_ENTERED_VEHICLE.
pub(crate) fn admin_enter_vehicle(state: &mut LuaState) -> LuaResult<u32> {
    let table = match stack_val(state, 1) {
        table @ Val::Table(_) => table,
        _ => return Err(runtime_error(format!("{ENTER_API} expects an info table"))),
    };
    let mut entry = read_entry(state, table)?;
    let control = entry.seats[entry.player_seat - 1].control_type == "Root";
    install_vehicle_state(state, &mut entry, control)?;
    let payload = entered_vehicle_payload(state, &entry, control)?;
    dispatch_event_now(state, "UNIT_ENTERED_VEHICLE", &payload)?;
    Ok(0)
}

#[cfg(not(feature = "client-wrath"))]
fn entered_vehicle_payload(
    state: &mut LuaState,
    entry: &Entry,
    control: bool,
) -> LuaResult<[Val; 7]> {
    Ok([
        create_string(state, "player"),
        Val::Bool(entry.show_frame),
        Val::Bool(control),
        Val::Num(f64::from(entry.indicator)),
        create_string(state, &entry.guid),
        Val::Bool(entry.may_choose_exit),
        Val::Bool(entry.has_pitch),
    ])
}

/// The stock Wrath handlers read the skin at 3 (PartyMemberFrame.lua:411) and the indicator at 6
/// (VehicleMenuBar.lua:952). INFERRED: control and GUID at 4 and 5, which no stock code reads.
#[cfg(feature = "client-wrath")]
fn entered_vehicle_payload(
    state: &mut LuaState,
    entry: &Entry,
    control: bool,
) -> LuaResult<[Val; 6]> {
    let skin = borrow_state_mut(state)?
        .player
        .vehicle_skin
        .clone()
        .unwrap_or_default();
    Ok([
        create_string(state, "player"),
        Val::Bool(entry.show_frame),
        create_string(state, &skin),
        Val::Bool(control),
        create_string(state, &entry.guid),
        Val::Num(f64::from(entry.indicator)),
    ])
}

fn install_vehicle_state(state: &LuaState, entry: &mut Entry, controlling: bool) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    sim.player.in_vehicle = true;
    sim.player.has_vehicle_ui = entry.show_frame;
    sim.player.controlling_vehicle = controlling;
    sim.vehicle_seats.seats = std::mem::take(&mut entry.seats);
    sim.vehicle_seats.player_seat = Some(entry.player_seat);
    sim.vehicle_seats.hides_pet_frame = entry.hides_pet_frame;
    sim.vehicle_seats.has_combo_points = entry.has_combo_points;
    sim.vehicle_seats.pitch = entry.pitch;
    Ok(())
}
