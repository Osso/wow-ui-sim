# Movement

### A_Admin.SetMoving(moving)

Toggles the player movement state.

- **moving** `boolean`
- **Affects:** `IsPlayerMoving()`
- **Example:** `A_Admin.SetMoving(true)`

### A_Admin.SetMounted(mounted)

Supplies the player's mounted state. `true` mounts the player without a mount of the journal; an active mount stays. `false` ends the active mount as a dismount does, with its aura and its events.

- **mounted** `boolean`
- **Affects:** `IsMounted()`; `false` also the active mount of `C_MountJournal`
- **Example:** `A_Admin.SetMounted(true)`

### A_Admin.SetFlying(flying)

Toggles the player's flying state.

- **flying** `boolean`
- **Affects:** `IsFlying()`
- **Example:** `A_Admin.SetFlying(true)`

### A_Admin.SetFalling(falling)

Toggles the player's falling state.

- **falling** `boolean`
- **Affects:** `IsFalling()`
- **Example:** `A_Admin.SetFalling(true)`

### A_Admin.SetSwimming(swimming)

Toggles the player's swimming state.

- **swimming** `boolean`
- **Affects:** `IsSwimming()`
- **Example:** `A_Admin.SetSwimming(true)`
