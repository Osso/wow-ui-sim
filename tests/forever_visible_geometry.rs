#![cfg(all(
    any(feature = "client-wowforever", feature = "client-retail"),
    feature = "gui"
))]

use image::RgbaImage;
use sim_gui::iced_app::{RegistryQuadBatchParams, build_quad_batch_for_registry};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::{GlyphAtlas, WowFontSystem, headless::render_to_image};
use wow_ui_sim::texture::TextureManager;

const WIDTH: u32 = 1600;
const HEIGHT: u32 = 1200;
type ScreenRect = (f32, f32, f32, f32);

fn render_panel(env: &WowLuaEnv, root: &str) -> RgbaImage {
    let mut fonts = WowFontSystem::new();
    let mut glyphs = GlyphAtlas::new();
    let mut sim = env.state().borrow_mut();
    sim.ensure_layout_rects();
    let buckets = sim.get_strata_buckets().unwrap().clone();
    let batch = build_quad_batch_for_registry(
        RegistryQuadBatchParams::new(&sim.widgets, (WIDTH as f32, HEIGHT as f32), &buckets)
            .root_name(Some(root))
            .text_ctx(Some((&mut fonts, &mut glyphs))),
    );
    let (pixels, size, _) = glyphs.texture_data();
    render_to_image(
        &batch,
        &mut TextureManager::new(),
        WIDTH,
        HEIGHT,
        Some((pixels, size)),
    )
    .expect("headless render")
}

fn panel_env() -> WowLuaEnv {
    load_panel_env(WowLuaEnv::new().unwrap())
}

#[cfg(feature = "client-wowforever")]
fn shipped_panel_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().populate_shipped_scenario();
    load_panel_env(env)
}

fn load_panel_env(env: WowLuaEnv) -> WowLuaEnv {
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.set_screen_size(WIDTH as f32, HEIGHT as f32);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env
}

fn changed_pixels(before: &RgbaImage, after: &RgbaImage, rect: ScreenRect) -> usize {
    let (left, bottom, width, height) = rect;
    let x = left as u32;
    let y = (HEIGHT as f32 - bottom - height) as u32;
    assert!(x + width as u32 <= WIDTH && y + height as u32 <= HEIGHT);
    (y..y + height as u32)
        .flat_map(|y| (x..x + width as u32).map(move |x| (x, y)))
        .filter(|&(x, y)| before.get_pixel(x, y) != after.get_pixel(x, y))
        .count()
}

#[cfg(feature = "client-wowforever")]
#[test]
fn spellbook_page_text_fits_after_paging_control_font_change() {
    let env = panel_env();
    env.set_font_system(std::rc::Rc::new(std::cell::RefCell::new(
        WowFontSystem::new(),
    )));
    env.exec("PlayerSpellsUtil.ToggleSpellBookFrame()").unwrap();
    for tab in [1, 2] {
        env.exec(&format!(r#"
            local book = PlayerSpellsFrame.SpellBookFrame
            book.CategoryTabSystem:GetTabButton({tab}):Click()
            local page = book.PagedSpellsFrame.PagingControls.PageText
            assert(page:IsVisible() and page:GetText():find('Page 1/'))
            local _, _, width = page:GetRect()
            assert(width + 0.5 >= page:GetStringWidth(), ('clipped page: %s width %.2f vs text %.2f'):format(page:GetText(), width, page:GetStringWidth()))
        "#)).unwrap();
    }
}

#[cfg(feature = "client-wowforever")]
#[test]
fn guild_roster_rows_project_self_level_class_and_rank() {
    let env = shipped_panel_env();
    env.exec("ToggleGuildFrame(); CommunitiesFrame.RosterTab:Click()")
        .unwrap();
    for (level, class, rank) in [(20, 2, "Captain"), (39, 8, "Commander")] {
        env.exec(&format!(
            r#"
            A_Admin.SetPlayerLevel({level}); A_Admin.SetPlayerClass({class})
            A_Admin.SetGuildRanks({{{{name='Guild Leader', flags={{}}}},{{name='{rank}', flags={{}}}}}})
            local list = CommunitiesFrame.MemberList
            list:UpdateMemberList(); list:RefreshListDisplay()
            local found = false
            list.ScrollBox:ForEachFrame(function(row)
                if row:GetMemberInfo().name == UnitName('player') then
                    found = true
                    assert(row.Level:GetText() == '{level}', 'missing roster level')
                    assert(row.Class:IsShown(), 'missing class icon')
                    assert(row.Rank:GetText() == '{rank}', 'missing rank')
                    assert(row.NameFrame:GetLeft() > row.Class:GetRight())
                end
            end)
            assert(found, 'self row not present')
        "#
        ))
        .unwrap();
    }
}

#[cfg(feature = "client-wowforever")]
#[test]
fn world_map_coords_use_player_world_location() {
    let env = panel_env();
    env.exec(
        r#"
        SetCVar('worldMapShowPlayerCoords', '1')
        SetCVar('coordsByTenths', '0')
        ShowUIPanel(WorldMapFrame)
        for _, f in ipairs({WorldMapFrame:GetChildren()}) do
            if f.PlayerCoords then CoordPanel = f end
        end
        assert(CoordPanel, 'original coordinate panel')
    "#,
    )
    .unwrap();
    for (position, parent, local) in [
        ((0.5, 0.5), (42, 77), (50, 50)),
        ((0.25, 0.75), (39, 79), (25, 75)),
    ] {
        env.state().borrow_mut().player_world_position =
            wow_ui_sim::c_api::c_map::PlayerWorldPosition::from_map_position(1436, position)
                .unwrap();
        env.exec(&format!(r#"
            WorldMapFrame:SetMapID(1415); CoordPanel:OnUpdate(0)
            assert(CoordPanel.PlayerCoords.Label:GetText() == WORLD_MAP_PLAYER_COORDS_INTEGER:format({}, {}))
            WorldMapFrame:SetMapID(1429); CoordPanel:OnUpdate(0)
            assert(C_Map.GetPlayerMapPosition(1429, 'player') == nil)
            assert(CoordPanel.PlayerCoords.Label:GetText() == WORLD_MAP_PLAYER_COORDS_MAP_NAME_INTEGER:format({}, {}, 'Westfall'))
        "#, parent.0, parent.1, local.0, local.1)).unwrap();
    }
}

#[cfg(feature = "client-wowforever")]
#[test]
fn character_caption_omits_unselectable_specialization() {
    let env = panel_env();
    env.exec(r#"
        ToggleCharacter('PaperDollFrame')
        local name, class = UnitClass('player')
        local level = UnitLevel('player')
        local color = RAID_CLASS_COLORS[class].colorStr
        PaperDollFrame_SetLevel()
        assert(CharacterLevelText:GetText() == PLAYER_LEVEL_NO_SPEC:format(level, color, name), CharacterLevelText:GetText())
        A_Admin.SetSpecSelectionEnabled(true)
        PaperDollFrame_SetLevel()
        local _, spec = C_SpecializationInfo.GetSpecializationInfo(C_SpecializationInfo.GetSpecialization())
        assert(CharacterLevelText:GetText() == PLAYER_LEVEL:format(level, color, spec, name))
    "#).unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn paper_doll_renders_empty_slot_border_and_equipped_icon() {
    let env = panel_env();
    env.exec("A_Admin.UnequipItem(1); ToggleCharacter('PaperDollFrame')")
        .unwrap();
    let rect: ScreenRect = env
        .eval("return CharacterHeadSlot:GetScaledRect()")
        .unwrap();
    let empty = render_panel(&env, "CharacterFrame");
    env.exec("CharacterHeadSlot:Hide()").unwrap();
    let hidden = render_panel(&env, "CharacterFrame");
    assert!(
        changed_pixels(&empty, &hidden, rect) > 100,
        "empty slot background is not drawn"
    );
    env.exec(
        r#"
        CharacterHeadSlot:Show()
        A_Admin.EquipItem(1, 12640)
        A_Admin.FireEvent('PLAYER_EQUIPMENT_CHANGED', 1, true)
        assert(CharacterHeadSlotIconTexture:IsVisible())
        assert(GetInventoryItemID('player', 1) == 12640)
    "#,
    )
    .unwrap();
    let equipped = render_panel(&env, "CharacterFrame");
    assert!(
        changed_pixels(&empty, &equipped, rect) > 100,
        "equipped icon pixels did not change"
    );
}

#[cfg(feature = "client-wowforever")]
fn bag_slot_rects(env: &WowLuaEnv) -> Vec<ScreenRect> {
    let mut rects = Vec::new();
    for bag in 1..=4 {
        for slot in 1..=16 {
            let rect = env
                .eval(&format!(
                    r#"
                assert(C_Container.GetContainerNumSlots({bag}) == 16)
                local item = ContainerFrameUtil_GetItemButtonAndContainer({bag}, {slot})
                assert(item and item:IsVisible(), 'bag {bag} slot {slot}')
                if {slot} == 1 or {slot} == 16 then
                    assert(not item:HasItem())
                end
                return item:GetScaledRect()
            "#
                ))
                .unwrap();
            if slot == 1 || slot == 16 {
                rects.push(rect);
            }
        }
    }
    rects
}

#[cfg(feature = "client-wowforever")]
fn populate_bag_slots(env: &WowLuaEnv) {
    env.exec(
        r#"
        for bag=1,4 do
            A_Admin.AddBagItem(bag, 1, 6948, 1)
            A_Admin.AddBagItem(bag, 16, 117, 1)
            A_Admin.FireEvent('BAG_UPDATE', bag)
        end
        A_Admin.FireEvent('BAG_UPDATE_DELAYED')
    "#,
    )
    .unwrap();
    // The original BagUpdaterFrame applies dirty bag updates on OnUpdate.
    env.fire_on_update(1.0 / 60.0).unwrap();
    env.exec(
        r#"
        for bag=1,4 do
            for _,slot in ipairs({1,16}) do
                local expectedID = slot == 1 and 6948 or 117
                local expectedIcon = slot == 1 and 134414 or 133972
                local info = C_Container.GetContainerItemInfo(bag, slot)
                local item = ContainerFrameUtil_GetItemButtonAndContainer(bag, slot)
                assert(info.itemID == expectedID and info.iconFileID == expectedIcon)
                assert(item:HasItem() and item.icon:GetTexture() == expectedIcon)
                assert(item.icon:IsVisible())
            end
        end
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn equipped_bag_grids_draw_first_and_last_slots_in_every_bag() {
    let env = panel_env();
    env.exec("SetCVar('combinedBags','0'); ToggleAllBags()")
        .unwrap();
    let rects = bag_slot_rects(&env);
    let empty = render_panel(&env, "ContainerFrameContainer");
    populate_bag_slots(&env);
    let filled = render_panel(&env, "ContainerFrameContainer");
    for rect in rects {
        assert!(
            changed_pixels(&empty, &filled, rect) > 100,
            "bag slot pixels did not change: {rect:?}"
        );
    }
}

fn assert_text_pixels(env: &WowLuaEnv, expression: &str) {
    let rect: ScreenRect = env
        .eval(&format!("return {expression}:GetScaledRect()"))
        .unwrap();
    let before = render_panel(env, "WorldMapFrame");
    env.exec(&format!("{expression}:SetAlpha(0)")).unwrap();
    let after = render_panel(env, "WorldMapFrame");
    env.exec(&format!("{expression}:SetAlpha(1)")).unwrap();
    assert!(
        changed_pixels(&before, &after, rect) > 20,
        "{expression} has no visible glyph pixels"
    );
}

const OPEN_QUEST_LOG: &str = r#"
    ToggleQuestLog()
    TestQuestIDs = {}
    for i = 1, C_QuestLog.GetNumQuestLogEntries() do
        local q = C_QuestLog.GetInfo(i)
        if q and not q.isHeader and q.questID then table.insert(TestQuestIDs, q.questID) end
    end
    assert(#TestQuestIDs >= 2)
"#;

#[test]
fn original_quest_list_text_renders() {
    let env = panel_env();
    env.exec(OPEN_QUEST_LOG).unwrap();
    env.exec(
        r#"
        TestQuestTexts = {}
        for row in QuestScrollFrame.titleFramePool:EnumerateActive() do
            if row.Text:IsVisible() and row.Text:GetText() ~= '' then
                table.insert(TestQuestTexts, row.Text)
            end
        end
        assert(#TestQuestTexts >= 2)
    "#,
    )
    .unwrap();
    for index in [1, 2] {
        assert_text_pixels(&env, &format!("TestQuestTexts[{index}]"));
    }
}

#[test]
fn original_quest_detail_text_renders() {
    let env = panel_env();
    env.exec(OPEN_QUEST_LOG).unwrap();
    for index in [1, 2] {
        env.exec(&format!("QuestMapFrame_ShowQuestDetails(TestQuestIDs[{index}]); assert(QuestInfoTitleHeader:IsVisible()); assert(QuestInfoDescriptionText:IsVisible())")).unwrap();
        assert_text_pixels(&env, "QuestInfoTitleHeader");
        assert_text_pixels(&env, "QuestInfoDescriptionText");
    }
}

#[cfg(feature = "client-wowforever")]
#[test]
fn currency_and_statistics_headers_fill_original_button_rows() {
    let env = panel_env();
    env.exec(r#"
        for _, name in ipairs({'TokenFrame', 'StatisticsFrame'}) do
            ToggleCharacter(name)
            local box = _G[name].ScrollBox
            local count = 0
            for _, row in ipairs({box.ScrollTarget:GetChildren()}) do
                if row:IsVisible() then
                    for _, texture in ipairs({row:GetRegions()}) do
                        if texture:IsObjectType('Texture') and texture:GetAtlas() == 'common-button-list-collapseExpand' then
                            assert(math.abs(texture:GetWidth() - row:GetWidth()) < .1, name .. ' header width')
                            assert(math.abs(texture:GetHeight() - row:GetHeight()) < .1, name .. ' header height')
                            count = count + 1
                        end
                    end
                end
            end
            assert(count >= 2, name .. ' header textures not found')
        end
    "#).unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn diagonal_taxi_route_pixels_follow_two_destination_slopes() {
    let env = panel_env();
    env.exec("A_Admin.SetManualClock(100)").unwrap();
    for y in [0.6, 0.15] {
        env.exec(&format!("TaxiDestinationY={y}")).unwrap();
        env.exec(TAXI_ROUTE).unwrap();
        let from: ScreenRect = env.eval("return TaxiButton1:GetScaledRect()").unwrap();
        let to: ScreenRect = env.eval("return TaxiButton2:GetScaledRect()").unwrap();
        let shown = render_panel(&env, "TaxiFrame");
        env.exec("TaxiRoute1:Hide()").unwrap();
        let hidden = render_panel(&env, "TaxiFrame");
        assert_route_pixels(&shown, &hidden, from, to);
        env.exec("CloseTaxiMap()").unwrap();
    }
}

#[cfg(feature = "client-wowforever")]
fn assert_route_pixels(shown: &RgbaImage, hidden: &RgbaImage, from: ScreenRect, to: ScreenRect) {
    let center = |(x, y, w, h): ScreenRect| (x + w / 2.0, HEIGHT as f32 - y - h / 2.0);
    let (x1, y1) = center(from);
    let (x2, y2) = center(to);
    let slope = (y2 - y1) / (x2 - x1);
    let mut near = 0;
    let mut far = 0;
    for x in (x1 + 20.0) as u32..(x2 - 20.0) as u32 {
        for y in (y1.min(y2) - 20.0) as u32..(y1.max(y2) + 20.0) as u32 {
            if shown.get_pixel(x, y) != hidden.get_pixel(x, y) {
                if (y as f32 - y1 - (x as f32 - x1) * slope).abs() < 20.0 {
                    near += 1;
                } else {
                    far += 1;
                }
            }
        }
    }
    assert!(
        near > 100,
        "route pixels must connect the nodes: near={near}, far={far}"
    );
    assert!(
        far < near / 5,
        "route must not repeat stripes: near={near}, far={far}"
    );
}

#[cfg(feature = "client-wowforever")]
const TAXI_ROUTE: &str = r#"
    A_Admin.SetMoney(100000)
    local map=1415
    local function node(slot,name,x,y,kind,routes)
        return {mapID=map,nodeID=900+slot,name=name,atlasName='TaxiNode',textureKit='',faction=0,x=x,y=y,state=kind,slotIndex=slot,isUndiscovered=false,useSpecialIcon=false,isMapLayerTransition=false,cost=150,routes=routes}
    end
    A_Admin.SetTaxiMapID(map)
    A_Admin.SetTaxiMapNodes({node(1,'Origin',.2,.3,Enum.FlightPathState.Current),node(2,'Stormwind',.7,TaxiDestinationY,Enum.FlightPathState.Reachable,{{sourceSlot=1,destinationSlot=2}})})
    A_Admin.OpenTaxiMap(Enum.UIMapSystem.Taxi); A_Admin.AdvanceTime(.4)
    A_Admin.SetMouseOverFrame(TaxiButton2); TaxiButton2:GetScript('OnEnter')(TaxiButton2,true)
    A_Admin.AdvanceTime(.4); assert(TaxiRoute1:IsVisible())
"#;
