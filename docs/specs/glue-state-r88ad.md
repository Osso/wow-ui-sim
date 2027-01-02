# Glue saved-account, connection, background and audio state (R88ad.7-10)

## Scope and evidence

Task [lt-fb68](https://tasks.sakuin.org/tasks/lt-fb68) quotes the R88ad.7-10
ANSWER for Retail **12.1.5.70688**. The runtime cache is Retail **12.1.5.70783**,
so consumer behaviour is a compatibility observation, not native conformance
proof. All clients register the same producers; their behavior outside Retail is
INFERRED from this evidence. The globals stay exposed on Game screens as before; native Glue-only
scope is not claimed.

Labels: **VERIFIED** facts come from the ANSWER and are the only facts the tests
assert. **INFERRED** items are listed separately. **UNKNOWN** values are empty host
inputs in `GlueHostState` (`src/lua_api/globals/real/glue_state/mod.rs`).

The ANSWER labels publication blocks VERIFIED and the complete traversal of the
intervening native guards UNKNOWN. The simulator models the decoded publication
blocks as the normal result.

## What it must do

### R88ad.7 saved account and token login

- [x] VERIFIED: `GetSavedAccountName` and `GetSavedAccountList` read no argument and
  publish one string: the `accountName` / `accountList` setting text, or the empty
  fallback when the setting does not exist.
- [x] VERIFIED: `SetSavedAccountName` requires a string or number (numbers use Lua
  string conversion) and fails with `Usage: SetSavedAccountName(accountName)`
  otherwise. It copies the text through its first NUL into a present
  `accountName` setting and skips an absent one. It returns zero values.
- [x] VERIFIED: `ClearSavedAccountList` reads no argument, submits an empty string
  to a present `accountList` setting, does not clear the saved name and returns
  zero values.
- [x] VERIFIED: `SetUsesToken` requires one nonnil value (`Usage: SetUsesToken(usesToken)`).
  False writes `0` and every other value writes `1` to a present
  `g_accountUsesToken` setting. It returns zero values.
- [x] VERIFIED: No getter or setter dispatches a named event.
- [x] Classic clients: an argument error is the plain usage text, without an argument number
  (VERIFIED Mists, answers 424 and 433; INFERRED Era, Anniversary, Wrath). The texts are
  `Usage: SetSavedAccountName("accountName")` and `Usage: SetUsesToken( 0 | 1 )`. The argument
  test of `SetUsesToken` is UNKNOWN; the stock login screen passes `false`, so a Boolean is no
  error (INFERRED).

Simulator boundary: "setting exists" means the CVar store has a value for that
name (catalogue default, runtime registration, persisted override or imported
WTF value). The store has none of the three names by default, so on a fresh
profile the getters return `""` and the setters write nothing. The native
setter's runtime callback and its decline paths are not modelled. Non-UTF-8
bytes are stored lossily because the CVar store holds UTF-8 text.

### Character groups and Timerunning conversion (Retail, PTR, Forever)

Evidence: clean room answer 285 parts 1 to 3 (Retail 12.1.5.70688, PTR 12.1.7.70668, Forever
1.60.1.70707). VERIFIED: all three clients register both names through the Glue route.
INFERRED: the names are absent in the game.

- [ ] VERIFIED: `SetWarbandGroupCollapsedState(groupID, isCollapsed)` returns nothing and sends
  no event. `GetCharacterListGroupsInfo` reports the new state. An unknown group is ignored.
- [ ] VERIFIED: a missing `groupID` or `isCollapsed`, or a `groupID` that is no signed 32-bit
  number, is a usage error. INFERRED: 0 and an empty text are true.
- [ ] VERIFIED (Retail, Forever; UNKNOWN for PTR): with a missing `isCollapsed` the group
  expands before the error.
- [ ] VERIFIED: `IsCharacterTimerunningConversionAllowed(guid)` is true only if the server
  setting is on, the character is in the list, its season ID is not 0, its timestamp plus the
  server delay is not after the clock, and its season ID is not above the maximum (a negative
  maximum is no limit). The first settings are off, 0 and -1.
- [ ] VERIFIED: a GUID that is missing or is no text or number is a usage error.
- The server supplies the settings (`glue_state.timerunning_conversion`) and the timestamp. The
  meaning of the timestamp is UNKNOWN. The save of the collapsed state is not modeled.
- `HideGMOnly` is not registered: no client image has the name (VERIFIED), so it is not a
  native function (INFERRED). The stock files call it only after `IsGMClient()`, which is false.

### R88ad.8 connection, realm and expansion state

- [x] VERIFIED: `GetServerName` reads no argument. While the connection-availability
  flag is clear it publishes zero values. While it is set it publishes the name
  (or nil), the first and second `Cfg_Configs` Booleans, the additional connection
  Boolean, and the realm number of a present connection object (or nil). A row
  miss leaves all three Booleans false.
- [x] VERIFIED: `IsConnectedToServer` publishes the same flag as one Boolean. In the
  client it is not `C_Login.GetState`'s `connectedToWoW`.
- [ ] Choice of this project: the simulator uses `connectedToWoW` for that flag, so
  it is set on the character screens and clear on the login screen. The realm has
  the name `SimRealm` and the number 1 if `GlueServerState` has none.
- [ ] `GetPlayersOnServer` gives false, 0 and 0: the simulator has no server
  population, so the stock character list does not show the two counts.
- [x] VERIFIED: `GetMinimumExpansionLevel` publishes the shared state as one number.
  The update routine stores a differing value and then fires
  `MIN_EXPANSION_LEVEL_UPDATED` with no payload; an equal value does nothing
  (`update_minimum_expansion_level`).
- [x] VERIFIED: `WasScreenFirstDisplayed` reads no argument and is true exactly at
  display state 2 (`SimState::screen_first_display_state`). Glue startup sets 2
  before it fires `SCREEN_FIRST_DISPLAYED`.

UNKNOWN host inputs: the writers of the connection flag and their event order; the minimum-expansion value Lua first
observes (empty input `0`, the zero-filled image storage). INFERRED and not
modelled: the native initializer value 10 is observable after initialization.
The simulator does not seed it, because the session's later writer is UNKNOWN.
The 0-to-1 display transition is collapsed by the host into the 2 write. The
host resets the state to 0 on a screen change and on UI reload; R88ad.8 leaves
any native reset lifecycle UNKNOWN, so that reset is host policy.

### R88ad.9 background selection

- [x] VERIFIED: `GetLoginScreenBackground(high, low)` requires two signed 32-bit
  numbers (numeric strings convert, range checked before truncation) and fails with
  `Usage: local result = GetLoginScreenBackground(highResFileID, lowResFileID)`.
  It publishes `high` when a native background object accepts it, otherwise `low`;
  an empty object list selects `low`.
- [x] Classic clients: the stock screen passes two model paths, and the answer is the
  low-resolution path (INFERRED from Retail). The usage text is
  `Usage: GetLoginScreenBackground("highresbg", "lowresbg")` (VERIFIED Mists).

- INFERRED (own commit, no test assertion): Retail `IsTestBuild` reads no argument
  and returns false. VERIFIED parts: it inspects no argument, its result starts
  false and the publication emits one nonnil Boolean; complete guard traversal is
  UNKNOWN. Consumers: `AddonCompartment.lua:146`, `GameRulesUtil.lua:63`.

UNKNOWN host input: `GlueHostState::login_background_file_ids`, the high IDs that
a native background object's file/model helper accepts. Empty by default, so the
low ID is selected.

### R88ad.10 audio controls

- [x] Classic clients have the texts `Usage: PlayGlueMusic("SoundKit ID")` and
  `Usage: PlayGlueAmbience("SoundKit ID", "(optional)fade in time")` (VERIFIED Mists).

- [x] VERIFIED: `PlayGlueMusic(kit)` and `PlayGlueAmbience(kit [, fade])` use the
  signed 32-bit kit parser and their Usage texts; the fade must be finite
  (`must be a finite number`) and within the single-precision range
  (`outside of expected range -3.402823e+38 to 3.402823e+38`). All four calls
  return zero values.
- [x] VERIFIED: `PlayGlueMusic` does nothing when both control flags are set or the
  active current handle has the requested kit. Otherwise it stops an active current
  handle, always marks and stops the other handle, and for a positive kit retains
  it, submits a request and clears the current stop marker.
- [x] VERIFIED: `PlayGlueAmbience` skips an active handle with the same kit, stops
  another active handle, and for a positive kit clears the marker, retains the kit
  and submits a request with fade `trunc(f32(fade) * 1000)` (overflow gives
  `i32::MIN`; absent gives `-1`).
- [x] VERIFIED: `StopGlueMusic` marks both music handles and submits a stop for each;
  `StopGlueAmbience` marks and stops the ambience handle. Neither clears the
  retained kit.

Simulator boundary: submitted operations are recorded in
`GlueAudioState::requests`; there is no Glue audio backend. Handle activity and
the two music control flags are host inputs (inactive / clear by default) because
the backend result is UNKNOWN. Not modelled: the native helper that resubmits a
retained kit, audible results, the fade curve and later backend notifications.

## Original consumers and tests

`tests/glue_state_r88ad.rs` (Retail) drives the original 70783 consumers:
`AccountLogin_UpdateSavedData`, `AccountLogin_Login`,
`AccountLoginEditBox_OnTextChanged`, `AccountLoginDropdown_SetupList`,
`CharacterSelectUtil.GetFormattedCurrentRealmName` and `IsSameRealmAsCurrent`,
`TimerunningChoicePopupMixin:OnEvent`, `AccountUpgradePanel_GetDisplayExpansionLevel`,
`KoreanRatingsMixin:OnLoad`, `SetLoginScreenModel`, `ResetModel`,
`GlueParent_SetScreen` and `PhotosensitivityWarningFrameMixin:TryShow`.
`SetLoginScreenModel` uses a fixture expansion display record, because
`GetExpansionDisplayInfo` is an unmodelled temporary default.
Direct-call tests cover what no selected consumer reaches: the argument
contracts, `SetUsesToken` truthiness, the fade conversion (absent, backed,
single-precision and overflow inputs), the both-flag `PlayGlueMusic`
suppression and the fourth `GetServerName` Boolean.


## No Lua defaults

`shared_bootstrap.lua` has no default for these globals on any client. `IsTestBuild` comes from
`build_identity_defaults.rs`: true on PTR, false elsewhere. Stock `GameRulesUtil.ShouldShowAddOns`
and `AddonCompartmentMixin:UpdateDisplay` depend on it.
