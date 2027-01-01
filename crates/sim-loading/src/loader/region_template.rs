use crate::lua_api::methods::borrow_state;
use crate::widget::WidgetType;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

#[derive(Clone, Copy, PartialEq)]
pub enum RegionKind {
    Texture,
    Mask,
    Line,
    /// Its factory refuses an unknown template name before the load.
    VectorGraphics,
}

pub fn region_kind(state: &LuaState, region_id: u64) -> LuaResult<RegionKind> {
    let sim = borrow_state(state)?;
    let Some(region) = sim.widgets.get(region_id) else {
        return Ok(RegionKind::Texture);
    };
    Ok(if region.is_mask {
        RegionKind::Mask
    } else if region.widget_type == WidgetType::Line {
        RegionKind::Line
    } else if region.object_type_name.as_deref() == Some("VectorGraphics") {
        RegionKind::VectorGraphics
    } else {
        RegionKind::Texture
    })
}

pub struct NewRegion {
    pub parent_id: u64,
    pub region_id: u64,
    /// The name of the region in the generated code.
    pub variable: &'static str,
}
