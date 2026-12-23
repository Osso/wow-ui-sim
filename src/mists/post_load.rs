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
    fn post_load_hides_duplicate_character_frame_title() {
        let env = WowLuaEnv::new().expect("env");
        env.exec(
            r#"
            CharacterFrame = CreateFrame("Frame", "CharacterFrame", UIParent)
            CharacterFrame.TitleText = CharacterFrame:CreateFontString("CharacterFrameDirectTitle")
            CharacterFrame.TitleText:Show()
            CharacterFrame.TitleContainer = CreateFrame("Frame", "CharacterFrameTitleContainer", CharacterFrame)
            CharacterFrame.TitleContainer.TitleText = CharacterFrame.TitleContainer:CreateFontString("CharacterFrameContainerTitle")
            CharacterFrame.TitleContainer.TitleText:Show()
            "#,
        )
        .expect("character title setup should run");

        super::apply(&env);

        let (direct_shown, container_shown): (bool, bool) = env
            .eval(
                r#"
                return CharacterFrame.TitleText:IsShown(),
                       CharacterFrame.TitleContainer.TitleText:IsShown()
                "#,
            )
            .expect("title visibility probe should run");
        assert!(
            direct_shown,
            "direct CharacterFrame title should remain visible"
        );
        assert!(
            !container_shown,
            "stale TitleContainer title should be hidden to avoid doubled panel titles"
        );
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
}
