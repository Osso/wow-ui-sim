//! A script that the engine runs from its own code reports its error to the error handler, and the
//! engine code goes on.

use wow_ui_sim::lua_api::WowLuaEnv;

const COLLECT_ERRORS: &str = r#"
    reported = {}
    seterrorhandler(function(message) reported[#reported + 1] = tostring(message) end)

    function failOn(event, text)
        local frame = CreateFrame("Frame")
        frame:RegisterEvent(event)
        frame:SetScript("OnEvent", function() error(text) end)
    end
"#;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("env");
    env.exec(COLLECT_ERRORS).expect("collect errors");
    env
}

/// Runs `script`, which has to finish, and compares the reported errors with `expected`.
fn assert_reports(env: &WowLuaEnv, script: &str, expected: &[&str]) {
    env.exec(script).expect("the caller goes on");
    let count: i32 = env.eval("return #reported").expect("count");
    let texts: String = env
        .eval("return table.concat(reported, '\\n')")
        .expect("texts");
    assert_eq!(count as usize, expected.len(), "{texts}");
    for (index, text) in expected.iter().enumerate() {
        let message: String = env
            .eval(&format!("return reported[{}]", index + 1))
            .expect("message");
        assert!(message.contains(text), "{message} has {text}");
    }
}

#[test]
fn a_tooltip_script_reports_its_error() {
    assert_reports(
        &env(),
        r#"
        local tooltip = CreateFrame("GameTooltip", "FailingTooltip", UIParent)
        tooltip:SetOwner(UIParent, "ANCHOR_NONE")
        tooltip:AddLine("row")
        tooltip:SetScript("OnTooltipCleared", function() error("cleared script") end)
        tooltip:ClearLines()
        assert(tooltip:NumLines() == 0, "the rows are gone")
        "#,
        &["cleared script"],
    );
}

#[test]
fn each_mail_listener_reports_its_error() {
    assert_reports(
        &env(),
        r#"
        failOn("MAIL_INBOX_UPDATE", "first listener")
        failOn("MAIL_INBOX_UPDATE", "second listener")
        CheckInbox()
        "#,
        &["first listener", "second listener"],
    );
}

#[cfg(any(modern_retail_api, feature = "client-mists"))]
#[test]
fn an_equipment_set_listener_reports_its_error() {
    assert_reports(
        &env(),
        r#"
        failOn("EQUIPMENT_SETS_CHANGED", "set listener")
        C_EquipmentSet.CreateEquipmentSet("Raid", "134400")
        assert(#C_EquipmentSet.GetEquipmentSetIDs() == 1, "the set exists")
        "#,
        &["set listener"],
    );
}

#[cfg(modern_retail_api)]
#[test]
fn a_talent_listener_reports_its_error() {
    let node = if cfg!(feature = "client-wowforever") {
        105332
    } else {
        81502
    };
    let env = env();
    env.exec(
        r#"
        A_Admin.ResetTalents()
        nodeEvents = 0
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("TRAIT_NODE_CHANGED")
        frame:SetScript("OnEvent", function()
            nodeEvents = nodeEvents + 1
            error("node listener")
        end)
        "#,
    )
    .expect("listener");
    let bought: bool = env
        .eval(&format!("return C_Traits.PurchaseRank(1, {node})"))
        .expect("the caller goes on");
    assert!(bought);
    let all_reported: bool = env
        .eval("return nodeEvents > 0 and #reported == nodeEvents")
        .expect("counts");
    assert!(all_reported);
}

#[cfg(feature = "client-wrath")]
#[test]
fn a_display_refreshed_callback_reports_its_error_and_the_next_one_runs() {
    assert_reports(
        &env(),
        r#"
        local frame = CreateFrame("ScrollingMessageFrame", nil, UIParent)
        local runs = 0
        frame:AddOnDisplayRefreshedCallback(function() error("refresh callback") end)
        frame:AddOnDisplayRefreshedCallback(function() runs = runs + 1 end)
        frame:MarkDisplayDirty()
        assert(runs == 1, "the second callback ran")
        "#,
        &["refresh callback"],
    );
}
