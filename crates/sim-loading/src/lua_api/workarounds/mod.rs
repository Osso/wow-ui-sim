//! Workarounds that are still required on the live rilua path.

pub mod permanent;
pub mod temporary;

pub fn apply_permanent_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    permanent::apply_bootstrap(lua)
}
