use crate::lua_api::WowLuaEnv;

#[test]
fn layout_queries_follow_selection_and_connections() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        local L = C_HousingLayout
        A_Admin.SetHousingLayout([=[{"door":{"componentId":4,"roomGuid":"Room-A"},"floorplan":71,"accessibleDrag":true,"budget":{"maximum":12,"spent":11},"connections":[["Room-A",4,71],["Room-B",9,72]]}]=])
        local component, room = L.GetSelectedDoor()
        assert(component == 4 and room == "Room-A")
        assert(L.HasSelectedDoor() and L.HasSelectedFloorplan() and not L.HasSelectedRoom())
        assert(L.GetSelectedFloorplan() == 71 and L.HasAnySelections())
        local dragging, accessible = L.IsDraggingRoom()
        assert(dragging and accessible)
        assert(L.HasRoomPlacementBudget() and L.GetRoomPlacementBudget() == 12 and L.GetSpentPlacementBudget() == 11)
        assert(L.HasValidConnection("Room-A",4,71) and L.HasValidConnection("Room-B",9,72))
        assert(not L.HasValidConnection("Room-A",4,72) and not L.HasValidConnection("Room-B",4,72))
        A_Admin.SetHousingLayout([=[{"room":"Room-B","accessibleDrag":false}]=])
        assert(L.HasSelectedRoom() and not L.HasSelectedDoor() and not L.HasSelectedFloorplan())
        assert(select('#', L.GetSelectedDoor()) == 0 and L.GetSelectedFloorplan() == nil)
        dragging, accessible = L.IsDraggingRoom(); assert(dragging and not accessible)
        assert(L.HasAnySelections() and not L.HasRoomPlacementBudget())
        assert(not L.HasValidConnection("Room-A",4,71))
    "#).unwrap();
    assert_layout_transitions(&env);
}

fn assert_layout_transitions(env: &WowLuaEnv) {
    env.exec(r#"
        local L = C_HousingLayout
        L.StopDraggingRoom(); assert(not L.IsDraggingRoom() and L.HasSelectedRoom())
        L.SelectFloorplan(92); assert(L.GetSelectedFloorplan() == 92 and L.HasSelectedFloorplan())
        L.DeselectFloorplan(); assert(not L.HasSelectedFloorplan() and L.HasSelectedRoom())
        L.CancelActiveLayoutEditing(); assert(not L.HasAnySelections())
        A_Admin.SetHousingLayout([=[{"budget":{"spent":12}}]=])
        assert(L.HasRoomPlacementBudget() and L.GetRoomPlacementBudget() == nil and L.GetSpentPlacementBudget() == 12)
        A_Admin.SetHousingLayout([=[{}]=])
        local dragging, accessible = L.IsDraggingRoom(); assert(not dragging and not accessible)
        assert(not L.HasAnySelections() and not L.HasSelectedRoom())
    "#).unwrap();
}

#[test]
fn expert_submode_queries_follow_supplied_restrictions() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local E = C_HousingExpertMode
        local S, R = Enum.HousingPrecisionSubmode, Enum.HousingExpertSubmodeRestriction
        A_Admin.SetHousingPrecision([=[{"active":0,"restrictions":{"2":3}}]=])
        assert(E.GetPrecisionSubmode() == S.Translate)
        assert(E.GetPrecisionSubmodeRestriction(S.Translate) == R.None)
        assert(E.GetPrecisionSubmodeRestriction(S.Scale) == R.NoWMOScale)
        E.SetPrecisionSubmode(S.Scale); assert(E.GetPrecisionSubmode() == S.Translate)
        E.SetPrecisionSubmode(S.Rotate); assert(E.GetPrecisionSubmode() == S.Rotate)
        A_Admin.SetHousingPrecision([=[{"active":2,"restrictions":{"0":1,"1":2}}]=])
        assert(E.GetPrecisionSubmode() == S.Scale)
        assert(E.GetPrecisionSubmodeRestriction(S.Translate) == R.NotInExpertMode)
        assert(E.GetPrecisionSubmodeRestriction(S.Rotate) == R.NoHouseExteriorScale)
        assert(E.GetPrecisionSubmodeRestriction(S.Scale) == R.None)
        A_Admin.SetHousingPrecision([=[{}]=])
        assert(E.GetPrecisionSubmode() == nil)
    "#,
        )
        .unwrap();
}
