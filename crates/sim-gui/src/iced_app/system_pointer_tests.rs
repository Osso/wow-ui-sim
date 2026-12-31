use super::*;
use crate::iced_app::CanvasMessage;
use crate::iced_app::render::test_support::build_test_app_with_addons;
use iced::widget::shader::Program;
use iced::{Event, Point, Size, window};
use wow_ui_sim::lua_api::state::CursorInfo;
use wow_ui_sim::texture::TextureManager;

const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];

fn layer(left: f32, size: f32) -> CursorLayer {
    CursorLayer {
        path: String::new(),
        left,
        top: left,
        size,
    }
}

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
fn held_content_and_pointer_make_one_picture_with_the_hot_spot_of_the_pointer() {
    let (held, pointer) = (layer(-16.0, 32.0), layer(0.0, 32.0));
    let layers = [(&held, texture(64, RED)), (&pointer, texture(32, BLUE))];

    let picture = compose(&layers, 1.0).unwrap();
    assert_eq!((picture.width, picture.height), (48, 48));
    assert_eq!(picture.hot_spot, (16, 16));
    assert_eq!(pixel(&picture, 0, 0), RED);
    assert_eq!(pixel(&picture, 15, 31), RED);
    assert_eq!(pixel(&picture, 16, 16), BLUE, "the pointer is on top");
    assert_eq!(pixel(&picture, 40, 40), BLUE);
    assert_eq!(pixel(&picture, 40, 4), [0; 4]);

    let double = compose(&layers, 2.0).unwrap();
    assert_eq!((double.width, double.height), (96, 96));
    assert_eq!(double.hot_spot, (32, 32));
}

#[test]
fn a_clear_part_of_the_pointer_shows_the_held_content() {
    let (held, pointer) = (layer(0.0, 8.0), layer(0.0, 8.0));
    let half_blue = [0, 0, 255, 51];
    let picture = compose(
        &[(&held, texture(8, RED)), (&pointer, texture(8, half_blue))],
        1.0,
    )
    .unwrap();
    assert_eq!(pixel(&picture, 3, 3), [204, 0, 51, 255]);

    let alone = compose(&[(&pointer, texture(8, half_blue))], 1.0).unwrap();
    assert_eq!(pixel(&alone, 3, 3), half_blue, "straight alpha");
}

#[test]
fn no_layer_gives_no_picture() {
    assert_eq!(compose(&[], 1.0), None);
}

fn write_picture(addons: &std::path::Path, name: &str) {
    image::RgbaImage::from_pixel(32, 32, image::Rgba(RED))
        .save(addons.join(name))
        .unwrap();
}

fn shown_look(app: &App) -> Look {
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
    assert_eq!(app.pointer_look(bounds), first, "a move does not change it");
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
    let bounds = Rectangle::new(Point::ORIGIN, Size::new(800.0, 600.0));
    assert_eq!(app.game_pointer(bounds), mouse::Interaction::default());
}

#[test]
fn the_picture_has_the_scale_of_the_window_and_of_the_canvas() {
    let mut app = build_test_app_with_addons(None);
    let bounds = Rectangle::new(Point::ORIGIN, Size::new(800.0, 600.0));
    assert_eq!(app.pointer_look(bounds).scale, 1.0);

    let window = if cfg!(target_os = "macos") { 1.0 } else { 1.5 };
    let event = Event::Window(window::Event::Rescaled(1.5));
    let cursor = mouse::Cursor::Unavailable;
    assert!(Program::update(&&app, &mut (), &event, bounds, cursor).is_none());
    assert_eq!(app.pointer_look(bounds).scale, window);

    app.fixed_display_size = Some(Size::new(1600.0, 1200.0));
    app.screen_size.set(Size::new(1600.0, 1200.0));
    assert_eq!(app.pointer_look(bounds).scale, window * 0.5);
}

#[test]
fn the_window_scene_has_no_pointer() {
    let mut app = build_test_app_with_addons(None);
    app.mouse_position = Some(Point::new(48.0, 48.0));
    app.env.borrow().state().borrow_mut().cursor_item = Some(CursorInfo::Spell { spell_id: 19750 });
    assert!(app.build_overlay().texture_requests.is_empty());
    assert_eq!(app.build_cursor_overlay().texture_requests.len(), 2);
}
