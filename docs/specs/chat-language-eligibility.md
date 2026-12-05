# Chat language eligibility

- VERIFIED: Retail and Forever `ChatInfoDocumentation.lua:21–33` declare `CanPlayerSpeakLanguage(languageId)` returning a boolean. `Blizzard_ChatFrameBase.toc:36` (Retail) and `:40` (Forever) select `[Family]/ChatFrameMenuButton.lua`; the original Mainline validation (Retail :173–179; Forever :192–198) resets an ineligible language to the default.
- INFERRED: `A_Admin.SetChatLanguageEligibility(languageID, eligible)` supplies an observed per-language capability. Passing nil removes that observation; with no observation, the existing race/faction language catalog determines the result. The observed capability is separate from the legacy enumeration; the host supplies events separately.
- UNKNOWN: actual learned-language eligibility rules, whether eligibility changes alter the legacy language enumeration, and event timing.
