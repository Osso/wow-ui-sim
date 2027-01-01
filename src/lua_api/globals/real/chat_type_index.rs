pub(crate) use sim_social::lua_api::globals::real::chat_type_index::register_all;
#[cfg(test)]
mod tests {

    #[test]
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    fn party_channel_type_rejects_values_above_the_client_enum() {
        let env = crate::lua_api::WowLuaEnv::new().unwrap();
        let last = if cfg!(feature = "client-retail") {
            4
        } else {
            7
        };
        env.exec(&format!("LAST = {last}")).unwrap();
        env.exec(
            r#"
            for kind = 0, LAST do
                assert(C_ChatInfo.IsPartyChannelType(kind) == (kind == 2 or kind == 3), kind)
            end
            assert(not pcall(C_ChatInfo.IsPartyChannelType, LAST + 1))
            assert(not pcall(C_ChatInfo.IsPartyChannelType, -1))
            "#,
        )
        .unwrap();
    }
}
