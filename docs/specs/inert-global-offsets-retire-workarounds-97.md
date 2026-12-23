# Inert global offsets (retire-workarounds-97)

On Retail, PTR and WoW Forever the temporary inert bootstrap in
`src/lua_api/workarounds/temporary/inert_global_defaults.rs` no longer
fabricates the `EVENT_TOAST_MANAGER_OFFSET_Y_OVERRIDE` and
`CLOCK_TICKER_Y_OVERRIDE` globals, no longer installs guarded Lua stubs
for globals that already have modeled Rust producers, and no longer
installs the `BNGetFriendInfo`, `ACCOUNT_BINDINGS`,
`CHARACTER_BINDINGS`, and `CHARACTERBINDINGS` defaults. Both overrides are
plain Lua globals in shipped UI code: shipped files assign them
(Plunderstorm, TimeManager localization) and shipped consumers read them.
No native C producer for either global is established, so the simulator
does not seed a value: the globals stay absent until shipped Lua assigns
them.

## What it must do

- [x] **VERIFIED (shipped Lua, Retail/Forever):** `EVENT_TOAST_MANAGER_OFFSET_Y_OVERRIDE` is absent in a fresh environment. After normal startup loading, the real `EventToastManagerFrame` keeps the anchor its shipped XML `OnLoad` set: `TOP` at y `-190`, the built-in fallback in `EventToastManagerFrameMixin:UpdateAnchor` (`Blizzard_FrameXML/EventToastManager.lua:169-177`, both profiles). The Plunderstorm writer path (`GameModeConstants.lua:44` assigning `-100`) is **unchecked**: `Blizzard_Plunderstorm.toc:5-7` requires game type `plunderstorm`, which neither selected game type admits, so no `-100` result is claimed.
- [x] **VERIFIED (shipped Lua, Retail):** `CLOCK_TICKER_Y_OVERRIDE` is absent in a fresh environment. After normal startup loading, the real `TimeManagerClockTicker` keeps its XML anchor (`CENTER`, x `3`, y `1` in `Blizzard_TimeManager.xml:188-192`): the shipped `TimeManagerClockButton_OnLoad` leaves it untouched while the override is absent. The zhCN/zhTW writers assign `2` (`Localization.lua:17,24`), but the simulator locale is `enUS`, so that writer path is not exercised by startup.
- [x] **VERIFIED (shipped Lua, Forever):** the real ticker ends at y `0` after normal startup loading. Forever loads `Camelot/Blizzard_TimeManagerOverrides.lua` before the XML; its wrapped loader calls the original (no-op while the override is absent) and then resets the ticker to `(3, 0)` (`:9-10`). Forever does **not** end at y `2`.
- [x] **VERIFIED (simulator wiring):** on Retail and Forever, `UnitExists`, `GetCurrentRegionName`, `C_SocialRestrictions.IsChatDisabled`, `C_Commentator.IsSpectating`, `C_FriendList.GetNumFriends`, `C_FriendList.GetNumOnlineFriends`, `C_FriendList.GetNumIgnores`, `C_FriendList.GetIgnoreName`, and `IsOnTournamentRealm` resolve to the modeled Rust producers. Friend counts read the seeded social state (3 friends, 2 online, 0 ignores by default); `GetIgnoreName` returns nil out of range.
- [x] **VERIFIED (native absence, examined builds):** `BNGetFriendInfo`, `ACCOUNT_BINDINGS`, `CHARACTER_BINDINGS`, and `CHARACTERBINDINGS` are absent natively on Retail 70688 and Forever 70707 (cleanroom Q2/Q3), and no shipped consumer on either profile uses them. The simulator therefore keeps them absent on Retail and Forever. On Retail 70783 the absence is UNKNOWN beyond the 70688 evidence; INFERRED same family. Older profiles keep the exact base defaults.
- [x] **INFERRED (simulator mapping):** no native startup value for either override is claimed. Absence matches the shipped-Lua contract: both consumers treat a missing/falsy override as "use the built-in layout".

### Registration and ownership notes

- **VERIFIED (startup order, base):** on base the guarded block ran after `register_globals`/C API tables and the runtime surface but before `region::register` (`env_init/mod.rs`). Eight producers were already registered, so their base guards were no-ops; `GetCurrentRegionName` registered later and overwrote unconditionally, owning the final value. **VERIFIED (head):** on Retail/Forever that block is compiled out, so those guards do not execute there at all.
- **VERIFIED (known absence):** absence of the four defaults above is known only on the examined builds (Retail 70688, Forever 70707).
- **UNKNOWN (other builds):** native registration of `C_Commentator.SendAddonMessage` on Retail 70783 and Forever is unknown. On Retail 70688 it is VERIFIED absent from `C_Commentator` (both names are registered in `C_ChatInfo` there).
- **VERIFIED (conditional plain caller):** `Blizzard_CooldownBroadcaster/MessageQueue.lua:20-27` calls the plain method and ignores the result. On Retail/PTR/Forever the loader bootstrap defines `CooldownBroadcaster_LoadUI()`, and the Mainline `VARIABLES_LOADED` handler calls it under the unrestricted-message condition (Retail `EventImplementation.lua:911-913`, PTR/Forever `:921-923`), so a callable plain method is kept for consumer compatibility. **VERIFIED (Classic):** Mists/Era/Anniversary declaration files omit `SendAddonMessage`, and no shipped loader calls `LoadAddOn`/`CooldownBroadcaster_LoadUI` for the broadcaster; Wrath has neither the declaration file nor the broadcaster in its manifest. The consumer is not runtime-selected there and the method stays nil (no declaration, no consumer). Forever selects Camelot for `[Game]` and Mainline for `[Family]`: its declaration file includes both names and the Mainline event handler reaches `CooldownBroadcaster_LoadUI()`.
- **VERIFIED (actual Logged gate):** `SendAddonMessageLogged` is published only where the interface version is `>= 120005` (Retail and PTR qualify; Forever `16001` does not).

### C_Commentator.SendAddonMessage body semantics

- **VERIFIED (cleanroom Q16-Q25):** missing/nil prefix or message raises through the argument reader with the usage string (verbatim rendering **INFERRED**); the prefix is parsed first. Numbers are coerced with the VM `%.14g`/lua_tolstring formatter, so `-2e14` and `"-2e+14"` agree. Any other non-string argument raises (exact text UNKNOWN; tests assert only that it raises, for boolean/table/function inputs). An empty prefix or a prefix longer than 15 bytes returns `1`. An empty message returns `2`. Result codes are `0`-`11`, never `12` (12 is enum-only). Native multibyte/invalid-UTF-8 counting is UNKNOWN.
- **VERIFIED (order):** argument parsing (may raise), then the Commentator lockdown gate (may return `11`), then helper validation. A locked-down call with an empty prefix returns `11`; a missing argument raises before the gate.
- **INFERRED (gate wiring):** the gate returns `11` when the mode byte is `2` and outgoing addon messages are restricted. The mode byte is mapped to the supplied spectating scenario (`sim.spectating`, mode 2), and the restriction predicate is the existing `outgoing_addon_chat_restricted` state behind `C_ChatInfo.AreOutgoingAddonChatMessagesRestricted`. Which subsystem sets that native state is UNKNOWN.
- **VERIFIED (defaults):** absent `chatType` defaults to numeric `2`. INFERRED: `2` means PARTY.
- **UNKNOWN (secrets):** the secret-argument mode is UNKNOWN (mode 1, AllowedWhenUntainted, is INFERRED from the documentation declaration). The simulator does not model secret handling for this method and records no secret result.
- **VERIFIED (registration):** `C_Commentator.SendAddonMessage` registration on Retail 70688 is VERIFIED absent. On Retail 70783 and Forever it is UNKNOWN. The plain method is kept callable for the CooldownBroadcaster consumer path above; that compatibility rationale, not native registration parity on 70688, is why it stays published.

## How it works

- [Lua API architecture](../lua-api.md)
- [Event toast observations](event-toast-observations.md)

## Implementation inventory

- `src/lua_api/workarounds/temporary/inert_global_defaults.rs` — model-profile bootstrap without the two override assignments, the four absent defaults, or a commentator send stub; remaining guarded stubs move to non-model-profile consts.
- `src/c_api/addon_messages.rs` — modeled `C_Commentator.SendAddonMessage{,Logged}` body semantics (parse, gate, codes 0-11) with the interface-version gate for the logged variant.
- `src/c_api/registration.rs` — registers the commentator senders only where `retail-12-0-0` or `client-wowforever` is enabled (Retail, PTR, Forever); Classic publishes no sender.
- `src/lua_api/globals/missing_surface/friend_list.rs` — modeled `C_FriendList` count/ignore producers over social state.
- `src/lua_api/globals/group_queries.rs` — modeled `UnitExists`.
- `src/lua_api/globals/real/region.rs` — modeled `GetCurrentRegionName` over supplied region state.
- `src/c_api/c_social_restrictions.rs` — modeled `C_SocialRestrictions.IsChatDisabled` over supplied restriction state.
- `src/c_api/c_commentator.rs` — modeled `C_Commentator.IsSpectating` over supplied spectating state.
- `src/lua_api/globals/real/global_observations.rs` — modeled `IsOnTournamentRealm` over supplied observation state.

## Tests asserting this spec

- `tests/inert_global_offsets_retire_97.rs` — fresh-environment absence, modeled-producer behavior, and **real-frame** Y offsets (5th `GetPoint` return) after normal startup loading on Retail, PTR and Forever; Classic publication preserved at base.
- `tests/commentator_api.rs` — callable plain method on sender profiles, Classic absence, body rejection codes (including the `-2e14` boundary), and logged-variant interface gate.
- `tests/startup_api_widgets.rs::startup_color_and_event_toast_globals_are_seeded` — exact per-profile raw toast override value plus colour assertions.
- `tests/system_api_seeded.rs::test_bn_get_friend_info_nil` — absence on Retail/Forever, base default elsewhere.

## Known gaps (current cycle)

- [x] **VERIFIED (native absence, examined builds):** `EVENT_TOAST_MANAGER_OFFSET_Y_OVERRIDE` and `CLOCK_TICKER_Y_OVERRIDE` are absent natively with no native default on Retail 70688 and Forever 70707 (cleanroom Q4). **UNKNOWN:** native seeding or writers on other builds, including Retail 70783.
- [ ] UNKNOWN: the Plunderstorm `-100` toast writer result on either selected game type (game-type gating excludes Plunderstorm here).
- [ ] UNKNOWN: `C_Commentator` send registration on Retail 70783 and Forever; secret-argument mode for the commentator senders; which subsystem sets the native restriction state behind the lockdown gate.
- [ ] UNKNOWN: `BNGetFriendInfo` and the three binding globals on builds other than Retail 70688 / Forever 70707 (Retail 70783: UNKNOWN; INFERRED same family).

## Out of scope

- Modeling commentator addon-message delivery or tournament-realm comms beyond the body result codes above.
- Keybinding category constants and Battle.net friend-info tuples beyond leaving them absent.
- Any Classic-profile behavior change beyond leaving `C_Commentator.SendAddonMessage` and `C_Commentator.SendAddonMessageLogged` nil where no declaration or runtime-selected consumer exists: Wrath used the base temporary `GetBuildInfo` value `120007`, and the base inert defaults installed both names; head installs neither and neither needs a replacement. Older profiles keep the exact base inert bootstrap otherwise.
