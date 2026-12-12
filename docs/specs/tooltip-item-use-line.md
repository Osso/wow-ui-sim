# Tooltip item use line

On Retail and WoW Forever, the simulator adds one
trigger-0 `Use:` line when the item's selected use spell resolves to a
non-empty description. The line text is the `ITEM_SPELL_TRIGGER_ONUSE`
global string, a space and the resolved description. Other profiles keep their
pinned item-tooltip contracts. UI-fix-84.

## Evidence

- VERIFIED (audit retail-visible-ui-65, `3b19d7fe71`): stock bag Hearthstone
  (6948) published name/item-level/binding only on Retail, although spell
  8690 resolves and the toy route published the description.
- VERIFIED (native reply, 2026-12-12): Retail 70688 tooltip callers select
  the first nonzero SpellID with TriggerType 0; DB2 70391 maps 6948 ->
  8690 (trigger 0, Charges 0) with a literal `$z` in the template.
- UNKNOWN: native Retail line emission, type, colour, placement, and whether the
  label prefixes verbatim. The existing Forever generic composition is
  reused as INFERRED. No GREEN_FONT_COLOR proof on Retail.
- INFERRED (R88h212): `$z` renders the live bind location
  (`GetBindLocation` value). VERIFIED only that the template token is
  literal `$z`.

## What it must do

- [x] Retail `SetBagItem` / `SetItemByID` / `C_TooltipInfo.GetItemByID` for
      6948 publish exactly one `Use:` line carrying the live bind
      location, at two distinct bind locations.
- [x] The Retail toy route (`SetToyByItemID` / `GetToyByItemID`) for the same
      catalog item publishes the description exactly once: the ordinary
      `Use:` line replaces the separate toy append. Collected and named
      toy tooltips keep their distinct toy text.
- [x] Negative controls publish no `Use:` line and no generic placeholder:
      7005 (equip trigger only) and 159 (empty use-spell description).
- [x] Retail spell descriptions substitute `$z` with the live bind
      location. The Forever-only plural branches are unchanged.
- [x] Non-Retail profiles are unchanged: PTR/Wrath/Mists/Era/Anniversary
      keep their pinned behaviour; measured-height row counts are exact
      per affected profile.

## Implementation inventory

- `src/lua_api/globals/missing_surface/tooltip_info/builders.rs` —
  `push_item_use_line` / `item_use_text` (profile gate via
  `ClientProfile::publishes_item_use_line`).
- `src/lua_api/globals/missing_surface/tooltip_info/spell.rs` —
  `tooltip_for_toy_item_id` returns the Retail catalog item before a
  second description can be appended.
- `src/spell_description_resolver.rs` — `display_bind_location_token`
  (`$z`) shared by Retail and Forever; plural tokens stay Forever-gated.
- `src/client_profile.rs` — `publishes_item_use_line()`.

## Tests asserting this spec

- `tests/ui_fix_84_item_use.rs` — original bag and by-ID setters at two bind locations,
  one catalog toy description, a collected toy with a bare effect, negative
  by-ID checks for 7005 and 159, and live `C_Spell.GetSpellDescription(8690)`.
  These cases do not independently test the raw item or toy getters.
- `tests/tooltip_measured_row_heights.rs` — exact row count and measured
  heights per profile (4 Retail / 3 PTR for 6948).

## Known gaps

- [ ] Native Retail `Use:` line type/colour/placement UNKNOWN (Q1 of
      retail-visible-ui-65). Classification: (c) native evidence pending;
      the composition is labelled INFERRED in code and tests.
