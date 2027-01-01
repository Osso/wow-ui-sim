use crate::xml;

pub struct CollectedTexture<'a> {
    pub texture: &'a xml::TextureXml,
    pub is_mask: bool,
    pub is_line: bool,
    pub draw_layer: String,
    pub sub_level: i32,
}

pub fn collected_texture_for<'a>(
    element: &'a xml::LayerElement,
    draw_layer: &str,
    sub_level: i32,
) -> Option<CollectedTexture<'a>> {
    let (texture, is_mask, is_line) = match element {
        xml::LayerElement::Texture(t) => (t, false, false),
        xml::LayerElement::Line(t) => (t, false, true),
        xml::LayerElement::MaskTexture(t) => (t, true, false),
        xml::LayerElement::FontString(_) | xml::LayerElement::VectorGraphics(_) => return None,
    };
    Some(CollectedTexture {
        texture,
        is_mask,
        is_line,
        draw_layer: draw_layer.to_string(),
        sub_level,
    })
}
