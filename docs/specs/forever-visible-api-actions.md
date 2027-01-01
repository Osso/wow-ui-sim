# Forever visible API actions and observations

The Forever 1.60.1.70707 client declarations and original UI guide the modeled actions below. Retail behavior is unchanged unless the same producer was already shared.

## What it must do

- [ ] **INFERRED** `C_GuildInfo.GetPreferredPlaySettings`, `RequestPreferredPlaySettings`, `SetPreferredPlaySettings` expose six positional fields, load a supplied guild snapshot, and update the locale/datacenter independently (zero preserves a field). Only the guild leader may change enabled fields outside their cooldown. Publish the supplied status in `GUILD_PREFERRED_PLAY_SETTINGS_UPDATED` after committing changes.
- [ ] **INFERRED** `C_StableInfo.BuyStableSlot` unlocks the next supplied slot at its supplied price when a stable is open and the wallet can afford it. `SetPetSlot` moves or swaps records within owned slots, retains identity, and publishes stable updates. Camelot capacity is two stabled slots plus current pet (documented constants).
- [ ] **INFERRED** `C_PaperDollInfo.CursorCanGoInSlot` applies the existing modeled item-slot compatibility decision to the owned cursor item.
- [ ] **INFERRED** `C_SuperTrack.SetSuperTrackedMapPin` and `SetSuperTrackedVignette` select supplied identities and clear incompatible tracked targets. The Forever consumer receives the tracking-change notification.
- [ ] **INFERRED** `C_CombatText.GetCurrentEventInfo` exposes supplied variable-length event arguments only while dispatching the original combat-text event.
- [ ] **INFERRED** `C_VoiceChat.SetMasterVolumeScale` stores normalized ducking scale used by the original audio settings proxy.
- [ ] **INFERRED** `RequestTimePlayed` dispatches the two supplied durations to the original `/played` chat consumer; no response before the host supplies a snapshot.

## Pinned declarations (VERIFIED, 70707)

| Documentation file | Name / declaration line | Original consumer |
|---|---|---|
| `GuildInfoDocumentation.lua` | `GetPreferredPlaySettings` 127, `RequestPreferredPlaySettings` 317, `SetPreferredPlaySettings` 402 | `Blizzard_Communities/GuildPreferredPlaySettings.lua:46,62,169,175` |
| `StableInfoDocumentation.lua` | `BuyStableSlot` 11, `SetPetSlot` 166 | `Blizzard_StaticPopup_Game/GameDialogDefs.lua:2706`, `Blizzard_StableUI/Camelot/Blizzard_StableUI.lua:302` |
| `PaperDollInfoDocumentation.lua` | `CursorCanGoInSlot` 41 | `Blizzard_UIPanels_Game/Camelot/PaperDollFrame.lua:2076` |
| `SuperTrackManagerDocumentation.lua` | `SetSuperTrackedMapPin` 148, `SetSuperTrackedVignette` 179 | `Blizzard_POIButton/POIButton.lua:504,510` |
| `CombatTextDocumentation.lua` | `GetCurrentEventInfo` 21 | `Blizzard_CombatText/Shared/CombatText.lua:104` |
| `VoiceChatDocumentation.lua` | `SetMasterVolumeScale` 749 | `Blizzard_SettingsDefinitions_Shared/Audio.lua:345` |
| `PlayerScriptDocumentation.lua`, `SystemDocumentation.lua` | `RequestTimePlayed` 1614, `TIME_PLAYED_MSG` 216 | `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:905` |

## How it works

- [Client profiles](../wiki/systems/client-profiles.md)
- [Stable model](forever-stable-read-state.md), [cursor compatibility](cursor-slot-compatibility.md), [super tracking](super-track-state.md), [combat text](combat-text-current-event.md), [time played](time-played-response.md), [voice settings](voice-control-settings.md).

## Implementation inventory

- `src/c_api/c_guild_info/preferred_play.rs` — snapshot, request and update.
- `src/c_api/c_stable_info/forever.rs` — Camelot wallet, slot purchase and swap.
- `src/c_api/c_paper_doll_info.rs`, `src/c_api/item_spell/cursor_slot_compatibility.rs` — published cursor compatibility.
- `src/c_api/c_super_track.rs`, `src/c_api/vignette_info.rs` — modeled identities and tracking.
- `src/c_api/c_combat_text.rs`, `crates/sim-social/src/c_api/c_voice_chat_volume.rs`, `src/lua_api/globals/real/global_observations.rs` — existing event and settings models.

## Tests asserting this spec

- `tests/forever_startup_gaps.rs`
- `tests/wowforever_stable_reads.rs`
- `tests/social_restriction_consumers.rs`
- `tests/voice_audio_devices.rs`

## Known gaps (current cycle)

- [ ] Native timing, error behavior, guild result status values, and Camelot-specific cursor mask parity remain unverified.

## Out of scope

- Retail-only protected behavior, network transport, changes to original Blizzard Lua and XML.
