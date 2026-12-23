//! Temporary post-event frame layout refreshes.
//!
//! These layout nudges compensate for startup ordering/state gaps after the
//! core login events fire. Keep them isolated until the underlying party-frame,
//! casting-bar, and chat edit-box state flows are modeled.

use crate::lua_api::WowLuaEnv;

const POST_EVENT_FRAME_LAYOUT_WORKAROUND_LUA: &str = r#"
if UpdateRaidAndPartyFrames then
    pcall(UpdateRaidAndPartyFrames)
end
if PartyFrame and PartyFrame.UpdatePaddingAndLayout then
    pcall(PartyFrame.UpdatePaddingAndLayout, PartyFrame)
end
if CompactPartyFrame and CompactPartyFrame.UpdateVisibility then
    pcall(CompactPartyFrame.UpdateVisibility, CompactPartyFrame)
end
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
    crate::lua_api::chat_init::normalize_chat_editbox_width(env, true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn post_event_layout_preserves_saved_raid_style_party_frame_setting() {
        let env = WowLuaEnv::new().expect("create Lua env");
        env.exec(
            r#"
            Enum = {
                EditModeSystem = { UnitFrame = 3 },
                EditModeUnitFrameSystemIndices = { Party = 4 },
                EditModeUnitFrameSetting = { UseRaidStylePartyFrames = 4 },
            }

            partySystem = {
                systemInfo = {
                    settings = {
                        { setting = Enum.EditModeUnitFrameSetting.UseRaidStylePartyFrames, value = 1 },
                    },
                },
            }

            EditModeManagerFrame = {
                GetRegisteredSystemFrame = function()
                    return partySystem
                end,
            }
            "#,
        )
        .expect("install party system stub");

        patch(&env);

        let value: i32 = env
            .eval("return partySystem.systemInfo.settings[1].value")
            .expect("read party style setting");

        assert_eq!(
            value, 1,
            "post-event layout refresh must not force raid-style party frames off"
        );
    }
}
