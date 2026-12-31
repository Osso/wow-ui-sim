# Guild party and news queries

- `C_GuildInfo.IsGuildRankAssignmentAllowed(guid, rankOrder)` mirrors the
  rank-order assignment predicate: the actor (first roster member) must hold
  rank 1-2, the target GUID must be on the roster below the actor, and the
  requested rank must be below the actor and within the rank table.
- `InGuildParty()` returns (inGuildParty, numGuildPresent, numGuildRequired,
  xpMultiplier): present is zero without a guild or a group. Otherwise it counts the
  player and the peers whose names match the guild roster. Required is 3 in a
  dungeon or a scenario, the whole team in an arena, 10 in a raid for 40 players
  and 80% of another raid. The first value is true inside an instance with enough
  members. Source: warcraft.wiki.gg `InGuildParty` and "Guild group"; the number
  for the raid of 40 is the one of the old raids. Multiplier is 1 (INFERRED).
  The Retail tooltip overrides
  the requirement to 4 for a party instance with capacity 5 at multiplier 1.
- `RequestGuildPartyState()` (all clients but Wrath) returns no values. Each call
  gets its own `GUILD_PARTY_STATE_UPDATED(isGuildGroup)` after the call, also with
  the same value (VERIFIED on Mists and Retail, answer 537; the other clients
  INFERRED). Test: `tests/window_requests.rs`.
- `IsInGuildGroup()` is true when in a guild with an active party group.
- `C_GuildInfo.GetGuildNewsInfo(index)` projects host-supplied news rows
  (nil out of range); `GuildNewsSetSticky(index, flag)` sets the row's
  sticky flag (numeric 0/1 per the Communities menu consumer).

## Retail guild banner

`Blizzard_FrameXML/InstanceDifficulty.lua` updates guild-group state from the
boolean `GUILD_PARTY_STATE_UPDATED` payload. Losing guild membership clears
this state. Banner visibility also depends on instance type and game rules. The hover text uses the ninth
`GetInstanceInfo()` result for the instance size, not the guild member count.
`tests/difficulty_info.rs` supplies sizes 12 and 17 at capacity 20 and checks
the player-count line, the size in the eligibility line and the return to the
default banner. Injecting the event
does not establish when `RequestGuildPartyState()` produces a reply.
