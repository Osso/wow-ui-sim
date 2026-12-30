use super::Color;

const WHITE: Color = color(1.0, 1.0, 1.0, 1.0);
const GREEN: Color = color(0.0, 1.0, 0.0, 1.0);
const TRANSPARENT: Color = color(0.0, 0.0, 0.0, 0.0);
/// INFERRED: no stock file of Wrath gives a swipe texture, so its client draws a dark swipe itself.
const WRATH_SWIPE: Color = color(0.0, 0.0, 0.0, 0.62);

const fn color(r: f32, g: f32, b: f32, a: f32) -> Color {
    Color { r, g, b, a }
}

/// What a layer of a Cooldown draws, tinted or filled with the color of the layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CooldownSource {
    File(String),
    Color,
}

/// The swipe, the edge or the bling of a Cooldown. Without a source it draws nothing
/// (clean-room answer 519).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CooldownLayer {
    pub source: Option<CooldownSource>,
    pub color: Color,
}

impl CooldownLayer {
    /// The layer of a new Cooldown.
    pub(crate) const fn new() -> Self {
        let color = if cfg!(modern_retail_api) {
            WHITE
        } else {
            TRANSPARENT
        };
        Self {
            source: None,
            color,
        }
    }

    pub(crate) const fn new_swipe() -> Self {
        if cfg!(feature = "client-wrath") {
            return Self {
                source: Some(CooldownSource::Color),
                color: WRATH_SWIPE,
            };
        }
        Self::new()
    }

    /// Apply one XML element: a color without a file replaces the file before it.
    pub(crate) fn apply_element(&mut self, file: Option<String>, color: Option<Color>) {
        if !cfg!(modern_retail_api) {
            let unset = if file.is_some() { WHITE } else { GREEN };
            self.color = color.unwrap_or(unset);
            self.source = Some(file.map_or(CooldownSource::Color, CooldownSource::File));
            return;
        }
        if let Some(color) = color {
            self.color = color;
            self.source = Some(CooldownSource::Color);
        }
        if let Some(file) = file {
            self.source = Some(CooldownSource::File(file));
        }
    }

    /// Apply a Lua `Set...Texture` call: without color arguments the color stays.
    pub(crate) fn set_file(&mut self, file: Option<String>, color: Option<Color>) {
        let fallback = (!cfg!(modern_retail_api)).then_some(CooldownSource::Color);
        self.source = file.map(CooldownSource::File).or(fallback);
        if let Some(color) = color {
            self.color = color;
        }
    }
}
