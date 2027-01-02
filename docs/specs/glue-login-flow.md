# Glue login submission

## Scope and evidence

Task [lt-a667](https://tasks.sakuin.org/tasks/lt-a667), ANSWER **30** (round R40),
is the native evidence and separately labeled simulator-policy authorization.
Native evidence covers Retail **12.1.5.70688** and Forever **1.60.1.70707**.
The original R40 runtime pin was **12.1.5.70575**; the active synchronized Retail
cache is now **12.1.5.70783**. Both differ from native 70688, so build-specific
native facts remain **UNKNOWN**. Tests of cached Lua are compatibility
observations, not native conformance proof. New `C_Login.Login` publication is limited to
Retail and Forever. Glue-only native registration is **INFERRED**, not verified.
Existing namespace publication in other profiles is unchanged. Native Glue-only
scope is not enforced by the current simulator registration of Login,
GetLogonQueueInfo or CanCreateCharacter: those remain exposed in Game. This is
an exposure limitation, not a native scope claim. PTR evidence below is 70668;
its committed runtime pin is 70493, another build mismatch with unknown specifics.

## Native contract

R40 verifies string/number account arguments and an EditBox frame-table argument.
Invalid account types, non-table password arguments, and unresolved
objects fail with `Usage: C_Login.Login("accountName", AccountLoginPasswordEdit)`.
A resolved non-EditBox instead raises the object-resolver error
`Wrong object type for function` (review132 correction).
The password is read and cleared synchronously; the call returns zero values.
Native Login does not reject empty strings; the shipped UI does so before calling.
The simulator does not retain or log credentials and clears the EditBox through
its normal text mutation path. This is not a guarantee of memory zeroization.

`LOGIN_STATE_CHANGED` has no payload. CONNECTING (3) can be posted synchronously
inside Login. Later native changes come from network callbacks; universal order
and frame counts are **UNKNOWN**. CONNECTING -> CONNECTED -> authenticated NONE is
**INFERRED** normal success. A WoW-authenticated connection reports NONE (1), and
its state event causes the original GlueParent to choose the next screen.

Retail `GetState` returns five values: aurora state, WoW connected flag, WoW
connection state, realm-list availability, and waiting-for-realm-list flag.
Forever returns one table with those five fields plus `waitingForRuleSets`,
`superDistrictChoicePending`, `hasSelectedExperiencePreset`, and
`keepingCharacterListOnRealmJoin`. The initial Retail tuple
`(1, false, 1, false, false)` is **INFERRED**. Existing global Aurora constants
1–9 and WoW-connection constants 1–3 already match R40; no Enum is introduced.

`CHARACTER_LIST_UPDATE` takes one optional integer: full-list updates may supply
0, while other sources may supply nil. Its native ordering relative to login
state events is **UNKNOWN**. Realm-list availability is not a record count.
An empty roster normally causes the original CharacterSelect to show charcreate,
subject to its game-mode, undelete, return-navigation and kiosk gates. There is
no native charcreate event.

## Explicit offline simulator policy

- Any credentials are accepted. No network authentication is attempted.
- Login publishes CONNECTING synchronously. Later update ticks publish CONNECTED,
  then authenticated NONE, then the host roster count as `CHARACTER_LIST_UPDATE`.
  This ordering and update cadence are policy, not a native scheduling claim.
- `wow-sim` started on the login screen supplies the characters that a direct start of
  the character selection shows (`supply_shipped_characters`), so an offline login
  leads to the same list.
- `SimState.glue_login.characters` is the host-supplied roster, empty by default.
  It reuses the existing character-query record representation. Submitted login
  queries use this roster, never unrelated seeded Battle.net friends. Existing
  direct-screen boot compatibility stays unchanged.
- `realm_list_available` is the host's realm-list availability input, false by
  default. Discovery and populated realm record schemas are not fabricated.
- Forever's current nothing-pending defaults are `hasSelectedExperiencePreset=false`,
  `superDistrictChoicePending=false`, `waitingForRuleSets=false`, and
  `keepingCharacterListOnRealmJoin=false`. Existing kiosk policy is unchanged.
  The first offline login of Forever therefore shows the preset choice, then the character list.
- A new explicit screen boot cancels pending login progression, preserving host
  inputs. Repeated Login replaces the pending offline progression.

## Original consumers and tests

Paths are relative to each profile's pinned AddOns cache. Both select Mainline
`AccountLogin.lua` through `[Family]`; Forever's Camelot override only changes
an edit-box anchor. Retail `AccountLogin.lua:204` and Forever `:213` call Login
with the actual password EditBox. Retail XML `:104,137–141,150–155` connects Enter
and the login button to the original handlers.

`Blizzard_GlueParent/Mainline/GlueParent.lua:157` (Retail) / `:172` (Forever)
handles the state event. GetState consumers are Retail `:203,216,243` and Forever
`:221,242,277`. CharacterSelect handles list/state updates at Retail `:401,594`
and Forever `:407,609`.

`tests/glue_login.rs` contains RED-first Enter and button tests that hit-test
visible edit boxes, type through key dispatch, verify text, and submit through
the real handlers. A nonempty host fixture is required for charselect. Tests do
not replay startup, call a screen-switch shortcut, or assert native frame counts.
Separate API tests cover validation, password clearing, zero returns, both
GetState shapes, state-event payloads, empty roster update payloads, supplied
realm availability, replacement of pending attempts, and explicit-boot
cancellation with host inputs preserved. These are offline policy tests, not
proof of native cancellation or retry semantics.

## Remaining dependencies

ANSWER **38** (R42, Retail70688 / Forever70707) resolves QUESTION32.
`C_Login.GetLogonQueueInfo` takes no arguments, has no usage error, and returns
exactly `(isQueued, queuePosition, estimatedSeconds)`. Default/no queue is
`(false, 0, 0)`. A supplied active Battle.net queue record produces server
position minus one and the last supplied estimate; it does not count down.
Review132 specifies signed-int32 inputs: positions <=1 clear the record, return
(false,0,0), and emit no login-state event.
This record is independent of the WoW connection state. Every active host update,
including an identical one, publishes no-payload `LOGIN_STATE_CHANGED`.
`update_logon_queue` is the simulator host-input producer; clearing the record
changes getter output without inventing an unspecified inactive-update event.
Glue-only registration is INFERRED. The exact original getter consumers are
Retail GlueParent.lua **248** and Forever **282**. A focused test covers the
empty/default case, repeated active updates, snapshot behavior and independence
from WoW connection state.

The coordinator owns the five existing Forever character-select/create failures
on `forever-int-clean` (lt-95ac ANSWER 28). Integrate master after its merge; do
not duplicate those fixes here. No acceptance claim is made before final tests.

ANSWER **42** (R43, Retail70688 / Forever70707) resolves QUESTIONS34/35.
`CanCreateCharacter` has no arguments or usage error. Registration is verified;
Glue-only scope and the one-boolean return are INFERRED. It returns false while
connection readiness is clear, otherwise compares the number of nonzero roster
GUIDs with the stored signed limit. It does not test character-list arrival.
`ConnectionInfo` is host input; default readiness is false and no realm capacity
is invented. The offline policy delivers the supplied readiness and limit with
the roster transition. Empty host GUID strings represent absent/zero entries for
this comparison. Tests cover unready, zero/negative limits, absent GUIDs, equality
and spare capacity. The nonempty UI fixture explicitly supplies readiness and
limit 2; neither value is a native realm default.

**INFERRED PTR applicability (lt-941b #1299):** the selected PTR
`Blizzard_GlueXML/Mainline/CharacterSelect.lua:819` invokes
`CanCreateCharacter()` directly before testing the undeleting state. PTR now
registers only the existing R43 connection-backed producer under
`client_profile::ACTIVE == Ptr`; its readiness/limit/nonempty-GUID calculation,
argument handling, and existing publication policy are unchanged. This does not
enable the Retail/Forever `C_Login` registration block, `SelectCharacter`,
background/enter-world/order functions, or `IsCharacterListUpdatePending`.
PTR native parity is not established; applicability reuses the cited R43 evidence.

`GetGameModeGlueScreenName` is registered in Glue and Game. The original R43
selected-realm interpretation is superseded by R60 below: both getters share
temporary-override/currentGameMode-CVar selection and host rows. Nonempty row
names are returned, otherwise nil. The display getter alone excludes record0;
the screen getter may read its supplied string. GlueParent supplies charselect
at Retail GlueParent.lua:220 / Forever:254; no fallback is invented in the getter.

The historical R42 Forever submission run reached absent `IsNameReservationOnly` at
`Blizzard_GlueXML/Mainline/CharacterSelect.lua:1003`. The R44 answer and implementation below resolve that gap.

The historical R43 submission tests reached visible charselect and hidden login,
then exposed missing SelectCharacter at Retail CharacterSelect.lua:860
(Forever:875). R45 below resolves QUESTION43 and its selection relationship.
An additional real-input test covers the empty host roster's charcreate path.

ANSWER **46** identifies the initial Login addon exclusion as simulator policy,
not the native load set (`Blizzard_CharacterCreate` allows Glue and is not LoD).
An experimental separate cached preload was reverted in `8ce6bd300` as directed.
R46 below resolves the eligible startup load set. The Retail empty-roster
charcreate regression now passes; no separate preload or startup replay is retained.

ANSWER **47** (R44-Q18, PTR70668 / Forever70707) resolves name reservation.
`IsNameReservationOnly` is a Glue global on PTR and Forever, absent on Retail70688.
It takes no arguments and returns one boolean from a feature-system status byte,
independent of realm and character. Its verified initial value is false; an
ordinary server-sent value is UNKNOWN. `GlueFeatureStatus` starts false and only
`deliver_status` replaces it. On Forever, delivery must also update the status
byte read by `IsNameReservationOnly` before the second notification; the ordinary
server-supplied value remains UNKNOWN. The host action emits no-payload
`TIMERUNNING_SEASON_UPDATE`, writes the status, then emits no-payload
`AVAILABLE_GAME_MODES_UPDATED`, preserving the supplied posting order. Host
notifications dispatch synchronously; tests do not claim native callback latency
or handler-time visibility. Tests reject a constant-false getter, cover repeated
records, exact event order/count/payload and independence from screen resets.
The getter is unpublished in Game and restored on a transition back to Glue,
without replacing the feature status; tests cover both directions and fresh Game.
The old PTR constant-false workaround is removed, not layered over the model.

ANSWER **48** additionally specifies PTR GetState's nine-field table and native
hasSelectedExperiencePreset declaration defaults: true on PTR, false on Forever,
overridden by a persisted CVar. R47/R50 below resolve the name and coercion,
replacing the initial R40 Forever true simulator policy.

ANSWER **51** supersedes the R40 Forever preset policy: the absent-setting
fallback is now false (PTR remains true), with no fabricated setting override
before R47. Consequently, the original Forever GlueParent may select
`experiencepreset` until that host setting is supplied; tests must not force
charselect around it.

The same answer supplies PTR70668 field projections. `PtrConnectionState` keeps
the connection/pending/WoW-queue inputs separate from Battle.net queue snapshots,
requires a present and available realm-list object, gates rule-set and
superdistrict flags independently, and suppresses realm waiting during an active
superdistrict choice. After an offline login or a disconnect the offline model replaces
the Aurora state, the WoW flag and the realm list of that input; the product gates stay.
Test: `an_offline_login_shows_the_characters_of_a_direct_start`. Connected-to-WoW suppresses the reported Aurora state to
NONE. Product gates are host inputs, not guessed product configuration. Explicit
screen boot seeds the existing connected/disconnected simulator fixture; it is
not a native reset/disconnect callback. Host field changes emit no invented
notifications. These PTR formulas are not silently extended to Forever; only
its explicitly superseded preset fallback changes. Tests cover connection
precedence, object availability, independent flags/gates, suppression and all
nine idle fields. Native reset/disconnect details remain documented evidence,
not new callable native functions.

ANSWERS **52/54** (R45, Retail70688 / Forever70707) resolve selection. The host
roster now contains slots with a character ID and an optional resolved record,
so empty and unresolved slots are retained and counted. Resolved records must
match their slot ID. Capacity counts nonzero IDs independently of resolution.
The direct-screen Battle.net fixture is converted into slots without becoming
submitted-login account data.

`SelectCharacter` converts a number, truncates finite supported values toward
zero, then converts one-based to zero-based; an invalid numeric slot falls back
to slot zero. Bad argument types raise exactly `Usage: SelectCharacter(index)`.
It returns no values. Empty rosters, unchanged selection, or a normalized slot
without a resolved record produce no selection/event. A changed selection is
stored before `UPDATE_SELECTED_CHARACTER` with one one-based integer. The
getter returns the stored zero-based index plus one, initially zero. 3D effects
and the inferred CVar write are omitted.

Plain numeric-string acceptance is INFERRED; full string grammar is UNKNOWN.
Native conversion width, NaN, infinity and overflow behavior are UNKNOWN and
untested. A defensive signed-32-bit finite input envelope returns an explicit
simulator-coverage error outside that envelope. This is not the native numeric
range or native error contract, and no native conformance is claimed there.
No saturating Rust conversion defines selection for those unsupported inputs.

Behavior-neutral R45 factoring (lt-941b #1302): `SelectCharacter` now lives in
`glue_select_character`, split into parser, slot resolution and store/event
helpers of at most30 body lines. The producer and original Retail/Forever
registration order are preserved; this commit does not enable it on PTR.

**INFERRED PTR SelectCharacter applicability (lt-941b #1302):** the selected PTR
`Blizzard_GlueXML/Mainline/CharacterSelect.lua:891` calls
`SelectCharacter(selectedCharacterID)` after resolving a nonempty selected row.
The separately committed neutral R45 producer in `glue_select_character` is
registered on `ACTIVE == Ptr` only. Its parser, defensive unknown-range
handling, roster normalization, unresolved/no-change exits, store-before-event
ordering and zero-return behavior are unchanged. The Retail/Forever route still
registers SelectCharacter before its existing season/background/entry/order
chain. PTR retains its existing connection/season publication order and adds
only this producer; no enclosing login/selection block or called downstream API
is enabled. In particular `IsCharacterListUpdatePending` is unchanged.
Generated declarations for this PTR Glue global are absent; applicability is
based on the selected original consumer and R45 Retail evidence, not native PTR
parity or a new argument/refusal policy.

Full-list processing resets selection to -1 before `CHARACTER_LIST_UPDATE`.
The event's count includes empty and unresolved slots. A separate zero-based
host saved-candidate input is unset by default because its native initial value
and storage are UNKNOWN. Unset/invalid input starts at the first slot, searches
forward and wraps for a resolved record, and falls back to the first slot when
none resolve. Empty lists produce no candidate. The computed host output does
not restore selection and is not written into a native setting. Original Lua
continues to read its existing lastCharacterIndex and call SelectCharacter.
Tests cover fractions 2.9/0.5, plain integer strings, bad arguments, invalid-slot
fallback, no-op cases, state-before-event, full-list reset/count, and the separate
candidate search. They do not assert unsupported native conversion boundaries.

ANSWER **56** (R46, Retail70688 / Forever70707, independently verified) resolves
the loader gap. Native Glue startup submits every eligible non-LoD addon across
three passes, including an early LoadFirst pass. CharacterCreate therefore
belongs to the initial Glue load set. Connection-independent loading and keeping
the addon set during login-to-charselect are INFERRED. Required dependencies
load first, including LoD dependencies; requesting an already loaded addon does
not reload it. Ordering against GlueParent OnLoad or the first login-state event
is UNKNOWN. Review132 assigns all shared-loader eligibility/phases work to the
separate R62/R64 lane. This branch restores master discovery, bootstrap and
screen-selection tests, including its existing Login exclusions. No preload,
timing fixture, vendor override or local eligibility change substitutes for
that lane. Any resulting real-consumer blocker must remain explicit.

The R45 selection event exposed missing GetCharacterTimerunningSeasonID at
Retail CharacterSelect.lua:483/455 and Forever:487/460. R49 below resolves
QUESTION57 without using the unrelated active-player season getter.

For Retail/PTR/Forever, pre-submission Login also uses the empty-by-default host
roster, not social-account fixtures. Explicit CharacterSelect/Create/Game boots
retain the historical fixture path. This is the simulator data-input boundary,
not a claim about native roster-arrival timing. A regression supplies social
accounts while asserting an empty Login roster, preserved host holes/indexes,
and the separate direct-screen fixtures.

ANSWER **59** (R47, PTR70668 / Forever70707, independently verified) identifies
`hasSelectedExperiencePreset` as a real registered local CVar, not a host-only
flag. Its PTR/Forever defaults are respectively `1`/`0`; missing records retain
the corresponding declaration fallback. GetState reads the integer-prefix
projection: nonzero is true, words such as `true`/`false`/`junk` are false,
`1junk` is true, and hexadecimal prefixes are accepted. The model reads the real
CVar store without changing generic GetCVarBool semantics. Overflow and locale
behavior remain UNKNOWN. Generic SetCVar does not dispatch LOGIN_STATE_CHANGED;
its existing value-update/CVAR_UPDATE path is retained. The real UI fixtures set
this CVar to `1` when selecting the ordinary Forever character-screen scenario.

R47 identified the pre-login writer's changed CVAR_UPDATE followed by
unconditional LOGIN_STATE_CHANGED. R50 below resolves its argument contract,
backing effects, and the integer-prefix forms previously left unmodelled.

ANSWER **64** (R49, Retail70688 / Forever70707, independently verified) resolves
GetCharacterTimerunningSeasonID. It accepts one required GUID string or number
(string conversion, not slot indexing), ignores extra arguments, and returns
exactly one nonzero season integer or nil for unknown/unresolved/zero-season
records. Bad/missing/nil/boolean/table arguments use the supplied usage error.
CharacterRecord now owns an optional season, defaulting to native construction
zero. The getter uses requested-GUID record resolution and never the selected
character or active season. Glue-only exposure is INFERRED and profile-scoped.
No extra events, GUID grammar, secret handling or other writers are invented.

**INFERRED PTR applicability (lt-941b #1299):** the selected PTR
`Blizzard_GlueXML/Mainline/CharacterSelect/CharacterSelectListElements.lua:815`
calls `GetCharacterTimerunningSeasonID(guid)` on its supplied-GUID path. The
existing R49 producer and its Glue-only installer are factored into
`glue_character_season`; the Retail/Forever selection route delegates to that
same helper. A separate `ACTIVE == Ptr` registration and screen-update route
installs only this query. Existing argument checks, nil/nonzero return behavior,
GUID matching, and Game removal policy are preserved. The enclosing selection,
background, enter-world, order and login registration blocks remain unchanged;
no new secret/refusal rule or `IsCharacterListUpdatePending` producer is added.
PTR applicability is inferred from the cited Retail/Forever R49 facts, not a new
PTR native finding.

### R50 preset writer and cached-integer projection

Tracker lt-a667 comment 66 supplies Forever 70707 / PTR 70668 evidence.
The setter records changed/classic-chosen state, writes the real CVar through a
native path (not Lua SetCVar access checks), emits CVAR_UPDATE only on a changed
value, then always emits payload-free LOGIN_STATE_CHANGED. It returns no values.
There is no GAME_RULES_CHANGED, fabricated validation callback, server response,
or implementation of the unknown native refresh. Optional outgoing requests are
omitted. Glue and Game registration is an inference. Required numeric conversion
uses signed int32, truncation and the low byte, accepting only resulting 0 or 1.
The shared CVar truth projection skips ASCII whitespace and an optional sign,
but selects hex only when the original string starts 0x/0X. Leading zero decimal
and trailing junk are accepted. Overflow and non-ASCII locale parsing remain
outside verified coverage. Generic GetCVarBool behavior is not broadened.

R50 follow-up (comment 71): fractional int32 boundary range-check timing,
low-byte rejection's exact core error text, and table/function argument handling
are UNKNOWN. No conformance assertions cover those cases; ordinary shared
conversion/error behavior is not promoted to native evidence. R52 below resolves
GetSelectBackgroundModel and SetCharSelectBackground, reached by the original
Retail CharacterSelectUI.lua:374 consumer after the R49 season getter.

The Login-only headless refresh guard is approved in comment 73. Direct
CharacterSelect startup retains its compatibility refresh, which requests the
list through the native `GetCharacterListUpdate` (see the retrieval sequence below).
Login also skips the simulator's post-event chat activation fixture, preserving
GlueParent's existing visibility decision instead of showing ChatFrame1 again.

R55 (comment 86) identifies a cached-source split: Forever and PTR put the
always-true AllowChatFramesToShow in FloatingChatFrameGame.lua, selected only by
[AllowLoad game]. At Glue this file is skipped, preserving GlueParent's policy.
The Forever plain-login regression loads original addons with no post-load,
post-event, or settling fixtures and verifies the original GlueParent function
source, false policy, shown AccountLogin, and hidden ChatFrame1. It passes.
The complete authorized PTR cache is now verified. Its unassisted test also
passes every chat-policy/source/visibility assertion, but the final zero-Lua-error
guard fails on unrelated plain-load GetCurrentGameModeDisplayInfo and
AreHighResTexturesAvailable calls. These are reported for coordinator ownership
or native contracts; the test does not apply post-load workarounds to mask them.
At 72037ef24, the PTR glue run is 130 passed/3 failed with zero compiler warnings:
the two other failures are PTR feedback discovery/file-list expectations.

Retail 70575 defines the always-true function in unfiltered shared
FloatingChatFrame.lua:40, replacing GlueParent.lua:909's screen-aware policy.
Comment 99 retracts the earlier stale-pin diagnosis: the installed 70783 CASC
root also lacks `FloatingChatFrameGame.lua`, so a pin refresh will not add it.
**VERIFIED (local Retail 12.1.5.70783, build key
`bc493ecb2898766c0f8947a99b4b3d65`, CDN key
`3363ac656da5f261cdc675ab28b2744c`, 2026-11-15):** FDID `8547105` has no
local root-resolution row, and the selected Gethe manifest omits
`Blizzard_ChatFrameBase/Shared/FloatingChatFrameGame.lua`. The refreshed pin
therefore does not supply that source. **VERIFIED (Retail 12.1.5.70783 TOC/Lua):**
`Blizzard_ChatFrameBase.toc:12` allows the addon in both screens for Mainline,
lines 41–43 select the shared and `[Family]` FloatingChatFrame sources, and the
shared source defines `AllowChatFramesToShow` as true. The selected Mainline
source calls that function at `FloatingChatFrame.lua:1869`; GlueParent's `login`
screen record has no `allowChat` and its policy returns false at
`GlueParent.lua:909–914`. **VERIFIED (Retail 12.1.5.70575 versus 12.1.5.70783
cache bytes):** the addon TOC, Shared and Mainline FloatingChatFrame Lua, its
Mainline XML, and GlueParent Lua are byte-identical. Thus this repin does not
change these original inputs for the Login visibility consumer. The Retail test
`glue_retail_chat_source_preserves_r62_verified_asset_facts` checks source facts;
`login_boot_hides_non_login_frontend_frames` loads original Login addons but
excludes Retail chat visibility assertions. **UNKNOWN:** which definition wins
before the consumer runs and the final native visibility result. Follow-up
`lt-0de8` tracks that question. R62 narrows the unsupported Retail visibility
assertion without changing runtime behavior.


### R52 background lookup and supplied row boundary

Comments 80/83 provide Retail 70688 and Forever 70707 evidence and the host-data
policy. Existing simulator identity catalogs have no select-screen fields.
`BackgroundRows` therefore has explicit class-ID and race-ID maps, empty by
approved default. This is not a statement about the real DB2 table contents;
real data population belongs to the coordinator's separate task. A roster record
has a host race ID (default 0, not guessed from its social race-name string) and
an independent background override (native construction 0). Its class ID uses
the existing supplied account class ID. Timerunning does not select backgrounds.

The getter takes a one-based index, truncates toward zero, and resolves the
requested record independently of selection. Nonzero override, class select
field, race select field, then race low-res field form the cascade. Missing final
race row means 651555; present final zero means one nil. Invalid/empty/unresolved
slots use only key-zero race low-res, not a clamped first character. Tests supply
every row/value so they distinguish absent rows and zero fields. Ordinary numeric
strings are inferred; full grammar, nonfinite values and conversion overflow
remain outside verified coverage.

Both globals are Glue-only on Retail/Forever (normal scope is inferred from
native installation). The setter validates numeric
file-ID or string input and returns zero values, but stores no fake observable
background/selection state. Retail 3D work is omitted. Forever readiness-event
payload, timing, repeat count and failures remain UNKNOWN; no synthetic
CHAR_SELECT_BACKGROUND_MODEL_READY is emitted. Filename resolution and all
indirect resource effects remain outside this bounded non-3D model.

Behavior-neutral R52 factoring (lt-941b #1305): the original installer delegates
the first two entries to a small background-only helper and retains both move
entries afterward. Function pointers, order, Glue installation/Game removal,
all producer bodies and active profiles remain unchanged. The existing PTR
season-only screen refresh is extracted without enabling a new function.

**INFERRED PTR R52 applicability (lt-941b #1305):** selected PTR
`Blizzard_GlueXML/Mainline/CharacterSelect/CharacterSelectUI.lua:379` reaches
`SetCharSelectBackground(GetSelectBackgroundModel(selectedCharacterID))`.
Only this existing producer pair is registered under `ACTIVE == Ptr`, using the
same Glue-only install/Game removal policy. Retail/Forever retain all four
existing installer entries in the same order. No background rows, native
filename grammar, visual/3D state, readiness event or indirect effects are added.
Generated declarations are absent; PTR applicability reuses R52 Retail evidence,
not a native PTR finding. Model-transfer registration is not enabled here.

### R54 independent automatic-boost session values

Comment 82 supplies Forever 70707 and Retail 70688 evidence. Two optional session
values, boost type and GUID, start absent and are separate from active purchase
and trial-service inputs. The getters/writers are installed in Game and Glue on
Retail/Forever before the existing protected-global wrappers. PTR publication of
the same four members is INFERRED from R54 Retail VERIFIED evidence
(`pr46-49-decomp-answers.md:4584`, coordinator lt-941b1296) and the selected PTR
consumer calls at `CharacterSelect.lua:2153,2160-2161,2182-2183`. The latter two
are explicit nil Set* calls already covered by the bounded R54 writer cases.
Generated docs declare these APIs in no pinned cache. Producers, registration
flags and protected refusal policy are unchanged.
Tainted callers keep the existing report-and-return refusal without a combat
condition; no new access rule is added.

Present type returns one number, including zero. Absent type returns no values
(INFERRED), so tests assert assignment nil without asserting absence return count.
The GUID getter returns one string or nil. The ordinary int32, valid GUID-string
and explicit nil writer cases use existing shared readers; nil clears only its
own value. Full native writer conversions, malformed GUID handling and detailed
writer errors are UNKNOWN and not claimed by tests. No boost-change event or
synthetic CHARACTER_LIST_UPDATE is introduced.

The accepted CancelLogout path clears only boost type. An explicit Rust host
realm-disconnect notification has the same field clear, preserving GUID. There
is no native realm-disconnect callback wiring or invented Lua endpoint. Logout
and simulator screen boot must not clear these fields: shipped class-trial/store
Lua writes boost state before Logout. Broader logout/disconnect ordering remains
UNKNOWN.


### R58 character-model moves: explicit 3D gap

Comment 91 provides Retail 70688 and Forever 70707 evidence. Both
MoveCharactersToModelFFXFrame and MoveCharactersToMapSceneFrame read no Lua
arguments, perform no supplied-frame type checks, and return zero values.
Ordinary ignored extra arguments and normal Glue-only scope are inferred from
those handlers and registration. PTR native behavior remains uninspected.

The coordinator explicitly permits registered Glue-only zero-result no-ops for
these two model-transfer operations in the simulator without 3D rendering.
This is a bounded 3D gap, not a universal no-effect native contract: downstream
frame parenting, shown state, getters, events, and especially MapScene's final
indirect update remain unknown. No selected-index store or named event dispatch
was found in the checked direct native code.

ResetModel is original Blizzard_GlueParent Lua (cached Retail lines 779–785,
Forever 770–776), not a native API. It is not registered or replaced here.
Failures in its frame-method calls require separate evidence.

Behavior-neutral R58 factoring (lt-941b #1305): ModelFFX has its own installer
helper using the exact existing bounded producer. The full Retail/Forever
installer still publishes background getter, background setter, ModelFFX, then
MapScene, with identical Glue/Game policy. No PTR route is added in this commit.

**INFERRED PTR R58 ModelFFX applicability (lt-941b #1305):** the reached selected PTR
`Blizzard_GlueXML/Mainline/CharacterSelect/CharacterSelectUI.lua:403` calls
`MoveCharactersToModelFFXFrame()`. Only that existing bounded 3D-gap handler is
published under `ACTIVE == Ptr`; its no-argument-read/zero-result behavior and
Glue-only install/Game removal policy are unchanged. The alternative
`MoveCharactersToMapSceneFrame` call at line392 is evidenced but unreached, not extended on PTR. Retail/Forever preserve both preexisting routes and
the original four-entry registration order. Generated declarations are absent;
no PTR native proof, rendering, indirect parenting/update effect or event is
claimed from this applicability inference.

### R60 shared GameMode display selection and high-resolution capability

Comment 100 corrects R43 using PTR70668/Retail70688/Forever70707 evidence.
Both display and glue-screen getters select a bounded host temporary override
when enabled, otherwise the real currentGameMode CVar (registered default -1).
Host GameMode rows default empty. Missing rows, record0, and no-override -1 have
no display table. Empty screen fields return nil; GlueParent owns its fallback.
On Forever, a CVar of -1 gives record 15, the one game mode of this client
(`GetCurrentGameModeRecordID`, INFERRED). The record has no
host row, so the display and screen getters stay empty.
The old independent screen-name input and Forever display placeholder are gone.
A_Admin.SetActiveGameMode's optional screen remains an explicit administrative
host-row fixture, not native row data or a native writer.

The seven display fields are logo, logoHeight, logoVerticalOffset,
logoShrunkenHeight, logoUsesDarkBackdrop, characterCreateExtraHeight, and
characterCreateOuterBorder. The two file identifiers are omitted when zero.
The capability and display registrations apply in both Game and Glue; display
is Retail/PTR/Forever, while high-resolution availability is PTR/Forever only
and VERIFIED absent on Retail. The latter projects read-only byte0; its normal
false result and completed return tail are INFERRED. Review132 removes result
type/value assertions; only verified publication is asserted.

The bounded Rust host override setter models auto-connect selection without
inventing a Lua AutoConnectToGameModeRealm contract. The host clear_realm_list
lifecycle method clears the override; no ClearRealmList Lua API existed here.
Accepted currentGameMode CVar writes clear it and emit
GAME_MODE_DISPLAY_INFO_UPDATED through the existing synchronous dispatch path.
That callback timing relative to assignment and other events is simulator
scheduling, not native ordering evidence. Direct raw storage writes are not
callback-producing API calls. The native setter path and Lua CVar setter both
invoke this callback. Tests exercise original GameLogoDarkBackdrop Lua against
supplied rows, CVar changes, and the host clear operation.

UNKNOWN: the runtime writer for `currentGameMode`, exact native callback
timing/guards, loaded GameMode rows, first login snapshot, computed writes to
the capability byte, and complete error lines. No row download is added.

Cached-integer overflow is an explicit unsupported simulator input diagnostic,
not silently treated as no mode and not claimed as a native error contract.

### R62 Retail chat evidence boundary

Comment 104 permits narrowing only the Retail ChatFrame1 post-startup visibility
assertion: live AccountLogin chat visibility remains UNKNOWN. The simulator is
not changed to hide or show chat, and neither the original Lua nor its winning
function is overridden. PTR/Forever visibility checks, AccountLogin and
customization checks, other-profile chat-dock assertions, strict submission error checks,
and original input/transition tests remain intact. A Retail source regression
retains VERIFIED XML initial-hidden declaration, GlueParent's own login-false
policy, and the chat Lua's policy consultation. These source facts are not a
claim about the final live native visibility state.

R62 verifies phase1 LoadFirst/UseSecureEnvironment completes before native
non-insecure phase2 and remaining phase3; optional then required dependencies
precede an addon's own files. Correction109 identifies LoadManagers, not
LoadWith, as the list attempted before the own load request. Comment115 later
verifies Retail70688 LoadWith: X declaring Y joins Y's follower list without
loading Y. After Y's own file phase, startup and runtime paths submit followers
to the general loader (optional dependencies, required dependencies, own files).
An early-exit Y load submits no followers. An LOD target receiving a startup
request another way remains UNKNOWN, as do Forever/PTR LoadWith semantics.
Files use TOC line order,
and unannotated lines are accepted at Glue. Shared-loader deviations are
reported to the coordinator, not repaired in this lane. Case-insensitive name
order is only inferred and equal-name tie order unknown; neither is asserted.

Comment107 explicitly extends the same Retail-only UNKNOWN boundary to the
GeneralDockManager chat-role dock assertion. Both Retail post-startup chat
visibility expectations are omitted, without changing runtime behavior; other
profiles' dock checks and every non-chat visibility/error/input assertion remain.
The coordinator owns shared-loader ordering deviations in a separate lane.


### R63 credits inputs and capability evidence

Comment110 supplies PTR70668/Retail70688/Forever70707 evidence. PTR and Forever
publish GetCreditsDisplayInfo in Game and Glue, and the file-data-ID text API
only in the direct Glue catalog. Retail requested-name registration remains
unknown beyond absent exact image literals; its separate GetCreditsText is not
substituted. Row publication preserves creditsFileID0 and empty strings, omits
logo0, and distinguishes absent soundKit from present0. Native row data/order,
fresh PTR list and exceptional paths remain UNKNOWN. Comment112 approves
explicit host rows empty-by-default on both profiles, not fresh native state.
Empty-list table shape is verified for Forever and inferred for PTR. No vanilla
row is copied. R65 below supersedes the temporary text-map coverage boundary
and neutral result with verified input validation and Forever publication.


The five video capability bytes are separate from R60 high-resolution input.
Verified image bytes project to inferred normal Boolean results. A host seam
models those bytes explicitly, without treating the projections as native
observations or GPU/CVar state. Retail registers only spell density; PTR and
Forever register all five in Game and Glue. MultiSample remains a separate
runtime/device query, not a static byte; its PTR registration is UNKNOWN.

R63 implementation uses distinct per-environment host bytes with image-derived
inferred defaults: PTR linear0/outlineDisabled0/PBR0/secondary0/density1;
Forever all five1; Retail density1 only. Review132 removes inferred projection
assertions even for supplied bytes. Tests retain verified registration and
Forever return shape, plus original consumer loading/error checks.
The removed Forever credits notice/catalog and mutable video placeholders no
longer supply native-facing answers. The separate renderer MSAA workaround is
not relabeled as a static native capability or widened to PTR.

The original credits consumer fixture supplies rows/text before addon loading,
without replaying OnLoad. Opening credits with an empty host catalog would call
the text getter with nil at CreditsFrame.lua:112; R65 identifies this as a
required-argument error. Native fresh row catalogs remain unknown.


### R65 credits text input and publication

Comment116 resolves PTR/Forever input validation: numbers and numeric strings
must be finite and fit signed int32, with fractions truncated toward zero.
Missing/nil and invalid type/string/nonfinite/out-of-range errors share the
verified Usage core. The simulator uses that core without claiming a universal
full decorated Lua error line or boundary conversion details beyond the answer.

IDs resolve directly against the explicit host file-text map, without looking
up credits rows. Signed keys preserve the converted input. Return is one string
(including empty) or one nil for an absent file. Publication is VERIFIED for
Forever; PTR follows the coordinator-approved model without asserting its
unrecovered full publisher as native fact. Synchronous copy and no later event
are verified. Client-file origin and load-failure equivalence are inferred;
storage waiting and the complete publisher route remain unknown.

This supersedes earlier pending-R65 and neutral-zero-return descriptions.
Opening credits with an empty host catalog still passes nil from original Lua;
R65 now identifies that as a required-argument error rather than a simulator
coverage diagnostic. No fabricated default row is added to hide that condition.


## m35 integration validation (2026-11-12)

Master 926aadc0c (v0.1.41) was merged with --no-ff as 2ffbe6d36.
Integration fixes removed a duplicate numeric-parser export and its orphaned
profile gate; current code is 4d16f9ca7. The coordinator's moved character-service
state retains both queued-upgrade and automatic-boost inputs. Its character-create
cleanup remains intact; the obsolete name-reservation fallback does not replace
the R44 model.

Cached full glue tests: Retail 272 passed/0 failed (63.11s), PTR 144/0 (44.19s),
and Forever 168/4 (51.46s). Forever's run preceded the profile-neutral export-gate
fix; its original graphics/credits consumer suite subsequently passed 4/4
(4.39s) at 4d16f9ca7. All successful builds emitted zero warnings. Real Enter and
button submission to character select pass on Retail and Forever.

Three Forever character-create failures are confirmed master baseline by
comment122. Missing GetTrialBoostStartingLevel belongs to main's pending m36;
the raceData.racialAbilities contract belongs to main's R67. Neither is filled
or masked here. The fourth failure was this lane's stronger empty-roster test
asserting all downstream character-create setup is error-free. Comment124
explicitly scopes it to a passive observer of Blizzard EventRegistry's
GlueParent.ScreenChanged. The snapshot records screen, authenticated login state,
empty roster and Lua error count before original CharacterCreate OnShow. Only
that snapshot is asserted; original setup still executes and its later errors
remain recorded and printed. No vendor callback is replaced or suppressed.
This does not claim character-create setup succeeds; main will extend coverage
after R67.

At 28c142d6d the revised Forever full glue run passes 169 tests with only the
three confirmed master-baseline character-create failures (50.52s). Retail's
three real submission tests pass (4.20s). Both builds emit zero warnings.
The earlier full Retail 272/0 and PTR 144/0 results remain applicable: changes
since those runs are only the Retail/Forever empty-roster observer test and
documentation. Read-only review found no remaining integration or observer
defects. All validation jobs completed.

Comment120 supersedes the earlier seven-profile all-target lane gate: targeted
PTR/Retail/Forever proof is required; final all-profile integration and GitHub CI
belong to main. No shared-loader changes, native-data fetches or Blizzard CDN
requests were made.


## PR54 review corrections (comment132)

Login chat activation and headless character-select refresh skips apply only to
Retail/PTR/Forever. Era/Anniversary retain the old game-mode screen-name state
and CharacterSelect default, outside R43/R60 evidence. Shared-loader edits are
removed rather than repaired in this lane.

R65 now distinguishes required-argument errors (missing/nil) from signed-int32
range errors (bad type/string/nonfinite/out-of-range), retaining the verified
Usage core. Tests check categories, not the full decorated diagnostic.
Unsupported numeric-string selection/background and extra-argument assertions,
Game absence assertions for R44, PTR empty-catalog/publisher claims, capability
projection tails and high-resolution return-type claims are removed. Verified
publication, field serialization and unrelated consumer error checks remain.


### Review validation after m36

Master b4a4a14a5 was merged with --no-ff as fd5e2a995. Its native trial-boost
registration and screen hooks remain unchanged. At 6b1454c53, the changed-test
batch passes Retail 48/48 (8.40s) and Forever 60/60 (21.18s). At 1bae720ff,
PTR passes 38/38 (9.44s). The only intervening source change scopes the PTR
strict-startup diagnostic check as explicitly approved by comment136.

That check retains and prints exactly two known R64 loader residues:
CharCustomizeFrame nil at Blizzard_PTRFeedback.lua:729 and
Blizzard_PTRFeedback_Events_Glue.lua:71. Review140 replaces the earlier suffix matcher with exact cached-source
first-line matching, allowing only the known Lua Error wrapper on PTR; other errors and all Forever errors
remain failures. No loader workaround or vendor override is introduced.

The runtime batch uses integration-test filters glue_login, glue_credits,
glue_video, glue_startup_scope, game_rules and forever_login_catalog_defaults.
The new legacy cfg paths also pass cargo check --test integration for Era,
Anniversary and Wrath (154s, 50.72s and 48.50s), with incremental compilation
disabled for these checks. All six logs have zero compiler warnings.
These are targeted checks, not a new all-profile/full-suite acceptance claim.
The shared-loader files exactly match m36 master. All jobs completed.


### Second review corrections (comment140)

Login now resolves frame arguments through the existing fallible frame helpers
and applies the existing forbidden-frame/tainted-caller guard used by
CreateFontString. Plain unresolved tables still raise Usage; wrong resolved
types still raise Wrong object type for function. A forbidden resolved EditBox
called from AddOn-tainted code raises the supplied forbidden-object error
before login state or password changes. A regression uses the real forbidden
loading flag and tainted Lua function, without replacing the login provider.

Remaining unsupported argument-conversion and Game-absence assertions were
removed, including the inferred R58 move-global absence check. Production
registration is unchanged. Retail video tests assert only the verified spell
density publication, not absence of other methods.

The PTR R64 allowance now matches only the two exact cached-source first lines,
optionally prefixed once by the known Lua Error wrapper. It no longer accepts
arbitrary prefixes or suffix matches. Negative tests reject other paths,
line numbers, frames, preceding errors and arbitrary text prefixes.

Changed-test filters glue_login, glue_credits and glue_video pass Retail32/32
(8.05s) and Forever41/41 (15.36s) at e58b80af1, and PTR22/22 (6.22s) at
46d273b2e. Changes after the PTR run only fix the Retail/Forever forbidden test
fixture and remove a Retail/Forever inferred assertion. All three builds have
zero compiler warnings; no jobs remain. Master remains m36 b4a4a14a5.
These targeted receipts supersede earlier failed fixture iterations, without
claiming a new full-suite or all-profile matrix run.


## Enter World host handover (lt-81c7, R74)

Source: [lt-81c7](https://tasks.sakuin.org/tasks/lt-81c7), ANSWERS **149**
and **175**. R74 covers Retail **70688** and Forever **70707**. Its original
Retail runtime observation used **70575**; the active cache is now **70783**.
The exact native contract for either mismatched cache remains UNKNOWN.

VERIFIED: `EnterWorld` is in both Glue API catalogs, reads no Lua arguments,
resolves the current selected index to a GUID and record, silently skips empty,
invalid or unresolved selections, and copies a valid record before dispatch.
Glue-only publication and zero return values are INFERRED but explicitly
approved implementation policy in 175. Extra arguments are ignored because no
argument reading was measured. No repeated-press debounce is implemented.

**Host transition; native login sequence UNKNOWN (R74).** The provider queues an
owned copy of the selected record. At the next mutable GUI/headless owner
boundary, the host switches to Game, reconstructs the Lua UI with the existing
rebuild helper, and invokes the existing production startup loader for the
current screen. GUI owners reuse normal stale-input/render reset and startup;
headless owners reuse `settle_headless_startup`. This is not evidence about
native Glue VM lifetime, login acceptance, loading screens, realm-list requests,
event order, or initial/reloading event payloads. Those remain UNKNOWN; no new
native event sequence is synthesized or asserted.

Host policy details:
- The selected list row gives the name, surname, realm, class, race and level of
  the player before Game addons load, on each client. Other player and world
  inputs are retained.
- Existing WTF/SavedVariables import paths are unchanged. Initial WTF identity
  seeding cannot overwrite the host-selected identity, including on later reload.
  The initial world snapshot is not re-imported during the handover.
- The old UI's SavedVariables registrations are discarded without writing a
  speculative Glue shutdown snapshot. This does not model native logout.
- Accepted requests are FIFO, one per owner service call, with no debounce. A
  host entry takes precedence over a simultaneously pending UI reload; replacing
  the old UI clears that old reload request. This is host scheduling policy.
- A missing startup loader leaves the queued request and old UI intact. A failed
  reconstruction marks the UI incomplete, using the existing failure boundary.

The real consumers are Mainline `CharacterSelect.lua`: Retail **894–897** /
Forever **909–912** calls `EnterWorld`; the original Enter World button handlers
are Retail **1330–1337** / Forever **1347–1354**. Before entry, the real control
calls `CharacterSelectListUtil.SaveCharacterOrder` (Retail **918**), whose helper
calls native `SaveCharacterOrder` at **190–192**, identically on Forever.
QUESTION **152** and ANSWER **155** track the R76 evidence gap. The native global
remains unregistered: no no-op or vendor helper bypass is introduced.

Tests separate R74 provider checks and engine host-policy checks from the actual
consumer regression. The original-button integration regression and production
startup identity observer remain pending R76 and complete runtime caches. The
published pre-implementation Retail RED first failed on the real
`SaveCharacterOrder` call (0 passed, 1 failed); the reconstructed Forever target
compiled without warnings, but no Forever runtime result is claimed. New host
implementation validation is not a full consumer GREEN or all-profile gate.

### Offline login on every client

- [x] `C_Login.Login(accountName, passwordEditBox)` and `C_Login.GetLogonQueueInfo()` exist on every client except Wrath. The stock login screen of Mists, Era and Anniversary calls them like Retail (`Classic/AccountLogin.lua` **230**, **524**); the same behavior there is INFERRED.
- [x] After the login, each client shows the characters of a direct start on the character selection.
- [ ] The character in the world has the GUID of its row in the list, in `UnitGUID('player')` and in every other query of the player's own GUID. A direct start plays the first row. The accounts of the example Battle.net friend have other GUIDs.
- [x] A direct start on the character selection gets its list without a request of the UI and selects a character, so `Enter World` is enabled.
- [x] On PTR and Forever, `GetBasicCharacterInfo` gives `fullName` and `surname`: the stock list row shows `fullName` (PTR `CharacterSelectListElements.lua` **800**).
- [ ] Wrath has no login screen and no character list: its pinned interface source (3.3.5, 30300) has no `GlueXML` files.

### Logout to the character selection

Clean room answer 641 is VERIFIED for Retail, Forever and Mists. Era and Anniversary follow Mists (INFERRED). The host plays the server.

- [ ] `Logout()` only sends a request and marks it as pending. The server answers at the next update.
- [ ] A refusal clears the request and shows the error `ERR_LOGOUT_FAILED`. An accepted request with a wait sends `PLAYER_CAMPING`, without arguments. An instant logout sends no event.
- [ ] The rules of the server are INFERRED: combat refuses a request, a resting player leaves at once, another one waits 20 seconds. Combat and movement stop the wait. `ForceLogout()` completes at once.
- [ ] `CancelLogout()` ends the wait and sends no event. `LOGOUT_CANCEL` comes only when the server stops the wait.
- [ ] The stock `CAMP` popup counts its own 20 seconds and calls `CancelLogout()` at the end. The logout is complete before that and stays complete.
- [ ] `Quit()` closes the simulator at once, without `PLAYER_QUITING` (simulator policy).
- [x] The old UI gets the logout events and is saved ([session finalization](session-finalization.md)); then the character selection starts with the list of the last login. The row of the played character shows its present level.
- [x] The selection starts at the last played character: Retail, PTR and Forever read `lastCharacterIndex`; Mists reads `lastCharacterGuid`, which a world entry sets. Era and Anniversary: as Mists (INFERRED).
- [x] Another character can enter the world. Its name, class, race and level come from its row; the other world state stays.
- [ ] After a direct start in the world, the list shows the shipped characters and not the played one.
- [ ] Wrath: no character selection exists. `Logout()` only makes `IsLoggedIn()` false.

### IsCharacterVASLocked

- [x] On the glue screens of every client except Wrath, `IsCharacterVASLocked(guid)` returns `false`: the simulator has no pending paid services. Each row of the character list calls it (Retail `CharacterSelectListElements.lua` **375**, PTR and Forever **384**). In game the global is nil; this Glue-only exposure is INFERRED.

### SaveCharacterOrder (R76 / R76b)

Retail and Forever's original CharacterSelectListUtil.lua:190–191 forwards
its display translation to the Glue global. The provider reads the numeric
table range, skips zero placeholders without collapsing their display slots,
and saves the accepted order as host state without changing the roster.
A matching selected roster index writes the zero-based raw slot to
`lastCharacterIndex` (read by Retail CharacterSelect.lua:771 and Forever
CharacterSelect.lua:786). For example, character 1 selected in `{0,2,1}`
writes 2. A negative or past-roster entry aborts without storing an order.

Evidence: lt-81c7 ANSWERs #243, #253, #254 and #742. No packet, event,
persistence, or idempotence policy is modeled. Forever string coercion and
the CVar outcome of a selection before an aborting entry remain unknown.
The zero-return policy is inferred and is not asserted.

## R88aa cached Retail CharacterSelect call site (INFERRED)

- [ ] **INFERRED (R88aa, Retail 12.1.5.70688; cached Lua build not matched):** `CharacterSelect_UpdateIfUpdateIsNotPending` and `CharacterSelect_OnVASCharacterQueueStatusUpdate` call the global `IsCharacterListUpdatePending`. This is a cache-caller observation, not proof of native 70688 Lua selection.
- [x] **VERIFIED (local Retail 12.1.5.70783 cache and runtime selection):** the selected Mainline Glue TOC loads `Mainline/CharacterSelect.lua`; its original `OnShow` and queue-status handlers contain calls at lines 211 and 697.
- [x] **VERIFIED (Retail 12.1.5.70783 runtime; code/test source at `74ffa9dca6ee7993a184c5a66b244232b8645f6a`):** exact tests exercise the selected original calls with two backed roster GUIDs, absent GUIDs, and an empty roster. P1 projection and constant-true pending-getter mutants fail in direct 74 runs. The no-op Disconnect mutant fails in historical runs at `94e338f0cedfee6a14c88d6f5736d936ccb1fa6b`; unchanged test bodies, disconnect fixture helpers, and implementation make these source-equivalent, not direct 74 runs. Six exact integration GREEN tests and the cleanup unit pass. The zero-warning matrix passes in PTR → Forever → Mists → Wrath → Retail order. PTR/Forever/Mists receipts at 74ffa9d are source-equivalent because the intervening diffs change only documentation; Wrath and Retail build at `41047ceedec6b85b0af18d4138713aebf0d5991c`. Retail `--no-addons --no-saved-vars lua-errors` returns `[]`. Test-source SHA-256: `e346dd6221fe173ed759228aacac0a8f85c9c8e692b0ab912ffea133de44741c`.

## R88aa Retail Glue API contract

- [x] **VERIFIED (R88aa and exact Retail consumer test at HEAD `74ffa9dca6ee7993a184c5a66b244232b8645f6a`):** `C_Login.DisconnectFromServer` takes no arguments, returns zero values, and is available only on Glue. The selected original `OnShow` exercises it. The test seeds the cancellation condition false, checks the conditional launcher event/order, and verifies Game-scope removal.
- [x] **VERIFIED (exact current Retail test):** in a direct CharacterSelect session with no `C_Login.Login` submission, the original `OnShow` consumer leaves public `C_Login.GetState()` on the cleared model snapshot, not the connected screen projection. A same-body P1 projection mutant fails with the pre-fix tuple.
- [x] **VERIFIED (R88aa and exact Retail cleanup unit at HEAD `41047ceedec6b85b0af18d4138713aebf0d5991c`):** disconnect clears Aurora, realm-list, stored login-error, pending-connection, connection-info, and connected state.
- [x] **VERIFIED (R88aa and exact Retail consumer tests):** Glue exposes `_G.IsCharacterListUpdatePending`, not a `C_Login` member. It reads no arguments, returns one Boolean, and makes the original queue-status consumer defer at state 0 and proceed after completion.
- [x] **VERIFIED (exact Retail consumer tests):** two distinct host-backed roster GUIDs, an absent GUID, an empty-roster case, completion states 0/1, and host-seeded nonzero state 2 exercise the original queue-status consumer. State 2 is a getter-input test only; R88aa identifies native full-list completion value 1, not 2.
- [x] **VERIFIED (R88aa and exact Retail consumer tests):** the retrieval event has no payload; the original consumer distinguishes pending from completed list state. Native R88aa orders the completion writes 0 then 1 before `CHARACTER_LIST_UPDATE`.

**VERIFIED (R88aa):** both Glue registrations use publication flag 3. The simulator test surface does not expose that flag.

- [ ] **UNKNOWN (native initial state):** the simulator source sets the local completion-state default to 0 (**VERIFIED (simulator source)**), but R88aa does not prove the native startup value. Consumers must not treat this model default as native startup evidence.
- [ ] **VERIFIED (R88aa; simulator coverage gap):** two reset routines and `GetCharacterListUpdate` also write completion state 0. The simulator models the login, `GetCharacterListUpdate` and the accepted full list, not the two reset routines.

### Implementation inventory and tests

- `src/c_api/c_login.rs` owns Retail profile gating and the offline connection/list progression.
- `src/c_api/c_login/retail_lifecycle.rs` owns Retail Glue registration, backing state, and the disconnect state-ownership marker.
- `src/c_api/c_login.rs` exposes host-state seed seams for the UNKNOWN cancellation initial value and the nonzero getter input; these seams do not claim native writers.
- `tests/glue_login.rs` invokes the original Retail consumers and checks event order/payloads, list completion, return arity, and Game-scope absence. Backed roster rows seed `WaitingOnQueue` so the consumer uses its queue-state row path; the test does not claim `IsCharacterVASLocked` behavior.
- `tests/glue_character_select.rs` retains StoreGlue state assertions and no longer treats missing `C_Login.DisconnectFromServer` as an expected error.

### Known gaps (current cycle)

- [ ] Native initial completion-state value, cancellation initialization/reset, and any indirect completion-state writers remain UNKNOWN.
- [ ] The exact Retail 70688 Lua cache selection is UNKNOWN; the active local cache is 12.1.5.70783.

## R88ak Mists current-mode record

**VERIFIED (Mists Classic 5.5.4.70631):**
`C_GameRules.GetCurrentGameModeRecordID` returns exactly one value. With no
`AutoConnectToGameModeRealm` override, it returns the integer
`currentGameMode`; -1 returns one nil. Native startup default is -1.
`AutoConnectToGameModeRealm` stores a mode ID override. A `currentGameMode`
update clears that override, then fires `GAME_MODE_DISPLAY_INFO_UPDATED` with
no payload. The runtime writer for `currentGameMode` remains UNKNOWN.

**INFERRED (Mists Classic 5.5.4.70268 from R88ak 5.5.4.70631):** the selected
Classic `GlueGameLogo.lua` consumer uses the same getter contract. The simulator
registers the getter for Mists and reads the existing `currentGameMode` CVar
host input, whose empty default is -1. It does not publish
`AutoConnectToGameModeRealm`, so the Mists getter does not use the modern
simulator's temporary override. Accepted `SetCVar` updates dispatch the
no-payload event through the simulator's existing synchronous path; timing is
simulator policy. `tests/glue_character_select.rs` exercises the original
Classic `GlueGameLogo` OnLoad and event consumer, without asserting display-row
or native writer behavior.

## R88am Mists Classic cached credentials

**VERIFIED (Mists Classic 5.5.4.70631):** `C_Login.GetCachedCredentials` is a
complete handler in the `C_Login` member table. It reads no arguments, performs
no argument validation, has no Usage text or error path, and always returns
zero Lua values. It reads no credential source, changes no state, and fires no
event. It does not provide a backing credential field or writer.

**INFERRED (Mists Classic 5.5.4.70268 from R88am 5.5.4.70631):** the simulator
applies this zero-return contract to the selected Classic `AccountLogin.lua`
consumer. The simulator publishes the member only while the selected screen is
Glue, following the inferred Glue initialization path. Native Game availability
and ordinary/secure publication classification remain UNKNOWN. The simulator
adds no host credential input.

- [x] **INFERRED (R88am applied to the 70268 cache):** the original consumer
  hides cached-account rows for this zero-return producer. The test asserts the
  hidden-row outcome, not direct API return arity.
- [x] **INFERRED (simulator test):** `tests/glue_login.rs` loads the selected
  Classic Login UI, seeds a visible cached-login row, invokes the original
  `CachedLoginFrameContainer_Update`, and checks that no cached-account row is
  shown. The test also checks the simulator's Glue-only publication choice.
- [ ] **INFERRED (Era and Anniversary):** the same zero-return, Glue-only
  function exists there. **VERIFIED:** their cached
  `Blizzard_GlueXML/Classic/AccountLogin.lua` is byte-equal to the Mists file
  and calls it at line 163. Wrath has no caller and does not get it.
- [ ] **UNKNOWN (native):** Game availability and ordinary/secure publication
  classification are not established by R88am.

## Mists Classic Glue chat frame

**INFERRED (R88ar, Mists Classic 5.5.4.70631 applied to cached 5.5.4.70268):**
Glue rejects Game-only add-ons, including the cached `Blizzard_ChatFrameBase`
and `Blizzard_ChatFrame` TOCs. The original Mists Glue login should not have
`ChatFrame1` when these add-ons do not load. **UNVERIFIED (R88ar):** whether
another Glue add-on can create `ChatFrame1` is not established.

**VERIFIED (simulator source and Mists login run at `67d34fbc`):** the shared
loader excludes those two Game-only add-ons on Glue, but the temporary chat
window default still creates a synthetic `ChatFrame1` during environment
bootstrap.

The simulator must not create that synthetic frame on Mists Glue. It must not
hide the frame as a substitute. Mists Game keeps its existing default frame. Retail Glue behavior remains
unchanged; this Mists-specific rule does not establish Retail behavior.

The login test must keep its existing `ChatFrame1`-not-shown assertion. It also
checks that Mists Glue has no `ChatFrame1` and that the two Game-only chat
add-ons are not loaded. A Mists Game test checks that the default placeholder
remains.

## Classic MovieFrame start result

The contract of `StartMovie` and `StopMovie` is in [movie-start.md](movie-start.md).

- **VERIFIED (Mists cache 5.5.4.70268):** `MovieFrame_PlayMovie` branches on `playSuccess`; a false result closes the secondary screen. It does not inspect the error code for this branch.
- **INFERRED (Era and Anniversary):** `CinematicStarted` and `CinematicFinished` follow the Mists contract. **VERIFIED:** their cached `Blizzard_GlueXML/MovieFrame.lua` and `MovieFrame.xml` are byte-equal to the Mists files.

## Classic Glue start globals

Mists, Era and Anniversary load `Blizzard_GlueXML/Classic`. A supported start shows `AccountLogin` with no Lua error. The Wrath cache has no GlueXML, so nothing is registered for Wrath.

**VERIFIED (cached files):** the start path, with no user action, calls each name in this table.

| Name | Caller | Simulator value | Evidence |
| --- | --- | --- | --- |
| `GetMaximumExpansionLevel` | `CharacterSelect.lua:1881` | the client's own expansion (Mists 4, Era and Anniversary 0) | **INFERRED** |
| `IsNavBarEnabled` | `CharacterSelect.lua:446` | the flag of the character list message, `true` before it; input `A_Admin.SetCharacterListFlags(navBar, tokenLimitedMode)` | **VERIFIED** on Mists (answer 656, Q13), **UNKNOWN** on Era |
| `IsWowTokenLimitedModeEnabled` | `CharacterSelect.lua:281` | the second flag of the same message, `false` before it | the same |
| `ShowCursor`, `HideCursor` | `MovieFrame.lua:51,37` | cursor visibility state; Glue only | **INFERRED** |
| `C_CharacterCreation.SetSelectedPreviewGearType` | `CharacterCreate_Shared.lua` | validates 0 or 1; no 3D effect; Glue only | **INFERRED** |

The character screens of the same clients also call these:

- **INFERRED:** `SetInCharacterCreate` writes the character-create flag; Glue only.
- **INFERRED:** `C_CharacterCreation.UpdateCustomizationScene` does nothing (3D is a permanent gap); Glue only.
- **INFERRED:** `C_CharacterServices.HasQueuedUpgrade` reads the queued-upgrade state; Glue only.
- **INFERRED:** `GetNumVisibleCharacters` equals `GetNumCharacters`; no hidden character is modeled.

- [ ] **INFERRED (simulator tests):** `tests/glue_login.rs::classic_login_boot_has_no_lua_errors`, `classic_glue_character_members_follow_the_screen`, `classic_cursor_and_cinematic_globals_follow_the_screen`, `classic_movie_missing_record_returns_false_and_code`, `login_boot_hides_non_login_frontend_frames`, `login_editboxes_gain_focus_when_clicking_their_visible_centers`.

### Character select and character create

Both screens work on the simulator roster (two default characters). 3D models and backgrounds are a permanent gap.

- **VERIFIED (DB2 builds Mists 5.5.4.70268, Era 1.15.9.70003):** races, classes, their combinations, customization options and name lists come from `tools/gen_classic_character_catalog.py`. Mists uses the Mists rows; Era and Anniversary use the Era rows.
- **INFERRED (vendor consumers):** return shapes of `C_CharacterCreation`, `GetCharacterInfo` (35 values) and the connection and character-list queries.
- [ ] **VERIFIED (Mists native; INFERRED Era and Anniversary):** `CreateCharacter` sends `CHARACTER_CREATION_RESULT(true, nil, guid)` or `(false, errorKey, nil)` and no list update. The vendor screen requests the list itself.
- [ ] **INFERRED:** the simulator appends the character before the result and rejects an empty, too short, too long, taken or reserved name, and a full roster.
- [ ] **VERIFIED (Mists native deletion; INFERRED for a request and for the other clients with glue screens):** a list retrieval, from `GetCharacterListUpdate` or a deletion, sends `CHARACTER_LIST_RETRIEVING`, `UPDATE_SELECTED_CHARACTER(index)`, `CHARACTER_LIST_UPDATE(count)`, `CHARACTER_LIST_RETRIEVAL_RESULT(...)`. All arrive on the next timer pass (**UNKNOWN:** native delays). **INFERRED:** the result's argument is `true`, and `index` is the selection when the event fires, 0 for none. A request while the login already retrieves the list joins that retrieval. **INFERRED:** the login's own retrieval sends the same four events, the first one a step earlier; its result event closes the stock dialog `RETRIEVING_CHARACTER_LIST`.
- [ ] **VERIFIED (PTR 12.1.7.70668 and Forever 1.60.1.70707, answer 465):** the glue global `IsRetrievingCharacters()` returns one Boolean: a list request is out. Retail does not have it. It is not the state of `IsCharacterListUpdatePending`. The request sets it before `CHARACTER_LIST_RETRIEVING`. A successful result clears the pending state, sends `CHARACTER_LIST_UPDATE`, clears the request, then sends `CHARACTER_LIST_RETRIEVAL_RESULT`. **INFERRED:** both start values (no request, pending), and that the login of Forever sends `CHARACTER_LIST_RETRIEVING`.
- **Gap (answer 465):** a failed result clears the request, keeps the pending state and sends no `CHARACTER_LIST_UPDATE`; an undelete request sets the request but not the pending state and uses the `DELETED_CHARACTER_LIST_*` events. The simulator has neither a failed result nor `StartCharacterUndelete`. **UNKNOWN:** a disconnect without a result (no reset was found), and whether the server sends a second message with region-wide data. The simulator has no behaviour for these.
- [ ] **VERIFIED (Mists native; INFERRED Era and Anniversary):** `DeleteCharacter` sends `CHARACTER_DELETION_RESULT(true, nil)` before its list retrieval. A refusal sends `(false, errorKey)` and no retrieval. **Gap:** no roster state refuses a deletion, so the simulator sends no refusal; an index without a character does nothing.
- [ ] **VERIFIED (Mists native; INFERRED Era and Anniversary):** `CanCreateCharacter` is true when the server's character limit is known and the realm has fewer characters. **INFERRED (simulated server):** the limit is known while connected; it is 11 on Mists and 9 on Era and Anniversary.
- [ ] **INFERRED:** `GetSoMNotificationEnabled` is false: the simulator's realm has no season. A successful list retrieval asks for it.
- The simulator has one realm, `SimRealm` (user decision). `GetServerName` returns it with no PvP or RP rules, and new characters belong to it. No server population is modeled.
- **INFERRED:** no character lock, boost, rename or other paid service is active. Name reservation mode is off.
- [ ] **VERIFIED (Mists native; INFERRED Era and Anniversary):** `ToggleSelfFoundMode(active)` stores the boolean and does not invert; `CreateCharacter` reads it, and `IsCharacterSelfFound(index)` reads the character's record. **UNKNOWN:** when native resets the setting; the simulator resets it with the other choices.
- **UNKNOWN:** native rejection order and native event timing.
- Not registered, unreachable without a flag or a flow that is not modeled: boost, paid services, store, undelete and character copy calls; `SetLastCharacterGuid` (boost), `HideGMOnly` (GM client).

- [ ] **INFERRED (simulator tests):** `tests/glue_login_classic_characters.rs` (list and select, delete dialog, deletion event order and selection, empty roster, create, creation without a connection, self-found, create Back, enter-world request, disconnect).

### Realm list

"Change Realm" on character select opens the vendor realm list with `SimRealm` and its character count. Okay on the realm returns to character select; Cancel and the close button close the list.

- **VERIFIED (vendor files):** Era and Anniversary load `Vanilla/RealmList.{lua,xml}`; Mists loads `TBC/RealmList.lua` and `Cata/RealmList.xml`. `GlueParent` shows the list while `C_Login.GetState` reports a realm list.
- The Classic `C_RealmList` members exist on Glue only. They change the same realm-list availability that `C_Login.GetState` reports; the connection stays as it was.
- **INFERRED:** `RequestChangeRealmList()` takes no argument, returns nothing and is asynchronous. **VERIFIED (Mists native):** a ready realm list sends `LOGIN_STATE_CHANGED`, a refresh sends `REALM_LIST_UPDATED`.
- **INFERRED:** `RequestChangeRealmList` sends `LOGIN_STATE_CHANGED` and then `REALM_LIST_UPDATED`; `ClearRealmList` and `ConnectToRealm` send `LOGIN_STATE_CHANGED`. All arrive on the next timer pass, never inside the call. **UNKNOWN:** native sequence and timing.
- **INFERRED:** realm info has population `MEDIUM` (the list needs a value other than `OFFLINE` to enable Okay), no season and no version. The one category is never shown as a tab.
- [ ] **INFERRED (simulator tests):** `tests/glue_login_classic_characters.rs` (open, select, Cancel, close button).
- [ ] Keyboard on the realm list (Escape, Enter, Print Screen) has no effect: Glue key input is not modeled for it.

### Print Screen key

- [ ] A Glue screen calls `Screenshot()` from its own key handler: see [Screenshot](screenshot.md).

## Forever realm-mode selection and promo text

- **VERIFIED (Forever 70707):** `Blizzard_GameModeSelect.toc:3–6` selects the Glue Lua and XML. `GameModeSelect.lua:108–116` resolves a localized key into both promo labels. `GameModeSelect.lua:331–343` sends the selected record only when it differs from the current one. `GameRulesDocumentation.lua:20–28,129–142` declares both calls.
- **INFERRED:** On Glue, a supplied promo key is returned for its record. Mode selection sets the existing temporary record override without starting a network connection. The existing CVar update and realm-list clear paths remove the override. **UNKNOWN:** Native handling of unknown promo keys and the native connect lifecycle.
