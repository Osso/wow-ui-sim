# Camelot visible UI audit 6

The Camelot 70707 audit found six producer defects and one partial Death Recap repair on `61ed02e4b4`. None requires changes to the original Lua or XML. R88h141 distinguishes native getter evidence from unknown writer and event semantics.

## Content

- **VERIFIED (simulator baseline):** the constructor populated the same Paladin forms for two classes. The [Camelot class roster](../../specs/forever-class-stances.md) uses exact build spell rows; its display eligibility and order are **INFERRED**.
- **VERIFIED (simulator baseline):** the Group Loot timer replayed duration and the ready check read a fixed constant. The two deadlines use the simulation clock. The [roll deadline](../../specs/group-loot-roll-deadline.md) deliberately clamps instead of exposing unsigned wrap. The [ready-check expiry](../../specs/ready-check-deadline.md) lets the original party portraits show the final icon; its event order is **INFERRED**.
- **VERIFIED (simulator baseline):** the Group Loot descriptor parser accepted a bare item payload, but did not delimit full hyperlink display text. The [roll tooltip](../../specs/tooltip-loot-buyback.md) uses the same bounded descriptor reader as other full hyperlink consumers. This does not make unknown item catalog records valid.
- **VERIFIED (simulator baseline):** Settings read its defaults from a separate forward path and did not renew its rows after mutation. The [working binding map](../../specs/keybinding-working-map.md) unifies the projections; notification timing is **INFERRED**.
- **VERIFIED (simulator baseline):** the recipe list read a zero producer and the recap row reached a missing event discriminator. The [list quantity](../../specs/recipe-list-craftable-count.md) is distinct from the selected recipe transaction. The [thin recap input](../../specs/death-recap-events.md) uses the original localized swing path, not the separate missing-caster string. Both producer policies are **INFERRED**.

## Sources

- [Original consumer regression tests](../../../tests/forever_audit6_consumers.rs)
- R88h141, Forever 1.60.1.70707 native evidence; Retail comparisons use native 70688 and UI 70783.

## See Also

- [[forever-camelot-catalogs]] — exact-build class and recipe source data
- [[paladin-aura-stance-bar]] — historical Retail form fixture
