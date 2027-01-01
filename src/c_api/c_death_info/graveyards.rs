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
