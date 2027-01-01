# Forever basic queries 31

Forever 1.60.1.70707 exposes fifteen documented functions that the
simulator already models for Retail but publishes only there. The lane
widens those producers to Forever; native failure and secrecy policies
remain UNKNOWN. Pinned references below are under
`Blizzard_APIDocumentationGenerated/` in the Forever cache.

## What it must do

- [ ] `C_LobbyMatchmakerInfo.GetCurrQueuePlaylistEntry()` returns the
  supplied queue playlist entry (`LobbyMatchmakerInfoDocumentation.lua:25`),
  `GetCurrQueueState()` the queue state (`:34`), `GetQueueStartTime()` the
  queue start time (`:52`), and `GetQueueFromMainlineEnabled()` whether
  queueing from the mainline client is enabled (`:43`), all reading the
  existing `mainline_lobby` host snapshot. **INFERRED** for Forever: the
  Retail producer is registered only under `client-retail`; the snapshot
  model (`A_Admin.SetMainlineLobbyQueue*`) is profile-independent. The
  selected Forever consumer `Blizzard_QueueStatusFrame` mainline file is
  loaded without a game-type gate (`Blizzard_QueueStatusFrame.toc`
  `[Family]\QueueStatusFrame.lua`), and the direct contract is exercised.
- [ ] `C_LobbyMatchmakerInfo.EnterQueue(playlistEntry)` is registered
  (VERIFIED registration in both builds, r88h310 answer:9-10); the
  observable enter effect is UNKNOWN (answer:62,69, opaque helper call) —
  the simulator registers the member only and records no queue
  membership from it, returning no values.
- [ ] `C_LobbyMatchmakerInfo.AbandonQueue()` clears the active queue
  and state and retains playlist and start time (base Retail behavior,
  R88h188; r88h310 does not establish clearing the timestamp)
  and emits `LOBBY_MATCHMAKER_QUEUE_ABANDONED` when mainline queueing is
  enabled (`LobbyMatchmakerInfoDocumentation.lua:11`), reusing the Retail
  producer exactly. `RespondToQueuePop(accept)` records the response and,
  on decline, clears the queue and start time and emits the abandoned
  event (`:70`). **INFERRED** for Forever (same producer); native server
  settlement is not modeled.
- [x] `IsMovieLocal(movieId)` and `IsMoviePlayable` use separate file and movie observations ([R88h309](performance-download-observations.md)).
  `PreloadMovie(movieId)` marks a known incomplete row in progress
  (`:82`); `CancelPreloadingMovie(movieId)` clears the in-progress flag
  (`:10`). Transfer state comes from `A_Admin.SetMovieDownloadProgress`. Forever tests are direct because the Glue TOC excludes Camelot from the cinematic menu.
- [x] On Retail and Forever, `C_Minimap.SetMinimapInsetInfo(minAngle, maxAngle, scalar)` stores
  the angular inset overlay (`MinimapDocumentation.lua:222`) and
  `ClearMinimapInsetInfo()` clears it (`:24`), reading/writing
  `sim.minimap_inset`. **VERIFIED** (R88h275, 70688/70707): each angle
  clamps independently to `[0, f32 TAU]`; NaN selects 0 (**INFERRED** from
  compare semantics); scalar unclamped. Selected Forever consumer
  `Blizzard_ExpansionLandingPage/Blizzard_ExpansionLandingPage.lua:63,74`
  (no game-type gate in its TOC).
- [ ] `C_ArtifactUI.CanApplyArtifactRelic(relicItemID, onlyUnlocked)`
  reports whether the relic fits any slot of the equipped artifact
  (`ArtifactUIDocumentation.lua:36`);
  `CanApplyRelicItemIDToEquippedArtifactSlot(relicItemID, relicSlotIndex)`
  checks one equipped slot (`:67`). Both read `equipped_artifact` plus the
  supplied `equipped_relic_slots` host table. **INFERRED** for Forever:
  the Retail registration gate is widened; the `Mainline/ContainerFrame`
  consumer is `[AllowLoadGameType mainline]`, so tests are direct.
- [ ] `IsInsane()` returns true while spell 194249 is among the player's
  buffs (`PlayerScriptDocumentation.lua:1351`). **INFERRED** for Forever:
  widen the Retail gate; the `InsanityBar.lua` consumer is
  `[AllowLoadGameType mainline] [ExcludeLoadGameType camelot]`, so tests
  are direct.

## How it works

- [Selected Forever consumers](../wiki/investigations/consumer-selection-and-red-proof.md)
- [Group Finder queue and service availability](group-finder-queue-availability.md)

## Implementation inventory

- `src/lua_api/globals/missing_surface.rs` — register the lobby producer
  on Forever too.
- `crates/sim-system/src/lua_api/globals/real/performance_observations.rs` — movie controls
  on Retail and Forever.
- `src/c_api/c_minimap_tracking.rs` — minimap inset on Retail and Forever.
- `crates/sim-items/src/c_api/c_artifact_ui/mod.rs` — relic-pair queries on Retail and Forever.
- `crates/sim-combat/src/lua_api/globals/real/combat_probes.rs` — `IsInsane` on Retail and Forever.

## Tests asserting this spec

- `tests/keep_models_80.rs` — Retail and Forever angle bounds, NaN, unclamped scalar and clear.
- `src/c_api/forever_api_gaps_31_tests.rs` — independent two-input selectors
  registered from `src/c_api/mod.rs` under `client-wowforever`.

## Known gaps (current cycle)

- [ ] UNKNOWN: native argument secrecy, invalid-input errors, lobby server
  settlement, movie download behavior, minimap renderer use of the inset,
  and Camelot sanity-aura rules.

## Out of scope

- Any parallel lane's families (character/world state, layout/render,
  spell-description/items/tooltips).
