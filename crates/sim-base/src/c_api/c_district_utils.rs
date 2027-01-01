//! Host-supplied superdistrict information for Forever and PTR.

use super::number_argument::{NumberKind, read_number};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// One host-supplied record returned by `C_DistrictUtils.GetSuperDistrictInfo`.
#[derive(Debug, Clone, Default)]
pub struct SuperDistrictInfo {
    pub super_district_id: i32,
    pub display_name: String,
    pub description: String,
    pub icon_file_data_id: u32,
    pub disallow_login: bool,
    pub no_realms_available: bool,
    pub override_bg_atlas: String,
    pub override_bg_glow_atlas: String,
}

pub fn read_super_district_id(
    state: &LuaState,
    function_name: &str,
    usage: &str,
) -> LuaResult<i32> {
    read_number(state, 1, function_name, NumberKind::Int32, usage).map(|id| id.trunc() as i32)
}
