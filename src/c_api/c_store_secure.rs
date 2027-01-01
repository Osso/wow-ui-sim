//! Registration of the catalog and VAS models of `C_StoreSecure`. Each client but Wrath, which has
//! no shop, starts with an empty shop; the host supplies products. The member lists of Retail, PTR,
//! Forever and Mists are VERIFIED (answers 148, 424, 434). INFERRED: the behavior outside Retail,
//! and the members of Era and Anniversary, which are those of Mists.

use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !super::c_store_glue::enabled() {
        return Ok(());
    }
    super::c_store_secure_catalog::register(state)?;
    super::c_store_secure_vas::register(state)?;
    super::c_store_secure_vas::shop_queries::register(state)
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "client-retail")]
    use crate::lua_api::WowLuaEnv;
    #[cfg(feature = "client-retail")]
    use crate::lua_api::methods::table_get_static;
    #[cfg(feature = "client-retail")]
    use rilua::{LuaApiMut, Val};

    #[cfg(feature = "client-retail")]
    #[test]
    fn secure_store_ui_can_call_simulated_product_list() {
        let env = WowLuaEnv::new().expect("Lua environment should initialize");
        assert_store_secure_members(&env);
        assert_secure_product_list_request(&env);
    }

    #[cfg(feature = "client-retail")]
    fn collect_store_secure_member_status(
        state: &mut rilua::vm::state::LuaState,
    ) -> (usize, Vec<String>) {
        let ordinary = crate::c_api::global_val(state, "C_StoreSecure");
        let secure_env = crate::lua_api::methods::registry_get(state, "__secureenv");
        let secure_namespace = table_get_static(state, secure_env, "C_StoreSecure");
        let statuses: Vec<_> = super::super::secure_publication_data::VERIFIED_MEMBERS
            .iter()
            .filter_map(|&(namespace, member, flag, _)| {
                (namespace == "C_StoreSecure" && flag % 4 == 3).then_some(member)
            })
            .map(|member| store_secure_member_status(state, ordinary, secure_namespace, member))
            .collect();
        let implemented = statuses.iter().map(|(count, _)| count).sum();
        let missing_members = statuses
            .into_iter()
            .filter_map(|(_, missing)| missing)
            .collect();
        (implemented, missing_members)
    }

    #[cfg(feature = "client-retail")]
    fn assert_store_secure_members(env: &WowLuaEnv) {
        let (implemented, missing_members) = {
            let mut lua = env.rilua_mut();
            collect_store_secure_member_status(lua.state_mut())
        };
        assert!(
            implemented > 1,
            "the verified Store UI inventory is not vacuous"
        );
        assert!(
            missing_members.is_empty(),
            "implemented flag-3 members are missing from secure C_StoreSecure: {missing_members:?}"
        );
    }

    #[cfg(feature = "client-retail")]
    fn assert_secure_product_list_request(env: &WowLuaEnv) {
        let request_count_before = store_product_list_request_count(env);
        env.exec_rilua_secure(
            "SecureStoreProductListResultCount = select('#', C_StoreSecure.GetProductList())",
        )
        .expect("secure Store UI can call the simulated product-list API");
        let returns_zero_values: bool = env
            .eval("return rawget(__secureenv, 'SecureStoreProductListResultCount') == 0")
            .expect("secure product-list result count should be readable");
        assert!(
            returns_zero_values,
            "product-list request returns no values"
        );
        assert_eq!(
            store_product_list_request_count(env),
            request_count_before.wrapping_add(1),
            "secure product-list request should update the host model"
        );
    }

    #[cfg(feature = "client-retail")]
    fn store_secure_member_status(
        state: &mut rilua::vm::state::LuaState,
        ordinary: Val,
        secure_namespace: Val,
        member: &'static str,
    ) -> (usize, Option<String>) {
        match table_get_static(state, ordinary, member) {
            Val::Function(_) => {
                let missing = (!matches!(
                    table_get_static(state, secure_namespace, member),
                    Val::Function(_)
                ))
                .then(|| member.to_string());
                (1, missing)
            }
            Val::Nil => (0, None),
            value => (
                0,
                Some(format!(
                    "{member} has ordinary value type {}",
                    value.type_name()
                )),
            ),
        }
    }

    #[cfg(feature = "client-retail")]
    fn store_product_list_request_count(env: &WowLuaEnv) -> u32 {
        env.state()
            .borrow()
            .store_glue
            .store_secure
            .product_list_request_count
    }
}
