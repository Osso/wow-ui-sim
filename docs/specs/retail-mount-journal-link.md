# Retail Mount Journal chat link

`C_MountJournal.GetMountLink(spellID)` produces text for the original Mount Journal's chat-link click. See the [original consumer route](../wiki/investigations/consumer-selection-and-red-proof.md#retail-mount-journal-chat-links).

## What it must do

- [x] VERIFIED (70688 formatter): return `|cff71d5ff|Hmount:<spellID>:<value>:<customization>|h[<caption>]|h|r` for a selected mount and a present spell name. Use the selected creature display ID unless a later nonzero value replaces it. Never substitute the journal mount ID. Keep the trailing field separator for empty customization text.
- [x] VERIFIED (70688 producer): distinguish missing mount/display selection, a missing spell-name record, and a present record with an empty caption. The simulator exposes these as nil, an empty string, and a full hyperlink with empty brackets.
- [x] VERIFIED (R88h244, 70688): walk supplied mount display rows in iterator order. Skip a zero display. With mask bit 6 clear, accept a nonzero display without checking its condition; otherwise accept an unconditional row, or a conditional row only when bit 7 is set and the supplied condition succeeds. With no passing row, do not insert a link.
- [x] VERIFIED (R88h244, 70688): only exactly one matching model relationship permits the appearance query. A nonzero replacement changes the selected creature display ID; a zero replacement leaves it unchanged. Without an eligible appearance, use empty customization text.
- [x] Use the spell name, not the mount's journal label. The simulator reads the [client spell table](client-spell-table.md); this does not verify the exact captions of those spells in build 70688.

## How it works

- [Selected Mount Journal and chat editor paths](../wiki/investigations/consumer-selection-and-red-proof.md#retail-mount-journal-chat-links).

## Implementation inventory

- `src/c_api/c_mount_spell_lookup.rs`: resolves the mount and formats the selected fields.
- `src/lua_api/state_types/collections.rs`: stores ordered display rows, the supplied player mask/condition outcomes, model relationship counts and appearance query outputs. The existing resolved selection remains available to Forever.
- `data/blizzard/db2/retail-12.1.5.70688/MountLinkDisplays.tsv` and `MountLinkModelCounts.tsv`: VERIFIED retained base display rows and relationship counts; source digests are in `MountLinkDisplays.provenance.json`.
- `crates/sim-base/src/lua_api/state_defaults.rs`: INFERRED demo policy seeds only the retained display rows and counts, mask zero, no appearance overrides. Unknown condition fields are not asserted to be zero.
- `data/blizzard/db2/wowforever-1.60.1.71139/MountLinkDisplays.tsv`: INFERRED for Forever 70707, use the user-approved readable 71139 rows as the demo selections for spells 458 and 23227. R88h249 verifies zero ChrModel matches for both displays. The adjacent provenance records the build mismatch, decoded record ranges, and unreadable sections; the full association lists and native order remain UNKNOWN.

## Tests asserting this spec

- `tests/ui_fix_64.rs`: `mount_modified_click_inserts_selected_link_fields` asserts full edit-box text for two stock modified clicks across three mask cases and two exhausted row sets. The supplied condition IDs, mount-to-row combinations and replacement output are synthetic controls, not native sample values.
- `src/c_api/c_mount_spell_lookup.rs`: `retail_mount_link_distinguishes_missing_selection_and_name_record` covers the absence paths; `retail_mount_link_with_empty_caption_keeps_full_payload` covers the empty caption.
- `tests/forever_visible_ui_16.rs`: `original_mount_modified_click_inserts_two_distinct_links` checks the original Forever drag-button consumer and both complete inferred demo payloads.

## Known gaps (current cycle)

- UNKNOWN: live iterator order, player mask selection, condition outcomes, actual player replacement, native public Lua failure arity, and live color overrides. The simulator assumes a present player and supplies the mask/outcomes explicitly. A condition-required row with an unknown condition field is not treated as passing (INFERRED simulator policy).

## Out of scope

- Running the native condition evaluator, deriving the player's mask, or selecting and encoding live player customizations. The model uses supplied outcomes and pre-encoded appearance text.
- Forever native live link insertion and display selection remain UNKNOWN. R88h244 VERIFIED the static Camelot Mainline route to the formatter; the demo selection is not a native provider implementation.
