use super::{WowLuaEnv, env, setup_texture};

// ============================================================================
// Mask textures
// ============================================================================

#[test]
fn test_add_and_remove_mask_texture() {
    let env = env();
    let (added, removed): (i32, i32) = env
        .eval(
            r#"
        local f = CreateFrame("Frame", nil, UIParent)
        local tex = f:CreateTexture(nil, "BACKGROUND")
        local mask = f:CreateMaskTexture(nil, "BACKGROUND")
        tex:AddMaskTexture(mask)
        local a = tex:GetNumMaskTextures()
        tex:RemoveMaskTexture(mask)
        return a, tex:GetNumMaskTextures()
    "#,
        )
        .unwrap();
    assert_eq!(added, 1);
    assert_eq!(removed, 0);
}

#[test]
fn test_add_mask_texture_no_duplicates() {
    let env = env();
    let count: i32 = env
        .eval(
            r#"
        local f = CreateFrame("Frame", nil, UIParent)
        local tex = f:CreateTexture(nil, "BACKGROUND")
        local mask = f:CreateMaskTexture(nil, "BACKGROUND")
        tex:AddMaskTexture(mask); tex:AddMaskTexture(mask)
        return tex:GetNumMaskTextures()
    "#,
        )
        .unwrap();
    assert_eq!(count, 1);
}

/// VERIFIED (clean-room 136, 188): the count is checked before a duplicate, and
/// hidden masks count.
#[test]
fn test_fourth_mask_texture_is_a_lua_error() {
    let env = env();
    env.exec(
        r#"
        local f = CreateFrame("Frame", nil, UIParent)
        local tex = f:CreateTexture(nil, "BACKGROUND")
        local masks = {}
        for index = 1, 4 do
            masks[index] = f:CreateMaskTexture(nil, "BACKGROUND")
        end
        masks[1]:Hide()
        for index = 1, 3 do
            assert(select('#', tex:AddMaskTexture(masks[index])) == 0)
        end
        for _, mask in ipairs({ masks[4], masks[1] }) do
            local ok, message = pcall(tex.AddMaskTexture, tex, mask)
            assert(not ok)
            assert(message:find("maximum number of mask textures (3)", 1, true), message)
        end
        assert(tex:GetNumMaskTextures() == 3)
    "#,
    )
    .unwrap();
}

/// VERIFIED (clean-room 456): the mask of `SetMask` is not in the list of `AddMaskTexture`.
#[test]
fn the_own_mask_takes_no_place_of_an_added_mask() {
    let env = env();
    env.exec(
        r#"
        local f = CreateFrame("Frame", nil, UIParent)
        for _, before in ipairs({ true, false }) do
            local tex = f:CreateTexture()
            local function own() tex:SetMask("Interface\\CharacterFrame\\TempPortraitAlphaMask") end
            if before then own() end
            for _ = 1, 3 do tex:AddMaskTexture(f:CreateMaskTexture()) end
            if not before then own() end
            assert(tex:GetNumMaskTextures() == 3)
            local ok, message = pcall(tex.AddMaskTexture, tex, f:CreateMaskTexture())
            assert(not ok and message:find("maximum number of mask textures (3)", 1, true), message)
        end
    "#,
    )
    .unwrap();
}

#[test]
fn test_named_mask_texture_publishes_global() {
    let env = env();
    let published: bool = env
        .eval(
            r#"
        local f = CreateFrame("Frame", nil, UIParent)
        local mask = f:CreateMaskTexture("NamedMaskTextureGlobal", "BACKGROUND")
        return NamedMaskTextureGlobal == mask
    "#,
        )
        .unwrap();

    assert!(
        published,
        "named MaskTexture regions should publish globals"
    );
}

#[test]
fn test_get_mask_texture_nil() {
    let env = env();
    let (_, tex) = setup_texture(&env, "MaskNil");
    let is_nil: bool = env
        .eval(&format!("return {tex}:GetMaskTexture(1) == nil"))
        .unwrap();
    assert!(is_nil);
}

#[test]
fn test_set_mask_creates_mask_texture() {
    let env = env();
    let (_, tex) = setup_texture(&env, "SetMask");
    env.exec(&format!(
        r#"{tex}:SetMask("Interface\\CharacterFrame\\TempPortraitAlphaMask")"#
    ))
    .unwrap();

    assert_eq!(drawn_masks(&env, &tex), 1);
    let state = env.state().borrow();
    let mask = state.widgets.get(own_mask(&state.widgets, &tex)).unwrap();
    assert_eq!(
        mask.texture.as_deref(),
        Some("Interface\\CharacterFrame\\TempPortraitAlphaMask")
    );
}

/// The object that draws the mask of `SetMask`. Lua does not see it.
fn own_mask(widgets: &wow_ui_sim::widget::WidgetRegistry, texture: &str) -> u64 {
    let id = widgets.get_id_by_name(texture).unwrap();
    widgets.get(id).unwrap().own_mask.unwrap()
}

/// The number of masks that cut the texture, with the one of `SetMask`.
fn drawn_masks(env: &WowLuaEnv, texture: &str) -> usize {
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name(texture).unwrap();
    state.widgets.get(id).unwrap().mask_textures.len()
}

/// Clean-room answers 453, part A, and 456, part 1: no getter shows the own mask.
#[test]
fn set_mask_changes_only_the_own_mask() {
    let env = env();
    let (frame, tex) = setup_texture(&env, "OwnMask");
    env.exec(&format!(
        r##"
        local tex, file = {tex}, "Interface\\CharacterFrame\\TempPortraitAlphaMask"
        local added = {frame}:CreateMaskTexture()
        tex:AddMaskTexture(added)
        local function assertOnlyAdded(message)
            assert(tex:GetNumMaskTextures() == 1 and tex:GetMaskTexture(1) == added, message)
            assert(tex:GetMaskTexture(2) == nil, message)
            assert({frame}:GetNumRegions() == 2 and select("#", {frame}:GetRegions()) == 2, message)
        end
        tex:SetMask(file)
        tex:SetMask(file)
        assertOnlyAdded("SetMask")
        local function refused(ok, message)
            assert(not ok and message:find("Usage: self:SetMask(file)", 1, true), message)
        end
        refused(pcall(tex.SetMask, tex))
        refused(pcall(tex.SetMask, tex, nil))
        refused(pcall(tex.SetMask, tex, {{}}))
    "##
    ))
    .unwrap();
    assert_eq!(
        drawn_masks(&env, &tex),
        2,
        "a second call replaces the own mask, and an error changes nothing"
    );
    for missing in ["", r"Interface\\NoSuchFolder\\NoSuchMask"] {
        env.exec(&format!(
            r#"
            {tex}:SetMask("Interface\\CharacterFrame\\TempPortraitAlphaMask")
            {tex}:SetMask("{missing}")
            assert({tex}:GetNumMaskTextures() == 1 and {frame}:GetNumRegions() == 2)
        "#
        ))
        .unwrap();
        assert_eq!(drawn_masks(&env, &tex), 1, "{missing}");
    }
}

/// A mask file of an addon is not in the file list of the client.
#[test]
fn set_mask_takes_a_file_of_an_addon() {
    let env = env();
    let addon = tempfile::tempdir().unwrap();
    std::fs::create_dir(addon.path().join("MaskAddon")).unwrap();
    image::RgbaImage::from_pixel(8, 8, image::Rgba([255; 4]))
        .save(addon.path().join("MaskAddon/round.tga"))
        .unwrap();
    env.state().borrow_mut().addon_base_paths = vec![addon.path().to_path_buf()];
    let (_, tex) = setup_texture(&env, "AddonMask");
    for file in ["round", "round.tga"] {
        env.exec(&format!(
            r#"{tex}:SetMask("") {tex}:SetMask("Interface\\AddOns\\MaskAddon\\{file}")"#
        ))
        .unwrap();
        assert_eq!(drawn_masks(&env, &tex), 1, "{file}");
    }
}

#[test]
fn the_own_mask_has_the_place_of_its_texture() {
    let env = env();
    let (frame, tex) = setup_texture(&env, "MaskPlace");
    env.exec(&format!(
        r#"
        {frame}:SetSize(50, 50)
        {frame}:SetPoint("CENTER")
        {tex}:SetMask("Interface\\CharacterFrame\\TempPortraitAlphaMask")
        {tex}:ClearAllPoints()
        {tex}:SetPoint("TOPLEFT", {frame}, "TOPLEFT", 7, -9)
        {tex}:SetSize(20, 30)
    "#
    ))
    .unwrap();
    assert_mask_on_texture(&env, &tex);
    env.exec(&format!(
        r#"
        local other = CreateFrame("Frame", nil, UIParent)
        other:SetSize(50, 50)
        other:SetPoint("CENTER")
        {frame}:Hide()
        {tex}:SetParent(other)
        {tex}:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 40, -50)
        assert(other:GetNumRegions() == 1)
    "#
    ))
    .unwrap();
    assert_mask_on_texture(&env, &tex);
}

fn assert_mask_on_texture(env: &WowLuaEnv, texture: &str) {
    let mut state = env.state().borrow_mut();
    state.ensure_layout_rects();
    let id = state.widgets.get_id_by_name(texture).unwrap();
    let texture = state.widgets.get(id).unwrap();
    let mask = state.widgets.get(texture.own_mask.unwrap()).unwrap();
    assert_eq!(mask.parent_id, texture.parent_id);
    assert!(texture.placed_rect().is_some());
    assert_eq!(mask.placed_rect(), texture.placed_rect());
}

#[test]
fn only_an_own_mask_refuses_new_tex_coords() {
    let env = env();
    let (frame, tex) = setup_texture(&env, "MaskedCoords");
    env.exec(&format!(
        r#"
        local tex, file = {tex}, "Interface\\CharacterFrame\\TempPortraitAlphaMask"
        tex:AddMaskTexture({frame}:CreateMaskTexture())
        tex:SetTexCoord(0, 0.5, 0, 1)
        tex:SetMask(file)
        local function refused(object, name, ...)
            local ok, message = pcall(object.SetTexCoord, object, ...)
            local expected = ":SetTextCoord(): Cannot set tex coords when texture has mask."
            assert(not ok and message == name .. expected, message)
        end
        refused(tex, tex:GetName() or "Texture", 0, 1, 0, 1)
        refused(tex, tex:GetName() or "Texture", 0, 0, 0, 1, 1, 0, 1, 1)
        refused(tex, tex:GetName() or "Texture", 0, 9e9, 0, 1)
        assert(select(5, tex:GetTexCoord()) == 0.5, "the coordinates stay")
        local named = {frame}:CreateTexture("NamedMaskedTexture")
        named:SetMask(file)
        refused(named, "NamedMaskedTexture", 0, 1, 0, 1)

        tex:SetTexture("Interface\\Buttons\\WHITE8X8")
        tex:SetRotation(1)
        tex:SetMask("")
        tex:SetTexCoord(0, 1, 0, 1)
        tex:SetMask(file)
        assert(select(5, tex:GetTexCoord()) == 1)
    "#
    ))
    .unwrap();
}

// ============================================================================
// SetPortraitToTexture
// ============================================================================

#[cfg(not(feature = "retail-12-0-0"))]
#[test]
#[cfg(not(modern_retail_api))]
fn test_set_portrait_to_texture_applies_circle_mask() {
    let env = env();
    let mask_count: i32 = env
        .eval(
            r#"
            local frame = CreateFrame("Frame", "PortraitMaskFrame", UIParent)
            local tex = frame:CreateTexture("PortraitMaskTex", "BORDER")
            SetPortraitToTexture(tex, "Interface\\Icons\\Ability_Mount_RidingHorse")
            return tex:GetNumMaskTextures()
            "#,
        )
        .unwrap();
    assert_eq!(
        mask_count, 1,
        "SetPortraitToTexture should apply a circular mask"
    );
}

#[cfg(not(feature = "retail-12-0-0"))]
#[test]
#[cfg(not(modern_retail_api))]
fn test_set_portrait_to_texture_no_double_mask() {
    let env = env();
    let count: i32 = env
        .eval(
            r#"
            local frame = CreateFrame("Frame", "PortraitNoDoubleFrame", UIParent)
            local tex = frame:CreateTexture("PortraitNoDoubleTex", "BORDER")
            SetPortraitToTexture(tex, "Interface\\Icons\\Ability_Mount_RidingHorse")
            SetPortraitToTexture(tex, "Interface\\Icons\\INV_Misc_QuestionMark")
            return tex:GetNumMaskTextures()
            "#,
        )
        .unwrap();
    assert_eq!(
        count, 1,
        "calling SetPortraitToTexture twice should not add a second mask"
    );
}

// ============================================================================
// SetDrawLayer / GetDrawLayer
// ============================================================================

#[test]
fn test_draw_layer_default() {
    let env = env();
    let (_, tex) = setup_texture(&env, "DL");
    let (layer, sublayer): (String, i32) =
        env.eval(&format!("return {tex}:GetDrawLayer()")).unwrap();
    assert_eq!(layer, "BACKGROUND");
    assert_eq!(sublayer, 0);
}

#[test]
fn test_set_draw_layer_no_error() {
    let env = env();
    let (_, tex) = setup_texture(&env, "DLSet");
    env.exec(&format!(
        r#"{tex}:SetDrawLayer("OVERLAY", 2); {tex}:SetDrawLayer("BORDER")"#
    ))
    .unwrap();
}

// ============================================================================
// SetGradient / SetCenterColor stubs
// ============================================================================

#[test]
fn test_set_gradient_no_error() {
    let env = env();
    let (_, tex) = setup_texture(&env, "Grad");
    env.exec(&format!(
        r#"{tex}:SetGradient("HORIZONTAL", {{r=1, g=0, b=0, a=1}}, {{r=0, g=0, b=1, a=1}})"#
    ))
    .unwrap();
}

#[cfg(feature = "client-wrath")]
#[test]
fn test_set_center_color_no_error() {
    let env = env();
    let (_, tex) = setup_texture(&env, "Center");
    env.exec(&format!("{tex}:SetCenterColor(1, 0, 0, 1)"))
        .unwrap();
}

// ============================================================================
// SetAtlas with useAtlasSize
// ============================================================================

#[test]
fn test_set_atlas_use_atlas_size() {
    let env = env();
    let (_, tex) = setup_texture(&env, "AtlasSize");
    env.exec(&format!(r#"{tex}:SetAtlas("checkbox-minimal", true)"#))
        .unwrap();

    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name(&tex).unwrap();
    let widget = state.widgets.get(id).unwrap();
    assert!(
        widget.width > 0.0 || widget.height > 0.0,
        "useAtlasSize=true should set non-zero dimensions from atlas"
    );
}
