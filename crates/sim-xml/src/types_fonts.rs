use serde::Deserialize;

/// Font definition.
#[derive(Debug, Deserialize, Default, Clone)]
pub struct FontXml {
    #[serde(rename = "@name")]
    pub name: Option<String>,
    #[serde(rename = "@inherits")]
    pub inherits: Option<String>,
    #[serde(rename = "@virtual")]
    pub is_virtual: Option<bool>,
    #[serde(rename = "@font")]
    pub font: Option<String>,
    #[serde(rename = "@height")]
    pub height: Option<f32>,
    /// `<FontHeight>` child, the form of the Wrath `FrameXML/Fonts.xml`.
    #[serde(rename = "FontHeight")]
    pub font_height: Option<crate::types_elements::FontHeightXml>,
    #[serde(rename = "@outline")]
    pub outline: Option<String>,
    #[serde(rename = "@spacing")]
    pub spacing: Option<f32>,
    #[serde(rename = "@monochrome")]
    pub monochrome: Option<bool>,
    /// The text size setting of the player scales this font.
    #[serde(rename = "@canBeUserScaled")]
    pub can_be_user_scaled: Option<bool>,
    #[serde(rename = "@justifyH")]
    pub justify_h: Option<String>,
    #[serde(rename = "@justifyV")]
    pub justify_v: Option<String>,
    /// `<Shadow>` child: offset and colour. Blizzard's shadowed system fonts
    /// (`SystemFont_Shadow_*`) carry it here, and every `GameFont*` inherits
    /// from one of them, so dropping it flattens nearly all UI text.
    #[serde(rename = "Shadow")]
    pub shadow: Option<crate::ShadowXml>,
    /// `<Color>` child: the text colour every FontString inheriting the font
    /// starts with. `GameFontNormal` and its small/large siblings carry
    /// `color="NORMAL_FONT_COLOR"`, the number fonts explicit r/g/b.
    #[serde(rename = "Color")]
    pub color: Option<crate::ColorXml>,
}

impl FontXml {
    /// Height that this element names: its `<FontHeight>` child, else its
    /// `height` attribute.
    pub fn xml_height(&self) -> Option<f32> {
        self.font_height
            .as_ref()
            .and_then(|font_height| font_height.value())
            .or(self.height)
    }

    /// `SetFont` flags that this element names.
    pub fn xml_font_flags(&self) -> Option<String> {
        xml_font_flags(self.outline.as_deref(), self.monochrome)
    }
}

/// The `SetFont` flags of the XML attributes `outline` and `monochrome`, or
/// `None` when the element has neither. XML says `NORMAL` and `THICK` where
/// scripts say `OUTLINE` and `THICKOUTLINE`.
pub(crate) fn xml_font_flags(outline: Option<&str>, monochrome: Option<bool>) -> Option<String> {
    if outline.is_none() && monochrome.is_none() {
        return None;
    }
    let outline = match outline.map(str::to_ascii_uppercase).as_deref() {
        Some("NORMAL") => Some("OUTLINE"),
        Some("THICK") => Some("THICKOUTLINE"),
        _ => None,
    };
    let monochrome = (monochrome == Some(true)).then_some("MONOCHROME");
    let flags: Vec<&str> = outline.into_iter().chain(monochrome).collect();
    Some(flags.join(", "))
}

/// FontFamily definition - collection of fonts for different alphabets.
#[derive(Debug, Deserialize, Default, Clone)]
pub struct FontFamilyXml {
    #[serde(rename = "@name")]
    pub name: Option<String>,
    #[serde(rename = "@virtual")]
    pub is_virtual: Option<bool>,
    #[serde(rename = "Member", default)]
    pub members: Vec<FontFamilyMemberXml>,
}

#[derive(Debug, Deserialize, Default, Clone)]
pub struct FontFamilyMemberXml {
    #[serde(rename = "@alphabet")]
    pub alphabet: Option<String>,
    #[serde(rename = "Font")]
    pub font: Option<FontXml>,
}
