# Video capabilities

These inputs supply graphics capabilities to the original Settings consumer. The simulator does not query the renderer or device for them. The defaults are the results of a normal desktop. The `A_Admin` setters exist on Retail, PTR and Forever.

VERIFIED (clean room request 108) on Mists 5.5.4.70631, Retail 12.1.5.70688 and Forever 1.60.1.70707: the globals of the next three sections exist and have the given shapes. INFERRED: PTR follows Retail. UNKNOWN: Era and Anniversary; their `Graphics.lua` is the same file as on Mists, thus they follow Mists. Wrath has no caller and does not publish them.

## Graphics setting options

`IsGraphicsSettingValueSupported(cvar, optionIndex[, isRaid])` returns one number: 0 is supported (INFERRED), 1 is an index past the last option, 42 is an unknown setting. A wrong type of the first two arguments raises a usage error.

- The name is case-sensitive. It starts with `raidGraphics` if `isRaid` is true, else with `graphics`.
- The index starts at 0. A fraction is cut, and a negative index acts as 0.
- `src/c_api/video_capabilities/setting_options.rs` has the settings and the number of options of each client. On Mists, `ViewDistance` exists only for raids, and its options 4 to 8 return 1.
- `VideoCapabilityBytes::graphics.quality_option_codes` supplies codes of other hardware, for example without compute support.

## Image-based antialiasing

**VERIFIED — Forever 1.60.1.70707 (R88fy):** `AntiAliasingSupported()` returns three booleans. The first is always `true`; the next two come from runtime renderer/device helpers. **INFERRED — Forever 1.60.1.70707 (R88fy):** the cached `Graphics.lua` consumer maps those helper results to CMAA and CMAA2 options; the source-build identity was not verified in the answer.

**INFERRED — simulator default:** both supplied CMAA values default to `true`, the result of a normal desktop.

`A_Admin.SetAntiAliasingSupported(cmaa, cmaa2)` supplies the second and third return values. The first return value remains `true` (VERIFIED on Forever; INFERRED on Retail, where the consumer adds FXAA unconditionally).

```lua
A_Admin.SetAntiAliasingSupported(true, false) -- offer CMAA, but not CMAA2
```

## Multisample antialiasing

**VERIFIED — Forever 1.60.1.70707 (R88fy):** `MultiSampleAntiAliasingSupported()` returns three values for each supported level and returns no values when no candidate passes. **INFERRED — Forever 1.60.1.70707 (R88fy):** the cached Settings consumer uses each triple as MSAA quality, sample count, and coverage count; its source-build identity was not verified in the answer.

**INFERRED — simulator default:** `"1,0", 2, 2, "2,0", 4, 4, "3,0", 8, 8`, the result of a normal desktop; the levels depend on the driver. **VERIFIED — Forever (clean room request 108):** the client returns no values on any hardware, thus the list is empty there. A group supplied on Forever has no native equivalent; it only shows the options of the original panel.

Supply groups in display order. `msaaQuality` is passed to the original consumer's `SplitMSAA`; `sampleCount` and `coverageCount` are formatted with `ADVANCED_ANTIALIASING_MSAA_FORMAT`.

```lua
A_Admin.SetMultiSampleAntiAliasingSupported({
    { msaaQuality = "1,0", sampleCount = 4, coverageCount = 0 },
    { msaaQuality = "2,2", sampleCount = 8, coverageCount = 2 },
})
```

## Monitors

VERIFIED on Mists 5.5.4.70631 and PTR 12.1.7.70668 (clean room request 104), INFERRED on the other clients. Wrath does not publish these globals.

- `GetMonitorCount()` returns the number of monitors plus 1. The simulated host has one monitor, thus 2.
- `GetMonitorName(index)` returns a name or nil and a boolean (INFERRED: primary). Index 1 is an unnamed copy of the primary monitor; the monitors start at index 2. An index outside the list returns nil and false. An argument that is not a number returns no values.
- "Generic PnP Monitor" becomes nil. Equal names get the suffixes ` [1]`, ` [2]`. A name has at most 127 bytes.

`VideoCapabilityBytes::monitors` supplies other monitors in Rust tests.

## Graphics settings queries

VERIFIED on Mists 5.5.4.70631 and PTR 12.1.7.70668 (clean room request 104), INFERRED on the other clients. Wrath does not publish these globals.

- `IsGraphicsCVarValueSupported(cvar, value)` returns one number, an error code. INFERRED: 0 is supported and 2 is unsupported. A CVar outside the list returns 0. `VideoCapabilityBytes::graphics.supported_options` supplies the list.
- `GetGraphicsCVarValueForQualityLevel(cvar, level[, raid])` returns one number for levels 0 to 9 and no values for other levels. An unknown CVar returns 0. INFERRED: Forever and the classic clients use the Retail steps below.
- `GetCurrentGraphicsAPI()` returns "D3D11", "D3D12", "MTL", "MetalLegacyTombstone" or "Unknown". The simulated host has no supplied API, thus "Unknown".
- An argument of a wrong type is an error.

## Retail graphics presets

INFERRED: PTR reads these Retail 70688 rows too; the component table is not a public DB2 table.

VERIFIED (R88h240, Retail 70688): `GetGraphicsCVarValueForQualityLevel(name, index[, raid])` reads a numeric component step at a zero-based index from 0 to 9, with separate normal and raid contexts. A valid index with an unknown name returns one zero; an invalid index returns no values. The getter does not apply settings.

VERIFIED (70688 component tables): each context has 13 public groups and 10 presets. Preset 0 starts at step 0; the step advances once when any component in the group changes. The simulator reads the [converted preset projection](../../data/blizzard/retail-70688-graphics-preset-projection.rs), not host overrides or live or default CVar values.

VERIFIED (R88h244, Retail 70688): public CVar names compare byte-exactly, but the native ASCII-mode preset scan matches component names without regard to case. The simulator projects that mode: `RAIDSSAO` matches `RAIDssao` and returns `0,0,0,1,2,3,3,4,4,4` at indices 0–9. The comparison mode in a particular live client is UNKNOWN.
