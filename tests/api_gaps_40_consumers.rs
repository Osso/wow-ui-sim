#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::common::blizzard_addon_harness::with_blizzard_addon_closure;

#[test]
fn renown_reward_resolves_item_from_transmog_source() {
    with_blizzard_addon_closure(
        &["Blizzard_ObjectAPI", "Blizzard_FrameXMLUtil"],
        &[],
        |env, _| {
            let state = env.state();
            let mut sim = state.borrow_mut();
            let mut first = sim.world.transmog_appearances[0].clone();
            first.source_id = 900001;
            first.category_id = 2;
            first.inventory_type = Some(3);
            first.item_id = 16444;
            let mut second = first.clone();
            second.source_id = 900002;
            second.item_id = 16476;
            sim.world.transmog_appearances = vec![first, second];
            drop(sim);
            env.exec(
                r#"
            local _, first = RenownRewardUtil.GetRenownRewardDisplayData({transmogID = 900001})
            local _, second = RenownRewardUtil.GetRenownRewardDisplayData({transmogID = 900002})
            assert(first == "Field Marshal's Silk Spaulders", tostring(first))
            assert(second == "Field Marshal's Lamellar Pauldrons", tostring(second))
            assert(C_Transmog.GetItemIDForSource(900003) == nil)
        "#,
            )
            .unwrap();
        },
    );
}

#[test]
fn original_input_util_scales_consumed_cursor_movement() {
    with_blizzard_addon_closure(&["Blizzard_SharedXML"], &[], |env, _| {
        env.exec(
            r#"
            DeltaParent = CreateFrame('Frame', nil, UIParent)
            DeltaParent:SetScale(2)
        "#,
        )
        .unwrap();
        env.state()
            .borrow_mut()
            .set_mouse_position(Some((100.0, 100.0)));
        check_cursor_move(env, (120.0, 110.0), (20.0, -10.0));
        check_cursor_move(env, (112.0, 90.0), (-8.0, 20.0));
    });
}

fn check_cursor_move(
    env: &wow_ui_sim::lua_api::WowLuaEnv,
    position: (f32, f32),
    delta: (f64, f64),
) {
    env.state().borrow_mut().set_mouse_position(Some(position));
    let (dx, dy, scale): (f64, f64, f64) = env
        .eval(
            r#"
        local dx, dy = InputUtil.GetCursorDelta(DeltaParent)
        return dx, dy, DeltaParent:GetEffectiveScale()
    "#,
        )
        .unwrap();
    assert_eq!((dx * scale, dy * scale), delta);
    assert_eq!(
        env.eval::<(f64, f64)>("return InputUtil.GetCursorDelta(DeltaParent)")
            .unwrap(),
        (0.0, 0.0)
    );
}

const PET_TAMER_TEST: &str = r#"
    SetCVar('showTamers', true)
    debug.getregistry().__wow_C_PetInfo_state.petTamersByMapID[2025] = {{areaPoiID = 9001}}
    local provider = CreateFromMixins(PetTamerDataProviderMixin)
    local map = {pins = {}}
    function map:GetMapID() return 2025 end
    function map:RemoveAllPinsByTemplate() self.pins = {} end
    function map:AcquirePin(template, info) self.pins[#self.pins+1] = {template, info.areaPoiID} end
    provider.owningMap = map
    provider:RefreshAllData()
    assert(#map.pins == 0)
    A_Admin.SetMinimapPresentationState('{"canTrackBattlePets":true}')
    provider:RefreshAllData()
    assert(#map.pins == 1 and map.pins[1][1] == 'PetTamerPinTemplate' and map.pins[1][2] == 9001)
    A_Admin.SetMinimapPresentationState('{"canTrackBattlePets":false}')
    provider:RefreshAllData()
    assert(#map.pins == 0)
"#;

#[test]
fn original_pet_tamer_provider_obeys_tracking_capability() {
    with_blizzard_addon_closure(
        &["Blizzard_UIPanels_Game", "Blizzard_WorldMap"],
        &[],
        |env, _| {
            env.exec(PET_TAMER_TEST).unwrap();
        },
    );
}

#[test]
fn battlefield_chat_filters_join_messages_until_winner_is_known() {
    with_blizzard_addon_closure(&["Blizzard_ChatFrame"], &[], |env, _| {
        env.exec(
            r#"
            local frame = Mixin(CreateFrame('Frame'), BattlegroundChatFiltersMixin)
            frame:OnLoad()
            local message = ERR_RAID_MEMBER_ADDED_S:format('Alice')
            assert(frame:FilterChatMsgSystem('CHAT_MSG_SYSTEM', message))
            A_Admin.SetBattlefieldWinner(0)
            assert(not frame:FilterChatMsgSystem('CHAT_MSG_SYSTEM', message))
            assert(GetBattlefieldWinner() == 0)
            A_Admin.SetBattlefieldWinner(nil)
            assert(frame:FilterChatMsgSystem('CHAT_MSG_SYSTEM', message))
        "#,
        )
        .unwrap();
    });
}
