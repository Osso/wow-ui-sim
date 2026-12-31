# Preferred play settings of the account

The settings panel of Forever and PTR (`Blizzard_Settings_PreferredPlaySettings.lua`) lets the account choose a language and a data center. The behavior comes from clean-room answer 548, read on Forever; for Retail and PTR it is INFERRED. The guild settings in `C_GuildInfo` are a different API.

## What it must do

- [ ] `C_AccountServices.GetPreferredPlaySettings()` returns `loaded, localeID, datacenterLocalityID, lastLocaleChange, lastDatacenterChange, cooldownDays`. Before a reply it returns `false, 0, 0, 0, 0, 0` (VERIFIED).
- [ ] `RequestPreferredPlaySettings()` and `SetPreferredPlaySettings([localeID, datacenterLocalityID])` return whether the client is ready to send. They change no setting and fire no event (VERIFIED). A missing id is 0. An id outside 0 to 4294967295 is an argument error with the usage text.
- [ ] A reply of the server writes all settings, then fires `PREFERRED_PLAY_SETTINGS_UPDATED` with the first five values of the reply. A reply without success does not take back an earlier `loaded` (VERIFIED).
- [ ] The host supplies readiness with `A_Admin.SetPreferredPlayReady(ready)` (default false) and a reply with `A_Admin.ReceivePreferredPlaySettings(success, localeID, datacenterLocalityID, localeChanged, datacenterChanged, cooldownDays)`.
- [ ] `C_CharacterServices.IsRealmlessRealmSelectionEnabled()` is true on Forever (VERIFIED) and false on Retail and PTR (INFERRED: they have realms).

## Tests asserting this spec

- `tests/account_preferred_play.rs`
