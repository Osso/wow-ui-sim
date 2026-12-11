# Guild party and news queries

- `C_GuildInfo.IsGuildRankAssignmentAllowed(guid, rankOrder)` mirrors the
  rank-order assignment predicate: the actor (first roster member) must hold
  rank 1-2, the target GUID must be on the roster below the actor, and the
  requested rank must be below the actor and within the rank table.
- `InGuildParty()` returns (inGuildParty, numGuildPresent, numGuildRequired,
  xpMultiplier): present counts party members on the guild roster; required
  is 4 for a five-player party, else the group size; multiplier is 1 without
  supplied bonus state. INFERRED from `InstanceDifficulty.lua` consumer.
- `IsInGuildGroup()` is true when in a guild with an active party group.
- `C_GuildInfo.GetGuildNewsInfo(index)` projects host-supplied news rows
  (nil out of range); `GuildNewsSetSticky(index, flag)` sets the row's
  sticky flag (numeric 0/1 per the Communities menu consumer).
