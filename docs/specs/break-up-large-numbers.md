# BreakUpLargeNumbers

`BreakUpLargeNumbers(value, natural)` gives a number as text. It has the same code as the numbers of [the spell texts](tooltip-item-use-line.md#amounts).

## What it must do

VERIFIED on Retail, Mists and Forever by clean room answer 319 (from the code of the clients, not captured); INFERRED on PTR, Era and Anniversary.

- [ ] One string result. The separator is the client string `LARGE_NUMBER_SEPERATOR`. The CVar `breakUpLargeNumbers` is read at each call.
- [ ] The texts:

| Value | CVar on | CVar on, natural | CVar off | CVar off, natural |
|---|---|---|---|---|
| 999 | 999 | 999 | 999 | 999 |
| 1000 | 1,000 | 1,000 | 1000 | 1000 |
| 1234.56 | 1,234 | 1,234 | 1234.6 | 1234 |
| -1234 | -1,234 | -1,234 | 1234 | -1234 |
| 1234567 | 1,234,567 | 1.2 million | 1234567 | 1234567 |

- [ ] Below 1000 a value with a fraction has one decimal, if `natural` is false: 999.5 gives `999.5`.
- [ ] With the CVar off and `natural` false the minus sign is lost, as in the client. A negative value is never short.
- [ ] Wrath has no such function: [Wrath CVar defaults](wrath-cvar-defaults.md).

Local policy, not native evidence:

- [ ] The value must be a finite number, and `natural` a boolean or nil. Other types give an error, without conversion.
- [ ] A secret number gives a secret text, also to an add-on: `SecretArguments = "AllowedWhenTainted"` (`LocalizationDocumentation.lua`).
- [ ] A secret `natural` gives an error, before its type or content is read, and its secrecy stays. The declaration of 12.0.5 marks it as `NeverSecret` (`data/third-party/warcraft-wiki/patch-api/sources/12.0.5-api-changes.txt:411`).
- [ ] The taint of the caller stays the same through results and errors.

## Implementation inventory

- `crates/sim-system/src/lua_api/globals/real/break_up_large_numbers.rs`: arguments and registration.
- `crates/sim-base/src/spell_description_resolver/amount_text.rs`: the text.

## Tests asserting this spec

- `tests/large_numbers.rs`: the texts.
- `tests/break_up_large_numbers.rs`: argument types, secrets and taint.
- `tests/wrath_vendor_cvars.rs`: no function on Wrath.

## Known gaps

- A change of the client string in Lua does not change the separator.
- UNKNOWN: the native errors.
