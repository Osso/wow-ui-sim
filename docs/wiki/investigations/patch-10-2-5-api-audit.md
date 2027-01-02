# Patch 10.2.5 API page audit

Page 564286, revision 5993852 (March 24, 2024, 16:20:32 UTC), retrieved October 7, 2026 UTC. Branch p1025-page starts from master 9d1a36178. Default retail carries 12.1.0, not reconstructed 10.2.5.

## Source and accounting

59 inventory occurrences: 43 added, 13 removed, three changed. All eight header counts match. Seventeen later registers, 10.2.6 through 12.1.0, supersede chronologically. 10.2.6 was added at integration after its audit merged; the sweep still passes with the same fourteen exact gaps, matching the read-only prediction that no 10.2.5 gap symbol appears in the 10.2.6 register.

415 unique source IDs: 59 inventory + 356 extract. Ledger: 35 partial-development-green, ten bounded-coverage, 96 audit-pending and 274 metadata-only. Extract scout assigns all 356 IDs exactly once: 82 substantive contracts pending, 274 editorial/documentary occurrences. The 253-row Blizzard Docs section records documentation backfill, not newly added runtime functions; every identity remains retained with no runtime credit. No inventory publication probe implies populated DTOs, enum values, signatures, security or native behavior.

Original extractor erased XML and rewrote Lua long-bracket literals as wiki links. Opt-in `--preserve-examples` retains both fenced examples verbatim. Default mode is unchanged so existing capture reproduction is unaffected. Added fixture fails before this option and passes afterward. Page register parser unchanged.

## Gap review

Discovery: 45 OK / 14 failures. Four VertexColor failures used an invalid frame factory. VertexColor is a texture animation; corrected factory reaches actual missing endpoints rather than reporting an unknown frame kind. All four were real publication gaps in that historical discovery. No runtime closure, placeholder or vendor edit was established by that audit. The later committed [VertexColor implementation](../systems/lua-api.md#vertexcolor-animation--implementation-runtime-proof-pending) supplies the endpoints and Lua/XML tick path; [behavioral contract/evidence](../../specs/vertex-color-animation.md) remains separate. Six selected tests reached RED at missing `SetStartColor`; production GREEN has not yet run, and frozen publication accounting is not reconciled here.

[Per-ID review](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/10.2.5-session-2026-10-07/p1025-gap-review.json) distinguishes absent explicit namespace producers from lookup autostubs. Item effective stats/deltas/set bonuses need item-instance metadata and specialization relations. Ping cooldown dispatch and measured texture-kit data are missing. Voice transcription needs session/provider activity. UnitSetRoleEnum needs assigned group-role state, not conversion over the existing unmodeled role getter. VertexColor needs endpoints and interpolation/restoration across Lua/XML, not merely its enum variant.

UnitAura, UnitBuff and UnitDebuff remain simulator-native legacy functions, not cached deprecation wrappers. Current qualified cached searches find no actual retail global consumer; retirement requires coordinated simulator-owned Admin/test migration and classic-preserving gating, not deleting a shared registration. `src/lua_api/globals/admin_buffs.rs:116` uses UnitDebuff; `src/mists/compat_bootstrap.lua:853-855` wraps the three legacy functions. This is a deferred migration, not a claim Blizzard still consumes them. Existing cached wrappers untouched. FillLocalizedClassList cached hits are flavor files and its deprecation wrapper; UnitAuraSlots has only a comment hit. [Exact searches](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/10.2.5-session-2026-10-07/p1025-retirement-consumers.json).

[Extract scout](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/10.2.5-session-2026-10-07/p1025-extract-scout.json) separates endpoint animation, color-picker migration, unit-token ping routing, insecure-call permission, secure-CVar hotfix, enum literals, populated DTO fields and legacy deprecation semantics. Current cached color-picker/hex consumer is tested separately; identical historical optional parameters/native behavior remain pending.

## Verification

At `92cbdbfc1`, seventeen isolated sweeps pass exact fixtures; [table](../../specs/patch-10-2-5-publication-sweep.md#local-proof). Factory regression fails before correction and passes afterward at unchanged relevant scope `bc83465e5`. One-row negative control changes C_LFGInfo.IsInLFGFollowerDungeon added → removed: exactly one new failure, no resolved failure, 14 → 15 and expected exit 101. Full cached Game color-picker setup/hex/callback prefork passes. Initial test expected lowercase; unchanged cached CreateColor:GenerateHexColorNoAlpha uses uppercase, so test corrected without runtime changes. Nineteen parser/extractor fixtures pass; all seventeen registers regenerate byte-identically and all 101 existing later source/register/coverage/fixture inputs match branch-base Git blobs. Formatting and Mists tests check pass with zero non-vendor warnings; six iced vendor manifest deprecations and summary remain unsuppressed. Separate retail binary build passes; bounded startup exits 0 with JSON `[]`. Changed Rust audited manually with no readability violations. [Proof ledger](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/10.2.5-session-2026-10-07/p1025-proof.json) retains command, exact revision, scope, results and invalidated RED runs. [Contract](../../specs/patch-10-2-5-publication-sweep.md) lists required tests. Artifact validation passes at `9fd2144e6`: all 415 IDs, seventeen chronological sweeps, fourteen gaps, exact negative control, proof source hashes and 101 retained inputs. [Result](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/10.2.5-session-2026-10-07/p1025-validation-result.json) retains output and revision; later edits only retain this result/proof and documentation. No native or independent acceptance claim.

Every command uses explicit cwd p1025-page and own target. Worktree creation used prescribed canonical Git metadata operation with cwd in empty destination. No canonical working files, sibling worktrees, cache/vendor Lua or Wowless modified; no full suite, agents/models, push or merge.

## Sources

- [Provenance](../../../data/third-party/warcraft-wiki/patch-api/sources/10.2.5-api-changes.provenance.json).
- [Coverage ledger](../../../data/project/patch-api/sources/10.2.5-page-coverage.json).
- [Publication contract](../../specs/patch-10-2-5-publication-sweep.md).
- [Register](../../../data/project/patch-api/sources/10.2.5-wikitext-register.json).
- [Verbatim-code extract](../../../data/third-party/warcraft-wiki/patch-api/sources/10.2.5-api-changes.txt).
- [Artifact validator](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/10.2.5-session-2026-10-07/p1025-validate.py) — source hashes, all 415 IDs, exact chronological sweeps/gaps, negative control, proof scopes and 101 retained inputs.
- [10.2.6 comparison](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/10.2.5-session-2026-10-07/p1025-possible-1026-supersessions.json) — read-only register fingerprint, no matching gap symbols.

## See Also

- [[patch-10-2-7-api-audit]] — accounting and current-retail chronological supersession.
- [[patch-11-0-0-api-audit]] — proof and exact-fixture conventions.
- [[client-profiles]] — classic boundaries.
