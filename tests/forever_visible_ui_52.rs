#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn run_case(inputs: &str, route: &str) {
    let env: WowLuaEnv = crate::common::forever_game_env();
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(SETUP).unwrap();
    env.exec(inputs).unwrap();
    env.exec(route).unwrap();
}

const SETUP: &str = r#"
    A_Admin.SetManualClock(100)
    local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
    if popup then popup:GetButton2():Click() end
    function Tick() A_Admin.AdvanceTime(.6) end
"#;

#[test]
fn open_wallets_refresh_to_123456_copper() {
    run_case("balance=123456; coins='12/34/56'", MONEY);
}

#[test]
fn open_wallets_refresh_to_987654_copper() {
    run_case("balance=987654; coins='98/76/54'", MONEY);
}

const MONEY: &str = r#"
    A_Admin.SetMoney(10000)
    A_Admin.SetMerchantItems({19168,2840})
    A_Admin.OpenMerchant(false)
    Tick()
    local merchant = MerchantMoneyFrame
    assert(MerchantFrame:IsVisible() and merchant:IsVisible(), 'merchant wallet not visible')
    local backpack = ContainerFrameCombinedBags:IsVisible() and ContainerFrameCombinedBags or ContainerFrame1
    if not backpack:IsVisible() then
        OpenBackpack()
        Tick()
        backpack = ContainerFrameCombinedBags:IsVisible() and ContainerFrameCombinedBags or ContainerFrame1
    end
    local wallet = backpack.MoneyFrame
    assert(wallet:IsVisible(), 'backpack wallet not visible')
    local function check(frame, expected)
        local actual = table.concat({frame.GoldButton:GetText(), frame.SilverButton:GetText(), frame.CopperButton:GetText()}, '/')
        assert(actual == expected, 'wallet coins: expected '..expected..', got '..actual)
    end
    check(merchant, '1/0/0')
    check(wallet, '1/0/0')
    A_Admin.SetMoney(balance)
    Tick()
    assert(GetMoney() == balance)
    check(merchant, coins)
    check(wallet, coins)
"#;

#[test]
fn open_territory_tooltip_refreshes_to_alliance() {
    run_case("control='friendly'; faction='Alliance'; red=.1; green=1", ZONE);
}

#[test]
fn open_territory_tooltip_refreshes_to_horde() {
    run_case("control='hostile'; faction='Horde'; red=1; green=.1", ZONE);
}

const ZONE: &str = r#"
    A_Admin.SetZonePVP('contested', false, '')
    A_Admin.SetZone('Audit Territory', 12)
    A_Admin.SetSubZone('Audit Outpost')
    Tick()
    local button = MinimapCluster.ZoneTextButton
    assert(button:IsVisible())
    A_Admin.SetMouseOverFrame(button)
    assert(button:GetScript('OnEnter'))(button)
    local function checkColor(r, g, b)
        local actualR, actualG, actualB = MinimapZoneText:GetTextColor()
        assert(math.abs(actualR-r)<.001 and math.abs(actualG-g)<.001 and math.abs(actualB-b)<.001,
            string.format('zone caption color: expected %.1f/%.1f/%.1f, got %.1f/%.1f/%.1f', r,g,b,actualR,actualG,actualB))
    end
    local function checkTooltip(text)
        assert(GameTooltip:IsVisible() and GameTooltip:GetOwner() == button)
        assert(GameTooltip:GetLeftLine(3):GetText() == text, 'territory tooltip: '..GameTooltip:GetLeftLine(3):GetText())
    end
    assert(MinimapZoneText:GetText() == 'Audit Outpost')
    checkColor(1,.7,0)
    checkTooltip('(Contested Territory)')
    A_Admin.SetZonePVP(control, true, faction)
    Tick()
    local kind, isSubZone, name = C_PvP.GetZonePVPInfo()
    assert(kind == control and isSubZone and name == faction)
    checkColor(red, green, .1)
    checkTooltip('('..faction..' Territory)')
"#;

#[test]
fn shield_block_row_refreshes_to_17_5_percent() {
    run_case("chance=17.5; display='18%'; detail='17.50%'", BLOCK);
}

#[test]
fn shield_block_row_refreshes_to_32_25_percent() {
    run_case("chance=32.25; display='32%'; detail='32.25%'", BLOCK);
}

const BLOCK: &str = r#"
    A_Admin.SetPlayerClass(1)
    A_Admin.EquipItem(17,2217)
    assert(C_PaperDollInfo.OffhandHasShield())
    A_Admin.SetPlayerBlockChance(5)
    ToggleCharacter('PaperDollFrame')
    Tick()
    local pane = CharacterStatsPaneScrollBox
    assert(pane:IsVisible())
    local box = pane.ScrollBox
    local function visibleBlock()
        local found
        box:ForEachFrame(function(f)
            if f.Label and f.Label:GetText() == 'Block:' and f:IsVisible() then found=f end
        end)
        return found
    end
    local function seek()
        for i=0,10 do
            box:SetScrollPercentage(i/10,true)
            Tick()
            local found=visibleBlock()
            if found then return found end
        end
        error('Block row not visible')
    end
    local row = seek()
    local function check(expected, tooltipDetail)
        local actual = row.Value:GetText()
        GameTooltip:Hide()
        A_Admin.SetMouseOverFrame(row)
        assert(row:GetScript('OnEnter'))(row)
        assert(GameTooltip:IsVisible() and GameTooltip:GetOwner() == row)
        local tip = GameTooltip:GetLeftLine(2):GetText()
        assert(actual == expected and tip:find(tooltipDetail,1,true),
            'block row/hover: expected '..expected..' / '..tooltipDetail..', got '..actual..' / '..tip)
    end
    check('5%', '5.00%')
    A_Admin.SetPlayerBlockChance(chance)
    Tick()
    assert(GetBlockChance() == chance)
    row = assert(visibleBlock(), 'Block row must remain visible after input')
    check(display, detail)
"#;

#[test]
fn open_guild_roster_refreshes_to_surveyor() {
    run_case("newName='Audit Surveyor'", ROSTER);
}

#[test]
fn open_guild_roster_refreshes_to_courier() {
    run_case("newName='Audit Courier'", ROSTER);
}

const ROSTER: &str = r#"
    A_Admin.SetPlayerBattleNetInfo('Uther#1234',42,nil,nil,nil,nil,nil,true,true)
    assert(BNConnected(), 'guild panel requires a connected account')
    A_Admin.SetGuildInfo('Audit Guild','Guild Master',3)
    local function roster(name)
        A_Admin.SetGuildRoster(string.format([=[
            [{"name":"%s","guid":"%s","rankIndex":1,"online":true},
            {"name":"%s","guid":"Player-0-00000031","rankIndex":2,"online":true}]
        ]=], UnitName('player'), UnitGUID('player'), name))
    end
    roster('Audit Original')
    -- Establish the initial roster before opening the original panel, as in audit 52.
    A_Admin.FireEvent('GUILD_ROSTER_UPDATE')
    ToggleGuildFrame()
    Tick()
    CommunitiesFrame.RosterTab:Click()
    Tick()
    local list = CommunitiesFrame.MemberList
    assert(list:IsVisible(), 'original guild roster not visible')
    local function check(name)
        local names={}
        list.ScrollBox:ForEachFrame(function(row)
            if row:IsVisible() then names[#names+1] = row.NameFrame.Name:GetText() end
        end)
        assert(tContains(names,name), 'roster row: expected '..name..', got '..table.concat(names, ', '))
    end
    check('Audit Original')
    roster(newName)
    Tick()
    assert(GetGuildRosterInfo(2) == newName, 'guild getter did not accept snapshot')
    check(newName)
"#;
