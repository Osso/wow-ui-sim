#[derive(Clone, Debug, Default)]
pub struct TalkingHeadAnimationInfo {
    pub animation_kit: Option<f64>,
    pub intro_animation: Option<f64>,
    pub loop_animation: Option<f64>,
    pub line_duration: Option<f64>,
}

#[derive(Clone, Debug, Default)]
pub struct TalkingHeadLine {
    pub display_info: f64,
    pub camera_id: f64,
    pub voiceover: Option<f64>,
    pub duration: f64,
    pub line_number: f64,
    pub number_of_lines: f64,
    pub name: String,
    pub text: String,
    pub is_new: bool,
    pub texture_kit: Option<String>,
    pub animation: TalkingHeadAnimationInfo,
}

#[derive(Debug, Default)]
pub struct TalkingHeadState {
    pub current_line: Option<TalkingHeadLine>,
    pub conversations_deferred: bool,
    pub ignored: bool,
}
