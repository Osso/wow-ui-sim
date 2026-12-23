//! Temporary post-event frame layout refreshes.
//!
//! These casting-bar writes compensate for startup ordering after the core login
//! events fire. Vendor code shows, fades and hides the bar.

use crate::lua_api::WowLuaEnv;

const POST_EVENT_FRAME_LAYOUT_WORKAROUND_LUA: &str = r#"
if PlayerCastingBarFrame then
    PlayerCastingBarFrame:SetAlpha(1)
end
if not rawget(_G, "__wow_casting_bar_apply_alpha_wrapper")
    and CastingBarMixin
    and type(CastingBarMixin.ApplyAlpha) == "function" then
    local originalApplyAlpha = CastingBarMixin.ApplyAlpha
    function CastingBarMixin:ApplyAlpha(alpha)
        if self == PlayerCastingBarFrame then
            alpha = 1
        end
        originalApplyAlpha(self, alpha)
    end
    rawset(_G, "__wow_casting_bar_apply_alpha_wrapper", true)
end
"#;

pub(crate) fn patch(env: &WowLuaEnv) {
    let _ = env.exec(POST_EVENT_FRAME_LAYOUT_WORKAROUND_LUA);
}
