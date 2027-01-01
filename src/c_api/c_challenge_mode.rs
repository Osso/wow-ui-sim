pub use sim_base::c_api::c_challenge_mode::ChallengeCompletionInfo;
pub use sim_base::c_api::c_challenge_mode::ChallengeCompletionMember;
pub use sim_base::c_api::c_challenge_mode::KeystoneLocation;
pub use sim_base::c_api::c_challenge_mode::KeystoneState;
#[cfg(feature = "retail-12-0-0")]
pub(crate) use sim_social::c_api::c_challenge_mode::register;
pub(crate) use sim_social::c_api::c_challenge_mode::register_admin;
