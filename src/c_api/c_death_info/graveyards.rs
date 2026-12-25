//! Supplied graveyard map observations, in list-response order.

use crate::c_api::helpers::{read_untainted_signed32_argument, set_table_array};
use crate::lua_api::globals::{
    real::admin_fields as fields, state_backed_queries::dispatch_event_now,
};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, create_string, create_table, table_set,
};
use crate::lua_bridge::{TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

const INPUT: &str = "A_Admin.SetMapGraveyards";

#[derive(Clone, Debug)]
pub(crate) struct Graveyard {
    area_poi_id: u32,
    x: f64,
    y: f64,
    name: String,
    texture_index: u32,
    graveyard_id: u32,
    selectable: bool,
}

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetGraveyardsForMap", query)
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetMapGraveyards", replace_graveyards)
}

fn query(state: &mut LuaState) -> LuaResult<u32> {
    let id =
        read_untainted_signed32_argument(state, 1, "GetGraveyardsForMap", "expected a map ID")?;
    let rows = {
        let sim = borrow_state(state)?;
        u32::try_from(id)
            .ok()
            .and_then(|map| sim.death_release.map_graveyards.get(&map).cloned())
    };
    let output = create_table(state);
    state.push(output); // Rooted while CreateVector2D runs Lua.
    for (index, graveyard) in rows.iter().flatten().enumerate() {
        let row = project_graveyard(state, graveyard)?;
        set_table_array(state, output, index as i64 + 1, row);
    }
    Ok(1)
}

fn project_graveyard(state: &mut LuaState, graveyard: &Graveyard) -> LuaResult<Val> {
    let saved_top = state.top;
    let row = create_table(state);
    state.push(row);
    let factory = crate::c_api::global_val(state, "CreateVector2D");
    let position = call_function_state(
        state,
        factory,
        &[Val::Num(graveyard.x), Val::Num(graveyard.y)],
    );
    state.top = saved_top;
    let position = position?;
    let name = create_string(state, &graveyard.name);
    table_set(state, row, "position", position);
    table_set(state, row, "name", name);
    for (key, value) in [
        ("areaPoiID", graveyard.area_poi_id),
        ("textureIndex", graveyard.texture_index),
        ("graveyardID", graveyard.graveyard_id),
    ] {
        table_set(state, row, key, Val::Num(f64::from(value)));
    }
    table_set(
        state,
        row,
        "isGraveyardSelectable",
        Val::Bool(graveyard.selectable),
    );
    Ok(row)
}

fn replace_graveyards(state: &mut LuaState) -> LuaResult<u32> {
    let input = stack_val(state, 1);
    let map = fields::unsigned(state, input, INPUT, "mapID")?;
    if map == 0 || map > i32::MAX as u32 {
        return Err(runtime_error(
            "SetMapGraveyards expects a positive signed-32-bit map ID",
        ));
    }
    let rows = fields::table_array(state, input, INPUT, "graveyards")?;
    let graveyards = rows
        .into_iter()
        .map(|row| read_graveyard(state, row))
        .collect::<LuaResult<Vec<_>>>()?;
    let mut sim = borrow_state_mut(state)?;
    let maps = &mut sim.death_release.map_graveyards;
    if graveyards.is_empty() {
        maps.remove(&map);
    } else {
        maps.insert(map, graveyards);
    }
    drop(sim);
    dispatch_event_now(state, "REQUEST_CEMETERY_LIST_RESPONSE", &[Val::Bool(false)])?;
    Ok(0)
}

fn read_graveyard(state: &mut LuaState, row: Val) -> LuaResult<Graveyard> {
    let x = fields::finite(state, row, INPUT, "x")?;
    let y = fields::finite(state, row, INPUT, "y")?;
    if ![x, y].iter().all(|value| (0.0..=1.0).contains(value)) {
        return Err(runtime_error(
            "SetMapGraveyards expects normalized coordinates",
        ));
    }
    Ok(Graveyard {
        area_poi_id: fields::unsigned(state, row, INPUT, "areaPoiID")?,
        x,
        y,
        name: fields::string(state, row, INPUT, "name")?,
        texture_index: fields::unsigned(state, row, INPUT, "textureIndex")?,
        graveyard_id: fields::unsigned(state, row, INPUT, "graveyardID")?,
        selectable: fields::boolean(state, row, INPUT, "isGraveyardSelectable")?,
    })
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn graveyard_rows_survive_a_full_collection_in_create_vector_2d() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            CreateVector2D = function(x, y) return { x = x, y = y } end
            local function row(id)
                return { graveyardID = id, areaPoiID = id, x = id / 10, y = 0.5,
                    name = "Yard " .. id, textureIndex = 0, isGraveyardSelectable = true }
            end
            A_Admin.SetMapGraveyards({ mapID = 84, graveyards = { row(1), row(2) } })
            -- A full collection at every check of the VM.
            collectgarbage("setpause", 0) collectgarbage("setstepmul", 0) collectgarbage("collect")
            local rows = C_DeathInfo.GetGraveyardsForMap(84)
            assert(#rows == 2)
            for id, graveyard in ipairs(rows) do
                assert(graveyard.graveyardID == id and graveyard.name == "Yard " .. id)
                assert(graveyard.position.x == id / 10 and graveyard.position.y == 0.5)
            end
            "#,
        )
        .unwrap();
    }
}
