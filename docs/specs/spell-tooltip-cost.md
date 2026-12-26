# Shared spell-tooltip cost eligibility

`C_TooltipInfo.GetHyperlink` and `GetSpellByID` share resource-cost eligibility.
WM98 native control-flow evidence covers Forever 1.60.1.70707, Retail 12.1.5.70688
and PTR 12.1.7.70668. It rejects an unconditional hyperlink-cost exclusion.
[The historical audit](../wiki/investigations/patch-6-2-0-api-audit.md) explains
why the older frame-method note is not a modern data-getter oracle.

## What it must do

- [x] Use one cost producer for all profiles and both spell-data getters.
  `isLink` and `dontOverride` do not exclude cost text.
- [x] Exclude cost text when mode is 1, content suppression is set, or
  SpellMisc attribute group 9 mask 32768 is set. Other modes and masks alone
  must not suppress the existing eligible cost fixture.
- [x] Read supplied context first, otherwise normal mode 0 with content
  suppression clear. Normal getter defaults are source-backed by WM98.
- [x] Read source attribute group 9 from generated CSV build 12.1.5.70391 or
  the selected Forever spell cache. Preserve absent-row identity as `None`.
  **UNKNOWN:** `unknown_spell_attributes_9` treats an absent attribute row as
  clear bits; this is the sole missing-attribute seam, not native parity.
- [ ] Show the cost of the client table (`data/spell_power/`) on the line after
  the name, for example `25 Mana`, when no host supplies a text. An empty host
  text hides the line. Not compiled.
- [ ] The amount is the `cost` of `C_Spell.GetSpellPowerCost`. INFERRED: it has the
  digit groups of the spell texts (`1,250 Mana`; Wrath has plain digits).
- [ ] A cost with a required aura shows only while the player has that aura. No cost
  that applies, or an amount of 0, gives no line. The cast row then follows the name.
- [ ] Only a spell with exactly one cost that applies has the line, without a part per
  second and without an optional part, and with a power that has one plain text
  (`MANA_COST`, `RAGE_COST`, ...). The texts of the other costs are UNKNOWN: no line.
- Limit: a percentage of the base mana uses the maximum mana, because the simulator
  has no base mana. The tooltip then agrees with `C_Spell.GetSpellPowerCost`, but the
  number can differ from the client.

## How it works

- [Historical tooltip audit and WM98 correction](../wiki/investigations/patch-6-2-0-api-audit.md)
- [Lua API environment](../lua-api.md)

## Implementation inventory

- `src/c_api/spell_tooltip_cost.rs`: shared mode/content/attribute gates and
  the one named absent-attribute seam.
- `src/lua_api/globals/missing_surface/tooltip_info/spell.rs`: shared DTO producer;
  `spell_cost_text` also gives the row of the Wrath spellbook.
- `src/c_api/spell_affordability.rs`: the costs that apply and their amounts.
- `src/spell_description_resolver/amount_text.rs`: the digit groups.
- `src/lua_api/state{,/sim_state}.rs`: supplied per-spell cost context.
- `src/bin/wow_cli/gen_spells.rs`: full and attribute-only generation paths.
- `crates/sim-data/data/spells.rs`: source-backed optional attribute group 9.
- `src/forever_spell_runtime.rs`: retains cached Forever Attributes_9.
- `src/spell_lookup.rs`: supplement rows explicitly lack attribute provenance.

## Tests asserting this spec

- `src/c_api/spell_tooltip_cost_tests.rs`: both public getters, positive and
  negative gate controls for a host text and a table cost, the empty host text, and
  the costs without a known text.
- `tests/tooltip_spell_cooldown_lines.rs`: the row of each client, a spell without a
  cost, and a cost with an aura.
- `tests/wrath_spellbook_catalog.rs`: the row in the Wrath spellbook.
- `src/loader/tests/wow_api_tooltip.rs`: item/spell link payload, cost, cast text.
- `tests/patch_6_2_0_behavior.rs`: short/full links, cost retention, direct-query
  restoration and frame spell identity through the shared simulator producer.
- `src/bin/wow_cli/gen_spells.rs` tests: signed attribute masks, default-difficulty
  selection, attribute-only byte preservation and idempotence.

Bounded proof on runtime `d4fde71d1`: Forever targeted 18/18; Retail library
2206/0/1 plus cost gates, bare links and original prefork consumer; PTR library
2202/0/1 plus cost gates and bare links. Library counts include two new WM98
tests. These are simulator tests, not new native runtime observations.

## Known gaps (current cycle)

- [ ] PTR native evidence is build 70668, not pinned simulator UI 70493.
- [ ] Clean-room question 321: several costs, costs per second, optional costs, runes,
  negative amounts, the large text forms and the range on the same line.
- [ ] WM98 is native local control-flow evidence, not observed client Lua output.

## Out of scope

Range/cast text rules, override selection, special effect-215 rewards, native
cost/range row placement and historical 6.2.0 frame-method conformance remain
separate contracts. The current frame presentation delegates to the shared DTO;
these tests do not claim independently observed native frame behavior.
