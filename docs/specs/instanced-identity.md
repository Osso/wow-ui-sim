# Instanced-map identity secrecy

One rule on Retail, PTR and Forever (clean-room answer 644, static analysis; [retained 12.0.5 prose](../../data/third-party/warcraft-wiki/patch-api/sources/12.0.5-api-changes.txt), lines 197–199). The classic clients have no secret identity. [Input-token rejection](unit-name-secret-tokens.md) is a separate contract.

## What it must do

- [ ] VERIFIED: a unit identity is secret only while the addon restriction Map (type 4) is Active (2), and only for a unit whose GUID is not the player, an own pet or vehicle, a group member or the NPC of the interaction. Attackability, combat, encounter and challenge mode are no inputs.
- [ ] VERIFIED (Retail), INFERRED (PTR, Forever): each unit of a compound token such as `boss1target` must be public.
- [ ] VERIFIED: the rule covers `UnitName`, `UnitNameUnmodified`, `UnitFullName`, `UnitGUID`, `UnitClass` and `UnitClassBase`. `UnitName` of a player stays public in a PvP match (states 1 to 4).
- [ ] INFERRED: an instance (`A_Admin.SetInstanceInfo`, `A_Admin.SetInInstance`) sets the Map condition, a map of the type `none` does not. VERIFIED: map flag 512 frees a map; the simulator has no map row for the instance, so only `A_Admin.SetRestrictionContext` supplies the flag.
- [ ] Active host-owned party roster membership follows resolved GUID aliases across party/target/focus getters; player-owned GUID aliases are explicitly declared by the host.
- [ ] Host-recorded mind control neither removes an ally exemption nor creates a visitor exemption, even when the actual UnitCanAttack result changes.
- [ ] UnitName, UnitNameUnmodified, UnitPVPName, UnitFullName, UnitGUID and cached GetRaidRosterInfo names share the bounded identity policy while preserving current return arity and public payloads. Roster index 1 uses the existing player identity; index n > 1 uses party(n - 1), not an unmodeled raid-token GUID.
- [ ] Scoped GetRaidRosterInfo cached names use independent trusted host-secret results, so retained and newly created equal ordinary strings stay public; clearing classification makes new outputs public without declassifying retained results. All twelve returns and the eleven non-name fields are unchanged.
- [ ] Uncached roster names retain the public localized UNKNOWN sentinel regardless of classification; cache arrival applies the current cached-name policy live. See [roster cache contract](raid-roster-unknown-name.md).
- [ ] INFERRED: leaving the instance changes new getter results to public without declassifying retained secret results or poisoning equal ordinary literals and realm strings.
- [ ] INFERRED: the sibling host-owned identity_secret_guids set remains independent and overrides map exemptions. Secure and tainted callers receive the same classification without altering caller taint. No input unwrapping or caller-security bypass is added.

INFERRED policies: empty default player-owned/control context; existing party_group_active and party_members supply group membership using the existing synthetic party GUID provider. Host owns player-owned identity and control lifecycle. Explicit classification precedence is simulator policy, not native-verified semantics. Existing unresolved identities cannot be classified and retain existing absence/placeholder outputs; that is a known boundary, not an alternate classifier. Exempt membership is not inferred from a token spelling, friendliness or attackability.

## 12.0.1 creature identifier follow-up

- [x] `UnitCreatureID` returns nil whenever the shared host-backed unit identity is secret, for secure and tainted callers. Clearing the context restores the concrete creature ID without changing caller taint. Player GUIDs continue to yield nil.

Implemented from `retail-12-0-5`, the first supported epoch after 12.0.1; earlier epochs preserve their existing behavior. `tests/patch_12_0_1_extract2.rs::patch_12_0_1_creature_id_follows_identity_visibility` uses Hogger creature ID 448 and the existing instance context. RED on unchanged `edb893503` production; GREEN after the getter consumes the existing predicate. No additional identity classifier or world acquisition is introduced. [Per-row proof](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/12.0.1-session-2026-10-06/p1201-extract2-proof.json).

## How it works

- [Lua API architecture](../lua-api.md).
- [Retail secret-value contract](retail-secret-values.md).
- [Sibling identity-token contract](unit-token-identity-secrecy.md).

## Implementation inventory

- `crates/sim-base/src/lua_api/globals/real/instanced_identity.rs`: player-owned/control state and the shared predicate.
- `crates/sim-base/src/lua_api/state/sim_state.rs`, `src/lua_api/state.rs`: environment-local field and default construction.
- `src/lua_api/globals/unit_misc.rs`, `src/lua_api/globals/group_queries.rs`: actual getter outputs use trusted rilua host-secret string results, not permanently marked interned strings.
- `src/lua_api/globals/real/mod.rs`: module export, gated to retail-12-0-5 with profile-retail/client-ptr.

## Tests asserting this spec

- `tests/instanced_identity.rs`: six behavioral cases in the existing auto-discovered integration binary.
- `tests/security_api.rs`: three existing secrecy tests explicitly classify their fixture GUID instead of assuming every party token is secret.
- `tests/unit_name_secret_tokens.rs`: accepted input-authentication precedent; no changes proposed.
- `tests/raid_roster_identity_followups.rs`: authored roster public/group exemptions, explicit party/player GUID classification, equal-literal isolation, retained-output lifetime and cache transitions with twelve-result tuple controls. Round-100 execution: 0/5 RED before the producer; 5/5 GREEN after it, on ce418cbe4 plus this follow-up.

## Development proof and independent bounded acceptance — 2026-10-03

Commit `a4cce2db1`. RED: 0 PASS / 6 FAIL. GREEN: 6/6 inside a 404/404 run with control suites; `cargo fmt --check` exit0; startup `lua-errors` `[]`. This section supersedes any wording above that describes the slice as staged, unapplied or unrun.

Main accepts an independent GPT-6.1-sol source review (no test rerun): **ACCEPT WITH QUALIFICATIONS**, [report](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/12.0.5-session-2026-10-03/b98-verify-identity.md) SHA256 `70f728554b59a734ba418b08dbe1c668e3fd38c851f8ca831e4f915357516b36`. Partial: raid/pet/vehicle identities unmodeled and precedence inferred; default party names changed from secret to public on retail 12.0.5. Requirement checkboxes are left as authored; the report lists which are earned and to what bound. Bounded simulator proof, not native parity.

[Page accounting](../../data/project/patch-api/sources/12.0.5-page-coverage.json): prose-2026-04-10-197 partial-development-green, prose-2026-04-10-198 partial-development-green, prose-2026-04-10-199 partial-development-green under capability `instanced-identity`; **119 capabilities/362 IDs; 42 pending /262 bounded /23 partial /35 metadata**.

## Known gaps (current cycle)

- [x] Round-100 roster follow-ups: 0/5 RED with tests only on ce418cbe4; 5/5 GREEN after the shared predicate/wrapper producer. All eleven tuple-tail fields and localized UNKNOWN controls retained.
- [ ] Native-client classification, exemption precedence and output-lifetime proof remain absent.
- [ ] Raid, pet and vehicle GUID producers are not currently modeled by existing_guid_for_unit/guid_for_unit; no implementation credit for their identity categories. Their existing name outputs are not proof of independent identities.
- [ ] Quest NPC, arena, boss, nameplate and other token categories without actual resolved GUIDs remain unmodeled here.

## Out of scope

Pre-existing registry marks are not cleared; older/non-scoped profiles preserve cached roster-name registry marking and existing identity policy. Automatic world/roster acquisition, pet/vehicle/raid GUID synthesis, control spell mechanics, restoring historical attackable-only behavior, reverse-token policy redesign, other identity consumers, vendor edits and broader native-parity claims. Missing native identities cannot honestly be supplied by wrapping fixture constants or parsing token names.

## Existing-caller behavior change

Within the scoped retail epoch, party names are no longer automatically secret solely because of token spelling. Ordinary party/raid names outside instances become public absent explicit classification (raid aliases lack resolved GUIDs and remain a stated gap). Active roster membership supplies the group exemption without a duplicate membership set. Host must declare player-owned GUID aliases explicitly. Classified/instanced nongroup target/focus names and GUIDs become VM-owned secret outputs. Equal public literals are no longer incidentally marked by an identity getter, and retained secret outputs remain secret after context changes. Scoped cached GetRaidRosterInfo names now follow the same explicit GUID classification instead of marking every cached name secret. Unclassified player and party roster names become public; uncached UNKNOWN remains public. Other profiles preserve their previous name/GUID and cached-roster-name behavior. Existing security tests are already adjusted by explicit fixture state; accepted UnitName token-input tests and sibling reverse-party suppression stay unchanged.
