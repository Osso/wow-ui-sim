# Virtual gamepad runtime

The Retail and Forever simulator virtual controller supplies a device identity, configuration catalog and output state. The [contract](../../specs/virtual-gamepad-runtime.md) records inference boundaries.

## Content

`scenario_observations::GamepadRuntime` stores staged and applied configuration maps keyed by optional vendor/product IDs. The config decoder takes a copy of the documented fields; `GetConfig` allocates response tables. `ApplyConfigs` copies the staged catalog and publishes `GAME_PAD_CONFIGS_CHANGED`. The mapped-state reader uses the applied label of the most specific matching config, while the independent [mapped-stick snapshot](gamepad-mapped-state.md) continues to represent supplied samples.

`A_Admin.SetVirtualGamepad` accepts JSON fields `id`, `vendorId`, `productId`, `name`, `labelStyle` and `defaultLed` (three numbers). JSON `null` clears the active device. A host replacement clears the LED override and vibration output. `A_Admin.GetVirtualGamepadVibration` reads an output intensity by vibration type. Neither path polls or changes host hardware.

## Sources

- [Virtual gamepad runtime contract](../../specs/virtual-gamepad-runtime.md) — pinned declarations and evidence limits.

## See Also

- [[gamepad-mapped-state]] — independent stick sample projection.
