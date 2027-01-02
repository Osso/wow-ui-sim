//! SecureMixin transformation applied to named mixin tables.
//!
//! In the real WoW client (and in wowless), when a frame has `secureMixin="Foo"`,
//! the mixin table `_G.Foo` has its methods moved into a hidden `__index` table,
//! leaving the mixin itself empty. `getmetatable(Foo)` returns a number (0).
//!
//! This mirrors the wowless `securemixin` handler:
//! ```lua
//! local vv = {}
//! for k, v in pairs(mv) do vv[k] = v; mv[k] = nil end
//! setmetatable(mv, { __index = vv, __metatable = 0 })
//! ```
//!
//! Additionally, we store the methods table in `__secureMixinMethods` (a registry table)
//! keyed by the mixin table reference, so that `Mixin()` can apply only the stable
//! methods (not user-added direct entries like test fixtures) when applying secure mixins
//! to new frame instances.

use crate::lua_api::LoaderEnv;
use sim_loading::loader::xml_frame::secure_mixin::secure_mixin_names;
use sim_loading::loader::xml_frame::secure_mixin::secure_mixin_script;

pub(super) fn apply_secure_mixins(env: &LoaderEnv<'_>, secure_mixin_attr: &str) {
    let names = secure_mixin_names(secure_mixin_attr);
    if names.is_empty() {
        return;
    }
    let script = secure_mixin_script(&names);
    let _ = env.exec_with_registry_table(&script, "__secureMixinMethods");
}
