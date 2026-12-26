//! Temporary `C_TradeSkillUI` fallback helpers.
//!
//! Recipe tracking is Rust-backed by the profession surface. These remaining
//! helpers only keep profession UI startup paths tolerant while that broader
//! trade-skill model is incomplete.

const TRADE_SKILL_UI_FALLBACKS_LUA: &str = r#"
if type(C_TradeSkillUI) ~= "table" then
    C_TradeSkillUI = {}
end

if rawget(C_TradeSkillUI, "GetProfessionSkillLineID") == nil then
    function C_TradeSkillUI.GetProfessionSkillLineID(professionID)
        return tonumber(professionID) or 0
    end
end

if rawget(C_TradeSkillUI, "IsGuildTradeSkillsEnabled") == nil then
    function C_TradeSkillUI.IsGuildTradeSkillsEnabled()
        return false
    end
end

if rawget(C_TradeSkillUI, "GetTradeSkillTexture") == nil then
    function C_TradeSkillUI.GetTradeSkillTexture()
        return nil
    end
end

if rawget(C_TradeSkillUI, "GetTradeSkillDisplayName") == nil then
    function C_TradeSkillUI.GetTradeSkillDisplayName()
        return ""
    end
end

if rawget(C_TradeSkillUI, "OpenTradeSkill") == nil then
    function C_TradeSkillUI.OpenTradeSkill()
        local frame = rawget(_G, "ProfessionsFrame")
        if frame ~= nil and type(frame.Show) == "function" then
            frame:Show()
        end
        return frame ~= nil
    end
end
"#;

// Retail, PTR and Forever have these queries only in `C_TradeSkillUI`.
#[cfg(not(modern_retail_api))]
const TRADE_SKILL_GLOBALS_LUA: &str = r#"
if GetProfessionSkillLineID == nil then
    function GetProfessionSkillLineID(professionID)
        local ok, skillLineID = pcall(C_TradeSkillUI.GetProfessionSkillLineID, professionID)
        if ok then
            return skillLineID
        end
        return tonumber(professionID) or 0
    end
end

if GetTradeSkillTexture == nil then
    function GetTradeSkillTexture(...)
        return C_TradeSkillUI.GetTradeSkillTexture(...)
    end
end
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    // The 1.15.9 clients have neither the other members nor the two globals.
    if crate::client_profile::ACTIVE.is_vanilla_client() {
        return Ok(());
    }
    lua.exec(TRADE_SKILL_UI_FALLBACKS_LUA)?;
    #[cfg(not(modern_retail_api))]
    lua.exec(TRADE_SKILL_GLOBALS_LUA)?;
    Ok(())
}

#[cfg(all(test, trade_skill_ui_api))]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn installs_ui_fallbacks_without_replacing_recipe_tracking() {
        let env = WowLuaEnv::new().expect("lua env should initialize");

        let result: String = env
            .eval(
                r#"
                if type(C_TradeSkillUI.SetRecipeTracked) ~= "function" then
                    return "missing_rust_recipe_tracking"
                end
                if C_TradeSkillUI.GetProfessionSkillLineID(164) ~= 164 then
                    return "bad_skill_line"
                end
                if pcall(C_TradeSkillUI.GetProfessionSkillLineID, "bad") then
                    return "lost_rust_type_check"
                end
                if C_TradeSkillUI.IsGuildTradeSkillsEnabled() then
                    return "bad_guild_flag"
                end
                if type(C_TradeSkillUI.GetTradeSkillTexture) ~= "function" then
                    return "missing_rust_texture"
                end
                if C_TradeSkillUI.GetTradeSkillDisplayName(164) ~= "Blacksmithing" then
                    return "bad_display_name"
                end
                if type(C_TradeSkillUI.OpenTradeSkill) ~= "function" then
                    return "missing_rust_open"
                end
                return "ok"
                "#,
            )
            .expect("trade skill fallback probe should run");

        assert_eq!(result, "ok");
    }

    #[cfg(not(modern_retail_api))]
    #[test]
    fn installs_the_two_legacy_globals() {
        let env = WowLuaEnv::new().expect("lua env should initialize");

        let result: String = env
            .eval(
                r#"
                if GetProfessionSkillLineID(164) ~= 164 then
                    return "bad_global_skill_line"
                end
                if GetProfessionSkillLineID() ~= 0 then
                    return "bad_global_default"
                end
                if GetProfessionSkillLineID("bad") ~= 0 then
                    return "bad_global_tolerance"
                end
                if type(GetTradeSkillTexture) ~= "function" then
                    return "missing_global_texture"
                end
                if GetTradeSkillTexture() ~= C_TradeSkillUI.GetTradeSkillTexture() then
                    return "bad_global_texture"
                end
                return "ok"
                "#,
            )
            .expect("trade skill globals probe should run");

        assert_eq!(result, "ok");
    }
}
