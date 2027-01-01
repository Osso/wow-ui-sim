/// Only declared, fully supplied fields. No Lua tables or caller-owned arrays are retained.
#[derive(Clone, Debug)]
pub struct PetInfo {
    pub numeric_fields: Vec<(&'static str, f64)>,
    pub text_fields: Vec<(&'static str, String)>,
    pub is_favorite: bool,
    pub is_exotic: bool,
    pub abilities: [Vec<f64>; 2],
}

impl PetInfo {
    pub fn slot(&self) -> u32 {
        self.numeric_fields
            .iter()
            .find(|(name, _)| *name == "slotID")
            .map_or(0, |(_, value)| *value as u32)
    }

    pub fn set_slot(&mut self, slot: u32) {
        if let Some((_, value)) = self
            .numeric_fields
            .iter_mut()
            .find(|(name, _)| *name == "slotID")
        {
            *value = f64::from(slot);
        }
    }

    #[cfg(feature = "retail-12-1-5")]
    pub fn number(&self) -> u32 {
        self.numeric_fields
            .iter()
            .find(|(key, _)| *key == "petNumber")
            .map_or(0, |(_, number)| *number as u32)
    }

    #[cfg(feature = "retail-12-1-5")]
    pub fn family(&self) -> &str {
        self.text_fields
            .iter()
            .find(|(key, _)| *key == "familyName")
            .map_or("", |(_, family)| family.as_str())
    }

    pub fn rename(&mut self, name: &str) {
        self.set_text("name", name);
    }

    fn set_text(&mut self, field: &str, text: &str) {
        if let Some((_, value)) = self.text_fields.iter_mut().find(|(key, _)| *key == field) {
            *value = text.to_owned();
        }
    }

    #[cfg(feature = "retail-12-1-5")]
    pub fn apply_spec(&mut self, spec: &super::pet_spec_infos::PetSpecInfo) {
        let Some((_, id)) = self
            .numeric_fields
            .iter_mut()
            .find(|(key, _)| *key == "specID")
        else {
            return;
        };
        if *id == spec.spec_id {
            return;
        }
        *id = spec.spec_id;
        self.set_text("specialization", &spec.specialization_name);
        self.abilities[1] = super::pet_spec_infos::spec_abilities(spec.spec_id);
    }

    #[cfg(any(feature = "client-wrath", classic_client_api))]
    pub fn number_field(&self, name: &str) -> f64 {
        let field = self.numeric_fields.iter().find(|(key, _)| *key == name);
        field.map_or(0.0, |(_, value)| *value)
    }

    #[cfg(any(feature = "client-wrath", classic_client_api))]
    pub fn text_field(&self, name: &str) -> &str {
        let field = self.text_fields.iter().find(|(key, _)| *key == name);
        field.map_or("", |(_, text)| text.as_str())
    }

    pub fn favorite(&self) -> bool {
        self.is_favorite
    }

    pub fn set_favorite(&mut self, favorite: bool) -> bool {
        let changed = self.is_favorite != favorite;
        self.is_favorite = favorite;
        changed
    }
}
