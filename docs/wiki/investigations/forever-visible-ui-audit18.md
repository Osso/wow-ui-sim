# Forever visible UI audit 18: producer boundaries

VERIFIED: The original Forever 70707 routes exposed missing API publications and invalid local transactions. The cached TOCs and the R88h174 findings separate client UI behavior from native server settlement.

## Evidence boundaries

- VERIFIED: The original COD confirmation passes a message and attachment index. Native compares one message price to current funds; native debit, remittance and notification order remain UNKNOWN. See the [mail-claim contract](../../specs/mail-claim.md).
- VERIFIED: The cast command passes the same text to the existence check and then to the name-based cast command. Numeric existence does not prove numeric cast acceptance. The auto-attack wrapper tries unit resolution before passing name and exactness to another resolver. See the [cast](../../specs/slash-cast-spell-identifiers.md) and [Start Attack](../../specs/slash-start-attack.md) contracts.
- VERIFIED: Self-rez revalidates option type and ID. `PLAYER_ALIVE` hides the death dialog. Live options, charges, and health settlement are UNKNOWN. See the [self-resurrection contract](../../specs/self-resurrect-option-use.md).
- VERIFIED: The PvP results panel compares the match winner with the player's match side; the active scoreboard passes its sort key. The deserter query reads a stored flag. See [winner](../../specs/pvp-match-results-winner.md), [scoreboard](../../specs/retail-pvp-match-scoreboard.md), and [AFK](../../specs/slash-afk-status.md).
- VERIFIED: Native Friend report major categories are `3, 0`; report submission is separate. Both chat-list globals exist natively, but the named form submits a request, not a synchronous roster query. See [friend report](../../specs/friend-request-report-categories.md) and [channel list](../../specs/slash-channel-list.md).

## Sources

- R88h174 — Forever 70707 and Retail 70688 static native evidence, cited per route in the linked contracts.
- Forever 70707 and Retail 70783 pinned generated API declarations and TOC-selected consumers, cited in those contracts.

## See Also

- [[consumer-selection-and-red-proof]] — distinguishes the original route from API presence and from native parity.
