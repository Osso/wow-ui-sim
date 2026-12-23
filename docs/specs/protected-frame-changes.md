# Protected frame changes in combat

A frame is protected when it is protected itself, has a protected descendant, or
is anchored to a protected frame. Lockdown means the player is in combat.

## Attributes

`CanChangeAttribute()` returns one boolean. It is `false` only when the frame is
protected, the caller is tainted and lockdown is active. In all other cases it is
`true`.

`SetAttribute` and `SetAttributeNoHandler` use the same decision. A refused write
changes nothing and raises no error.

## Protected state

`CanChangeProtectedState()` returns `false` for a protected frame in lockdown,
also to a secure caller. A secure caller can still call the protected methods.

## Evidence

- VERIFIED on Mists 5.5.4.70631 (clean-room 103): the decision above, and that
  the two setters use the same test as `CanChangeAttribute`.
- VERIFIED on Mists (clean-room 103): the `CanChangeProtectedState` result for a
  secure caller.
- INFERRED: the other client profiles use the same rule.
- UNKNOWN: behavior on forbidden frames, and whether the result can be secret.
