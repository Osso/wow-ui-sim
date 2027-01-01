# Startup service observations

Forever's `VoiceChatDocumentation.lua:116` declares the active voice-provider enum; `DiscordDocumentation.lua:197` declares the boolean voice capability. `Blizzard_Settings_Shared/Camelot/NewDefinitions.lua:6–10` uses the latter for new settings visibility. The selected `Blizzard_Settings_PreferredPlaySettings.lua:57–69` and `Blizzard_Communities/GuildPreferredPlaySettings.lua:130` consume parallel locale ID/name arrays; no declaration for this locale getter was found in the selected generated documentation.

## What it must do

- [ ] `A_Admin.SetDiscordVoiceEnabled(enabled)` accepts a boolean, default false. The selected settings predicate reads the observation rather than inferring provider support from authentication.
- [ ] `A_Admin.SetActiveVoiceProviderID(providerID)` accepts the declared Legacy or Discord enum only. The default preserves the prior Legacy simulator scenario; the native default is unknown. This setting is independent of connection and selected CVar values.
- [ ] `A_Admin.SetPreferredLocales(id, name, ...)` accepts ordered pairs of positive integral unique IDs and nonempty names. No arguments clear the catalog; unsupplied reads return two empty arrays. Invalid inputs fail without replacing the previous snapshot.
- [ ] Retail and Forever continue to use the existing Rust-backed voice-login and content-tracking availability models. PTR and legacy registrations remain unchanged.

## Implementation inventory

- `crates/sim-system/src/c_api/startup_service_observations.rs` — host inputs and three getters.
- `src/c_api/forever_startup.rs` — observation storage.

## Tests asserting this spec

- `tests/wowforever_finite_constants.rs` — selected Discord settings visibility and two provider/catalog observations.
- `tests/voice_login_consumer.rs` — existing selected voice-login behavior.

## Known gaps (current cycle)

- [ ] Native account locale discovery, active-provider transition policy, and notification timing.

## Out of scope

- Discord authentication, account changes, and third-party service requests.
