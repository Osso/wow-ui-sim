//! The chat edit box on the login and character screens of Retail, PTR and Forever.
//! Stock `PrimaryChatFrameMixin:OnLoad` shows `ChatFrame1EditBox` when `chatStyle` is `im`, its
//! default, and no stock file hides it there. INFERRED: the client draws no chat bar on these
//! screens. What removes it is UNKNOWN (answer 669). Retire when that cause is known.

use crate::lua_api::WowLuaEnv;

pub(crate) fn hide(env: &WowLuaEnv) -> crate::Result<()> {
    env.exec("if ChatFrame1EditBox then ChatFrame1EditBox:Hide() end")
}
