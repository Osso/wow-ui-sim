#[cfg(test)]
use crate::client_profile::ClientProfile;
#[cfg(test)]
use sim_loading::lua_api::workarounds::temporary::secure_legacy_unit_globals::MASTER_SNAPSHOT_UNIT_GLOBALS;
#[cfg(test)]
use sim_loading::lua_api::workarounds::temporary::secure_legacy_unit_globals::MasterUnitGlobal;
pub(crate) use sim_loading::lua_api::workarounds::temporary::secure_legacy_unit_globals::copy_legacy_unit_globals_to_secureenv;
pub(crate) use sim_loading::lua_api::workarounds::temporary::secure_legacy_unit_globals::publish_forever_verified_unit_globals;

#[cfg(all(
    test,
    any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    )
))]
mod tests {
    use super::{ClientProfile, MASTER_SNAPSHOT_UNIT_GLOBALS};
    use crate::lua_api::WowLuaEnv;

    // retire-workarounds-96b: the four getters left the legacy table (base
    // lines 326-331, 374-391) but register in ordinary `_G` on every Classic
    // profile. This restores the base `_G` existence checks for them.
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    const RETIRED_CLASSIC_GETTERS: [&str; 4] = [
        "UnitGetAvailableRoles",
        "UnitHasIncomingResurrection",
        "UnitHasLFGDeserter",
        "UnitHasLFGRandomCooldown",
    ];

    // This is a registrar-drift guard for ordinary _G, not a secureenv or native-publication assertion.
    fn assert_registered_globals_exist(profile: ClientProfile) {
        assert_eq!(crate::client_profile::ACTIVE, profile);
        let sources = missing_registered_global_sources(profile);
        assert!(
            sources.is_empty(),
            "registered Unit globals missing from _G for {profile:?}: {sources}"
        );
    }

    fn missing_registered_global_sources(profile: ClientProfile) -> String {
        let entries: Vec<_> = MASTER_SNAPSHOT_UNIT_GLOBALS
            .iter()
            .filter(|entry| entry.registered_profiles.contains(&profile))
            .collect();
        let script = build_missing_registered_globals_script(&entries);
        let env = WowLuaEnv::new().expect("initialize Lua environment");
        let missing_csv = env.eval::<String>(&script).expect("check _G registrations");
        let missing_names = missing_csv
            .split(',')
            .filter(|name| !name.is_empty())
            .collect::<Vec<_>>();
        registered_global_miss_sources(&entries, missing_names)
    }

    fn build_missing_registered_globals_script(entries: &[&super::MasterUnitGlobal]) -> String {
        let names = entries
            .iter()
            .map(|entry| format!("'{}'", entry.name))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            concat!(
                "local names = {{{names}}}\n",
                "local missing = {{}}\n",
                "for _, name in ipairs(names) do\n",
                "    if type(rawget(_G, name)) ~= 'function' then\n",
                "        missing[#missing + 1] = name\n",
                "    end\n",
                "end\n",
                "return table.concat(missing, ',')"
            ),
            names = names
        )
    }

    fn registered_global_miss_sources(
        entries: &[&super::MasterUnitGlobal],
        missing_names: Vec<&str>,
    ) -> String {
        missing_names
            .into_iter()
            .filter_map(|name| {
                entries
                    .iter()
                    .find(|entry| entry.name == name)
                    .map(|entry| format!("{} ({})", name, entry.registrar))
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    #[cfg(feature = "client-retail")]
    #[test]
    fn retail_tagged_unit_globals_exist_in_global_environment() {
        assert_registered_globals_exist(ClientProfile::Retail);
    }

    #[cfg(feature = "client-ptr")]
    #[test]
    fn ptr_tagged_unit_globals_exist_in_global_environment() {
        assert_registered_globals_exist(ClientProfile::Ptr);
    }

    #[cfg(feature = "client-wrath")]
    #[test]
    fn wrath_tagged_unit_globals_exist_in_global_environment() {
        assert_registered_globals_exist(ClientProfile::Wrath);
    }

    #[cfg(feature = "client-mists")]
    #[test]
    fn mists_tagged_unit_globals_exist_in_global_environment() {
        assert_registered_globals_exist(ClientProfile::Mists);
    }

    #[cfg(feature = "client-era")]
    #[test]
    fn era_tagged_unit_globals_exist_in_global_environment() {
        assert_registered_globals_exist(ClientProfile::Era);
    }

    #[cfg(feature = "client-anniversary")]
    #[test]
    fn anniversary_tagged_unit_globals_exist_in_global_environment() {
        assert_registered_globals_exist(ClientProfile::Anniversary);
    }

    #[cfg(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    fn assert_retired_classic_getters_exist(profile: ClientProfile) {
        assert_eq!(crate::client_profile::ACTIVE, profile);
        let entries: Vec<super::MasterUnitGlobal> = RETIRED_CLASSIC_GETTERS
            .iter()
            .map(|name| super::MasterUnitGlobal {
                name,
                registered_profiles: &[],
                compatibility_profiles: &[],
                registrar: "crates/sim-social/src/lua_api/globals/group_queries.rs",
            })
            .collect();
        let refs: Vec<&super::MasterUnitGlobal> = entries.iter().collect();
        let script = build_missing_registered_globals_script(&refs);
        let env = WowLuaEnv::new().expect("initialize Lua environment");
        let missing_csv = env.eval::<String>(&script).expect("check _G registrations");
        assert!(
            missing_csv.is_empty(),
            "retired getter globals missing from _G for {profile:?}: {missing_csv}"
        );
    }

    #[cfg(feature = "client-wrath")]
    #[test]
    fn wrath_retired_getters_exist_in_global_environment() {
        assert_retired_classic_getters_exist(ClientProfile::Wrath);
    }

    #[cfg(feature = "client-mists")]
    #[test]
    fn mists_retired_getters_exist_in_global_environment() {
        assert_retired_classic_getters_exist(ClientProfile::Mists);
    }

    #[cfg(feature = "client-era")]
    #[test]
    fn era_retired_getters_exist_in_global_environment() {
        assert_retired_classic_getters_exist(ClientProfile::Era);
    }

    #[cfg(feature = "client-anniversary")]
    #[test]
    fn anniversary_retired_getters_exist_in_global_environment() {
        assert_retired_classic_getters_exist(ClientProfile::Anniversary);
    }

    #[cfg(feature = "client-wowforever")]
    #[test]
    fn wowforever_tagged_unit_globals_exist_in_global_environment() {
        assert_registered_globals_exist(ClientProfile::WowForever);
    }
}
