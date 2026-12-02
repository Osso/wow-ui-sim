#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn replay(script: &str) {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(&format!("{SETUP}{script}")).unwrap();
}

const SETUP: &str = r#"
    local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
    if popup then popup:GetButton2():Click() end
    A_Admin.SetManualClock(100)
    local function tick(n) A_Admin.AdvanceTime(n or .4) end
    local function stack(bag, slot, id, count)
        local info = C_Container.GetContainerItemInfo(bag, slot)
        assert(info and info.itemID == id and info.stackCount == count,
            ('expected %s x %s in %s:%s'):format(id, count, bag, slot))
    end
    local function bagButton(bag, slot)
        local f = EnumerateFrames()
        while f do
            if f:IsVisible() and f.GetItemLocation and f.GetBagID
                and f:GetBagID() == bag and f:GetID() == slot then return f end
            f = EnumerateFrames(f)
        end
        error('missing bag button for slot '..slot)
    end
"#;

#[test]
fn original_merchant_buys_two_offers() {
    replay(BUY_OFFERS);
}

const BUY_OFFERS: &str = r#"
    A_Admin.ClearBags()
    A_Admin.SetMoney(500000)
    A_Admin.SetMerchantItems({159,2840})
    A_Admin.SetMerchantOfferCost(1,25,{},{})
    A_Admin.SetMerchantOfferCost(2,73,{},{})
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.Merchant)
    OpenBackpack(); tick()
    for i, offer in ipairs({{159,25},{2840,73}}) do
        local button = _G['MerchantItem'..i..'ItemButton']
        assert(button:IsVisible() and button:IsEnabled())
        local before = GetMoney()
        button:Click('RightButton'); tick()
        stack(0,i,offer[1],1)
        assert(GetMoney() == before-offer[2])
    end
"#;

#[test]
fn original_merchant_buys_back_two_stacks() {
    replay(BUYBACK);
}

const BUYBACK: &str = r#"
    A_Admin.ClearBags()
    A_Admin.SetMoney(500000)
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.Merchant)
    A_Admin.AddBuybackItem(2840,8,240,true,false)
    A_Admin.AddBuybackItem(2835,13,130,true,false)
    MerchantFrameTab2:Click(); tick()
    for i, entry in ipairs({{2840,8,240},{2835,13,130}}) do
        local button = MerchantItem1ItemButton
        assert(button:IsVisible() and button:IsEnabled())
        local before = GetMoney()
        button:Click(); tick()
        stack(0,i,entry[1],entry[2])
        assert(GetMoney() == before-entry[3] and GetNumBuybackItems() == 2-i)
    end
"#;

#[test]
fn original_bank_moves_two_stacks_both_ways() {
    replay(BANK);
}

const BANK: &str = r#"
    local character, bag = Enum.BankType.Character, Enum.BagIndex.CharacterBankTab_1
    A_Admin.ClearBags()
    A_Admin.SetBankViewableTypes({character})
    A_Admin.SetPurchasedBankTabData(character, {{ID=bag,name='Character',icon=134400,depositFlags=0,
        tabCleanupConfirmation='Clean',tabNameEditBoxHeader='Rename'}})
    A_Admin.SetBankAccess(character,'{"maximumTabs":3}')
    A_Admin.AddBagItem(bag,2,1728,1)
    A_Admin.AddBagItem(bag,3,2840,8)
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.Banker)
    OpenBackpack(); tick()
    assert(BankFrame:IsVisible() and BankFrame:GetActiveBankType() == character)
    for i, item in ipairs({{1728,1},{2840,8}}) do
        local button = assert(BankFrame.BankPanel:FindItemButtonByBankTabAndContainerSlotID(bag,i+1))
        assert(button:IsVisible())
        button:Click('RightButton'); tick()
        stack(0,i,item[1],item[2])
        assert(not C_Container.GetContainerItemID(bag,i+1))
    end
    for i, item in ipairs({{1728,1},{2840,8}}) do
        bagButton(0,i):Click('RightButton'); tick()
        stack(bag,i,item[1],item[2])
        assert(not C_Container.GetContainerItemID(0,i))
    end
"#;

#[test]
fn original_edit_mode_save_activates_two_layouts() {
    replay(EDIT_MODE);
}

const EDIT_MODE: &str = r#"
    local function menuRow(text)
        local f = EnumerateFrames()
        while f do
            if f:IsVisible() and f:IsObjectType('Button') then
                for _, r in ipairs({f:GetRegions()}) do
                    if r:IsObjectType('FontString') and r:GetText() == text then return f end
                end
                if f:GetText() == text then return f end
            end
            f = EnumerateFrames(f)
        end
    end
    ShowUIPanel(EditModeManagerFrame)
    local frame, dialog = EditModeManagerFrame, EditModeLayoutDialog
    for _, name in ipairs({'Audit Raid Layout', 'Audit Dungeon Layout'}) do
        local before = C_EditMode.GetLayouts()
        frame.LayoutDropdown:OpenMenu(); tick()
        assert(menuRow(EditModeLayoutManagerUtil.GetNewLayoutText(false))):Click('LeftButton')
        assert(dialog:IsVisible())
        dialog.LayoutNameEditBox:SetText(name); tick()
        assert(dialog.AcceptButton:IsEnabled())
        dialog.AcceptButton:Click(); tick()
        local saved = C_EditMode.GetLayouts()
        assert(saved.activeLayout ~= before.activeLayout and #saved.layouts == #before.layouts + 1)
        assert(frame.LayoutDropdown:GetText() == name and not dialog:IsVisible())
    end
"#;
