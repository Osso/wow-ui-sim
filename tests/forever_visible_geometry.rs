#![cfg(all(
    any(feature = "client-wowforever", feature = "client-retail"),
    feature = "gui"
))]

use image::RgbaImage;
use wow_ui_sim::iced_app::{RegistryQuadBatchParams, build_quad_batch_for_registry};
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
}

fn panel_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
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
        A_Admin.EquipItem(1, 211993)
        A_Admin.FireEvent('PLAYER_EQUIPMENT_CHANGED', 1, true)
        assert(CharacterHeadSlotIconTexture:IsVisible())
        assert(GetInventoryItemID('player', 1) == 211993)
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
                local expectedIcon = slot == 1 and 134414 or 134400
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
