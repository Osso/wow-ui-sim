# Camelot visible UI audit 7

The Forever 1.60.1.70707 audit ranked twelve visible failures and rechecked the recipe-list row from audit 6. These routes use the pinned original Blizzard Lua and XML. The contracts distinguish simulator behavior from native evidence.

## Content

| Route | Producer boundary |
|---|---|
| Quest details and talent panels | [Selected quest item and faction rewards](../../specs/forever-quest-log-reward-details.md), [Apply](../../specs/forever-class-talent-commit.md), [trainer quote](../../specs/forever-trainer-talent-wipe.md), and [dual spec](../../specs/forever-spec-group-config.md). |
| Bags, currency and scoreboard | [Bag cleanup](../../specs/forever-bag-sort.md), [local transfer](../../specs/forever-account-currency-transfer.md), and [supplied match rows](../../specs/forever-battleground-scoreboard.md). These are local models, not realm traffic. |
| Original mail, Inspect and PaperDoll | [Mail extent](../../specs/mail-multiline-scroll-range.md), [guild reply](../../specs/inspect-guild-info.md), [honor reply](../../specs/forever-inspect-honor.md), and [stamina contribution](../../specs/forever-character-stat-contributions.md). |
| Shared paint and legacy crafting | [Inline message colors](../../specs/message-frame-inline-colors.md) and [deferred recipe list update](../../specs/recipe-list-craftable-count.md). |

**VERIFIED (pre-fix simulator replay):** a local guild incorrectly exposed the Camelot Inspect Guild tab; the PvP panel stopped before it published a neutral rank. **VERIFIED (pre-fix simulator replay):** a bag batch updated Create All but the visible recipe row stayed at `[1]` when `[5]` was expected. **VERIFIED (Retail audit 8):** the reverse change left the row at `[7]` with Create All at `[1]`. The shared list notification and host timing in the spec are **INFERRED**.

## Sources

- [Original Inspect tests](../../../tests/forever_inspect_guild_and_honor.rs), [guild bank paint test](../../../tests/guild_bank_message_colors.rs), and [original bag-to-recipe test](../../../tests/recipe_craftable_bag_refresh.rs) — original consumer selectors and concrete inputs.
- R88h145 — Forever 70707 native and UI evidence; native comparison scope is Retail 70688, not Retail UI build 70783.

## See Also

- [[forever-visible-ui-audit6]] — prior craftable count diagnosis and other replay controls
- [[retail-callback-inputs]] — Retail Inspect guild reply contract
