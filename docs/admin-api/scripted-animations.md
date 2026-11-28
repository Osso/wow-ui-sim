# Scripted animation effects

`A_Admin.SetScriptedAnimationEffects(effects)` supplies Retail and WoW Forever scripted-animation records for `C_ScriptedAnimations.GetAllScriptedAnimationEffects()`.

- `effects` is an ordered array of records with the required fields `id`, `visual`, `visualScale`, `duration`, `trajectory`, `yawRadians`, `pitchRadians`, `rollRadians`, `offsetX`, `offsetY`, `offsetZ`, `animation`, `animationSpeed`, `alpha`, and `useTargetAsSource`.
- Optional fields are `startBehavior`, `startSoundKitID`, `finishEffectID`, `finishBehavior`, `finishSoundKitID`, `startAlphaFade`, `startAlphaFadeDuration`, `endAlphaFade`, `endAlphaFadeDuration`, `animationStartOffset`, `loopingSoundKitID`, and `particleOverrideScale`.
- Passing `nil` clears the supplied records and restores the generated Retail catalog or the empty Forever catalog. No native Forever catalog is supplied.

This setter is simulator-only. The Forever declaration is `ScriptedAnimationsDocumentation.lua:11–16`; its selected `Blizzard_SharedXML/ScriptedAnimations/ScriptedAnimationEffects.lua:229` consumes the same records. PTR behavior is unchanged.
