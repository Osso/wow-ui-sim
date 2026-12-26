# Camelot visible UI audit 9

The audit ran the original Camelot 70707 UI on the integrated Retail transaction branch. It found missing publications, several unconsumed model inputs, and two text-layout defects. See the [original-control contracts](../../specs/forever-audit9-controls.md).

## Producer findings

| Rank | Cause and producer |
|---:|---|
| 1–3 | VERIFIED (base): The Merchant transaction globals, container bank-transfer route and Edit Mode added-layout publication were Retail-only. The selected Camelot consumers call them. The profiles now share settlement and activation state. |
| 4, 12 | VERIFIED (70707 rows): The missing starter identities have pinned text, icons, rank and effect records. Fireball 133 has direct and periodic Fire damage with no critical-strike clause; the exported SpellEffect table does not contain spell 157644. The resolver selects the Camelot rows and shares effect calculation with Retail. INFERRED: Intellect stands in for the modeled spell-power contribution; the client’s per-character final amounts are unknown. |
| 5 | VERIFIED (base): Aura APIs still return the timed records at zero. INFERRED: Expiry removes the records at the simulation-clock deadline and sends an incremental `UNIT_AURA` update before the HUD reads again. |
| 6 | VERIFIED (70707): Quest flags bit 3 is the ready-record Share predicate; Camelot details independently check the session and group, then pass an index on click. INFERRED: Store the outgoing request locally, without claiming a receiver prompt or acknowledgement. |
| 7 | VERIFIED (source): The title’s inherited XML FontString OnLoad binds it to the text scale manager; `baseWidth` is set on the instance. Missing inheritance omitted that initialization and the unpublished Battle.net query skipped explanatory text. The loader supplies the inherited OnLoad after instance values, and the existing Battle.net account supplies the capability. |
| 8–9 | VERIFIED (70707): Bare `/who` uses `GetAreaText`; the original list rereads rows and one repeated count on `WHO_LIST_UPDATE`. INFERRED: Use the simulated enclosing area and project local rows by the lower-cased name substring or the default zone/level query. |
| 10 | VERIFIED (70707): The owned-row status enum has Active and Sold, not Canceled. INFERRED: Remove a confirmed supplied row without money or item settlement when no escrow payload exists. The existing local posting escrow path is unchanged. |
| 11 | VERIFIED (source): Lua tooltip processing receives the spell data’s `wordWrapMinWidth` but adds its rows without copying that metadata to the simulator layout object. Superseded: clean room answer 336 gives the native Forever limit of 230.4 for a wrapped row, so the spell hint no longer changes the size ([spec](../../specs/tooltip-wrapped-content-width.md)). |

## Sources

- [Profile-specific spell data contract](../../specs/forever-spell-data.md) — source build and generation boundaries.
- [Edit Mode layout selection](../../specs/edit-mode-layout-selection.md) — combined indices and the shared cache.
- R88h156 — pinned 70707 Lua, data exports, and native evidence limits. SHA-256 `52cd7f2d0126af43e299a4c5cd6c60e4b0e6f825989f997615212e49b96cc95a`.
- 70707 Spell export SHA-256 `b3a1c2a2e7129a78063f6f81dba6c209526aa6ffd78e2f585877eaf05bac9da0`; SpellEffect `119652fb66750946d5956592a7144a2159b08839498fc998d3789844141c7eec`; SpellDuration `82cc9d60fa4ef4527019089c455a8ba3cda11af1f0fd097620d4237c0fde3abd`.

## See Also

- [[forever-visible-ui-audit8]] — previous Camelot transaction and spell-tooltip audit.
- [[forever-camelot-catalogs]] — selected starter actions and profile catalog provenance.
