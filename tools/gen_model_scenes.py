#!/usr/bin/env python3
"""Generate selected model scene data from pinned client CSV exports."""

import argparse
import csv
import json
import struct
from pathlib import Path

SCENES = {290, 309, 596, 641, 727}

SCENE_FIELDS = ["ID", "UiSystemType"]
CAMERA_FIELDS = ["ID", "UiModelSceneID"]
ACTOR_FIELDS = [
    "ID", "UiModelSceneID", "ScriptTag", "Position_0", "Position_1", "Position_2", "OrientationYaw",
    "OrientationPitch", "OrientationRoll", "NormalizedScale", "Flags", "UiModelSceneActorDisplayID",
]
DISPLAY_FIELDS = ["ID", "AnimationID", "SequenceVariation", "AnimSpeed", "AnimKitID", "SpellVisualKitID", "Alpha", "Scale"]

HEADER = """//! Generated from UiModelScene{,Actor,ActorDisplay,Camera}.csv build 12.1.5.70391.

pub struct Actor {
    pub id: i64,
    pub scene: i64,
    pub tag: &'static str,
    pub position: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    pub normalized_scale: f32,
    pub flags: u8,
    pub display: i64,
}

pub struct ActorDisplay {
    pub id: i64,
    pub animation: i64,
    pub variation: i64,
    pub speed: f32,
    pub animation_kit: i64,
    pub spell_visual_kit: i64,
    pub alpha: f32,
    pub scale: f32,
}
"""


def read_rows(path, fields):
    with path.open(newline="", encoding="utf-8-sig") as source:
        reader = csv.DictReader(source)
        if not reader.fieldnames or not set(fields).issubset(reader.fieldnames):
            raise ValueError(f"{path} is missing required columns {fields}")
        return sorted(reader, key=lambda row: int(row["ID"]))


def f32(text):
    """The shortest decimal text of the 32-bit value."""
    value = struct.unpack("f", struct.pack("f", float(text)))[0]
    for digits in range(1, 10):
        short = float(f"{value:.{digits}g}")
        if struct.unpack("f", struct.pack("f", short))[0] == value:
            return repr(short)
    raise ValueError(f"no 32-bit text for {text}")


def actor_line(row):
    position = ", ".join(f32(row[f"Position_{axis}"]) for axis in range(3))
    return (
        f"    Actor {{ id: {row['ID']}, scene: {row['UiModelSceneID']}, "
        f"tag: {json.dumps(row['ScriptTag'], ensure_ascii=False)}, position: [{position}], "
        f"yaw: {f32(row['OrientationYaw'])}, pitch: {f32(row['OrientationPitch'])}, "
        f"roll: {f32(row['OrientationRoll'])}, normalized_scale: {f32(row['NormalizedScale'])}, "
        f"flags: {row['Flags']}, display: {row['UiModelSceneActorDisplayID']} }},"
    )


def display_line(row):
    return (
        f"    ActorDisplay {{ id: {row['ID']}, animation: {row['AnimationID']}, "
        f"variation: {row['SequenceVariation']}, speed: {f32(row['AnimSpeed'])}, "
        f"animation_kit: {row['AnimKitID']}, spell_visual_kit: {row['SpellVisualKitID']}, "
        f"alpha: {f32(row['Alpha'])}, scale: {f32(row['Scale'])} }},"
    )


def pairs(rows, field):
    return ", ".join(f"({row['ID']}, {row[field]})" for row in rows)


def check(scenes, actors, cameras, displays):
    in_actors = {int(row["UiModelSceneID"]) for row in actors}
    in_cameras = {int(row["UiModelSceneID"]) for row in cameras}
    if not {int(row["ID"]) for row in scenes} == in_actors == in_cameras == SCENES:
        raise ValueError("selected scenes, actors, or cameras are missing")
    missing = {row["UiModelSceneActorDisplayID"] for row in actors} - {"0"} - {row["ID"] for row in displays}
    if missing:
        raise ValueError(f"actor displays are missing: {sorted(missing)}")
    for rows in (scenes, actors, cameras, displays):
        if len({row["ID"] for row in rows}) != len(rows):
            raise ValueError("duplicate row ID")


def render(scenes, actors, cameras, displays):
    return "\n".join([
        HEADER,
        f"pub static SCENES: &[(i64, i64)] = &[{pairs(scenes, 'UiSystemType')}];",
        "",
        "#[rustfmt::skip]",
        "pub static ACTORS: &[Actor] = &[",
        *map(actor_line, actors),
        "];",
        "",
        "#[rustfmt::skip]",
        "pub static ACTOR_DISPLAYS: &[ActorDisplay] = &[",
        *map(display_line, displays),
        "];",
        "",
        f"pub static CAMERAS: &[(i64, i64)] = &[{pairs(cameras, 'UiModelSceneID')}];",
        "",
    ])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--input-dir", type=Path, default=Path.home() / "Projects/wow/data")
    parser.add_argument("--output", type=Path, default=Path(__file__).resolve().parents[1] / "crates/sim-data/data/model_scenes.rs")
    args = parser.parse_args()

    def table(name, fields, scene_field):
        rows = read_rows(args.input_dir / f"{name}.csv", fields)
        return [row for row in rows if int(row[scene_field]) in SCENES]

    scenes = table("UiModelScene", SCENE_FIELDS, "ID")
    actors = table("UiModelSceneActor", ACTOR_FIELDS, "UiModelSceneID")
    cameras = table("UiModelSceneCamera", CAMERA_FIELDS, "UiModelSceneID")
    used = {row["UiModelSceneActorDisplayID"] for row in actors}
    displays = [row for row in read_rows(args.input_dir / "UiModelSceneActorDisplay.csv", DISPLAY_FIELDS) if row["ID"] in used]
    check(scenes, actors, cameras, displays)
    args.output.write_text(render(scenes, actors, cameras, displays), encoding="utf-8")
    print(f"Generated {len(scenes)} scenes, {len(actors)} actors, {len(displays)} actor displays, {len(cameras)} cameras")


if __name__ == "__main__":
    main()
