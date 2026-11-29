#![cfg(all(feature = "client-wowforever", feature = "gui"))]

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
    let env = crate::common::forever_game_env();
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
