use super::{env, setup_texture};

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
    let (mask_count, mask_path): (i32, String) = env
        .eval(&format!(
            r#"
        {tex}:SetMask("Interface\\CharacterFrame\\TempPortraitAlphaMask")
        local mask = {tex}:GetMaskTexture(1)
        return {tex}:GetNumMaskTextures(), mask and mask:GetTexture() or ""
    "#
        ))
        .unwrap();

    assert_eq!(mask_count, 1);
    assert_eq!(
        mask_path,
        "Interface\\CharacterFrame\\TempPortraitAlphaMask"
    );
}

// Clean-room answer 453, part A.
#[test]
fn set_mask_changes_only_the_own_mask() {
    let env = env();
    let (frame, tex) = setup_texture(&env, "OwnMask");
    env.exec(&format!(
        r#"
        local tex, file = {tex}, "Interface\\CharacterFrame\\TempPortraitAlphaMask"
        local added = {frame}:CreateMaskTexture()
        tex:AddMaskTexture(added)
        tex:SetMask(file)
        tex:SetMask(file)
        assert(tex:GetNumMaskTextures() == 2, "a second call replaces the own mask")
        local function refused(ok, message)
            assert(not ok and message:find("Usage: self:SetMask(file)", 1, true), message)
        end
        refused(pcall(tex.SetMask, tex))
        refused(pcall(tex.SetMask, tex, nil))
        refused(pcall(tex.SetMask, tex, {{}}))
        assert(tex:GetNumMaskTextures() == 2, "an error changes nothing")
        for _, missing in ipairs({{"", "Interface\\NoSuchFolder\\NoSuchMask"}}) do
            tex:SetMask(file)
            tex:SetMask(missing)
            assert(tex:GetNumMaskTextures() == 1 and tex:GetMaskTexture(1) == added, missing)
        end
    "#
    ))
    .unwrap();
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
    env.exec(&format!(
        r#"
        for _, file in ipairs({{"round", "round.tga"}}) do
            {tex}:SetMask("")
            {tex}:SetMask("Interface\\AddOns\\MaskAddon\\" .. file)
            assert({tex}:GetNumMaskTextures() == 1, file)
        end
    "#
    ))
    .unwrap();
}

#[test]
fn the_own_mask_has_the_place_of_its_texture() {
    let env = env();
    let (frame, tex) = setup_texture(&env, "MaskPlace");
    env.exec(&format!(
        r#"
        {tex}:SetMask("Interface\\CharacterFrame\\TempPortraitAlphaMask")
        {tex}:ClearAllPoints()
        {tex}:SetPoint("TOPLEFT", {frame}, "TOPLEFT", 7, -9)
        {tex}:SetSize(20, 30)
        local mask = {tex}:GetMaskTexture(1)
        assert(mask:GetLeft() == {tex}:GetLeft() and mask:GetTop() == {tex}:GetTop())
        assert(mask:GetWidth() == 20 and mask:GetHeight() == 30)
        local other = CreateFrame("Frame", nil, UIParent)
        {frame}:Hide()
        {tex}:SetParent(other)
        {tex}:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 40, -50)
        assert(mask:GetParent() == other, "the own mask goes with its texture")
        assert(mask:GetLeft() == {tex}:GetLeft() and mask:GetTop() == {tex}:GetTop())
    "#
    ))
    .unwrap();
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
