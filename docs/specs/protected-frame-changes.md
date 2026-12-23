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

## Wrath `AllowAttributeChanges`

Only Wrath has this frame method. The vendor `SetupUnitButtonConfiguration`
(`FrameXML/SecureTemplates.lua:691-695`) calls it on a new group header child
before the addon's `initialConfigFunction`, so that this function can set
attributes on the protected child in combat.

All of this is INFERRED; native behavior is UNKNOWN (clean-room 103):

- Only a secure caller grants. A tainted call does nothing.
- The grant permits `SetAttribute` and `SetAttributeNoHandler` on that frame, and
  `CanChangeAttribute()` returns `true` for it. Its children and other protected
  methods get no permission.
- It ends when the outermost script or event handler that granted it returns. A
  grant made outside every script is dropped.
- It returns nothing.

Limit (INFERRED; native behavior UNKNOWN): the permission stays open until the
outermost script returns, also when `initialConfigFunction` raises an error. An
addon script that causes a header update in combat, for example through an event
that fires synchronously, can then set attributes on the new child until that
script returns.

## Evidence

- VERIFIED on Mists 5.5.4.70631 (clean-room 103): the decision above, and that
  the two setters use the same test as `CanChangeAttribute`.
- VERIFIED on Mists (clean-room 103): the `CanChangeProtectedState` result for a
  secure caller.
- INFERRED: the other client profiles use the same rule.
- UNKNOWN: behavior on forbidden frames, and whether the result can be secret.
