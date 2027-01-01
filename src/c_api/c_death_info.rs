//! Corpse coordinates from explicit observations and existing death state;
//! self-resurrect options from host inputs. Wrath reads them through `HasSoulstone`.
//!
//! `C_DeathInfo.GetSelfResurrectOptions` (DeathInfoDocumentation.lua:55 on
//! Retail and Forever, `MayReturnNothing`) returns the `SelfResurrectOption`
//! records supplied by `A_Admin.AddSelfResurrectOption(name, optionType, id,
//! canUse, isLimited, priority)` in supply order; `A_Admin.ClearSelfResurrectOptions()`
//! removes them. INFERRED R88g9 (native evidence pending): without a supplied
//! option the call returns nothing, which the DEATH dialog treats as no option.
//!
//! `C_DeathInfo.GetCorpseMapPosition(uiMapID)` (DeathInfoDocumentation.lua:10-22,
//! byte-identical on Retail and Forever) reads the corpse observations supplied by
//! `A_Admin.SetCorpseMapPosition(uiMapID, x, y)`; `A_Admin.ClearCorpse()` removes
//! the corpse. INFERRED R88g9 (native evidence pending): a supplied position also
//! marks the corpse as available, the same flag `RetrieveCorpse` clears.

pub(crate) use sim_quests::c_api::c_death_info::register;
pub(crate) use sim_quests::c_api::c_death_info::register_admin;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod graveyards;
