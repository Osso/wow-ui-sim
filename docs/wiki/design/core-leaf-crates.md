# Core leaf crates

The simulator core is ten crates. An edit in one of the eight leaves compiles that leaf, `wow-ui-sim-core` and the programs again, not the rest of the core.

| Crate | Lines | Main contents |
|---|---:|---|
| `sim-base` | 155,792 | `SimState` and its defaults, `Frame`, the widget registry, layout, types and helpers that two or more crates use |
| `sim-system` | 54,224 | `Enum` data, strings, security, client and CVar functions, `C_Intl`, admin functions |
| `sim-combat` | 54,340 | Spells, spell book, talents, auras, action bars, combat |
| `sim-loading` | 33,595 | Addon loader, bytecode cache, Blizzard UI cache, workarounds, secure publication |
| `sim-items` | 60,644 | Items, item tooltips, bags, mail, auctions, artifacts |
| `sim-social` | 61,098 | Friends, chat, guild, calendar, group finder, PvP, store |
| `sim-frames` | 58,795 | Frame methods, `CreateFrame`, templates, tooltip measurement |
| `sim-quests` | 52,482 | Quests, maps, UI widgets, garrison, scenarios |
| `sim-housing` | 34,638 | Housing, transmog, character creation, stable, pets |
| `wow-ui-sim-core` | 96,450 | `src/`: start-up, registration order, code that uses several leaves |

Lines of Rust, tests in the files included, on the divided tree of `89c3040ff0`, without `src/bin`.

## Rules

- The direction is `sim-base` ← leaf ← `wow-ui-sim-core`. A leaf never uses another leaf. Code that needs two leaves is in the top crate; code that
  two leaves need is in `sim-base`.
- Each crate has the same module tree. `c_api::c_map` can have one part in `sim-base`, one in `sim-quests` and one in `src/`. To find an item,
  search its name in `src` and `crates`, not its old path.
- The old module re-exports each moved item by name. So `wow_ui_sim_core::...` paths of other crates and tests did not change. Do not use a wildcard
  re-export: it hides two items with the same name.
- New code goes into the leaf of its domain. Use `sim-base` only if a second crate needs it: each edit there compiles all ten crates.
- An item that another crate uses is `pub`. This is no promise to addons or to users of the library.
- A test helper that tests of another crate use has the gate `any(test, debug_assertions, feature = "test-support")`. `cfg(test)` is only true in the
  crate under test.
- All crates have the features of `wow-ui-sim-core`, which turns them on. The client profile is selected as before.
- Source paths in programs and tests start at `WOW_UI_SIM_SOURCE_ROOT`, not at `CARGO_MANIFEST_DIR`.

## Compile effect

An edit and the compile after it, all test programs (26 before, 35 after), 10^9 user instructions, stock compiler, Retail, one sample each,
earlier base `49362fc7be`:

| Edit | Before | After |
|---|---:|---:|
| a timer function (`sim-system`) | 1,196 | 264 |
| `get_width` (`sim-frames`) | 950 | 264 |
| an item function (`sim-items`) | 850 | 264 |
| a function of the top crate | 379 | 252 |
| a tooltip function (`sim-base`) | 670 | 392 |
| `Frame` (`sim-base`) | 3,176 | 2,836 |

Before the split the first four edits were in the same crate, so their spread (379 to 1,196) has an unknown cause. Against the lowest value the gain is
30 to 34 %. `Frame` gains little because all crates use it. Seconds depend on the load of the machine and are not compared here.

## See also

- [[api-domain-crates]]: crates without Lua
- [[generated-data-crates]]: generated tables
- [Widget, texture and render crates](core-crate-boundaries.md)
