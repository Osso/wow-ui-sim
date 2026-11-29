#![cfg(all(any(feature = "client-wowforever", feature = "client-retail"), feature = "gui"))]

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
    let rect: ScreenRect = env.eval(&format!("return {expression}:GetScaledRect()")).unwrap();
    let before = render_panel(env, "WorldMapFrame");
    env.exec(&format!("{expression}:SetAlpha(0)")).unwrap();
    let after = render_panel(env, "WorldMapFrame");
    env.exec(&format!("{expression}:SetAlpha(1)")).unwrap();
    assert!(changed_pixels(&before, &after, rect) > 20, "{expression} has no visible glyph pixels");
}

#[test]
fn original_quest_list_and_detail_text_render() {
    let env = panel_env();
    env.exec(r#"
        ToggleQuestLog()
        local ids = {}
        for i = 1, C_QuestLog.GetNumQuestLogEntries() do
            local q = C_QuestLog.GetInfo(i)
            if q and not q.isHeader and q.questID then table.insert(ids, q.questID) end
        end
        assert(#ids >= 2)
        TestQuestIDs = ids
        TestQuestText = assert(QuestScrollFrame.titleFramePool:EnumerateActive()()).Text
        assert(TestQuestText:IsVisible() and TestQuestText:GetText() ~= '')
    "#).unwrap();
    assert_text_pixels(&env, "TestQuestText");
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
fn instrument_quest_region_order() {
    let env = panel_env();
    env.exec("ToggleQuestLog(); TestQuestText = assert(QuestScrollFrame.titleFramePool:EnumerateActive()()).Text").unwrap();
    print_quest_order(&env, "TestQuestText");
    env.exec("QuestMapFrame_ShowQuestDetails(12)").unwrap();
    print_quest_order(&env, "QuestInfoTitleHeader");
}

#[cfg(feature = "client-wowforever")]
fn print_quest_order(env: &WowLuaEnv, expression: &str) {
    let text: String = env.eval(&format!("return {expression}:GetText()")).unwrap();
    let mut sim = env.state().borrow_mut();
    sim.ensure_layout_rects();
    let buckets = sim.get_strata_buckets().unwrap().clone();
    let target = buckets.iter().flatten().find_map(|&id| {
        let f = sim.widgets.get(id)?;
        (f.text.as_deref() == Some(&text) && f.layout_rect.is_some_and(|r| r.x > 700. && r.x < 1050.)).then_some(f)
    }).unwrap();
    let rect = target.layout_rect.unwrap();
    eprintln!("TARGET {text} id={} rect={rect:?}", target.id);
    for (pos, &id) in buckets.iter().flatten().enumerate() {
        let f = sim.widgets.get(id).unwrap();
        let Some(r) = f.layout_rect else {continue};
        if r.x < rect.x+rect.width && r.x+r.width > rect.x && r.y < rect.y+rect.height && r.y+r.height > rect.y {
            let parent = f.parent_id.and_then(|id| sim.widgets.get(id));
            eprintln!("#{pos}: id={id} {:?} {:?}/{:?} atlas={:?} name={:?} key={:?} parent={:?} level={:?} rect={r:?}", f.widget_type, f.frame_strata, f.draw_layer, f.atlas, f.name, f.parent_key, parent.map(|p| (&p.name,p.id,p.frame_level)), f.frame_level);
        }
    }
}
