# Shared Retail atlas data

## Contract

`client-ptr`, `client-wowforever`, `client-mists`, `client-era` and `client-anniversary` have their own tables ([PTR](ptr-atlas-data.md), [Forever](forever-atlas-data.md), [Classic](classic-atlas-data.md)). `client-retail` and `client-wrath` use this one.

The shared atlas data uses Wago DB2CSV exports for Retail build 12.1.5.70448. The older local 70575 export is retained as historical evidence, not used for generation. Retail `UiTextureAtlas` contains `ID,FileDataID,AtlasWidth,AtlasHeight,UiCanvasID`; it has no atlas-set column. `--no-atlas-sets` skips set filtering and does not require that column. Without the option the column remains mandatory. `UiCanvasID` is present and remains required.

Element 35032, member 38450, atlas 3956 provide `common-sidetab`: 45×60, atlas 128×128, FDID 8033669 (`interface/common/commonsidetab.blp`), bounds 48,93,1,61. PTR 12.1.7.70493 has identical element, member and common atlas fields. PTR adds `UiTextureAtlasSetID=0` to atlas 3956; Retail has no set column.

## Reproduction

Source exports, listfile subset, URLs and hashes are in `data/db2/retail-12.1.5.70448/`. Run:

```text
wow-cli generate atlas --csv-dir data/db2/retail-12.1.5.70448 --listfile data/db2/retail-12.1.5.70448/listfile.csv --no-atlas-sets --output crates/sim-data-profile/data/atlas.rs --elements-output crates/sim-data-profile/data/atlas_elements.rs
```

Member selection, element names and logical sizes follow the [member selection rule](forever-atlas-data.md#member-selection), including its known limit at high resolution. The committed tables are older than that rule until they are generated again. Three distinct FDIDs lack file mappings and keep their entries as `filedataid` paths.

`kiosk-bg` and `kiosk-button` use `interface/glues/charactercreate/kioskassets.blp` (FDID 5426612), a community-listfile path that the subset lacked.

## 70688 verification

**VERIFIED:** the Wago DB2CSV responses for all four atlas tables at build 12.1.5.70688 have the exact SHA-256 hashes recorded for 70448 in `data/db2/retail-12.1.5.70448/provenance.json`. All four responses at 70961 also have the same hashes. Regeneration with the listed source subset and 70688 responses produces byte-identical atlas and element outputs. No coordinates or test expectations change.

The cached `interface/collections/uicampcollection.blp` (FDID 6375814) differs in size from the exported atlas row: cached 512×1024, CSV 1024×1024. A fresh installed Retail 70961 CASC extraction failed at its root archive lookup; whether the cache is stale or the external data is inconsistent remains UNKNOWN. Do not apply guessed subrects.
