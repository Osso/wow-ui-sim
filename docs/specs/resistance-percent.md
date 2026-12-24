# ResistancePercent

`ResistancePercent(resistance, casterLevel)` returns the percentage of damage that a resistance blocks against a caster of that level. Retail, PTR, Forever, Mists, Era and Anniversary have it. Wrath does not.

VERIFIED for Mists and Retail (clean-room answer 215; that the Retail code is this global is INFERRED). INFERRED for PTR, Forever, Era and Anniversary.

## What it must do

- [ ] r = resistance as binary32. L = casterLevel truncated toward zero.
- [ ] C = 50 if L < 20; 2.5 x L if 20 <= L <= 60; L x L - 127.5 x L + 4200 if L > 60.
- [ ] v = r / (r + C), or r if r + C is 0. The result is 100 x min(v, 0.75), in binary32.
- [ ] There is no floor: a negative resistance above -C gives a negative result.
- [ ] A numeric string is a number.

## Errors on Mists, Era and Anniversary

- [ ] A missing or non-numeric argument raises `Usage: ResistancePercent(resistance, casterLevel)`.
- [ ] A level that is NaN or outside int32 raises `integer overflow attempting to store %f`.
- [ ] A NaN level reads `nan`, or `-nan` if its sign bit is set (INFERRED). The sign bit of a NaN such as `0/0` comes from the host CPU; the native text for it is UNKNOWN.
- [ ] A resistance that is NaN or infinite gives 75 (INFERRED).

## Errors on Retail, PTR and Forever

- [ ] A missing argument raises `Usage: local result = ResistancePercent(resistance, casterLevel)`.
- [ ] A NaN or infinite value adds ` - must be a finite number`.
- [ ] A non-numeric value, or a value outside float or int32, adds ` - outside of expected range ...`. The range numbers are INFERRED.
- [ ] A secret argument needs an untainted caller.

## Known gaps

- [ ] Retail does a secret-value check on the result. Its effect is UNKNOWN and the simulator does not do it.

## Tests asserting this spec

- `tests/resistance_percent.rs`
