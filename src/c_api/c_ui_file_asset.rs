pub(crate) use sim_system::c_api::c_ui_file_asset::register_c_ui_file_asset;
#[cfg(feature = "retail-12-0-7")]
pub(crate) use sim_system::c_api::c_ui_file_asset::register_loaded_addon_files;
#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn ui_file_asset_uses_limited_listfile_paths() {
        let env = WowLuaEnv::new().expect("env");
        #[cfg(feature = "retail-12-0-7")]
        env.state()
            .borrow_mut()
            .known_shipped_asset_ids
            .insert(136243);
        let result: String = env
            .eval(
                r#"
                if C_UIFileAsset.GetFileID(123) ~= 123 then return "numeric" end
                if C_UIFileAsset.GetFileID("Interface\\Icons\\Trade_Engineering.blp") ~= 136243 then return "path" end
                if C_UIFileAsset.IsKnownFile("Interface/Icons/Trade_Engineering.blp") ~= true then return "known" end
                if C_UIFileAsset.GetFileID("Interface/Unknown") ~= nil then return "unknown-id" end
                if C_UIFileAsset.IsKnownFile("Interface/Unknown") ~= false then return "unknown-known" end
                if C_UIFileAsset.IsLooseFile("Interface/Icons/Trade_Engineering.blp") ~= false then return "loose" end
                return "ok"
                "#,
            )
            .expect("probe should run");
        assert_eq!(result, "ok");
    }

    #[cfg(feature = "retail-12-0-7")]
    #[test]
    fn known_file_normalizes_paths_and_retries_blp() {
        assert_eq!(
            crate::limited_listfile::lookup_path("Interface/Icons/Trade_Engineering.tga"),
            None
        );
        assert_eq!(
            crate::limited_listfile::lookup_path("Interface/Icons/Trade_Engineering.blp"),
            Some(136243)
        );

        let env = WowLuaEnv::new().expect("env");
        env.state()
            .borrow_mut()
            .known_shipped_asset_ids
            .insert(136243);
        let result: String = env
            .eval(
                r#"
                if C_UIFileAsset.IsKnownFile("iNterFace\\iCons\\TRADE_Engineering.blp") ~= true then return "normalization" end
                if C_UIFileAsset.IsKnownFile("Interface/Icons/Trade_Engineering.tga") ~= true then return "blp-retry" end
                return "ok"
                "#,
            )
            .expect("queries should run");

        assert_eq!(result, "ok");
    }
}
