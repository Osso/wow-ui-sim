# Transmog outfits

Retail and Forever outfit editing and queries share catalog metadata in simulator state. Forever returns zero values for an empty catalog (INFERRED from its `MayReturnNothing` declaration and guarded consumers) and one array for populated catalogs. Saved contents and a pending overlay remain separate state. The [publication closure contract](../../specs/patch-12-0-0-publication-sweep.md#transmog-outfit-closure-contract) owns required behavior and proof boundaries.

## State and API

`SimState.transmog_outfit_catalog.entries` holds `OutfitEntry` values. `SimState.transmog_outfits` holds saved slot/situation/secondary data keyed by outfit ID, pending slot and situation maps, viewed weapon options, host situation metadata, quotas and prices. Active and viewed IDs are separate optional integers; numeric API queries represent absence as zero.

Creation/rename and displayed selection emit synchronous documented events. Pending appearances overlay the viewed saved slots. Apply validates eligibility and funds before draining pending slots, debits money, saves slot contents and selects the applied outfit. Failed apply leaves pending state and money intact. Situations have their own pending commit/reset operations; no automatic world-trigger evaluation or persistence is claimed.

Rich appearance-source inputs and the existing compact world source catalog share one lookup. Set catalog entries and slot-source membership drive available-set filters and imports. Custom-set arrays use inventory-slot ordering, not outfit enum ordering. Pickup places outfit ID on the cursor; existing action-slot state receives placed outfits, including equipped-gear ID zero.

## Consumer boundary

Slot locations use `Enum.TransmogOutfitSlot`, which differs from zero-based inventory slots. Both shoulder locations exist for TransmogUtil caching; displayed slot groups hide the left shoulder until split is enabled. Equipped option queries read actual item inventory type. `C_Transmog.GetSlotVisualInfo` decodes the inventory-indexed `slotID/type/modification` payload from cached `TransmogLocationMixin:GetData()`, not its outfit-indexed construction fields. Secondary shoulder modification selects the left shoulder; weapon type keeps appearance and illusion pending entries separate. It returns one structured value with numeric source/visual identities, not the retired tuple API. Set availability reads eligible catalog membership independently of UI filters; the filtered list remains separate. No Blizzard Lua or namespace retirement rules are patched.

Native prices/caps, artifact/spec restrictions, binding/race/form eligibility, automatic situation metadata, and native hyperlink interoperability are not verified. Simulator choices are marked `INFERRED` at their implementation sites.

## Weapon sheathe choices

**VERIFIED (70783):** `Blizzard_Transmog/Blizzard_Transmog.toc:7–9` selects the wardrobe Lua and XML. `Blizzard_Transmog.lua:2056–2101` uses the selected weapon's appearance ID for the choices and its slot and option for a pending change. `TransmogOutfitInfoDocumentation.lua:141–154,744–753` declares both calls.

**VERIFIED (70688, R88h138/R88h144):** native begins with an ItemModifiedAppearance lookup and tests candidate categories; appearance and illusion revert keys are distinct. The exact 70783 eligibility relation and save-completion timing are **UNKNOWN**.

**INFERRED:** host rows carry the choices, including localized labels; the slot writer uses the existing appearance pending record. The current simulator commit/revert/clear behavior applies. No fabricated per-appearance list remains on the Retail API epoch or Forever.

**VERIFIED (Forever pinned UI):** `Blizzard_TransmogTemplates.lua:78,115` renders independent applied and viewed selection; `Blizzard_Transmog.lua:2379–2424` builds the weapon sheathe menu, and `:3267–3320` compares inventory-indexed custom sets against linked outfit slots. **INFERRED:** these paths use the existing shared Rust model, not separate Lua namespace stores. See the [Forever topology contract](../../specs/forever-outfit-slot-topology.md).

## Sources

- [Weapon sheathe contract](../../specs/outfit-weapon-sheathe.md)

- [Outfit implementation](../../../crates/sim-housing/src/c_api/c_transmog_outfit_info.rs)
- [Behavioral tests](../../../tests/transmog_outfit_lifecycle.rs)
- [Publication contract](../../specs/patch-12-0-0-publication-sweep.md)

## See Also

- [Forever Camelot outfit queries](forever-camelot-spellbook.md) — shared outfit rows and empty-catalog return behavior
- [[transmog-inventory-slot-scope]] — previous cache/source mismatch, not a reason to monkey-patch vendor Lua
- [[lua-api]] — runtime namespace registration
