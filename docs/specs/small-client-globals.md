# Small globals of all clients but Wrath

The captures of wowless list these names for Retail, PTR, Forever, Mists and Era (VERIFIED). The behavior comes from clean-room answer 548, read on Retail and Forever; for the older clients it is INFERRED.

## What it must do

### Sound entries

- [ ] `GetSoundEntryCount(soundKitID)` returns one number: 1 for a kit of `SUPPORTED_SOUND_KITS`, 0 for every other kit. The entry counts of the real index are not in our data. Numeric strings count and fractions are cut (VERIFIED). Another type gives `Usage: GetSoundEntryCount(soundKitID)` (VERIFIED).

### Name declension

- [ ] The locale of the simulator is not Russian. `DeclineName` returns no value and `GetNumDeclensionSets` returns 0 (VERIFIED).
- [ ] The arguments are checked first: the name must be a string or a number, and `DeclineName` needs a numeric declension set as argument 3 (VERIFIED). The usage text of Forever also names `namePartType` (VERIFIED).

## Tests asserting this spec

- `tests/small_client_globals.rs`
