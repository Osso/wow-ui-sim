//! `AdventureMapMixin:RefreshInsets` area-table filtering behavior.

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;
use wow_ui_sim::lua_api::AdventureMapInset;

const ROOT: &str = "Blizzard_AdventureMap";

// Wrath has no AdventureMap vendor widget/handler input; mixed and modeled probes remain enabled.
post_wrath_ui_fixture! {
#[cfg(not(classic_client_api))]
#[test]
fn adventure_map_refresh_insets_filters_by_area_table_id() {
    with_blizzard_addon_startup_shape(&[ROOT, "Blizzard_GarrisonUI"], &[], |env, _loaded| {
        env.state().borrow_mut().adventure_map.insets = Some(vec![
            test_inset(1, 1001),
            test_inset(2, 1002),
            test_inset(3, 1003),
        ]);

        let surface: RefreshInsetFilterSurface = env
            .eval(
                r#"
                local originalMapCanvasRefreshInsets = MapCanvasMixin.RefreshInsets
                local originalGetMapInsetInfo = C_AdventureMap.GetMapInsetInfo
                local originalAddInset = OrderHallMissionFrame.MapTab.AddInset

                local getInfoCount = 0
                local addedIndexes = {}
                local addedMapIDs = {}

                MapCanvasMixin.RefreshInsets = function() end
                C_AdventureMap.GetMapInsetInfo = function(...)
                    getInfoCount = getInfoCount + 1
                    return originalGetMapInsetInfo(...)
                end
                OrderHallMissionFrame.MapTab.AddInset = function(self, insetIndex, mapID)
                    table.insert(addedIndexes, insetIndex)
                    table.insert(addedMapIDs, mapID)
                end

                OrderHallMissionFrame.MapTab:ClearAreaTableIDAvailableForInsets()
                OrderHallMissionFrame.MapTab:SetAreaTableIDAvailableForInsets(1001)
                OrderHallMissionFrame.MapTab:SetAreaTableIDAvailableForInsets(1003)
                AdventureMapMixin.RefreshInsets(OrderHallMissionFrame.MapTab)

                MapCanvasMixin.RefreshInsets = originalMapCanvasRefreshInsets
                C_AdventureMap.GetMapInsetInfo = originalGetMapInsetInfo
                OrderHallMissionFrame.MapTab.AddInset = originalAddInset

                return getInfoCount,
                       table.concat(addedIndexes, ","),
                       table.concat(addedMapIDs, ",")
                "#,
            )
            .expect("AdventureMap RefreshInsets area-filter probe must run cleanly");

        assert_refresh_inset_filter_surface(surface);
    });
}
}

type RefreshInsetFilterSurface = (i64, String, String);

fn test_inset(index: i64, area_table_id: i64) -> AdventureMapInset {
    AdventureMapInset {
        map_id: 7000 + index,
        title: format!("Inset {index}"),
        description: format!("Description {index}"),
        collapsed_icon: format!("AdventureMapIcon-{index}"),
        area_table_id,
        num_detail_tiles: 0,
        normalized_x: 0.1 * index as f64,
        normalized_y: 0.2 * index as f64,
        detail_tiles: Vec::new(),
        position_missing: false,
        unnamed_result: 0,
    }
}

#[cfg(not(classic_client_api))]
fn assert_refresh_inset_filter_surface(surface: RefreshInsetFilterSurface) {
    let (get_info_count, added_indexes, added_map_ids) = surface;

    assert_eq!(
        get_info_count, 3,
        "`RefreshInsets` must inspect every seeded inset before applying the area-table filter"
    );
    assert_eq!(
        added_indexes, "1,3",
        "`RefreshInsets` must add only insets whose areaTableID was marked available"
    );
    assert_eq!(
        added_map_ids, "7001,7003",
        "`RefreshInsets` must pass through the matching inset map ids"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn adventure_map_original_tile_builder_uses_fixed_twelve_tiles() {
    with_blizzard_addon_startup_shape(&[ROOT, "Blizzard_GarrisonUI"], &[], |env, _loaded| {
        let mut first = test_inset(1, 1001);
        first.unnamed_result = -71;
        first.detail_tiles = vec![11, 22, 0, 4_294_967_295];
        let mut second = test_inset(2, 1002);
        second.unnamed_result = 45;
        second.position_missing = true;
        second.detail_tiles = vec![33, 44, 55];
        env.state().borrow_mut().adventure_map.insets = Some(vec![first, second]);
        env.exec(INSET_FIXED_TILES).unwrap();
    });
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const INSET_FIXED_TILES: &str = r#"
    for index, expected in ipairs({-71,45}) do
        local mapID, title, desc, icon, area, tiles, x, y = C_AdventureMap.GetMapInsetInfo(index)
        local inset = OrderHallMissionFrame.MapTab:GetMapInsetPool():Acquire()
        inset:BuildDetailTiles(index, tiles)
        assert(inset.detailTilePool:GetNumActive()==12, 'fixed twelve detail tiles')
        local found = {}
        for tile in inset.detailTilePool:EnumerateActive() do
            local _, _, _, x, y = tile:GetPoint(1)
            assert(tile:GetWidth()==192 and tile:GetHeight()==192)
            found[1 + x/192 - y/192*4] = tile:GetTexture()
        end
        assert(found[1]==(index==1 and 11 or 33) and found[2]==(index==1 and 22 or 44))
        if index==2 then assert(found[3]==55)
        else
            assert(select('#',C_AdventureMap.GetMapInsetDetailTileInfo(1,3))==1)
            assert(C_AdventureMap.GetMapInsetDetailTileInfo(1,3)==0)
            assert(C_AdventureMap.GetMapInsetDetailTileInfo(1,4)==-1)
        end
        assert(select('#',C_AdventureMap.GetMapInsetDetailTileInfo(index,12))==0)
        assert(select('#',C_AdventureMap.GetMapInsetInfo(index))==9)
        assert(select(9,C_AdventureMap.GetMapInsetInfo(index))==expected)
        if index==1 then assert(mapID==7001 and x==0.1 and y==0.2)
        else assert(mapID==0 and x==nil and y==nil) end
    end
"#;
