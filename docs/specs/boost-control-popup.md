# Boost control popup

VERIFIED: `Blizzard_BoostTutorial.toc:22` selects `Blizzard_BoostTutorial.lua:210–229` in Retail and Forever. `BoostTutorial:Init()` shows the keyboard/mouse tutorial frame only when `C_CharacterServicesPublic.ShouldSeeControlPopup()` is true. No generated declaration was found in either pinned profile.

INFERRED: `A_Admin.SetBoostControlPopupEligible(bool)` supplies this independent character-services presentation decision. The initial value retains the previous false simulator default. The query does not consume or change the decision, and the original tutorial controls visibility.

UNKNOWN: native authority, lifecycle and whether the decision changes on tutorial completion.
