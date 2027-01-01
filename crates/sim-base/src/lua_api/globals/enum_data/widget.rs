//! UI Widget, Character, Store, and Animation enum data.

#[cfg(feature = "forbidden-aspects")]
use super::EnumDef;

#[cfg(feature = "forbidden-aspects")]
pub const FORBIDDEN_ASPECT: EnumDef = (
    "ForbiddenAspect",
    &[
        ("SetToDefaults", 1),
        ("ScriptBindings", 2),
        ("UntrustedScriptExecution", 4),
        ("UntrustedLayoutScriptExecution", 8),
        ("EventRegistrations", 16),
        ("AlwaysPropagateInput", 32),
        ("ScriptedInput", 64),
        ("QueryFocus", 128),
        ("ChangeAnimationTarget", 256),
        ("RemoveSecretAspects", 512),
        ("ChangeParent", 1024),
        #[cfg(feature = "forbidden-animation-aspects")]
        ("SetTexture", 2048),
        #[cfg(feature = "forbidden-animation-aspects")]
        ("QueryRotation", 4096),
        #[cfg(feature = "forbidden-animation-aspects")]
        ("QueryAnimationProgress", 8192),
        #[cfg(feature = "forbidden-animation-aspects")]
        ("AddAnimations", 16384),
    ],
);
