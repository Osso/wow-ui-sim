#[test]
fn map_levels_and_city_flags_follow_map_records() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local a, b = 947, C_Map.GetMapInfo(1436) and 1436 or 1
        A_Admin.SetMapLevels(a, 10, 40, 2, 4)
        A_Admin.SetMapLevels(b, 20, 60, 5, 8)
        local lo, hi, plo, phi = C_Map.GetMapLevels(a)
        assert(lo == 10 and hi == 40 and plo == 2 and phi == 4)
        lo, hi, plo, phi = C_Map.GetMapLevels(b)
        assert(lo == 20 and hi == 60 and plo == 5 and phi == 8)
        A_Admin.SetMapFlags(a, 1048576)
        A_Admin.SetMapFlags(b, 2)
        if C_Map.IsCityMap then
            assert(C_Map.IsCityMap(a) and not C_Map.IsCityMap(b))
        end
        assert(C_Map.GetMapLevels(99999999) == nil)
        assert(C_Map.MapHasArt(947) and not C_Map.MapHasArt(99999999))
    "#,
        )
        .unwrap();
}
