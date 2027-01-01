//! Wrath character-local placed-frame snapshots, in simulator layout units.
use super::WowLuaEnv;
use crate::Result;
use crate::saved_variables::SavedVariablesManager;
use sim_frames::lua_api::placed_frames::Placement;
use sim_frames::lua_api::placed_frames::capture_frame;

mod format;

pub(super) fn save(env: &WowLuaEnv, manager: &SavedVariablesManager) -> Result<()> {
    let Some(records) = capture_placements(env) else {
        return Ok(());
    };
    let directory = manager.character_storage_dir();
    std::fs::create_dir_all(&directory).map_err(|error| {
        crate::Error::Other(format!(
            "create placed-layout directory {}: {error}",
            directory.display()
        ))
    })?;
    let path = directory.join("layout-local.txt");
    std::fs::write(&path, format::write_records(&records)).map_err(|error| {
        crate::Error::Other(format!("write placed layout {}: {error}", path.display()))
    })
}

fn capture_placements(env: &WowLuaEnv) -> Option<Vec<Placement>> {
    let mut state = env.state().borrow_mut();
    state.ensure_layout_rects();
    let root = state.widgets.get_by_name("UIParent")?.layout_rect?;
    let mut records: Vec<_> = state
        .widgets
        .iter_ids()
        .filter_map(|id| state.widgets.get(id))
        .filter_map(|frame| capture_frame(frame, root))
        .collect();
    records.sort_by(|a, b| a.name.cmp(&b.name));
    Some(records)
}

pub(super) fn load(env: &WowLuaEnv, manager: &SavedVariablesManager) -> Result<()> {
    let path = manager.character_storage_dir().join("layout-local.txt");
    let text = std::fs::read_to_string(&path).map_err(|error| {
        crate::Error::Other(format!("read placed layout {}: {error}", path.display()))
    })?;
    for record in format::read_records(&text) {
        apply_placement(env, record)?;
    }
    env.state().borrow_mut().ensure_layout_rects();
    Ok(())
}

fn apply_placement(env: &WowLuaEnv, record: Placement) -> Result<()> {
    let name = crate::loader::helpers::escape_lua_string(&record.name);
    let point = record.point.as_str();
    env.exec(&format!(
        r#"
        local f = _G["{name}"]
        if f then
            if f:IsMovable() then
                f:ClearAllPoints()
                f:SetPoint('{point}', UIParent, '{point}', {x}, {y})
                f:SetUserPlaced(true)
            end
            if f:IsResizable() then
                f:SetSize({width}, {height})
                f:SetUserPlaced(true)
            end
            if {level} >= 0 then
                f:SetFrameLevel(math.min({level}, f:GetFrameLevel() + 128))
            end
            f:GetRect()
        end
    "#,
        x = record.x,
        y = record.y,
        width = record.width,
        height = record.height,
        level = record.level
    ))
}
