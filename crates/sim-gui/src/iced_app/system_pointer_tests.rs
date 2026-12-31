use super::*;
use crate::iced_app::CanvasMessage;
use crate::iced_app::render::test_support::build_test_app_with_addons;
use iced::widget::shader::Program;
#[cfg(all(modern_retail_api, not(target_os = "macos")))]
use iced::{Event, window};
use iced::{Point, Rectangle, Size};
use wow_ui_sim::lua_api::state::CursorInfo;
use wow_ui_sim::texture::TextureManager;

const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];

fn texture(size: u32, color: [u8; 4]) -> GpuTextureData {
    GpuTextureData {
        path: String::new(),
        width: size,
        height: size,
        rgba: color.repeat((size * size) as usize).into(),
    }
}

fn pixel(picture: &Picture, x: usize, y: usize) -> &[u8] {
    let start = (y * usize::from(picture.width) + x) * 4;
    &picture.rgba[start..start + 4]
}

#[test]
fn a_mask_pixel_replaces_the_icon_below_it() {
    let half_blue = [0, 0, 255, 51];
    let mut mask = [0; 4].repeat(4);
    mask[..4].copy_from_slice(&BLUE);
    mask[4..8].copy_from_slice(&half_blue);
    let mask = GpuTextureData {
        rgba: mask.into(),
        ..texture(2, BLUE)
    };

    let picture = compose(&[texture(2, RED), mask], 2);
    assert_eq!((picture.width, picture.height), (2, 2));
    assert_eq!(picture.hot_spot, (0, 0));
    assert_eq!(pixel(&picture, 0, 0), BLUE);
    assert_eq!(pixel(&picture, 1, 0), half_blue, "not mixed with the icon");
    assert_eq!(pixel(&picture, 0, 1), RED);
}

#[test]
fn a_picture_gets_the_wanted_size() {
    let picture = compose(&[texture(64, RED)], 32);
    assert_eq!((picture.width, picture.height), (32, 32));
    assert_eq!(pixel(&picture, 31, 31), RED);
}

fn write_picture(addons: &std::path::Path, name: &str) {
    image::RgbaImage::from_pixel(32, 32, image::Rgba(RED))
        .save(addons.join(name))
        .unwrap();
}

fn shown_look(app: &App) -> Option<CursorPicture> {
    let shown = app.system_pointer.shown.borrow();
    shown.as_ref().expect("the pointer was shown").look.clone()
}

/// The picture is made only when the look changes.
#[test]
fn a_move_keeps_the_picture_and_a_new_cursor_changes_it() {
    let addons = tempfile::tempdir().unwrap();
    write_picture(addons.path(), "probe-a.png");
    write_picture(addons.path(), "probe-b.png");
    let mut app = build_test_app_with_addons(Some(addons.path()));
    let bounds = Rectangle::new(Point::ORIGIN, Size::new(800.0, 600.0));
    let set = |app: &App, name: &str| {
        let code = format!(r"SetCursor('Interface\\AddOns\\{name}')");
        app.env.borrow().exec(&code).unwrap();
    };
    let ask = |app: &App, x: f32| {
        let cursor = mouse::Cursor::Available(Point::new(x, 50.0));
        Program::mouse_interaction(&app, &(), bounds, cursor)
    };

    set(&app, "probe-a");
    assert_eq!(ask(&app, 10.0), mouse::Interaction::Hidden);
    let first = shown_look(&app);

    let _ = app.update(crate::iced_app::Message::CanvasEvent(
        CanvasMessage::MouseMove(Point::new(300.0, 50.0)),
    ));
    assert_eq!(app.pointer_look(), first, "a move does not change it");
    // A new picture would need the file.
    let textures = app.texture_manager.replace(TextureManager::new());
    assert_eq!(ask(&app, 300.0), mouse::Interaction::Hidden);
    app.texture_manager.replace(textures);

    set(&app, "probe-b");
    assert_eq!(ask(&app, 300.0), mouse::Interaction::Hidden);
    assert_ne!(shown_look(&app), first);

    assert_eq!(ask(&app, 900.0), mouse::Interaction::default(), "outside");
}

#[test]
fn a_missing_picture_keeps_the_pointer_of_the_system() {
    let app = build_test_app_with_addons(None);
    let code = r"SetCursor('Interface\\AddOns\\no-such-pointer')";
    app.env.borrow().exec(code).unwrap();
    assert_eq!(app.game_pointer(), mouse::Interaction::default());
}

#[cfg(all(modern_retail_api, not(target_os = "macos")))]
#[test]
fn a_window_with_a_larger_scale_gets_a_larger_picture() {
    let app = build_test_app_with_addons(None);
    let bounds = Rectangle::new(Point::ORIGIN, Size::new(800.0, 600.0));
    assert_eq!(app.pointer_look().unwrap().size, 32);

    let event = Event::Window(window::Event::Rescaled(1.5));
    let cursor = mouse::Cursor::Unavailable;
    assert!(Program::update(&&app, &mut (), &event, bounds, cursor).is_none());
    assert_eq!(app.pointer_look().unwrap().size, 48);
}

#[test]
fn a_hidden_pointer_takes_no_picture() {
    let app = build_test_app_with_addons(None);
    app.env
        .borrow()
        .state()
        .borrow_mut()
        .forever_startup
        .cursor_hidden = true;
    assert_eq!(app.game_pointer(), mouse::Interaction::Hidden);
    assert_eq!(shown_look(&app), None);
}

#[test]
fn the_window_scene_has_no_pointer() {
    let mut app = build_test_app_with_addons(None);
    app.mouse_position = Some(Point::new(48.0, 48.0));
    app.env.borrow().state().borrow_mut().cursor_item = Some(CursorInfo::Spell { spell_id: 19750 });
    assert!(app.build_overlay().texture_requests.is_empty());
    assert_eq!(app.build_cursor_overlay().texture_requests.len(), 2);
}
