use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(modern_retail_api)]
fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[cfg(modern_retail_api)]
#[test]
fn c_tooltip_info_socket_getters_delegate_to_item_tooltips() {
    let env = env();
    let result: String = env.eval(SOCKET_TOOLTIP_DELEGATION).unwrap();

    assert_eq!(
        result, "ok",
        "Socket tooltip getters should reuse the normal item tooltip path"
    );
}

#[cfg(modern_retail_api)]
const SOCKET_TOOLTIP_DELEGATION: &str = r#"
            debug.getregistry().__wow_C_ItemSocketInfo_state.itemInfo = { itemID = 6948 }
            debug.getregistry().__wow_C_ItemSocketInfo_state.newSockets = {
                [1] = { itemID = 6948 },
            }
            debug.getregistry().__wow_C_ItemSocketInfo_state.existingSockets = {
                [1] = { link = "item:6948" },
            }

            local socketed = C_TooltipInfo.GetSocketedItem()
            local newGem = C_TooltipInfo.GetSocketGem(1)
            local existingGem = C_TooltipInfo.GetExistingSocketGem(1)
            local baseline = C_TooltipInfo.GetItemByID(6948)

            if socketed.lines[1].leftText ~= baseline.lines[1].leftText then
                return "socketed_item_should_delegate_to_item_tooltip"
            end
            if newGem.lines[1].leftText ~= baseline.lines[1].leftText then
                return "socket_gem_should_delegate_to_item_tooltip"
            end
            if existingGem.lines[1].leftText ~= baseline.lines[1].leftText then
                return "existing_socket_gem_should_delegate_to_item_tooltip"
            end

            return "ok"
            "#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[path = "common/visible_ui_17.rs"]
mod startup;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_empty_socket_hover_displays_selected_type() {
    startup::startup().exec(r#"
        A_Admin.ClearBags(); OpenBackpack(); A_Admin.AdvanceTime(.3)
        SetModifiedClick('EXPANDITEM','SHIFT')
        for _, kind in ipairs({'Red','Blue'}) do
            A_Admin.AddBagItem(0,2,12640,1)
            A_Admin.SetItemTooltipSocketProjection(0,2,{{socketType=kind}})
            A_Admin.AdvanceTime(.6)
            local b=EnumerateFrames()
            while b and not (b:IsVisible() and b.GetBagID and b:GetBagID()==0 and b:GetID()==2) do b=EnumerateFrames(b) end
            assert(b and b:IsEnabled())
            A_Admin.SetShiftKeyDown(true); b:Click('RightButton'); A_Admin.SetShiftKeyDown(false)
            A_Admin.AdvanceTime(.6)
            local f=ItemSocketingFrame
            assert(f:IsVisible() and C_ItemSocketInfo.GetSocketTypes(1)==kind)
            local socket=f.SocketingContainer.SocketFrames[1]
            assert(socket:IsVisible() and not C_ItemSocketInfo.GetExistingSocketInfo(1))
            GameTooltip:Hide(); GameTooltip:ClearLines(); A_Admin.SetMouseOverFrame(socket)
            socket:GetScript('OnEnter')(socket); A_Admin.AdvanceTime(.3)
            assert(GameTooltip:IsVisible() and GameTooltip:NumLines()>0, kind..' empty tooltip')
            assert(GameTooltip:GetLeftLine(1):GetText()==_G['EMPTY_SOCKET_'..kind:upper()])
            GameTooltip:Hide(); HideUIPanel(f); A_Admin.AdvanceTime(.3)
            A_Admin.ClearBags()
        end
    "#).unwrap();
}
