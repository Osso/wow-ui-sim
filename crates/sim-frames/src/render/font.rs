use sim_base::font::ADDON_FONT_ROOTS;
#[cfg(all(feature = "client-mists", test))]
pub use sim_base::font::DEFAULT_WOW_FONT;
#[cfg(test)]
use sim_base::font::WOW_FONT_FILES;
pub use sim_base::font::WowFontSystem;
use sim_base::font::addon_font_roots;
use sim_base::font::addon_relative_font_path;
#[cfg(test)]
use sim_base::font::fontdb_family_name;
#[cfg(all(feature = "client-mists", test))]
use sim_base::font::normalize_wow_path;
use sim_base::font::resolve_case_insensitive;
pub(crate) use sim_base::font::same_font_file;
#[cfg(feature = "casc")]
#[cfg(test)]
use sim_base::font::try_casc_font_bytes;
#[cfg(not(feature = "casc"))]
#[cfg(test)]
use sim_base::font::try_casc_font_bytes;
use std::path::PathBuf;

pub use crate::render::letter_steps::{TextFace, shadow_room};
pub use sim_render::font::LineRule;
pub use sim_render::font::line_height;
pub(crate) use sim_render::font::spaced_text_height;

/// Whether `wow_path` names a font file below `Interface\\AddOns` that no
/// AddOns directory holds. The client's `SetFont` rejects such a path with a
/// Lua error; Blizzard's own font paths are never checked here, as they come
/// from a WoW install the simulator may lack.
pub fn addon_font_file_missing(wow_path: &str) -> bool {
    addon_font_file_missing_in(addon_font_roots(), wow_path)
}

fn addon_font_file_missing_in(roots: &[PathBuf], wow_path: &str) -> bool {
    addon_relative_font_path(wow_path).is_some_and(|relative| {
        !roots
            .iter()
            .any(|root| resolve_case_insensitive(root, &relative).is_some())
    })
}

/// Load addon fonts from the addon folders that the program selected. Call it before the
/// first addon loads; the first selection stays.
pub fn select_addon_font_roots(roots: Vec<PathBuf>) {
    ADDON_FONT_ROOTS.get_or_init(|| roots);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_wow_fonts() {
        let fs = WowFontSystem::new();
        // WoW UI font files come from CASC; without CASC the font_map is empty
        // and downstream shaping uses cosmic-text's default fonts.
        if crate::texture::game_client_found() {
            assert!(
                !fs.font_map.is_empty(),
                "font_map should have CASC fonts: {:?}",
                fs.font_map.keys().collect::<Vec<_>>()
            );
        }
    }

    #[cfg(feature = "casc")]
    #[test]
    fn loads_real_wow_fonts_from_casc() {
        if !crate::texture::game_client_found() {
            return;
        }

        for font_file in WOW_FONT_FILES {
            let data = try_casc_font_bytes(font_file)
                .unwrap_or_else(|| panic!("{} CASC bytes", font_file.filename));
            let family = fontdb_family_name(&data)
                .unwrap_or_else(|| panic!("{} family name", font_file.filename));

            assert!(
                !family.is_empty(),
                "expected {} to load a real family name",
                font_file.filename
            );
        }

        let friz_data = try_casc_font_bytes(&WOW_FONT_FILES[0]).expect("FRIZQT__.TTF CASC bytes");
        let friz_family = fontdb_family_name(&friz_data).expect("FRIZQT__.TTF family name");
        assert!(
            friz_family.to_ascii_lowercase().contains("friz"),
            "expected Friz Quadrata family, got {friz_family}"
        );
    }

    #[test]
    fn script_fonts_have_their_own_family_on_every_client() {
        if !crate::texture::game_client_found() {
            return;
        }

        let fs = WowFontSystem::new();
        for (path, family) in [
            ("Fonts\\MORPHEUS.ttf", "Morpheus"),
            ("Fonts\\skurri.ttf", "Skurri"),
        ] {
            assert_eq!(fs.family_name(Some(path)), Some(family), "{path}");
        }
    }

    #[cfg(feature = "client-mists")]
    #[test]
    fn mists_specialty_fonts_resolve_without_default_fallback() {
        if !crate::texture::game_client_found() {
            return;
        }

        let fs = WowFontSystem::new();
        let default_name = fs.family_name(Some(DEFAULT_WOW_FONT)).unwrap();

        for path in ["Fonts\\K_Pagetext.ttf", "Fonts\\K_Damage.ttf"] {
            let family = fs.family_name(Some(path)).unwrap();
            assert_ne!(
                family, default_name,
                "{path} should resolve to its own loaded WoW font family, not the default font"
            );
        }
    }

    #[cfg(feature = "client-mists")]
    #[test]
    fn mists_font_paths_are_registered() {
        if !crate::texture::game_client_found() {
            return;
        }

        let fs = WowFontSystem::new();

        for path in [
            "Fonts\\2002.TTF",
            "Fonts\\ARHei.ttf",
            "Fonts\\ARIALN.TTF",
            "Fonts\\ARKai_C.ttf",
            "Fonts\\ARKai_T.ttf",
            "Fonts\\bHEI00M.TTF",
            "Fonts\\bHEI01B.TTF",
            "Fonts\\bKAI00M.TTF",
            "Fonts\\blei00d.ttf",
            "Fonts\\FRIZQT___CYR.TTF",
            "Fonts\\FRIZQT__.TTF",
            "Fonts\\K_Damage.ttf",
            "Fonts\\K_Pagetext.ttf",
            "Fonts\\MORPHEUS_CYR.TTF",
            "Fonts\\MORPHEUS.ttf",
            "Fonts\\SKURRI_CYR.TTF",
            "Fonts\\skurri.ttf",
        ] {
            let key = normalize_wow_path(path);
            assert!(
                fs.font_map.contains_key(&key),
                "{path} should be registered for Mists font XML"
            );
        }
    }

    #[test]
    fn friz_font_bytes_resolve_when_font_fdid_cache_entry_is_missing() {
        if !crate::texture::game_client_found() {
            return;
        }

        let bytes = try_casc_font_bytes(&WOW_FONT_FILES[0])
            .expect("FRIZQT__.TTF should resolve through path or known encoding key");

        assert!(
            fontdb_family_name(&bytes).is_some(),
            "FRIZQT__.TTF bytes should parse as a real font"
        );
    }

    #[test]
    fn only_a_missing_addon_font_file_counts_as_missing() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join("MyAddon/Media")).unwrap();
        std::fs::write(root.path().join("MyAddon/Media/Font.TTF"), b"x").unwrap();
        let roots = [root.path().to_path_buf()];
        assert!(!addon_font_file_missing_in(
            &roots,
            "Interface\\AddOns\\MyAddon\\media\\font.ttf"
        ));
        assert!(addon_font_file_missing_in(
            &roots,
            "Interface\\AddOns\\MyAddon\\none.ttf"
        ));
        assert!(!addon_font_file_missing_in(&roots, "Fonts\\FRIZQT__.TTF"));
    }
}
