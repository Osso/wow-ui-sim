//! Atlas lookup by element name.
//!
//! The generated tables have one entry for each element name, and a `hires:`
//! entry where the element has other art for high resolution. As in the client,
//! the name of an atlas member finds nothing.

pub use crate::atlas_data::ATLAS_DB;
pub use crate::atlas_data::AtlasInfo;
pub use crate::atlas_data::AtlasLookup;
pub use crate::atlas_elements::{atlas_elements, get_atlas_name_by_element_id};

pub use sim_widget::atlas::{NineSliceAtlasInfo, NineSlicePiece};

use std::collections::HashMap;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};

/// Check if an atlas name is a nine-slice kit prefix and return all pieces.
///
/// Detection: if `{lowercase(name)}-nineslice-cornertopleft` exists in ATLAS_DB,
/// this is a nine-slice kit. Returns `None` if any required piece is missing.
pub fn get_nine_slice_atlas_info(name: &str) -> Option<NineSliceAtlasInfo> {
    let kit = name.to_lowercase();
    ensure_nine_slice_kit_exists(&kit)?;

    Some(NineSliceAtlasInfo {
        corner_tl: nine_slice_piece(&format!("{kit}-nineslice-cornertopleft"))?,
        corner_tr: nine_slice_piece(&format!("{kit}-nineslice-cornertopright"))?,
        corner_bl: nine_slice_piece(&format!("{kit}-nineslice-cornerbottomleft"))?,
        corner_br: nine_slice_piece(&format!("{kit}-nineslice-cornerbottomright"))?,
        edge_top: nine_slice_piece(&format!("_{kit}-nineslice-edgetop"))?,
        edge_bottom: nine_slice_piece(&format!("_{kit}-nineslice-edgebottom"))?,
        edge_left: nine_slice_piece(&format!("!{kit}-nineslice-edgeleft"))?,
        edge_right: nine_slice_piece(&format!("!{kit}-nineslice-edgeright"))?,
        center: nine_slice_piece(&format!("{kit}-nineslice-center")),
    })
}

fn ensure_nine_slice_kit_exists(kit: &str) -> Option<()> {
    let probe = format!("{kit}-nineslice-cornertopleft");
    nine_slice_piece(&probe).map(|_| ())
}

fn nine_slice_piece(key: &str) -> Option<NineSlicePiece> {
    let (art, base) = resolve_nine_slice_lookup(key)?;

    Some(NineSlicePiece {
        file: art.file,
        left: art.left_tex_coord,
        right: art.right_tex_coord,
        top: art.top_tex_coord,
        bottom: art.bottom_tex_coord,
        width: base.width,
        height: base.height,
    })
}

/// The art to draw and the entry that gives the logical size.
fn resolve_nine_slice_lookup(key: &str) -> Option<(&'static AtlasInfo, &'static AtlasInfo)> {
    nine_slice_key_candidates(key).iter().find_map(|candidate| {
        let base = ATLAS_DB.get(candidate.as_str())?;
        Some((high_resolution_art(candidate).unwrap_or(base), base))
    })
}

fn nine_slice_key_candidates(key: &str) -> [String; 2] {
    [key.to_string(), key.replacen("-nineslice", "", 1)]
}

const RENDER_PREFERRED_HIRES_ATLASES: &[&str] = &["questlog-icon-ticksquare"];

/// Names that `SharedUIPanelTemplates.lua` of the Classic clients sets and that
/// their atlas tables do not have.
const CLASSIC_2X_FRAME_NAMES: &[&str] = &[
    "ui-frame-portrait-2x",
    "ui-frame-topcornerright-2x",
    "ui-frame-botcornerleft-2x",
    "ui-frame-botcornerright-2x",
];

/// Stand-in: the element without the `-2x` ending. Without it, the failed
/// `SetAtlas` clears the art that the XML set. Remove it when a failed
/// `SetAtlas` keeps the old texture.
fn classic_frame_stand_in(name: &str) -> Option<AtlasLookup> {
    use crate::client_profile::ClientProfile::{Anniversary, Era, Mists, Wrath};

    let lower = name.to_lowercase();
    let classic = matches!(
        crate::client_profile::ACTIVE,
        Wrath | Mists | Era | Anniversary
    );
    if !classic || !CLASSIC_2X_FRAME_NAMES.contains(&lower.as_str()) {
        return None;
    }
    crate::atlas_data::get_atlas_info(lower.strip_suffix("-2x")?)
}

fn high_resolution_art(lower: &str) -> Option<&'static AtlasInfo> {
    ATLAS_DB.get(&format!("hires:{lower}") as &str)
}

fn render_preferred_hires_art(lower: &str, prefer_hires: bool) -> Option<&'static AtlasInfo> {
    if !prefer_hires && !RENDER_PREFERRED_HIRES_ATLASES.contains(&lower) {
        return None;
    }
    high_resolution_art(lower)
}

/// Whether render lookups source texels from the high resolution entry of an
/// element whenever it has one. The client draws its 2x art once a UI unit spans
/// more than one pixel (a 1440p client at uiScale 0.9 is 1.6875 px per unit);
/// at 1 px per unit the 1x art is the authored one.
static PREFER_HIRES_ATLASES: AtomicBool = AtomicBool::new(false);

pub fn set_prefer_hires_atlases(prefer: bool) {
    PREFER_HIRES_ATLASES.store(prefer, Ordering::Relaxed);
}

pub fn prefer_hires_atlases() -> bool {
    PREFER_HIRES_ATLASES.load(Ordering::Relaxed)
}

#[cfg(all(
    modern_retail_api,
    not(feature = "client-ptr"),
    not(feature = "client-wowforever")
))]
const ATLAS_MEMBERS: &str =
    include_str!("../../../data/blizzard/db2/retail-12.1.5.70575/UiTextureAtlasMember.csv");
#[cfg(feature = "client-ptr")]
const ATLAS_MEMBERS: &str =
    include_str!("../../../data/blizzard/db2/ptr-12.1.7.70493/UiTextureAtlasMember.csv");
#[cfg(feature = "client-wowforever")]
const ATLAS_MEMBERS: &str =
    include_str!("../../../data/blizzard/db2/wowforever-1.60.1.70707/UiTextureAtlasMember.csv");

/// The `UiTextureAtlasID` of the first member row of an element.
#[cfg(modern_retail_api)]
pub fn atlas_id_of_element(element: u32) -> Option<u32> {
    static BY_ELEMENT: LazyLock<HashMap<u32, u32>> = LazyLock::new(|| {
        // CommittedName,ID,UiTextureAtlasID,(six sizes),UiTextureAtlasElementID,...
        let ids = |line: &str| {
            let fields: Vec<_> = line.split(',').collect();
            Some((fields.get(9)?.parse().ok()?, fields.get(2)?.parse().ok()?))
        };
        let mut by_element = HashMap::new();
        for (element, atlas) in ATLAS_MEMBERS.lines().skip(1).filter_map(ids) {
            by_element.entry(element).or_insert(atlas);
        }
        by_element
    });
    BY_ELEMENT.get(&element).copied()
}

/// The element with a name in any letter case: its ID and the name as the client writes it.
/// The lowest ID wins when several elements have the same name.
pub fn find_atlas_element(name: &str) -> Option<(u32, &'static str)> {
    static BY_LOWER_NAME: LazyLock<HashMap<String, (u32, &'static str)>> = LazyLock::new(|| {
        let mut elements: Vec<_> = atlas_elements().collect();
        elements.sort_unstable_by(|left, right| right.cmp(left));
        let by_name = |(id, name): (u32, &'static str)| (name.to_lowercase(), (id, name));
        elements.into_iter().map(by_name).collect()
    });
    BY_LOWER_NAME.get(&name.to_lowercase()).copied()
}

/// Get atlas info by element name, ignoring letter case.
pub fn get_atlas_info(name: &str) -> Option<AtlasLookup> {
    crate::atlas_data::get_atlas_info(name).or_else(|| classic_frame_stand_in(name))
}

/// Get atlas info for rendering, preferring the high resolution art.
///
/// This keeps logical atlas dimensions unchanged while sourcing texels from
/// the higher-resolution atlas file.
pub fn get_render_atlas_info(name: &str) -> Option<AtlasLookup> {
    get_render_atlas_info_with(name, prefer_hires_atlases())
}

/// `get_render_atlas_info` with the 2x preference passed explicitly; the
/// public entry point reads the process-wide setting.
pub fn get_render_atlas_info_with(name: &str, prefer_hires: bool) -> Option<AtlasLookup> {
    let base = get_atlas_info(name)?;

    match render_preferred_hires_art(&name.to_lowercase(), prefer_hires) {
        Some(info) => Some(AtlasLookup {
            info,
            is_2x_fallback: true,
            logical_size: Some((base.width(), base.height())),
        }),
        None => Some(base),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ATLAS_DB, get_atlas_info, get_render_atlas_info, get_render_atlas_info_with,
        nine_slice_piece,
    };

    #[test]
    fn element_names_ignore_letter_case() {
        let lookup = get_atlas_info("Coin-Copper").expect("coin element should exist");
        assert_eq!((lookup.width(), lookup.height()), (20.0, 20.0));
    }

    #[test]
    fn member_names_do_not_resolve() {
        for name in [
            "ui-hud-minimap-frame-2x",
            "ui-frame-metal-cornertopleft-2x",
            "bags-item-slot64-2x",
        ] {
            assert!(get_atlas_info(name).is_none(), "{name}");
        }
    }

    #[test]
    fn element_with_only_high_resolution_art_has_its_logical_size() {
        let piece = nine_slice_piece("ui-frame-diamondmetal-header-cornerleft")
            .expect("diamond metal header corner should exist");
        assert!(piece.file.contains("2x"), "{}", piece.file);
        assert_eq!((piece.width, piece.height), (32.0, 39.0));
    }

    #[test]
    fn nine_slice_draws_high_resolution_art_at_the_element_size() {
        let key = "ui-hud-actionbar-frame-nineslice-cornertopleft";
        let base = ATLAS_DB.get(key).expect("action bar corner should exist");
        let art = ATLAS_DB
            .get("hires:ui-hud-actionbar-frame-nineslice-cornertopleft")
            .expect("action bar corner should have high resolution art");
        assert_ne!(base.file, art.file);

        let piece = nine_slice_piece(key).expect("corner should resolve");

        assert_eq!(piece.file, art.file);
        assert_eq!((piece.width, piece.height), (base.width, base.height));
    }

    #[test]
    fn render_lookup_prefers_hires_art_without_changing_logical_size() {
        let lookup = get_render_atlas_info("questlog-icon-ticksquare")
            .expect("quest log checkbox atlas should exist");
        assert!(lookup.is_2x_fallback);
        assert_eq!(lookup.info.file, r"Interface\questframe\questlogframe2x");
        assert_eq!(lookup.width(), 14.0);
        assert_eq!(lookup.height(), 14.0);
    }

    #[test]
    fn render_lookup_keeps_other_atlases_on_their_base_texture() {
        let lookup =
            get_render_atlas_info("questlog-tab-side").expect("quest log tab atlas should exist");
        assert!(!lookup.is_2x_fallback);
        assert_eq!(lookup.info.file, r"Interface\questframe\questlogframe");
        assert_eq!(lookup.width(), 51.0);
        assert_eq!(lookup.height(), 60.0);
    }

    #[test]
    fn hires_preference_sources_texels_from_the_hires_entry_with_the_base_logical_size() {
        let base = ATLAS_DB.get("questlog-tab-side").unwrap();
        let art = ATLAS_DB.get("hires:questlog-tab-side").unwrap();
        assert_ne!(base.file, art.file);

        let hires = get_render_atlas_info_with("QuestLog-Tab-Side", true)
            .expect("quest log tab atlas should exist");
        assert_eq!(hires.info.file, art.file);
        assert!(hires.is_2x_fallback);
        assert_eq!((hires.width(), hires.height()), (base.width, base.height));

        let lores = get_render_atlas_info_with("QuestLog-Tab-Side", false)
            .expect("quest log tab atlas should exist");
        assert_eq!(lores.info.file, base.file);
        assert!(!lores.is_2x_fallback);
    }
}
