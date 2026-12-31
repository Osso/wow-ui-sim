//! The CVars that add-on code cannot write in combat, for `C_CVar` and the `SetCVar` global.

/// The CVars with the combat flag (VERIFIED for Retail, PTR, Forever and Mists, clean room 554;
/// INFERRED for the other clients).
const FLAGGED_CVARS: &[&str] = &[
    "colorblindsimulator",
    "colorblindweaknessfactor",
    "daltonize",
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    "latestsplashscreen",
    "loaddeprecationfallbacks",
];

/// UNKNOWN whether the client flags these names: they come from the notes of the patches 5.4.8
/// and 10.2.5.
const PATCH_NOTE_CVARS: &[&str] = &[
    "alwaysshowactionbars",
    "autostand",
    "autounshift",
    "bloatnameplates",
    "bloattest",
    "bloatthreat",
    "consolidatebuffs",
    "fullsizefocusframe",
    "maxalgoplates",
    "nameplatemotion",
    "nameplateoverlaph",
    "nameplateoverlapv",
    "nameplateshowenemies",
    "nameplateshowenemyguardians",
    "nameplateshowenemypets",
    "nameplateshowenemytotems",
    "nameplateshowfriendlyguardians",
    "nameplateshowfriendlypets",
    "nameplateshowfriendlytotems",
    "nameplateshowfriends",
    "repositionfrequency",
    "showarenaenemyframes",
    "showarenaenemypets",
    "showpartypets",
    "showtargetoftarget",
    "softtargetenemy",
    "softtargetenemyrange",
    "softtargetforce",
    "softtargetinteract",
    "softtargetinteractrange",
    "targetoftargetmode",
    "uiscale",
    "usecompactpartyframes",
    "useuiscale",
];

/// Missing/retired defaults are not republished by this policy.
pub(crate) fn is_combat_protected_cvar(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    FLAGGED_CVARS.contains(&name.as_str())
        || cfg!(feature = "retail-12-1-5") && PATCH_NOTE_CVARS.contains(&name.as_str())
}
