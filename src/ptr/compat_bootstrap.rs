use rilua::LuaApiMut;

const PATCH_12_1_COMPAT_BOOTSTRAP_LUA: &str = include_str!("compat_bootstrap.lua");

// Members removed in 12.1.0. Marking (not deleting) stops the namespace
// fallback from fabricating them while Blizzard deprecation fallbacks
// (Blizzard_Deprecated/Mainline/Deprecated_12_1_0.lua) can still assign them.
const PATCH_12_1_REMOVED_NAMESPACE_KEYS: &[(&str, &[&str])] = &[
    (
        "C_DyeColor",
        &["GetDyeColorForItem", "GetDyeColorForItemLocation"],
    ),
    ("C_Housing", &["IsInsideOwnHouse"]),
    ("C_Ping", &["GetContextualPingTypeForUnit"]),
    ("C_RecruitAFriend", &["IsEnabled"]),
    ("C_SuperTrack", &["GetNextWaypointForMap"]),
    ("C_UnitAuras", &["TriggerPrivateAuraShowDispelType"]),
];

fn mark_removed_namespace_keys(state: &mut rilua::vm::state::LuaState) -> crate::Result<()> {
    for &(namespace, keys) in PATCH_12_1_REMOVED_NAMESPACE_KEYS {
        let table = crate::c_api::ensure_namespace(state, namespace)?;
        crate::c_api::mark_namespace_keys_removed(state, table, keys);
    }
    Ok(())
}

pub fn init(lua: &mut rilua::Lua) -> crate::Result<()> {
    lua.exec(PATCH_12_1_COMPAT_BOOTSTRAP_LUA)?;
    mark_removed_namespace_keys(lua.state_mut())?;
    Ok(())
}

pub fn apply_post_load(env: &crate::lua_api::WowLuaEnv) {
    if let Err(err) = env.exec(PATCH_12_1_COMPAT_BOOTSTRAP_LUA) {
        eprintln!("patch 12.1 compat bootstrap failed after load: {err}");
    }
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn patch_12_1_post_load_restores_dynamic_difficulty_color_delegates() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            DifficultyUtil = {}
            local function sentinel(name)
                return function(...)
                    local arguments = {...}
                    for index, value in ipairs(arguments) do
                        arguments[index] = tostring(value)
                    end
                    return name .. ":" .. table.concat(arguments, ","), name .. "-highlight"
                end
            end
            GetCreatureDifficultyColor = sentinel("creature")
            GetDifficultyColor = sentinel("difficulty")
            GetQuestDifficultyColor = sentinel("quest")
            GetRelativeDifficultyColor = sentinel("relative")
            GetScalingQuestDifficultyColor = sentinel("scaling")
            "#,
        )
        .expect("install sentinel globals");

        super::apply_post_load(&env);

        let result: String = env
            .eval(
                r#"
                local cases = {
                    { "GetCreatureDifficultyColor", { 71 }, "creature:71", "creature-highlight" },
                    { "GetDifficultyColor", { 4 }, "difficulty:4", "difficulty-highlight" },
                    { "GetQuestDifficultyColor", { 72, true, 99 }, "quest:72,true,99", "quest-highlight" },
                    { "GetRelativeDifficultyColor", { 10, 15 }, "relative:10,15", "relative-highlight" },
                    { "GetScalingQuestDifficultyColor", { 73 }, "scaling:73", "scaling-highlight" },
                }
                for _, case in ipairs(cases) do
                    local color, highlight = DifficultyUtil[case[1]](unpack(case[2]))
                    if color ~= case[3] or highlight ~= case[4] then return case[1] end
                end

                GetRelativeDifficultyColor = function(referenceLevel, targetLevel)
                    return targetLevel - referenceLevel, "replaced"
                end
                local color, highlight = DifficultyUtil.GetRelativeDifficultyColor(10, 15)
                if color ~= 5 or highlight ~= "replaced" then return "hot-swap" end

                GetCreatureDifficultyColor = nil
                local ok = pcall(DifficultyUtil.GetCreatureDifficultyColor, 70)
                if ok then return "missing-global" end

                DifficultyUtil.GetDifficultyColor = function() return "existing" end
                return "ok"
                "#,
            )
            .expect("difficulty delegates should run");

        assert_eq!(result, "ok");

        super::apply_post_load(&env);
        let existing: String = env
            .eval("return DifficultyUtil.GetDifficultyColor()")
            .expect("existing namespace member should remain installed");
        assert_eq!(existing, "existing");
    }

    #[test]
    fn the_cleanup_restore_publishes_removed_enums_again() {
        let env = WowLuaEnv::new().expect("env");
        env.exec("Enum.OnUpdateMode = nil; Enum.HouseFinderSuggestionReason.Relinquished = nil")
            .expect("reset enums");

        env.restore_post_cleanup_globals();

        let (on_update_mode, relinquished): (i32, i32) = env
            .eval(
                r#"
                return Enum.OnUpdateMode.Disabled,
                    Enum.HouseFinderSuggestionReason.Relinquished
                "#,
            )
            .expect("patch 12.1 enums");
        assert_eq!(on_update_mode, 0);
        assert_eq!(relinquished, 128);
    }
}
