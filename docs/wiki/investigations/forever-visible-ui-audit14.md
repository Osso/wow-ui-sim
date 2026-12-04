# Forever visible UI audit 14 — macro mutations

VERIFIED: on the pinned Forever 70707 source, the original macro grid stops at the count returned by GetNumMacros. Clearing a row without moving survivors therefore hides a later record and leaves the details of the deleted row. The original edit dialog subtracts its macro tab base from EditMacro's returned index; the previous zero-result implementation aborted the refresh.

INFERRED: the shared Rust macro mutation model now compacts the affected partition and remaps the surviving cursor, running macro and action associations. Successful EditMacro returns the one-based index and accepts the icon selector's numeric file ID. Retail uses the same original consumer operations. Exact native ordering and reference behavior remain UNKNOWN.

## Sources

- [Macro panel mutation contract](../../specs/macro-panel-mutations.md)
- [Macro action text](../../specs/action-text.md)
- [Macro actions and textures](../../specs/macro-action-textures.md)

## See Also

- [[forever-visible-ui-audit13]] — preceding original-consumer audit
