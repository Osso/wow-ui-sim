//! Mists post-load Lua workarounds — patches that wrap functions defined
//! by FrameXML / Blizzard_* addons.

const MISTS_POST_LOAD_LUA: &str = include_str!("post_load.lua");

pub fn apply(env: &crate::lua_api::WowLuaEnv) {
    let _ = env.exec(MISTS_POST_LOAD_LUA);
}

pub fn apply_for_runtime_addon_load(env: &crate::lua_api::LoaderEnv<'_>, addon_name: &str) {
    if matches!(
        addon_name,
        "Blizzard_CharacterFrame"
            | "Blizzard_Collections"
            | "Blizzard_MapCanvas"
            | "Blizzard_SharedMapDataProviders"
            | "Blizzard_TalentUI"
    ) {
        let _ = env.exec(MISTS_POST_LOAD_LUA);
    }
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn post_load_hides_auction_house_until_opened() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            AuctionHouseFrame = CreateFrame("Frame", "AuctionHouseFrame", UIParent)
            AuctionHouseFrame:Show()
            "#,
        )
        .expect("auction house setup should run");

        super::apply(&env);

        let shown: bool = env
            .eval("return AuctionHouseFrame:IsShown()")
            .expect("auction house visibility probe should run");
        assert!(!shown, "AuctionHouseFrame should not start open");
    }

    #[test]
    fn post_load_hides_legacy_watch_frame_when_objective_tracker_exists() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            ObjectiveTrackerFrame = CreateFrame("Frame", "ObjectiveTrackerFrame", UIParent)
            WatchFrame = CreateFrame("Frame", "WatchFrame", UIParent)
            WatchFrame:Show()
            function WatchFrame_Update()
                WatchFrame:Show()
                return "updated"
            end
            "#,
        )
        .expect("watch frame setup should run");

        super::apply(&env);

        let (hidden_after_apply, update_result, hidden_after_update): (bool, String, bool) = env
            .eval(
                r#"
                local hiddenAfterApply = not WatchFrame:IsShown()
                local updateResult = WatchFrame_Update()
                return hiddenAfterApply, updateResult, not WatchFrame:IsShown()
                "#,
            )
            .expect("watch frame visibility probe should run");

        assert!(hidden_after_apply, "WatchFrame should start hidden");
        assert_eq!(update_result, "updated");
        assert!(
            hidden_after_update,
            "WatchFrame_Update should not resurrect the legacy tracker"
        );
    }

    #[test]
    fn post_load_remembers_settings_categories_by_id_for_addons() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            Settings = {}
            local nextID = 0
            local Category = {}
            Category.__index = Category
            function Category:GetID() return self.ID end
            function Category:GetName() return self.name end
            function Category:CreateSubcategory(name)
              nextID = nextID + 1
              local subcategory = setmetatable({ ID = nextID, name = name, parent = self }, Category)
              return subcategory
            end
            function Settings.RegisterCanvasLayoutCategory(frame, name)
              nextID = nextID + 1
              return setmetatable({ ID = nextID, name = name }, Category), {}
            end
            function Settings.RegisterCanvasLayoutSubcategory(parentCategory, frame, name)
              return parentCategory:CreateSubcategory(name), {}
            end
            function Settings.RegisterAddOnCategory(category) end
            function Settings.GetCategory(categoryID) return nil end
            "#,
        )
        .expect("settings setup should run");

        super::apply(&env);

        let ok: bool = env
            .eval(
                r#"
                local category = Settings.RegisterCanvasLayoutCategory(CreateFrame("Frame"), "Probe")
                local id = category:GetID()
                Settings.RegisterAddOnCategory(category)
                local found = Settings.GetCategory(id)
                local subcategory = Settings.RegisterCanvasLayoutSubcategory(found, CreateFrame("Frame"), "Sub")
                return found == category and subcategory.parent == category
                "#,
            )
            .expect("settings category lookup probe should run");
        assert!(ok, "registered addon categories should resolve by ID");
    }

    #[test]
    fn settings_category_lookup_survives_runtime_surface_restore() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            Settings = {}
            local nextID = 0
            local Category = {}
            Category.__index = Category
            function Category:GetID() return self.ID end
            function Category:GetName() return self.name end
            function Settings.RegisterCanvasLayoutCategory(frame, name)
              nextID = nextID + 1
              return setmetatable({ ID = nextID, name = name }, Category), {}
            end
            function Settings.RegisterAddOnCategory(category) end
            function Settings.GetCategory(categoryID) return nil end
            "#,
        )
        .expect("settings setup should run");

        super::apply(&env);
        env.restore_post_cleanup_globals();

        let ok: bool = env
            .eval(
                r#"
                local category = Settings.RegisterCanvasLayoutCategory(CreateFrame("Frame"), "Probe")
                local id = category:GetID()
                Settings.RegisterAddOnCategory(category)
                return Settings.GetCategory(id) == category
                "#,
            )
            .expect("settings category lookup probe should run");
        assert!(
            ok,
            "runtime surface restore should not replace the Mists Settings.GetCategory wrapper"
        );
    }

    #[test]
    fn post_load_hides_registered_settings_canvas_layouts() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            Settings = {}
            local nextID = 0
            local Category = {}
            Category.__index = Category
            function Category:GetID() return self.ID end
            function Category:GetName() return self.name end
            function Category:CreateSubcategory(name)
              nextID = nextID + 1
              return setmetatable({ ID = nextID, name = name }, Category)
            end
            local function createLayout(frame)
              return { GetFrame = function() return frame end }
            end
            function Settings.RegisterCanvasLayoutCategory(frame, name)
              nextID = nextID + 1
              return setmetatable({ ID = nextID, name = name }, Category), createLayout(frame)
            end
            function Settings.RegisterCanvasLayoutSubcategory(parentCategory, frame, name)
              return parentCategory:CreateSubcategory(name), createLayout(frame)
            end
            function Settings.RegisterAddOnCategory(category) end
            function Settings.GetCategory(categoryID) return nil end
            "#,
        )
        .expect("settings setup should run");

        super::apply(&env);

        let (main_hidden, sub_hidden): (bool, bool) = env
            .eval(
                r#"
                local mainFrame = CreateFrame("Frame", "SettingsMainCanvasProbe", UIParent)
                local subFrame = CreateFrame("Frame", "SettingsSubCanvasProbe", UIParent)
                mainFrame:Show()
                subFrame:Show()
                local category = Settings.RegisterCanvasLayoutCategory(mainFrame, "Probe")
                local subcategory = Settings.RegisterCanvasLayoutSubcategory(category, subFrame, "Sub")
                return not mainFrame:IsShown(), not subFrame:IsShown()
                "#,
            )
            .expect("settings layout visibility probe should run");

        assert!(
            main_hidden,
            "registered settings canvas category frames should start hidden"
        );
        assert!(
            sub_hidden,
            "registered settings canvas subcategory frames should start hidden"
        );
    }

    #[test]
    fn post_load_supplies_world_map_panel_position_defaults() {
        let env = WowLuaEnv::new().expect("env");

        super::apply(&env);

        let (update_kind, maximize_kind, restore_kind): (String, String, String) = env
            .eval(
                r#"
                return type(UpdateUIPanelPositions), type(MaximizeUIPanel), type(RestoreUIPanelArea)
                "#,
            )
            .expect("panel position default probe should run");

        assert_eq!(update_kind, "function");
        assert_eq!(maximize_kind, "function");
        assert_eq!(restore_kind, "function");
    }

    #[test]
    fn post_load_supplies_fog_of_war_frame_mixin() {
        let env = WowLuaEnv::new().expect("env");

        super::apply(&env);

        let (mixin_kind, on_load_kind, try_find_kind): (String, String, String) = env
            .eval(
                r#"
                return type(FogOfWarFrameMixin),
                       type(FogOfWarFrameMixin.OnLoad),
                       type(FogOfWarFrameMixin.TryFindingBestFogOfWarID)
                "#,
            )
            .expect("fog of war mixin probe should run");

        assert_eq!(mixin_kind, "table");
        assert_eq!(on_load_kind, "function");
        assert_eq!(try_find_kind, "function");
    }

    #[test]
    fn post_load_adds_world_map_level_dropdown_header() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            WorldMapFrame = CreateFrame("Frame", "WorldMapFrame", UIParent)
            WorldMapFrame.WorldMapLevelDropDown = CreateFrame("Frame", nil, WorldMapFrame)
            "#,
        )
        .expect("world map fixture should run");

        super::apply(&env);

        let header_kind: String = env
            .eval("return type(WorldMapFrame.WorldMapLevelDropDown.header)")
            .expect("world map header probe should run");

        assert_eq!(header_kind, "table");
    }

    #[test]
    fn post_load_disables_blizzmove_startup_frame_scan() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            BlizzMove = {}
            function BlizzMove:ProcessFrames(addOnName)
              rawset(_G, "__blizzmove_processed", addOnName)
            end
            "#,
        )
        .expect("blizzmove setup should run");

        super::apply(&env);
        env.exec("BlizzMove:ProcessFrames('Blizzard_UIParent')")
            .expect("wrapped ProcessFrames should run");

        let processed: Option<String> = env
            .eval("return rawget(_G, '__blizzmove_processed')")
            .expect("blizzmove probe should run");
        assert_eq!(
            processed, None,
            "Mists startup should not let BlizzMove recursively scan simulator frame geometry"
        );
    }

    #[test]
    fn post_load_hides_inactive_pvp_ready_dialog() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            PVPReadyDialog = CreateFrame("Frame", "PVPReadyDialog", UIParent)
            PVPReadyDialog:Show()
            "#,
        )
        .expect("dialog setup should run");

        super::apply(&env);

        let shown: bool = env
            .eval("return PVPReadyDialog:IsShown()")
            .expect("visibility probe should run");
        assert!(!shown, "inactive PVPReadyDialog should not show at startup");
    }

    #[test]
    fn post_load_initializes_absent_pet_character_tab() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            CharacterFrame = CreateFrame("Frame", "CharacterFrame", UIParent)
            CharacterFrameTab2 = CreateFrame("Button", "CharacterFrameTab2", CharacterFrame)
            CharacterFrameTab2:Show()
            CharacterFrameTab3 = CreateFrame("Button", "CharacterFrameTab3", CharacterFrame)
            PetPaperDollFrame = CreateFrame("Frame", "PetPaperDollFrame", CharacterFrame)
            PetPaperDollFrame.hidden = nil

            function HasPetUI()
                return false, false
            end

            function PetPaperDollFrame_UpdateIsAvailable()
                if not HasPetUI() then
                    PetPaperDollFrame.hidden = true
                    CharacterFrameTab2:Hide()
                    CharacterFrameTab3:SetPoint("LEFT", "CharacterFrameTab2", "LEFT", 0, 0)
                else
                    PetPaperDollFrame.hidden = false
                    CharacterFrameTab2:Show()
                    CharacterFrameTab3:SetPoint("LEFT", "CharacterFrameTab2", "RIGHT", -16, 0)
                end
            end
            "#,
        )
        .expect("character pet tab setup should run");

        super::apply(&env);

        let (hidden, tab_shown): (bool, bool) = env
            .eval("return PetPaperDollFrame.hidden == true, CharacterFrameTab2:IsShown()")
            .expect("pet availability probe should run");
        assert!(hidden, "absent pet UI should mark PetPaperDollFrame hidden");
        assert!(!tab_shown, "absent pet UI should hide CharacterFrameTab2");
    }

    #[test]
    fn post_load_keeps_main_backpack_slot_normal_textures_after_update() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            ContainerFrame1 = CreateFrame("Frame", "ContainerFrame1", UIParent)
            ContainerFrame1:SetID(0)
            ContainerFrame1.size = 2
            ContainerFrame1Item1 = CreateFrame("Button", "ContainerFrame1Item1", ContainerFrame1)
            ContainerFrame1Item1:SetNormalTexture("Interface\\Buttons\\UI-Quickslot2")
            ContainerFrame1Item2 = CreateFrame("Button", "ContainerFrame1Item2", ContainerFrame1)
            ContainerFrame1Item2:SetNormalTexture("Interface\\Buttons\\UI-Quickslot2")

            ContainerFrame2 = CreateFrame("Frame", "ContainerFrame2", UIParent)
            ContainerFrame2:SetID(1)
            ContainerFrame2.size = 1
            ContainerFrame2Item1 = CreateFrame("Button", "ContainerFrame2Item1", ContainerFrame2)
            ContainerFrame2Item1:SetNormalTexture("Interface\\Buttons\\UI-Quickslot2")

            function ContainerFrame_Update(frame)
              rawset(_G, "__mists_test_last_updated_container", frame:GetName())
            end
            "#,
        )
        .expect("container setup should run");

        super::apply(&env);
        env.exec(
            r#"
            ContainerFrame_Update(ContainerFrame1)
            ContainerFrame_Update(ContainerFrame2)
            "#,
        )
        .expect("wrapped container updates should run");

        let (backpack_kept, other_bag_kept, original_called): (bool, bool, bool) = env
            .eval(
                r#"
                return ContainerFrame1Item1:GetNormalTexture():GetTexture() ~= nil
                   and ContainerFrame1Item2:GetNormalTexture():GetTexture() ~= nil,
                   ContainerFrame2Item1:GetNormalTexture():GetTexture() ~= nil,
                   __mists_test_last_updated_container == "ContainerFrame2"
                "#,
            )
            .expect("normal texture probe should run");
        assert!(
            backpack_kept,
            "main backpack item buttons should keep their authored Mists quickslot normal art"
        );
        assert!(
            other_bag_kept,
            "non-backpack bag item buttons should keep their normal texture"
        );
        assert!(
            original_called,
            "ContainerFrame_Update wrapper should call through"
        );
    }

    #[test]
    fn post_load_aura_util_for_each_aura_preserves_packed_and_tuple_callbacks() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            AuraUtil = {}
            function UnitAura(_unitToken, index, _filter)
              if index == 1 then
                return "Blessing of Kings", 135995, 0, nil, 0, 0, "player",
                  false, false, 20217, true, false, true, false, 1
              end
            end
            "#,
        )
        .expect("aura setup should run");

        super::apply(&env);

        let result: (String, i32, String) = env
            .eval(
                r#"
                local packedType, packedSpellID, tupleName
                AuraUtil.ForEachAura("player", "HELPFUL", 5, function(auraData)
                  packedType = type(auraData)
                  packedSpellID = auraData.spellId
                  return true
                end, true)
                AuraUtil.ForEachAura("player", "HELPFUL", 5, function(name)
                  tupleName = name
                  return true
                end)
                return packedType, packedSpellID, tupleName
                "#,
            )
            .expect("patched ForEachAura should run");

        assert_eq!(
            result,
            ("table".to_string(), 20217, "Blessing of Kings".to_string()),
            "Mists ForEachAura wrapper must preserve packed aura callbacks while keeping tuple compatibility"
        );
    }
}
