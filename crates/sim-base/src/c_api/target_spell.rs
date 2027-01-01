use crate::lua_api::game_data::CastRequest;

/// The cast that waits for its target. The flags are supplied; a cast of the player has none.
#[derive(Clone, Default)]
pub struct PendingTargetSpell {
    pub request: Option<CastRequest>,
    /// All events of the cast have this ID, from the start of the cursor to its end (VERIFIED on Mists,
    /// clean room answer 333, B6; INFERRED on the other clients).
    pub cast_id: u32,
    pub is_enchanting: bool,
    pub jumps_upgrade_track: bool,
    pub replaces_bonus_tree: bool,
    pub can_target_quest: bool,
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    pub checks_item_condition: bool,
}

impl PendingTargetSpell {
    pub(crate) fn of_cast(cast_id: u32, request: CastRequest, can_target_quest: bool) -> Self {
        Self {
            request: Some(request),
            cast_id,
            can_target_quest,
            ..Self::default()
        }
    }

    pub fn request(&self) -> Option<&CastRequest> {
        self.request.as_ref()
    }

    pub(crate) fn into_cast(self) -> Option<(u32, CastRequest)> {
        Some((self.cast_id, self.request?))
    }

    pub fn spell_id(&self) -> Option<i32> {
        self.request()
            .and_then(|request| i32::try_from(request.spell_id).ok())
    }

    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    pub fn item_condition_spell(&self) -> Option<i32> {
        self.spell_id().filter(|_| self.checks_item_condition)
    }

    /// The waiting spell if it enchants an item.
    pub fn enchanting_spell(&self) -> Option<u32> {
        let spell = self.request()?.spell_id;
        crate::spell_requirements::enchants_item(spell).then_some(spell)
    }

    pub fn can_target_quest(&self) -> bool {
        self.request.is_some() && self.can_target_quest
    }
}
