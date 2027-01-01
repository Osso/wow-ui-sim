#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_housing::c_api::c_transmog_collection::register_filter_aggregates;
#[cfg(modern_retail_api)]
pub(crate) use sim_housing::c_api::c_transmog_collection::set_inspect_transmog;
mod illusion_info;
pub use illusion_info::IllusionInfo;

mod appearance_source_info;
pub(crate) mod appearance_sources;
pub use appearance_source_info::AppearanceSourceInfo;
#[cfg(all(
    any(feature = "retail-12-0-5", feature = "client-wowforever"),
    feature = "retail-12-0-5"
))]
pub(crate) use appearance_source_info::read_source_info;

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn all_collection_filters_update_individual_controls() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        C_TransmogCollection.SetCollectedShown(false)
        C_TransmogCollection.SetUncollectedShown(true)
        C_TransmogCollection.SetAllCollectionTypeFilters(true)
        assert(C_TransmogCollection.GetCollectedShown())
        assert(C_TransmogCollection.GetUncollectedShown())
        assert(C_TransmogCollection.AreAllCollectionTypeFiltersChecked())
        C_TransmogCollection.SetAllCollectionTypeFilters(false)
        assert(not C_TransmogCollection.GetCollectedShown())
        assert(not C_TransmogCollection.GetUncollectedShown())
        assert(not C_TransmogCollection.AreAllCollectionTypeFiltersChecked())
    "#,
        )
        .unwrap();
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn aggregate_filters_follow_existing_individual_controls() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        C_TransmogCollection.SetCollectedShown(true)
        C_TransmogCollection.SetUncollectedShown(true)
        assert(C_TransmogCollection.AreAllCollectionTypeFiltersChecked())
        C_TransmogCollection.SetCollectedShown(false)
        assert(not C_TransmogCollection.AreAllCollectionTypeFiltersChecked())
        C_TransmogCollection.SetCollectedShown(true)
        C_TransmogCollection.SetUncollectedShown(false)
        assert(not C_TransmogCollection.AreAllCollectionTypeFiltersChecked())
        C_TransmogCollection.SetAllSourceTypeFilters(true)
        assert(C_TransmogCollection.AreAllSourceTypeFiltersChecked())
        C_TransmogCollection.SetSourceTypeFilter(3,false)
        assert(not C_TransmogCollection.AreAllSourceTypeFiltersChecked())
        C_TransmogCollection.SetSourceTypeFilter(3,true)
        assert(C_TransmogCollection.AreAllSourceTypeFiltersChecked())
    "#,
        )
        .unwrap();
}
