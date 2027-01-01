//! Housing on Mists, Era and Anniversary: the functions exist, but these clients have no houses.
//!
//! The names are of the API lists of the three clients, the results of their generated
//! documentation. INFERRED: without a house, a neighborhood or an editor each function gives the
//! empty value of its documented results, and a request to the housing service sends nothing.
//! VERIFIED on Retail (clean-room answer 575): the debug queries give nil.
//! Names with state of their own (catalog, bundles, house finder, owned houses) have other owners.
use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::methods::{create_string, create_table};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};

type Answers = &'static [(RustFn, &'static [&'static str])];

/// `Enum.HousingResult.ServiceNotAvailable`.
const SERVICE_NOT_AVAILABLE: f64 = 79.0;
/// `Enum.HousingExpertSubmodeRestriction.NotInExpertMode`.
const NOT_IN_EXPERT_MODE: f64 = 1.0;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    for &(namespace, answers) in NAMESPACES {
        register_answers(state, namespace, answers)?;
    }
    // VERIFIED (API lists): only Era and Anniversary have the first name, only Mists the second.
    let own: (RustFn, &'static [&'static str]) = if cfg!(feature = "client-mists") {
        (no, &["IsDraggingStairwell"])
    } else {
        (no, &["CanSetViewedFloor"])
    };
    register_answers(state, "C_HousingLayout", &[own])
}

fn register_answers(
    state: &mut LuaState,
    namespace: &'static str,
    answers: &[(RustFn, &'static [&'static str])],
) -> LuaResult<()> {
    let namespace = ensure_namespace(state, namespace)?;
    for &(answer, names) in answers {
        for &name in names {
            table_set_rust_fn_static(state, namespace, name, answer)?;
        }
    }
    Ok(())
}

fn nothing(_: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn answer<const COUNT: usize>(state: &mut LuaState, values: [Val; COUNT]) -> LuaResult<u32> {
    for value in values {
        state.push(value);
    }
    Ok(COUNT as u32)
}

fn nil(state: &mut LuaState) -> LuaResult<u32> {
    answer(state, [Val::Nil])
}

fn nil_twice(state: &mut LuaState) -> LuaResult<u32> {
    answer(state, [Val::Nil; 2])
}

fn no(state: &mut LuaState) -> LuaResult<u32> {
    answer(state, [Val::Bool(false)])
}

fn no_twice(state: &mut LuaState) -> LuaResult<u32> {
    answer(state, [Val::Bool(false); 2])
}

fn zero(state: &mut LuaState) -> LuaResult<u32> {
    answer(state, [Val::Num(0.0)])
}

fn zero_twice(state: &mut LuaState) -> LuaResult<u32> {
    answer(state, [Val::Num(0.0); 2])
}

fn unavailable(state: &mut LuaState) -> LuaResult<u32> {
    answer(state, [Val::Num(SERVICE_NOT_AVAILABLE)])
}

fn not_in_expert_mode(state: &mut LuaState) -> LuaResult<u32> {
    answer(state, [Val::Num(NOT_IN_EXPERT_MODE)])
}

fn empty_text(state: &mut LuaState) -> LuaResult<u32> {
    let text = create_string(state, "");
    answer(state, [text])
}

fn empty_list(state: &mut LuaState) -> LuaResult<u32> {
    let list = create_table(state);
    answer(state, [list])
}

const NAMESPACES: &[(&str, Answers)] = &[
    (
        "C_DyeColor",
        &[
            (
                empty_list,
                &[
                    "GetAllDyeColorCategories",
                    "GetAllDyeColors",
                    "GetDyeColorsInCategory",
                ],
            ),
            (
                nil,
                &[
                    "GetDyeColorCategoryInfo",
                    "GetDyeColorForItem",
                    "GetDyeColorForItemLocation",
                    "GetDyeColorInfo",
                ],
            ),
            (no, &["IsDyeColorOwned"]),
        ],
    ),
    (
        "C_HouseEditor",
        &[
            (
                no,
                &[
                    "IsHouseEditorActive",
                    "IsHouseEditorModeActive",
                    "IsHouseEditorStatusAvailable",
                ],
            ),
            (nothing, &["LeaveHouseEditor"]),
            (
                unavailable,
                &[
                    "ActivateHouseEditorMode",
                    "EnterHouseEditor",
                    "GetHouseEditorAvailability",
                    "GetHouseEditorModeAvailability",
                ],
            ),
            (zero, &["GetActiveHouseEditorMode"]),
        ],
    ),
    (
        "C_HouseExterior",
        &[
            (
                nil,
                &[
                    "GetCoreFixtureOptionsInfo",
                    "GetCurrentHouseExteriorSize",
                    "GetFixtureDebugInfoForGUID",
                    "GetHouseExteriorSizeOptions",
                    "GetHouseExteriorTypeOptions",
                    "GetHoveredFixtureDebugInfo",
                    "GetSelectedFixtureDebugInfo",
                    "GetSelectedFixturePointInfo",
                ],
            ),
            (nil_twice, &["GetCurrentHouseExteriorType"]),
            (
                no,
                &[
                    "HasHoveredFixture",
                    "HasSelectedFixturePoint",
                    "IsAnyDecorAttachedToCoreFixture",
                    "IsAnyDecorAttachedToDoor",
                    "IsAnyDecorAttachedToHouseExterior",
                    "IsAnyDecorAttachedToSelectedFixturePoint",
                    "IsExteriorDecorHidden",
                ],
            ),
            (
                nothing,
                &[
                    "CancelActiveExteriorEditing",
                    "RemoveFixtureFromSelectedPoint",
                    "SelectCoreFixtureOption",
                    "SelectFixtureOption",
                    "SetExteriorDecorHidden",
                    "SetHouseExteriorSize",
                    "SetHouseExteriorType",
                ],
            ),
        ],
    ),
    (
        "C_Housing",
        &[
            (nil, &["GetCurrentNeighborhoodGUID"]),
            (
                no,
                &[
                    "CanEditCharter",
                    "IsHousingMarketCartFullRemoveEnabled",
                    "IsHousingMarketEnabled",
                    "IsHousingMarketShopEnabled",
                    "IsInsideHouse",
                    "IsInsideHouseOrPlot",
                    "IsInsideOwnHouse",
                    "IsInsidePlot",
                    "IsOnNeighborhoodMap",
                    "SearchBNetFriendNeighborhoods",
                    "SearchBNetFriendNeighborhoodsByID",
                ],
            ),
            (
                nothing,
                &[
                    "AcceptNeighborhoodOwnership",
                    "CreateGuildNeighborhood",
                    "CreateNeighborhoodCharter",
                    "DeclineNeighborhoodOwnership",
                    "EditNeighborhoodCharter",
                    "GetHouseLevelRewardsForLevel",
                    "GetOthersOwnedHouses",
                    "HouseFinderDeclineNeighborhoodInvitation",
                    "LeaveHouse",
                    "OnCharterConfirmationAccepted",
                    "OnCharterConfirmationClosed",
                    "OnCreateCharterNeighborhoodClosed",
                    "OnCreateGuildNeighborhoodClosed",
                    "OnHouseFinderClickPlot",
                    "OnRequestSignatureClicked",
                    "OnSignCharterClicked",
                    "RelinquishHouse",
                    "RequestCurrentHouseInfo",
                    "RequestPlayerCharacterList",
                    "ReturnAfterVisitingHouse",
                    "SaveHouseSettings",
                    "SetTrackedHouseGuid",
                    "TeleportHome",
                    "TryRenameNeighborhood",
                    "ValidateCreateGuildNeighborhoodSize",
                    "ValidateNeighborhoodName",
                    "VisitHouse",
                ],
            ),
            (
                zero,
                &[
                    "CanTakeReportScreenshot",
                    "GetCurrentHouseRefundAmount",
                    "GetHousingAccessFlags",
                ],
            ),
        ],
    ),
    (
        "C_HousingBasicMode",
        &[
            (nil, &["GetHoveredDecorInfo", "GetSelectedDecorInfo"]),
            (
                no,
                &[
                    "IsDecorSelected",
                    "IsFreePlaceEnabled",
                    "IsGridSnapEnabled",
                    "IsGridVisible",
                    "IsHouseExteriorHovered",
                    "IsHouseExteriorSelected",
                    "IsHoveringDecor",
                ],
            ),
            (
                nothing,
                &[
                    "CommitDecorMovement",
                    "CommitHouseExteriorPosition",
                    "FinishPlacingNewDecor",
                    "RemoveSelectedDecor",
                    "RotateDecor",
                    "RotateHouseExterior",
                    "SetFreePlaceEnabled",
                    "SetGridSnapEnabled",
                    "SetGridVisible",
                    "StartPlacingPreviewDecor",
                ],
            ),
        ],
    ),
    (
        "C_HousingCatalog",
        &[
            (
                empty_list,
                &["GetAllFilterTagGroups", "GetFeaturedSmallProducts"],
            ),
            (
                nil,
                &[
                    "GetCatalogEntryDebugInfoForID",
                    "GetCatalogEntryRefundTimeStampByRecordID",
                    "GetMarketInfoForDecor",
                ],
            ),
            (no, &["HasFeaturedEntries", "PromotePreviewDecor"]),
            (
                nothing,
                &[
                    "DeletePreviewCartDecor",
                    "GetCatalogCategoryAndSubcategoryNames",
                    "RequestHousingMarketInfoRefresh",
                    "RequestHousingMarketRefundInfo",
                ],
            ),
            (zero, &["GetCartSizeLimit", "GetDecorMaxOwnedCount"]),
            (zero_twice, &["GetDecorTotalOwnedCount"]),
        ],
    ),
    (
        "C_HousingCleanupMode",
        &[
            (nil, &["GetHoveredDecorInfo"]),
            (no, &["IsHoveringDecor"]),
            (nothing, &["RemoveSelectedDecor"]),
        ],
    ),
    (
        "C_HousingCustomizeMode",
        &[
            (
                empty_list,
                &[
                    "GetPreviewDyesOnSelectedDecor",
                    "GetRecentlyUsedDyes",
                    "GetRecentlyUsedThemeSets",
                    "GetRecentlyUsedWallpapers",
                    "GetWallpapersForRoomComponentType",
                ],
            ),
            (
                nil,
                &[
                    "GetHoveredDecorInfo",
                    "GetHoveredRoomComponentInfo",
                    "GetSelectedDecorInfo",
                    "GetSelectedRoomComponentInfo",
                    "GetThemeSetInfo",
                ],
            ),
            (
                no,
                &[
                    "CommitDyesForSelectedDecor",
                    "IsDecorSelected",
                    "IsHouseExteriorDoorHovered",
                    "IsHoveringDecor",
                    "IsHoveringRoomComponent",
                    "IsRoomComponentSelected",
                    "RoomComponentSupportsVariant",
                    "RoomConnectionSupportsDoorType",
                ],
            ),
            (
                nothing,
                &[
                    "ApplyDyeToSelectedDecor",
                    "ApplyThemeToRoom",
                    "ApplyThemeToSelectedRoomComponent",
                    "ApplyWallpaperToAllWalls",
                    "ApplyWallpaperToSelectedRoomComponent",
                    "CancelActiveEditing",
                    "ClearDyesForSelectedDecor",
                    "ClearTargetRoomComponent",
                    "SetRoomComponentCeilingType",
                    "SetRoomComponentDoorType",
                ],
            ),
            (
                zero,
                &[
                    "GetNumDyesToRemoveOnSelectedDecor",
                    "GetNumDyesToSpendOnSelectedDecor",
                ],
            ),
        ],
    ),
    (
        "C_HousingDecor",
        &[
            (empty_list, &["GetAllPlacedDecor"]),
            (
                nil,
                &[
                    "GetDecorDebugInfoForGUID",
                    "GetDecorIcon",
                    "GetDecorInstanceInfoForGUID",
                    "GetHoveredDecorDebugInfo",
                    "GetHoveredDecorInfo",
                    "GetSelectedDecorDebugInfo",
                    "GetSelectedDecorInfo",
                ],
            ),
            (
                no,
                &[
                    "HasMaxPlacementBudget",
                    "IsDecorSelected",
                    "IsGridVisible",
                    "IsHouseExteriorDoorHovered",
                    "IsHouseExteriorHovered",
                    "IsHoveringDecor",
                    "IsModeDisabledForPreviewState",
                    "IsPreviewState",
                ],
            ),
            (
                nothing,
                &[
                    "CancelActiveEditing",
                    "CommitDecorMovement",
                    "EnterPreviewState",
                    "ExitPreviewState",
                    "RemovePlacedDecorEntry",
                    "RemoveSelectedDecor",
                    "SetGridVisible",
                    "SetPlacedDecorEntryHovered",
                    "SetPlacedDecorEntrySelected",
                ],
            ),
            (
                zero,
                &[
                    "GetMaxPlacementBudget",
                    "GetNumDecorPlaced",
                    "GetNumPreviewDecor",
                    "GetSpentPlacementBudget",
                ],
            ),
        ],
    ),
    (
        "C_HousingExpertMode",
        &[
            (
                nil,
                &[
                    "GetHoveredDecorInfo",
                    "GetPrecisionSubmode",
                    "GetSelectedDecorInfo",
                ],
            ),
            (
                no,
                &[
                    "IsDecorSelected",
                    "IsGridVisible",
                    "IsHouseExteriorHovered",
                    "IsHouseExteriorSelected",
                    "IsHoveringDecor",
                ],
            ),
            (not_in_expert_mode, &["GetPrecisionSubmodeRestriction"]),
            (
                nothing,
                &[
                    "CancelActiveEditing",
                    "CommitDecorMovement",
                    "CommitHouseExteriorPosition",
                    "RemoveSelectedDecor",
                    "ResetPrecisionChanges",
                    "SelectNextRotationAxis",
                    "SetGridVisible",
                    "SetPrecisionIncrementingActive",
                    "SetPrecisionSubmode",
                ],
            ),
        ],
    ),
    (
        "C_HousingInspectMode",
        &[
            (empty_text, &["GetHoveredDecorGUID"]),
            (no, &["IsHoveringDecor", "IsInInspectMode"]),
            (nothing, &["EnterInspectMode", "ExitInspectMode"]),
        ],
    ),
    (
        "C_HousingLayout",
        &[
            (nil, &["GetSelectedFloorplan"]),
            (
                no,
                &[
                    "AnyRoomsOnFloor",
                    "HasAnySelections",
                    "HasRoomPlacementBudget",
                    "HasSelectedDoor",
                    "HasSelectedFloorplan",
                    "HasSelectedRoom",
                    "HasStairs",
                    "HasValidConnection",
                    "IsBaseRoom",
                    "ZoomLayoutCamera",
                ],
            ),
            (no_twice, &["IsDraggingRoom"]),
            (
                nothing,
                &[
                    "CancelActiveLayoutEditing",
                    "ConfirmStairChoice",
                    "DeselectFloorplan",
                    "DeselectRoomOrDoor",
                    "GetSelectedDoor",
                    "GetSelectedRoom",
                    "MoveDraggedRoom",
                    "MoveLayoutCamera",
                    "RemoveRoom",
                    "RotateFocusedRoom",
                    "RotateRoom",
                    "SelectFloorplan",
                    "SetViewedFloor",
                    "StartDrag",
                    "StopDrag",
                    "StopDraggingRoom",
                ],
            ),
            (
                zero,
                &[
                    "GetNumActiveRooms",
                    "GetNumFloors",
                    "GetRoomPlacementBudget",
                    "GetSelectedStairwellRoomCount",
                    "GetSpentPlacementBudget",
                    "GetViewedFloor",
                ],
            ),
        ],
    ),
    (
        "C_HousingNeighborhood",
        &[
            (empty_list, &["GetNeighborhoodMapData"]),
            (
                empty_text,
                &[
                    "GetCurrentNeighborhoodTextureSuffix",
                    "GetNeighborhoodName",
                    "GetNeighborhoodPlotName",
                    "GetPreviousHouseIdentifier",
                ],
            ),
            (
                nil,
                &["GetCornerstoneHouseInfo", "GetCornerstoneNeighborhoodInfo"],
            ),
            (
                no,
                &[
                    "CanReturnAfterVisitingHouse",
                    "IsNeighborhoodManager",
                    "IsNeighborhoodOwner",
                    "IsPlayerInOtherPlayersPlot",
                    "IsPlotAvailableForPurchase",
                    "IsPlotOwnedByPlayer",
                ],
            ),
            (
                nothing,
                &[
                    "CancelInviteToNeighborhood",
                    "DemoteToResident",
                    "InvitePlayerToNeighborhood",
                    "OnBulletinBoardClosed",
                    "OnCornerstoneClosed",
                    "PromoteToManager",
                    "RequestNeighborhoodInfo",
                    "RequestNeighborhoodRoster",
                    "RequestPendingNeighborhoodInvites",
                    "TransferNeighborhoodOwnership",
                    "TryEvictPlayer",
                    "TryMoveHouse",
                    "TryPurchasePlot",
                ],
            ),
            (
                zero,
                &[
                    "GetCornerstonePurchaseMode",
                    "GetDiscountedMovePrice",
                    "GetMoveCooldownTime",
                    "HasPermissionToPurchase",
                ],
            ),
        ],
    ),
];
