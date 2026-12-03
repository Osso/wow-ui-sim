#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn original_channel_list_distinguishes_display_rows_and_joined_numbers() {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(DISPLAY_ROWS).unwrap();
}

const DISPLAY_ROWS: &str = r#"
    A_Admin.SetManualClock(100)
    assert(GetNumGroupChannels()==0 and GetNumDisplayChannels()==0)
    assert(select('#',GetChannelList())==0)
    assert(GetSelectedDisplayChannel()==nil and GetNumChannelMembers()==nil)
    for _,key in ipairs({37,'Missing Channel'}) do
        local id,name,third,flag=GetChannelName(key)
        assert(id==0 and name==nil and third==0 and flag==false)
        assert(select('#',GetChannelName(key))==4)
    end
    JoinChannelByName('Audit Alpha')
    JoinChannelByName('Audit Beta')
    A_Admin.SetChatChannelGroup('Audit Beta',Enum.ChatChannelType.PublicParty)
    A_Admin.SetChatChannelDisplayState('Audit Alpha',1,0)
    A_Admin.SetChatChannelDisplayState('Audit Beta',2,nil)
    A_Admin.SetChatChannelAliases('Audit Alpha','["Audit Alias"]')
    local id,name=GetChannelName('Audit Alias')
    assert(id==1 and name=='Audit Alpha')
    id,name=GetChannelName('2')
    assert(id==2 and name=='Audit Beta')
    id,name=GetChannelName(2)
    assert(id==2 and name=='Audit Beta')
    A_Admin.SetChatDisplayHeaders(string.format([=[[
        {"name":"Audit Group Header","category":"CHANNEL_CATEGORY_GROUP","group":true,
        "collapsed":false,"count":0,"active":true,"channelType":%d},
        {"name":"Audit Custom Header","category":"CHANNEL_CATEGORY_CUSTOM","group":false,
        "collapsed":false,"count":null,"active":true,"channelType":%d}
    ]]=],Enum.ChatChannelType.PublicParty,Enum.ChatChannelType.Custom))
    ToggleChannelFrame()
    A_Admin.AdvanceTime(.5)
    assert(ChannelFrame:IsVisible())
    assert(GetNumGroupChannels()==2 and GetNumDisplayChannels()==4)
    local list={GetChannelList()}
    assert(#list==6 and list[1]==1 and list[2]=='Audit Alpha' and list[3]==true)
    assert(list[4]==2 and list[5]=='Audit Beta' and list[6]==false)
    local name,header,collapsed,number,count,active,category=GetChannelDisplayInfo(1)
    assert(name=='Audit Group Header' and header and not collapsed and number==nil and count==0 and active and category=='CHANNEL_CATEGORY_GROUP')
    name,header,collapsed,number,count=GetChannelDisplayInfo(2)
    assert(name=='Audit Beta' and not header and number==2 and count==nil)
    name,header,collapsed,number,count=GetChannelDisplayInfo(3)
    assert(name=='Audit Custom Header' and header and number==nil and count==nil)
    name,header,collapsed,number,count=GetChannelDisplayInfo(4)
    assert(name=='Audit Alpha' and not header and number==1 and count==0)
    local function button(name)
        for _,row in ipairs(ChannelFrame.ChannelList.buttons) do
            if row:IsVisible() and row:GetChannelName()==name then return row end
        end
        error('missing original channel row '..name)
    end
    local groupHeader=button('Audit Group Header')
    assert(groupHeader:GetCategory()=='CHANNEL_CATEGORY_GROUP' and groupHeader:GetChannelID()==nil)
    assert(button('Audit Beta'):GetChannelNumber()==2)
    local customHeader=button('Audit Custom Header')
    assert(customHeader:GetCategory()=='CHANNEL_CATEGORY_CUSTOM' and customHeader:GetChannelID()==nil)
    assert(button('Audit Alpha'):GetChannelNumber()==1)
    SetSelectedDisplayChannel(4)
    assert(GetSelectedDisplayChannel()==4)
    A_Admin.SetChatChannelRosterCount('Audit Alpha','0')
    assert(GetNumChannelMembers()==nil)
    A_Admin.SetChatChannelRosterCount('Audit Alpha','4294967296')
    assert(GetNumChannelMembers()==0)
    A_Admin.SetChatChannelRosterCount('Audit Alpha','4294967295')
    assert(GetNumChannelMembers()==-1)
    A_Admin.SetChatChannelRosterCount('Audit Alpha',nil)
    assert(GetNumChannelMembers()==1)
    A_Admin.SetChatChannelGroup('Audit Alpha',Enum.ChatChannelType.PrivateParty)
    A_Admin.FireEvent('CHANNEL_UI_UPDATE')
    A_Admin.AdvanceTime(.5)
    assert(GetNumGroupChannels()==3 and GetNumDisplayChannels()==4)
    assert(GetSelectedDisplayChannel()==2 and button('Audit Alpha'):GetChannelNumber()==1)
    assert(GetChannelName('Audit Alpha')==1 and GetChannelName('Audit Beta')==2)
"#;
