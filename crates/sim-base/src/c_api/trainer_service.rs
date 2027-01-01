#[derive(Clone, Debug)]
pub struct TrainerState {
    pub services: Vec<TrainerService>,
    pub trainer_type: TrainerType,
    pub categorize_ui: bool,
    pub selected_service_index: Option<i32>,
    pub step_service_index: Option<i32>,
    pub tradeskill_rank: Option<(u32, u32, u32)>,
    pub show_available: bool,
    pub show_unavailable: bool,
    pub show_used: bool,
    /// Server text.
    pub greeting: String,
    /// The step of a quest line that the services need, and whether it is done.
    #[cfg(feature = "client-wrath")]
    pub step: Option<(String, bool)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrainerType {
    General,
    TalentsObsolete,
    Tradeskills,
    Pet,
}

#[cfg(ptr_forever_api)]
impl TrainerType {
    pub fn enum_value(self) -> f64 {
        match self {
            Self::General => 0.0,
            Self::TalentsObsolete => 1.0,
            Self::Tradeskills => 2.0,
            Self::Pet => 3.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct TrainerService {
    pub spell_id: u32,
    pub name: String,
    pub sub_text: String,
    pub service_type: TrainerServiceType,
    pub icon: u32,
    pub cost: u64,
    pub required_level: Option<u32>,
    pub required_skill: Option<TrainerSkillRequirement>,
    pub ability_requirements: Vec<TrainerAbilityRequirement>,
    pub is_profession: bool,
    /// Forever `GetTrainerServiceInfo` sixth return; absent rows publish nil.
    #[cfg(ptr_forever_api)]
    pub category: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrainerServiceType {
    Available,
    Unavailable,
    Used,
}

impl Default for TrainerState {
    fn default() -> Self {
        // INFERRED for the generic class trainer; native behavior is pending R88cb.
        Self {
            services: Vec::new(),
            trainer_type: TrainerType::General,
            categorize_ui: false,
            selected_service_index: None,
            step_service_index: None,
            tradeskill_rank: None,
            show_available: true,
            show_unavailable: true,
            show_used: false,
            greeting: "Hello! Ready for some training?".to_owned(),
            #[cfg(feature = "client-wrath")]
            step: None,
        }
    }
}

impl TrainerState {
    /// Service indexes are one-based over the currently enabled type filters.
    pub fn service_at(&self, index: i32) -> Option<&TrainerService> {
        let visible_index = usize::try_from(index.checked_sub(1)?).ok()?;
        self.services
            .iter()
            .filter(|service| self.service_is_visible(service))
            .nth(visible_index)
    }

    pub fn visible_service_count(&self) -> usize {
        self.services
            .iter()
            .filter(|service| self.service_is_visible(service))
            .count()
    }

    fn service_is_visible(&self, service: &TrainerService) -> bool {
        match service.service_type {
            TrainerServiceType::Available => self.show_available,
            TrainerServiceType::Unavailable => self.show_unavailable,
            TrainerServiceType::Used => self.show_used,
        }
    }
}

impl TrainerServiceType {
    pub fn as_lua_value(&self) -> &'static str {
        match self {
            Self::Available => "available",
            Self::Unavailable => "unavailable",
            Self::Used => "used",
        }
    }
}

#[derive(Clone, Debug)]
pub struct TrainerSkillRequirement {
    pub name: String,
    pub rank: u32,
    pub met: bool,
}

#[derive(Clone, Debug)]
pub struct TrainerAbilityRequirement {
    pub name: String,
    pub met: bool,
}
