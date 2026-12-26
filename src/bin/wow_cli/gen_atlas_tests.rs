use super::*;

fn atlas_fixture(csv: &str) -> tempfile::NamedTempFile {
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), csv).unwrap();
    file
}

#[test]
fn atlas_csv_reads_reordered_named_columns() {
    let file = atlas_fixture(
        "UiCanvasID,AtlasHeight,ID,UiTextureAtlasSetID,FileDataID,AtlasWidth\n2,1024,3945,7,8026708,512\n",
    );
    let entries = load_atlas(file.path(), false).unwrap();
    let atlas = &entries[&3945];
    assert_eq!(
        (atlas.file_data_id, atlas.width, atlas.height),
        (8026708, 512, 1024)
    );
    assert_eq!((atlas.set_id, atlas.canvas_id), (Some(7), 2));
}

#[test]
fn atlas_csv_rejects_each_missing_required_header() {
    let columns = [
        "ID",
        "FileDataID",
        "UiTextureAtlasSetID",
        "AtlasWidth",
        "AtlasHeight",
        "UiCanvasID",
    ];
    for missing in columns {
        let header = columns
            .iter()
            .copied()
            .filter(|name| *name != missing)
            .collect::<Vec<_>>()
            .join(",");
        let file = atlas_fixture(&format!("{header}\n"));
        let error = load_atlas(file.path(), false)
            .err()
            .expect("missing header must fail")
            .to_string();
        assert!(error.contains(missing), "{error}");
        assert!(error.contains("missing required column"), "{error}");
    }
}

#[test]
fn atlas_csv_rejects_truncated_rows_without_panicking() {
    for row in [
        "3944,8026705,1",
        "3944,8026705,1,512",
        "3944,8026705,1,512,512",
    ] {
        let file = atlas_fixture(&format!(
            "ID,FileDataID,UiTextureAtlasSetID,AtlasWidth,AtlasHeight,UiCanvasID\n{row}\n"
        ));
        let error = load_atlas(file.path(), false)
            .err()
            .expect("short row must fail")
            .to_string();
        assert!(error.contains("row 2"), "{error}");
        assert!(error.contains("expected 6 columns"), "{error}");
    }
}

#[test]
fn member_csv_rejects_missing_canvas_instead_of_silently_dropping_member() {
    let file = atlas_fixture(
        "CommittedName,ID,UiTextureAtlasID,Width,Height,CommittedLeft,CommittedRight,CommittedTop,CommittedBottom,UiTextureAtlasElementID,OverrideWidth,OverrideHeight,CommittedFlags,UiCanvasID\ncorner,1,1,190,190,1,191,1,191,10,0,0,0\n",
    );
    let error = load_members(file.path()).err().unwrap().to_string();
    assert!(error.contains("row 2"), "{error}");
    assert!(error.contains("UiCanvasID"), "{error}");
}

const CANVASES: &str = "ID,Width,Height\n1,1024,768\n2,2048,1536\n";
const WITH_SET_1: Option<&str> = Some("ID\n1\n");
const WITHOUT_SET_1: Option<&str> = Some("ID\n");

/// Atlas 1 is set 0, atlas 2 set 1, atlas 4 set 2. Atlas 3 is on canvas 2 and
/// atlas 5 names no canvas. The file of atlas 6 has no listfile path and atlas 7
/// has file ID 0.
const ATLASES: &str = "ID,FileDataID,UiTextureAtlasSetID,AtlasWidth,AtlasHeight,UiCanvasID\n\
1,800,0,512,512,1\n2,800,1,512,512,1\n3,800,0,512,512,2\n4,800,2,512,512,1\n5,800,0,512,512,0\n\
6,900,0,512,512,1\n7,0,0,512,512,1\n";

/// A square member of `size` pixels, so that the size says which one was chosen.
fn member(name: &str, atlas: u32, size: u32, element: u32, canvas: u32) -> String {
    format!("{name},1,{atlas},{size},{size},0,{size},0,{size},{element},0,0,0,{canvas}")
}

/// The atlas table for `members`. `sets` is `None` for a client without sets.
fn generate(elements: &str, members: &[String], sets: Option<&str>) -> String {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let members = format!(
        "CommittedName,ID,UiTextureAtlasID,Width,Height,CommittedLeft,CommittedRight,CommittedTop,CommittedBottom,UiTextureAtlasElementID,OverrideWidth,OverrideHeight,CommittedFlags,UiCanvasID\n{}\n",
        members.join("\n")
    );
    let mut files = vec![
        ("UiTextureAtlas.csv", ATLASES),
        ("UiTextureAtlasElement.csv", elements),
        ("UiTextureAtlasMember.csv", members.as_str()),
        (
            "UiTextureAtlasElementSliceData.csv",
            "ID,UiTextureAtlasElementID,Left,Top,Right,Bottom,SliceMode\n",
        ),
        ("UiCanvas.csv", CANVASES),
        ("listfile.csv", "800;interface/frame/metal.blp\n"),
    ];
    files.extend(sets.map(|sets| ("UiTextureAtlasSet.csv", sets)));
    for (name, content) in files {
        std::fs::write(dir.join(name), content).unwrap();
    }
    let output = dir.join("atlas.rs");
    run(Options {
        csv_dir: Some(dir.to_owned()),
        no_atlas_sets: sets.is_none(),
        listfile: None,
        output: output.clone(),
        elements_output: dir.join("elements.rs"),
    })
    .unwrap();
    std::fs::read_to_string(output).unwrap()
}

fn entry_line<'a>(generated: &'a str, key: &str) -> Option<&'a str> {
    let start = format!("\"{key}\" => AtlasInfo");
    generated
        .lines()
        .find(|line| line.trim_start().starts_with(&start))
}

/// The logical width of an entry; fixture members are square.
fn width_of(generated: &str, key: &str) -> Option<f32> {
    let line = entry_line(generated, key)?;
    let width = line.split("width: ").nth(1)?.split(',').next()?;
    width.parse().ok()
}

#[test]
fn an_element_name_has_one_entry_and_member_names_have_none() {
    let generated = generate(
        "Name,ID\n\"Raid Frame\",10\n",
        &[
            member("frame-c60-2x", 1, 80, 10, 2),
            member("frame-c60", 1, 42, 10, 1),
        ],
        None,
    );
    assert_eq!(width_of(&generated, "raid frame"), Some(42.0));
    assert_eq!(width_of(&generated, "hires:raid frame"), Some(40.0));
    assert_eq!(entry_line(&generated, "frame-c60"), None);
    assert_eq!(entry_line(&generated, "frame-c60-2x"), None);
}

#[test]
fn members_in_set_0_serve_a_client_that_wants_set_1() {
    let generated = generate(
        "Name,ID\nA,10\n",
        &[member("a-other", 4, 30, 10, 1), member("a", 1, 40, 10, 1)],
        WITH_SET_1,
    );
    assert_eq!(width_of(&generated, "a"), Some(40.0));
}

#[test]
fn a_member_in_the_wanted_set_wins_over_set_0() {
    let generated = generate(
        "Name,ID\nA,10\n",
        &[member("a", 1, 40, 10, 1), member("a-c60", 2, 50, 10, 1)],
        WITH_SET_1,
    );
    assert_eq!(width_of(&generated, "a"), Some(50.0));
}

#[test]
fn the_wanted_set_on_another_canvas_wins_over_set_0_on_the_preferred_one() {
    let generated = generate(
        "Name,ID\nA,10\n",
        &[member("a", 1, 40, 10, 1), member("a-c60-2x", 2, 80, 10, 2)],
        WITH_SET_1,
    );
    // 80 pixels on canvas 2 are 40 logical units, at the pixels of the set 1 member.
    let line = entry_line(&generated, "a").unwrap();
    assert!(line.contains("raw_size: (80, 80)"), "{line}");
    assert_eq!(width_of(&generated, "a"), Some(40.0));
}

#[test]
fn members_in_set_1_only_give_nothing_when_the_wanted_set_is_0() {
    let members = [member("a-c60", 2, 50, 10, 1)];
    let generated = generate("Name,ID\nA,10\n", &members, WITHOUT_SET_1);
    assert_eq!(entry_line(&generated, "a"), None);
}

#[test]
fn a_client_without_the_set_field_ignores_the_set_of_an_atlas() {
    let members = [member("a", 2, 50, 10, 1)];
    let generated = generate("Name,ID\nA,10\n", &members, None);
    assert_eq!(width_of(&generated, "a"), Some(50.0));
}

#[test]
fn an_element_without_canvas_1_uses_its_member_at_logical_size() {
    let members = [member("a-2x", 1, 80, 10, 2)];
    let generated = generate("Name,ID\nA,10\n", &members, None);
    assert_eq!(width_of(&generated, "a"), Some(40.0));
    assert_eq!(entry_line(&generated, "hires:a"), None);
}

#[test]
fn the_first_of_members_with_equal_height_wins() {
    let generated = generate(
        "Name,ID\nA,10\nB,11\n",
        &[
            member("a-first", 1, 40, 10, 1),
            member("a-second", 1, 50, 10, 1),
            // No canvas 1 and, for this client, no member of the wanted set.
            member("b-first", 1, 60, 11, 2),
            member("b-second", 1, 80, 11, 2),
        ],
        WITH_SET_1,
    );
    assert_eq!(width_of(&generated, "a"), Some(40.0));
    assert_eq!(width_of(&generated, "b"), Some(30.0));
}

#[test]
fn the_member_with_the_lowest_row_id_wins_a_tie() {
    let with_id = |row: String, id: u32| row.replacen(",1,", &format!(",{id},"), 1);
    let generated = generate(
        "Name,ID\nA,10\n",
        &[
            with_id(member("a-later", 1, 40, 10, 1), 9),
            with_id(member("a-first", 1, 50, 10, 1), 3),
        ],
        None,
    );
    assert_eq!(width_of(&generated, "a"), Some(50.0));
}

#[test]
fn a_file_without_a_listfile_path_keeps_its_member_and_size() {
    let generated = generate(
        "Name,ID\nA,10\n",
        &[member("a", 6, 40, 10, 1), member("a-listed", 1, 50, 10, 1)],
        None,
    );
    assert_eq!(width_of(&generated, "a"), Some(40.0));
    let line = entry_line(&generated, "a").unwrap();
    assert!(line.contains(r"filedataid\900"), "{line}");
}

#[test]
fn file_id_0_or_no_atlas_row_gives_no_entry() {
    let generated = generate(
        "Name,ID\nA,10\nB,11\n",
        &[
            member("a", 7, 40, 10, 1),
            member("a-listed", 1, 50, 10, 1),
            member("b", 99, 40, 11, 1),
        ],
        None,
    );
    assert_eq!(entry_line(&generated, "a"), None);
    assert_eq!(entry_line(&generated, "b"), None);
}

#[test]
fn a_member_without_a_canvas_has_the_canvas_of_its_atlas_else_none() {
    let generated = generate(
        "Name,ID\nA,10\nB,11\n",
        &[member("a", 3, 80, 10, 0), member("b", 5, 80, 11, 0)],
        None,
    );
    assert_eq!(width_of(&generated, "a"), Some(40.0));
    assert_eq!(width_of(&generated, "b"), Some(80.0));
}

#[test]
fn a_member_on_canvas_0_ranks_below_canvas_1_and_above_canvas_2() {
    let generated = generate(
        "Name,ID\nA,10\nB,11\n",
        &[
            member("a-none", 5, 40, 10, 0),
            member("a", 1, 50, 10, 1),
            member("b-2x", 1, 80, 11, 2),
            member("b-none", 5, 60, 11, 0),
        ],
        None,
    );
    assert_eq!(width_of(&generated, "a"), Some(50.0));
    assert_eq!(width_of(&generated, "b"), Some(60.0));
}

#[test]
fn a_member_without_name_or_rectangle_does_not_replace_a_real_one() {
    let generated = generate(
        "Name,ID\nA,10\nB,11\n",
        &[
            member("", 1, 40, 10, 1),
            member("a", 1, 50, 10, 1),
            member("b-empty", 1, 0, 11, 1),
            member("b", 1, 80, 11, 2),
        ],
        None,
    );
    assert_eq!(width_of(&generated, "a"), Some(50.0));
    assert_eq!(width_of(&generated, "b"), Some(40.0));
}

#[test]
fn an_override_size_is_scaled_by_the_canvas_like_a_rectangle() {
    let members = ["plate,1,1,128,156,0,128,0,156,10,64,78,0,2".to_string()];
    let generated = generate("Name,ID\nPlate,10\n", &members, None);
    let plate = entry_line(&generated, "plate").unwrap();
    assert!(plate.contains("width: 32.0, height: 39.0"), "{plate}");
    assert!(plate.contains("size_is_override: true"), "{plate}");
}

#[test]
fn a_fraction_is_kept_and_raw_size_is_the_member_rectangle() {
    let members = ["flash,1,1,64,82,0,64,0,82,10,32,41,0,2".to_string()];
    let generated = generate("Name,ID\nFlash,10\n", &members, None);
    let flash = entry_line(&generated, "flash").unwrap();
    assert!(
        flash.contains("width: 16.0, height: 20.5, raw_size: (64, 82)"),
        "{flash}"
    );
}

#[test]
fn explicit_csv_generation_uses_canvas_geometry_and_local_slices() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    for (name, content) in [
        (
            "UiTextureAtlas.csv",
            "ID,FileDataID,UiTextureAtlasSetID,AtlasWidth,AtlasHeight,UiCanvasID\n3944,8026705,1,512,512,1\n3945,8026708,1,1024,1024,2\n",
        ),
        (
            "UiTextureAtlasElement.csv",
            "Name,ID\nUI-HUD-Minimap-Frame-Cycle,35224\n",
        ),
        (
            "UiTextureAtlasMember.csv",
            "CommittedName,ID,UiTextureAtlasID,Width,Height,CommittedLeft,CommittedRight,CommittedTop,CommittedBottom,UiTextureAtlasElementID,OverrideWidth,OverrideHeight,CommittedFlags,UiCanvasID\ncycle-c60-2x,39257,3945,84,84,509,593,509,593,35224,0,0,0,0\ncycle-c60,39256,3944,42,42,256,298,256,298,35224,0,0,0,0\n",
        ),
        (
            "UiTextureAtlasElementSliceData.csv",
            "ID,UiTextureAtlasElementID,Left,Top,Right,Bottom,SliceMode\n1,35224,3,4,5,6,1\n",
        ),
        (
            "listfile.csv",
            "8026705;interface/minimap/cycle.blp\n8026708;interface/minimap/cycle2.blp\n",
        ),
        ("UiCanvas.csv", CANVASES),
        ("UiTextureAtlasSet.csv", "ID\n1\n"),
    ] {
        std::fs::write(dir.join(name), content).unwrap();
    }
    let output = dir.join("atlas.rs");
    let elements_output = dir.join("elements.rs");
    run(Options {
        csv_dir: Some(dir.to_owned()),
        no_atlas_sets: false,
        listfile: None,
        output: output.clone(),
        elements_output: elements_output.clone(),
    })
    .unwrap();
    let generated = std::fs::read_to_string(output).unwrap();
    let entry = generated
        .lines()
        .find(|line| line.contains("\"ui-hud-minimap-frame-cycle\" => AtlasInfo"))
        .unwrap();
    assert!(entry.contains("width: 42.0, height: 42.0"));
    assert!(entry.contains("left_tex_coord: 0.500000, right_tex_coord: 0.582031"));
    let high_resolution = entry_line(&generated, "hires:ui-hud-minimap-frame-cycle").unwrap();
    assert!(high_resolution.contains("width: 42.0, height: 42.0"));
    assert!(high_resolution.contains("cycle2"));
    assert!(
        generated.contains(
            "left: 3u32, top: 4u32, right: 5u32, bottom: 6u32, mode: AtlasSliceMode::Tile"
        )
    );
    assert!(
        std::fs::read_to_string(elements_output)
            .unwrap()
            .contains("35224u32 => \"ui-hud-minimap-frame-cycle\"")
    );
}

#[test]
fn setless_atlas_requires_explicit_option() {
    let file =
        atlas_fixture("ID,FileDataID,AtlasWidth,AtlasHeight,UiCanvasID\n3956,8033669,128,128,1\n");
    assert!(load_atlas(file.path(), false).is_err());
    let entries = load_atlas(file.path(), true).unwrap();
    let atlas = &entries[&3956];
    assert_eq!(
        (
            atlas.file_data_id,
            atlas.width,
            atlas.height,
            atlas.canvas_id,
            atlas.set_id
        ),
        (8033669, 128, 128, 1, None)
    );
}
