# Retail visible UI audit 8

Seven original Retail panel failures came from missing API behavior, incomplete catalog projection, or missing animation group bindings. This record concerns Retail 12.1.5.70783 UI; R88h144 and R88h147 examine a 70688 native image, not a live realm.

## Group Finder and Quest Session

**VERIFIED (70783 UI):** The original `LFGList.lua:2965,3585–3594` checks the local Mythic+ leaver flag, then clears the application note when the first activity changes. **VERIFIED (70688 native prefix, R88h147):** The clear path looks up the registered application field and supplies the empty string. The leaver flag comes from a client-held status byte; false is its observed initial value, not a guarantee about live service readiness.

**VERIFIED (70783 UI):** `LFDFrame.lua:887–908` submits selected roles before Accept, hides only on a truthy result, and hides before submitting Decline. **INFERRED:** The simulator records the answer and consumes the active check. Native getter changes, service timing and emitted-event order remain UNKNOWN.

[Quest Session controls](../systems/quest-session-controls.md) separates the proposed level, request guard, pending value and lifecycle. The modeled minimum is not the native ContentTuning algorithm.

## Collections

**VERIFIED (70783 UI):** `PetCollection.lua:262–266,875–890` redraws the list on `PET_JOURNAL_LIST_UPDATE`, and the original search box passes its text to the setter. **INFERRED:** The simulator applies a case-insensitive name substring and dispatches the update when the term changes. **VERIFIED (70688 native, R88h147):** Heirloom matching is locale-normalized and uses substrings; ASCII case does not affect enUS matching. The original `Blizzard_HeirloomCollection.lua:716–719` refreshes after the setter returns. Pet case and matching rules remain UNKNOWN.

**VERIFIED (70783 UI):** The journal uses species ability IDs for the card icons and passes the same selected ID to the shared battle tooltip. The simulator now uses the same pinned catalog for stock names, icons, types, cooldowns and descriptions; explicit runtime battle scenario rows still take precedence. Native return arity and strong/weak hints remain UNKNOWN.

**VERIFIED:** The original tooltip applies `setfenv` to a closure created after `forceinsecure`; the simulator's injected `debug` call could not run in that environment. The loader now uses only the VM's closure stamp. **VERIFIED (70783 DB2):** Metal Fist and Overtune have distinct effect points; Overtune's second effect supplies a duration and links to an ability with the speed modifier. **INFERRED:** The numeric producer uses DB2 normal-turn indices; procedural event lookup is a separate boundary. See [the substitution contract](../../specs/pet-battle-ability-effects.md).

## Battle.net toast

**VERIFIED (70783 XML):** `Blizzard_SocialToast/SocialToast.xml:4–14,44–49` puts `animIn` and `waitAndAnimOut` on virtual animation groups. The toast inherits those groups without restating the keys. The XML generator created the groups and their children but only wrote the instance's own `parentKey`, so `AlertFrame_ShowNewAlert` could not start either animation. The generator now also reads the inherited binding. Native lifecycle timing is UNKNOWN; the simulator runs the durations and handlers declared by the original XML.

## Sources

- [LFG search and application contract](../../specs/lfg-search-results.md), [role-check inputs](../../admin-api/party.md) and [Quest Session controls](../../specs/quest-session-controls.md).
- [Collection search contract](../../specs/pet-and-heirloom-search.md), [animation factory](../../specs/animation-factory.md), and `data/db2/retail-12.1.5.70783/pet-ability-catalog.provenance.json`.
- `tests/retail_visible_ui_8.rs` — exact original-consumer replays.

## See Also

- [[consumer-selection-and-red-proof]] — selected original consumers and independent failure boundaries.
