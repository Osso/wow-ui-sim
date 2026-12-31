//! Requests to the housing service, house level rewards and the held input of the house editor.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use crate::common::placed_decor::{LAMP, place_chair_and_lamp};
use wow_ui_sim::c_api::c_housing::editing_input::LayoutRequest;
use wow_ui_sim::c_api::c_housing::exterior::ExteriorFixturePoint;
use wow_ui_sim::c_api::c_housing::service_requests::HousingRequest;
use wow_ui_sim::lua_api::WowLuaEnv;

const BASIC_MODE: i32 = 1;
const EXPERT_MODE: i32 = 2;
const LAYOUT_MODE: i32 = 3;
const CUSTOMIZE_MODE: i32 = 4;
const EXTERIOR_MODE: i32 = 6;
/// `Enum.PlayerInteractionType.HousingBulletinBoard`.
const BULLETIN_BOARD: i32 = 72;

fn housing_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create environment");
    run(
        &env,
        r#"
        Events = {}
        function Listen(...)
            local frame = CreateFrame("Frame")
            for _, name in ipairs({...}) do frame:RegisterEvent(name) end
            frame:SetScript("OnEvent", function(_, ...) Events[#Events + 1] = {...} end)
        end
    "#,
    );
    place_chair_and_lamp(&env, Some(LAMP));
    env
}

fn run(env: &WowLuaEnv, code: &str) {
    env.exec(code).unwrap_or_else(|error| panic!("{error}"));
}

fn set_mode(env: &WowLuaEnv, mode: i32) {
    env.state().borrow_mut().housing.active_house_editor_mode = mode;
}

fn requests(env: &WowLuaEnv) -> Vec<HousingRequest> {
    std::mem::take(&mut env.state().borrow_mut().housing.service.requests)
}

#[test]
fn a_neighborhood_name_is_checked_inside_the_call() {
    let env = housing_env();
    run(
        &env,
        r#"
        Listen("NEIGHBORHOOD_NAME_VALIDATED")
        for _, name in ipairs({ "ab", "abc", ("x"):rep(50), ("x"):rep(51) }) do
            C_Housing.ValidateNeighborhoodName(name)
        end
        assert(#Events == 4)
        assert(not Events[1][2] and Events[2][2] and Events[3][2] and not Events[4][2])
        C_Housing.TryRenameNeighborhood("no")
        assert(#Events == 5 and Events[5][2] == false)
        C_Housing.TryRenameNeighborhood("Old Oaks")
        assert(#Events == 5)
        C_Housing.CreateNeighborhoodCharter("Old Oaks")
    "#,
    );
    let rename = HousingRequest::RenameNeighborhood("Old Oaks".into());
    assert_eq!(requests(&env), [rename], "a charter needs its window");
}

#[test]
fn the_charter_window_creates_a_charter_and_closes_only_itself() {
    let env = housing_env();
    env.state()
        .borrow_mut()
        .active_player_interactions
        .extend([75, 77]);
    run(
        &env,
        r#"
        C_Housing.CreateNeighborhoodCharter("Old Oaks")
        C_Housing.CreateGuildNeighborhood("Old Oaks")
        C_Housing.OnCreateGuildNeighborhoodClosed()
        C_Housing.OnCreateCharterNeighborhoodClosed()
    "#,
    );
    assert_eq!(
        requests(&env),
        [HousingRequest::CreateCharter("Old Oaks".into())]
    );
    let sim = env.state().borrow();
    assert!(sim.active_player_interactions.contains(&77));
    assert!(!sim.active_player_interactions.contains(&75));
}

#[test]
fn an_ownership_answer_needs_an_offer() {
    let env = housing_env();
    run(&env, "C_Housing.AcceptNeighborhoodOwnership()");
    assert_eq!(requests(&env), []);
    env.state().borrow_mut().housing.service.ownership_offer = Some("Hood-1".into());
    run(&env, "C_Housing.DeclineNeighborhoodOwnership()");
    assert_eq!(
        requests(&env),
        [HousingRequest::DeclineOwnership("Hood-1".into())]
    );
}

#[test]
fn a_mounted_player_does_not_travel() {
    let env = housing_env();
    env.supply_mounted(true).expect("mount the player");
    run(
        &env,
        r#"
        Listen("UI_ERROR_MESSAGE")
        C_Housing.VisitHouse("Hood-1", "House-1", 4)
        assert(#Events == 1)
        assert(Events[1][2] == LE_GAME_ERR_NOT_WHILE_MOUNTED)
        assert(Events[1][3] == ERR_NOT_WHILE_MOUNTED)
    "#,
    );
    assert_eq!(requests(&env), []);
    env.supply_mounted(false).expect("dismount the player");
    run(&env, r#"C_Housing.TeleportHome("Hood-1", "House-1", 4)"#);
    let travel = HousingRequest::Travel {
        home: true,
        neighborhood: "Hood-1".into(),
        house: "House-1".into(),
        plot: 4,
    };
    assert_eq!(requests(&env), [travel]);
}

#[test]
fn the_character_list_arrives_after_the_request() {
    let env = housing_env();
    run(
        &env,
        r#"
        Listen("PLAYER_CHARACTER_LIST_UPDATED", "CURRENT_HOUSE_INFO_RECIEVED")
        C_Housing.RequestCurrentHouseInfo()
        C_Housing.RequestPlayerCharacterList()
        assert(#Events == 0)
    "#,
    );
    env.process_timers().expect("deliver the replies");
    run(
        &env,
        r#"
        assert(#Events == 1, "no house, so no house reply")
        local characters, owner = Events[1][2], Events[1][3]
        assert(#characters == 1 and owner == 1)
        assert(characters[1].characterName == UnitName("player"))
        assert(characters[1].classID == select(3, UnitClass("player")))
        assert(characters[1].playerGUID == UnitGUID("player"))
        assert(characters[1].error == Enum.HouseOwnerError.None)
    "#,
    );
}

#[test]
fn a_neighborhood_search_needs_a_battle_net_friend() {
    let env = housing_env();
    run(
        &env,
        r#"
        assert(C_Housing.SearchBNetFriendNeighborhoodsByID(-5) == false)
        assert(C_Housing.SearchBNetFriendNeighborhoods("Nobody#0") == false)
        assert(C_Housing.GetCurrentHouseRefundAmount() == 0)
        assert(C_Housing.CanTakeReportScreenshot(1)
            == Enum.InvalidPlotScreenshotReason.NoNeighborhoodFound)
    "#,
    );
    assert_eq!(requests(&env), []);
}

#[test]
fn each_house_level_answers_with_its_rewards() {
    let env = housing_env();
    run(
        &env,
        r#"
        Listen("RECEIVED_HOUSE_LEVEL_REWARDS")
        C_Housing.GetHouseLevelRewardsForLevel(1)
        C_Housing.GetHouseLevelRewardsForLevel(99)
        assert(Events[1][2] == 1 and Events[2][2] == 99)
        assert(#Events[2][3] == 0)
        First = Events[1][3]
    "#,
    );
    #[cfg(feature = "client-wowforever")]
    run(&env, "assert(#First == 0)");
    #[cfg(not(feature = "client-wowforever"))]
    run(
        &env,
        r#"
        assert(#First == 2)
        assert(First[1].objectName == "Initial Room Collection")
        assert(First[1].iconTexture == 4217590)
        assert(First[1].type == Enum.HouseLevelRewardType.Object)
        assert(First[2].objectName == "Exterior Decoration")
    "#,
    );
}

#[test]
fn a_turned_decor_keeps_its_angle_after_a_save() {
    let env = housing_env();
    run(&env, "C_HousingBasicMode.RotateDecor(2)");
    set_mode(&env, BASIC_MODE);
    run(
        &env,
        r#"
        C_HousingBasicMode.RotateDecor(2)
        C_HousingBasicMode.RotateDecor(1)
        C_HousingBasicMode.CommitDecorMovement()
    "#,
    );
    let sim = env.state().borrow();
    let input = &sim.housing.editing_input;
    let angle = input.saved_decor_angles["Decor-Selection-2001"];
    assert!((angle - 45_f64.to_radians()).abs() < 1e-9, "{angle}");
    assert_eq!(input.decor_angle, 0.0);
}

#[test]
fn the_removed_decor_leaves_the_house() {
    let env = housing_env();
    run(
        &env,
        r#"
        Listen("HOUSING_DECOR_REMOVED")
        C_HousingExpertMode.RemoveSelectedDecor()
        C_HousingExpertMode.RemoveSelectedDecor()
        assert(#Events == 1 and Events[1][2] == "Decor-Selection-2001")
        assert(C_HousingDecor.GetNumDecorPlaced() == 1)
        assert(not C_HousingDecor.IsDecorSelected())
    "#,
    );
}

#[test]
fn the_rotation_axes_follow_each_other() {
    let env = housing_env();
    set_mode(&env, EXPERT_MODE);
    let axis = || env.state().borrow().housing.editing_input.rotation_axis;
    run(&env, "C_HousingExpertMode.SelectNextRotationAxis()");
    assert_eq!(axis(), None, "the rotation submode is not active");
    run(
        &env,
        "C_HousingExpertMode.SetPrecisionSubmode(Enum.HousingPrecisionSubmode.Rotate)",
    );
    for expected in [1, 2, 4, 1] {
        run(&env, "C_HousingExpertMode.SelectNextRotationAxis()");
        assert_eq!(axis(), Some(expected));
    }
    run(
        &env,
        r#"
        C_HousingExpertMode.SetPrecisionIncrementingActive(Enum.HousingIncrementType.RotateLeft, true)
        C_HousingExpertMode.SetPrecisionIncrementingActive(1024, true)
    "#,
    );
    assert_eq!(
        env.state().borrow().housing.editing_input.held_increments,
        64
    );
    run(
        &env,
        "C_HousingExpertMode.SetPrecisionIncrementingActive(Enum.HousingIncrementType.RotateLeft, false)",
    );
    assert_eq!(axis(), None);
}

/// Clean-room answer 579.
#[test]
fn a_precision_reset_drops_the_unsaved_rotation() {
    let env = housing_env();
    let angle = || env.state().borrow().housing.editing_input.decor_angle;
    run(
        &env,
        r#"
        assert(not pcall(C_HousingExpertMode.ResetPrecisionChanges))
        C_HousingExpertMode.SetPrecisionSubmode(Enum.HousingPrecisionSubmode.Translate)
    "#,
    );
    env.state().borrow_mut().housing.editing_input.decor_angle = 1.0;
    run(&env, "C_HousingExpertMode.ResetPrecisionChanges(false)");
    assert_eq!(angle(), 1.0, "another editor mode");
    set_mode(&env, EXPERT_MODE);
    run(&env, "C_HousingExpertMode.ResetPrecisionChanges(true)");
    assert_eq!(angle(), 1.0, "another submode");
    run(&env, "C_HousingExpertMode.ResetPrecisionChanges(false)");
    assert_eq!(angle(), 0.0);
    env.state().borrow_mut().housing.editing_input.decor_angle = 1.0;
    run(
        &env,
        r#"
        C_HousingExpertMode.SetPrecisionSubmode(Enum.HousingPrecisionSubmode.Rotate)
        C_HousingExpertMode.ResetPrecisionChanges("any value")
    "#,
    );
    assert_eq!(angle(), 0.0);
}

/// Clean-room answer 579.
#[test]
fn the_end_of_exterior_editing_clears_the_fixture_point() {
    let env = housing_env();
    let point = ExteriorFixturePoint {
        owner_hash: 11,
        selected_fixture_id: None,
        options: Vec::new(),
        can_remove: false,
    };
    env.state()
        .borrow_mut()
        .housing
        .exterior
        .selected_fixture_point = Some(point);
    run(
        &env,
        r#"
        Listen("HOUSING_FIXTURE_POINT_SELECTION_CHANGED")
        C_HouseExterior.CancelActiveExteriorEditing()
        assert(#Events == 0 and C_HouseExterior.HasSelectedFixturePoint())
    "#,
    );
    set_mode(&env, EXTERIOR_MODE);
    run(
        &env,
        r#"
        C_HouseExterior.CancelActiveExteriorEditing()
        C_HouseExterior.CancelActiveExteriorEditing()
        assert(#Events == 1 and Events[1][2] == false)
        assert(not C_HouseExterior.HasSelectedFixturePoint())
    "#,
    );
}

#[test]
fn a_dye_preview_changes_and_clears() {
    let env = housing_env();
    set_mode(&env, CUSTOMIZE_MODE);
    let slot = serde_json::json!({ "ID": 7 });
    env.state().borrow_mut().housing.placed_decor.records[1]
        .dye_slots
        .push(slot);
    run(
        &env,
        r#"
        Listen("HOUSING_DECOR_CUSTOMIZATION_CHANGED")
        local mode = C_HousingCustomizeMode
        mode.ApplyDyeToSelectedDecor(8, 3)
        assert(#Events == 0 and #mode.GetPreviewDyesOnSelectedDecor() == 0)
        mode.ApplyDyeToSelectedDecor(7, 3)
        mode.ApplyDyeToSelectedDecor(7, 5)
        local dyes = mode.GetPreviewDyesOnSelectedDecor()
        assert(#dyes == 1 and dyes[1].dyeSlotID == 7 and dyes[1].dyeColorID == 5)
        mode.ClearDyesForSelectedDecor()
        mode.ClearDyesForSelectedDecor()
        assert(#mode.GetPreviewDyesOnSelectedDecor() == 0)
        assert(#Events == 3 and Events[3][2] == "Decor-Selection-2001")
    "#,
    );
}

#[test]
fn a_saved_dye_stays_on_the_decor() {
    let env = housing_env();
    set_mode(&env, CUSTOMIZE_MODE);
    env.state().borrow_mut().housing.placed_decor.records[1]
        .dye_slots
        .push(serde_json::json!({ "ID": 7 }));
    run(
        &env,
        r#"
        Listen("HOUSING_DECOR_CUSTOMIZATION_CHANGED")
        local mode = C_HousingCustomizeMode
        assert(mode.CommitDyesForSelectedDecor() == false and #Events == 0)
        mode.ApplyDyeToSelectedDecor(7, 3)
        assert(mode.CommitDyesForSelectedDecor() == true and #Events == 1)
        assert(#mode.GetPreviewDyesOnSelectedDecor() == 1)
        assert(mode.GetSelectedDecorInfo().dyeSlots[1].dyeColorID == nil)
    "#,
    );
    env.process_timers().expect("deliver the reply");
    run(
        &env,
        r#"
        local mode = C_HousingCustomizeMode
        assert(#Events == 2 and Events[2][2] == "Decor-Selection-2001")
        assert(#mode.GetPreviewDyesOnSelectedDecor() == 0)
        assert(mode.GetSelectedDecorInfo().dyeSlots[1].dyeColorID == 3)
        mode.ApplyDyeToSelectedDecor(7, 3)
        assert(mode.CommitDyesForSelectedDecor() == true, "the present color counts")
        mode.ApplyDyeToSelectedDecor(7, nil)
        assert(mode.CommitDyesForSelectedDecor() == false, "a removal alone does not count")
        assert(table.concat(mode.GetRecentlyUsedDyes(), ",") == "3")
    "#,
    );
    env.process_timers().expect("deliver the reply");
    run(
        &env,
        "assert(C_HousingCustomizeMode.GetSelectedDecorInfo().dyeSlots[1].dyeColorID == nil)",
    );
}

#[test]
fn the_editor_modes_read_one_selection() {
    let env = housing_env();
    run(
        &env,
        r#"
        local modes = { C_HousingBasicMode, C_HousingExpertMode, C_HousingCustomizeMode }
        for _, mode in ipairs(modes) do
            assert(mode.IsDecorSelected() and mode.GetSelectedDecorInfo().decorID == 2001)
        end
        C_HousingDecor.SetPlacedDecorEntrySelected("Decor-Selection-2001", false)
        for _, mode in ipairs(modes) do
            assert(mode.IsDecorSelected() == false and mode.GetSelectedDecorInfo() == nil)
        end
        A_Admin.SetHousingBasicExteriorSelected(true)
        assert(C_HousingBasicMode.IsHouseExteriorSelected())
        assert(C_HousingExpertMode.IsHouseExteriorSelected())
    "#,
    );
}

#[test]
fn a_stair_choice_ends_the_selections() {
    let env = housing_env();
    set_mode(&env, LAYOUT_MODE);
    run(
        &env,
        r#"
        local layout = '{"door":{"componentId":4,"roomGuid":"Room-1"},"floorplan":9}'
        A_Admin.SetHousingLayout(layout)
        C_HousingLayout.ConfirmStairChoice(Enum.HousingLayoutStairDirection.Down)
        assert(not C_HousingLayout.HasAnySelections())
        A_Admin.SetHousingLayout(layout)
        C_HousingLayout.ConfirmStairChoice(nil)
        assert(not C_HousingLayout.HasAnySelections())
        A_Admin.SetHousingLayout('{"room":"Room-1"}')
        C_HousingLayout.RotateFocusedRoom(true)
        C_HousingLayout.MoveDraggedRoom(1, "Room-2", 2)
        C_HousingLayout.DeselectRoomOrDoor()
        C_HousingLayout.RotateFocusedRoom(true)
    "#,
    );
    let stairs = LayoutRequest::PlaceStairs {
        room_guid: "Room-1".into(),
        door: 4,
        floorplan: 9,
        up: false,
    };
    let turn = LayoutRequest::RotateRoom {
        room_guid: Some("Room-1".into()),
        left: true,
    };
    let sim = env.state().borrow();
    assert_eq!(sim.housing.editing_input.layout_requests, [stairs, turn]);
}

#[test]
fn the_layout_camera_zooms_between_its_limits() {
    let env = housing_env();
    run(
        &env,
        "assert(C_HousingLayout.ZoomLayoutCamera(true) == false)",
    );
    set_mode(&env, LAYOUT_MODE);
    run(
        &env,
        r#"
        assert(C_HousingLayout.ZoomLayoutCamera(false) == false)
        local steps = 0
        while C_HousingLayout.ZoomLayoutCamera(true) do steps = steps + 1 end
        assert(steps == 18, steps)
        C_HousingLayout.MoveLayoutCamera(Enum.HousingLayoutCameraDirection.Up, true)
        C_HousingLayout.MoveLayoutCamera(Enum.HousingLayoutCameraDirection.Left, true)
        C_HousingLayout.MoveLayoutCamera(Enum.HousingLayoutCameraDirection.Up, false)
        C_HousingLayout.MoveLayoutCamera(16, true)
    "#,
    );
    let sim = env.state().borrow();
    assert_eq!(sim.housing.editing_input.camera_directions, 4);
}

#[test]
fn the_open_invitations_arrive_as_a_list() {
    let env = housing_env();
    run(
        &env,
        r#"
        Listen("PENDING_NEIGHBORHOOD_INVITES_RECIEVED", "NEIGHBORHOOD_INVITE_RESPONSE")
        C_HousingNeighborhood.InvitePlayerToNeighborhood("Thrynn")
        C_HousingNeighborhood.InvitePlayerToNeighborhood("THRYNN")
        C_HousingNeighborhood.InvitePlayerToNeighborhood("Branna")
        C_HousingNeighborhood.RequestPendingNeighborhoodInvites()
        assert(#Events == 0)
    "#,
    );
    env.process_timers().expect("deliver the replies");
    run(
        &env,
        r#"
        assert(#Events == 4, #Events)
        assert(Events[2][1] == "NEIGHBORHOOD_INVITE_RESPONSE")
        assert(Events[2][2] == Enum.NeighborhoodInviteResult.Success)
        local names = Events[4][3]
        assert(#names == 2 and names[1] == "Thrynn" and names[2] == "Branna")
    "#,
    );
}

const PLOT_EVENTS: &str = r#"
    Listen("PURCHASE_PLOT_RESULT", "PLAYER_MONEY", "CLOSE_PLOT_CORNERSTONE")
    A_Admin.SetAccountExpansionLevel(11)
    function OpenPlot(plot, moves, movePrice)
        A_Admin.SetHousingNeighborhoodState(([[{"cornerstone":{"house":{"plotID":%d,"plotCost":400},
            "neighborhood":{"neighborhoodType":2,"neighborhoodOwnerType":0,"neighborhoodName":"Oak Grove",
            "neighborhoodGUID":"Hood-1","ownerGUID":""},"purchaseMode":%d,"discountedMovePrice":%d,
            "moveCooldownTime":0,"previousHouseIdentifier":"Old Mill","cantPurchaseReason":0,
            "plotAvailable":true,"plotOwned":false},"plots":[
            {"plotID":4,"plotDataID":4,"name":"Plot 4","x":0.1,"y":0.1,"ownerType":3,"ownerName":"Me"},
            {"plotID":9,"plotDataID":9,"name":"Plot 9","x":0.2,"y":0.2,"ownerType":0}]}]])
            :format(plot, moves and 2 or 0, movePrice or 0))
    end
    function PlotOwner(plot)
        for _, info in ipairs(C_HousingNeighborhood.GetNeighborhoodMapData()) do
            if info.plotID == plot then return info.ownerType, info.ownerName end
        end
    end
"#;

/// `GetNeighborhoodMapData` makes its positions with the stock `CreateVector2D`.
fn plot_env() -> WowLuaEnv {
    let env = housing_env();
    let vector = crate::common::blizzard_ui_dir().join("Blizzard_SharedXML/Vector2D.lua");
    let source = std::fs::read_to_string(vector).expect("read the stock Vector2D.lua");
    run(&env, &source);
    run(&env, PLOT_EVENTS);
    env
}

fn owned_plots(env: &WowLuaEnv) -> Vec<(i32, Option<String>)> {
    let sim = env.state().borrow();
    let houses = sim.housing.owned_houses.iter();
    houses
        .map(|house| (house.plot_id as i32, house.house_name.clone()))
        .collect()
}

#[test]
fn a_purchase_changes_the_plot_only_with_the_reply() {
    let env = plot_env();
    run(
        &env,
        r#"
        A_Admin.SetMoney(1000)
        OpenPlot(9)
        Events = {}
        C_HousingNeighborhood.TryPurchasePlot()
        assert(#Events == 0 and PlotOwner(9) == Enum.HousingPlotOwnerType.None and GetMoney() == 1000)
    "#,
    );
    assert_eq!(
        requests(&env),
        [HousingRequest::PurchasePlot("Hood-1".into())]
    );
    env.process_timers().expect("deliver the reply");
    run(
        &env,
        r#"
        assert(Events[1][1] == "PLAYER_MONEY" and GetMoney() == 600)
        assert(Events[2][1] == "PURCHASE_PLOT_RESULT" and Events[2][2] ~= 0)
        assert(Events[3][1] == "CLOSE_PLOT_CORNERSTONE" and #Events == 3)
        local kind, name = PlotOwner(9)
        assert(kind == Enum.HousingPlotOwnerType.Self and name == UnitName("player"))
        assert(C_HousingNeighborhood.GetCornerstoneHouseInfo() == nil)
    "#,
    );
    assert_eq!(owned_plots(&env), [(9, None)]);
}

#[test]
fn a_move_takes_the_house_to_the_open_plot_and_pays_the_refund() {
    let env = plot_env();
    run(
        &env,
        r#"
        A_Admin.SetMoney(1000)
        A_Admin.SetPlayerOwnedHouses({{plotID=4, houseName="Old Mill", neighborhoodGUID="Hood-1", houseGUID="House-1"}})
        OpenPlot(9, true, -250)
        Events = {}
        C_HousingNeighborhood.TryMoveHouse()
        C_HousingNeighborhood.OnCornerstoneClosed()
    "#,
    );
    let request = HousingRequest::MoveHouse {
        neighborhood: "Hood-1".into(),
        plot: 9,
    };
    assert_eq!(requests(&env), [request]);
    env.process_timers().expect("deliver the reply");
    run(
        &env,
        r#"
        assert(GetMoney() == 1250)
        assert(#Events == 2, "the window is closed, so nothing closes it again")
        assert(PlotOwner(4) == Enum.HousingPlotOwnerType.None)
        assert(PlotOwner(9) == Enum.HousingPlotOwnerType.Self)
    "#,
    );
    assert_eq!(owned_plots(&env), [(9, Some("Old Mill".into()))]);
}

#[test]
fn a_refused_purchase_reports_zero_and_changes_nothing() {
    let env = plot_env();
    run(
        &env,
        r#"
        function Refused()
            assert(#Events == 1 and Events[1][1] == "PURCHASE_PLOT_RESULT" and Events[1][2] == 0)
            assert(PlotOwner(9) == Enum.HousingPlotOwnerType.None)
            Events = {}
        end
        OpenPlot(9)
        A_Admin.SetMoney(399)
        Events = {}
        C_HousingNeighborhood.TryPurchasePlot()
    "#,
    );
    env.process_timers().expect("deliver the reply");
    run(
        &env,
        r#"
        Refused()
        A_Admin.SetMoney(1000)
        Events = {}
        A_Admin.SetHousingServiceResult(Enum.HousingResult.GenericFailure)
        C_HousingNeighborhood.TryPurchasePlot()
    "#,
    );
    env.process_timers().expect("deliver the reply");
    assert_eq!(requests(&env).len(), 2);
    run(
        &env,
        r#"
        Refused()
        A_Admin.SetAccountExpansionLevel(10)
        C_HousingNeighborhood.TryPurchasePlot()
        Refused()
    "#,
    );
    assert_eq!(
        requests(&env),
        [],
        "the client refuses without the expansion"
    );
    assert_eq!(owned_plots(&env), []);
}

#[test]
fn a_plot_request_needs_the_service_and_a_cornerstone() {
    let env = plot_env();
    run(
        &env,
        r#"
        C_HousingNeighborhood.TryPurchasePlot()
        C_HousingNeighborhood.TryMoveHouse()
        OpenPlot(9)
        Listen("UI_ERROR_MESSAGE")
        Events = {}
        A_Admin.SetHousingServiceEnabled(false)
        C_HousingNeighborhood.TryPurchasePlot()
        C_HousingNeighborhood.TryMoveHouse()
        assert(#Events == 2)
        for _, event in ipairs(Events) do
            assert(event[2] == LE_GAME_ERR_HOUSING_ACTION_UNAVAILABLE)
            assert(event[3] == ERR_HOUSING_ACTION_UNAVAILABLE)
        end
    "#,
    );
    assert_eq!(requests(&env), []);
}

const BOARD: &str = r#"
    Listen("UPDATE_BULLETIN_BOARD_ROSTER", "UPDATE_BULLETIN_BOARD_MEMBER_TYPE",
        "UPDATE_BULLETIN_BOARD_ROSTER_STATUSES")
    Me = UnitGUID("player")
    A_Admin.SetNeighborhoodBulletinReply(([[{"info":{"neighborhoodType":0,"neighborhoodOwnerType":2,
        "neighborhoodName":"Oak Grove","neighborhoodGUID":"Hood-1","ownerGUID":"%s"},
        "textureSuffix":"dawnmeadow","members":[
        {"playerGUID":"%s","residentName":"Me","residentType":2,"isOnline":true,"plotID":1},
        {"playerGUID":"Player-1-2","residentName":"Ada","residentType":0,"isOnline":true,"plotID":2},
        {"playerGUID":"Player-1-3","residentName":"Bran","residentType":1,"isOnline":false,"plotID":11}]}]])
        :format(Me, Me))
    A_Admin.SetHousingNeighborhoodState('{"isOwner":true}')
"#;

fn board_env() -> WowLuaEnv {
    let env = housing_env();
    run(&env, BOARD);
    env.state()
        .borrow_mut()
        .active_player_interactions
        .insert(BULLETIN_BOARD);
    env
}

#[test]
fn roster_actions_change_the_roster_with_the_reply() {
    let env = board_env();
    run(
        &env,
        r#"
        C_HousingNeighborhood.TryEvictPlayer(11)
        C_HousingNeighborhood.PromoteToManager("Player-1-2")
        C_HousingNeighborhood.DemoteToResident("Player-1-2")
        assert(#Events == 0)
    "#,
    );
    let ada = || "Player-1-2".to_string();
    let sent = [
        HousingRequest::EvictPlayer(11),
        HousingRequest::PromoteToManager(ada()),
        HousingRequest::DemoteToResident(ada()),
    ];
    assert_eq!(requests(&env), sent);
    env.process_timers().expect("deliver the replies");
    run(
        &env,
        r#"
        assert(#Events == 3)
        assert(Events[1][1] == "UPDATE_BULLETIN_BOARD_ROSTER")
        assert(Events[1][2].neighborhoodGUID == "Hood-1" and #Events[1][3] == 2)
        for i, kind in ipairs({ Enum.ResidentType.Manager, Enum.ResidentType.Resident }) do
            local event = Events[i + 1]
            assert(event[1] == "UPDATE_BULLETIN_BOARD_MEMBER_TYPE")
            assert(event[2] == "Player-1-2" and event[3] == kind)
        end
    "#,
    );
}

#[test]
fn an_ownership_transfer_leaves_the_old_owner_as_manager() {
    let env = board_env();
    run(
        &env,
        r#"C_HousingNeighborhood.TransferNeighborhoodOwnership("Player-1-2")"#,
    );
    env.process_timers().expect("deliver the reply");
    run(
        &env,
        r#"
        assert(#Events == 1 and Events[1][1] == "UPDATE_BULLETIN_BOARD_ROSTER_STATUSES")
        local kinds = {}
        for _, row in ipairs(Events[1][2]) do kinds[row.playerGUID] = row.residentType end
        assert(kinds[Me] == Enum.ResidentType.Manager)
        assert(kinds["Player-1-2"] == Enum.ResidentType.Owner)
        assert(kinds["Player-1-3"] == Enum.ResidentType.Manager)
        assert(not C_HousingNeighborhood.IsNeighborhoodOwner())
        assert(C_HousingNeighborhood.IsNeighborhoodManager())
        C_HousingNeighborhood.RequestNeighborhoodRoster()
        assert(Events[2][2].ownerGUID == "Player-1-2")
    "#,
    );
}

#[test]
fn roster_actions_need_the_open_board_but_always_read_their_arguments() {
    let env = board_env();
    run(
        &env,
        r#"
        A_Admin.SetHousingServiceResult(Enum.HousingResult.PermissionDenied)
        C_HousingNeighborhood.TryEvictPlayer(11)
        C_HousingNeighborhood.PromoteToManager("Creature-0-1")
        C_HousingNeighborhood.OnBulletinBoardClosed()
        C_HousingNeighborhood.TryEvictPlayer(2)
        C_HousingNeighborhood.DemoteToResident("Player-1-3")
        assert(not pcall(C_HousingNeighborhood.TryEvictPlayer))
        assert(not pcall(C_HousingNeighborhood.PromoteToManager))
    "#,
    );
    let sent = [
        HousingRequest::EvictPlayer(11),
        HousingRequest::PromoteToManager(String::new()),
    ];
    assert_eq!(requests(&env), sent);
    env.process_timers().expect("deliver the replies");
    run(
        &env,
        "assert(#Events == 0, 'a refused request changes no row')",
    );
}

fn layout_env() -> WowLuaEnv {
    let env = housing_env();
    run(
        &env,
        r#"
        Listen("HOUSING_LAYOUT_ROOM_REMOVED", "HOUSING_LAYOUT_ROOM_MOVED",
            "HOUSING_LAYOUT_ROOM_SELECTION_CHANGED", "HOUSING_LAYOUT_DRAG_TARGET_CHANGED")
        A_Admin.SetHousingLayout([[{"room":"Room-2","budget":{"maximum":20,"spent":12},"rooms":[
            {"roomGuid":"Room-1","recordId":11,"connectionCount":4},
            {"roomGuid":"Room-2","recordId":12,"connectionCount":2,"placementCost":5},
            {"roomGuid":"Room-3","recordId":13,"connectionCount":1}]}]])
    "#,
    );
    {
        let mut sim = env.state().borrow_mut();
        sim.housing.base_room = Some(11);
        sim.housing.base_room_floors = [(11, 0), (12, 0), (13, 1)].into();
    }
    set_mode(&env, LAYOUT_MODE);
    env
}

fn layout_requests(env: &WowLuaEnv) -> Vec<LayoutRequest> {
    std::mem::take(
        &mut env
            .state()
            .borrow_mut()
            .housing
            .editing_input
            .layout_requests,
    )
}

#[test]
fn a_room_leaves_the_layout_with_the_reply() {
    let env = layout_env();
    run(
        &env,
        r#"
        assert(C_HousingLayout.IsBaseRoom("Room-1") and not C_HousingLayout.IsBaseRoom("Room-2"))
        assert(not C_HousingLayout.IsBaseRoom("Room-9"))
        C_HousingLayout.RemoveRoom("Room-2")
        C_HousingLayout.RemoveRoom("Room-1")
        C_HousingLayout.RemoveRoom("Room-9")
        assert(#Events == 0 and C_HousingLayout.HasSelectedRoom())
        assert(C_HousingLayout.GetNumActiveRooms() == 3)
        assert(C_HousingLayout.GetSpentPlacementBudget() == 12)
    "#,
    );
    let sent = ["Room-2", "Room-1"].map(|room| LayoutRequest::RemoveRoom(room.into()));
    assert_eq!(layout_requests(&env), sent);
    env.process_timers().expect("deliver the replies");
    run(
        &env,
        r#"
        assert(#Events == 2, "the base room stays")
        assert(Events[1][1] == "HOUSING_LAYOUT_ROOM_SELECTION_CHANGED" and Events[1][2] == false)
        assert(Events[2][1] == "HOUSING_LAYOUT_ROOM_REMOVED" and #Events[2] == 1)
        assert(not C_HousingLayout.HasSelectedRoom())
        assert(C_HousingLayout.GetNumActiveRooms() == 2)
        assert(C_HousingLayout.GetSpentPlacementBudget() == 7)
        assert(C_HousingLayout.GetRoomPlacementBudget() == 20)
        assert(C_HousingLayout.IsBaseRoom("Room-1"))
    "#,
    );
}

#[test]
fn a_room_turns_only_with_two_connections() {
    let env = layout_env();
    run(
        &env,
        r#"
        C_HousingLayout.RotateRoom("Room-2", true)
        C_HousingLayout.RotateRoom("Room-3", true)
        assert(#Events == 0)
    "#,
    );
    let request = LayoutRequest::RotateRoom {
        room_guid: Some("Room-2".into()),
        left: true,
    };
    assert_eq!(layout_requests(&env), [request]);
    env.process_timers().expect("deliver the reply");
    run(
        &env,
        r#"assert(#Events == 1 and Events[1][1] == "HOUSING_LAYOUT_ROOM_MOVED")"#,
    );
    let turns: Vec<u8> = env
        .state()
        .borrow()
        .housing
        .layout
        .rooms
        .iter()
        .map(|room| room.quarter_turns)
        .collect();
    assert_eq!(turns, [0, 3, 0]);
}

#[test]
fn the_view_drag_is_local_and_starts_only_in_the_layout() {
    let env = layout_env();
    let dragged = || env.state().borrow().housing.editing_input.view_dragged;
    run(&env, "C_HousingLayout.StartDrag()");
    assert!(dragged());
    run(
        &env,
        "assert(not C_HousingLayout.IsDraggingRoom() and #Events == 0)",
    );
    set_mode(&env, BASIC_MODE);
    run(&env, "C_HousingLayout.StopDrag()");
    assert!(!dragged(), "the stop needs no layout");
    run(
        &env,
        r#"
        C_HousingLayout.StartDrag()
        C_HousingLayout.RemoveRoom("Room-2")
        C_HousingLayout.RotateRoom("Room-2", false)
        assert(#Events == 0)
    "#,
    );
    assert!(!dragged());
    assert_eq!(layout_requests(&env), []);
}

fn customize_env() -> WowLuaEnv {
    let env = housing_env();
    run(
        &env,
        r#"
        Listen("HOUSING_ROOM_COMPONENT_CUSTOMIZATION_CHANGED",
            "HOUSING_ROOM_COMPONENT_CUSTOMIZATION_CHANGE_FAILED")
        local component = '{"roomGUID":"Room-1","type":%d,"componentID":%d,"canBeCustomized":true,'
            .. '"currentThemeSet":1,"availableThemeSets":[1,2],"currentRoomComponentTextureRecID":5,'
            .. '"ceilingType":0,"doorType":1}'
        A_Admin.SetHousingSelectedRoomComponent(component:format(Enum.HousingRoomComponentType.Wall, 31))
        A_Admin.SetHousingHoveredRoomComponent(component:format(Enum.HousingRoomComponentType.Floor, 47))
        Selected = C_HousingCustomizeMode.GetSelectedRoomComponentInfo
        Hovered = C_HousingCustomizeMode.GetHoveredRoomComponentInfo
    "#,
    );
    set_mode(&env, CUSTOMIZE_MODE);
    env
}

#[test]
fn a_room_changes_its_components_with_the_reply() {
    let env = customize_env();
    run(
        &env,
        r#"
        C_HousingCustomizeMode.ApplyThemeToRoom(2)
        C_HousingCustomizeMode.ApplyWallpaperToAllWalls(6)
        C_HousingCustomizeMode.SetRoomComponentDoorType("Room-1", 31, Enum.HousingRoomComponentDoorType.Threshold)
        assert(#Events == 0 and Selected().currentThemeSet == 1)
    "#,
    );
    let room = || "Room-1".to_string();
    let sent = [
        HousingRequest::ThemeOfRoom {
            room: room(),
            theme: 2,
        },
        HousingRequest::WallpaperOfRoom {
            room: room(),
            texture: 6,
        },
        HousingRequest::DoorType {
            room: room(),
            component: 31,
            door_type: 2,
        },
    ];
    assert_eq!(requests(&env), sent);
    env.process_timers().expect("deliver the replies");
    run(
        &env,
        r#"
        assert(#Events == 4)
        for i, component in ipairs({ 31, 47, 31, 31 }) do
            assert(Events[i][1] == "HOUSING_ROOM_COMPONENT_CUSTOMIZATION_CHANGED")
            assert(Events[i][2] == "Room-1" and Events[i][3] == component)
        end
        local wall, floor = Selected(), Hovered()
        assert(wall.currentThemeSet == 2 and floor.currentThemeSet == 2)
        assert(wall.currentRoomComponentTextureRecID == 6)
        assert(floor.currentRoomComponentTextureRecID == 5, "a wallpaper changes only walls")
        assert(wall.doorType == Enum.HousingRoomComponentDoorType.Threshold and floor.doorType == 1)
    "#,
    );
}

#[test]
fn a_refused_room_change_reports_the_result() {
    let env = customize_env();
    run(
        &env,
        r#"
        A_Admin.SetHousingServiceResult(Enum.HousingResult.PermissionDenied)
        C_HousingCustomizeMode.ApplyThemeToRoom(2)
    "#,
    );
    env.process_timers().expect("deliver the reply");
    run(
        &env,
        r#"
        assert(#Events == 1 and Events[1][1] == "HOUSING_ROOM_COMPONENT_CUSTOMIZATION_CHANGE_FAILED")
        assert(Events[1][2] == "Room-1" and Events[1][3] == 31)
        assert(Events[1][4] == Enum.HousingResult.PermissionDenied)
        assert(Selected().currentThemeSet == 1)
    "#,
    );
}

#[test]
fn a_room_change_needs_the_customize_mode_and_a_target() {
    let env = customize_env();
    let change = r#"
        C_HousingCustomizeMode.ApplyThemeToRoom(2)
        C_HousingCustomizeMode.ApplyWallpaperToAllWalls(6)
        C_HousingCustomizeMode.SetRoomComponentDoorType("Room-1", 47, 2)
    "#;
    set_mode(&env, BASIC_MODE);
    run(&env, change);
    set_mode(&env, CUSTOMIZE_MODE);
    run(&env, "C_HousingCustomizeMode.ClearTargetRoomComponent()");
    run(&env, change);
    assert_eq!(requests(&env), []);
}

/// Clean-room answer 574.
#[test]
fn the_recent_choices_are_four_with_the_newest_last() {
    let env = customize_env();
    run(
        &env,
        r#"
        local mode = C_HousingCustomizeMode
        local function read(name) return table.concat(mode["GetRecentlyUsed" .. name](), ",") end
        assert(read("Dyes") == "" and read("ThemeSets") == "" and read("Wallpapers") == "")
        for _, theme in ipairs({ 1, 2, 3, 4, 2, 5 }) do mode.ApplyThemeToRoom(theme) end
        assert(read("ThemeSets") == "3,4,2,5", read("ThemeSets"))
        assert(read("Wallpapers") == "")

        A_Admin.SetHousingRoomWallpapers(Enum.HousingRoomComponentType.Wall,
            '[{"roomComponentTextureRecID":8,"name":"Oak"}]')
        mode.ApplyWallpaperToAllWalls(6)
        mode.ApplyWallpaperToSelectedRoomComponent(8)
        mode.ApplyThemeToSelectedRoomComponent(2)
        assert(read("Wallpapers") == "6,8" and read("ThemeSets") == "3,4,5,2")
    "#,
    );
}
