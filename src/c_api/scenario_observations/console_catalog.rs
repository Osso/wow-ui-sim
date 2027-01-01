pub(super) use sim_system::c_api::scenario_observations::console_catalog::register;
pub(super) use sim_system::c_api::scenario_observations::console_catalog::supply;
#[cfg(test)]
#[test]
fn console_collection_catalog_shares_tag_and_id_lookup() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.SetConsoleCollectionCatalog('{"collections":{"1":{"name":"First Collection","tag":"first","elements":[{"collectionId":2},{"consoleScriptId":13}]},"2":{"name":"Second Collection","tag":"second","elements":[{"consoleScriptId":17}]}}}')
        local one,two = C_ConsoleScriptCollection.GetCollectionDataByID(1), C_ConsoleScriptCollection.GetCollectionDataByID(2)
        assert(one.ID == 1 and one.name == 'First Collection' and two.ID == 2 and two.name == 'Second Collection')
        assert(C_ConsoleScriptCollection.GetCollectionDataByTag('first').ID == 1)
        assert(C_ConsoleScriptCollection.GetCollectionDataByTag('second').name == 'Second Collection')
        local a,b = C_ConsoleScriptCollection.GetElements(1), C_ConsoleScriptCollection.GetElements(2)
        assert(#a == 2 and a[1].collectionID == 2 and a[1].consoleScriptID == nil and a[2].consoleScriptID == 13)
        assert(#b == 1 and b[1].consoleScriptID == 17 and b[1].collectionID == nil)
        one.name = 'Changed'; a[2].consoleScriptID = 999
        assert(C_ConsoleScriptCollection.GetCollectionDataByTag('first').name == 'First Collection')
        assert(C_ConsoleScriptCollection.GetElements(1)[2].consoleScriptID == 13)
        A_Admin.SetConsoleCollectionCatalog('{}')
        assert(C_ConsoleScriptCollection.GetCollectionDataByID(1) == nil)
        assert(C_ConsoleScriptCollection.GetCollectionDataByTag('first') == nil)
        assert(#C_ConsoleScriptCollection.GetElements(1) == 0)
    "#).unwrap();
}
