//! Dispatch explicit host chat snapshots through normal public event listeners.

use super::WowLuaEnv;
use super::host_chat_inputs::HostChatMessage;
use rilua::LuaApiMut;
#[cfg(feature = "retail-12-1-0")]
use sim_social::lua_api::host_chat_events::append_discord_info;
#[cfg(not(feature = "retail-12-1-0"))]
use sim_social::lua_api::host_chat_events::append_discord_info;
use sim_social::lua_api::host_chat_events::never_secret_argument;
use sim_social::lua_api::host_chat_events::push_host_chat_argument;
use sim_social::lua_api::host_chat_events::validate_host_chat_classification;

impl WowLuaEnv {
    /// INFERRED: publish one queued message, consuming it once before listeners.
    /// Read lockdown at delivery, not when the host queues the message.
    pub fn publish_next_host_chat(&self) -> crate::Result<bool> {
        let message = self.state.borrow_mut().host_chat_inputs.pending.pop_front();
        let Some(message) = message else {
            return Ok(false);
        };
        self.publish_host_chat_message(&message)?;
        Ok(true)
    }

    fn publish_host_chat_message(&self, message: &HostChatMessage) -> crate::Result<()> {
        validate_host_chat_classification(message)?;
        let lockdown = self.state.borrow().chat_messaging_lockdown();
        let restricted = lockdown && message.kind.secret_during_lockdown();
        let (saved_top, arguments) = {
            let mut lua = self.lua.borrow_mut();
            let state = lua.state_mut();
            let saved_top = state.top;
            let mut arguments = message
                .arguments
                .iter()
                .enumerate()
                .map(|(index, argument)| {
                    let lockdown_secret = restricted && !never_secret_argument(index);
                    push_host_chat_argument(state, argument, lockdown_secret)
                })
                .collect::<Vec<_>>();
            append_discord_info(state, &mut arguments, &message.discord_info);
            (saved_top, arguments)
        };
        let result = self.fire_event_with_args(message.kind.event_name(), &arguments);
        self.lua.borrow_mut().state_mut().top = saved_top;
        result
    }
}
