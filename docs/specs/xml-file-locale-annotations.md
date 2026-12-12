# XML file locale annotations

XML file references in addon XML must honor the same text-locale selection as TOC file entries. See [addon loading](../wiki/systems/addon-loading.md) for the loading path.

## What it must do

- [x] Strip trailing file annotations before resolving selected `<Script file>` and `<Include file>` paths.
- [x] With the default `enUS` text locale, execute selected `enUS` scripts and includes. Skip references for other languages even when the files exist.
- [ ] With an explicit [session locale](toc-regional-text-locale.md), match `[AllowLoadTextLocale ...]` against the configured text locale, not the regional result.
- [x] Preserve the declared order of executed XML file references.

## How it works

- [Addon loading](../wiki/systems/addon-loading.md)
- [Loader pipeline](../addon-loading-pipeline.md)

## Implementation inventory

- `crates/sim-toc/src/lib.rs` — shared annotation stripping and text-locale matching.
- `src/loader/xml_file.rs` — XML Script and Include file-reference loading.

## Tests asserting this spec

- `src/loader/tests/xml_basics_extra.rs::xml_file_locale_annotations_load_only_selected_scripts_and_includes` — temporary addon with selected and unselected Lua/XML files.

- `tests/patch_12_1_7_toc.rs::p1217_xml_locale_gate_uses_configured_text_locale` — compares `enUS`/`EU` with `enGB`/`EU` on PTR and Forever. Execution is pending.

## Out of scope

Expansion of TOC path variables in XML, other XML annotations, locale switching, and changes to addon files or filesystem fallback behavior.
