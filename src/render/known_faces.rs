//! The faces that the font database gave, so a text does not search it again.

use cosmic_text::{Attrs, FamilyOwned, fontdb};

struct KnownFace {
    family: FamilyOwned,
    weight: fontdb::Weight,
    stretch: fontdb::Stretch,
    style: fontdb::Style,
    face: Option<fontdb::ID>,
}

impl KnownFace {
    fn search(db: &fontdb::Database, attrs: &Attrs<'_>) -> Self {
        Self {
            family: FamilyOwned::new(attrs.family),
            weight: attrs.weight,
            stretch: attrs.stretch,
            style: attrs.style,
            face: db.query(&fontdb::Query {
                families: &[attrs.family],
                weight: attrs.weight,
                stretch: attrs.stretch,
                style: attrs.style,
            }),
        }
    }

    fn is_for(&self, attrs: &Attrs<'_>) -> bool {
        self.family.as_family() == attrs.family
            && self.weight == attrs.weight
            && self.stretch == attrs.stretch
            && self.style == attrs.style
    }
}

/// One entry for each family and style that texts use, also for one without a
/// face. A list, because there are few and a compare needs no owned key.
#[derive(Default)]
pub(crate) struct KnownFaces(Vec<KnownFace>);

impl KnownFaces {
    pub(crate) fn face(&mut self, db: &fontdb::Database, attrs: &Attrs<'_>) -> Option<fontdb::ID> {
        if let Some(known) = self.0.iter().find(|known| known.is_for(attrs)) {
            return known.face;
        }
        let found = KnownFace::search(db, attrs);
        let face = found.face;
        self.0.push(found);
        face
    }

    /// Search again: the database has another font.
    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }
}
