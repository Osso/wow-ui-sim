/// Accepted public request, recorded verbatim without synthesis or XML parsing.
#[derive(Clone, Debug, PartialEq)]
pub struct SpeakTextRequest {
    pub voice_id: f64,
    pub text: String,
    pub rate: f64,
    pub volume: f64,
    pub overlap: bool,
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[derive(Clone, Debug, PartialEq)]
pub struct CombatAudioAlertSpeakTextRequest {
    pub text: String,
    pub category: f64,
    pub allow_overlap: bool,
}
