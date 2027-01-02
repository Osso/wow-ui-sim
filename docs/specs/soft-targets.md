# Soft targets

The client can select an enemy, a friend and a unit to interact with, without a click of the player. Evidence: clean room answers 714 (A, B), 647 (A), 656 (Q9) and 328 (A), VERIFIED on Retail and Forever unless a line says INFERRED.

- [ ] `softenemy`, `softfriend` and `softinteract` are unit tokens for three separate units. A target does not hide them. There is no `softtarget` token.
- [ ] `SoftTargetEnemy`, `SoftTargetFriend` and `SoftTargetInteract` allow their kind: 0 never, 1 with a gamepad, 2 with keyboard and mouse, 3 with both. INFERRED: the input device is the one of `IsUsingGamepad`.
- [ ] With `SoftTargetWithLocked` 0, a target that the player chose clears all three.
- [ ] `SoftTargetForce` makes a soft unit the target: bit 1 the enemy, then bit 2 the friend. Such a target is loose. A target that the player chose stays. `PLAYER_TARGET_CHANGED` comes before the soft events.
- [ ] One refresh sends, in this order and only for a changed unit: `PLAYER_SOFT_INTERACT_CHANGED(oldGUID, newGUID)` with nil for no unit, `PLAYER_SOFT_ENEMY_CHANGED()`, `PLAYER_SOFT_FRIEND_CHANGED()`.
- [ ] `TargetUnit("softenemy")` makes the unit a chosen target and sends no soft event.
- [ ] `TargetToggle()` keeps a loose target as a chosen one (INFERRED: without an event). Otherwise it clears the target and takes the soft enemy, the soft friend or the soft interaction unit.
- [ ] A helpful spell without a named unit goes to a friendly target, else to the soft friend, else to the target. INFERRED on the clients other than Retail.
- [ ] `A_Admin.SetSoftTargets(enemy, friend, interact)` is one refresh: each argument is the token of an existing unit or nil.

Not modelled: the simulator has no world, so it does not search for soft units by range and angle, and a changed setting counts at the next refresh. `SoftTargetMatchLocked` is not read. The GUIDs of `PLAYER_SOFT_INTERACT_CHANGED` are not secret. A soft unit that is only in the enemy list (`enemy1`) has its name and GUID and can be attacked; its other values come when it is the target.
