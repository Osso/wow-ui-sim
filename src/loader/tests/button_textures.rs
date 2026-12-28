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
            <Texture parentKey="Icon" inherits="MaskedIconTemplate" file="Interface\Buttons\WHITE8X8"/>
            <Texture parentKey="Plain" file="Interface\Buttons\WHITE8X8"/>
        </Layer></Layers></Frame>
        </Ui>"#,
    );
    t.env
        .exec(
            r#"
        local icon, plain = MaskAttributeFrame.Icon, MaskAttributeFrame.Plain
        assert(icon:GetNumMaskTextures() == 1 and plain:GetNumMaskTextures() == 0)
        assert(select(5, icon:GetTexCoord()) == 0.5)
        assert(not pcall(icon.SetTexCoord, icon, 0, 1, 0, 1))
    "#,
        )
        .unwrap();
}
