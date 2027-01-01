use crate::lua_api::WowLuaEnv;
pub use sim_social::c_api::lfg_reward_writer::DecodedLfgRewardMessage;
use sim_social::c_api::lfg_reward_writer::rebuild_reward_groups;
use sim_social::c_api::lfg_reward_writer::retail_writer_enabled;

/// Apply a decoded reward update, then notify installed Lua event listeners.
/// VERIFIED readiness/reset/rebuild/event order; Retail only.
pub fn apply_decoded_message(
    env: &WowLuaEnv,
    message: DecodedLfgRewardMessage,
) -> crate::Result<()> {
    if !retail_writer_enabled() {
        return Ok(());
    }
    {
        let mut sim = env.state().borrow_mut();
        rebuild_reward_groups(&mut sim, message);
    }
    env.publish_lfd_locks()
}
