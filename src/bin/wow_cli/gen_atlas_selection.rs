//! Which member of an atlas element the client uses (clean-room answers 216 and 225).

use super::{AtlasEntry, Canvas, MemberEntry};
use std::cmp::Reverse;

/// The preferred canvas of the table entry an element name finds. The client can
/// prefer another canvas on a large display; this table does not.
pub(super) const PREFERRED_CANVAS: u32 = 1;
/// The preferred canvas of the art that the renderer draws at high resolution.
pub(super) const HIGH_RESOLUTION_CANVAS: u32 = 2;

/// A member with the values that rank it.
#[derive(Clone, Copy)]
pub(super) struct Candidate<'a> {
    pub member: &'a MemberEntry,
    pub atlas: &'a AtlasEntry,
    /// The member canvas if not 0, else the atlas canvas, which can be 0 too.
    pub canvas_id: u32,
    /// `None` if `UiCanvas` has no row for `canvas_id`.
    pub canvas: Option<Canvas>,
}

impl Candidate<'_> {
    /// Clients without the set field have every atlas in set 0.
    fn set(&self) -> u32 {
        self.atlas.set_id.unwrap_or(0)
    }

    /// A member without a canvas row ranks below every canvas height.
    fn canvas_height(&self) -> u32 {
        self.canvas.map_or(0, |canvas| canvas.height)
    }
}

/// Drop members with no name or an empty rectangle if the element has another.
pub(super) fn drop_placeholders(candidates: &mut Vec<Candidate>) {
    let is_real = |candidate: &Candidate| {
        let member = candidate.member;
        !member.name.is_empty() && member.left != member.right && member.top != member.bottom
    };
    if candidates.iter().any(is_real) {
        candidates.retain(is_real);
    }
}

/// `candidates` are the members of one element in row ID order.
pub(super) fn choose<'a>(
    candidates: &[Candidate<'a>],
    wanted_set: u32,
    preferred_canvas: u32,
    preferred_height: u32,
) -> Option<Candidate<'a>> {
    let usable = candidates
        .iter()
        .filter(|candidate| candidate.set() == 0 || candidate.set() == wanted_set);
    let exact = usable
        .clone()
        .find(|candidate| candidate.canvas_id == preferred_canvas && candidate.set() == wanted_set);
    if let Some(candidate) = exact {
        return Some(*candidate);
    }
    let has_wanted = usable
        .clone()
        .any(|candidate| candidate.set() == wanted_set);
    let group = usable.filter(|candidate| !has_wanted || candidate.set() == wanted_set);
    // `min_by_key` keeps the first of equal keys.
    group
        .clone()
        .filter(|candidate| candidate.canvas_height() <= preferred_height)
        .min_by_key(|candidate| Reverse(candidate.canvas_height()))
        .or_else(|| group.min_by_key(|candidate| candidate.canvas_height()))
        .copied()
}
