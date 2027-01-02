use super::*;

#[test]
fn test_xml_button_normal_texture_keeps_tex_coords() {
    let t = load_test_xml(
        "test-xml-button-normal-texture-texcoords",
        r#"<Ui>
            <Button name="ButtonTextureTexCoordsButton" parent="UIParent">
                <Size x="140" y="20"/>
                <NormalTexture setAllPoints="true" file="Interface\GuildFrame\GuildFrame">
                    <TexCoords left="0.36230469" right="0.38183594" top="0.95898438" bottom="0.99804688"/>
                </NormalTexture>
            </Button>
        </Ui>"#,
    );

    t.assert_lua_true(
        r#"
        return (function()
            local tex = ButtonTextureTexCoordsButton:GetNormalTexture()
            if not tex then return false end
            local leftTopX, leftTopY, leftBottomX, leftBottomY, rightTopX, rightTopY, rightBottomX, rightBottomY = tex:GetTexCoord()
            return math.abs(leftTopX - 0.36230469) < 0.00001
                and math.abs(leftTopY - 0.95898438) < 0.00001
                and math.abs(leftBottomX - 0.36230469) < 0.00001
                and math.abs(leftBottomY - 0.99804688) < 0.00001
                and math.abs(rightTopX - 0.38183594) < 0.00001
                and math.abs(rightTopY - 0.95898438) < 0.00001
                and math.abs(rightBottomX - 0.38183594) < 0.00001
                and math.abs(rightBottomY - 0.99804688) < 0.00001
        end)()
        "#,
        "XML NormalTexture TexCoords should be applied to the generated button texture child",
    );
}

/// `<Rect>` names one pair for each corner, as in the stock `ShadowOverlayTemplate`.
#[test]
fn a_rect_in_tex_coords_sets_all_corners() {
    let t = load_test_xml(
        "test-xml-tex-coords-rect",
        r#"<Ui>
            <Frame name="RectCornerTemplate" virtual="true">
                <Layers><Layer level="OVERLAY">
                    <Texture parentKey="Corner" file="Interface\Common\ShadowOverlay-Corner">
                        <TexCoords>
                            <Rect ULx="1" ULy="0" LLx="0.25" LLy="0" URx="1" URy="0.75" LRx="0" LRy="1"/>
                        </TexCoords>
                    </Texture>
                </Layer></Layers>
            </Frame>
            <Frame name="RectCornerFrame" parent="UIParent" inherits="RectCornerTemplate"/>
            <Button name="RectCornerButton" parent="UIParent">
                <NormalTexture file="Interface\Common\ShadowOverlay-Corner">
                    <TexCoords>
                        <Rect ULx="1" ULy="0" LLx="0.25" LLy="0" URx="1" URy="0.75" LRx="0" LRy="1"/>
                    </TexCoords>
                </NormalTexture>
            </Button>
        </Ui>"#,
    );

    t.assert_lua_true(
        r#"
        return (function()
            local expected = "1 0 0.25 0 1 0.75 0 1"
            local function corners(texture) return table.concat({ texture:GetTexCoord() }, " ") end
            return corners(RectCornerFrame.Corner) == expected
                and corners(RectCornerButton:GetNormalTexture()) == expected
        end)()
        "#,
        "the corners of <Rect> reach the texture in the order of SetTexCoord",
    );
}

/// Clean-room answer 453, part A: the XML attribute sets the own mask, and `<TexCoords>` does not
/// raise the error of `SetTexCoord`.
#[test]
fn the_mask_attribute_sets_the_own_mask() {
    let t = load_test_xml(
        "test-texture-mask-attribute",
        r#"<Ui>
        <Texture name="MaskedIconTemplate" virtual="true"
            mask="Interface\\CharacterFrame\\TempPortraitAlphaMask">
            <TexCoords left="0" right="0.5" top="0" bottom="1"/>
        </Texture>
        <Frame name="MaskAttributeFrame" parent="UIParent"><Layers><Layer>
            <Texture name="MaskedIcon" parentKey="Icon" inherits="MaskedIconTemplate" file="Interface\Buttons\WHITE8X8"/>
            <Texture name="PlainIcon" parentKey="Plain" file="Interface\Buttons\WHITE8X8"/>
        </Layer></Layers></Frame>
        </Ui>"#,
    );
    t.env
        .exec(
            r#"
        local icon = MaskAttributeFrame.Icon
        assert(icon:GetNumMaskTextures() == 0 and MaskAttributeFrame:GetNumRegions() == 2)
        assert(select(5, icon:GetTexCoord()) == 0.5)
        assert(not pcall(icon.SetTexCoord, icon, 0, 1, 0, 1))
    "#,
        )
        .unwrap();
    let state = t.env.state().borrow();
    for (name, masks) in [("MaskedIcon", 1), ("PlainIcon", 0)] {
        let id = state.widgets.get_id_by_name(name).unwrap();
        let texture = state.widgets.get(id).unwrap();
        assert_eq!(texture.mask_textures.len(), masks, "{name}");
    }
}
