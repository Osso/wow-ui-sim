//! Store public eligibility and observed visibility notifications, independent of catalog membership.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Missing keys have no supplied observation; `false` is an explicit observation.
pub type GroupEligibilityObservations = std::collections::HashMap<i32, bool>;

#[derive(Clone, Debug, Default)]
pub struct StoreVisibilityObservation {
    pub shown: bool,
    pub context_key: Option<String>,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_StorePublic")?;
    table_set_rust_fn_static(state, namespace, "EventStoreUISetShown", record_visibility)?;
    // Each pinned StorePublicUIDocumentation.lua declares this query:
    // Retail/PTR/Forever:11-24; Mists/Era/Anniversary:11-23. Wrath has no evidence.
    if !matches!(
        ACTIVE,
        ClientProfile::Retail
            | ClientProfile::Ptr
            | ClientProfile::WowForever
            | ClientProfile::Mists
            | ClientProfile::Era
            | ClientProfile::Anniversary
    ) {
        return Ok(());
    }
    table_set_rust_fn_static(
        state,
        namespace,
        "DoesGroupHavePurchaseableProducts",
        query_group_eligibility,
    )?;
    table_set_rust_fn_static(state, namespace, "IsEnabled", is_store_enabled)
}

// Both modern StorePublicUIDocumentation.lua:26–35 and the original inbound
// interface publish this notification when visibility changes. No UI is forced open here.
fn record_visibility(state: &mut LuaState) -> LuaResult<u32> {
    let shown = bool::from_stack(state, 1)?;
    let context_key = Option::<String>::from_stack(state, 2)?;
    borrow_state_mut(state)?.store_visibility = StoreVisibilityObservation { shown, context_key };
    Ok(0)
}

fn get_visibility_observation(state: &mut LuaState) -> LuaResult<u32> {
    let observation = borrow_state(state)?.store_visibility.clone();
    let context = observation
        .context_key
        .as_deref()
        .map(|key| create_string(state, key))
        .unwrap_or(Val::Nil);
    state.push(Val::Bool(observation.shown));
    state.push(context);
    Ok(2)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("GetStoreVisibilityObservation", get_visibility_observation)
}

fn is_store_enabled(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED: the realm of a Classic client has the store on.
    if ACTIVE.is_classic() {
        state.push(Val::Bool(true));
        return Ok(1);
    }
    let enabled = borrow_state(state)?
        .cvars
        .get_server_mirrored_bool("bpayStoreEnable")
        .ok_or_else(|| {
            rilua::runtime_error(
                "missing-input: C_StorePublic.IsEnabled has no supplied bpayStoreEnable value",
            )
        })?;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn query_group_eligibility(state: &mut LuaState) -> LuaResult<u32> {
    let group_id = i32::from_stack(state, 1)?;
    let observation = borrow_state(state)?
        .store_public_eligibility
        .get(&group_id)
        .copied();
    let eligible = observation.ok_or_else(|| {
        rilua::runtime_error(format!(
            "missing-input: C_StorePublic.DoesGroupHavePurchaseableProducts groupID={group_id} has no supplied eligibility observation"
        ))
    })?;
    state.push(Val::Bool(eligible));
    Ok(1)
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[cfg(any(
        feature = "client-ptr",
        feature = "client-retail",
        feature = "client-wowforever"
    ))]
    #[test]
    fn evidenced_profiles_do_not_guess_missing_store_availability() {
        let env = WowLuaEnv::new().unwrap();
        env.exec("C_StorePublic.IsEnabled = nil").unwrap();
        env.apply_post_load_workarounds();
        env.exec("assert(rawget(C_StorePublic, 'IsEnabled') == nil)")
            .unwrap();
    }

    #[cfg(feature = "client-wowforever")]
    #[test]
    fn forever_store_enabled_reads_server_mirror_in_game_and_glue() {
        for screen in [
            crate::screen::ScreenKind::Game,
            crate::screen::ScreenKind::CharacterSelect,
        ] {
            let env = WowLuaEnv::new().unwrap();
            env.set_screen_mode(screen);
            assert!(
                !env.eval::<bool>("return C_StorePublic.IsEnabled()")
                    .unwrap()
            );
            env.set_server_mirrored_cvar("bpayStoreEnable", "1")
                .unwrap();
            assert!(
                env.eval::<bool>("return C_StorePublic.IsEnabled()")
                    .unwrap()
            );
            env.set_server_mirrored_cvar("bpayStoreEnable", "0")
                .unwrap();
            assert!(
                !env.eval::<bool>("return C_StorePublic.IsEnabled()")
                    .unwrap()
            );
        }
    }

    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn installs_store_public_defaults() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        if matches!(
            crate::client_profile::ACTIVE,
            crate::client_profile::ClientProfile::Retail
                | crate::client_profile::ClientProfile::Ptr
        ) {
            env.set_server_mirrored_cvar("bpayStoreEnable", "0")
                .expect("store default input should be accepted");
        }

        let result: (bool, bool, String) = env
            .eval(
                r#"
                C_StorePublic.EventStoreUISetShown(true, "services")
                return C_StorePublic.IsEnabled(),
                       A_Admin.GetStoreVisibilityObservation()
                "#,
            )
            .expect("C_StorePublic visibility state should run");

        let expected_enabled = !matches!(
            crate::client_profile::ACTIVE,
            crate::client_profile::ClientProfile::Retail
                | crate::client_profile::ClientProfile::Ptr
                | crate::client_profile::ClientProfile::WowForever
        );
        assert_eq!(result, (expected_enabled, true, "services".to_string()));
        assert_group_eligibility(&env);
    }

    fn assert_group_eligibility(env: &WowLuaEnv) {
        if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
            env.exec("assert(rawget(C_StorePublic, 'DoesGroupHavePurchaseableProducts') == nil)")
                .expect("no declaration-backed Wrath query");
            return;
        }
        // Preserve the old group-501 assertion with an explicit observation,
        // not an invented reduction from its seeded secure-product membership.
        env.state()
            .borrow_mut()
            .store_public_eligibility
            .insert(501, true);
        let eligibility: bool = env
            .eval("return C_StorePublic.DoesGroupHavePurchaseableProducts(501)")
            .expect("supplied group observation should be queryable");
        assert!(eligibility);
    }
}
