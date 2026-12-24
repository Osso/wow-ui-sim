//! Era and Anniversary publish only the `C_TradeSkillUI` functions of the 1.15.9 client.
//! Addons test for the presence of the others.
#![cfg(any(feature = "client-era", feature = "client-anniversary"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn eval(script: &str) -> String {
    WowLuaEnv::new().unwrap().eval(script).unwrap()
}

#[test]
fn trade_skill_namespace_has_the_four_native_functions() {
    let names = eval(
        r#"
        local names = {}
        for name, value in pairs(C_TradeSkillUI) do
            if type(value) == 'function' then names[#names + 1] = name end
        end
        table.sort(names)
        return table.concat(names, ',')
        "#,
    );
    assert_eq!(
        names,
        "GetItemReagentQualityInfo,GetTradeSkillDisplayName,GetTradeSkillTexture,IsGuildTradeSkillsEnabled"
    );
}

#[test]
fn trade_skill_functions_answer_their_vendor_callers() {
    let answers = eval(
        r#"
        return strjoin('|', C_TradeSkillUI.GetTradeSkillDisplayName(164),
            type(C_TradeSkillUI.GetTradeSkillTexture(164)),
            tostring(C_TradeSkillUI.GetItemReagentQualityInfo(2840)),
            tostring(C_TradeSkillUI.IsGuildTradeSkillsEnabled()),
            type(GetProfessionSkillLineID), type(GetTradeSkillTexture))
        "#,
    );
    assert_eq!(answers, "Blacksmithing|number|nil|false|nil|nil");
}
