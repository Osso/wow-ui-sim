//! `C_StoreSecure` lookups that more clients than Retail have (docs/specs/store-secure-vas.md).
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever",
    feature = "client-mists"
))]

use wow_ui_sim::c_api::store_catalog_model::{
    StoreEntryInput, StoreProductInput, StoreProductSharedData,
};
use wow_ui_sim::lua_api::WowLuaEnv;

const CHARACTER: &str = "Player-101-1-11";
const PRODUCT_TYPE: u32 = 15;

fn seed_product(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    let catalog = &mut sim.store_glue.store_secure.catalog;
    catalog.products.push(StoreProductInput {
        product_id: 7,
        supported: true,
        session_eligible: true,
        display_eligible: true,
        dynamic_bundle: false,
        product_type: Some(PRODUCT_TYPE),
        shared_data: StoreProductSharedData::default(),
    });
}

fn seed_entry(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    let catalog = &mut sim.store_glue.store_secure.catalog;
    catalog.entries.push(StoreEntryInput {
        entry_id: 70,
        product_id: 7,
        group_id: 1,
        order: 1,
        banner_type: 0,
        hidden: false,
        nydus_link: None,
    });
}

/// The number of returned values and the first one.
fn call_bool(env: &WowLuaEnv, call: &str) -> (i32, bool) {
    env.eval(&format!(
        "local function pack(...) return select('#', ...), (...) end return pack(C_StoreSecure.{call})"
    ))
    .unwrap()
}

fn tainted_value_count(env: &WowLuaEnv, call: &str) -> i32 {
    env.eval(&format!(
        "debug.setstacktaint('TestAddon')
        return select('#', C_StoreSecure.{call})"
    ))
    .unwrap()
}

fn error_of(env: &WowLuaEnv, call: &str) -> String {
    env.eval(&format!(
        "local ok, err = pcall(function() C_StoreSecure.{call} end) assert(not ok) return err"
    ))
    .unwrap()
}

#[test]
fn product_type_needs_a_store_entry_of_that_type() {
    let env = WowLuaEnv::new().unwrap();
    assert_eq!(call_bool(&env, "HasProductType(15)"), (1, false));
    seed_product(&env);
    assert_eq!(call_bool(&env, "HasProductType(15)"), (1, false));
    seed_entry(&env);
    assert_eq!(call_bool(&env, "HasProductType(15)"), (1, true));
    assert_eq!(call_bool(&env, "HasProductType(16)"), (1, false));
}

#[test]
fn only_a_listed_character_is_eligible() {
    let env = WowLuaEnv::new().unwrap();
    let eligible = "IsVASEligibleCharacterGUID('Player-101-1-11')";
    assert_eq!(call_bool(&env, eligible), (1, false));
    env.state()
        .borrow_mut()
        .store_glue
        .store_secure
        .vas
        .eligible_character_guids
        .insert(CHARACTER.into());
    assert_eq!(call_bool(&env, eligible), (1, true));
    let other = "IsVASEligibleCharacterGUID('Player-101-1-12')";
    assert_eq!(call_bool(&env, other), (1, false));
}

#[test]
fn a_tainted_call_gives_no_values_before_the_argument_check() {
    let env = WowLuaEnv::new().unwrap();
    for call in [
        "HasProductType()",
        "HasProductType(15)",
        "IsVASEligibleCharacterGUID()",
        "IsVASEligibleCharacterGUID('Player-101-1-11')",
    ] {
        assert_eq!(tainted_value_count(&env, call), 0, "{call}");
    }
}

#[test]
fn an_argument_error_names_the_function() {
    let env = WowLuaEnv::new().unwrap();
    for (call, expected) in [
        (
            "HasProductType()",
            "bad argument #1 to 'HasProductType' (Usage: local isInShop = C_StoreSecure.HasProductType(productTypeID))",
        ),
        (
            "IsVASEligibleCharacterGUID()",
            "bad argument #1 to 'IsVASEligibleCharacterGUID' (Usage: local isEligible = C_StoreSecure.IsVASEligibleCharacterGUID(guid))",
        ),
    ] {
        // The client puts the position of the Lua caller in front of the text.
        let error = error_of(&env, call);
        assert!(error.ends_with(expected), "{error}");
    }
}

#[test]
fn the_lookups_are_in_both_environments() {
    let env = WowLuaEnv::new().unwrap();
    let published = |name: &str| -> (bool, bool) {
        env.eval(&format!(
            "local function has(environment)
                local store = rawget(environment, 'C_StoreSecure')
                return type(rawget(store, '{name}')) == 'function'
            end
            return has(_G), has(__secureenv)"
        ))
        .unwrap()
    };
    assert_eq!(published("HasProductType"), (true, true));
    assert_eq!(published("IsVASEligibleCharacterGUID"), (true, true));
    // Mists does not have the guild follow functions.
    let follow = !cfg!(feature = "client-mists");
    for name in [
        "GetVASGuildFollowInfoForCharacterByGUID",
        "RequestCharacterGuildFollowInfo",
    ] {
        assert_eq!(published(name), (follow, follow), "{name}");
    }
}

#[cfg(not(feature = "client-mists"))]
mod guild_follow {
    use super::{CHARACTER, error_of, tainted_value_count};
    use wow_ui_sim::c_api::store_vas_model::{
        StoreVasGuildFollowInfoInput, receive_guild_follow_info,
    };
    use wow_ui_sim::lua_api::WowLuaEnv;

    const LOOKUP: &str = "GetVASGuildFollowInfoForCharacterByGUID";

    fn receive(env: &WowLuaEnv, realm: Option<&str>, faction_changed: bool) {
        let info = StoreVasGuildFollowInfoInput {
            guid: CHARACTER.into(),
            transferred_realm: realm.map(Into::into),
            faction_changed,
        };
        receive_guild_follow_info(env, info).unwrap();
    }

    /// The number of returned values, the realm and the faction field.
    fn stored(env: &WowLuaEnv) -> (i32, Option<String>, Option<bool>) {
        env.eval(&format!(
            "local function read(...)
                local info = ...
                return select('#', ...), info and info.transferredRealm, info and info.factionChanged
            end
            return read(C_StoreSecure.{LOOKUP}('{CHARACTER}'))"
        ))
        .unwrap()
    }

    #[test]
    fn a_character_without_a_message_has_no_follow_info() {
        let env = WowLuaEnv::new().unwrap();
        assert_eq!(stored(&env), (1, None, None));
    }

    #[test]
    fn a_missing_realm_is_no_key() {
        let env = WowLuaEnv::new().unwrap();
        receive(&env, None, true);
        assert_eq!(stored(&env), (1, None, Some(true)));
    }

    fn listen(env: &WowLuaEnv) {
        env.exec(
            "FOLLOW_EVENTS = {}
            local listener = CreateFrame('Frame')
            listener:RegisterEvent('STORE_GUILD_FOLLOW_INFO_RECEIVED')
            listener:SetScript('OnEvent', function(_, _, guid, info)
                table.insert(FOLLOW_EVENTS, guid .. ':' .. info.transferredRealm .. ':' .. tostring(info.factionChanged))
            end)",
        )
        .unwrap();
    }

    fn events(env: &WowLuaEnv) -> String {
        env.eval("return table.concat(FOLLOW_EVENTS, ' ')").unwrap()
    }

    /// The number of submitted requests after the call.
    fn request(env: &WowLuaEnv, connected: bool) -> usize {
        env.state().borrow_mut().store_glue.connection_present = connected;
        env.exec(&format!(
            "C_StoreSecure.RequestCharacterGuildFollowInfo('{CHARACTER}', 101)"
        ))
        .unwrap();
        let sim = env.state().borrow();
        sim.store_glue.store_secure.vas.submitted_requests.len()
    }

    #[test]
    fn a_request_gives_nothing_until_the_message_arrives() {
        let env = WowLuaEnv::new().unwrap();
        listen(&env);
        assert_eq!(request(&env, false), 0);
        assert_eq!(request(&env, true), 1);
        assert_eq!(events(&env), "");
        assert_eq!(stored(&env), (1, None, None));
        receive(&env, Some("Stormrage"), true);
        assert_eq!(events(&env), "Player-101-1-11:Stormrage:true");
        assert_eq!(stored(&env), (1, Some("Stormrage".into()), Some(true)));
    }

    #[test]
    fn a_second_message_changes_only_the_event() {
        let env = WowLuaEnv::new().unwrap();
        listen(&env);
        receive(&env, Some("Kalimdor"), false);
        receive(&env, Some("Stormrage"), true);
        assert_eq!(
            events(&env),
            "Player-101-1-11:Kalimdor:false Player-101-1-11:Stormrage:true"
        );
        assert_eq!(stored(&env), (1, Some("Kalimdor".into()), Some(false)));
    }

    #[test]
    fn a_tainted_call_gives_no_values_before_the_argument_check() {
        let env = WowLuaEnv::new().unwrap();
        receive(&env, Some("Kalimdor"), false);
        for call in [format!("{LOOKUP}()"), format!("{LOOKUP}('{CHARACTER}')")] {
            assert_eq!(tainted_value_count(&env, &call), 0, "{call}");
        }
    }

    #[test]
    fn an_argument_error_has_no_function_name_and_no_position() {
        let env = WowLuaEnv::new().unwrap();
        assert_eq!(
            error_of(&env, &format!("{LOOKUP}()")),
            "bad argument #1 to '?' (Usage: local guildFollowInfo = C_StoreSecure.GetVASGuildFollowInfoForCharacterByGUID(guid))"
        );
    }
}
