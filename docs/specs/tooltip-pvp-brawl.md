# PvP brawl tooltip

## Publication and selection

Retail, PTR and Forever pinned `TooltipInfoDocumentation.lua:710` declare
`C_TooltipInfo.GetPvpBrawl([isSpecial])`. PTR and Forever reuse the same supplied
brawl records; that is **INFERRED**, not separate native proof.

- The optional flag uses Lua truthiness and defaults false (WM94 §6). False or
  omitted selects `state.active_brawl`; true selects
  `state.special_event_brawl`.
- A missing record uses [the shared UNKNOWN failure
  seam](tooltip-appearance-item.md): zero return values are **EMULATED**
  simulator policy.
- The active record rejects a false `canQueue` before any row. The special-event
  path forces queue permission true (WM107 §5).

## Rows

Tooltip type 16 (`PvPBrawl`), no identity id (WM107).

| # | Row | Type | Colour | Gate |
|---|---|---|---|---|
| 1 | record's raw localized name | 0 | `HIGHLIGHT_FONT_COLOR` | none |
| 2 | `BRAWL_TOOLTIP_ENDS` with the localized duration | 42 | `DISABLED_FONT_COLOR` / trivial gray | remaining-time field present |
| 3 | blank (`" "`) | 1 | `NORMAL_FONT_COLOR` | map count nonzero |
| 4 | `BRAWL_TOOLTIP_MAPS` for all-arena or several maps, `BRAWL_TOOLTIP_MAP` for one | 0 | `HIGHLIGHT_FONT_COLOR` | map count nonzero |
| 5 | `PVP_BRAWL_TOOLTIP_ALL_ARENA_MAPS`, or one `BRAWL_TOOLTIP_MAP_ENTRY` per map | 0 | `NORMAL_FONT_COLOR` | map count nonzero |
| 6 | blank (`" "`) | 1 | `NORMAL_FONT_COLOR` | description nonempty |
| 7 | `BRAWL_TOOLTIP_RULES` | 0 | `HIGHLIGHT_FONT_COLOR` | description nonempty |
| 8 | long description | 0 | `NORMAL_FONT_COLOR` | description nonempty |

- The name is never formatted through a global; the pinned build contains no
  `BRAWL_TOOLTIP_NAME` usage (WM107 §3).
- The ends-in row is emitted for the active record even when the remaining value
  is zero, because the gate tests presence only. The special-event record never
  emits it (WM107 §5).
- There is no queue row, no short-description row and no separator (WM107 §1).
- Row 2 is requested as a type-0 line but serializes as 42 because its colour
  value equals `DISABLED_FONT_COLOR` (WM107 §4); the producer publishes 42
  directly.

**EMULATED:** WM107 leaves the exact localized ends-in text and the loaded
GlobalColor values UNKNOWN. The ends-in text formats the pinned
`BRAWL_TOOLTIP_ENDS` global with the simulator's existing localized duration
formatter (the Totem formatter, rounded upward), and the ends-in row publishes
the measured `0.5019608` trivial/disabled gray explicitly.

**Named colours:** colours come from the client's GlobalColor rows
([native text](c-ui-color-get-colors.md#colours-of-native-text)), with WM107's measured values as
fallbacks (white highlight, gold normal, `0.5019608` trivial/disabled). The
measured values are used when the constant resolves to no colour table, so the
published colours are WM107's. The ends-in row is published as type 42 directly
rather than relying on the shared value-based remap.

**Type restore:** the shared value-based remap compares a type-0 row's colour
against this environment's placeholder `ERROR_COLOR` and `DISABLED_FONT_COLOR`,
which both resolve white, so a white highlight row would be re-typed to 41. The
producer therefore restores the WM107-verified type 0 after each highlight row
is appended. Retire this when the named-colour surface models the GlobalColor
data.

## Profile gate

The pinned `TooltipInfoDocumentation.lua:710` declares `GetPvpBrawl` on Retail, PTR
and Forever, and the pinned `PvpInfoDocumentation.lua` declares the supplied
brawl state queries on those same profiles (`GetActiveBrawlInfo` :109,
`GetAvailableBrawlInfo` :255, `GetSpecialEventBrawlInfo` :775). The brawl state
fields and `GetPvpBrawl` are therefore compiled for `retail-12-0-5` profiles and
for `client-wowforever`. The Forever field list and signatures are identical to
Retail's (`PvpBrawlInfo` fields match exactly). Brawl records are host-supplied
on every profile; no Forever brawl data is synthesized.

The shared packed tooltip-data seam (`src/c_api/tooltip_data.rs`, WM82/WM63 D56)
is Retail/PTR only, so Forever publishes the raw named line colours instead of
the byte-packed ones. The Forever test therefore asserts the named-colour
equality rather than the Retail-measured `0.5019608` value.

## Evidence and proof

Clean-room native source: WM107
`native-evidence-70688/WM107-pvp-brawl-tooltip.md`.
`Blizzard_SharedXMLGame/Tooltip/TooltipDataHandler.lua:577` supplies the original
`GameTooltip:SetPvpBrawl` accessor.

`tests/tooltip_pvp_brawl.rs` runs that consumer for an active record with one
map and remaining 7200s (eight rows, types 0/42/1, trivial colour, singular
heading, explicit map row) and for a special record with two maps, all-arena
true and `canQueue` false (seven rows, no type 42, forced queue permission,
plural heading and the all-arena row). It also proves that a nonqueueable active
record and a missing record take the missing route. Native protected-return arity
and the localized ends-in text are not claimed.

`tests/forever_brawl_state.rs` runs the Forever profile: the runtime-selected
`Blizzard_PVPMatch/PVPMatchUtil.lua:20` consumer reads the supplied active
record, the three pinned `C_PvP` brawl queries publish supplied records, and the
`TooltipDataHandler` to `GetPvpBrawl` route composes the brawl tooltip.
`Blizzard_PVPUI` is not a Forever runtime consumer: its
`Blizzard_PVPUI.toc` excludes `camelot`.
