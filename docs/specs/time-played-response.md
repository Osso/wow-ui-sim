# Time played response

- INFERRED (R88h123): Retail `A_Admin.SetTimePlayed(totalSeconds, levelSeconds)` supplies the two nonnegative durations; level time cannot exceed total time.
- On a subsequent `RequestTimePlayed()`, the simulator dispatches `TIME_PLAYED_MSG(totalSeconds, levelSeconds)` once, synchronously. Until supplied, no response is fabricated. Native delivery timing and suppression remain UNKNOWN.
- VERIFIED: Retail `PlayerScriptDocumentation.lua:1398` and `SystemDocumentation.lua:178–184` declare the function and payload; selected `Blizzard_ChatFrameBase/Shared/SlashCommands.lua:903–905`, `Mainline/ChatFrameOverrides.lua:195–200` and `Shared/ChatFrameUtil.lua:243–264` consume it.
- Test: `social_restriction_consumers::original_played_command_displays_supplied_played_seconds` checks the two localized lines at two distinct durations.
