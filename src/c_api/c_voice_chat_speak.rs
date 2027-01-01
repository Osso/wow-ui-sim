#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use sim_base::c_api::c_voice_chat_speak::CombatAudioAlertSpeakTextRequest;
pub use sim_base::c_api::c_voice_chat_speak::SpeakTextRequest;
pub(crate) use sim_social::c_api::c_voice_chat_speak::register;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_social::c_api::c_voice_chat_speak::register_combat_audio_alert;
