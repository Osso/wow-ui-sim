use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[cfg(modern_retail_api)]
const CURRENCY_TOOLTIP_ROWS: &str = r#"
            local byId = C_TooltipInfo.GetCurrencyByID(ExpectedWatchedID)
            local watched = C_TooltipInfo.GetBackpackToken(1)
            local displayed = C_TooltipInfo.GetCurrencyToken(2)

            if byId.type ~= Enum.TooltipDataType.Currency then
                return "currency_type"
            end
            if byId.id ~= ExpectedWatchedID then
                return "currency_id"
            end
            local currencyName = C_CurrencyInfo.GetCurrencyInfo(ExpectedWatchedID).name
            if currencyName == nil or currencyName == "" or byId.lines[1].leftText ~= currencyName then
                return "currency_name"
            end
            for index, line in ipairs(byId.lines) do
                local text = line.leftText or ""
                if text:find("Amount:", 1, true) then
                    return "fabricated_amount_line"
                end
            end
            if watched.lines[1].leftText ~= ExpectedWatchedName or displayed.lines[1].leftText ~= ExpectedWatchedName then
                return "currency_token"
            end

            return "ok"
            "#;

#[cfg(modern_retail_api)]
#[test]
fn c_tooltip_info_currency_getters_expose_seeded_currency_lines() {
    let env = env();
    let (id, watched) = match ACTIVE {
        ClientProfile::WowForever => (515, "Darkmoon Prize Ticket"),
        ClientProfile::Mists => (738, "Lesser Charm of Good Fortune"),
        _ => (2245, "Valorstones"),
    };
    env.exec(&format!(
        "ExpectedWatchedID={id}; ExpectedWatchedName={watched:?}"
    ))
    .unwrap();
    let result: String = env.eval(CURRENCY_TOOLTIP_ROWS).unwrap();

    assert_eq!(
        result, "ok",
        "Currency tooltip getters should expose seeded currency tooltip data"
    );
    if ACTIVE == ClientProfile::Retail {
        assert_quantity_is_absent(&env);
    }
}

#[cfg(modern_retail_api)]
fn assert_quantity_is_absent(env: &WowLuaEnv) {
    // R84 §Q4: the traced GetCurrencyByID producer does not publish a top-level quantity.
    let quantity_absent: bool = env
        .eval("return C_TooltipInfo.GetCurrencyByID(2245).quantity == nil")
        .unwrap();
    assert!(
        quantity_absent,
        "R84 §Q4: top-level quantity must be absent"
    );
    let override_quantity_absent: bool = env
        .eval("return C_TooltipInfo.GetCurrencyByID(2245, 99).quantity == nil")
        .unwrap();
    assert!(
        override_quantity_absent,
        "R84 §Q4: supplied amount must not become a top-level quantity"
    );
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_original_currency_row_tooltip_uses_displayed_currency_indices() {
    let env = crate::common::forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec("local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end; A_Admin.SetManualClock(100)").unwrap();
    env.exec(r#"
        ToggleCharacter('TokenFrame'); A_Admin.AdvanceTime(.4)
        for _, row in ipairs({{2,'Darkmoon Prize Ticket'},{4,'Honor Points'}}) do
            local f=TokenFrame.ScrollBox:FindFrameByPredicate(function(_, data) return data.currencyIndex==row[1] end)
            assert(f and f:IsVisible() and f.ShowCurrencyTooltip==TokenEntryMixin.ShowCurrencyTooltip, 'missing currency row')
            assert(f.elementData.name==row[2], 'fixture name')
            A_Admin.SetMouseOverFrame(f); f:ShowCurrencyTooltip()
            assert(GameTooltip:IsVisible() and GameTooltipTextLeft1:GetText()==row[2], row[2] .. ' tooltip mismatch')
            GameTooltip:Hide()
        end
    "#).unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_original_watched_currency_hover_reads_live_quantity() {
    let env = crate::common::forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(r#"
        A_Admin.SetManualClock(100)
        local popup=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if popup then popup:GetButton2():Click() end
        for _, quantity in ipairs({123,456}) do
            A_Admin.SetCurrencyQuantityObservation(string.format([[{"currencyId":1792,"quantity":%d,"maxQuantity":1000,"quantityEarnedThisWeek":3,"maxWeeklyQuantity":100,"totalEarned":%d,"useTotalEarnedForMaxQty":false}]],quantity,quantity))
            C_CurrencyInfo.SetCurrencyBackpackByID(1792,true)
            OpenBackpack(); A_Admin.AdvanceTime(.6)
            local f=EnumerateFrames()
            while f and not (f:IsVisible() and f.currencyID==1792 and f:GetScript('OnEnter')) do f=EnumerateFrames(f) end
            assert(f and C_CurrencyInfo.GetBackpackCurrencyInfo(f:GetID()).quantity==quantity)
            GameTooltip:Hide(); GameTooltip:ClearLines(); A_Admin.SetMouseOverFrame(f)
            f:GetScript('OnEnter')(f); A_Admin.AdvanceTime(.3)
            assert(GameTooltip:IsVisible())
            local data=GameTooltip:GetPrimaryTooltipData()
            assert(data.id==1792 and data.quantity==quantity,'stale watched currency quantity')
            GameTooltip:Hide(); CloseBackpack(); A_Admin.AdvanceTime(.3)
        end
    "#).unwrap();
}
