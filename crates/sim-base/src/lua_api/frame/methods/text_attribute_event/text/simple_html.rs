use crate::lua_api::methods::borrow_state;
use crate::lua_api::simple_html::layout::{LineGrid, layout_document};
use rilua::vm::state::LuaState;

pub fn measure_document_height(state: &LuaState, id: u64) -> f32 {
    let fonts = state
        .app_data::<crate::lua_api::env::WowLuaAppData>()
        .and_then(|app| app.font_system.clone());
    let sim = borrow_state(state).expect("SimpleHTML measurement requires simulator state");
    let Some(frame) = sim.widgets.get(id) else {
        return 0.0;
    };
    let scale = frame.effective_scale.max(f32::EPSILON);
    let width = super::resolved_frame_width(state, id) / scale;
    let grid = LineGrid {
        px_per_unit: sim.px_per_unit() * scale,
        window: sim.window_shape(),
    };
    if let Some(fonts) = fonts {
        return layout_document(frame, width, &mut fonts.borrow_mut(), grid).height;
    }
    // Headless API environments have no installed GUI font context; shape with
    // the same font engine using its system font database, without CASC I/O.
    let mut fonts = crate::render::font::WowFontSystem::new_without_casc();
    layout_document(frame, width, &mut fonts, grid).height
}
