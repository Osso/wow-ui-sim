# Inert global offsets (retire-workarounds-97)

On Retail and WoW Forever the temporary inert bootstrap in
`src/lua_api/workarounds/temporary/inert_global_defaults.rs` no longer
fabricates the `EVENT_TOAST_MANAGER_OFFSET_Y_OVERRIDE` and
`CLOCK_TICKER_Y_OVERRIDE` globals, and no longer installs guarded Lua stubs
for globals that already have modeled Rust producers (unit existence, region
name, chat-disabled, spectating, friend-list counts, ignore name, tournament
realm). Both overrides are plain Lua globals in shipped UI code: shipped files
assign them (Plunderstorm, TimeManager localization) and shipped consumers
read them. No native C producer for either global is established, so the
simulator does not seed a value: the globals stay absent until shipped Lua
assigns them.

## What it must do

- [ ] **VERIFIED (shipped Lua, Retail and Forever):** `EVENT_TOAST_MANAGER_OFFSET_Y_OVERRIDE` is absent in a fresh environment; the shipped `EventToastManagerFrameMixin:UpdateAnchor` consumer (`Blizzard_FrameXML/EventToastManager.lua:176` both profiles) then anchors the toast frame at the built-in `-190` fallback. After shipped Plunderstorm code assigns `-100` (`Blizzard_Plunderstorm/GameModeConstants.lua:44` both profiles), the same consumer anchors at `-100`.
- [ ] **VERIFIED (shipped Lua, Retail and Forever):** `CLOCK_TICKER_Y_OVERRIDE` is absent in a fresh environment; the shipped `TimeManagerClockButton_OnLoad` consumer (`Blizzard_TimeManager/Mainline/Blizzard_TimeManager.lua:334` Retail, `:341` Forever) then leaves the clock ticker point untouched. After shipped localization assigns `2` (`Blizzard_TimeManager/Mainline/Localization.lua:17` zhCN, `:24` zhTW, both profiles), the consumer re-sets the ticker point with y-offset `2`.
- [ ] **VERIFIED (simulator wiring):** on Retail and Forever, `UnitExists`, `GetCurrentRegionName`, `C_SocialRestrictions.IsChatDisabled`, `C_Commentator.IsSpectating`, `C_FriendList.GetNumFriends`, `C_FriendList.GetNumOnlineFriends`, `C_FriendList.GetNumIgnores`, `C_FriendList.GetIgnoreName`, and `IsOnTournamentRealm` are the modeled Rust producers, not inert Lua stubs. Friend counts read the seeded social state (3 friends, 2 online, 0 ignores by default); `GetIgnoreName` returns nil out of range.
- [ ] **INFERRED (simulator mapping):** no native startup value for either override is claimed. Absence matches the shipped-Lua contract: both consumers treat a missing/falsy override as "use the built-in layout".

## How it works

- [Lua API architecture](../lua-api.md)
- [Event toast observations](event-toast-observations.md)

## Implementation inventory

- `src/lua_api/workarounds/temporary/inert_global_defaults.rs` — modeled-profile bootstrap without the two override assignments; remaining guarded stubs move to a non-model-profile const.
- `src/lua_api/globals/missing_surface/friend_list.rs` — modeled `C_FriendList` count/ignore producers over social state.
- `src/lua_api/globals/group_queries.rs` — modeled `UnitExists`.
- `src/lua_api/globals/real/region.rs` — modeled `GetCurrentRegionName` over supplied region state.
- `src/c_api/c_social_restrictions.rs` — modeled `C_SocialRestrictions.IsChatDisabled` over supplied restriction state.
- `src/c_api/c_commentator.rs` — modeled `C_Commentator.IsSpectating` over supplied spectating state.
- `src/lua_api/globals/real/global_observations.rs` — modeled `IsOnTournamentRealm` over supplied observation state.

## Tests asserting this spec

- `tests/inert_global_offsets_retire_97.rs` — fresh-environment absence, modeled-producer behavior, and full-startup shipped-consumer anchors on Retail and Forever; PTR/Classic publication preserved.

## Known gaps (current cycle)

- [ ] UNKNOWN: any native C-side writer or startup seeding of either override global. No shipped-Lua evidence establishes one.
- [ ] UNKNOWN: `C_Commentator.SendAddonMessage`/`SendAddonMessageLogged` success gate (documentation ties them to tournament realms, `CommentatorFrameDocumentation.lua:1189,1208` both profiles). The inert success stub stays on every profile until native evidence exists.
- [ ] UNKNOWN: `ACCOUNT_BINDINGS`/`CHARACTER_BINDINGS`/`CHARACTERBINDINGS` and `BNGetFriendInfo`. No shipped-Lua declaration or consumer exists on Retail or Forever; the inert defaults stay unchanged.

## Out of scope

- Modeling commentator addon-message delivery or tournament-realm comms.
- Keybinding category constants and Battle.net friend-info tuples.
- Any Classic-profile behavior change: older profiles keep the exact base inert bootstrap.
