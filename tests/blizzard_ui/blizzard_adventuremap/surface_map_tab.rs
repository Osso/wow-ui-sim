//! Surface of the adventure map tab of the mission frame.

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;

const ROOT: &str = "Blizzard_AdventureMap";

const FRAME_EVENT: &str = "ADVENTURE_MAP_UPDATE_INSETS";

const DATA_PROVIDER_EVENTS: &[&str] = &[
    "ADVENTURE_MAP_UPDATE_POIS",
    "ADVENTURE_MAP_QUEST_UPDATE",
    "QUEST_ACCEPTED",
];

const QUEST_DATA_PROVIDER_MIXINS: &[&str] = &[
    "AdventureMap_QuestChoiceDataProviderMixin",
    "AdventureMap_QuestOfferDataProviderMixin",
];

#[test]
fn adventure_map_frame_and_quest_data_providers_register_events() {
    with_blizzard_addon_startup_shape(&[ROOT, "Blizzard_GarrisonUI"], &[], |env, _loaded| {
        let frame_event_registered: bool = env
            .eval(&format!(
                "return OrderHallMissionFrame.MapTab:IsEventRegistered({FRAME_EVENT:?})"
            ))
            .expect("OrderHallMissionFrame.MapTab:IsEventRegistered probe must run cleanly");

        assert!(
            frame_event_registered,
            "`AdventureMapMixin:OnLoad` must register `{FRAME_EVENT}` on OrderHallMissionFrame.MapTab"
        );

        for provider_name in QUEST_DATA_PROVIDER_MIXINS {
            assert_data_provider_events(env, provider_name);
        }
    });
}

fn assert_data_provider_events(env: &wow_ui_sim::lua_api::WowLuaEnv, provider_name: &str) {
    for event in DATA_PROVIDER_EVENTS {
        let registered: bool = env
            .eval(&format!(
                r#"
                local expectedOnAdded = _G[{provider_name:?}].OnAdded
                for provider in pairs(OrderHallMissionFrame.MapTab.dataProviders) do
                    if provider.OnAdded == expectedOnAdded then
                        return provider.registeredEvents and provider.registeredEvents[{event:?}] == true
                    end
                end
                return false
                "#
            ))
            .expect("AdventureMap data-provider event probe must run cleanly");

        assert!(
            registered,
            "`{provider_name}:OnAdded` must register `{event}` when added to OrderHallMissionFrame.MapTab"
        );
    }
}

type AdventureMapFrameSurface = (String, String, String, String);

#[test]
fn adventure_map_frame_loads_as_map_canvas_panel() {
    with_blizzard_addon_startup_shape(&[ROOT, "Blizzard_GarrisonUI"], &[], |env, _loaded| {
        let surface: AdventureMapFrameSurface = env
            .eval(
                r#"
                local map = OrderHallMissionFrame.MapTab
                return type(map),
                       map:GetParent():GetName(),
                       type(map.dataProviders),
                       type(map.pinFrameLevelsManager.definitions)
                "#,
            )
            .expect("OrderHallMissionFrame.MapTab surface probe must run cleanly");

        assert_adventure_map_frame_surface(surface);
    });
}

fn assert_adventure_map_frame_surface(surface: AdventureMapFrameSurface) {
    let (frame_type, parent_name, data_providers_type, pin_frame_level_definitions_type) = surface;

    assert_eq!(
        frame_type, "table",
        "`OrderHallMissionFrame.MapTab` must exist"
    );
    assert_eq!(
        parent_name, "OrderHallMissionFrame",
        "the adventure map is a tab of the mission frame"
    );
    assert_eq!(
        data_providers_type, "table",
        "`OrderHallMissionFrame.MapTab` must expose MapCanvas `dataProviders` state"
    );
    assert_eq!(
        pin_frame_level_definitions_type, "table",
        "`MapCanvasPinFrameLevelsManagerMixin:Initialize` must seed frame-level definitions"
    );
}
