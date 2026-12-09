# Forever basic API consumers, batch 24

The Forever 70707 game UI consumes these documented names. The simulator policies below are INFERRED; native parity is UNKNOWN unless stated.

## What it must do

- [ ] Report a dead-player panel refusal with the localized game error and leave the panel hidden (`GameErrorDocumentation.lua:28`).
- [ ] Project interrupt spell labels, supplied artifact markers, and collected eligible mount IDs through the selected tutorials. The mount test uses journal pickup and the original action-button drop; it excludes an eligible mount after its collection state changes (`ActionBarFrameDocumentation.lua:814`, `ArtifactUIDocumentation.lua:702`, `MountJournalDocumentation.lua:77`).
- [ ] Retain a guild member recipe request and return the supplied resolved recipe for a guild listing (`GuildInfoDocumentation.lua:261,272`).
- [ ] Decode v1 custom-set fields, including signed and hexadecimal IDs, for the original importer (`TransmogDocumentation.lua:26`).
- [ ] Send the selected sound kit, channel and volume to the sound player (`SoundDocumentation.lua:74`). A headless simulator records the request but has no playback handle.
- [ ] Move a sellable player bag stack from the cursor into buyback and credit its catalog value (`GameCursorDocumentation.lua:102`).
- [ ] Remove the selected recruit from the supplied local WoW account set (`RecruitAFriendDocumentation.lua:168`).

## How it works

- [Original-consumer proof rules](../wiki/investigations/consumer-selection-and-red-proof.md)

## Tests asserting this spec

`tests/forever_audit6_consumers.rs`: the `forever_*` selectors cover the selected panel manager, tutorials, professions, transmog importer, combat audio manager, and confirmation dialogs.

## Out of scope

Native classification tables not present in the supplied catalog, server-side RAF or guild requests, unsupported cursor origins, and audio output on a headless host.
