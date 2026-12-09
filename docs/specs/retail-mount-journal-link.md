# Retail Mount Journal chat link

`C_MountJournal.GetMountLink(spellID)` produces text for the original Mount Journal's chat-link click. See the [original consumer route](../wiki/investigations/consumer-selection-and-red-proof.md#retail-mount-journal-chat-links).

## What it must do

- [x] VERIFIED (70688 formatter): return `|cff71d5ff|Hmount:<spellID>:<value>:<customization>|h[<caption>]|h|r` for a selected mount and a present spell name. Use the selected creature display ID unless a later nonzero value replaces it. Zero is valid and does not substitute the mount ID. Keep the trailing field separator for empty customization text.
- [x] VERIFIED (70688 producer): distinguish missing mount/display selection, a missing spell-name record, and a present record with an empty caption. The simulator exposes these as nil, an empty string, and a full hyperlink with empty brackets.
- [x] Use the spell name, not the mount's journal label. The simulator reads the [profile spell-name rows](item-spell-query.md#profile-data-and-provenance); this does not verify the exact captions of those spells in build 70688.

## How it works

- [Selected Mount Journal and chat editor paths](../wiki/investigations/consumer-selection-and-red-proof.md#retail-mount-journal-chat-links).

## Implementation inventory

- `src/c_api/c_mount_spell_lookup.rs`: resolves the mount and formats the selected fields.
- `src/lua_api/state_types/collections.rs`: stores the optional selection and its display ID, replacement, and already encoded customization text.
- `src/lua_api/state_defaults.rs`: INFERRED demo state with a present selection, zero field value and no customization for shipped Retail journal rows. It does not select a display from a catalog row.

## Tests asserting this spec

- `tests/ui_fix_64.rs`: `mount_modified_click_inserts_selected_link_fields` asserts the full edit-box text after two stock modified clicks.
- `src/c_api/c_mount_spell_lookup.rs`: `retail_mount_link_distinguishes_missing_selection_and_name_record` covers the absence paths; `retail_mount_link_with_empty_caption_keeps_full_payload` covers the empty caption.

## Known gaps (current cycle)

- UNKNOWN: actual player display and replacement selection, native public Lua failure arity, and live color overrides.

## Out of scope

- Selecting or encoding live player customizations, or selecting a display from the preview list. The model takes the resolved inputs.
- Forever's existing output remains unchanged. Its live Camelot route to the traced native formatter is UNKNOWN.
