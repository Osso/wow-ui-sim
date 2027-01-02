# Secret casts, auras and cooldowns of spells

The client flags some spells in `SpellMisc.Attributes_15`: cast, aura or cooldown always
secret, or never secret. `C_Secrets` reports the flag, and the readers follow it. Retail, PTR and Forever.

## What it must do

- [ ] `GetSpellAuraSecrecy` and `GetSpellCastSecrecy` return `AlwaysSecret` (1) or `NeverSecret` (0)
  for a flagged spell, and `ContextuallySecret` (2) for the others. A spell with both flags is always
  secret (WM61 S8).
- [ ] An aura of an always secret spell is secret, one of a never secret spell is public. Any other
  aura is secret while Combat, Encounter, ChallengeMode or PvPMatch is Active in
  `C_RestrictedActions`; Map and the state Activating do not count. VERIFIED in all three clients.
- [ ] `ShouldAurasBeSecret` gives that state. While it is true, an add-on gets an error from the aura
  readers that need access, and cannot use a frame with `DenyTaintedAccessWhenAurasAreSecret`.
  INFERRED on Forever: error text and frames are as on Retail.
- [ ] `ShouldUnitSpellCastBeSecret` follows the cast flag first, then the unit: false for the player
  and the units of the player. `UnitCastingInfo` and `UnitChannelInfo` of an always secret spell are
  secret for add-ons.
- [ ] `UNIT_SPELLCAST_*` events of an always secret spell have a secret cast GUID, spell, target name,
  interrupter and completion flag, for every handler. The cast bar ID is public (documentation:
  `NeverSecret`). INFERRED: the unit is public.
- [ ] `GetSpellCooldownSecrecy` returns the cooldown flag in the same way. The cooldown, charge, count
  and loss of control readers of a spell, spell book item or action follow the flag first, then the
  [cooldown restriction](cooldown-restriction.md). So do `ShouldSpellCooldownBeSecret`,
  `ShouldActionCooldownBeSecret` and `ShouldSpellBookItemCooldownBeSecret`.
- [x] Spell identifiers are the ones of `C_Spell`; an unresolved one gives nil for auras. The native
  behavior for unknown identifiers is not verified.
- [x] The namespace exists before the secure environments are copied; `AuraContainerUtil` of the
  client uses the never secret flag.

## Data

One table and one provenance file for each client, from its own build. The provenance has the build,
the hashes and the number of spells for each flag. Forever has each flag on one spell.

```text
python3 tools/gen_spell_secrecy.py --input SpellMisc.csv --flags SpellAttributes15.dbdf \
  --definitions-tree tree.json --build 12.1.5.70688 --client retail
```

`SpellMisc.csv` is `spell_misc_url` of the provenance file, `tree.json` is the GitHub tree of
`wowdev/WoWDBDefs` (`git/trees/master?recursive=1`).

## Not done

- [ ] Combat, Encounter, ChallengeMode and PvPMatch do not start the cooldown restriction, although
  the documentation of `SecretWhenCooldownsRestricted` says so; a scenario sets it.
- [ ] Which fields of a secret aura stay public is not known.

## Source and tests

- `src/c_api/c_secrets.rs`, `crates/sim-combat/src/c_api/secrets_queries.rs`, `src/c_api/unit_aura_access.rs`
- `crates/sim-data-profile/data/blizzard/spell_secrecy_*.rs`, `data/blizzard/spell_secrecy_*.provenance.json`
- `tests/spell_aura_secrecy.rs`, `tests/forever_aura_secrecy_predicate.rs`,
  `tools/tests/test_gen_spell_secrecy.py`
