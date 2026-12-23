use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn legacy_specialization_globals_are_registered_by_c_specialization_owner() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    let (index, id, name, role) = if cfg!(feature = "client-wowforever") {
        (1, 1486, "Paladin", "DAMAGER")
    } else {
        (2, 66, "Protection", "TANK")
    };
    let count = if cfg!(any(feature = "client-era", feature = "client-anniversary")) {
        "0"
    } else {
        "nil"
    };
    let result: String = env
        .eval(
            &format!(r##"
            local count = GetNumSpecializations()
            -- Vanilla and TBC have talent trees and no specializations.
            local expected = {count}
                or C_SpecializationInfo.GetNumSpecializationsForClassID(select(3, UnitClass("player")))
            if count ~= expected then return "count" end

            local specID, name, description, icon, role, recommended, allowedForBoost =
                GetSpecializationInfoForClassID(2, {index})
            if specID ~= {id} then return "spec_id" end
            if name ~= "{name}" then return "name" end
            if type(description) ~= "string" then return "description" end
            if type(icon) ~= "number" then return "icon" end
            if role ~= "{role}" then return "role" end
            if recommended ~= false then return "recommended" end
            if allowedForBoost ~= true then return "allowed" end
            if select("#", GetSpecializationInfoForClassID(2, 4)) ~= 0 then
                return "past_end"
            end

            return "ok"
            "##),
        )
        .unwrap();
    assert_eq!(result, "ok");
}
