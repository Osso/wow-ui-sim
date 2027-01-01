#[cfg(test)]
use crate::lua_api::methods::borrow_state_mut;
pub use sim_base::c_api::c_housing::neighborhood::NeighborhoodState;
#[cfg(test)]
use sim_base::c_api::c_housing::neighborhood::Plot;
pub(super) use sim_housing::c_api::c_housing::neighborhood::register;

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
